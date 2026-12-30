//! Abre pacotes de mod (.jar, .hmod e outros zips) em uma pasta de trabalho.
//! O pacote original só é lido: fica uma cópia dele no projeto, e gerar cria sempre um arquivo novo.

use crate::{converte, modelo, traduz};
use crate::github::{fora, R};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicU64, Ordering}, Mutex};
use std::time::UNIX_EPOCH;
use tauri::{Manager, AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

const MAX_ITENS: usize = 200_000;
const MAX_TOTAL: u64 = 4 << 30;
/// Classes descompactadas de uma vez para reconstruir o Java. Os maiores mods ficam bem abaixo.
const MAX_CLASSES: u64 = 512 << 20;
pub(crate) const MAX_VER: u64 = 24 << 20;
pub(crate) const NOSSA: &str = ".jrust";
/// Únicos arquivos internos que a tela pode editar com pr_grava.
const DADOS: [&str; 3] = [".jrust/notas.json", ".jrust/icone.json", ".jrust/montagem.json"];
/// Marca de um projeto que é código-fonte, sem pacote original.
pub(crate) const FONTE: &str = ".jrust/fonte";
/// Saída de compilação e cache: não entram na cópia de um código-fonte.
pub(crate) const SAIDAS: [&str; 7] = ["build", "target", "node_modules", ".gradle", "out", "run", ".idea"];

/// Pasta "JRUST Studio" em Documentos.
#[derive(Clone)]
pub struct Raiz(pub PathBuf);

#[derive(Serialize, Deserialize, Default)]
struct Ficha {
    pacote: String,
    sha: String,
    /// Itens copiados para a pasta. Se sumirem dela, saem do próximo pacote.
    extraidos: Vec<String>,
}

fn e2s(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Junta um caminho de dentro do projeto, sem deixar sair dele.
pub(crate) fn dentro(base: &Path, rel: &str) -> R<PathBuf> {
    let mut p = base.to_path_buf();
    for parte in rel.split(['/', '\\']) {
        let raiz = parte.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
        let reservado = matches!(raiz.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (raiz.len() == 4 && (raiz.starts_with("COM") || raiz.starts_with("LPT")) && raiz.as_bytes()[3].is_ascii_digit());
        if parte.is_empty()
            || reservado
            || parte.ends_with(['.', ' '])
            || parte.chars().any(|c| c.is_control() || r#"<>:"|?*"#.contains(c))
        {
            return Err(format!("O Windows não aceita este caminho: {rel}"));
        }
        p.push(parte);
    }
    Ok(p)
}

/// Confere no disco se um atalho ou junção não leva o caminho para fora da pasta.
fn confere(base: &Path, c: &Path) -> R<()> {
    confere_em(base.canonicalize().ok().as_deref(), c)
}

/// O mesmo, com o caminho real da pasta já descoberto.
fn confere_em(base: Option<&Path>, c: &Path) -> R<()> {
    let real = c.ancestors().find(|a| a.symlink_metadata().is_ok()).and_then(|a| a.canonicalize().ok());
    match (real, base) {
        (Some(r), Some(b)) if r.starts_with(b) => Ok(()),
        _ => Err("Este caminho leva para fora do projeto".into()),
    }
}

/// O que não é do mod: pastas de ferramentas (.git, .vscode) e nossos temporários.
fn oculto(rel: &str) -> bool {
    let (pasta, nome) = rel.rsplit_once('/').unwrap_or(("", rel));
    pasta.split('/').any(|p| p.starts_with('.')) || (nome.starts_with('.') && nome.ends_with(".parte"))
}

/// Cria um temporário só nosso. Nunca reaproveita um arquivo que já existe.
fn temporario(pasta: &Path) -> R<(PathBuf, File)> {
    static N: AtomicU64 = AtomicU64::new(0);
    loop {
        let p = pasta.join(format!(".jrust-{}-{}.parte", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        match File::create_new(&p) {
            Ok(f) => return Ok((p, f)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err("Não consegui salvar o arquivo".into()),
        }
    }
}

pub(crate) fn nome_limpo(n: &str) -> String {
    let n: String = n.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).take(80).collect();
    let n = n.trim_matches(['.', ' ']).to_string();
    if dentro(Path::new(""), &n).is_err() { format!("mod {n}").trim().into() } else { n }
}

fn abre_zip(p: &Path) -> R<ZipArchive<BufReader<File>>> {
    ZipArchive::new(BufReader::new(File::open(p).map_err(|_| "Não consegui abrir o arquivo")?)).map_err(|_| "Este arquivo não é um pacote que o JRUST conheça".into())
}

fn ms(t: std::io::Result<std::time::SystemTime>) -> u64 {
    t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64)
}

/// Muda sempre que o arquivo muda. Serve para não passar por cima do que outro programa salvou.
fn marca(p: &Path) -> Option<String> {
    let m = fs::metadata(p).ok()?;
    let t = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    Some(format!("{}-{t}", m.len()))
}

pub(crate) fn grava_inteiro(p: &Path, b: &[u8]) -> R<()> {
    troca(p, b, || true).map(|_| ())
}

/// Escreve ao lado e troca de uma vez. `pode` é conferido no último instante, com o texto já no disco.
fn troca(p: &Path, b: &[u8], pode: impl Fn() -> bool) -> R<bool> {
    static VEZ: Mutex<()> = Mutex::new(());
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let falhou = |_| "Não consegui salvar o arquivo".to_string();
    let pasta = p.parent().ok_or("Caminho inválido")?;
    fs::create_dir_all(pasta).map_err(falhou)?;
    let (novo, mut f) = temporario(pasta)?;
    let r = f.write_all(b);
    drop(f);
    let r = r.and_then(|_| if pode() { fs::rename(&novo, p).map(|_| true) } else { Ok(false) });
    if !matches!(r, Ok(true)) {
        let _ = fs::remove_file(&novo);
    }
    r.map_err(falhou)
}

/// Windows-1252, de 0x80 a 0x9f. Zero marca os cinco bytes sem letra.
const W1252: [u16; 32] = [
    0x20ac, 0, 0x201a, 0x192, 0x201e, 0x2026, 0x2020, 0x2021, 0x2c6, 0x2030, 0x160, 0x2039, 0x152, 0, 0x17d, 0, //
    0, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x2dc, 0x2122, 0x161, 0x203a, 0x153, 0, 0x17e, 0x178,
];

/// Lê texto em UTF-8, UTF-16 com marca ou Windows-1252 e diz qual era. Binário volta vazio.
pub(crate) fn le_texto(b: &[u8]) -> Option<(String, &'static str)> {
    let largo = |f: fn([u8; 2]) -> u16| {
        let c = b[2..].chunks_exact(2);
        c.remainder().is_empty().then(|| String::from_utf16(&c.map(|x| f([x[0], x[1]])).collect::<Vec<_>>()).ok())?
    };
    match b {
        [0xff, 0xfe, ..] => return largo(u16::from_le_bytes).map(|t| (t, "UTF-16 LE")),
        [0xfe, 0xff, ..] => return largo(u16::from_be_bytes).map(|t| (t, "UTF-16 BE")),
        _ => {}
    }
    if let Ok(t) = std::str::from_utf8(b) {
        return (!t.contains('\0')).then(|| (t.to_string(), "UTF-8"));
    }
    let t = b.iter().map(|&x| match x {
        0x80..=0x9f => Some(W1252[x as usize - 0x80]).filter(|c| *c != 0).and_then(|c| char::from_u32(c.into())),
        0..=8 | 11 | 14..=26 | 28..=31 | 127 => None,
        _ => Some(x as char),
    });
    t.collect::<Option<String>>().map(|t| (t, "Windows-1252"))
}

/// Volta o texto para a codificação em que o arquivo estava.
fn codifica(t: &str, enc: &str) -> R<Vec<u8>> {
    let largo = |marca: [u8; 2], f: fn(u16) -> [u8; 2]| marca.into_iter().chain(t.encode_utf16().flat_map(f)).collect();
    match enc {
        "UTF-16 LE" => Ok(largo([0xff, 0xfe], u16::to_le_bytes)),
        "UTF-16 BE" => Ok(largo([0xfe, 0xff], u16::to_be_bytes)),
        "Windows-1252" => t.chars().map(|c| match c as u32 {
            n @ (0..=0x7f | 0xa0..=0xff) => Ok(n as u8),
            n => W1252.iter().position(|x| u32::from(*x) == n).map(|i| i as u8 + 0x80).ok_or_else(|| format!("O caractere {c} não existe em Windows-1252, a codificação deste arquivo")),
        }).collect(),
        _ => Ok(t.as_bytes().to_vec()),
    }
}

fn sha(p: &Path) -> R<String> {
    let mut f = File::open(p).map_err(|_| "Não consegui abrir o arquivo")?;
    let (mut s, mut b) = (Sha256::new(), vec![0; 1 << 16]);
    loop {
        let n = f.read(&mut b).map_err(e2s)?;
        if n == 0 {
            return Ok(s.finalize().iter().map(|b| format!("{b:02x}")).collect());
        }
        s.update(&b[..n]);
    }
}

/// Todos os arquivos da pasta, menos os nossos e os de ferramentas (.git, .vscode).
/// Em código-fonte, o que a compilação escreve (build, target) também fica de fora.
pub(crate) fn anda(base: &Path, pasta: &Path, sai: &mut Vec<(String, PathBuf)>) -> R<()> {
    anda_em(base, pasta, base.join(FONTE).is_file(), &mut |r, i| sai.push((r, i.path())))
}

/// O mesmo, com tamanho e data. No Windows eles já vêm na leitura da pasta: não é preciso abrir cada arquivo.
/// Podem vir atrasados enquanto outro programa está gravando: servem para mostrar, não para saber se algo mudou.
fn anda_com(base: &Path) -> R<Vec<(String, fs::Metadata)>> {
    let mut l = vec![];
    anda_em(base, base, base.join(FONTE).is_file(), &mut |r, i| l.extend(i.metadata().ok().map(|m| (r, m))))?;
    Ok(l)
}

/// Divide uma lista entre os núcleos do processador e devolve os resultados na ordem dela.
fn em_paralelo<T: Sync, S: Send>(l: &[T], minimo: usize, f: impl Fn(&[T]) -> Vec<S> + Sync) -> Vec<S> {
    let n = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8).min(l.len() / minimo.max(1));
    if n < 2 {
        return f(l);
    }
    std::thread::scope(|s| {
        let v: Vec<_> = l.chunks(l.len().div_ceil(n)).map(|p| s.spawn(|| f(p))).collect();
        v.into_iter().flat_map(|t| t.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}

fn anda_em(base: &Path, pasta: &Path, fonte: bool, sai: &mut dyn FnMut(String, &fs::DirEntry)) -> R<()> {
    let falhou = |_| format!("Não consegui ler a pasta {}", pasta.display());
    // abaixo da raiz, build e target só são saída ao lado de um script de compilação
    let saida = |n: &str| fonte && SAIDAS.iter().any(|x| n.eq_ignore_ascii_case(x)) && (pasta == base || ["build.gradle", "build.gradle.kts", "Cargo.toml"].iter().any(|x| pasta.join(x).is_file()));
    for i in fs::read_dir(pasta).map_err(falhou)? {
        let i = i.map_err(falhou)?;
        let (c, t) = (i.path(), i.file_type().map_err(falhou)?);
        let r = c.strip_prefix(base).unwrap_or(&c).to_string_lossy().replace('\\', "/");
        if t.is_dir() {
            let n = i.file_name().to_string_lossy().into_owned();
            if !n.starts_with('.') && !saida(&n) {
                anda_em(base, &c, fonte, sai)?;
            }
        } else if t.is_file() && !oculto(&r) {
            sai(r, &i);
        }
    }
    Ok(())
}

/// O nome que `abre` dá à cópia do pacote: `original.` e a terminação dele.
fn nome_de_original(n: &str) -> bool {
    n.starts_with("original.") && !n.contains(|c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c))
}

/// Lê vários arquivos do mesmo projeto abrindo a ficha e o pacote uma vez só.
struct Leitor {
    pasta: PathBuf,
    ficha: Option<Ficha>,
    zip: Option<ZipArchive<BufReader<File>>>,
    /// Caminho real da pasta, sem atalhos.
    real: Option<PathBuf>,
}

impl Leitor {
    /// O pacote original, aberto no primeiro uso. Código-fonte não tem.
    fn pacote(&mut self) -> R<Option<&mut ZipArchive<BufReader<File>>>> {
        if let (None, Some(f)) = (&self.zip, &self.ficha) {
            self.zip = Some(abre_zip(&self.pasta.join(NOSSA).join(&f.pacote))?);
        }
        Ok(self.zip.as_mut())
    }

    /// Só os nomes de tudo o que há no projeto, em ordem, sem consultar cada arquivo.
    fn nomes(&mut self) -> R<Vec<String>> {
        let mut disco = vec![];
        anda(&self.pasta, &self.pasta, &mut disco)?;
        let mut l: Vec<String> = disco.into_iter().map(|x| x.0).collect();
        let ext: HashSet<String> = self.ficha.iter().flat_map(|f| f.extraidos.iter().cloned()).collect();
        if let Some(z) = self.pacote()? {
            l.extend(z.file_names().filter(|n| !n.ends_with(['/', '\\']) && !ext.contains(*n)).map(String::from));
        }
        l.sort();
        l.dedup();
        Ok(l)
    }

    fn bytes(&mut self, caminho: &str) -> R<(Vec<u8>, Option<String>)> {
        let grande = || "Arquivo grande demais para mostrar aqui. Abra em outro programa".to_string();
        let p = &self.pasta;
        // Dados do Studio vêm só da pasta. Não confundir falha de leitura com arquivo ausente.
        let dados = DADOS.contains(&caminho);
        if let Some(c) = dentro(p, caminho).ok().filter(|c| dados || c.is_file()) {
            confere_em(self.real.as_deref(), &c)?;
            let k = marca(&c);
            let m = fs::metadata(&c).map_err(|e| if dados && e.kind() == std::io::ErrorKind::NotFound {
                "Este arquivo não existe mais".into()
            } else { e2s(e) })?;
            if m.len() > MAX_VER {
                return Err(grande());
            }
            return Ok((fs::read(c).map_err(|_| "Não consegui ler o arquivo")?, k));
        }
        let z = self.pacote()?.ok_or("Este arquivo não existe mais")?;
        let e = z.by_name(caminho).map_err(|_| "Este arquivo não existe mais")?;
        let mut b = vec![];
        e.take(MAX_VER + 1).read_to_end(&mut b).map_err(|_| "Não consegui ler dentro do pacote")?;
        if b.len() as u64 > MAX_VER { Err(grande()) } else { Ok((b, None)) }
    }

    /// Como `bytes`, mas do que está no pacote lê só os primeiros `max`, sem recusar o que passa disso.
    fn comeco(&mut self, i: &Value, max: u64) -> Option<Vec<u8>> {
        let c = i["c"].as_str()?;
        if i["z"] != true {
            return self.bytes(c).ok().map(|x| x.0);
        }
        let mut b = vec![];
        self.pacote().ok()??.by_name(c).ok()?.take(max).read_to_end(&mut b).ok()?;
        Some(b)
    }

    /// Lê da raiz do pacote ou, em código-fonte, da pasta de recursos do Gradle.
    fn texto(&mut self, c: &str) -> Option<String> {
        let b = self.bytes(c).or_else(|_| self.bytes(&format!("src/main/resources/{c}"))).or_else(|_| self.bytes(&format!("src/main/templates/{c}")));
        String::from_utf8(b.ok()?.0).ok().map(|t| t.trim_start_matches('\u{feff}').to_string())
    }
}

impl Raiz {
    fn projetos(&self) -> PathBuf {
        self.0.join("Projetos")
    }

    pub(crate) fn projeto(&self, id: &str) -> R<PathBuf> {
        let p = dentro(&self.projetos(), id)?;
        if id.contains(['/', '\\']) || id.starts_with('.') || !p.is_dir() {
            return Err("Este projeto não está mais na pasta".into());
        }
        Ok(p)
    }

    fn ficha(&self, id: &str) -> R<(PathBuf, Option<Ficha>)> {
        let p = self.projeto(id)?;
        let f = fs::read(p.join(NOSSA).join("projeto.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).filter(|f: &Ficha| nome_de_original(&f.pacote));
        Ok((p, f))
    }

    pub fn abre(&self, origem: &Path) -> R<String> {
        let mut z = abre_zip(origem)?;
        let s = sha(origem)?;
        for i in fs::read_dir(self.projetos()).into_iter().flatten().flatten() {
            let id = i.file_name().to_string_lossy().into_owned();
            if self.ficha(&id).is_ok_and(|(_, f)| f.is_some_and(|f| f.sha == s)) {
                return Ok(id);
            }
        }
        if z.len() > MAX_ITENS {
            return Err("Este pacote tem arquivos demais".into());
        }
        let nome = nome_limpo(&origem.file_stem().unwrap_or_default().to_string_lossy());
        fs::create_dir_all(self.projetos()).map_err(e2s)?;
        // monta ao lado e só troca o nome no fim: um pacote com defeito não deixa projeto pela metade
        let obra = self.projetos().join(format!(".abrindo-{}-{}", std::process::id(), &s[..12]));
        let _ = fs::remove_dir_all(&obra);
        let r = Self::extrai(&mut z, &obra).and_then(|extraidos| {
            let ext = origem.extension().unwrap_or_default().to_string_lossy().to_lowercase();
            let pacote = format!("original.{}", if ext.is_empty() { "zip" } else { &ext });
            fs::create_dir_all(obra.join(NOSSA)).map_err(e2s)?;
            fs::copy(origem, obra.join(NOSSA).join(&pacote)).map_err(|_| "Não consegui copiar o original")?;
            let f = Ficha { pacote, sha: s, extraidos };
            fs::write(obra.join(NOSSA).join("projeto.json"), serde_json::to_vec(&f).map_err(e2s)?).map_err(e2s)?;
            let id = (1..).map(|n| if n == 1 { nome.clone() } else { format!("{nome} {n}") }).find(|n| !self.projetos().join(n).exists()).unwrap_or_default();
            fs::rename(&obra, self.projetos().join(&id)).map_err(|_| "Não consegui criar a pasta do projeto")?;
            Ok(id)
        });
        if r.is_err() {
            let _ = fs::remove_dir_all(&obra);
        }
        r
    }

    /// As classes ficam dentro do pacote: nomes como a.class e A.class não cabem juntos no Windows.
    fn extrai(z: &mut ZipArchive<BufReader<File>>, obra: &Path) -> R<Vec<String>> {
        let (mut vistos, mut feitos, mut resta) = (HashSet::new(), vec![], MAX_TOTAL);
        for i in 0..z.len() {
            let mut e = z.by_index(i).map_err(|_| "O pacote está com defeito ou protegido por senha")?;
            let n = e.name().to_string();
            if e.is_dir() || n.ends_with(".class") || n.starts_with('.') || oculto(&n) {
                continue;
            }
            let Ok(p) = dentro(obra, &n) else { continue };
            if !vistos.insert(n.to_lowercase()) || fs::create_dir_all(p.parent().unwrap_or(obra)).is_err() {
                continue;
            }
            let Ok(mut f) = File::create_new(&p) else { continue };
            let lidos = std::io::copy(&mut (&mut e).take(resta + 1), &mut f).map_err(|_| format!("Não consegui ler {n} dentro do pacote"))?;
            resta = resta.checked_sub(lidos).ok_or("Este pacote é grande demais")?;
            feitos.push(n);
        }
        Ok(feitos)
    }

    fn itens(&self, id: &str) -> R<Vec<Value>> {
        let (p, f) = self.ficha(id)?;
        let mut disco = vec![];
        anda(&p, &p, &mut disco)?;
        let mut m: BTreeMap<String, Value> = BTreeMap::new();
        if let Some(f) = f {
            let mut z = abre_zip(&p.join(NOSSA).join(&f.pacote))?;
            let ext: HashSet<_> = f.extraidos.iter().collect();
            for i in 0..z.len() {
                let Ok(e) = z.by_index_raw(i) else { continue };
                let n = e.name().to_string();
                if !e.is_dir() && !ext.contains(&n) {
                    let d = e.last_modified().map(|d| format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", d.year(), d.month(), d.day(), d.hour(), d.minute(), d.second()));
                    m.insert(n.clone(), json!({ "c": n, "t": e.size(), "d": d, "z": true }));
                }
            }
        }
        for (n, p) in disco {
            let Ok(d) = fs::metadata(&p) else { continue };
            m.insert(n.clone(), json!({ "c": n, "t": d.len(), "m": ms(d.modified()), "k": marca(&p) }));
        }
        Ok(m.into_values().collect())
    }

    fn leitor(&self, id: &str) -> R<Leitor> {
        let (pasta, ficha) = self.ficha(id)?;
        let real = pasta.canonicalize().ok();
        Ok(Leitor { pasta, ficha, zip: None, real })
    }

    fn bytes(&self, id: &str, caminho: &str) -> R<(Vec<u8>, Option<String>)> {
        self.leitor(id)?.bytes(caminho)
    }

    /// Nome, versão, loader e licença, lidos dos arquivos de identificação do mod.
    fn quem(&self, id: &str) -> Value {
        let Ok(mut le) = self.leitor(id) else { return Value::Null };
        let s = |v: &Value| v.as_str().map(String::from).or_else(|| v.as_array().map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ou ")));
        for (c, loader) in [("fabric.mod.json", "Fabric"), ("quilt.mod.json", "Quilt")] {
            if let Some(v) = le.texto(c).and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
                let q = &v["quilt_loader"];
                let nome = s(&v["name"]).or_else(|| s(&q["metadata"]["name"]));
                return json!({ "loader": loader, "id": s(&v["id"]).or_else(|| s(&q["id"])), "nome": nome, "versao": s(&v["version"]).or_else(|| s(&q["version"])), "mc": s(&v["depends"]["minecraft"]), "licenca": s(&v["license"]) });
            }
        }
        let toml = |le: &mut Leitor, c: &str| le.texto(c).and_then(|t| toml::from_str::<Value>(&t).ok());
        for (c, loader) in [("META-INF/neoforge.mods.toml", "NeoForge"), ("META-INF/mods.toml", "Forge")] {
            if let Some(v) = toml(&mut le, c) {
                let m = &v["mods"][0];
                let mid = s(&m["modId"]).unwrap_or_default();
                let mc = v["dependencies"][&mid].as_array().and_then(|d| d.iter().find(|d| d["modId"] == "minecraft")).and_then(|d| s(&d["versionRange"]));
                let mut ver = s(&m["version"]);
                if ver.as_deref().is_none_or(|x| x.contains("${")) {
                    ver = le.texto("META-INF/MANIFEST.MF").and_then(|t| t.lines().find_map(|l| l.strip_prefix("Implementation-Version:").map(|x| x.trim().to_string())));
                }
                return json!({ "loader": loader, "id": mid, "nome": s(&m["displayName"]), "versao": ver, "mc": mc, "licenca": s(&v["license"]) });
            }
        }
        if let Some(v) = toml(&mut le, "horizon-mod.toml") {
            // o nome da tabela pode mudar: procuro os campos na raiz e um nível abaixo
            let acha = |k: &str| s(&v[k]).or_else(|| ["mod", "package"].iter().find_map(|t| s(&v[*t][k])));
            return json!({ "loader": "Horizon", "id": acha("id"), "nome": acha("name"), "versao": acha("version"), "mc": Value::Null, "licenca": acha("license") });
        }
        if let Some(v) = le.texto("mcmod.info").and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
            let m = if v.is_array() { &v[0] } else { &v["modList"][0] };
            return json!({ "loader": "Forge antigo", "id": s(&m["modid"]), "nome": s(&m["name"]), "versao": s(&m["version"]), "mc": s(&m["mcversion"]), "licenca": Value::Null });
        }
        Value::Null
    }

    /// `antes` é a marca de quando a tela leu o arquivo. Vazio quer dizer que ele não existia.
    fn grava(&self, id: &str, caminho: &str, b: &[u8], antes: Option<&str>, forca: bool) -> R<Value> {
        let p = self.projeto(id)?;
        let dados = DADOS.contains(&caminho);
        if caminho.starts_with('.') && (!dados || forca) {
            return Err("Esta pasta é do JRUST".into());
        }
        if dados && (b.len() as u64 > MAX_VER || !serde_json::from_slice::<Value>(b).is_ok_and(|v| v.is_object())) {
            return Err("Não consegui salvar o arquivo".into());
        }
        let c = dentro(&p, caminho)?;
        confere(&p, &c)?;
        let atual = marca(&c);
        if !forca && atual.as_deref() != antes {
            if !dados && fs::read(&c).is_ok_and(|x| x == b) {
                return Ok(json!({ "k": atual }));
            }
            return Ok(json!({ "conflito": true }));
        }
        let pode = || {
            if dados && antes.is_none() {
                return c.symlink_metadata().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
            }
            forca || marca(&c) == atual
        };
        if !troca(&c, b, pode)? {
            return Ok(json!({ "conflito": true }));
        }
        Ok(json!({ "k": marca(&c) }))
    }

    /// Cria um pacote novo: o que não mudou é copiado como estava.
    fn gera(&self, id: &str) -> R<Value> {
        let (p, f) = self.ficha(id)?;
        let f = f.ok_or("Este projeto não veio de um pacote. Compile com o Gradle ou o Cargo")?;
        let origem = p.join(NOSSA).join(&f.pacote);
        let mut z = abre_zip(&origem)?;
        let mut disco = vec![];
        anda(&p, &p, &mut disco)?;
        let mut disco: BTreeMap<String, PathBuf> = disco.into_iter().collect();
        let ext: HashSet<&String> = f.extraidos.iter().collect();
        let nomes: Vec<(String, bool)> = (0..z.len()).filter_map(|i| z.by_index_raw(i).ok().map(|e| (e.name().to_string(), e.is_dir()))).collect();
        // primeiro descobre o que mudou: a assinatura só pode ficar se nada mudou
        let (mut novos, mut fora_) = (BTreeMap::new(), HashSet::new());
        for (n, dir) in &nomes {
            if *dir {
                continue;
            }
            match disco.remove(n) {
                Some(c) => {
                    let b = fs::read(&c).map_err(|_| format!("Não consegui ler {n}"))?;
                    let mut velho = vec![];
                    z.by_name(n).map_err(e2s)?.read_to_end(&mut velho).map_err(e2s)?;
                    if b != velho {
                        novos.insert(n.clone(), b);
                    }
                }
                None if ext.contains(n) => {
                    fora_.insert(n.clone());
                }
                None => {}
            }
        }
        let mudou = novos.len() + fora_.len() + disco.len();
        let assina = |n: &str| {
            let u = n.to_uppercase();
            u.starts_with("META-INF/") && u.matches('/').count() == 1 && [".SF", ".RSA", ".DSA", ".EC"].iter().any(|x| u.ends_with(x))
        };
        let assinado = mudou > 0 && nomes.iter().any(|(n, _)| assina(n));
        let pasta = self.0.join("Gerados");
        fs::create_dir_all(&pasta).map_err(e2s)?;
        let tipo = origem.extension().unwrap_or_default().to_string_lossy().into_owned();
        let (parte, arq) = temporario(&pasta)?;
        let r = (|| -> R<()> {
            let op = SimpleFileOptions::default().large_file(false);
            let mut w = ZipWriter::new(BufWriter::new(arq));
            for (i, (n, _)) in nomes.iter().enumerate() {
                if fora_.contains(n) || (assinado && assina(n)) {
                    continue;
                }
                if let Some(b) = novos.get(n) {
                    w.start_file(n.as_str(), op).map_err(e2s)?;
                    w.write_all(b).map_err(e2s)?;
                } else {
                    w.raw_copy_file(z.by_index_raw(i).map_err(e2s)?).map_err(e2s)?;
                }
            }
            for (n, c) in &disco {
                w.start_file(n.as_str(), op).map_err(e2s)?;
                std::io::copy(&mut File::open(c).map_err(e2s)?, &mut w).map_err(e2s)?;
            }
            w.finish().map_err(e2s)?.flush().map_err(e2s)?;
            abre_zip(&parte)?;
            Ok(())
        })();
        let sai = match r.and_then(|_| poe_novo(&parte, &pasta, &format!("{id}-editado"), &tipo)) {
            Ok(s) => s,
            Err(e) => {
                let _ = fs::remove_file(&parte);
                return Err(format!("Não consegui gerar o pacote: {e}"));
            }
        };
        Ok(json!({ "arquivo": sai.to_string_lossy(), "nome": sai.file_name().unwrap_or_default().to_string_lossy(), "mudou": mudou, "assinatura": assinado }))
    }
}

impl Raiz {
    /// Tudo o que está no projeto, com o pacote aberto uma vez só. Classes entram sem conteúdo: só o nome importa.
    fn conteudo(&self, id: &str, max: u64) -> R<converte::Arquivos> {
        let mut resta = max;
        let mut cabe = |b: &[u8]| -> R<()> {
            resta = resta.checked_sub(b.len() as u64).ok_or("Este mod é grande demais para converter")?;
            Ok(())
        };
        let (p, f) = self.ficha(id)?;
        let so_nome = |n: &str| [".class", ".java", ".kt", ".jar"].iter().any(|e| n.ends_with(e));
        let mut m = converte::Arquivos::new();
        if let Some(f) = f {
            let mut z = abre_zip(&p.join(NOSSA).join(&f.pacote))?;
            let ext: HashSet<_> = f.extraidos.into_iter().collect();
            for i in 0..z.len() {
                let Ok(e) = z.by_index(i) else { continue };
                let n = e.name().to_string();
                if e.is_dir() || ext.contains(&n) {
                    continue;
                }
                let mut b = vec![];
                if !so_nome(&n) {
                    e.take(converte::MAX_ARQ + 1).read_to_end(&mut b).map_err(|_| format!("Não consegui ler {n}"))?;
                }
                cabe(&b)?;
                m.insert(n, (b.len() as u64 <= converte::MAX_ARQ).then_some(b));
            }
        }
        let mut disco = vec![];
        anda(&p, &p, &mut disco)?;
        for (n, c) in disco {
            let mut b = vec![];
            if !so_nome(&n) {
                File::open(&c).and_then(|a| a.take(converte::MAX_ARQ + 1).read_to_end(&mut b)).map_err(|_| format!("Não consegui ler {n}"))?;
            }
            cabe(&b)?;
            m.insert(n, (b.len() as u64 <= converte::MAX_ARQ).then_some(b));
        }
        Ok(m)
    }

    /// Cria um .hmod com o que dá para levar do mod Java. Sem conteúdo para levar, não cria arquivo e só devolve o relatório.
    /// Com `codigo`, o pacote leva também o Rust que o tradutor gerou.
    fn hmod(&self, id: &str, codigo: Option<(&traduz::Traduzido, &converte::Alvo)>) -> R<Value> {
        let q = self.quem(id);
        if q["loader"] == "Horizon" {
            return Err("Este mod já é do Horizon".into());
        }
        let mut s = converte::converte(&q, &self.conteudo(id, converte::MAX_TUDO as u64)?)?;
        let recursos = s.arquivos.keys().filter(|c| !c.starts_with("data/") && *c != "horizon-mod.toml").count();
        let mut jogo = None;
        if let Some((t, a)) = codigo {
            if let Some(c) = t.para_horizon(&s.id, q["nome"].as_str().filter(|n| !n.is_empty()).unwrap_or(&s.id), &s.itens) {
                converte::com_codigo(&mut s, c, a)?;
                jogo = Some(&a.jogo);
            }
        }
        let mut arquivo = None;
        if s.tem_conteudo() || jogo.is_some() {
            let pasta = self.0.join("Gerados");
            fs::create_dir_all(&pasta).map_err(e2s)?;
            let mut w = ZipWriter::new(std::io::Cursor::new(vec![]));
            for (n, b) in &s.arquivos {
                w.start_file(n.as_str(), SimpleFileOptions::default()).map_err(e2s)?;
                w.write_all(b).map_err(e2s)?;
            }
            let b = w.finish().map_err(e2s)?.into_inner();
            let (parte, mut f) = temporario(&pasta)?;
            let r = f.write_all(&b).map_err(|_| "Não consegui salvar o arquivo".to_string());
            drop(f);
            arquivo = Some(r.and_then(|_| poe_novo(&parte, &pasta, &s.id, "hmod")).inspect_err(|_| { let _ = fs::remove_file(&parte); })?);
        }
        Ok(json!({
            "arquivo": arquivo.as_ref().map(|a| a.to_string_lossy()), "nome": arquivo.as_ref().and_then(|a| a.file_name()).map(|n| n.to_string_lossy()),
            "id": s.id, "blocos": s.blocos.len(), "itens": s.itens.len(), "dados": s.dados,
            "recursos": recursos, "jogo": jogo,
            "fora": s.fora.iter().take(500).collect::<Vec<_>>(), "nfora": s.fora.len(),
            "classes": s.classes.iter().take(500).collect::<Vec<_>>(), "nclasses": s.classes.len(), "avisos": s.avisos, "licenca": q["licenca"]
        }))
    }
}

/// Linhas de um arquivo que têm o texto `q`, já em minúsculas.
fn acha_em(n: &str, c: &Path, q: &str) -> Vec<Value> {
    if fs::metadata(c).map_or(true, |m| m.len() > 4 << 20) {
        return vec![];
    }
    let Some((t, _)) = fs::read(c).ok().and_then(|b| le_texto(&b)).filter(|(t, _)| t.to_lowercase().contains(q)) else { return vec![] };
    t.lines().enumerate().filter(|(_, x)| x.to_lowercase().contains(q)).take(500).map(|(i, x)| json!({ "c": n, "l": i + 1, "t": x.trim().chars().take(200).collect::<String>() })).collect()
}

/// Copia uma pasta inteira. Atalhos e junções ficam de fora.
fn copia(de: &Path, para: &Path, topo: &[&str], conta: &mut (usize, u64)) -> R<()> {
    fs::create_dir_all(para).map_err(|_| "Não consegui criar a pasta")?;
    for i in fs::read_dir(de).map_err(|_| format!("Não consegui ler {}", de.display()))? {
        let i = i.map_err(e2s)?;
        let (n, t) = (i.file_name(), i.file_type().map_err(e2s)?);
        if topo.iter().any(|x| n.eq_ignore_ascii_case(x)) {
            continue;
        }
        if t.is_dir() {
            copia(&i.path(), &para.join(n), &[], conta)?;
        } else if t.is_file() {
            conta.0 += 1;
            conta.1 += fs::copy(i.path(), para.join(&n)).map_err(|_| format!("Não consegui copiar {}", i.path().display()))?;
            if conta.0 > MAX_ITENS || conta.1 > MAX_TOTAL {
                return Err("Esta pasta é grande demais".into());
            }
        }
    }
    Ok(())
}

/// Gestão dos projetos. Apagar leva para a Lixeira do JRUST; só esvaziar remove do disco.
impl Raiz {
    fn livre(&self, nome: &str) -> String {
        (1..).map(|n| if n == 1 { nome.to_string() } else { format!("{nome} {n}") }).find(|n| !self.projetos().join(n).exists()).unwrap_or_default()
    }

    fn lixo(&self, chave: &str) -> R<PathBuf> {
        let p = dentro(&self.0.join("Lixeira"), chave)?;
        let ok = !chave.contains(['/', '\\']) && p.symlink_metadata().is_ok_and(|m| m.is_dir());
        if ok { Ok(p) } else { Err("Este projeto não está mais na lixeira".into()) }
    }

    fn lixeira(&self) -> Vec<Value> {
        let mut l: Vec<Value> = fs::read_dir(self.0.join("Lixeira")).into_iter().flatten().flatten().filter_map(|i| {
            let c = i.file_name().to_string_lossy().into_owned();
            let (id, q) = c.rsplit_once('~')?;
            Some(json!({ "chave": c, "id": id, "quando": q.parse::<u64>().ok()? }))
        }).collect();
        l.sort_by_key(|v| std::cmp::Reverse(v["quando"].as_u64()));
        l
    }

    fn apaga(&self, id: &str) -> R<String> {
        let p = self.projeto(id)?;
        let lx = self.0.join("Lixeira");
        fs::create_dir_all(&lx).map_err(e2s)?;
        let chave = format!("{id}~{}", ms(Ok(std::time::SystemTime::now())));
        fs::rename(p, lx.join(&chave)).map_err(|_| "Feche os programas que usam esta pasta e tente de novo")?;
        Ok(chave)
    }

    fn restaura(&self, chave: &str) -> R<String> {
        let p = self.lixo(chave)?;
        let id = self.livre(chave.rsplit_once('~').ok_or("Item inválido")?.0);
        fs::create_dir_all(self.projetos()).map_err(e2s)?;
        fs::rename(p, self.projetos().join(&id)).map_err(|_| "Não consegui restaurar o projeto")?;
        Ok(id)
    }

    fn renomeia(&self, id: &str, novo: &str) -> R<String> {
        let (p, n) = (self.projeto(id)?, nome_limpo(novo.trim()));
        if n == id {
            return Ok(n);
        }
        let d = self.projetos().join(&n);
        if d.exists() && !n.eq_ignore_ascii_case(id) {
            return Err(format!("Já existe um projeto chamado {n}"));
        }
        fs::rename(p, d).map_err(|_| "Feche os programas que usam esta pasta e tente de novo")?;
        Ok(n)
    }

    /// Copia para uma pasta provisória e só troca o nome no fim.
    fn traz_pasta(&self, de: &Path, nome: &str, topo: &[&str]) -> R<String> {
        fs::create_dir_all(self.projetos()).map_err(e2s)?;
        let real = de.canonicalize().map_err(|_| "Não encontrei esta pasta")?;
        if self.projetos().canonicalize().map_err(e2s)?.starts_with(&real) {
            return Err("Esta pasta contém os projetos do JRUST. Escolha a pasta de um mod só".into());
        }
        let obra = self.projetos().join(format!(".copiando-{}-{}", std::process::id(), ms(Ok(std::time::SystemTime::now()))));
        let r = copia(de, &obra, topo, &mut (0, 0)).and_then(|_| {
            if !obra.join(NOSSA).join("projeto.json").is_file() {
                fs::create_dir_all(obra.join(NOSSA)).and_then(|_| fs::write(obra.join(FONTE), de.to_string_lossy().as_bytes())).map_err(e2s)?;
            }
            // a cópia é outro projeto: não continua ligada ao repositório do original
            let _ = fs::remove_file(obra.join(NOSSA).join("github.json"));
            // o Java guardado só vale se foi este programa que reconstruiu
            let _ = fs::remove_dir_all(obra.join(NOSSA).join("java"));
            let id = self.livre(&nome_limpo(nome));
            fs::rename(&obra, self.projetos().join(&id)).map_err(|_| "Não consegui criar a pasta do projeto")?;
            Ok(id)
        });
        if r.is_err() {
            let _ = fs::remove_dir_all(&obra);
        }
        r
    }

    /// Pacote do estado atual, pronto para a pasta de teste `para`.
    pub(crate) fn pacote_de_teste(&self, id: &str, para: &Path, loader: &str) -> R<PathBuf> {
        let sai = para.join("em-teste.tmp");
        if self.ficha(id)?.1.is_some() {
            let g = self.gera(id)?;
            fs::rename(g["arquivo"].as_str().unwrap_or_default(), &sai).map_err(|_| "Não consegui copiar o mod para a instância")?;
            return Ok(sai);
        }
        // código-fonte: vale o .jar que a compilação deixou para este loader
        let novo = crate::compila::jar_para(&self.projeto(id)?, loader)?;
        fs::copy(novo, &sai).map(|_| sai).map_err(|_| "Não consegui copiar o mod para a instância".into())
    }

    fn novo(&self, nome: &str, arquivos: &BTreeMap<String, String>) -> R<String> {
        let id = nome_limpo(nome.trim());
        let p = self.projetos().join(&id);
        if p.exists() {
            return Err(format!("Já existe um projeto chamado {id}"));
        }
        for (c, t) in arquivos {
            grava_inteiro(&dentro(&p, c)?, t.as_bytes())?;
        }
        grava_inteiro(&p.join(FONTE), b"novo")?;
        Ok(id)
    }

    fn arquivo(&self, id: &str, c: &str) -> R<(PathBuf, PathBuf)> {
        let p = self.projeto(id)?;
        if c.split(['/', '\\']).next().is_some_and(|x| x.eq_ignore_ascii_case(NOSSA)) {
            return Err("Esta pasta é do JRUST".into());
        }
        let a = dentro(&p, c)?;
        confere(&p, &a)?;
        Ok((p, a))
    }

    fn move_arq(&self, id: &str, de: &str, para: &str) -> R<()> {
        let ((_, a), (_, b)) = (self.arquivo(id, de)?, self.arquivo(id, para)?);
        if !a.is_file() {
            return Err("Este arquivo só existe dentro do pacote".into());
        }
        if b.exists() && !de.eq_ignore_ascii_case(para) {
            return Err(format!("Já existe {para}"));
        }
        fs::create_dir_all(b.parent().unwrap_or(&b)).map_err(e2s)?;
        fs::rename(a, b).map_err(|_| "Não consegui renomear o arquivo".into())
    }

    fn tira(&self, id: &str, c: &str) -> R<String> {
        let (p, a) = self.arquivo(id, c)?;
        if !a.is_file() {
            return Err("Este arquivo só existe dentro do pacote".into());
        }
        let chave = ms(Ok(std::time::SystemTime::now())).to_string();
        let d = dentro(&p.join(NOSSA).join("lixeira").join(&chave), c)?;
        fs::create_dir_all(d.parent().unwrap_or(&d)).map_err(e2s)?;
        fs::rename(a, d).map_err(|_| "Não consegui apagar o arquivo")?;
        Ok(chave)
    }

    fn devolve(&self, id: &str, chave: &str, c: &str) -> R<()> {
        let (p, a) = self.arquivo(id, c)?;
        if a.exists() || !chave.chars().all(|x| x.is_ascii_digit()) {
            return Err(format!("Já existe {c}"));
        }
        fs::create_dir_all(a.parent().unwrap_or(&a)).map_err(e2s)?;
        fs::rename(dentro(&p.join(NOSSA).join("lixeira").join(chave), c)?, a).map_err(|_| "Não consegui trazer o arquivo de volta".into())
    }

    /// Procura um texto em todos os arquivos de texto do projeto.
    fn busca(&self, id: &str, q: &str) -> R<Vec<Value>> {
        let p = self.projeto(id)?;
        let (mut l, mut sai, q) = (vec![], vec![], q.to_lowercase());
        anda(&p, &p, &mut l)?;
        l.sort();
        for lote in l.chunks(512) {
            sai.extend(em_paralelo(lote, 16, |p| p.iter().flat_map(|(n, c)| acha_em(n, c, &q)).collect()));
            if sai.len() >= 500 {
                sai.truncate(500);
                break;
            }
        }
        Ok(sai)
    }
}

#[tauri::command]
pub async fn pr_apaga(id: String, raiz: State<'_, Raiz>) -> R<String> {
    let r = raiz.inner().clone();
    fora(move || r.apaga(&id)).await
}

#[tauri::command]
pub async fn pr_restaura(chave: String, raiz: State<'_, Raiz>) -> R<String> {
    let r = raiz.inner().clone();
    fora(move || r.restaura(&chave)).await
}

/// Remove do disco um projeto que já está na lixeira.
#[tauri::command]
pub async fn pr_esvazia(chave: String, raiz: State<'_, Raiz>) -> R<()> {
    let r = raiz.inner().clone();
    fora(move || fs::remove_dir_all(r.lixo(&chave)?).map_err(|_| "Não consegui apagar tudo. Feche os programas que usam a pasta".into())).await
}

#[tauri::command]
pub async fn pr_renomeia(id: String, novo: String, raiz: State<'_, Raiz>) -> R<String> {
    let r = raiz.inner().clone();
    fora(move || r.renomeia(&id, &novo)).await
}

#[tauri::command]
pub async fn pr_duplica(id: String, raiz: State<'_, Raiz>) -> R<String> {
    let r = raiz.inner().clone();
    fora(move || r.traz_pasta(&r.projeto(&id)?, &format!("{id} cópia"), &[])).await
}

/// Sem `caminho`, abre a escolha de pasta. Devolve vazio se a pessoa cancelar.
#[tauri::command]
pub async fn pr_importa(caminho: Option<String>, app: AppHandle, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || {
        let de = match caminho {
            Some(c) => PathBuf::from(c),
            None => match app.dialog().file().set_title("Pasta do código-fonte").blocking_pick_folder() {
                Some(f) => f.into_path().map_err(e2s)?,
                None => return Ok(Value::Null),
            },
        };
        let nome = de.file_name().ok_or("Escolha a pasta de um mod")?.to_string_lossy().into_owned();
        detalhe(&r, &r.traz_pasta(&de, &nome, &SAIDAS)?)
    })
    .await
}

/// Sem os scripts, por falta de internet ou de versão do loader, o projeto é criado assim mesmo e `aviso` diz o motivo.
pub(crate) fn novo_com_scripts(r: &Raiz, nome: &str, arquivos: &BTreeMap<String, String>, scripts: Option<R<modelo::Arquivos>>) -> R<Value> {
    let id = r.novo(nome, arquivos)?;
    let (scripts, aviso) = match scripts {
        Some(Ok(l)) => (l, None),
        Some(Err(e)) => (vec![], Some(e)),
        None => (vec![], None),
    };
    let p = r.projeto(&id)?;
    for (c, b) in scripts {
        grava_inteiro(&dentro(&p, c)?, &b)?;
    }
    let mut v = detalhe(r, &id)?;
    v["aviso"] = json!(aviso);
    Ok(v)
}

#[tauri::command]
pub async fn pr_novo(nome: String, arquivos: BTreeMap<String, String>, modelo: Option<modelo::Pedido>, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || novo_com_scripts(&r, &nome, &arquivos, modelo.map(|m| modelo::scripts(&m, modelo::busca)))).await
}

#[tauri::command]
pub async fn pr_move(id: String, de: String, para: String, raiz: State<'_, Raiz>) -> R<()> {
    let r = raiz.inner().clone();
    fora(move || r.move_arq(&id, &de, &para)).await
}

#[tauri::command]
pub async fn pr_tira(id: String, caminho: String, raiz: State<'_, Raiz>) -> R<String> {
    let r = raiz.inner().clone();
    fora(move || r.tira(&id, &caminho)).await
}

#[tauri::command]
pub async fn pr_devolve(id: String, chave: String, caminho: String, raiz: State<'_, Raiz>) -> R<()> {
    let r = raiz.inner().clone();
    fora(move || r.devolve(&id, &chave, &caminho)).await
}

#[tauri::command]
pub async fn pr_busca(id: String, q: String, raiz: State<'_, Raiz>) -> R<Vec<Value>> {
    let r = raiz.inner().clone();
    fora(move || r.busca(&id, &q)).await
}

/// Procura um programa no PATH, com as terminações do Windows.
pub(crate) fn acha(nome: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).filter(|p| p.is_absolute()).flat_map(|p| ["exe", "cmd", "bat"].map(|x| p.join(format!("{nome}.{x}")))).find(|p| p.is_file())
}

pub(crate) fn sem_janela(c: &mut std::process::Command) -> &mut std::process::Command {
    use std::os::windows::process::CommandExt;
    c.creation_flags(0x0800_0000)
}

fn vscode() -> Option<PathBuf> {
    let fixos = [("LOCALAPPDATA", r"Programs\Microsoft VS Code\Code.exe"), ("ProgramFiles", r"Microsoft VS Code\Code.exe")];
    fixos.iter().filter_map(|(v, p)| Some(PathBuf::from(std::env::var_os(v)?).join(p))).find(|p| p.is_file()).or_else(|| {
        let c = acha("code")?.parent()?.parent()?.join("Code.exe");
        c.is_file().then_some(c)
    })
}

pub(crate) fn no_vscode(pasta: &Path, arquivo: Option<&Path>) -> R<()> {
    let mut c = std::process::Command::new(vscode().ok_or("O VS Code não está instalado neste PC")?);
    c.arg(pasta).args(arquivo).env_remove("ELECTRON_RUN_AS_NODE");
    c.spawn().map(|_| ()).map_err(|_| "Não consegui abrir o VS Code".into())
}

/// Procura um programa do Java: `javap` só vem no JDK, `java` vem em qualquer um.
pub(crate) fn do_java(nome: &str) -> Option<PathBuf> {
    let bin = format!(r"bin\{nome}.exe");
    let casa = std::env::var_os("JAVA_HOME").map(|p| PathBuf::from(p).join(&bin)).filter(|p| p.is_file());
    casa.or_else(|| acha(nome)).or_else(|| {
        let pf = PathBuf::from(std::env::var_os("ProgramFiles")?);
        ["Java", "Eclipse Adoptium", "Microsoft", "Zulu"].iter().flat_map(|d| fs::read_dir(pf.join(d)).into_iter().flatten().flatten()).map(|i| i.path().join(&bin)).filter(|p| p.is_file()).max()
    })
}

fn detalhe(r: &Raiz, id: &str) -> R<Value> {
    // "fonte" muda a cada importação e continua igual ao renomear: a tela guarda com ele a permissão de compilar
    Ok(json!({ "id": id, "fonte": marca(&r.projeto(id)?.join(FONTE)), "pasta": r.projeto(id)?.to_string_lossy(), "quem": r.quem(id), "pacote": r.ficha(id)?.1.map(|f| f.pacote), "itens": r.itens(id)?, "vscode": vscode().is_some() }))
}

#[tauri::command]
pub async fn pr_escolhe(app: AppHandle, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || {
        let Some(f) = app.dialog().file().set_title("Abrir um mod").add_filter("Mods e pacotes", &["jar", "hmod", "hnmod", "zip", "mrpack", "litemod", "mcpack", "mcaddon"]).add_filter("Código e textos", &["java", "kt", "rs", "py", "js", "ts", "lua", "json", "toml", "yml", "yaml", "xml", "txt", "md", "lang", "properties", "cfg", "ini", "mcfunction", "gradle", "sh", "bat", "ps1", "vsh", "fsh", "glsl"]).add_filter("Todos os arquivos", &["*"]).blocking_pick_file() else {
            return Ok(Value::Null);
        };
        let c = f.into_path().map_err(e2s)?;
        abre_caminho(&r, &c)
    })
    .await
}

/// Script ou texto solto vira um projeto novo com uma cópia dele.
fn avulso(r: &Raiz, c: &Path) -> R<Option<(String, String)>> {
    if fs::metadata(c).map_or(true, |m| m.len() > 16 << 20) {
        return Ok(None);
    }
    if c.extension().is_some_and(|e| ["jar", "hmod", "hnmod", "zip", "mrpack", "litemod", "mcpack", "mcaddon"].iter().any(|x| e.eq_ignore_ascii_case(x))) {
        return Ok(None);
    }
    let b = fs::read(c).map_err(|_| "Não consegui ler o arquivo")?;
    let (Some(_), Some(nome)) = (le_texto(&b), c.file_name().and_then(|n| n.to_str())) else { return Ok(None) };
    let id = r.novo(&r.livre(&nome_limpo(nome)), &BTreeMap::new())?;
    grava_inteiro(&dentro(&r.projeto(&id)?, nome)?, &b)?;
    Ok(Some((id, nome.into())))
}

fn abre_caminho(r: &Raiz, c: &Path) -> R<Value> {
    // um formato desconhecido segue para os plugins de leitura
    if abre_zip(c).is_err() && c.is_file() {
        return match avulso(r, c)? {
            Some((id, nome)) => detalhe(r, &id).map(|mut d| {
                d["avulso"] = nome.into();
                d
            }),
            None => Ok(json!({ "desconhecido": c.to_string_lossy() })),
        };
    }
    let id = r.abre(c)?;
    detalhe(r, &id)
}

#[tauri::command]
pub async fn pr_abre(caminho: String, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || abre_caminho(&r, Path::new(&caminho))).await
}

/// Linha da tabela de projetos. `Err` é uma pasta sem pacote nem marca de código-fonte.
fn ve_projeto(r: &Raiz, id: &str) -> Option<Result<Value, String>> {
    let (p, f) = r.ficha(id).ok()?;
    let tipo = match &f {
        Some(f) => f.pacote.rsplit('.').next()?.to_string(),
        None if p.join(FONTE).is_file() => "fonte".into(),
        None => return Some(Err(id.into())),
    };
    let arq = anda_com(&p).unwrap_or_default();
    let quando = arq.iter().map(|(_, m)| ms(m.modified())).max().unwrap_or(0);
    let tam: u64 = arq.iter().map(|(_, m)| m.len()).sum();
    Some(Ok(json!({ "id": id, "tipo": tipo, "quando": quando, "tam": tam, "n": arq.len(), "quem": r.quem(id), "pasta": p.to_string_lossy() })))
}

#[tauri::command]
pub async fn pr_lista(raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || {
        let nomes: Vec<String> = fs::read_dir(r.projetos()).into_iter().flatten().flatten().map(|i| i.file_name().to_string_lossy().into_owned()).collect();
        // `Err` guarda as pastas do projeto de exemplo, que não vieram de um pacote
        let lidos = em_paralelo(&nomes, 1, |p| p.iter().filter_map(|id| ve_projeto(&r, id)).collect());
        let (mut l, mut ex) = (vec![], vec![]);
        for x in lidos {
            match x {
                Ok(v) => l.push(v),
                Err(n) => ex.push(n),
            }
        }
        l.sort_by_key(|v| std::cmp::Reverse(v["quando"].as_u64()));
        Ok(json!({ "lixeira": r.lixeira(), "exemplos": ex, "projetos": l, "pasta": r.0.to_string_lossy() }))
    })
    .await
}

#[tauri::command]
pub async fn pr_ve(id: String, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || detalhe(&r, &id)).await
}

/// Separa o que foi arrastado para a janela: pacote, pasta de plugin ou arquivo solto.
#[tauri::command]
pub async fn pr_solto(caminhos: Vec<String>) -> R<Vec<Value>> {
    fora(move || {
        Ok(caminhos.iter().map(|c| {
            let p = Path::new(c);
            let tipo = if p.is_dir() {
                if p.join("plugin.json").is_file() { "plugin" } else { "pasta" }
            } else if abre_zip(p).is_ok() { "pacote" } else { "arquivo" };
            json!({ "caminho": c, "nome": p.file_name().unwrap_or_default().to_string_lossy(), "tipo": tipo })
        }).collect())
    })
    .await
}

/// Copia um arquivo solto para dentro do projeto, sem passar por cima de outro.
#[tauri::command]
pub async fn pr_traz(id: String, origem: String, destino: String, raiz: State<'_, Raiz>) -> R<()> {
    let r = raiz.inner().clone();
    fora(move || traz(&r, &id, Path::new(&origem), &destino)).await
}

fn traz(r: &Raiz, id: &str, origem: &Path, destino: &str) -> R<()> {
    if destino.starts_with('.') {
        return Err("Esta pasta é do JRUST".into());
    }
    let p = r.projeto(id)?;
    let c = dentro(&p, destino)?;
    confere(&p, &c)?;
    if c.exists() {
        return Err(format!("Já existe {destino} no mod"));
    }
    fs::create_dir_all(c.parent().unwrap_or(&c)).map_err(|_| "Não consegui criar a pasta")?;
    fs::copy(origem, &c).map(|_| ()).map_err(|_| "Não consegui copiar o arquivo".into())
}

/// Resumo curto da pasta: a tela só relê tudo quando ele muda.
#[tauri::command]
pub async fn pr_marca(id: String, raiz: State<'_, Raiz>) -> R<String> {
    let r = raiz.inner().clone();
    fora(move || {
        resumo_da_pasta(&r.projeto(&id)?)
    })
    .await
}

fn resumo_da_pasta(p: &Path) -> R<String> {
    let mut l = vec![];
    anda(p, p, &mut l)?;
    l.sort();
    // pergunta a cada arquivo: a listagem da pasta atrasa enquanto outro programa grava
    let marcas = em_paralelo(&l, 32, |x| x.iter().map(|(_, c)| marca(c).unwrap_or_default()).collect());
    let mut s = Sha256::new();
    for ((n, _), m) in l.iter().zip(marcas) {
        s.update(n.as_bytes());
        s.update(m.as_bytes());
    }
    Ok(s.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect())
}

#[tauri::command]
pub async fn pr_le(id: String, caminho: String, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || {
        let (b, k) = r.bytes(&id, &caminho)?;
        Ok(match le_texto(&b) {
            Some((t, enc)) => json!({ "texto": t, "enc": enc, "k": k }),
            None => json!({ "b64": B64.encode(b), "k": k }),
        })
    })
    .await
}

#[tauri::command]
pub async fn pr_grava(id: String, caminho: String, texto: Option<String>, enc: Option<String>, b64: Option<String>, antes: Option<String>, forca: bool, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || {
        if DADOS.contains(&caminho.as_str()) && texto.is_none() {
            return Err("Nada para salvar".into());
        }
        let b = match (texto, b64) {
            (Some(t), _) => codifica(&t, enc.as_deref().unwrap_or("UTF-8"))?,
            (_, Some(b)) => B64.decode(b).map_err(|_| "Imagem inválida")?,
            _ => return Err("Nada para salvar".into()),
        };
        r.grava(&id, &caminho, &b, antes.as_deref(), forca)
    })
    .await
}

/// Põe na pasta os arquivos do projeto de exemplo que ainda não estão lá.
#[tauri::command]
pub async fn pr_exemplo(nome: String, raiz: State<'_, Raiz>) -> R<String> {
    let r = raiz.inner().clone();
    fora(move || {
        let id = nome_limpo(&nome);
        fs::create_dir_all(r.projetos().join(&id)).map_err(|_| "Não consegui criar a pasta do projeto")?;
        Ok(id)
    })
    .await
}

#[tauri::command]
pub async fn pr_gera(id: String, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || r.gera(&id)).await
}

/// Converte o mod Java aberto em um .hmod novo e diz o que ficou de fora.
#[tauri::command]
pub async fn pr_hmod(id: String, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || r.hmod(&id, None)).await
}

/// Campos e métodos de uma classe, com o javap do JDK instalado.
#[tauri::command]
pub async fn pr_classe(id: String, caminho: String, bytecode: bool, raiz: State<'_, Raiz>) -> R<String> {
    let r = raiz.inner().clone();
    fora(move || classe(&r, &id, &caminho, bytecode)).await
}

fn classe(r: &Raiz, id: &str, caminho: &str, bytecode: bool) -> R<String> {
    let j = do_java("javap").ok_or("Para ver o que há em uma classe, instale um JDK. Só o Java comum não basta")?;
    let (b, _) = r.bytes(id, caminho)?;
    let t = std::env::temp_dir().join(format!("jrust-{}-{:?}.class", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    fs::write(&t, b).map_err(e2s)?;
    let s = sem_janela(std::process::Command::new(j).args(["-J-Dstdout.encoding=UTF-8", "-J-Dfile.encoding=UTF-8", "-p", "-constants"]).args(bytecode.then_some("-c")).arg(&t)).output();
    let _ = fs::remove_file(&t);
    let s = s.map_err(|_| "Não consegui abrir o javap")?;
    if !s.status.success() {
        return Err("O javap não conseguiu ler esta classe".into());
    }
    Ok(String::from_utf8_lossy(&s.stdout).replace("\r\n", "\n"))
}

/// Quem usa quem dentro do mod, por pasta: [pasta usada, pasta que usa, quantas vezes].
#[tauri::command]
pub async fn pr_mapa(id: String, raiz: State<'_, Raiz>) -> R<Vec<(String, String, u32)>> {
    let r = raiz.inner().clone();
    fora(move || ligacoes(&r, &id)).await
}

/// Modelos e animações do mod, reconhecidos pelo conteúdo: [caminho, tipo].
#[tauri::command]
pub async fn pr_modelos(id: String, raiz: State<'_, Raiz>) -> R<Vec<(String, &'static str)>> {
    let r = raiz.inner().clone();
    fora(move || modelos(&r, &id)).await
}

fn tipo_modelo(c: &str, b: &[u8]) -> Option<&'static str> {
    let tem = |k: &str| b.windows(k.len()).any(|w| w == k.as_bytes());
    let campo = |k: &str| tem(&format!("\"{k}\""));
    let m = c.to_ascii_lowercase();
    if m.ends_with(".class") || m.ends_with(".java") {
        let define = ["AnimationDefinition", "KeyframeAnimations", "class_7184"].iter().any(|k| tem(k));
        // nomes legíveis, do Forge e do Fabric
        let move_se = || ["setupAnim", "m_6973_", "method_2819"].iter().any(|k| tem(k)) && (tem("ModelPart") || tem("class_630"));
        return (define || move_se()).then_some("cod");
    }
    if m.ends_with(".mcmeta") {
        return campo("animation").then_some("tex");
    }
    if campo("elements") && (campo("outliner") || campo("resolution")) {
        Some("bb")
    } else if campo("minecraft:geometry") || (tem("\"geometry.") && campo("bones")) {
        Some("geo")
    } else if campo("animations") && (campo("bones") || campo("keyframes")) {
        Some("anim")
    } else if (campo("elements") && campo("from")) || ((m.contains("/models/") || m.starts_with("models/")) && (campo("parent") || campo("textures"))) {
        Some("bloco")
    } else if m.ends_with(".bbmodel") {
        Some("bb")
    } else if m.ends_with(".geo.json") {
        Some("geo")
    } else if m.ends_with(".animation.json") || m.ends_with(".animations.json") {
        Some("anim")
    } else {
        None
    }
}

/// Os arquivos escolhidos por `serve`, na ordem, até somarem `limite` bytes. Do pacote, cada um conta no máximo `cada`.
fn ate_o_limite(itens: &[Value], limite: u64, cada: u64, serve: impl Fn(&str) -> bool) -> Vec<&Value> {
    let mut lido = 0;
    let mut l = vec![];
    for i in itens {
        if !i["c"].as_str().is_some_and(&serve) {
            continue;
        }
        if lido > limite {
            break;
        }
        let t = i["t"].as_u64().unwrap_or(0);
        lido += if i["z"] == true { t.min(cada) } else if t > MAX_VER { 0 } else { t };
        l.push(i);
    }
    l
}

fn modelos(r: &Raiz, id: &str) -> R<Vec<(String, &'static str)>> {
    let itens = r.itens(id)?;
    let l = ate_o_limite(&itens, 512 << 20, MAX_VER, |c| {
        let m = c.to_ascii_lowercase();
        [".json", ".bbmodel", ".mcmeta", ".class", ".java"].iter().any(|e| m.ends_with(e))
    });
    Ok(em_paralelo(&l, 64, |p| {
        let Ok(mut le) = r.leitor(id) else { return vec![] };
        p.iter().filter_map(|i| {
            let c = i["c"].as_str()?;
            tipo_modelo(c, &le.comeco(i, MAX_VER)?).map(|t| (c.to_string(), t))
        }).collect()
    }))
}

/// Nomes citados num .class: classes e textos da tabela de constantes. Só lê, não executa.
fn citados(b: &[u8]) -> Vec<String> {
    let mut fora = vec![];
    let u16em = |i: usize| Some(u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize);
    if b.get(..4) != Some(&[0xCA, 0xFE, 0xBA, 0xBE][..]) {
        return fora;
    }
    let (Some(n), mut i, mut k) = (u16em(8), 10, 1) else { return fora };
    while k < n {
        let Some(t) = b.get(i) else { break };
        i += match t {
            1 => {
                let Some(l) = u16em(i + 1) else { break };
                if let Some(x) = b.get(i + 3..i + 3 + l).filter(|x| x.contains(&b'/') || x.contains(&b':')) {
                    if let Ok(x) = std::str::from_utf8(x) {
                        // descritores como (Lpacote/Classe;I)V guardam vários nomes
                        fora.extend(x.split([';', '(', ')', '<', '>', '[']).map(|p| p.strip_prefix('L').filter(|q| q.contains('/')).unwrap_or(p).to_string()).filter(|p| p.len() > 2));
                    }
                }
                3 + l
            }
            3 | 4 | 9 | 10 | 11 | 12 | 17 | 18 => 5,
            5 | 6 => { k += 1; 9 }
            7 | 8 | 16 | 19 | 20 => 3,
            15 => 4,
            _ => break,
        };
        k += 1;
    }
    fora
}

fn ligacoes(r: &Raiz, id: &str) -> R<Vec<(String, String, u32)>> {
    let itens = r.itens(id)?;
    let mut tem: std::collections::HashMap<String, &str> = Default::default();
    for c in itens.iter().filter_map(|i| i["c"].as_str()) {
        let pasta = c.rsplit_once('/').map_or("", |x| x.0);
        for raiz in ["", "src/main/resources/", "src/main/java/", "src/main/kotlin/"] {
            let Some(c) = c.strip_prefix(raiz) else { continue };
            if let Some(n) = [".class", ".java", ".kt"].iter().find_map(|e| c.strip_suffix(e)) {
                tem.insert(n.to_string(), pasta);
                tem.insert(n.replace('/', "."), pasta);
            } else if let Some((ns, x)) = c.strip_prefix("assets/").or_else(|| c.strip_prefix("data/")).and_then(|x| x.split_once('/')) {
                // no jogo, "mod:item/espada" vale para textura, modelo ou estado de bloco
                let (tipo, n) = x.split_once('/').unwrap_or(("", x));
                let n = n.rsplit_once('.').map_or(n, |n| n.0);
                tem.insert(format!("{tipo}|{ns}:{n}"), pasta);
                tem.insert(format!("|{ns}:{x}"), pasta);
            }
        }
    }
    let eh_dado = |c: &str| [".json", ".toml", ".java", ".kt", ".rs", ".mcmeta"].iter().any(|e| c.ends_with(e));
    let l = ate_o_limite(&itens, 256 << 20, 4 << 20, |c| c.ends_with(".class") || eh_dado(c));
    let cita = |le: &mut Leitor, i: &Value| -> Vec<(String, String)> {
        let (Some(c), Some(b)) = (i["c"].as_str(), le.comeco(i, 4 << 20)) else { return vec![] };
        let classe = c.ends_with(".class");
        let nomes: Vec<String> = if classe { citados(&b) } else { String::from_utf8_lossy(&b).split(|c: char| !(c.is_alphanumeric() || "_:/.-$".contains(c))).filter(|x| x.contains([':', '.', '/'])).map(String::from).collect() };
        let aqui = c.rsplit_once('/').map_or("", |x| x.0);
        let mut visto = HashSet::new();
        for n in &nomes {
            let mut acha = |k: &str| if let Some(d) = tem.get(k).filter(|d| **d != aqui) { visto.insert((*d).to_string()); };
            acha(n);
            if n.contains(':') {
                if let Some((_, x)) = n.split_once(':') { if x.contains('/') { acha(&format!("|{n}")); } }
                // o arquivo diz só "mod:nome"; o tipo certo depende de quem cita
                let tipos: &[&str] = if aqui.contains("/models") { &["textures", "models"] } else if aqui.contains("/blockstates") || aqui.contains("/items") { &["models"] } else if classe { &["textures", "models", "sounds", "geo", "animations"] } else { &["textures", "models", "sounds", "tags", "loot_table", "loot_tables", "recipe", "recipes"] };
                for t in tipos { acha(&format!("{t}|{n}")); }
            }
        }
        visto.into_iter().map(|d| (d, aqui.to_string())).collect()
    };
    let pares = em_paralelo(&l, 64, |p| {
        let Ok(mut le) = r.leitor(id) else { return vec![] };
        // cada parte já soma as suas ligações: um mod enorme repete as mesmas milhares de vezes
        let mut soma: HashMap<(String, String), u32> = HashMap::new();
        p.iter().flat_map(|i| cita(&mut le, i)).for_each(|x| *soma.entry(x).or_default() += 1);
        soma.into_iter().collect()
    });
    let mut soma: BTreeMap<(String, String), u32> = BTreeMap::new();
    for (x, n) in pares {
        *soma.entry(x).or_default() += n;
    }
    Ok(soma.into_iter().map(|((a, b), n)| (a, b, n)).collect())
}

/// Espera um programa terminar. Passado o tempo, encerra e devolve `false`.
fn espera_fim(f: &mut std::process::Child, segundos: u64) -> R<bool> {
    let ini = std::time::Instant::now();
    while f.try_wait().map_err(e2s)?.is_none() {
        if ini.elapsed().as_secs() > segundos {
            let _ = f.kill();
            let _ = f.wait();
            return Ok(false);
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    Ok(true)
}

/// Java de todas as classes de fora do mod: o que está no projeto e, para as outras, o reconstruído.
fn java_do_mod(r: &Raiz, id: &str, vf: &Path) -> R<Vec<(String, R<String>)>> {
    let nomes: Vec<String> = r.itens(id)?.iter().filter_map(|i| i["c"].as_str().map(String::from)).collect();
    let simples = |n: &str| !n.ends_with("package-info") && !n.ends_with("module-info");
    let fontes: Vec<&String> = nomes.iter().filter(|c| c.ends_with(".java") && simples(c.trim_end_matches(".java"))).collect();
    let mut v: Vec<(String, R<String>)> = fontes.into_iter().map(|c| {
        let n = c.split_once("/java/").map_or(c.as_str(), |x| x.1).trim_end_matches(".java").replace('/', ".");
        (n, r.bytes(id, c).and_then(|b| String::from_utf8(b.0).map_err(|_| "o arquivo não está em UTF-8".into())))
    }).collect();
    let classes: Vec<&str> = nomes.iter().filter_map(|c| c.strip_suffix(".class")).filter(|c| simples(c) && !c.starts_with("META-INF/")).collect();
    let tem: HashSet<&str> = classes.iter().copied().collect();
    let mae = |c: &str| c.match_indices('$').map(|(i, _)| &c[..i]).find(|m| !m.ends_with('/') && tem.contains(m)).map(String::from);
    let com_fonte: HashSet<String> = v.iter().map(|x| x.0.replace('.', "/")).collect();
    let de_fora: Vec<&str> = classes.iter().copied().filter(|c| mae(c).is_none() && !com_fonte.contains(*c) && !com_fonte.contains(c.split('$').next().unwrap_or(c))).collect();
    if de_fora.is_empty() {
        return if v.is_empty() { Err("Este mod não tem classes Java".into()) } else { Ok(v) };
    }
    match reconstroi(r, id, vf, &classes, &de_fora, &mae) {
        Ok(x) => v.extend(x),
        Err(e) if v.is_empty() => return Err(e),
        // o que tem fonte converte mesmo assim, e o relatório diz por que o resto não veio
        Err(e) => v.extend(de_fora.iter().map(|c| (c.replace('/', "."), Err(e.clone())))),
    }
    Ok(v)
}
/// Tira do limite o tamanho de mais uma classe.
fn desconta(resta: &mut u64, n: usize) -> R<()> {
    *resta = resta.checked_sub(n as u64).ok_or("As classes deste mod são grandes demais para converter de uma vez")?;
    Ok(())
}

/// Java das classes `de_fora`, com as internas delas. `mae` dá a classe de fora de uma interna.
fn reconstroi(r: &Raiz, id: &str, vf: &Path, classes: &[&str], de_fora: &[&str], mae: &dyn Fn(&str) -> Option<String>) -> R<Vec<(String, R<String>)>> {
    if classes.len() > 5000 {
        return Err("Este mod tem mais de 5.000 classes. É demais para converter de uma vez".into());
    }
    let j = do_java("java").ok_or("Para ler o código do mod, instale o Java 17 ou mais novo")?;
    let vf = vf.to_string_lossy();
    let vf = Path::new(vf.trim_start_matches(r"\\?\"));
    if !vf.is_file() {
        return Err("O Vineflower não veio nesta instalação. Instale o JRUST de novo".into());
    }
    let t = temporaria("mod");
    let res = (|| {
        fs::create_dir_all(t.join("in")).map_err(e2s)?;
        // nomes nossos, pelo mesmo motivo de `fonte_java`
        let num: HashMap<&str, usize> = de_fora.iter().enumerate().map(|(i, c)| (*c, i)).collect();
        let (mut le, mut resta) = (r.leitor(id)?, MAX_CLASSES);
        for (k, c) in classes.iter().enumerate() {
            let m = mae(c);
            let Some(i) = num.get(m.as_deref().unwrap_or(c)) else { continue };
            let n = if m.is_none() { i.to_string() } else { format!("{i}_{k}") };
            let b = le.bytes(&format!("{c}.class"))?.0;
            desconta(&mut resta, b.len())?;
            fs::write(t.join(format!("in/{n}.class")), b).map_err(e2s)?;
        }
        let mut c = std::process::Command::new(j);
        c.args(["-Xmx1g", "-Dfile.encoding=UTF-8", "-jar"]).arg(vf).args(["--silent", "--folder"]);
        c.arg(t.join("in")).arg(t.join("out")).current_dir(&t).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null());
        c.stderr(File::create(t.join("erro.txt")).map_err(e2s)?);
        let mut f = sem_janela(&mut c).spawn().map_err(|_| "Não consegui abrir o Java")?;
        if !espera_fim(&mut f, 300)? {
            return Err("O mod demorou mais de 5 minutos para ser lido".to_string());
        }
        if fs::read_to_string(t.join("erro.txt")).unwrap_or_default().contains("UnsupportedClassVersion") {
            return Err("Seu Java é antigo. Instale o Java 17 ou mais novo".into());
        }
        Ok(de_fora.iter().enumerate().map(|(i, c)| (c.replace('/', "."), fs::read_to_string(t.join(format!("out/{i}.java"))).map_err(|_| "o Vineflower não reconstruiu a classe".to_string()))).collect())
    })();
    let _ = fs::remove_dir_all(&t);
    res
}
/// Cria em `g` uma pasta que não existia: `nome`, `nome 2`, `nome 3`…
fn pasta_nova(g: &Path, nome: &str) -> R<PathBuf> {
    for n in 1.. {
        let p = g.join(if n == 1 { nome.to_string() } else { format!("{nome} {n}") });
        match fs::create_dir(&p) {
            Ok(()) => return Ok(p),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e2s(e)),
        }
    }
    Err("Sem nome livre".into())
}

/// Leva um arquivo pronto para um nome livre da pasta.
fn poe_novo(parte: &Path, g: &Path, nome: &str, tipo: &str) -> R<PathBuf> {
    let sai = arquivo_novo(g, nome, tipo)?;
    fs::rename(parte, &sai).map_err(|e| {
        let _ = fs::remove_file(&sai);
        e2s(e)
    })?;
    Ok(sai)
}

/// Reserva um arquivo com nome livre. Duas gerações ao mesmo tempo nunca ficam com o mesmo.
fn arquivo_novo(g: &Path, nome: &str, tipo: &str) -> R<PathBuf> {
    for n in 1.. {
        let p = g.join(if n == 1 { format!("{nome}.{tipo}") } else { format!("{nome} {n}.{tipo}") });
        match File::create_new(&p) {
            Ok(_) => return Ok(p),
            // no Windows, uma pasta com este nome responde "acesso negado"
            Err(_) if p.exists() => {}
            Err(e) => return Err(e2s(e)),
        }
    }
    Err("Sem nome livre".into())
}

fn temporaria(x: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!("jrust-{x}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)))
}

/// Confere o projeto com o `cargo check`. Nada do mod é executado.
fn confere_rust(cargo: &Path, pasta: &Path) -> R<Vec<(String, usize, String)>> {
    let (o, e) = (pasta.join("target/jrust-saida.txt"), pasta.join("target/jrust-erro.txt"));
    fs::create_dir_all(pasta.join("target")).map_err(e2s)?;
    let mut c = std::process::Command::new(cargo);
    c.args(["check", "--quiet", "--offline", "--message-format=json"]).current_dir(pasta).env("CARGO_TARGET_DIR", pasta.join("target")).stdin(std::process::Stdio::null());
    c.stdout(File::create(&o).map_err(e2s)?).stderr(File::create(&e).map_err(e2s)?);
    let mut f = sem_janela(&mut c).spawn().map_err(|_| "Não consegui abrir o Cargo")?;
    if !espera_fim(&mut f, 300)? {
        return Err("O Rust demorou mais de 5 minutos para conferir o código".into());
    }
    let erros = traduz::erros_do_cargo(&fs::read_to_string(&o).map_err(e2s)?);
    if erros.is_empty() && !f.wait().map_err(e2s)?.success() {
        return Err(format!("O Cargo não conferiu o código: {}", fs::read_to_string(&e).unwrap_or_default().trim()));
    }
    Ok(erros)
}

/// A versão mais nova do Horizon, e do Minecraft que ela roda.
fn alvo() -> converte::Alvo {
    let u = "https://github.com/horizon-rust/horizon/releases/download/nightly/sdk.json";
    let v = ureq::http::Request::get(u).body(()).ok().and_then(|p| crate::github::manda(15, p).ok()).filter(|r| r.status().as_u16() == 200).and_then(|mut r| r.body_mut().read_json::<Value>().ok());
    v.and_then(|v| converte::Alvo::le(&v)).unwrap_or_else(converte::Alvo::de_reserva)
}

/// As classes que o pacote liga como mixins. `None` quando não dá para saber: aí valem todas.
fn mixins(l: &mut Leitor, fabric: bool) -> Option<Vec<String>> {
    let nomes: Vec<String> = if fabric {
        let v: Value = serde_json::from_str(&l.texto("fabric.mod.json")?).ok()?;
        v["mixins"].as_array().into_iter().flatten().filter(|x| x["environment"] != "server").filter_map(|x| x.as_str().or_else(|| x["config"].as_str())).map(String::from).collect()
    } else {
        let t: toml::Table = l.texto("META-INF/neoforge.mods.toml").or_else(|| l.texto("META-INF/mods.toml"))?.parse().ok()?;
        t.get("mixins").and_then(|x| x.as_array()).into_iter().flatten().filter_map(|x| x.get("config")?.as_str()).map(String::from).collect()
    };
    traduz::lista_de_mixins(&nomes.iter().map(|n| l.texto(n)).collect::<Option<Vec<_>>>()?)
}

/// Os arquivos do próprio mod que o código abre. O que existe mas não dá para levar fica de fora do mapa, e o
/// código que o abre fica por fazer: dizer que ele não existe mudaria o que o mod faz.
fn recursos(r: &Raiz, id: &str, fontes: &[(String, R<String>)]) -> R<BTreeMap<String, Option<Vec<u8>>>> {
    let pedidos = traduz::recursos_pedidos(fontes);
    let mut m = BTreeMap::new();
    if pedidos.is_empty() {
        return Ok(m);
    }
    let mut l = r.leitor(id)?;
    let nomes = l.nomes()?;
    for n in pedidos {
        match [n.clone(), format!("src/main/resources/{n}")].into_iter().find(|c| nomes.contains(c)) {
            None => _ = m.insert(n, None),
            Some(c) => {
                if let Some((b, _)) = l.bytes(&c).ok().filter(|b| b.0.len() <= traduz::MAIOR_RECURSO) {
                    m.insert(n, Some(b));
                }
            }
        }
    }
    Ok(m)
}

/// Converte o código do mod para um projeto Rust novo, em `Gerados`. Quando dá para começar o mod
/// pelo código convertido, sai também um .hmod com ele.
fn em_rust(r: &Raiz, id: &str, vf: &Path) -> R<Value> {
    if r.quem(id)["loader"] == "Horizon" {
        return Err("Este mod já é do Horizon".into());
    }
    let cargo = acha("cargo").ok_or("Para conferir o código convertido, instale o Rust, em rustup.rs")?;
    // o projeto é achado pelo nome da pasta: se outro ficar com este nome no meio da conversão, ela não pode misturar os dois
    let qual = || (r.quem(id), r.ficha(id).ok().and_then(|x| x.1).map(|f| f.sha));
    let inicio = qual();
    let fontes = java_do_mod(r, id, vf)?;
    let q = inicio.0.clone();
    let comecos = if q["loader"] == "Fabric" { r.leitor(id)?.texto("fabric.mod.json").and_then(|t| traduz::Comecos::do_fabric(&t)) } else { None };
    let pacote = traduz::Pacote { comecos, recursos: recursos(r, id, &fontes)?, mixins: mixins(&mut r.leitor(id)?, q["loader"] == "Fabric") };
    let mut nome: String = q["id"].as_str().filter(|x| !x.is_empty()).unwrap_or("mod").to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    if !nome.starts_with(|c: char| c.is_ascii_lowercase()) {
        nome.insert_str(0, "mod_");
    }
    nome += "_rust";
    let g = r.0.join("Gerados");
    fs::create_dir_all(&g).map_err(e2s)?;
    let pasta = pasta_nova(&g, &nome)?;
    let res = traduz::traduz(&nome, &fontes, converte::dados_atuais(q["mc"].as_str().unwrap_or("")), &pacote, &mut |arqs| {
        let _ = fs::remove_dir_all(pasta.join("src"));
        traduz::grava(&pasta, arqs)?;
        confere_rust(&cargo, &pasta)
    });
    let mut t = match res {
        Ok(t) => t,
        Err(e) => {
            // a pasta é nova, criada agora por esta conversão
            let _ = fs::remove_dir_all(&pasta);
            return Err(e);
        }
    };
    let _ = fs::remove_dir_all(pasta.join("target"));
    if let Ok(mut f) = sem_janela(std::process::Command::new(&cargo).args(["fmt", "--quiet"]).current_dir(&pasta).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())).spawn() {
        let _ = espera_fim(&mut f, 60);
    }
    // o pacote leva o código já arrumado pelo rustfmt
    for (n, c) in &mut t.arquivos {
        if let Ok(x) = fs::read_to_string(pasta.join(n)) {
            *c = x;
        }
    }
    let hmod = t.tem_entrada().then(|| {
        let a = alvo();
        if qual() != inicio {
            return json!({ "erro": "O projeto mudou durante a conversão. Converta de novo para gerar o .hmod" });
        }
        r.hmod(id, Some((&t, &a))).unwrap_or_else(|e| json!({ "erro": e }))
    });
    let codigo: BTreeMap<&str, String> = t.classes.iter().filter_map(|c| c["arquivo"].as_str()).filter_map(|a| Some((a, fs::read_to_string(pasta.join(a)).ok()?))).collect();
    let conta = |e: &str| t.classes.iter().filter(|c| c["estado"] == e).count();
    Ok(json!({ "pasta": pasta.to_string_lossy(), "nome": pasta.file_name().map(|n| n.to_string_lossy()), "codigo": codigo, "toda": conta("toda"), "parte": conta("parte"), "nada": conta("nada"), "classes": t.classes, "hmod": hmod }))
}

#[tauri::command]
pub async fn pr_rust(id: String, app: AppHandle, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    let vf = app.path().resolve("vineflower/vineflower.jar", tauri::path::BaseDirectory::Resource).map_err(e2s)?;
    fora(move || {
        static UM: Mutex<()> = Mutex::new(());
        let _um = UM.try_lock().map_err(|_| "Já há uma conversão em andamento")?;
        em_rust(&r, &id, &vf)
    }).await
}

/// Código Java reconstruído de uma classe, com as classes internas dela. Nada do mod é executado.
#[tauri::command]
pub async fn pr_java(id: String, caminho: String, app: AppHandle, raiz: State<'_, Raiz>) -> R<String> {
    let r = raiz.inner().clone();
    let vf = app.path().resolve("vineflower/vineflower.jar", tauri::path::BaseDirectory::Resource).map_err(e2s)?;
    fora(move || fonte_java(&r, &id, &caminho, &vf)).await
}

fn fonte_java(r: &Raiz, id: &str, caminho: &str, vf: &Path) -> R<String> {
    static UM: Mutex<()> = Mutex::new(());
    static N: AtomicU64 = AtomicU64::new(0);
    let j = do_java("java").ok_or("Para ver o Java, instale o Java 17 ou mais novo")?;
    let vf = vf.to_string_lossy();
    let vf = Path::new(vf.trim_start_matches(r"\\?\"));
    if !vf.is_file() {
        return Err("O Vineflower não veio nesta instalação. Instale o JRUST de novo".into());
    }
    let mut le = r.leitor(id)?;
    let nomes = le.nomes()?;
    // uma classe interna só faz sentido dentro da classe de fora
    let (pasta, nome) = caminho.rsplit_once('/').map_or(("", caminho), |(a, b)| (a, b));
    let mae = nome.char_indices().skip(1).find(|(_, c)| *c == '$').map(|(i, _)| if pasta.is_empty() { nome[..i].to_string() } else { format!("{pasta}/{}", &nome[..i]) });
    let mae = mae.filter(|m| nomes.contains(&format!("{m}.class"))).unwrap_or_else(|| caminho.trim_end_matches(".class").to_string());
    let junto = format!("{mae}$");
    let mut classes = vec![format!("{mae}.class")];
    classes.extend(nomes.into_iter().filter(|c| c.starts_with(&junto) && c.ends_with(".class")).take(500));
    // o Java pronto fica guardado com a soma das classes: se elas ou o Vineflower mudarem, a soma muda e ele é refeito.
    // Lê uma classe por vez, para não juntar todas na memória
    let guarda = le.pasta.join(NOSSA).join("java");
    let serve = |le: &Leitor| le.pasta.is_dir() && confere_em(le.real.as_deref(), &guarda).is_ok();
    let soma = |le: &mut Leitor, para: Option<&Path>| -> R<PathBuf> {
        let mut s = Sha256::new();
        s.update(marca(vf).unwrap_or_default());
        s.update(le.ficha.as_ref().map_or("", |f| &f.sha));
        for (i, c) in classes.iter().enumerate() {
            let b = le.bytes(c)?.0;
            s.update((b.len() as u64).to_le_bytes());
            s.update(&b);
            if let Some(p) = para {
                fs::write(p.join(format!("{i}.class")), b).map_err(e2s)?;
            }
        }
        Ok(guarda.join(s.finalize().iter().take(16).map(|b| format!("{b:02x}")).collect::<String>() + ".java"))
    };
    let mut guardado = soma(&mut le, None)?;
    if serve(&le) {
        if let Ok(t) = fs::read_to_string(&guardado) {
            return Ok(t);
        }
    }
    let _um = UM.lock().unwrap_or_else(|e| e.into_inner());
    let t = std::env::temp_dir().join(format!("jrust-java-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let res = (|| {
        // nomes nossos: classes ofuscadas podem se chamar CON, ou diferir só por maiúsculas
        fs::create_dir_all(t.join("in")).map_err(e2s)?;
        // a soma vale para o que foi copiado, mesmo que uma classe tenha mudado depois da primeira leitura
        guardado = soma(&mut le, Some(&t.join("in")))?;
        let mut c = std::process::Command::new(j);
        c.args(["-Xmx1g", "-Dfile.encoding=UTF-8", "-jar"]).arg(vf).args(["--silent", "--folder"]);
        if let Some(f) = &le.ficha {
            c.arg(format!("--add-external={}", le.pasta.join(NOSSA).join(&f.pacote).display()));
        }
        c.arg(t.join("in")).arg(t.join("out")).current_dir(&t).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null());
        c.stderr(File::create(t.join("erro.txt")).map_err(e2s)?);
        let mut f = sem_janela(&mut c).spawn().map_err(|_| "Não consegui abrir o Java")?;
        let ini = std::time::Instant::now();
        while f.try_wait().map_err(e2s)?.is_none() {
            if ini.elapsed().as_secs() > 60 {
                let _ = f.kill();
                let _ = f.wait();
                return Err("Esta classe demorou mais de 1 minuto. Veja em Estrutura ou Bytecode".to_string());
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        fs::read_to_string(t.join("out/0.java")).map(|s| s.replace("\r\n", "\n")).map_err(|_| {
            let e = fs::read_to_string(t.join("erro.txt")).unwrap_or_default();
            if e.contains("UnsupportedClassVersion") { "Seu Java é antigo. Instale o Java 17 ou mais novo" } else { "O Vineflower não conseguiu reconstruir esta classe. Veja em Estrutura ou Bytecode" }.to_string()
        })
    })();
    let _ = fs::remove_dir_all(&t);
    // se o projeto mudou de nome enquanto o Java era feito, a pasta antiga não volta só com isto
    if let (Ok(x), true) = (&res, serve(&le)) {
        let _ = grava_inteiro(&guardado, x.as_bytes());
        poda(&guarda, 500);
    }
    res
}

/// Deixa na pasta só os `n` arquivos mais novos.
fn poda(pasta: &Path, n: usize) {
    let mut l: Vec<_> = fs::read_dir(pasta).into_iter().flatten().flatten().filter_map(|i| Some((i.metadata().ok().filter(|m| m.is_file())?.modified().ok()?, i.path()))).collect();
    l.sort_by(|a, b| b.cmp(a));
    for (_, c) in l.iter().skip(n) {
        let _ = fs::remove_file(c);
    }
}

#[tauri::command]
pub async fn pr_abre_em(id: String, caminho: Option<String>, com: String, raiz: State<'_, Raiz>) -> R<()> {
    let r = raiz.inner().clone();
    fora(move || {
        use std::os::windows::process::CommandExt;
        let p = r.projeto(&id)?;
        let alvo = match &caminho {
            Some(c) => dentro(&p, c)?,
            None => p.clone(),
        };
        if !alvo.exists() {
            return Err("Este arquivo só existe dentro do pacote".into());
        }
        match com.as_str() {
            "code" => {
                no_vscode(&p, caminho.is_some().then_some(alvo.as_path()))?;
            }
            "pasta" => tauri_plugin_opener::reveal_item_in_dir(&alvo).map_err(|_| "Não consegui abrir a pasta")?,
            "outro" => {
                // janela "Abrir com" do Windows
                std::process::Command::new("rundll32.exe").raw_arg(format!("shell32.dll,OpenAs_RunDLL {}", alvo.display())).spawn().map_err(|_| "Não consegui abrir a lista de programas")?;
            }
            _ => return Err("Ação desconhecida".into()),
        }
        Ok(())
    })
    .await
}

/// Abre a pasta de projetos no Explorador.
#[tauri::command]
pub fn pr_mostra_raiz(raiz: State<'_, Raiz>) -> R<()> {
    let p = raiz.projetos();
    fs::create_dir_all(&p).map_err(e2s)?;
    tauri_plugin_opener::reveal_item_in_dir(p).map_err(|_| "Não consegui abrir a pasta".into())
}

/// Mostra no Explorador um pacote que acabou de ser gerado.
#[tauri::command]
pub fn pr_mostra(nome: String, raiz: State<'_, Raiz>) -> R<()> {
    let p = dentro(&raiz.0.join("Gerados"), &nome)?;
    tauri_plugin_opener::reveal_item_in_dir(p).map_err(|_| "Não consegui abrir a pasta".into())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn base(n: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("jrust-t-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn pacote(p: &Path, itens: &[(&str, &[u8])]) {
        let mut w = ZipWriter::new(File::create(p).unwrap());
        for (n, b) in itens {
            w.start_file(*n, SimpleFileOptions::default()).unwrap();
            w.write_all(b).unwrap();
        }
        w.finish().unwrap();
    }

    fn le(p: &str, n: &str) -> Option<Vec<u8>> {
        let mut z = abre_zip(Path::new(p)).unwrap();
        let mut b = vec![];
        z.by_name(n).ok()?.read_to_end(&mut b).unwrap();
        Some(b)
    }

    #[test]
    fn texto_volta_na_mesma_codificacao() {
        for (b, enc) in [(&b"print('ol\xc3\xa1')"[..], "UTF-8"), (b"a\xe7\xe3o \x93x\x94 \x80", "Windows-1252"), (b"\xff\xfeo\0i\0", "UTF-16 LE"), (b"\xfe\xff\0o\0i", "UTF-16 BE")] {
            let (t, e) = le_texto(b).unwrap();
            assert_eq!((e, codifica(&t, e).unwrap()), (enc, b.to_vec()));
        }
        assert!(le_texto(b"\x89PNG\r\n\x1a\n\0").is_none());
        assert!(codifica("日", "Windows-1252").is_err());
    }

    #[test]
    fn ficha_com_nome_impossivel_nao_vale() {
        let b = base("ficha");
        let r = Raiz(b.join("casa"));
        for (i, (pacote, vale)) in [
            ("original.jar", true), ("original.jar (1)", true), ("original.disabled", true),
            ("original.a<b", false), ("original.a\"b", false), ("original.jar:x", false), ("..\\x.jar", false), ("original.a\nb", false), ("outro.jar", false),
        ].into_iter().enumerate() {
            let de = b.join(format!("mod{i}"));
            fs::create_dir_all(de.join(NOSSA)).unwrap();
            fs::write(de.join(NOSSA).join("projeto.json"), json!({ "pacote": pacote, "sha": "x", "extraidos": [] }).to_string()).unwrap();
            let id = r.traz_pasta(&de, &format!("mod{i}"), &[]).unwrap();
            assert_eq!(r.ficha(&id).unwrap().1.is_some(), vale, "{pacote}");
        }
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn conversao_para_hmod_tem_limite_de_memoria() {
        let b = base("teto");
        let (j, r) = (b.join("m.jar"), Raiz(b.join("casa")));
        pacote(&j, &[("fabric.mod.json", b"{}"), ("assets/m/a.bin", &[0; 600]), ("assets/m/b.bin", &[0; 600]), ("m/A.class", &[0; 5000])]);
        let id = r.abre(&j).unwrap();
        // as classes entram só pelo nome e não contam
        assert_eq!(r.conteudo(&id, 2000).unwrap().len(), 4);
        assert!(r.conteudo(&id, 1000).unwrap_err().contains("grande demais"));
        // dentro do pacote também conta
        let p = r.projeto(&id).unwrap();
        for n in ["a.bin", "b.bin"] {
            fs::remove_file(p.join("assets/m").join(n)).unwrap();
        }
        let f = p.join(NOSSA).join("projeto.json");
        let mut v: Value = serde_json::from_slice(&fs::read(&f).unwrap()).unwrap();
        v["extraidos"] = json!([]);
        fs::write(&f, v.to_string()).unwrap();
        assert!(r.conteudo(&id, 1000).unwrap_err().contains("grande demais"));
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn script_solto_vira_projeto_com_copia() {
        let b = base("avulso");
        let (f, r) = (b.join("gera.py"), Raiz(b.join("casa")));
        fs::write(&f, "print(1)\n").unwrap();
        let (id, n) = avulso(&r, &f).unwrap().unwrap();
        assert_eq!((n.as_str(), r.leitor(&id).unwrap().texto("gera.py").as_deref()), ("gera.py", Some("print(1)\n")));
        r.grava(&id, "gera.py", b"print(2)", None, true).unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"print(1)\n");
        assert_ne!(avulso(&r, &f).unwrap().unwrap().0, id);
        let _ = fs::remove_dir_all(b);
    }

    #[test]
    fn abre_edita_e_gera_sem_tocar_no_original() {
        let b = base("jar");
        let j = b.join("Meu mod.jar");
        pacote(&j, &[("META-INF/neoforge.mods.toml", b"license=\"MIT\"\n[[mods]]\nmodId=\"meu\"\ndisplayName=\"Meu\"\nversion=\"1.2\"\n[[dependencies.meu]]\nmodId=\"minecraft\"\nversionRange=\"[26.3,)\"\n"), ("a.class", b"um"), ("A.class", b"dois"), ("assets/t.txt", b"velho"), ("assets/sai.txt", b"x"), ("META-INF/X.SF", b"s")]);
        let antes = fs::read(&j).unwrap();
        let r = Raiz(b.join("raiz"));
        let id = r.abre(&j).unwrap();
        assert_eq!(r.abre(&j).unwrap(), id);
        let q = r.quem(&id);
        assert_eq!((q["nome"].as_str(), q["mc"].as_str(), q["licenca"].as_str()), (Some("Meu"), Some("[26.3,)"), Some("MIT")));
        assert_eq!(r.itens(&id).unwrap().len(), 6);
        assert_eq!((r.bytes(&id, "a.class").unwrap().0, r.bytes(&id, "A.class").unwrap().0), (b"um".to_vec(), b"dois".to_vec()));
        // sem mudança, a assinatura continua
        let g = r.gera(&id).unwrap();
        assert_eq!((g["mudou"].as_u64(), le(g["arquivo"].as_str().unwrap(), "META-INF/X.SF").is_some()), (Some(0), true));
        let k = r.bytes(&id, "assets/t.txt").unwrap().1;
        assert_eq!(r.grava(&id, "assets/t.txt", b"novo", Some("outra"), false).unwrap()["conflito"], true);
        assert!(r.grava(&id, "assets/t.txt", b"novo", k.as_deref(), false).unwrap()["k"].is_string());
        r.grava(&id, "assets/mais.txt", b"m", None, false).unwrap();
        fs::remove_file(r.projeto(&id).unwrap().join("assets/sai.txt")).unwrap();
        let g = r.gera(&id).unwrap();
        let a = g["arquivo"].as_str().unwrap();
        assert_eq!((g["mudou"].as_u64(), g["assinatura"].as_bool()), (Some(3), Some(true)));
        assert_eq!(le(a, "assets/t.txt").unwrap(), b"novo");
        assert_eq!(le(a, "assets/mais.txt").unwrap(), b"m");
        assert_eq!((le(a, "a.class").unwrap(), le(a, "A.class").unwrap()), (b"um".to_vec(), b"dois".to_vec()));
        assert!(le(a, "assets/sai.txt").is_none() && le(a, "META-INF/X.SF").is_none());
        assert_eq!(fs::read(&j).unwrap(), antes);
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn leva_os_arquivos_que_o_codigo_abre() {
        let b = base("recursos");
        let (j, muito) = (b.join("x.jar"), vec![7u8; traduz::MAIOR_RECURSO + 1]);
        pacote(&j, &[("dados/a.bin", b"\0\xff"), ("dados/muito.bin", &muito), ("x/X.class", b"x")]);
        let r = Raiz(b.join("raiz"));
        let id = r.abre(&j).unwrap();
        let java = ["dados/a.bin", "dados/falta.bin", "dados/muito.bin"].map(|n| format!("X.class.getResourceAsStream(\"/{n}\");")).concat();
        let m = recursos(&r, &id, &[("x.X".into(), Ok(java)), ("x.Y".into(), Err("não abriu".into()))]).unwrap();
        // o grande demais não está no mapa: o código não pode achar que ele não existe
        assert_eq!(m, [("dados/a.bin".to_string(), Some(b"\0\xff".to_vec())), ("dados/falta.bin".to_string(), None)].into());
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn acha_os_mixins_que_o_pacote_liga() {
        let b = base("mixins");
        let lista = |a: &str| format!(r#"{{"package":"n.mixin","client":["{a}"]}}"#);
        let faz = |n: &str, arqs: &[(&str, &[u8])], fabric: bool| {
            let j = b.join(n);
            pacote(&j, arqs);
            let r = Raiz(b.join(format!("raiz_{n}")));
            let id = r.abre(&j).unwrap();
            mixins(&mut r.leitor(&id).unwrap(), fabric)
        };
        let toml: &[u8] = b"license=\"MIT\"\n[[mods]]\nmodId=\"n\"\nversion=\"1\"\n[[mixins]]\nconfig=\"n.mixins.json\"\n";
        assert_eq!(faz("a.jar", &[("META-INF/neoforge.mods.toml", toml), ("n.mixins.json", lista("Neo").as_bytes())], false), Some(vec!["n.mixin.Neo".into()]));
        let json: &[u8] = br#"{"schemaVersion":1,"id":"n","version":"1","mixins":["a.json",{"config":"b.json","environment":"client"},{"config":"c.json","environment":"server"}]}"#;
        assert_eq!(faz("b.jar", &[("fabric.mod.json", json), ("a.json", lista("A").as_bytes()), ("b.json", lista("B").as_bytes())], true), Some(vec!["n.mixin.A".into(), "n.mixin.B".into()]));
        // a lista que falta no pacote não desliga os mixins
        assert_eq!(faz("c.jar", &[("META-INF/neoforge.mods.toml", toml)], false), None);
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn converte_o_jar_em_hmod_que_o_app_abre() {
        let b = base("converte");
        let toml = |id: &str| format!("license=\"MIT\"\n[[mods]]\nmodId=\"{id}\"\ndisplayName=\"Rubi\"\nversion=\"1.2\"\n[[dependencies.{id}]]\nmodId=\"minecraft\"\nversionRange=\"[26.3]\"\n");
        let j = b.join("rubi.jar");
        pacote(&j, &[("META-INF/neoforge.mods.toml", toml("rubi").as_bytes()), ("assets/rubi/blockstates/pedra.json", br#"{"variants":{"":{"model":"rubi:block/pedra"}}}"#), ("assets/rubi/lang/en_us.json", b"{}"), ("rubi/Rubi.class", b"segredo")]);
        let r = Raiz(b.join("raiz"));
        let id = r.abre(&j).unwrap();
        // o que foi editado no projeto vale mais que o do pacote
        let k = r.bytes(&id, "assets/rubi/lang/en_us.json").unwrap().1;
        r.grava(&id, "assets/rubi/lang/en_us.json", b"{\"a\":\"b\"}", k.as_deref(), true).unwrap();
        let g = r.hmod(&id, None).unwrap();
        let a = g["arquivo"].as_str().unwrap();
        assert_eq!((g["nome"].as_str(), g["blocos"].as_u64(), g["nclasses"].as_u64(), g["recursos"].as_u64()), (Some("rubi.hmod"), Some(1), Some(1), Some(2)));
        assert_eq!(le(a, "assets/rubi/lang/en_us.json").unwrap(), b"{\"a\":\"b\"}");
        assert!(le(a, "rubi/Rubi.class").is_none() && le(a, "data/rubi/horizon/block/pedra.json").is_some());
        assert_eq!(r.hmod(&id, None).unwrap()["nome"], "rubi 2.hmod");
        let h = r.abre(Path::new(a)).unwrap();
        assert_eq!((r.quem(&h)["loader"].as_str(), r.quem(&h)["id"].as_str()), (Some("Horizon"), Some("rubi")));
        assert!(r.hmod(&h, None).is_err());
        // só código: relatório, sem arquivo
        let j = b.join("tela.jar");
        pacote(&j, &[("META-INF/neoforge.mods.toml", toml("tela").as_bytes()), ("tela/Tela.class", b"x")]);
        let id = r.abre(&j).unwrap();
        let g = r.hmod(&id, None).unwrap();
        assert_eq!((g["arquivo"].is_null(), g["nclasses"].as_u64()), (true, Some(1)));
        assert_eq!(fs::read_dir(b.join("raiz/Gerados")).unwrap().count(), 2);
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn conta_so_uma_vez_o_que_o_mod_ja_declara_para_o_horizon() {
        let b = base("declarado");
        let j = b.join("rubi.jar");
        pacote(&j, &[("META-INF/neoforge.mods.toml", b"license=\"MIT\"\n[[mods]]\nmodId=\"rubi\"\nversion=\"1.2\"\n[[dependencies.rubi]]\nmodId=\"minecraft\"\nversionRange=\"[26.3]\"\n"), ("assets/rubi/blockstates/pedra.json", br#"{"variants":{"":{"model":"rubi:block/pedra"}}}"#), ("data/rubi/horizon/block/pedra.json", br#"{"template":"minecraft:dirt"}"#), ("data/rubi/horizon/item/a.json", b"{}"), ("data/rubi/horizon/item/b.json", b"{}")]);
        let r = Raiz(b.join("raiz"));
        let g = r.hmod(&r.abre(&j).unwrap(), None).unwrap();
        let a = g["arquivo"].as_str().unwrap();
        assert_eq!((g["dados"].as_u64(), g["recursos"].as_u64()), (Some(3), Some(1)), "{g:#}");
        // o que o autor escreveu vale mais que a declaração que o JRUST faria
        assert_eq!(le(a, "data/rubi/horizon/block/pedra.json").unwrap(), br#"{"template":"minecraft:dirt"}"#);
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn um_fonte_no_pacote_nao_esconde_as_outras_classes() {
        let b = base("mistura");
        let j = b.join("m.jar");
        pacote(&j, &[("fabric.mod.json", br#"{"id":"m","version":"1"}"#), ("src/main/java/m/A.java", b"package m; class A {}"), ("m/A.class", b"x"), ("m/A$I.class", b"x"), ("m/B.class", b"x"), ("m/B$I.class", b"x")]);
        let r = Raiz(b.join("raiz"));
        let id = r.abre(&j).unwrap();
        // sem o Vineflower, as que faltam entram com o motivo
        let v = java_do_mod(&r, &id, &b.join("nada.jar")).unwrap();
        assert_eq!(v.iter().map(|x| (x.0.as_str(), x.1.is_ok())).collect::<Vec<_>>(), [("m.A", true), ("m.B", false)]);
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn classes_descompactadas_tem_limite() {
        let mut resta = 10;
        assert!(desconta(&mut resta, 6).is_ok() && desconta(&mut resta, 4).is_ok());
        assert!(desconta(&mut resta, 1).unwrap_err().contains("grandes demais"));
    }

    #[test]
    fn pasta_nova_nunca_e_uma_que_ja_existe() {
        let b = base("pasta");
        fs::create_dir(b.join("mod")).unwrap();
        fs::write(b.join("mod 2"), b"x").unwrap();
        let p = pasta_nova(&b, "mod").unwrap();
        assert!(p.ends_with("mod 3") && p.is_dir());
        assert!(pasta_nova(&b.join("falta"), "mod").is_err());
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn duas_geracoes_ao_mesmo_tempo_ficam_com_nomes_diferentes() {
        let b = base("nomes");
        fs::create_dir(b.join("mod.hmod")).unwrap();
        let nomes: HashSet<PathBuf> = std::thread::scope(|s| {
            let v: Vec<_> = (0..8).map(|i| {
                let parte = b.join(format!("p{i}"));
                fs::write(&parte, i.to_string()).unwrap();
                let b = &b;
                s.spawn(move || poe_novo(&parte, b, "mod", "hmod").unwrap())
            }).collect();
            v.into_iter().map(|t| t.join().unwrap()).collect()
        });
        assert_eq!(nomes.len(), 8);
        assert!(nomes.iter().all(|c| fs::read(c).unwrap().len() == 1));
        assert!(!nomes.contains(&b.join("mod.hmod")));
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn dados_do_studio_acompanham_a_pasta_sem_sobrescrever() {
        let b = base("dados");
        let r = Raiz(b.clone());
        let id = r.novo("mod", &BTreeMap::new()).unwrap();
        for c in DADOS {
            assert_eq!(r.bytes(&id, c).unwrap_err(), "Este arquivo não existe mais");
            assert!(r.grava(&id, c, b"{}", None, true).is_err());
            assert!(r.grava(&id, c, b"quebrado", None, false).is_err());
            assert!(r.grava(&id, c, b"[]", None, false).is_err());
            let k = r.grava(&id, c, b"{}", None, false).unwrap();
            assert!(k["k"].is_string());
            assert_eq!(r.grava(&id, c, br#"{"local":1}"#, None, false).unwrap()["conflito"], true);
            assert_eq!(r.bytes(&id, c).unwrap().0, b"{}");
            assert!(r.grava(&id, c, br#"{"mod":1}"#, k["k"].as_str(), false).unwrap()["k"].is_string());
            assert_eq!(r.grava(&id, c, b"{}", k["k"].as_str(), false).unwrap()["conflito"], true);
        }
        for c in [".jrust/projeto.json", ".jrust/fonte", ".jrust/outro.json", ".jrust/../notas.json", ".git/config"] {
            assert!(r.grava(&id, c, b"{}", None, false).is_err(), "{c}");
        }
        let copia = r.traz_pasta(&r.projeto(&id).unwrap(), "copia", &SAIDAS).unwrap();
        assert!(r.itens(&copia).unwrap().is_empty());
        for c in DADOS {
            assert_eq!(r.bytes(&copia, c).unwrap().0, br#"{"mod":1}"#);
        }
        let mut grande = vec![b' '; MAX_VER as usize + 1];
        grande[..2].copy_from_slice(b"{}");
        let c = DADOS[0];
        let k = r.bytes(&id, c).unwrap().1;
        assert!(r.grava(&id, c, &grande, k.as_deref(), false).is_err());
        assert_eq!(r.bytes(&id, c).unwrap().0, br#"{"mod":1}"#);
        fs::write(r.projeto(&id).unwrap().join(c), grande).unwrap();
        assert!(r.bytes(&id, c).unwrap_err().contains("grande demais"));
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn le_hmod_e_nao_sai_da_pasta() {
        let b = base("hmod");
        let h = b.join("brasa.hmod");
        pacote(&h, &[("horizon-mod.toml", b"[mod]\nid=\"brasa\"\nname=\"Brasa\"\nversion=\"0.1.0\"\n"), ("../fora.txt", b"x"), ("C:/fora.txt", b"x"), ("data/a.json", b"{}")]);
        let r = Raiz(b.join("raiz"));
        let id = r.abre(&h).unwrap();
        assert_eq!((r.quem(&id)["loader"].as_str(), r.quem(&id)["nome"].as_str()), (Some("Horizon"), Some("Brasa")));
        assert!(!r.projetos().join("fora.txt").exists());
        for c in ["../x", "a/../../x", "C:/x", "CON.txt", "a//b", "/x", ".jrust/projeto.json"] {
            assert!(r.grava(&id, c, b"x", None, true).is_err(), "{c}");
        }
        traz(&r, &id, &h, "assets/novo.bin").unwrap();
        assert!(traz(&r, &id, &h, "assets/novo.bin").is_err() && traz(&r, &id, &h, "../novo.bin").is_err());
        assert!(r.projeto("..").is_err() && r.projeto("").is_err());
        let ruim = b.join("ruim.jar");
        fs::write(&ruim, "nada").unwrap();
        assert!(abre_caminho(&r, &ruim).unwrap()["desconhecido"].is_string());
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn mostra_metodos_de_uma_classe() {
        let (Some(jc), Some(_)) = (acha("javac"), do_java("javap")) else { return };
        let b = base("classe");
        fs::write(b.join("Oi.java"), "public class Oi { private int calor = 3; public int soma(int a) { return a + calor; } }").unwrap();
        assert!(std::process::Command::new(jc).current_dir(&b).arg("Oi.java").status().unwrap().success());
        let c = fs::read(b.join("Oi.class")).unwrap();
        pacote(&b.join("oi.jar"), &[("Oi.class", &c)]);
        let r = Raiz(b.join("raiz"));
        let id = r.abre(&b.join("oi.jar")).unwrap();
        let t = classe(&r, &id, "Oi.class", false).unwrap();
        assert!(t.contains("public int soma(int)") && t.contains("private int calor"), "{t}");
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn gerar_nao_apaga_nem_perde_nada() {
        let b = std::env::temp_dir().join(format!("jrust-gera-{}", std::process::id()));
        let _ = fs::remove_dir_all(&b);
        let r = Raiz(b.clone());
        fs::create_dir_all(b.join("Gerados")).unwrap();
        // o original mora em Gerados com cara de temporário
        let o = b.join("Gerados").join(".Brasa.parte");
        let mut w = ZipWriter::new(File::create(&o).unwrap());
        for n in ["assets/.dados/config.json", "a.json", ".fora"] {
            w.start_file(n, SimpleFileOptions::default()).unwrap();
            w.write_all(b"{}").unwrap();
        }
        w.finish().unwrap();
        let antes = fs::read(&o).unwrap();
        let id = r.abre(&o).unwrap();
        let g = r.gera(&id).unwrap();
        assert_eq!(g["mudou"], 0);
        assert_eq!(fs::read(&o).unwrap(), antes);
        assert_eq!(abre_zip(Path::new(g["arquivo"].as_str().unwrap())).unwrap().len(), 3);
        // junção apontando para fora do projeto
        let fora_ = b.join("fora");
        fs::create_dir_all(&fora_).unwrap();
        let j = r.projeto(&id).unwrap().join("saida");
        assert!(std::process::Command::new("cmd").arg("/C").arg("mklink").arg("/J").arg(&j).arg(&fora_).output().unwrap().status.success());
        assert!(r.grava(&id, "saida/x.txt", b"x", None, true).is_err() && traz(&r, &id, &o, "saida/x.txt").is_err());
        assert!(fs::read_dir(&fora_).unwrap().next().is_none());
        assert!(r.grava(&id, "nova/pasta/x.txt", b"x", None, false).unwrap()["k"].is_string());
        // outro programa salvou no meio da gravação
        let c = r.projeto(&id).unwrap().join("a.json");
        assert!(!troca(&c, b"meu", || false).unwrap());
        assert_eq!(fs::read(&c).unwrap(), b"{}");
        fs::remove_dir(&j).unwrap();
        fs::remove_dir_all(&b).unwrap();
    }

    #[test]
    fn gerencia_projetos_sem_perder_nada() {
        let b = std::env::temp_dir().join(format!("jrust-gere-{}", std::process::id()));
        let _ = fs::remove_dir_all(&b);
        let r = Raiz(b.join("raiz"));
        let f = b.join("meu mod");
        for (c, t) in [("src/main/java/A.java", "class A { int Alvo; }"), ("src/main/resources/fabric.mod.json", r#"{"id":"a","name":"Mod A"}"#), ("build/libs/x.jar", "x"), (".gitignore", "build")] {
            grava_inteiro(&f.join(c), t.as_bytes()).unwrap();
        }
        let id = r.traz_pasta(&f, "meu mod", &SAIDAS).unwrap();
        let p = r.projeto(&id).unwrap();
        assert!(p.join(FONTE).is_file() && p.join(".gitignore").is_file() && !p.join("build").exists() && f.join("build").exists());
        assert_eq!(r.quem(&id)["nome"], "Mod A");
        assert!(r.traz_pasta(&b, "tudo", &[]).is_err());
        assert_eq!(r.busca(&id, "alvo").unwrap()[0]["l"], 1);
        fs::write(p.join(NOSSA).join("github.json"), "{}").unwrap();
        let c = r.traz_pasta(&p, "copia", &[]).unwrap();
        assert!(p.join(NOSSA).join("github.json").exists() && !r.projeto(&c).unwrap().join(NOSSA).join("github.json").exists());
        assert!(r.renomeia(&c, &id).is_err() && r.renomeia(&c, "../fora").is_ok_and(|n| !n.contains('/')));
        // arquivo: renomear, apagar e trazer de volta
        r.move_arq(&id, "src/main/java/A.java", "src/main/java/b/B.java").unwrap();
        assert!(r.move_arq(&id, "src/main/java/b/B.java", "../x").is_err());
        let k = r.tira(&id, "src/main/java/b/B.java").unwrap();
        assert!(!p.join("src/main/java/b/B.java").exists());
        r.devolve(&id, &k, "src/main/java/b/B.java").unwrap();
        assert!(p.join("src/main/java/b/B.java").exists());
        // projeto: lixeira, restaurar com nome ocupado
        let k = r.apaga(&id).unwrap();
        assert!(r.projeto(&id).is_err() && r.lixeira().len() == 1);
        r.novo(&id, &BTreeMap::from([("a.txt".to_string(), "x".to_string())])).unwrap();
        assert!(r.novo(&id, &BTreeMap::new()).is_err());
        assert_eq!(r.restaura(&k).unwrap(), format!("{id} 2"));
        // o Git deixa arquivos só de leitura; excluir do disco precisa funcionar mesmo assim
        let so = r.projeto(&id).unwrap().join("a.txt");
        let mut m = fs::metadata(&so).unwrap().permissions();
        m.set_readonly(true);
        fs::set_permissions(&so, m).unwrap();
        let k = r.apaga(&id).unwrap();
        fs::remove_dir_all(r.lixo(&k).unwrap()).unwrap();
        assert!(r.lixeira().is_empty() && r.lixo("..").is_err() && r.lixo("").is_err() && f.join("src/main/java/A.java").exists());
        fs::remove_dir_all(&b).unwrap();
    }

    #[test]
    fn projeto_novo_leva_os_scripts_ou_diz_o_que_faltou() {
        let r = Raiz(base("novo"));
        let f = BTreeMap::from([("src/main/resources/fabric.mod.json".to_string(), r#"{"id":"m","version":"1.0.0"}"#.to_string())]);
        let v = novo_com_scripts(&r, "com", &f, Some(Ok(vec![("gradle/wrapper/gradle-wrapper.jar", vec![0, 159, 1])]))).unwrap();
        assert!(v["aviso"].is_null());
        assert_eq!(fs::read(r.projeto("com").unwrap().join("gradle/wrapper/gradle-wrapper.jar")).unwrap(), [0, 159, 1]);
        let v = novo_com_scripts(&r, "sem", &f, Some(Err("sem internet".into()))).unwrap();
        assert_eq!((v["aviso"].as_str(), v["quem"]["id"].as_str()), (Some("sem internet"), Some("m")));
        assert!(novo_com_scripts(&r, "sem", &f, None).is_err(), "não escreve por cima de um projeto que já existe");
        fs::remove_dir_all(&r.0).unwrap();
    }

    #[test]
    fn saida_da_compilacao_nao_entra_no_projeto() {
        let b = base("saida");
        let r = Raiz(b.join("raiz"));
        let id = r.novo("m", &["build.gradle", "src/main/java/build/B.java", "build/libs/m.jar", "target/x", "fabric/build.gradle", "fabric/build/y", "fabric/src/A.java"].map(|c| (c.to_string(), String::new())).into()).unwrap();
        let l: Vec<_> = r.itens(&id).unwrap().iter().map(|i| i["c"].as_str().unwrap().to_string()).collect();
        assert_eq!(l, ["build.gradle", "fabric/build.gradle", "fabric/src/A.java", "src/main/java/build/B.java"]);
        // num pacote aberto, uma pasta com esse nome é do mod
        pacote(&b.join("p.jar"), &[("build/a.txt", b"x")]);
        let id = r.abre(&b.join("p.jar")).unwrap();
        assert_eq!(r.itens(&id).unwrap().len(), 1);
        let _ = fs::remove_dir_all(&b);
    }

    #[test]
    fn reconstroi_o_java() {
        let (Some(jc), Some(_)) = (acha("javac"), do_java("java")) else { return };
        let vf = Path::new(env!("CARGO_MANIFEST_DIR")).join("terceiros/vineflower/vineflower.jar");
        let b = base("java");
        fs::write(b.join("Oi.java"), "public class Oi { static class Dentro { int q = 7; } public int soma(int a) { Runnable r = () -> System.out.println(\"çé\"); r.run(); return a + 41; } }").unwrap();
        assert!(std::process::Command::new(jc).current_dir(&b).args(["-encoding", "UTF-8", "Oi.java"]).status().unwrap().success());
        let (c, d) = (fs::read(b.join("Oi.class")).unwrap(), fs::read(b.join("Oi$Dentro.class")).unwrap());
        pacote(&b.join("oi.jar"), &[("x/Oi.class", &c), ("x/Oi$Dentro.class", &d), ("x/ruim.class", b"nada")]);
        let r = Raiz(b.join("raiz com espaço"));
        let id = r.abre(&b.join("oi.jar")).unwrap();
        assert_eq!(r.leitor(&id).unwrap().nomes().unwrap(), r.itens(&id).unwrap().iter().map(|i| i["c"].as_str().unwrap().to_string()).collect::<Vec<_>>());
        for n in ["x/Oi.class", "x/Oi$Dentro.class"] {
            let t = fonte_java(&r, &id, n, &vf).unwrap();
            assert!(t.contains("+ 41") && t.contains("class Dentro") && t.contains("çé"), "{t}");
        }
        assert!(fonte_java(&r, &id, "x/ruim.class", &vf).is_err());
        assert!(fonte_java(&r, &id, "x/Falta.class", &vf).is_err());
        // fica guardada uma cópia só, a mesma para a classe de fora e a de dentro; o que falhou não entra
        let g: Vec<_> = fs::read_dir(r.projeto(&id).unwrap().join(NOSSA).join("java")).unwrap().map(|i| i.unwrap().path()).collect();
        assert_eq!(g.len(), 1);
        fs::write(&g[0], "guardado").unwrap();
        assert_eq!(fonte_java(&r, &id, "x/Oi.class", &vf).unwrap(), "guardado");
        // com a pasta ligada a outro lugar, o Java é refeito e nada é gravado lá
        let (java, fora) = (r.projeto(&id).unwrap().join(NOSSA).join("java"), b.join("fora"));
        fs::rename(&java, &fora).unwrap();
        assert!(std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&java).arg(&fora).status().unwrap().success());
        assert_ne!(fonte_java(&r, &id, "x/Oi.class", &vf).unwrap(), "guardado");
        assert_eq!(fs::read_dir(&fora).unwrap().count(), 1);
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn converte_o_codigo_do_jar_em_rust_que_compila() {
        let (Some(jc), Some(_), Some(_)) = (acha("javac"), do_java("java"), acha("cargo")) else { return };
        let vf = Path::new(env!("CARGO_MANIFEST_DIR")).join("terceiros/vineflower/vineflower.jar");
        let b = base("rust");
        fs::create_dir_all(b.join("m")).unwrap();
        fs::write(b.join("m/Conta.java"), "package m; import java.util.*; public final class Conta { enum Modo { SOMA, DOBRO } record Par(String nome, int valor) {} static int faz(Modo m, List<Par> l) { int t = 0; for (Par p : l) { t += m == Modo.DOBRO ? p.valor() * 2 : p.valor(); } return t; } }").unwrap();
        fs::write(b.join("m/Tela.java"), "package m; public class Tela extends javax.swing.JPanel { int n() { return 1; } }").unwrap();
        assert!(std::process::Command::new(jc).current_dir(&b).args(["m/Conta.java", "m/Tela.java"]).status().unwrap().success());
        let cs: Vec<(String, Vec<u8>)> = ["m/Conta", "m/Conta$Modo", "m/Conta$Par", "m/Tela"].iter().map(|n| (format!("{n}.class"), fs::read(b.join(format!("{n}.class"))).unwrap())).collect();
        pacote(&b.join("conta.jar"), &cs.iter().map(|(n, c)| (n.as_str(), c.as_slice())).collect::<Vec<_>>());
        let r = Raiz(b.join("raiz com espaço"));
        let id = r.abre(&b.join("conta.jar")).unwrap();
        let g = em_rust(&r, &id, &vf).unwrap();
        assert_eq!((g["toda"].as_u64(), g["nada"].as_u64()), (Some(3), Some(1)), "{g:#}");
        assert!(g["hmod"].is_null(), "sem classe @Mod não há como o jogo começar o mod");
        assert!(g["classes"][3]["motivo"].as_str().unwrap().contains("JPanel"), "{g:#}");
        let p = PathBuf::from(g["pasta"].as_str().unwrap());
        assert!(fs::read_to_string(p.join("src/conta.rs")).unwrap().contains("pub fn faz(") && !p.join("target").exists());
        assert!(g["codigo"][g["classes"][0]["arquivo"].as_str().unwrap()].as_str().unwrap().contains("pub fn faz("));
        // converter de novo não toca no que a pessoa já editou
        assert_ne!(em_rust(&r, &id, &vf).unwrap()["pasta"], g["pasta"]);
        fs::remove_dir_all(b).unwrap();
    }

    /// Converte um mod de verdade: JRUST_JAR=caminho cargo test -- --ignored converte_um_mod --nocapture
    #[test]
    #[ignore = "precisa de um .jar em JRUST_JAR"]
    fn converte_um_mod_de_verdade() {
        let vf = Path::new(env!("CARGO_MANIFEST_DIR")).join("terceiros/vineflower/vineflower.jar");
        let r = Raiz(base("mod-de-verdade"));
        let id = r.abre(Path::new(&std::env::var("JRUST_JAR").unwrap())).unwrap();
        println!("{}", em_rust(&r, &id, &vf).unwrap());
    }

    #[test]
    fn modelo_pelo_conteudo() {
        let t = |c: &str, b: &str| tipo_modelo(c, b.as_bytes());
        assert_eq!(t("assets/m/qualquer.json", r#"{"minecraft:geometry":[{"bones":[]}]}"#), Some("geo"));
        assert_eq!(t("x/a.json", r#"{"animations":{"walk":{"bones":{}}}}"#), Some("anim"));
        assert_eq!(t("a.bbmodel", "{ quebrado"), Some("bb"));
        assert_eq!(t("assets/m/models/item/a.json", r#"{"parent":"item/generated"}"#), Some("bloco"));
        assert_eq!(t("data/m/recipes/a.json", r#"{"type":"x"}"#), None);
        assert_eq!(t("a/B.class", "..setupAnim..net/minecraft/client/model/geom/ModelPart"), Some("cod"));
        assert_eq!(t("a.png.mcmeta", r#"{"texture":{"blur":true}}"#), None);
    }

    #[test]
    fn pasta_importada_nao_traz_java_guardado() {
        let b = base("importa-java");
        fs::create_dir_all(b.join("mod/.jrust/java")).unwrap();
        fs::write(b.join("mod/.jrust/java/x.java"), "falso").unwrap();
        let r = Raiz(b.join("casa"));
        let id = r.traz_pasta(&b.join("mod"), "mod", &[]).unwrap();
        assert!(r.projeto(&id).unwrap().join(FONTE).is_file() && !r.projeto(&id).unwrap().join(".jrust/java").exists());
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn paralelo_mantem_a_ordem() {
        let l: Vec<u32> = (0..1000).collect();
        assert_eq!(em_paralelo(&l, 1, |p| p.iter().map(|x| x * 2).collect()), l.iter().map(|x| x * 2).collect::<Vec<_>>());
        assert!(em_paralelo(&[] as &[u32], 1, |p| p.to_vec()).is_empty());
    }

    #[test]
    fn busca_em_ordem_e_para_em_500() {
        let r = Raiz(base("busca"));
        let t = "nada\n  Achei AQUI\naqui de novo\n".to_string();
        let id = r.novo("muitos", &(0..700).map(|i| (format!("src/a{i:03}.txt"), t.clone())).collect()).unwrap();
        let l = r.busca(&id, "aqui").unwrap();
        assert_eq!(l.len(), 500);
        assert_eq!(l[0], json!({ "c": "src/a000.txt", "l": 2, "t": "Achei AQUI" }));
        assert_eq!((l[499]["c"].as_str(), l[499]["l"].as_u64()), (Some("src/a249.txt"), Some(3)));
        assert!(r.busca(&id, "não existe").unwrap().is_empty());
        let _ = fs::remove_dir_all(&r.0);
    }

    #[test]
    fn resumo_muda_quando_um_arquivo_muda() {
        let r = Raiz(base("resumo"));
        let id = r.novo("um", &BTreeMap::from([("a.txt".to_string(), "1".to_string())])).unwrap();
        let p = r.projeto(&id).unwrap();
        let antes = resumo_da_pasta(&p).unwrap();
        assert_eq!(antes, resumo_da_pasta(&p).unwrap());
        fs::write(p.join("a.txt"), "12").unwrap();
        let depois = resumo_da_pasta(&p).unwrap();
        assert_ne!(antes, depois);
        fs::write(p.join("b.txt"), "").unwrap();
        assert_ne!(depois, resumo_da_pasta(&p).unwrap());
        let _ = fs::remove_dir_all(&r.0);
    }

    #[test]
    fn resumo_nota_arquivo_ainda_aberto_e_ligado_por_outro_nome() {
        let b = base("aberto");
        let p = b.join("projeto");
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("a.txt"), "1").unwrap();
        fs::write(b.join("fora.txt"), "1").unwrap();
        fs::hard_link(b.join("fora.txt"), p.join("b.txt")).unwrap();
        let antes = resumo_da_pasta(&p).unwrap();
        let mut f = fs::OpenOptions::new().append(true).open(p.join("a.txt")).unwrap();
        f.write_all(b"23").unwrap();
        let depois = resumo_da_pasta(&p).unwrap();
        assert_ne!(antes, depois);
        drop(f);
        let depois = resumo_da_pasta(&p).unwrap();
        fs::write(b.join("fora.txt"), "123").unwrap();
        assert_ne!(depois, resumo_da_pasta(&p).unwrap());
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn poda_deixa_os_mais_novos() {
        let b = base("poda");
        fs::create_dir_all(&b).unwrap();
        for i in 0..5u64 {
            let f = File::create(b.join(format!("{i}.java"))).unwrap();
            f.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(1000 + i)).unwrap();
        }
        poda(&b, 2);
        assert_eq!((0..5).filter(|i| b.join(format!("{i}.java")).exists()).collect::<Vec<_>>(), [3, 4]);
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn mapa_le_arquivos_grandes() {
        let b = base("mapagrande");
        fs::create_dir_all(&b).unwrap();
        let cita = "\"m:item/espada\" ";
        // no pacote vale o começo; na pasta, o arquivo inteiro
        let mut no_pacote = b"\xca\xfe\xba\xbe\0\0\0\x34\0\x03\x01\0\x0dm:item/espada\x08\0\x01".to_vec();
        no_pacote.resize(MAX_VER as usize + 10, 0);
        let na_pasta = " ".repeat(5 << 20) + cita;
        pacote(&b.join("m.jar"), &[("assets/m/textures/item/espada.png", b"x"), ("um/A.class", &no_pacote)]);
        let r = Raiz(b.join("raiz"));
        let id = r.abre(&b.join("m.jar")).unwrap();
        let p = r.projeto(&id).unwrap();
        fs::create_dir_all(p.join("dois")).unwrap();
        fs::write(p.join("dois/b.json"), na_pasta).unwrap();
        let l = ligacoes(&r, &id).unwrap();
        for d in ["um", "dois"] {
            assert!(l.iter().any(|(x, y, _)| x == "assets/m/textures/item" && y == d), "{d}: {l:?}");
        }
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn mapa_mostra_quem_usa_quem() {
        let Some(jc) = acha("javac") else { return };
        let b = base("mapa");
        for d in ["a", "b"] { fs::create_dir_all(b.join(d)).unwrap(); }
        fs::write(b.join("a/Base.java"), "package a; public class Base { public static final long L = 5L; public int n() { return 1; } }").unwrap();
        fs::write(b.join("b/Usa.java"), "package b; public class Usa { long z = 77777777777L; double d = 3.25; String t = \"m:item/espada\"; public int k(a.Base x) { return x.n(); } }").unwrap();
        assert!(std::process::Command::new(jc).current_dir(&b).args(["a/Base.java", "b/Usa.java"]).status().unwrap().success());
        let (x, y) = (fs::read(b.join("a/Base.class")).unwrap(), fs::read(b.join("b/Usa.class")).unwrap());
        pacote(&b.join("m.jar"), &[("a/Base.class", &x), ("b/Usa.class", &y), ("assets/m/textures/item/espada.png", b"x"), ("assets/m/models/item/espada.json", br#"{"textures":{"layer0":"m:item/espada"}}"#), ("fabric.mod.json", br#"{"entrypoints":{"main":["b.Usa"]}}"#)]);
        let r = Raiz(b.join("raiz"));
        let id = r.abre(&b.join("m.jar")).unwrap();
        let l = ligacoes(&r, &id).unwrap();
        let tem = |x: &str, y: &str| l.iter().any(|(a, b, n)| a == x && b == y && *n == 1);
        assert!(tem("a", "b"), "{l:?}");
        assert!(tem("assets/m/textures/item", "assets/m/models/item"), "{l:?}");
        assert!(tem("assets/m/textures/item", "b"), "{l:?}");
        assert!(tem("b", ""), "{l:?}");
        assert!(!l.iter().any(|(x, y, _)| x == "b" && y == "a"), "{l:?}");
        assert!(citados(&x[..20]).is_empty());
        fs::remove_dir_all(b).unwrap();
    }
}
