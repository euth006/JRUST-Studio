//! Salva um projeto no GitHub em dois passos. `prepara` só lê e monta a lista do que vai mudar;
//! `salva` envia exatamente essa lista, depois que a pessoa confirmou. Nada é publicado antes do último pedido.

use crate::github::{Falha, ESPERE};
use crate::projeto::{grava_inteiro, FONTE, MAX_VER, NOSSA, SAIDAS};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const MAX_MUDANCAS: usize = 3000;
const MAX_ENVIO: u64 = 100 << 20;
/// Texto que cabe em um pedido de árvore. Passou disso, a árvore é montada em partes.
const MAX_PEDIDO: usize = 3 << 20;
const PADRAO: &str = "Salvo pelo JRUST Studio";

/// Quem conversa com o GitHub. Nos testes é um GitHub de mentira, na memória.
pub(crate) trait Fala {
    fn pede(&self, metodo: &str, caminho: &str, corpo: Option<&Value>) -> Result<(u16, Value), Falha>;
}

/// O que o JRUST salvou por último, em `.jrust/github.json`. Serve para saber o que é dele no repositório.
#[derive(Serialize, Deserialize, Default)]
struct Marca {
    repo: String,
    ramo: String,
    commit: String,
    arquivos: BTreeMap<String, String>,
    /// Os que o JRUST enviou. Só eles podem sair do GitHub quando somem do projeto.
    #[serde(default)]
    enviados: BTreeSet<String>,
}

struct Mud {
    tipo: &'static str,
    /// Passa por cima de algo que o JRUST não colocou lá.
    alheia: bool,
    sha: String,
    modo: String,
    arq: PathBuf,
}

pub(crate) struct Plano {
    pub(crate) vez: u64,
    pasta: PathBuf,
    repo: String,
    ramo: String,
    privado: bool,
    /// Veio de um pacote: as classes compiladas ficam no original e não vão.
    pacote: bool,
    /// Último commit do ramo quando a pessoa conferiu. `None`: repositório vazio.
    cabeca: Option<String>,
    arvore: Option<String>,
    mudancas: BTreeMap<String, Mud>,
    /// Ficam só no computador: segredos, saídas de compilação, pastas de ferramentas e arquivos grandes.
    fora: Vec<String>,
    locais: BTreeMap<String, String>,
    /// Enviados antes, neste mesmo repositório e ramo.
    enviados: BTreeSet<String>,
}

impl Plano {
    pub(crate) fn nada(&self) -> bool {
        self.mudancas.is_empty()
    }

    /// Guarda o repositório do projeto e o que é do JRUST nele. Sem a marca, o próximo salvar só deixa de apagar no GitHub o que sumiu daqui.
    fn marca(&self, commit: &str) -> bool {
        let enviados = self.enviados.iter().chain(self.mudancas.keys()).filter(|c| self.locais.contains_key(*c)).cloned().collect();
        let m = Marca { repo: self.repo.clone(), ramo: self.ramo.clone(), commit: commit.into(), arquivos: self.locais.clone(), enviados };
        fs::create_dir_all(self.pasta.join(NOSSA)).is_ok() && grava_inteiro(&self.pasta.join(NOSSA).join("github.json"), &serde_json::to_vec(&m).unwrap_or_default()).is_ok()
    }

    /// Nada a enviar: o projeto passa a apontar para este repositório.
    pub(crate) fn liga(&self) -> Value {
        if let Some(c) = &self.cabeca {
            self.marca(c);
        }
        json!({ "nada": true, "fora": self.fora })
    }

    pub(crate) fn resumo(&self) -> Value {
        let m: Vec<_> = self.mudancas.iter().map(|(c, m)| json!({ "c": c, "tipo": m.tipo, "alheia": m.alheia })).collect();
        json!({ "vez": self.vez, "repo": self.repo, "ramo": self.ramo, "privado": self.privado, "vazio": self.cabeca.is_none(), "pacote": self.pacote, "mudancas": m, "fora": self.fora })
    }
}

fn outra(t: impl Into<String>) -> Falha {
    Falha::Outra(t.into())
}

/// A mesma soma que o Git usa para um arquivo. Com ela dá para comparar sem baixar nada.
fn git_sha(b: &[u8]) -> String {
    let mut s = Sha1::new();
    s.update(format!("blob {}\0", b.len()));
    s.update(b);
    s.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn mensagem(t: &str) -> String {
    let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect();
    if t.is_empty() { PADRAO.into() } else { t }
}

/// Deixa um caminho pronto para entrar em um endereço.
fn url(c: &str) -> String {
    c.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn repo_ok(repo: &str) -> Result<(), Falha> {
    let ok = |s: &str| !s.is_empty() && s != "." && s != ".." && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    match repo.split_once('/') {
        Some((d, n)) if ok(d) && ok(n) => Ok(()),
        _ => Err(outra("Repositório inválido")),
    }
}

fn recusa(n: u16, v: &Value) -> Falha {
    let m = v["message"].as_str().unwrap_or("").to_lowercase();
    outra(match n {
        _ if m.contains("secret") => "O GitHub barrou porque achou uma senha ou chave dentro de um arquivo. Tire-a do projeto e salve de novo".to_string(),
        403 if !m.contains("rate limit") && !m.contains("abuse") => "O JRUST ainda não tem permissão para salvar neste repositório. Aprove a permissão de arquivos no GitHub e tente de novo".into(),
        403 | 429 => ESPERE.into(),
        404 => "O GitHub não encontrou este repositório. Confira se o JRUST ainda pode vê-lo".into(),
        409 | 422 if ["protected", "pull request", "rule"].iter().any(|p| m.contains(p)) => "Este ramo é protegido no GitHub e não aceita salvar direto".into(),
        500.. => format!("O GitHub respondeu com erro ({n}). Tente de novo daqui a pouco"),
        _ => format!("O GitHub não aceitou o pedido ({n})"),
    })
}

fn certo(r: (u16, Value), aceita: &[u16]) -> Result<Value, Falha> {
    if aceita.contains(&r.0) { Ok(r.1) } else { Err(recusa(r.0, &r.1)) }
}

fn texto(v: &Value) -> Result<String, Falha> {
    v.as_str().filter(|s| !s.is_empty()).map(String::from).ok_or_else(|| outra("Não entendi a resposta do GitHub"))
}

fn le_marca(pasta: &Path) -> Option<Marca> {
    serde_json::from_slice(&fs::read(pasta.join(NOSSA).join("github.json")).ok()?).ok()
}

fn tem_pacote(pasta: &Path) -> bool {
    fs::read_dir(pasta.join(NOSSA)).into_iter().flatten().flatten().any(|i| i.file_name().to_string_lossy().starts_with("original."))
}

pub(crate) fn ligado(pasta: &Path) -> Value {
    le_marca(pasta).map_or(Value::Null, |m| json!({ "repo": m.repo, "ramo": m.ramo, "commit": m.commit }))
}

/// O nome exato, com maiúsculas: no Windows, `Espada.png` também abre `espada.png`.
fn existe(pasta: &Path, c: &str) -> bool {
    let mut p = pasta.to_path_buf();
    c.split('/').all(|n| {
        let tem = fs::read_dir(&p).into_iter().flatten().flatten().any(|i| i.file_name().to_string_lossy() == n);
        p.push(n);
        tem
    })
}

/// Chaves conhecidas dentro de um texto, e senhas preenchidas em arquivos de configuração.
fn guarda_segredo(c: &str, b: &[u8]) -> bool {
    // o Bloco de Notas e o PowerShell também gravam em UTF-16 e Windows-1252
    let lido = crate::projeto::le_texto(b).map(|x| x.0).or_else(|| String::from_utf8(b.to_vec()).ok());
    // em um binário, só as chaves: bibliotecas de criptografia citam "PRIVATE KEY" no próprio código
    let texto = lido.is_some();
    let t = lido.unwrap_or_else(|| String::from_utf8_lossy(b).into_owned());
    let chave = |p: &str, traco: bool| t.match_indices(p).any(|(i, _)| t[i + p.len()..].bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || (traco && *b == b'-')).count() >= 20);
    if (texto && t.contains("-----BEGIN ") && t.contains("PRIVATE KEY-----")) || ["ghp_", "gho_", "ghu_", "ghs_", "github_pat_", "mrp_"].iter().any(|p| chave(p, false)) || ["sk-ant-", "sk-proj-", "sk-or-", "nvapi-", "glpat-"].iter().any(|p| chave(p, true)) {
        return true;
    }
    let ext = c.rsplit_once('.').map_or("", |x| x.1).to_ascii_lowercase();
    match ext.as_str() {
        "properties" | "ini" | "cfg" | "toml" | "yml" | "yaml" => t.lines().filter(|l| !l.trim_start().starts_with(['#', '!', ';'])).filter_map(|l| l.split_once(['=', ':'])).any(|(k, v)| {
            let v = v.trim().trim_matches(['"', '\'']);
            nome_de_senha(k.trim()).is_some() && preenchida(v)
        }),
        // em lang ficam as traduções da tela, como "password": "Senha"; fora dele, a chave de tradução tem ponto
        "json" | "json5" => !c.split('/').any(|p| p == "lang") && senha_entre_aspas(&t, false),
        "gradle" | "kts" => senha_entre_aspas(&t, true),
        _ => false,
    }
}

const SENHAS: &[&str] = &["token", "password", "passwd", "senha", "secret", "apikey", "api_key", "api-key"];

fn nome_de_senha(k: &str) -> Option<&'static str> {
    let k = k.to_ascii_lowercase();
    SENHAS.iter().find(|s| k.ends_with(**s)).copied()
}
/// Textos de tradução têm espaços; `${...}` aponta para fora do arquivo.
fn preenchida(v: &str) -> bool {
    !v.is_empty() && !v.contains(' ') && !v.starts_with(['$', '%', '{', '['])
}

/// `"password": "x"`, `apiKey = 'x'` ou `storePassword "x"`, em qualquer ponto da linha.
fn senha_entre_aspas(t: &str, ponto: bool) -> bool {
    let nome = |c: char| c.is_ascii_alphanumeric() || ['_', '-', '.'].contains(&c);
    t.char_indices().filter(|(_, a)| ['"', '\''].contains(a)).any(|(i, a)| {
        // `i` abre o valor; o nome vem antes dele
        let v = &t[i + 1..];
        let Some(v) = v.find([a, '\n']).filter(|f| v[*f..].starts_with(a)).map(|f| &v[..f]) else { return false };
        let antes = t[..i].trim_end_matches([' ', '\t']);
        let antes = antes.strip_suffix(['=', ':']).unwrap_or(antes).trim_end_matches([' ', '\t']);
        let antes = antes.strip_suffix(['"', '\'']).unwrap_or(antes);
        let ini = antes.rfind(|c| !nome(c)).map_or(0, |f| f + antes[f..].chars().next().map_or(1, char::len_utf8));
        // colada em um nome que abre com a mesma aspa, `i` fecha esse nome
        if antes.len() == i && antes[..ini].ends_with(a) {
            return false;
        }
        let k = &antes[ini..];
        // token e secret também são nomes de itens: "mod:moeda" ou uma palavra curta não é senha
        let item = v.len() < 16 || v.contains(':');
        (ponto || !k.contains('.')) && preenchida(v) && nome_de_senha(k).is_some_and(|s| !(item && ["token", "secret"].contains(&s)))
    })
}

/// Arquivos que costumam ter senhas ou chaves ficam no computador, mesmo sem .gitignore.
fn segredo(nome: &str) -> bool {
    let n = nome.to_ascii_lowercase();
    let ext = n.rsplit_once('.').map_or("", |x| x.1);
    if n == ".env" || n.starts_with(".env.") {
        return !["example", "sample", "template"].contains(&ext);
    }
    ["pem", "key", "pfx", "p12", "p8", "jks", "keystore"].contains(&ext) || ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519", ".npmrc", ".netrc", ".envrc", ".pypirc", ".git-credentials", "credentials.json", "secrets.json"].contains(&n.as_str())
}

fn tem_receita(pasta: &Path) -> bool {
    ["build.gradle", "build.gradle.kts", "pom.xml", "Cargo.toml", "package.json"].iter().any(|n| pasta.join(n).is_file())
}

/// Os arquivos do projeto que podem ir para o GitHub, e a lista dos que ficam. Respeita o .gitignore do projeto.
fn junta(pasta: &Path) -> Result<(BTreeMap<String, PathBuf>, Vec<String>), Falha> {
    let rel = |p: &Path| p.strip_prefix(pasta).unwrap_or(p).to_string_lossy().replace('\\', "/");
    let fonte = pasta.join(FONTE).exists();
    let fora = Arc::new(Mutex::new(vec![]));
    let (f2, raiz) = (fora.clone(), pasta.to_path_buf());
    let anda = ignore::WalkBuilder::new(pasta)
        .standard_filters(false)
        .git_ignore(true)
        .require_git(false)
        .follow_links(false)
        .filter_entry(move |e| {
            if e.depth() == 0 || !e.file_type().is_some_and(|t| t.is_dir()) {
                return true;
            }
            let n = e.file_name().to_string_lossy();
            if n == ".git" || (e.depth() == 1 && n == NOSSA) {
                return false;
            }
            // build, target e parecidas só são saída ao lado da receita de compilação
            let saida = fonte && SAIDAS.iter().any(|s| n.eq_ignore_ascii_case(s)) && (e.depth() == 1 || e.path().parent().is_some_and(tem_receita));
            if n.starts_with('.') || saida {
                let r = e.path().strip_prefix(&raiz).unwrap_or(e.path()).to_string_lossy().replace('\\', "/");
                f2.lock().unwrap_or_else(|e| e.into_inner()).push(r + "/");
                return false;
            }
            true
        })
        .build();
    let mut vao = BTreeMap::new();
    for e in anda {
        let e = e.map_err(|_| outra("Não consegui ler a pasta do projeto"))?;
        if !e.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let (r, n) = (rel(e.path()), e.file_name().to_string_lossy());
        // em um submódulo, .git é um arquivo
        if n.eq_ignore_ascii_case(".git") || (n.starts_with(".jrust-") && n.ends_with(".parte")) {
            continue;
        }
        if segredo(&n) || e.metadata().map_or(true, |m| m.len() > MAX_VER) {
            fora.lock().unwrap_or_else(|e| e.into_inner()).push(r);
        } else {
            vao.insert(r, e.into_path());
        }
    }
    let mut fora = std::mem::take(&mut *fora.lock().unwrap_or_else(|e| e.into_inner()));
    fora.sort();
    fora.dedup();
    Ok((vao, fora))
}

fn cabeca(f: &dyn Fala, repo: &str, ramo: &str) -> Result<Option<String>, Falha> {
    match f.pede("GET", &format!("/repos/{repo}/git/ref/heads/{}", url(ramo)), None)? {
        (200, v) => texto(&v["object"]["sha"]).map(Some),
        // o GitHub responde assim enquanto o repositório não tem nenhum arquivo
        (409, _) => Ok(None),
        (n, v) => Err(recusa(n, &v)),
    }
}

/// Caminho, modo, tipo e soma de tudo o que está em uma árvore do GitHub.
fn arvore_de(f: &dyn Fala, repo: &str, sha: &str) -> Result<BTreeMap<String, (String, String, String)>, Falha> {
    let v = certo(f.pede("GET", &format!("/repos/{repo}/git/trees/{sha}?recursive=1"), None)?, &[200])?;
    if v["truncated"] == true {
        return Err(outra("Este repositório é grande demais para o JRUST comparar"));
    }
    let t = |e: &Value, k: &str| e[k].as_str().unwrap_or("").to_string();
    Ok(v["tree"].as_array().into_iter().flatten().map(|e| (t(e, "path"), (t(e, "mode"), t(e, "type"), t(e, "sha")))).collect())
}

/// Compara o projeto com o repositório. Só lê.
pub(crate) fn prepara(f: &dyn Fala, pasta: &Path, repo: &str) -> Result<Plano, Falha> {
    repo_ok(repo)?;
    let info = certo(f.pede("GET", &format!("/repos/{repo}"), None)?, &[200])?;
    let ramo = texto(&info["default_branch"])?;
    let cabeca = cabeca(f, repo, &ramo)?;
    let (arvore, remoto) = match &cabeca {
        Some(c) => {
            let t = texto(&certo(f.pede("GET", &format!("/repos/{repo}/git/commits/{c}"), None)?, &[200])?["tree"]["sha"])?;
            let r = arvore_de(f, repo, &t)?;
            (Some(t), r)
        }
        None => (None, BTreeMap::new()),
    };
    let (vao, mut fora) = junta(pasta)?;
    let marca = le_marca(pasta).filter(|m| m.repo == repo && m.ramo == ramo).unwrap_or_default();
    let (mut mudancas, mut locais, mut total) = (BTreeMap::new(), BTreeMap::new(), 0);
    for (c, arq) in vao {
        let b = fs::read(&arq).map_err(|_| outra(format!("Não consegui ler {c}")))?;
        // passar um arquivo para dentro de um submódulo, atalho ou arquivo do GitHub apagaria o que está lá
        let pai = c.match_indices('/').any(|(i, _)| remoto.get(&c[..i]).is_some_and(|(_, t, _)| t != "tree"));
        if pai || guarda_segredo(&c, &b) {
            fora.push(c);
            continue;
        }
        let sha = git_sha(&b);
        let (tipo, alheia, modo) = match remoto.get(&c) {
            Some((_, _, r)) if *r == sha => {
                locais.insert(c, sha);
                continue;
            }
            Some((m, t, r)) if t == "blob" && m != "120000" => ("muda", marca.arquivos.get(&c) != Some(r), m.clone()),
            // atalho, pasta ou submódulo com este nome no GitHub: fica como está lá
            Some(_) => {
                fora.push(c);
                continue;
            }
            None => ("novo", false, "100644".to_string()),
        };
        total += b.len() as u64;
        locais.insert(c.clone(), sha.clone());
        mudancas.insert(c, Mud { tipo, alheia, sha, modo, arq });
    }
    // só some do GitHub o que o JRUST salvou, continua igual lá e foi apagado do projeto
    for (c, sha) in marca.arquivos.iter().filter(|x| marca.enviados.contains(x.0)) {
        let Ok(arq) = crate::projeto::dentro(pasta, c) else { continue };
        let igual = remoto.get(c).is_some_and(|(m, t, r)| t == "blob" && r == sha && m != "120000");
        if igual && !locais.contains_key(c) && !existe(pasta, c) {
            mudancas.insert(c.clone(), Mud { tipo: "apaga", alheia: false, sha: sha.clone(), modo: "100644".into(), arq });
        }
    }
    if mudancas.len() > MAX_MUDANCAS || total > MAX_ENVIO {
        return Err(outra("É coisa demais para salvar de uma vez. Coloque as pastas grandes no .gitignore do projeto"));
    }
    fora.sort();
    Ok(Plano { vez: 0, pasta: pasta.into(), repo: repo.into(), ramo, privado: info["private"] != false, pacote: tem_pacote(pasta), cabeca, arvore, mudancas, fora, locais, enviados: marca.enviados })
}

/// Envia o que foi conferido. O ramo só anda no último pedido, e só se nada mudou no meio.
pub(crate) fn salva(f: &dyn Fala, p: &Plano, msg: &str, ja: &mut HashSet<String>) -> Result<Value, Falha> {
    let mudou = || outra("O projeto mudou depois que você conferiu. Confira as mudanças de novo");
    let repo = &p.repo;
    let mut bytes = BTreeMap::new();
    for (c, m) in &p.mudancas {
        if m.tipo == "apaga" {
            if existe(&p.pasta, c) {
                return Err(mudou());
            }
            continue;
        }
        let b = fs::read(&m.arq).map_err(|_| mudou())?;
        if git_sha(&b) != m.sha {
            return Err(mudou());
        }
        bytes.insert(c.as_str(), b);
    }
    if cabeca(f, repo, &p.ramo)? != p.cabeca {
        return Err(outra("O GitHub mudou depois que você conferiu. Confira as mudanças de novo"));
    }
    let mut foi = None;
    envia(f, p, &mensagem(msg), &bytes, ja, &mut foi).map_err(|e| match (e, foi) {
        (Falha::Outra(e), _) if e == SEM_CERTEZA => outra(e),
        (Falha::Outra(e), None) => outra(format!("{e}. Nada foi publicado")),
        (Falha::Outra(e), Some(c)) => outra(format!("{e}. O arquivo {c} já foi para o GitHub. Salve de novo para enviar o resto")),
        (e, _) => e,
    })
}

const SEM_CERTEZA: &str = "O envio falhou no meio e o GitHub pode ter salvado. Confira de novo para saber";

/// Sem resposta, ou com erro do servidor, o pedido que publica pode ter sido atendido.
fn talvez(r: Result<(u16, Value), Falha>) -> Result<(u16, Value), Falha> {
    match r {
        Err(Falha::Outra(_)) | Ok((500.., _)) => Err(outra(SEM_CERTEZA)),
        r => r,
    }
}

/// `foi`: o arquivo que abriu um repositório vazio. Fora esse, nada aparece antes do último pedido.
fn envia(f: &dyn Fala, p: &Plano, msg: &str, bytes: &BTreeMap<&str, Vec<u8>>, ja: &mut HashSet<String>, foi: &mut Option<String>) -> Result<Value, Falha> {
    let repo = &p.repo;
    let (mut pai, mut base) = (p.cabeca.clone(), p.arvore.clone());
    let mut resta: Vec<_> = p.mudancas.iter().collect();
    if pai.is_none() {
        // repositório vazio: o GitHub só aceita o primeiro arquivo por este caminho
        let (c, _) = resta.remove(0);
        let corpo = json!({ "message": msg, "content": B64.encode(&bytes[c.as_str()]), "branch": p.ramo });
        let r = f.pede("PUT", &format!("/repos/{repo}/contents/{}", url(c)), Some(&corpo));
        let v = certo(talvez(r)?, &[200, 201])?;
        *foi = Some(c.clone());
        pai = Some(texto(&v["commit"]["sha"])?);
        base = Some(texto(&v["commit"]["tree"]["sha"])?);
    }
    let mut fim = pai.clone().unwrap_or_default();
    if !resta.is_empty() {
        let (mut lote, mut peso) = (vec![], 0);
        let manda = |lote: &mut Vec<Value>, base: &mut Option<String>| -> Result<(), Falha> {
            let v = certo(f.pede("POST", &format!("/repos/{repo}/git/trees"), Some(&json!({ "base_tree": base, "tree": lote })))?, &[201])?;
            *base = Some(texto(&v["sha"])?);
            lote.clear();
            Ok(())
        };
        for (c, m) in &resta {
            let mut e = json!({ "path": c, "mode": m.modo, "type": "blob" });
            match bytes.get(c.as_str()).map(|b| (b, std::str::from_utf8(b))) {
                None => e["sha"] = Value::Null,
                Some((b, Ok(t))) if !b.is_empty() && !t.contains('\0') => {
                    peso += b.len();
                    e["content"] = json!(t);
                }
                // imagens e outros binários vão um a um; os que já chegaram não vão de novo
                Some((b, _)) => {
                    if !ja.contains(&format!("{repo}/{}", m.sha)) {
                        let corpo = json!({ "content": B64.encode(b), "encoding": "base64" });
                        let v = certo(f.pede("POST", &format!("/repos/{repo}/git/blobs"), Some(&corpo))?, &[201])?;
                        if v["sha"] != m.sha.as_str() {
                            return Err(outra(format!("O GitHub guardou {c} diferente do seu")));
                        }
                        ja.insert(format!("{repo}/{}", m.sha));
                    }
                    e["sha"] = json!(m.sha);
                }
            }
            lote.push(e);
            if lote.len() >= 400 || peso >= MAX_PEDIDO {
                manda(&mut lote, &mut base)?;
                peso = 0;
            }
        }
        if !lote.is_empty() {
            manda(&mut lote, &mut base)?;
        }
        let base = base.unwrap_or_default();
        // antes de publicar, confere se cada arquivo ficou no GitHub igual ao do computador
        let ficou = arvore_de(f, repo, &base)?;
        for (c, m) in &resta {
            let la = ficou.get(*c).map(|x| x.2.as_str());
            if la != (m.tipo != "apaga").then_some(m.sha.as_str()) {
                return Err(outra(format!("O GitHub guardou {c} diferente do seu")));
            }
        }
        let v = certo(f.pede("POST", &format!("/repos/{repo}/git/commits"), Some(&json!({ "message": msg, "tree": base, "parents": [pai] })))?, &[201])?;
        fim = texto(&v["sha"])?;
        let r = f.pede("PATCH", &format!("/repos/{repo}/git/refs/heads/{}", url(&p.ramo)), Some(&json!({ "sha": fim, "force": false })));
        match talvez(r)? {
            (200, _) => {}
            (422, v) if !matches!(recusa(422, &v), Falha::Outra(e) if e.contains("(422)")) => return Err(recusa(422, &v)),
            (422, _) => return Err(outra("O GitHub mudou enquanto eu salvava. Confira as mudanças de novo")),
            (n, v) => return Err(recusa(n, &v)),
        }
    }
    p.marca(&fim);
    Ok(json!({ "n": p.mudancas.len(), "commit": fim, "repo": repo, "ramo": p.ramo }))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex;

    /// Um GitHub de mentira, na memória: guarda blobs, árvores e commits como o de verdade. Nada sai do computador.
    #[derive(Default)]
    struct Falso(Mutex<Dentro>);

    #[derive(Default)]
    struct Dentro {
        blobs: BTreeMap<String, Vec<u8>>,
        arvores: BTreeMap<String, BTreeMap<String, (String, String)>>,
        commits: BTreeMap<String, (String, Vec<String>, String)>,
        cabeca: Option<String>,
        pedidos: Vec<String>,
        /// Responde isto quando o pedido começa assim.
        recusa: Option<(&'static str, u16, &'static str)>,
        n: usize,
    }

    impl Dentro {
        fn arvore(&mut self, a: BTreeMap<String, (String, String)>) -> String {
            let s = git_sha(format!("{a:?}").as_bytes());
            self.arvores.insert(s.clone(), a);
            s
        }
        fn commit(&mut self, arvore: String, pais: Vec<String>, msg: &str) -> String {
            self.n += 1;
            let s = format!("c{}", self.n);
            self.commits.insert(s.clone(), (arvore, pais, msg.into()));
            s
        }
        fn blob(&mut self, b: Vec<u8>) -> String {
            let s = git_sha(&b);
            self.blobs.insert(s.clone(), b);
            s
        }
        fn atual(&self) -> BTreeMap<String, (String, String)> {
            self.cabeca.as_ref().map(|c| self.arvores[&self.commits[c].0].clone()).unwrap_or_default()
        }
    }

    impl Falso {
        fn com(itens: &[(&str, &str)]) -> Self {
            let f = Self::default();
            f.muda(itens);
            f
        }
        /// Outra pessoa salvou direto no GitHub.
        fn muda(&self, itens: &[(&str, &str)]) {
            let mut d = self.0.lock().unwrap();
            let mut a = d.atual();
            for (c, t) in itens {
                let s = d.blob(t.as_bytes().to_vec());
                a.insert(c.to_string(), ("100644".into(), s));
            }
            let (t, pais) = (d.arvore(a), d.cabeca.iter().cloned().collect());
            d.cabeca = Some(d.commit(t, pais, "de fora"));
        }
        fn le(&self, c: &str) -> Option<Vec<u8>> {
            let d = self.0.lock().unwrap();
            d.atual().get(c).map(|(_, s)| d.blobs[s].clone())
        }
        fn nomes(&self) -> Vec<String> {
            self.0.lock().unwrap().atual().into_keys().collect()
        }
        fn escritas(&self) -> usize {
            self.0.lock().unwrap().pedidos.iter().filter(|p| !p.starts_with("GET")).count()
        }
        fn cabeca(&self) -> Option<String> {
            self.0.lock().unwrap().cabeca.clone()
        }
        fn recusa(&self, r: Option<(&'static str, u16, &'static str)>) {
            self.0.lock().unwrap().recusa = r;
        }
    }

    impl Fala for Falso {
        fn pede(&self, metodo: &str, caminho: &str, corpo: Option<&Value>) -> Result<(u16, Value), Falha> {
            let mut d = self.0.lock().unwrap();
            let p = format!("{metodo} {caminho}");
            d.pedidos.push(p.clone());
            if let Some((_, n, m)) = d.recusa.filter(|(q, ..)| p.starts_with(q)) {
                return Ok((n, json!({ "message": m })));
            }
            let r = caminho.strip_prefix("/repos/eu/mod").expect("repositório errado");
            let c = corpo.cloned().unwrap_or_default();
            let t = |k: &str| c[k].as_str().unwrap_or_default().to_string();
            let vazio = d.cabeca.is_none();
            if vazio && r.starts_with("/git/") {
                return Ok((409, json!({ "message": "Git Repository is empty." })));
            }
            Ok(match (metodo, r) {
                ("GET", "") => (200, json!({ "default_branch": "main", "private": false })),
                ("GET", "/git/ref/heads/main") => (200, json!({ "object": { "sha": d.cabeca } })),
                ("GET", _) if r.starts_with("/git/commits/") => (200, json!({ "tree": { "sha": d.commits[&r[13..]].0 } })),
                ("GET", _) if r.starts_with("/git/trees/") => {
                    let a = &d.arvores[r[11..].trim_end_matches("?recursive=1")];
                    let l: Vec<_> = a.iter().map(|(c, (m, s))| json!({ "path": c, "mode": m, "type": "blob", "sha": s })).collect();
                    (200, json!({ "tree": l, "truncated": false }))
                }
                ("PUT", _) if r.starts_with("/contents/") => {
                    let s = d.blob(B64.decode(t("content")).unwrap());
                    let a = d.arvore([(r[10..].to_string(), ("100644".to_string(), s))].into());
                    let n = d.commit(a.clone(), vec![], &t("message"));
                    d.cabeca = Some(n.clone());
                    (201, json!({ "commit": { "sha": n, "tree": { "sha": a } } }))
                }
                ("POST", "/git/blobs") => (201, json!({ "sha": d.blob(B64.decode(t("content")).unwrap()) })),
                ("POST", "/git/trees") => {
                    let mut a = d.arvores[&t("base_tree")].clone();
                    for e in c["tree"].as_array().unwrap() {
                        let n = e["path"].as_str().unwrap().to_string();
                        let s = match (e.get("sha"), e["content"].as_str()) {
                            (Some(Value::Null), _) => {
                                assert!(a.remove(&n).is_some(), "apagou o que não existe");
                                continue;
                            }
                            (Some(s), _) => s.as_str().unwrap().to_string(),
                            (_, x) => d.blob(x.unwrap().as_bytes().to_vec()),
                        };
                        assert!(d.blobs.contains_key(&s), "blob não enviado");
                        a.insert(n, (e["mode"].as_str().unwrap().into(), s));
                    }
                    (201, json!({ "sha": d.arvore(a) }))
                }
                ("POST", "/git/commits") => {
                    let pais = c["parents"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_string()).collect();
                    (201, json!({ "sha": d.commit(t("tree"), pais, &t("message")) }))
                }
                ("PATCH", "/git/refs/heads/main") => {
                    assert_eq!(c["force"], false);
                    if d.commits[&t("sha")].1.first() != d.cabeca.as_ref() {
                        return Ok((422, json!({ "message": "Update is not a fast forward" })));
                    }
                    d.cabeca = Some(t("sha"));
                    (200, json!({}))
                }
                _ => panic!("pedido que o teste não conhece: {p}"),
            })
        }
    }

    fn projeto(n: &str, itens: &[(&str, &[u8])]) -> PathBuf {
        let p = std::env::temp_dir().join(format!("jrust-gh-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(p.join(NOSSA)).unwrap();
        for (c, b) in itens {
            poe(&p, c, b);
        }
        p
    }

    fn poe(p: &Path, c: &str, b: &[u8]) {
        let a = p.join(c);
        fs::create_dir_all(a.parent().unwrap()).unwrap();
        fs::write(a, b).unwrap();
    }

    fn plano(f: &Falso, p: &Path) -> Plano {
        let v = prepara(f, p, "eu/mod").unwrap();
        assert!(!v.nada(), "devia ter mudanças");
        v
    }

    fn vai(f: &Falso, p: &Path) -> Value {
        salva(f, &plano(f, p), "Espada nova", &mut HashSet::new()).unwrap()
    }

    fn erro<T>(r: Result<T, Falha>) -> String {
        match r {
            Err(Falha::Outra(e)) => e,
            Err(Falha::Venceu) => panic!("venceu"),
            Ok(_) => panic!("devia falhar"),
        }
    }

    #[test]
    fn soma_igual_a_do_git() {
        assert_eq!(git_sha(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
        assert_eq!(git_sha(b"hello\n"), "ce013625030ba8dba906f756967f9e9ca394464a");
    }

    #[test]
    fn preparar_mostra_tudo_e_nao_envia_nada() {
        let f = Falso::com(&[("LEIA.md", "da pessoa"), ("a.json", "velho"), ("igual.txt", "x")]);
        let p = projeto("prepara", &[("a.json", b"novo"), ("igual.txt", b"x"), ("b/c.png", b"\x89PNG\0")]);
        let v = plano(&f, &p).resumo();
        assert_eq!(v["mudancas"], json!([{ "c": "a.json", "tipo": "muda", "alheia": true }, { "c": "b/c.png", "tipo": "novo", "alheia": false }]));
        assert_eq!((&v["repo"], &v["ramo"], &v["privado"]), (&json!("eu/mod"), &json!("main"), &json!(false)));
        assert_eq!(f.escritas(), 0);
    }

    #[test]
    fn salva_em_um_commit_sem_apagar_o_que_ja_estava_la() {
        let f = Falso::com(&[("LEIA.md", "da pessoa")]);
        let png = b"\x89PNG\0\xff";
        let bom = "\u{feff}texto".as_bytes();
        let p = projeto("salva", &[("a.json", "{\"n\":\"ação\"}\r\n".as_bytes()), ("t/x.png", png), ("vazio.txt", b""), ("bom.txt", bom)]);
        let antes = f.cabeca().unwrap();
        assert_eq!(vai(&f, &p)["n"], 4);
        assert_eq!(f.nomes(), ["LEIA.md", "a.json", "bom.txt", "t/x.png", "vazio.txt"]);
        assert_eq!(f.le("t/x.png").unwrap(), png);
        assert_eq!(f.le("bom.txt").unwrap(), bom);
        assert_eq!(f.le("a.json").unwrap(), "{\"n\":\"ação\"}\r\n".as_bytes());
        let d = f.0.lock().unwrap();
        let (_, pais, msg) = &d.commits[d.cabeca.as_ref().unwrap()];
        assert_eq!((pais, msg.as_str()), (&vec![antes], "Espada nova"));
        drop(d);
        assert!(prepara(&f, &p, "eu/mod").unwrap().nada());
        assert_eq!(ligado(&p)["repo"], "eu/mod");
    }

    #[test]
    fn repositorio_vazio_recebe_tudo() {
        let f = Falso::default();
        let p = projeto("vazio", &[("a.txt", b"1"), ("b.txt", b"2")]);
        assert_eq!(vai(&f, &p)["n"], 2);
        assert_eq!((f.nomes(), f.le("b.txt").unwrap()), (vec!["a.txt".into(), "b.txt".into()], b"2".to_vec()));
    }

    #[test]
    fn so_apaga_o_que_o_jrust_salvou_e_sumiu_do_projeto() {
        let f = Falso::com(&[("LEIA.md", "da pessoa")]);
        let p = projeto("apaga", &[("a.txt", b"1"), ("b.txt", b"2")]);
        vai(&f, &p);
        fs::remove_file(p.join("b.txt")).unwrap();
        assert_eq!(plano(&f, &p).resumo()["mudancas"], json!([{ "c": "b.txt", "tipo": "apaga", "alheia": false }]));
        vai(&f, &p);
        assert_eq!(f.nomes(), ["LEIA.md", "a.txt"]);
    }

    #[test]
    fn nao_apaga_o_que_ja_estava_igual_no_github() {
        let f = Falso::com(&[("a.txt", "1")]);
        let p = projeto("ja-estava", &[("a.txt", b"1"), ("b.txt", b"2")]);
        vai(&f, &p);
        fs::remove_file(p.join("a.txt")).unwrap();
        assert!(prepara(&f, &p, "eu/mod").unwrap().nada());
        fs::remove_file(p.join("b.txt")).unwrap();
        vai(&f, &p);
        assert_eq!(f.nomes(), ["a.txt"]);
    }

    #[test]
    fn sem_mudancas_liga_o_repositorio_e_conta_o_que_ficou() {
        let f = Falso::com(&[("a.txt", "1")]);
        let p = projeto("liga", &[("a.txt", b"1"), (".env", b"x")]);
        poe(&p, ".jrust/github.json", br#"{"repo":"eu/antigo","ramo":"main","commit":"c0","arquivos":{}}"#);
        let v = prepara(&f, &p, "eu/mod").unwrap();
        assert!(v.nada());
        assert_eq!(v.liga(), json!({ "nada": true, "fora": [".env"] }));
        assert_eq!(ligado(&p)["repo"], "eu/mod");
    }

    #[test]
    fn marca_de_outro_ramo_nao_vale() {
        let f = Falso::com(&[("x", "x")]);
        let p = projeto("ramo", &[("a.txt", b"1"), ("b.txt", b"2")]);
        vai(&f, &p);
        let arq = p.join(".jrust/github.json");
        let mut m: Value = serde_json::from_slice(&fs::read(&arq).unwrap()).unwrap();
        m["ramo"] = json!("outro");
        fs::write(&arq, m.to_string()).unwrap();
        fs::remove_file(p.join("b.txt")).unwrap();
        assert!(prepara(&f, &p, "eu/mod").unwrap().nada());
    }

    #[test]
    fn avisa_quando_o_github_mudou_por_fora() {
        let f = Falso::com(&[("x", "x")]);
        let p = projeto("fora", &[("a.txt", b"1"), ("b.txt", b"1")]);
        vai(&f, &p);
        f.muda(&[("a.txt", "de outra pessoa")]);
        poe(&p, "a.txt", b"3");
        poe(&p, "b.txt", b"3");
        let m = plano(&f, &p).resumo()["mudancas"].clone();
        assert_eq!((&m[0]["alheia"], &m[1]["alheia"]), (&json!(true), &json!(false)));
    }

    #[test]
    fn se_algo_muda_depois_de_conferir_nada_e_publicado() {
        let f = Falso::com(&[("x", "x")]);
        let p = projeto("corrida", &[("a.txt", b"1"), ("b.txt", b"1")]);
        // no computador
        let q = plano(&f, &p);
        poe(&p, "b.txt", b"segredo");
        assert!(erro(salva(&f, &q, "m", &mut HashSet::new())).contains("mudou"));
        assert_eq!(f.escritas(), 0);
        // no GitHub
        let q = plano(&f, &p);
        f.muda(&[("z", "z")]);
        let c = f.cabeca();
        assert!(erro(salva(&f, &q, "m", &mut HashSet::new())).contains("GitHub mudou"));
        assert_eq!(f.cabeca(), c);
        assert_eq!(ligado(&p), Value::Null);
    }

    #[test]
    fn segredos_e_saidas_ficam_no_computador() {
        let f = Falso::com(&[("x", "x")]);
        let p = projeto("segredo", &[
            (FONTE, b""), (".gitignore", b"notas/\n"), ("notas/a.txt", b"1"), (".env", b"S=1"), (".env.example", b"S="), ("loja.JKS", b"1"),
            (".git/config", b"1"), ("build.gradle", b"1"), ("build/x.class", b"1"), ("sub/build.gradle", b"1"), ("sub/build/y.class", b"1"),
            ("src/build/Casa.java", b"1"),
        ]);
        let v = plano(&f, &p).resumo();
        let nomes: Vec<_> = v["mudancas"].as_array().unwrap().iter().map(|m| m["c"].as_str().unwrap()).collect();
        assert_eq!(nomes, [".env.example", ".gitignore", "build.gradle", "src/build/Casa.java", "sub/build.gradle"]);
        assert_eq!(v["fora"], json!([".env", "build/", "loja.JKS", "sub/build/"]));
        // no pacote de um mod, uma pasta chamada build é do mod
        fs::remove_file(p.join(FONTE)).unwrap();
        assert!(plano(&f, &p).resumo()["mudancas"].to_string().contains("build/x.class"));
    }

    #[test]
    fn arquivo_grande_fica_de_fora_e_aparece_na_lista() {
        let f = Falso::com(&[("x", "x")]);
        let p = projeto("grande", &[("a.txt", b"1")]);
        fs::File::create(p.join("g.bin")).unwrap().set_len(MAX_VER + 1).unwrap();
        assert_eq!(plano(&f, &p).resumo()["fora"], json!(["g.bin"]));
    }

    #[test]
    fn explica_as_recusas_do_github() {
        let p = projeto("recusa", &[("a.png", b"\0")]);
        for (q, n, m, diz) in [
            ("POST /repos/eu/mod/git/blobs", 403, "Resource not accessible by integration", "permissão"),
            ("POST /repos/eu/mod/git/blobs", 403, "You have exceeded a secondary rate limit", "Espere"),
            ("PATCH", 422, "Changes must be made through a pull request.", "protegido"),
            ("POST /repos/eu/mod/git/trees", 409, "Secret detected in content", "senha"),
            ("GET", 404, "Not Found", "não encontrou"),
        ] {
            let f = Falso::com(&[("x", "x")]);
            let (c, plano) = (f.cabeca(), plano(&f, &p));
            f.recusa(Some((q, n, m)));
            let e = if q == "GET" { erro(prepara(&f, &p, "eu/mod")) } else { erro(salva(&f, &plano, "m", &mut HashSet::new())) };
            assert!(e.contains(diz), "{m}: {e}");
            assert_eq!(f.cabeca(), c);
        }
    }

    #[test]
    fn tentar_de_novo_nao_reenvia_as_imagens() {
        let f = Falso::com(&[("x", "x")]);
        let p = projeto("retoma", &[("a.png", b"\0a"), ("b.png", b"\0b")]);
        let mut ja = HashSet::new();
        f.recusa(Some(("POST /repos/eu/mod/git/trees", 502, "")));
        erro(salva(&f, &plano(&f, &p), "m", &mut ja));
        f.recusa(None);
        salva(&f, &plano(&f, &p), "m", &mut ja).unwrap();
        let blobs = f.0.lock().unwrap().pedidos.iter().filter(|p| p.ends_with("/git/blobs")).count();
        assert_eq!(blobs, 2);
    }

    #[test]
    fn mensagem_vazia_ganha_uma_padrao() {
        assert_eq!(mensagem("  \n "), "Salvo pelo JRUST Studio");
        assert_eq!(mensagem(" Espada\nnova "), "Espada nova");
        assert_eq!(mensagem(&"á".repeat(500)).chars().count(), 200);
    }

    #[test]
    fn segura_credenciais_em_arquivos_comuns() {
        let f = Falso::com(&[("x", "x")]);
        let p = projeto("cred", &[
            ("gradle.properties", b"mod_version=1\nmodrinthToken = abc123\n"), ("sub/gradle.properties", b"mod_version=1\nsenha=${SENHA}\ntoken=\n"),
            ("credentials.json", b"{}"), ("a.p8", b"1"), (".envrc", b"1"), ("notas.txt", b"ghp_abcdefghijklmnopqrstuvwxyz0123456789"),
            ("chave.txt", b"-----BEGIN RSA PRIVATE KEY-----"), ("lang/en.json", b"{\"password\": \"Password\"}"),
        ]);
        let v = plano(&f, &p).resumo();
        assert_eq!(v["fora"], json!([".envrc", "a.p8", "chave.txt", "credentials.json", "gradle.properties", "notas.txt"]));
        assert_eq!(v["mudancas"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn reconhece_senhas_em_outros_formatos() {
        let u16 = |t: &str, be: bool| -> Vec<u8> { std::iter::once(0xfeff).chain(t.encode_utf16()).flat_map(|x| if be { x.to_be_bytes() } else { x.to_le_bytes() }).collect() };
        let ant = format!("sk-ant-api03-{}", "aB3-".repeat(8));
        for (c, b) in [
            ("a.properties", u16("mod=1\npassword=abc123\n", false)),
            ("a.properties", u16("password=abc123", true)),
            // Windows-1252, com acento
            ("a.properties", b"# configura\xe7\xe3o\nsenha=abc123".to_vec()),
            ("config/banco.json", b"{\"usuario\":\"eu\",\"password\":\"hunter2\"}".to_vec()),
            ("config/a.json", b"{\n  \"apiKey\" : \"abc123\"\n}".to_vec()),
            ("config/a.json", b"{\"accessToken\": \"0123456789abcdef0123\"}".to_vec()),
            ("build.gradle", b"def apiKey = 'abc123'".to_vec()),
            ("build.gradle", b"signing {\n  storePassword \"abc123\"\n}".to_vec()),
            ("build.gradle.kts", b"password = \"abc123\"".to_vec()),
            ("build.gradle.kts", b"credentials.password = \"abc123\"".to_vec()),
            ("build.gradle", b"repo.credentials.apiKey 'abc123'".to_vec()),
            ("config/banco.json", b"{\"password\":\"\",\"senha\":\"hunter2\"}".to_vec()),
            ("notas.txt", ant.clone().into_bytes()),
            ("notas.txt", u16(&ant, false)),
            ("dados.bin", [b"\xff\0\x01", ant.as_bytes(), b"\0\xfe"].concat()),
            ("dados.bin", b"a\0ghp_abcdefghijklmnopqrstuvwxyz0123456789\0".to_vec()),
            ("a.properties", b"nome=\0\npassword=abc123".to_vec()),
        ] {
            assert!(guarda_segredo(c, &b), "{c}: {}", String::from_utf8_lossy(&b));
        }
    }

    #[test]
    fn nao_confunde_conteudo_do_mod_com_senha() {
        for (c, b) in [
            ("assets/m/lang/pt_br.json", "{\"password\": \"Senha\"}"),
            ("config/tela.json", "{\"gui.m.password\": \"Senha\"}"),
            ("data/m/recipe/a.json", "{\"token\": \"m:moeda\", \"secret\": \"porta\"}"),
            ("a.json", "{\"password\": \"\", \"apiKey\": null, \"token\": \"${TOKEN}\", \"senha\": \"Digite sua senha\"}"),
            ("build.gradle", "password = System.getenv('SENHA')\ntoken = \"$minhaChave\"\nstorePassword project.property('senha')"),
            ("build.gradle", "apiKey = findProperty(\"apiKey\") ?: ''"),
            ("build.gradle.kts", "val senha = findProperty(\"signing.password\")?:\"\""),
            ("config/a.json", "{\"password\":\"\"}"),
            ("config/a.json", "{\"password\":\"\",\"nome\":\"abc123\"}"),
            ("Tela.java", "String password = \"campo\";"),
            ("notas.txt", "o prefixo é sk-ant- e mais nada"),
        ] {
            assert!(!guarda_segredo(c, b.as_bytes()), "{c}: {b}");
        }
        assert!(!guarda_segredo("a.class", b"\xca\xfe\0\0password=abc"));
        assert!(!guarda_segredo("Pem.class", b"\xca\xfe\0\0-----BEGIN RSA PRIVATE KEY-----\0"));
    }

    #[test]
    fn avisa_que_as_classes_do_pacote_nao_vao() {
        let f = Falso::com(&[("x", "x")]);
        let p = projeto("pacote", &[("a.json", b"1")]);
        assert_eq!(plano(&f, &p).resumo()["pacote"], false);
        poe(&p, ".jrust/original.jar", b"PK");
        assert_eq!(plano(&f, &p).resumo()["pacote"], true);
    }

    #[test]
    fn nao_desfaz_submodulo_nem_arquivo_com_nome_de_pasta() {
        let f = Falso::com(&[("libs", "sou um arquivo")]);
        let p = projeto("pai", &[("libs/x.txt", b"1"), ("a.txt", b"1")]);
        assert_eq!(plano(&f, &p).resumo()["fora"], json!(["libs/x.txt"]));
        vai(&f, &p);
        assert_eq!(f.nomes(), ["a.txt", "libs"]);
    }

    #[test]
    fn arquivo_git_de_submodulo_nao_vai() {
        let f = Falso::com(&[("x", "x")]);
        let p = projeto("gitarq", &[(".git", b"gitdir: ../x"), ("a.txt", b"1")]);
        assert_eq!(plano(&f, &p).resumo()["mudancas"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn nome_exato_diferencia_maiusculas() {
        let p = projeto("caixa", &[("Tex/Espada.png", b"1")]);
        assert!(existe(&p, "Tex/Espada.png"));
        for n in ["Tex/espada.png", "tex/Espada.png", "Tex/x/y"] {
            assert!(!existe(&p, n), "{n}");
        }
    }

    #[test]
    fn falha_no_repositorio_vazio_conta_o_que_ja_foi() {
        let f = Falso::default();
        let p = projeto("meio", &[("a.txt", b"1"), ("b.txt", b"2")]);
        f.recusa(Some(("POST /repos/eu/mod/git/trees", 502, "")));
        let e = erro(salva(&f, &plano(&f, &p), "m", &mut HashSet::new()));
        assert!(e.contains("a.txt já foi") && !e.contains("Nada foi publicado"), "{e}");
        f.recusa(None);
        vai(&f, &p);
        assert_eq!(f.nomes(), ["a.txt", "b.txt"]);
        // erro do servidor no pedido que publica: pode ter ido
        let g = Falso::default();
        let q = projeto("meio2", &[("a.txt", b"1")]);
        g.recusa(Some(("PUT", 502, "")));
        assert_eq!(erro(salva(&g, &plano(&g, &q), "m", &mut HashSet::new())), SEM_CERTEZA);
        // com o repositório já em uso, nada aparece antes do fim
        poe(&p, "a.txt", b"3");
        f.recusa(Some(("POST /repos/eu/mod/git/trees", 502, "")));
        assert!(erro(salva(&f, &plano(&f, &p), "m", &mut HashSet::new())).contains("Nada foi publicado"));
        f.recusa(Some(("PATCH", 504, "")));
        assert_eq!(erro(salva(&f, &plano(&f, &p), "m", &mut HashSet::new())), SEM_CERTEZA);
    }
}
