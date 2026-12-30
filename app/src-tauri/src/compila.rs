//! Compila um projeto de código-fonte com o Gradle ou o Cargo do próprio projeto, sem terminal.
//! A saída vai para um registro em .jrust, que a tela lê aos poucos. Nada é baixado pelo JRUST:
//! quem baixa dependências é a ferramenta do projeto, como no terminal.

use crate::github::{fora, R};
use crate::projeto::{acha, do_java, sem_janela, Raiz};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tauri::State;

const REGISTRO: &str = ".jrust/compila.log";
/// Existe do começo de uma compilação até ela dar certo. Com ela, o que está em build/libs pode ser velho ou estar pela metade.
const PENDENTE: &str = ".jrust/compilando";
const SCRIPTS: [&str; 4] = ["build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts"];
/// Arquivos que dizem que um .jar é um mod, e não uma biblioteca do projeto.
const MARCAS: [&str; 7] = ["fabric.mod.json", "quilt.mod.json", "META-INF/neoforge.mods.toml", "META-INF/mods.toml", "mcmod.info", "plugin.yml", "paper-plugin.yml"];

#[derive(Debug, PartialEq)]
enum Plano {
    /// O Gradle que vem com o projeto, pelo gradle-wrapper.jar.
    Wrapper,
    /// O Gradle instalado no PC.
    Gradle,
    Cargo(&'static [&'static str]),
}

fn plano(p: &Path) -> R<Plano> {
    let tem = |c: &str| p.join(c).is_file();
    if SCRIPTS.iter().any(|c| tem(c)) {
        return Ok(if tem("gradle/wrapper/gradle-wrapper.jar") { Plano::Wrapper } else { Plano::Gradle });
    }
    if tem("horizon-mod.toml") {
        // com código Rust e sem a tabela [native], o mod do Horizon é WebAssembly
        let nativo = fs::read_to_string(p.join("horizon-mod.toml")).is_ok_and(|t| t.lines().any(|l| l.trim_start().starts_with("[native")));
        return Ok(Plano::Cargo(if tem("Cargo.toml") && !nativo { &["horizon-mod", "build", "--wasm"] } else { &["horizon-mod", "build"] }));
    }
    if tem("Cargo.toml") {
        return Ok(Plano::Cargo(&["build", "--release"]));
    }
    Err("Não achei build.gradle, Cargo.toml nem horizon-mod.toml na pasta do projeto. Copie os scripts do modelo oficial do loader e compile de novo".into())
}

fn nome(pl: &Plano) -> String {
    match pl {
        Plano::Wrapper => "Gradle do projeto".into(),
        Plano::Gradle => "Gradle deste PC".into(),
        Plano::Cargo(a) => format!("cargo {}", a.join(" ")),
    }
}

/// O `java` de um JDK, que tem o compilador; sem JDK, qualquer um: o Gradle pode ter o dele.
fn jdk() -> Option<PathBuf> {
    let c = do_java("javac");
    c.and_then(|c| Some(c.with_file_name(format!("java.{}", c.extension()?.to_string_lossy())))).filter(|j| j.is_file()).or_else(|| do_java("java"))
}

fn comando(p: &Path, pl: &Plano) -> R<Command> {
    // só a saída vai em UTF-8, para os acentos chegarem inteiros. A codificação do código fica com o projeto
    let utf = ["-Dstdout.encoding=UTF-8", "-Dstderr.encoding=UTF-8", "-Dsun.stdout.encoding=UTF-8", "-Dsun.stderr.encoding=UTF-8"];
    // sem daemon: um Gradle aberto depois do fim prenderia os arquivos do projeto no Windows
    let tarefa = ["build", "--console=plain", "--no-daemon"];
    let mut c = match pl {
        Plano::Wrapper => {
            let j = jdk().ok_or("Falta o Java neste PC. Instale o JDK que o loader do mod pede e compile de novo")?;
            let mut c = Command::new(j);
            // o mesmo que o gradlew.bat faz, sem passar pelo cmd
            c.args(utf).args(["-Xmx64m", "-Dorg.gradle.appname=gradlew", "-classpath"]).arg(p.join("gradle/wrapper/gradle-wrapper.jar"));
            c.arg("org.gradle.wrapper.GradleWrapperMain").args(tarefa);
            c
        }
        Plano::Gradle => {
            let g = acha("gradle").ok_or("Este projeto não trouxe o Gradle dele (pasta gradle/wrapper) e o Gradle não está instalado neste PC. Copie o wrapper do modelo oficial do loader ou instale o Gradle")?;
            let antes = std::env::var("GRADLE_OPTS").unwrap_or_default();
            let mut c = Command::new(g);
            c.args(tarefa).env("GRADLE_OPTS", format!("{antes} {}", utf.join(" ")).trim());
            c
        }
        Plano::Cargo(a) => {
            let casa = std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join(r".cargo\bin\cargo.exe")).filter(|c| c.is_file());
            let mut c = Command::new(acha("cargo").or(casa).ok_or("Falta o Rust neste PC. Instale por https://rustup.rs e compile de novo")?);
            c.args(*a).env("CARGO_TERM_COLOR", "never").env_remove("CARGO_TARGET_DIR").env_remove("CARGO_BUILD_TARGET_DIR");
            c
        }
    };
    c.current_dir(p).stdin(Stdio::null());
    Ok(c)
}

/// Caminho como aparece na lista do projeto: relativo e com barras normais.
fn rel(c: &str, base: &Path) -> String {
    let barras = |t: &str| t.trim().trim_start_matches(r"\\?\").replace('\\', "/");
    let c = barras(c);
    // o compilador pode escrever o nome real da pasta, e não o curto (USUARI~1) ou o de um atalho
    let bases = [Some(base.to_path_buf()), base.canonicalize().ok()];
    for b in bases.into_iter().flatten() {
        let b = barras(&b.to_string_lossy());
        let b = b.trim_end_matches('/');
        if c.get(..b.len()).is_some_and(|i| i.eq_ignore_ascii_case(b)) && c[b.len()..].starts_with('/') {
            return c[b.len() + 1..].to_string();
        }
    }
    c
}

/// `caminho:linha:coluna`, como o rustc e o Kotlin escrevem.
fn lugar(t: &str) -> Option<(&str, u64)> {
    let mut p = t.trim().rsplitn(3, ':');
    let (_, l, c) = (p.next()?.parse::<u64>().ok()?, p.next()?.parse().ok()?, p.next()?);
    Some((c, l))
}

fn sem_porcento(t: &str) -> String {
    let (b, mut sai, mut i) = (t.as_bytes(), vec![], 0);
    while i < b.len() {
        let h = (b[i] == b'%').then(|| t.get(i + 1..i + 3).and_then(|x| u8::from_str_radix(x, 16).ok())).flatten();
        sai.push(h.unwrap_or(b[i]));
        i += if h.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&sai).into_owned()
}

/// Erros do javac, do Kotlin, do rustc e do próprio script do Gradle, com arquivo e linha quando há.
fn erros(log: &str, p: &Path) -> Vec<Value> {
    let l: Vec<&str> = log.lines().collect();
    let (mut sai, mut vistos): (Vec<Value>, _) = (vec![], HashSet::new());
    let mut poe = |sai: &mut Vec<Value>, arq: Option<String>, linha: Option<u64>, texto: &str| {
        if sai.len() < 200 && vistos.insert((arq.clone(), linha, texto.to_string())) {
            sai.push(json!({ "arquivo": arq, "linha": linha, "texto": texto.trim() }));
        }
    };
    for (i, t) in l.iter().enumerate() {
        let s = t.trim();
        // javac: C:\mod\A.java:12: error: ';' expected
        if let Some((arq, n, msg)) = s.split_once(": error: ").and_then(|(a, m)| a.rsplit_once(':').and_then(|(arq, n)| Some((arq, n.parse().ok()?, m)))) {
            // "cannot find symbol" só ajuda com o nome, que o javac põe algumas linhas abaixo
            let qual = l[i + 1..].iter().take(4).find_map(|x| x.trim_start().strip_prefix("symbol:")).filter(|_| msg.starts_with("cannot find symbol"));
            poe(&mut sai, Some(rel(arq, p)), Some(n), &qual.map_or(msg.to_string(), |q| format!("{msg}: {}", q.split_whitespace().collect::<Vec<_>>().join(" "))));
        } else if let Some(k) = s.strip_prefix("e: ") {
            // Kotlin novo: e: file:///C:/mod/B.kt:7:15 texto. Antigo: e: C:\mod\B.kt: (7, 15): texto
            if let Some((uri, msg)) = k.strip_prefix("file://").and_then(|u| u.split_once(' ')) {
                let c = sem_porcento(uri);
                let c = if c.as_bytes().get(2) == Some(&b':') { c.trim_start_matches('/') } else { c.as_str() };
                match lugar(c) {
                    Some((arq, n)) => poe(&mut sai, Some(rel(arq, p)), Some(n), msg),
                    None => poe(&mut sai, None, None, k),
                }
            } else if let Some((arq, n, msg)) = k.split_once(": (").and_then(|(a, r)| r.split_once("): ").and_then(|(n, m)| Some((a, n.split(',').next()?.trim().parse().ok()?, m)))) {
                poe(&mut sai, Some(rel(arq, p)), Some(n), msg);
            } else {
                poe(&mut sai, None, None, k);
            }
        } else if t.starts_with("error:") || t.starts_with("error[") {
            // rustc e cargo: a linha seguinte com --> diz onde
            let msg = t.split_once(": ").map_or(*t, |x| x.1);
            if ["could not compile", "aborting due to", "build failed"].iter().any(|x| msg.starts_with(x)) {
                continue;
            }
            match l[i + 1..].iter().take(4).find_map(|x| x.trim_start().strip_prefix("--> ")).and_then(lugar) {
                Some((arq, n)) => poe(&mut sai, Some(rel(arq, p)), Some(n), msg),
                None => poe(&mut sai, None, None, msg),
            }
        }
    }
    if sai.is_empty() {
        // falha do próprio Gradle: script com erro, plugin que não existe, dependência que não baixou
        let depois = |marca: &str| l.iter().position(|t| t.trim() == marca).map(|i| l[i + 1..].iter().map(|t| t.trim()).take_while(|t| !t.is_empty() && !t.starts_with("* ")).collect::<Vec<_>>());
        if let Some(q) = depois("* What went wrong:").filter(|q| !q.is_empty()) {
            let onde = depois("* Where:").and_then(|o| o.first().and_then(|o| Some((o.split_once('\'')?.1.rsplit_once('\'')?.0.to_string(), o.rsplit_once("line: ")?.1.trim().parse::<u64>().ok()?))));
            let texto = q.iter().take(3).map(|t| t.trim_start_matches("> ")).collect::<Vec<_>>().join(" ");
            poe(&mut sai, onde.as_ref().map(|o| rel(&o.0, p)), onde.map(|o| o.1), &texto);
        }
    }
    sai
}

/// Texto da saída sem os códigos de cor do terminal, que algumas ferramentas mandam mesmo para um arquivo.
fn sem_cor(b: &[u8]) -> String {
    let t = String::from_utf8_lossy(b);
    let mut p = t.split("\x1b[");
    let mut sai = p.next().unwrap_or_default().to_string();
    for x in p {
        sai.push_str(x.find(|c: char| ('@'..='~').contains(&c)).map_or("", |i| &x[i + 1..]));
    }
    sai
}

/// O que instalar ou conferir no PC quando o erro não é do código.
fn dica(log: &str) -> Option<String> {
    // o Gradle diz a versão exata: "requires at least JVM runtime version 25"
    if let Some(v) = log.split("at least JVM runtime version ").nth(1).map(|t| t.chars().take_while(char::is_ascii_digit).collect::<String>()).filter(|v| !v.is_empty()) {
        return Some(format!("O projeto pede o JDK {v} ou mais novo, e o Java usado é mais antigo. Instale o JDK {v} e compile de novo"));
    }
    dica_fixa(log).map(String::from)
}

fn dica_fixa(log: &str) -> Option<&'static str> {
    let tem = |l: &[&str]| l.iter().any(|x| log.contains(x));
    if tem(&["no such command: `horizon-mod`"]) {
        Some("Falta a ferramenta do Horizon. Instale com: cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod")
    } else if tem(&["Unsupported class file major version", "UnsupportedClassVersionError", "No matching toolchains", "invalid source release"]) || (tem(&["release version"]) && tem(&["not supported"])) {
        Some("O Java deste PC não é o que o projeto pede. Instale o JDK da versão que o loader exige e compile de novo")
    } else if tem(&["linker `link.exe` not found"]) {
        Some("Falta o compilador C++ da Microsoft. Instale as Build Tools do Visual Studio com a opção Desenvolvimento para desktop com C++")
    } else if tem(&["target may not be installed", "can't find crate for `std`", "can't find crate for `core`"]) {
        Some("Falta um alvo do Rust neste PC. O registro mostra o comando rustup target add que instala")
    } else if tem(&["UnknownHostException", "Connection timed out", "Connection refused", "No route to host", "failed to download", "Could not GET", "Could not HEAD", "Received status code", "Network is unreachable", "failed to query replaced source registry"]) {
        Some("A ferramenta não conseguiu baixar o que o projeto pede. Confira a internet, espere um pouco e compile de novo")
    } else {
        None
    }
}

/// Arquivos da pasta que servem, do mais novo para o mais velho.
fn novos(pasta: &Path, serve: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let mut l: Vec<_> = fs::read_dir(pasta).into_iter().flatten().flatten().map(|a| a.path()).filter(|a| a.is_file() && serve(&a.file_name().unwrap_or_default().to_string_lossy().to_lowercase())).collect();
    l.sort_by_key(|a| std::cmp::Reverse(fs::metadata(a).and_then(|m| m.modified()).ok()));
    l
}

fn tem_dentro(j: &Path, marcas: &[&str]) -> bool {
    File::open(j).ok().and_then(|f| zip::ZipArchive::new(f).ok()).is_some_and(|mut z| marcas.iter().any(|m| z.by_name(m).is_ok()))
}

/// Pastas build/libs do projeto e dos subprojetos, como em mods para vários loaders.
fn libs(p: &Path, fundo: u8, sai: &mut Vec<PathBuf>) {
    if p.join("build/libs").is_dir() {
        sai.push(p.join("build/libs"));
    }
    for d in fs::read_dir(p).into_iter().flatten().flatten().filter(|_| fundo > 0) {
        let n = d.file_name().to_string_lossy().to_lowercase();
        if d.file_type().is_ok_and(|t| t.is_dir()) && !n.starts_with('.') && !["build", "src", "run", "gradle", "out", "target", "node_modules"].contains(&n.as_str()) {
            libs(&d.path(), fundo - 1, sai);
        }
    }
}

/// O que a compilação deixou pronto: o .jar de cada loader, o .hmod ou a biblioteca do Cargo.
fn pacotes(p: &Path, pl: &Plano) -> Vec<String> {
    let l: Vec<PathBuf> = match pl {
        Plano::Cargo(a) if a[0] == "horizon-mod" => novos(&p.join("target/horizon-mod"), |n| n.ends_with(".hmod")).into_iter().take(1).collect(),
        Plano::Cargo(_) => novos(&p.join("target/release"), |n| [".dll", ".so", ".dylib", ".wasm"].iter().any(|x| n.ends_with(x))),
        _ => {
            let mut pastas = vec![];
            libs(p, 2, &mut pastas);
            let jar = |d: &Path| novos(d, |n| n.ends_with(".jar") && !["-sources.jar", "-dev.jar", "-javadoc.jar", "-dev-shadow.jar", "-slim.jar"].iter().any(|x| n.ends_with(x)));
            let mods: Vec<_> = pastas.iter().filter_map(|d| jar(d).into_iter().find(|j| tem_dentro(j, &MARCAS))).collect();
            if mods.is_empty() { jar(&p.join("build/libs")).into_iter().take(1).collect() } else { mods }
        }
    };
    let mut l: Vec<String> = l.iter().map(|c| rel(&c.to_string_lossy(), p)).collect();
    l.sort_by_key(|c| (c.matches('/').count(), c.clone()));
    l
}

/// O .jar compilado que serve para o loader do teste. Um que não diz o loader também vale; um de outro loader, não.
pub(crate) fn jar_para(p: &Path, loader: &str) -> R<PathBuf> {
    let marcas: &[&str] = match loader {
        "Fabric" => &["fabric.mod.json"],
        "Quilt" => &["quilt.mod.json", "fabric.mod.json"],
        "NeoForge" => &["META-INF/neoforge.mods.toml", "META-INF/mods.toml"],
        "Forge" => &["META-INF/mods.toml", "mcmod.info"],
        _ => &[],
    };
    let l: Vec<PathBuf> = pacotes(p, &Plano::Wrapper).iter().map(|c| p.join(c)).collect();
    if !l.is_empty() && p.join(PENDENTE).exists() {
        return Err("A última compilação deste projeto não terminou bem. Compile de novo antes de testar".into());
    }
    // uma compilação feita fora do JRUST também pode ter parado no meio
    let l: Vec<PathBuf> = l.into_iter().filter(|j| File::open(j).is_ok_and(|f| zip::ZipArchive::new(f).is_ok())).collect();
    if l.is_empty() {
        return Err("Este projeto é código-fonte e ainda não foi compilado. Aperte Compilar e teste de novo".into());
    }
    let serve = marcas.iter().find_map(|m| l.iter().find(|j| tem_dentro(j, &[*m])));
    let serve = serve.or_else(|| l.iter().find(|j| marcas.is_empty() || !tem_dentro(j, &MARCAS)));
    serve.cloned().ok_or_else(|| format!("O pacote compilado não é para {loader}. Escolha uma instância com o loader do mod"))
}

struct Obra {
    filho: Child,
    plano: Plano,
    pasta: PathBuf,
    ini: Instant,
    /// Segundos que levou, gravados quando termina.
    levou: Option<u64>,
    parado: bool,
}

/// Compilações abertas, uma por projeto. A última fica guardada para a tela reler o resultado.
#[derive(Default, Clone)]
pub struct Obras(Arc<Mutex<HashMap<String, Obra>>>);

/// Fecha o compilador e o que ele abriu: o Gradle e o Cargo trabalham com processos filhos.
fn mata(f: &mut Child) {
    let _ = sem_janela(Command::new("taskkill").args(["/T", "/F", "/PID", &f.id().to_string()])).output();
    let _ = f.kill();
}

impl Obras {
    fn abertas(&self) -> R<std::sync::MutexGuard<'_, HashMap<String, Obra>>> {
        self.0.lock().map_err(|_| "Algo falhou dentro do programa".into())
    }

    pub fn para_todas(&self) {
        for x in self.0.lock().unwrap_or_else(|e| e.into_inner()).values_mut() {
            if matches!(x.filho.try_wait(), Ok(None)) {
                mata(&mut x.filho);
            }
        }
    }
}

fn abre(r: &Raiz, o: &Obras, id: &str) -> R<Value> {
    let p = r.projeto(id)?;
    if p.join(".jrust/projeto.json").is_file() {
        return Err("Este projeto veio de um pacote e não tem código-fonte para compilar. Use Gerar".into());
    }
    let mut g = o.abertas()?;
    if g.get_mut(id).is_some_and(|x| matches!(x.filho.try_wait(), Ok(None))) {
        return Err("Este projeto já está compilando".into());
    }
    let pl = plano(&p)?;
    let mut c = comando(&p, &pl)?;
    let falhou = |_| "Não consegui criar o registro da compilação".to_string();
    fs::create_dir_all(p.join(".jrust")).map_err(falhou)?;
    let reg = File::create(p.join(REGISTRO)).map_err(falhou)?;
    c.stderr(reg.try_clone().map_err(falhou)?).stdout(reg);
    fs::write(p.join(PENDENTE), "").map_err(falhou)?;
    let filho = sem_janela(&mut c).spawn().map_err(|_| format!("O Windows não deixou abrir o {}", if matches!(pl, Plano::Cargo(_)) { "Cargo" } else { "Gradle" }))?;
    let com = nome(&pl);
    g.insert(id.to_string(), Obra { filho, plano: pl, pasta: p, ini: Instant::now(), levou: None, parado: false });
    Ok(json!({ "com": com }))
}

/// Linhas novas do registro e, quando termina, os erros e o que ficou pronto.
fn ve(o: &Obras, id: &str, de: u64) -> R<Value> {
    let mut g = o.abertas()?;
    let Some(x) = g.get_mut(id) else { return Ok(json!({ "aberto": false, "nunca": true, "linhas": [], "de": 0 })) };
    let fim = match x.filho.try_wait() {
        Ok(None) => None,
        Ok(Some(s)) => Some(s.code().unwrap_or(-1)),
        Err(_) => Some(-1),
    };
    const PARTE: u64 = 256 << 10;
    let (mut b, mut total) = (vec![], 0);
    if let Ok(mut f) = File::open(x.pasta.join(REGISTRO)) {
        total = f.metadata().map_or(0, |m| m.len());
        if f.seek(SeekFrom::Start(de)).is_ok() {
            let _ = f.take(PARTE).read_to_end(&mut b);
        }
    }
    let resta = de + (b.len() as u64) < total;
    // só linhas inteiras enquanto ainda vem mais
    let n = if fim.is_some() && !resta || b.len() as u64 == PARTE && !b.contains(&b'\n') { b.len() } else { b.iter().rposition(|c| *c == b'\n').map_or(0, |i| i + 1) };
    let linhas: Vec<_> = sem_cor(&b[..n]).lines().filter(|l| !l.trim().is_empty()).map(String::from).collect();
    let de = de + n as u64;
    let Some(codigo) = fim.filter(|_| !resta) else {
        return Ok(json!({ "aberto": true, "linhas": linhas, "de": de, "segundos": x.ini.elapsed().as_secs() }));
    };
    let levou = *x.levou.get_or_insert(x.ini.elapsed().as_secs());
    let ok = codigo == 0 && !x.parado;
    if ok {
        let _ = fs::remove_file(x.pasta.join(PENDENTE));
    }
    // os erros ficam no fim do registro; 4 MB bastam e não pesam
    let mut log = vec![];
    if let Ok(mut f) = File::open(x.pasta.join(REGISTRO)) {
        let _ = f.seek(SeekFrom::Start(total.saturating_sub(4 << 20)));
        let _ = f.read_to_end(&mut log);
    }
    let log = sem_cor(&log);
    let achados = if ok { vec![] } else { erros(&log, &x.pasta) };
    let prontos = if ok { pacotes(&x.pasta, &x.plano) } else { vec![] };
    Ok(json!({ "aberto": false, "codigo": codigo, "parado": x.parado, "linhas": linhas, "de": de, "segundos": levou, "erros": achados, "dica": if ok { None } else { dica(&log) }, "pacotes": prontos }))
}

fn para(o: &Obras, id: &str) -> R<()> {
    if let Some(x) = o.abertas()?.get_mut(id) {
        if matches!(x.filho.try_wait(), Ok(None)) {
            x.parado = true;
            mata(&mut x.filho);
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn cp_abre(id: String, raiz: State<'_, Raiz>, obras: State<'_, Obras>) -> R<Value> {
    let (r, o) = (raiz.inner().clone(), obras.inner().clone());
    fora(move || abre(&r, &o, &id)).await
}

#[tauri::command]
pub async fn cp_ve(id: String, de: u64, obras: State<'_, Obras>) -> R<Value> {
    let o = obras.inner().clone();
    fora(move || ve(&o, &id, de)).await
}

#[tauri::command]
pub async fn cp_para(id: String, obras: State<'_, Obras>) -> R<()> {
    let o = obras.inner().clone();
    fora(move || para(&o, &id)).await
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use std::time::{Duration, Instant};

    fn base(n: &str) -> PathBuf {
        let b = std::env::temp_dir().join(format!("jrust-compila-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&b);
        fs::create_dir_all(&b).unwrap();
        b
    }

    fn poe(p: &Path, l: &[(&str, &str)]) {
        for (c, t) in l {
            let c = p.join(c);
            fs::create_dir_all(c.parent().unwrap()).unwrap();
            fs::write(c, t).unwrap();
        }
    }

    fn jar(p: &Path, dentro: &str) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        let mut z = zip::ZipWriter::new(fs::File::create(p).unwrap());
        z.start_file(dentro, zip::write::SimpleFileOptions::default()).unwrap();
        z.finish().unwrap();
        // o mais novo vence: garante horas diferentes
        std::thread::sleep(Duration::from_millis(20));
    }

    #[test]
    fn escolhe_a_ferramenta_pelos_arquivos() {
        let b = base("plano");
        for (n, l, quer) in [
            ("w", &["build.gradle", "gradle/wrapper/gradle-wrapper.jar"][..], Plano::Wrapper),
            ("g", &["settings.gradle.kts"], Plano::Gradle),
            ("gc", &["build.gradle.kts", "Cargo.toml"], Plano::Gradle),
            ("c", &["Cargo.toml"], Plano::Cargo(&["build", "--release"])),
            ("h", &["horizon-mod.toml"], Plano::Cargo(&["horizon-mod", "build"])),
        ] {
            let p = b.join(n);
            l.iter().for_each(|c| poe(&p, &[(c, "")]));
            assert_eq!(plano(&p).unwrap(), quer, "{n}");
        }
        // Horizon com código: nativo compila direto; sem [native] vira WebAssembly
        poe(&b.join("hw"), &[("horizon-mod.toml", "id = \"a\""), ("Cargo.toml", "")]);
        assert_eq!(plano(&b.join("hw")).unwrap(), Plano::Cargo(&["horizon-mod", "build", "--wasm"]));
        poe(&b.join("hn"), &[("horizon-mod.toml", "id = \"a\"\n[native]\n"), ("Cargo.toml", "")]);
        assert_eq!(plano(&b.join("hn")).unwrap(), Plano::Cargo(&["horizon-mod", "build"]));
        poe(&b.join("n"), &[("src/main/java/A.java", "")]);
        assert!(plano(&b.join("n")).unwrap_err().contains("build.gradle"));
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn erros_do_java_com_arquivo_e_linha() {
        let p = Path::new(r"C:\Users\Zé\Documents\JRUST Studio\Projetos\meu mod");
        let log = "> Task :compileJava FAILED\nC:\\Users\\Zé\\Documents\\JRUST Studio\\Projetos\\meu mod\\src\\main\\java\\A.java:12: error: ';' expected\n        int x = 1\n                 ^\n1 error\n\nFAILURE: Build failed with an exception.\n\n* What went wrong:\nExecution failed for task ':compileJava'.\n> Compilation failed; see the compiler output below.\n  C:\\Users\\Zé\\Documents\\JRUST Studio\\Projetos\\meu mod\\src\\main\\java\\A.java:12: error: ';' expected\n\n* Try:\n> Run with --info\n";
        let e = erros(log, p);
        assert_eq!(e.len(), 1, "{e:?}");
        assert_eq!((e[0]["arquivo"].as_str(), e[0]["linha"].as_u64(), e[0]["texto"].as_str()), (Some("src/main/java/A.java"), Some(12), Some("';' expected")));
    }

    #[test]
    fn simbolo_que_falta_aparece_no_erro() {
        let e = erros("/m/A.java:7: error: cannot find symbol\n        return a * fator;\n                   ^\n  symbol:   variable fator\n  location: class A\n", Path::new("/m"));
        assert_eq!(e[0]["texto"], "cannot find symbol: variable fator");
    }

    #[test]
    fn erros_do_kotlin_do_rust_e_do_script() {
        let e = erros("e: file:///C:/JRUST%20Studio/m/src/main/kotlin/B.kt:7:15 Unresolved reference 'x'.\n", Path::new(r"C:\JRUST Studio\m"));
        assert_eq!((e[0]["arquivo"].as_str(), e[0]["linha"].as_u64(), e[0]["texto"].as_str()), (Some("src/main/kotlin/B.kt"), Some(7), Some("Unresolved reference 'x'.")));
        let e = erros("error[E0425]: cannot find value `y` in this scope\n --> src\\lib.rs:3:5\n  |\nerror: could not compile `m` (lib) due to 1 previous error\n", Path::new(r"C:\m"));
        assert_eq!(e.len(), 1, "{e:?}");
        assert_eq!((e[0]["arquivo"].as_str(), e[0]["linha"].as_u64()), (Some("src/lib.rs"), Some(3)));
        let e = erros("FAILURE: Build failed with an exception.\n\n* Where:\nBuild file 'C:\\m\\build.gradle' line: 4\n\n* What went wrong:\nPlugin [id: 'x'] was not found\n\n* Try:\n> x\n", Path::new(r"C:\m"));
        assert_eq!((e[0]["arquivo"].as_str(), e[0]["linha"].as_u64(), e[0]["texto"].as_str()), (Some("build.gradle"), Some(4), Some("Plugin [id: 'x'] was not found")));
        assert!(erros("> Task :compileJava\nBUILD SUCCESSFUL in 2s\n", Path::new("x")).is_empty());
    }

    #[test]
    fn dica_para_o_que_falta_no_pc() {
        assert!(dica("Unsupported class file major version 69").unwrap().contains("Java"));
        assert!(dica("error: no such command: `horizon-mod`").unwrap().contains("cargo install"));
        assert!(dica("java.net.UnknownHostException: maven.fabricmc.net").unwrap().contains("internet"));
        assert!(dica("> Could not HEAD 'https://repo.maven.apache.org/x.pom'. Received status code 429 from server: Too Many Requests").unwrap().contains("baixar"));
        assert!(dica("error: linker `link.exe` not found").unwrap().contains("Visual Studio"));
        assert!(dica("Dependency requires at least JVM runtime version 25. This build uses a Java 21 JVM.").unwrap().contains("JDK 25"));
        assert!(dica("BUILD SUCCESSFUL").is_none());
    }

    #[test]
    fn registro_sem_codigos_de_cor() {
        assert_eq!(sem_cor(b" \x1b[1m\x1b[92mok\x1b[23;0m Completed \x1b[4mmerge\x1b[23;0m em 2s\n"), " ok Completed merge em 2s\n");
        assert_eq!(sem_cor("Compilação [main] ✓".as_bytes()), "Compilação [main] ✓");
    }

    #[test]
    fn acha_o_mod_e_ignora_fontes_e_bibliotecas() {
        let b = base("pacotes");
        jar(&b.join("build/libs/m-1.0.jar"), "fabric.mod.json");
        jar(&b.join("build/libs/m-1.1.jar"), "fabric.mod.json");
        jar(&b.join("build/libs/m-1.1-sources.jar"), "fabric.mod.json");
        jar(&b.join("neoforge/build/libs/n-1.1.jar"), "META-INF/neoforge.mods.toml");
        jar(&b.join("common/build/libs/c-1.1.jar"), "dev/A.class");
        assert_eq!(pacotes(&b, &Plano::Wrapper), ["build/libs/m-1.1.jar", "neoforge/build/libs/n-1.1.jar"]);
        // o teste no jogo leva o .jar do loader da instância, mesmo em um subprojeto
        assert!(jar_para(&b, "NeoForge").unwrap().ends_with("n-1.1.jar") && jar_para(&b, "Fabric").unwrap().ends_with("m-1.1.jar"));
        assert!(jar_para(&b.join("vazio"), "Fabric").unwrap_err().contains("não foi compilado"));
        assert!(jar_para(&b, "Forge").unwrap_err().contains("não é para Forge"));
        assert!(jar_para(&b.join("common"), "Forge").unwrap().ends_with("c-1.1.jar"));
        // parou no meio: nem o pacote pela metade nem o da vez anterior servem
        poe(&b, &[("meio/build/libs/x.jar", "PK"), (PENDENTE, "")]);
        assert!(jar_para(&b.join("meio"), "Fabric").unwrap_err().contains("não foi compilado"));
        assert!(jar_para(&b, "Fabric").unwrap_err().contains("não terminou bem"));
        fs::remove_file(b.join(PENDENTE)).unwrap();
        fs::remove_dir_all(b.join("meio")).unwrap();
        assert!(jar_para(&b, "Fabric").is_ok());
        poe(&b, &[("target/horizon-mod/a.hmod", "x")]);
        assert_eq!(pacotes(&b, &Plano::Cargo(&["horizon-mod", "build"])), ["target/horizon-mod/a.hmod"]);
        fs::remove_dir_all(b).unwrap();
    }

    fn espera(o: &Obras, id: &str) -> (Value, Vec<String>) {
        espera_ate(o, id, 240)
    }

    fn espera_ate(o: &Obras, id: &str, segundos: u64) -> (Value, Vec<String>) {
        let (mut de, mut l, ini) = (0, vec![], Instant::now());
        loop {
            let v = ve(o, id, de).unwrap();
            de = v["de"].as_u64().unwrap();
            l.extend(v["linhas"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()));
            if v["aberto"] == false {
                return (v, l);
            }
            assert!(ini.elapsed() < Duration::from_secs(segundos), "{l:?}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Usa o Cargo de verdade, que já existe onde estes testes rodam.
    #[test]
    fn compila_mostra_o_erro_e_compila_de_novo() {
        let b = base("cargo");
        let r = Raiz(b.clone());
        let p = b.join("Projetos/meu mod");
        poe(&p, &[(".jrust/fonte", "novo"), ("Cargo.toml", "[package]\nname = \"m\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[lib]\ncrate-type = [\"cdylib\"]\n[workspace]\n"), ("src/lib.rs", "pub fn a() -> i32 { faltou }\n")]);
        let o = Obras::default();
        abre(&r, &o, "meu mod").unwrap();
        let (v, l) = espera(&o, "meu mod");
        assert_ne!(v["codigo"], 0);
        assert!(l.iter().any(|x| x.contains("Compiling m")), "{l:?}");
        assert_eq!((v["erros"][0]["arquivo"].as_str(), v["erros"][0]["linha"].as_u64()), (Some("src/lib.rs"), Some(1)));
        assert!(v["pacotes"].as_array().unwrap().is_empty());
        assert!(p.join(PENDENTE).exists(), "a compilação falhou");
        poe(&p, &[("src/lib.rs", "pub fn a() -> i32 { 1 }\n")]);
        abre(&r, &o, "meu mod").unwrap();
        let (v, l) = espera(&o, "meu mod");
        assert_eq!(v["codigo"], 0, "{l:?}");
        assert!(v["erros"].as_array().unwrap().is_empty());
        assert_eq!(v["pacotes"].as_array().unwrap().len(), 1);
        assert!(!p.join(PENDENTE).exists(), "a compilação deu certo");
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn uma_por_vez_e_da_para_parar() {
        let b = base("para");
        let r = Raiz(b.clone());
        poe(&b.join("Projetos/m"), &[(".jrust/fonte", "novo"), ("Cargo.toml", "[package]\nname = \"m\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n"), ("src/lib.rs", ""), ("build.rs", "fn main() { std::thread::sleep(std::time::Duration::from_secs(20)) }")]);
        poe(&b.join("Projetos/pacote"), &[(".jrust/projeto.json", r#"{"pacote":"original.jar","sha":"","extraidos":[]}"#)]);
        let o = Obras::default();
        assert!(abre(&r, &o, "pacote").unwrap_err().contains("pacote"));
        abre(&r, &o, "m").unwrap();
        assert!(abre(&r, &o, "m").unwrap_err().contains("já está"));
        let ini = Instant::now();
        para(&o, "m").unwrap();
        let (v, _) = espera(&o, "m");
        assert!(v["parado"] == true && ini.elapsed() < Duration::from_secs(10));
        assert!(b.join("Projetos/m").join(PENDENTE).exists(), "a compilação foi parada");
        let _ = fs::remove_dir_all(b);
    }

    /// Usa o Gradle e o JDK do PC. Sem eles, termina cedo.
    #[test]
    fn compila_com_o_gradle_do_pc() {
        if acha("gradle").is_some() && do_java("javac").is_some() {
            com_gradle("gradle", false);
        }
    }

    /// O caminho de quase todo mod. Na primeira vez baixa o Gradle; sem o do PC para criar o wrapper, termina cedo.
    #[test]
    fn compila_com_o_wrapper() {
        if acha("gradle").is_some() && do_java("javac").is_some() {
            com_gradle("wrapper", true);
        }
    }

    /// Baixa o Minecraft e o loader. Recebe em JRUST_NOVO o que .github/testes/novo.mjs tirou do formulário.
    #[test]
    #[ignore]
    fn projeto_novo_compila_de_verdade() {
        let v: Value = serde_json::from_slice(&fs::read(std::env::var("JRUST_NOVO").unwrap()).unwrap()).unwrap();
        let b = base("novo");
        let r = Raiz(b.clone());
        let pedido = serde_json::from_value(v["modelo"].clone()).unwrap();
        let arquivos = serde_json::from_value(v["arquivos"].clone()).unwrap();
        let n = crate::projeto::novo_com_scripts(&r, "meu mod", &arquivos, Some(crate::modelo::scripts(&pedido, crate::modelo::busca))).unwrap();
        assert!(n["aviso"].is_null(), "{}", n["aviso"]);
        println!("{}", fs::read_to_string(b.join("Projetos/meu mod/gradle.properties")).unwrap());
        let o = Obras::default();
        abre(&r, &o, "meu mod").unwrap();
        let (v, l) = espera_ate(&o, "meu mod", 2400);
        println!("{}", l.join("\n"));
        assert_eq!((v["codigo"].as_i64(), v["pacotes"][0].as_str()), (Some(0), Some("build/libs/projeto_de_teste-1.0.0.jar")), "{v:#}");
        assert!(tem_dentro(&b.join("Projetos/meu mod/build/libs/projeto_de_teste-1.0.0.jar"), &MARCAS));
        let _ = fs::remove_dir_all(b);
    }

    fn com_gradle(n: &str, wrapper: bool) {
        let b = base(n);
        let r = Raiz(b.clone());
        let p = b.join("Projetos/meu mod");
        poe(&p, &[(".jrust/fonte", "novo"), ("settings.gradle", "rootProject.name = 'm'"), ("build.gradle", "plugins { id 'java' }\nversion = '1.0'\n"), ("src/main/resources/fabric.mod.json", "{\"id\":\"m\"}"), ("src/main/java/A.java", "class A {\n  int x = faltou;\n}\n")]);
        if wrapper {
            assert!(Command::new(acha("gradle").unwrap()).args(["wrapper", "--no-daemon"]).current_dir(&p).status().unwrap().success());
            assert_eq!(plano(&p).unwrap(), Plano::Wrapper);
            // Sem isto o wrapper baixa o Gradle numa tentativa só, e uma queda de rede reprova o teste.
            let f = p.join("gradle/wrapper/gradle-wrapper.properties");
            let t = fs::read_to_string(&f).unwrap();
            fs::write(&f, format!("{}\nretries=4\nretryBackOffMs=2000\n", t.lines().filter(|l| !l.starts_with("retr")).collect::<Vec<_>>().join("\n"))).unwrap();
        }
        let o = Obras::default();
        abre(&r, &o, "meu mod").unwrap();
        let (v, l) = espera(&o, "meu mod");
        assert_eq!((v["erros"][0]["arquivo"].as_str(), v["erros"][0]["linha"].as_u64()), (Some("src/main/java/A.java"), Some(2)), "{l:#?}");
        poe(&p, &[("src/main/java/A.java", "class A {}\n")]);
        abre(&r, &o, "meu mod").unwrap();
        let (v, l) = espera(&o, "meu mod");
        assert_eq!((v["codigo"].as_i64(), v["pacotes"][0].as_str()), (Some(0), Some("build/libs/m-1.0.jar")), "{l:#?}");
        fs::remove_dir_all(b).unwrap();
    }
}
