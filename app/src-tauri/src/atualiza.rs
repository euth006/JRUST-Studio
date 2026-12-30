//! Atualizações pelas versões publicadas no GitHub: procura, baixa, confere e só instala com o sim da pessoa.
use crate::github::{fora, manda, R};
use semver::Version;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, State};

const TAMANHO_MAXIMO: u64 = 1 << 30;
const SEM_REDE: &str = "Não consegui procurar no GitHub. Confira a internet";

#[derive(Default)]
struct Dentro {
    porcento: AtomicU64,
    baixando: AtomicBool,
    pronto: Mutex<Option<(PathBuf, String)>>,
}

#[derive(Clone, Default)]
pub struct Atualizador(Arc<Dentro>);

#[derive(Deserialize)]
struct Origem {
    repo: String,
}

/// Onde as versões são publicadas. Vazio até existir um repositório público do JRUST.
fn repositorio() -> Option<String> {
    let o: Origem = serde_json::from_str(include_str!("../atualizacao.json")).ok()?;
    let parte = |s: &str| !s.is_empty() && !s.starts_with('.') && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    matches!(o.repo.split_once('/'), Some((d, n)) if parte(d) && parte(n)).then_some(o.repo)
}

fn atual() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).expect("a versão do Cargo.toml é válida")
}

#[derive(Debug, Clone, PartialEq)]
struct Pacote {
    versao: Version,
    url: String,
    digest: String,
    tamanho: u64,
    notas: String,
}

impl Pacote {
    fn tela(&self, atual: &Version) -> Value {
        json!({ "versao": self.versao.to_string(), "beta": !self.versao.pre.is_empty(), "notas": self.notas, "tamanho": self.tamanho, "volta": self.versao < *atual })
    }
}

/// Versões do canal, da mais nova para a mais antiga. O Beta também recebe as estáveis.
/// Só entra a versão que tem o instalador, no endereço esperado e com a soma SHA-256 do GitHub.
fn pacotes(repo: &str, lista: &Value, beta: bool) -> Vec<Pacote> {
    let mut v: Vec<Pacote> = lista
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["draft"] == false)
        .filter_map(|r| {
            let tag = r["tag_name"].as_str()?;
            let versao = Version::parse(tag.strip_prefix('v')?).ok()?;
            let previa = r["prerelease"].as_bool()?;
            if previa == versao.pre.is_empty() || (previa && !beta) {
                return None;
            }
            let url = format!("https://github.com/{repo}/releases/download/{tag}/JRUST.Studio_{versao}_x64-setup.exe");
            let a = r["assets"].as_array()?.iter().find(|a| a["browser_download_url"] == url.as_str() && a["state"] == "uploaded")?;
            let digest = a["digest"].as_str()?.strip_prefix("sha256:")?;
            let tamanho = a["size"].as_u64()?;
            if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) || !(1..=TAMANHO_MAXIMO).contains(&tamanho) {
                return None;
            }
            let notas = r["body"].as_str().unwrap_or("").chars().take(6000).collect();
            Some(Pacote { versao, url, digest: digest.to_lowercase(), tamanho, notas })
        })
        .collect();
    v.sort_by(|a, b| b.versao.cmp(&a.versao));
    v
}

/// Quem usa uma Beta e volta ao Estável recebe a estável, mesmo que o número seja menor.
fn oferta<'a>(v: &'a [Pacote], atual: &Version, beta: bool) -> Option<&'a Pacote> {
    let p = v.first()?;
    (p.versao > *atual || (!beta && !atual.pre.is_empty() && p.versao != *atual)).then_some(p)
}

fn consulta(repo: &str, beta: bool) -> R<Vec<Pacote>> {
    let p = ureq::http::Request::get(format!("https://api.github.com/repos/{repo}/releases?per_page=100"))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .body(())
        .map_err(|e| e.to_string())?;
    let mut r = manda(20, p)
        .map_err(|_| SEM_REDE.to_string())?;
    match r.status().as_u16() {
        200 => r.body_mut().read_json().map(|v| pacotes(repo, &v, beta)).map_err(|_| "Não entendi a resposta do GitHub".into()),
        403 | 429 => Err("O GitHub recusou por enquanto. Tente de novo mais tarde".into()),
        n => Err(format!("O GitHub respondeu com erro ({n})")),
    }
}

/// Abre deixando os outros programas só lerem: ninguém troca nem apaga o arquivo enquanto ele está aberto.
fn abre_travado(arquivo: &Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    const SO_LEITURA: u32 = 1;
    std::fs::OpenOptions::new().read(true).share_mode(SO_LEITURA).open(arquivo)
}

fn soma(f: &mut std::fs::File) -> std::io::Result<String> {
    let (mut s, mut b) = (Sha256::new(), vec![0; 1 << 16]);
    loop {
        match f.read(&mut b)? {
            0 => return Ok(hexa(s)),
            n => s.update(&b[..n]),
        }
    }
}

fn hexa(s: Sha256) -> String {
    s.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn baixa(url: &str, digest: &str, tamanho: u64, destino: &Path, anda: impl Fn(u64)) -> R<()> {
    let mut r = manda(1800, ureq::http::Request::get(url).body(()).map_err(|e| e.to_string())?).map_err(|_| "A internet caiu durante o download".to_string())?;
    if r.status().as_u16() != 200 {
        return Err(format!("O GitHub não entregou o arquivo ({})", r.status().as_u16()));
    }
    let disco = |_| "Não consegui gravar o arquivo neste PC".to_string();
    let mut f = std::fs::File::create(destino).map_err(disco)?;
    let mut leitor = r.body_mut().as_reader();
    let (mut s, mut b, mut total) = (Sha256::new(), vec![0; 1 << 16], 0u64);
    loop {
        let n = leitor.read(&mut b).map_err(|_| "A internet caiu durante o download".to_string())?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > tamanho {
            break;
        }
        s.update(&b[..n]);
        f.write_all(&b[..n]).map_err(disco)?;
        anda(total * 100 / tamanho);
    }
    f.sync_all().map_err(disco)?;
    if total != tamanho || hexa(s) != digest {
        drop(f);
        let _ = std::fs::remove_file(destino);
        return Err("O arquivo chegou incompleto ou foi alterado. Nada foi instalado".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn up_ve(beta: bool) -> R<Value> {
    fora(move || {
        let agora = atual();
        let Some(repo) = repositorio() else {
            return Ok(json!({ "repo": false, "atual": agora.to_string() }));
        };
        let v = consulta(&repo, beta)?;
        Ok(json!({
            "repo": true,
            "atual": agora.to_string(),
            "nova": oferta(&v, &agora, beta).map(|p| p.tela(&agora)),
            "historico": v.iter().take(20).map(|p| p.tela(&agora)).collect::<Vec<_>>()
        }))
    })
    .await
}

#[tauri::command]
pub fn up_anda(u: State<'_, Atualizador>) -> u64 {
    u.0.porcento.load(SeqCst)
}

#[tauri::command]
pub async fn up_baixa(beta: bool, versao: String, u: State<'_, Atualizador>) -> R<()> {
    let u = u.inner().clone();
    fora(move || {
        if u.0.baixando.swap(true, SeqCst) {
            return Err("O download já está em andamento".into());
        }
        let feito = (|| {
            u.0.porcento.store(0, SeqCst);
            let repo = repositorio().ok_or("Ainda não há versões publicadas")?;
            let v = consulta(&repo, beta)?;
            let p = oferta(&v, &atual(), beta).filter(|p| p.versao.to_string() == versao).ok_or("Esta versão não está mais disponível. Procure de novo")?;
            let pasta = std::env::temp_dir().join("JRUST Studio atualização");
            std::fs::create_dir_all(&pasta).map_err(|_| "Não consegui gravar o arquivo neste PC")?;
            let destino = pasta.join(format!("instalador-{}-{}.exe", p.versao, std::process::id()));
            baixa(&p.url, &p.digest, p.tamanho, &destino, |n| u.0.porcento.store(n, SeqCst))?;
            *u.0.pronto.lock().unwrap_or_else(|e| e.into_inner()) = Some((destino, p.digest.clone()));
            Ok(())
        })();
        u.0.baixando.store(false, SeqCst);
        feito
    })
    .await
}

/// Confere o arquivo de novo, abre o instalador e fecha o programa. O instalador abre a versão nova.
#[tauri::command]
pub async fn up_instala(app: AppHandle, u: State<'_, Atualizador>) -> R<()> {
    let u = u.inner().clone();
    fora(move || {
        // tirar daqui impede que dois cliques abram dois instaladores
        let (arquivo, digest) = u.0.pronto.lock().unwrap_or_else(|e| e.into_inner()).take().ok_or("Baixe a versão nova primeiro")?;
        const MUDOU: &str = "O instalador mudou depois de baixado. Baixe de novo";
        let mut f = abre_travado(&arquivo).map_err(|_| MUDOU)?;
        if soma(&mut f).ok().as_deref() != Some(&digest) {
            return Err(MUDOU.into());
        }
        // `f` continua aberto até o instalador começar
        let abriu = std::process::Command::new(&arquivo).args(["/UPDATE", "/P", "/R"]).spawn();
        drop(f);
        abriu.map(|_| ()).map_err(|_| "Não consegui abrir o instalador".to_string())
    })
    .await?;
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn publicada(tag: &str, previa: bool) -> Value {
        let v = &tag[1..];
        json!({ "tag_name": tag, "draft": false, "prerelease": previa, "body": "- Novidade", "assets": [{
            "browser_download_url": format!("https://github.com/eu/jrust/releases/download/{tag}/JRUST.Studio_{v}_x64-setup.exe"),
            "state": "uploaded", "size": 10, "digest": format!("sha256:{}", "a".repeat(64)) }] })
    }
    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn canais() {
        let l = json!([publicada("v0.3.0", false), publicada("v0.10.0-beta.2", true), publicada("v0.4.0", false), publicada("v0.10.0-beta.10", true)]);
        let (e, b) = (pacotes("eu/jrust", &l, false), pacotes("eu/jrust", &l, true));
        assert_eq!(oferta(&e, &v("0.3.0"), false).unwrap().versao, v("0.4.0"));
        assert_eq!(oferta(&b, &v("0.3.0"), true).unwrap().versao, v("0.10.0-beta.10"));
        assert!(oferta(&e, &v("0.4.0"), false).is_none());
        assert_eq!(oferta(&e, &v("0.10.0-beta.2"), false).unwrap().versao, v("0.4.0"));
        assert!(oferta(&b, &v("0.10.0"), true).is_none());
    }

    #[test]
    fn recusa_o_que_nao_confere() {
        let mut casos = vec![publicada("v1.0.0", true), publicada("v1.0.0-beta.1", false), publicada("1.0.0", false)];
        for (campo, valor) in [("digest", json!(null)), ("digest", json!("sha256:zz")), ("size", json!(0)), ("state", json!("open")), ("browser_download_url", json!("https://mau.com/x.exe"))] {
            let mut p = publicada("v1.0.0", false);
            p["assets"][0][campo] = valor;
            casos.push(p);
        }
        for c in casos {
            assert!(pacotes("eu/jrust", &json!([c]), true).is_empty());
        }
    }

    #[test]
    fn abre_programa_com_o_arquivo_travado() {
        let f = std::env::temp_dir().join(format!("jrust-teste-{}.exe", std::process::id()));
        std::fs::copy(r"C:\Windows\System32\whoami.exe", &f).unwrap();
        let trava = abre_travado(&f).unwrap();
        assert!(std::process::Command::new(&f).output().unwrap().status.success());
        drop(trava);
        std::fs::remove_file(&f).unwrap();
    }

    /// Usa a internet: baixa um arquivo público pequeno e confere a soma certa e uma errada.
    #[test]
    #[ignore]
    fn baixa_e_confere() {
        let mut r = manda(20, ureq::http::Request::get("https://api.github.com/repos/BurntSushi/ripgrep/releases/latest").body(()).unwrap()).unwrap();
        let j: Value = r.body_mut().read_json().unwrap();
        let a = j["assets"].as_array().unwrap().iter().filter(|a| a["digest"].is_string()).min_by_key(|a| a["size"].as_u64()).unwrap();
        let (url, d, t) = (a["browser_download_url"].as_str().unwrap(), &a["digest"].as_str().unwrap()[7..], a["size"].as_u64().unwrap());
        let f = std::env::temp_dir().join("jrust-teste-download.tmp");
        baixa(url, d, t, &f, |n| assert!(n <= 100)).unwrap();
        let mut aberto = abre_travado(&f).unwrap();
        assert_eq!(soma(&mut aberto).unwrap(), d);
        assert!(std::fs::write(&f, "x").is_err() && std::fs::remove_file(&f).is_err());
        drop(aberto);
        assert!(baixa(url, &"0".repeat(64), t, &f, |_| ()).is_err());
        assert!(!f.exists());
    }
}
