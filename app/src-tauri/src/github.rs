//! Login do GitHub por código (device flow de um GitHub App) e leitura dos repositórios.
//! O acesso nunca vai para a interface: fica na memória e no Gerenciador de Credenciais do Windows.

use crate::salvar::{prepara, salva, Fala, Plano};
use crate::projeto::Raiz;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

const SITE: &str = "https://github.com";
const API: &str = "https://api.github.com";
const COFRE: &str = "JRUST Studio GitHub";
const MAX_PAGINAS: usize = 10;
/// Leituras simultâneas. O GitHub pede que as gravações continuem uma de cada vez.
const AO_MESMO_TEMPO: usize = 6;

pub(crate) type R<T> = Result<T, String>;

/// Identificação pública do aplicativo no GitHub. Não é segredo.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct App {
    client_id: String,
    slug: String,
}

impl App {
    fn valido(&self) -> bool {
        let id = &self.client_id;
        let s = &self.slug;
        (10..=60).contains(&id.len())
            && id.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c))
            && (1..=60).contains(&s.len())
            && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }
}

/// O que fica guardado no cofre: só o necessário para entrar de novo.
#[derive(Clone, Serialize, Deserialize)]
struct Guardado {
    client_id: String,
    /// `true`: `valor` renova o acesso. `false`: `valor` é o próprio acesso, que não vence.
    renova: bool,
    valor: String,
}

struct Acesso {
    token: String,
    vence: Option<Instant>,
    guardado: Guardado,
    fica: bool,
    /// O cofre recusou a última renovação: tentar de novo na próxima consulta.
    falta_gravar: bool,
    /// Tentativa de login que trouxe este acesso.
    vez: u64,
}

struct Pedido {
    vez: u64,
    codigo: String,
    fica: bool,
    app: App,
}

#[derive(Default)]
struct Dentro {
    pedido: Option<Pedido>,
    acesso: Option<Acesso>,
    vez: u64,
    /// O que a pessoa está conferindo antes de salvar. Vale para uma confirmação só.
    plano: Option<Plano>,
}

pub struct Conta {
    pasta: PathBuf,
    /// Uma conversa por vez: a renovação só pode ser usada uma vez.
    rede: Arc<Mutex<()>>,
    dentro: Arc<Mutex<Dentro>>,
    /// Imagens e outros binários que o GitHub já recebeu: se salvar parar no meio, não vão de novo.
    enviados: Arc<Mutex<HashSet<String>>>,
}

impl Clone for Conta {
    fn clone(&self) -> Self {
        Self { pasta: self.pasta.clone(), rede: self.rede.clone(), dentro: self.dentro.clone(), enviados: self.enviados.clone() }
    }
}

fn tranca<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn cofre() -> R<keyring::Entry> {
    keyring::Entry::new(COFRE, "conta").map_err(|_| "Não consegui abrir o cofre de senhas do Windows".into())
}

fn le_cofre() -> Option<Guardado> {
    serde_json::from_slice(&cofre().ok()?.get_secret().ok()?).ok()
}

fn grava_cofre(g: &Guardado) -> R<()> {
    let b = serde_json::to_vec(g).map_err(|e| e.to_string())?;
    cofre()?.set_secret(&b).map_err(|_| "Não consegui guardar o acesso no Windows".into())
}

fn limpa_cofre() -> R<()> {
    match cofre()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("Não consegui apagar o acesso guardado no Windows".into()),
    }
}

/// Um agente só para o programa todo: pedidos seguidos ao mesmo endereço aproveitam a conexão aberta.
fn conexoes() -> &'static ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    static UM: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    UM.get_or_init(|| ureq::Agent::config_builder()
        .https_only(true)
        .http_status_as_error(false)
        // quem esquecer de dizer o prazo não fica esperando para sempre
        .timeout_global(Some(Duration::from_secs(20)))
        .user_agent(concat!("JRUST-Studio/", env!("CARGO_PKG_VERSION")))
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
        .build()
        .into())
}

/// Faz o pedido com este prazo, do começo ao fim da resposta.
pub(crate) fn manda<B: ureq::AsSendBody>(segundos: u64, pedido: ureq::http::Request<B>) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
    let a = conexoes();
    a.run(a.configure_request(pedido).timeout_global(Some(Duration::from_secs(segundos))).build())
}

pub(crate) const ESPERE: &str = "O GitHub recusou por enquanto. Espere alguns minutos e tente de novo";
const SEM_REDE: &str = "Não consegui falar com o GitHub. Confira a internet";

fn posta(caminho: &str, campos: &[(&str, &str)]) -> R<Value> {
    let mut r = conexoes()
        .post(format!("{SITE}{caminho}"))
        .header("Accept", "application/json")
        .send_form(campos.iter().copied())
        .map_err(|_| SEM_REDE.to_string())?;
    let http = r.status().as_u16();
    match r.body_mut().read_json::<Value>() {
        Ok(v) if http < 500 => {
            // 404 aqui quer dizer que o Client ID não existe
            if http == 404 { Err(explica("Not Found")) } else { Ok(v) }
        }
        _ if http == 404 => Err(explica("Not Found")),
        _ => Err(format!("O GitHub respondeu com erro ({http}). Tente de novo daqui a pouco")),
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Falha {
    Venceu,
    Outra(String),
}

/// Uma conversa com a API. Devolve o código HTTP e a resposta; quem chama decide o que cada código quer dizer.
fn fala(token: &str, metodo: &str, caminho: &str, corpo: Option<&Value>) -> Result<(u16, Value), Falha> {
    let rede = |_| Falha::Outra(SEM_REDE.into());
    let mut p = ureq::http::Request::builder()
        .method(metodo)
        .uri(format!("{API}{caminho}"))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("Authorization", format!("Bearer {token}"));
    let mut r = match corpo {
        Some(v) => {
            p = p.header("Content-Type", "application/json");
            // conta com pelo menos 32 KB por segundo de envio
            let b = v.to_string();
            manda(120 + b.len() as u64 / 32768, p.body(b).map_err(|_| Falha::Outra("Pedido inválido".into()))?).map_err(rede)?
        }
        None => manda(20, p.body(()).map_err(|_| Falha::Outra("Pedido inválido".into()))?).map_err(rede)?,
    };
    match r.status().as_u16() {
        401 => Err(Falha::Venceu),
        n => match r.body_mut().read_json() {
            Ok(v) => Ok((n, v)),
            Err(_) if (200..300).contains(&n) => Err(Falha::Outra("Não entendi a resposta do GitHub".into())),
            Err(_) => Ok((n, Value::Null)),
        },
    }
}

fn pega(token: &str, caminho: &str) -> Result<Value, Falha> {
    match fala(token, "GET", caminho, None)? {
        (200, v) => Ok(v),
        (403 | 429, _) => Err(Falha::Outra(ESPERE.into())),
        (n, _) => Err(Falha::Outra(format!("O GitHub respondeu com erro ({n})"))),
    }
}

fn explica(erro: &str) -> String {
    match erro {
        "device_flow_disabled" => "Falta marcar \"Enable Device Flow\" no registro do JRUST no GitHub".into(),
        "incorrect_client_credentials" | "Not Found" => "O GitHub não reconheceu o Client ID. Confira se copiou o Client ID, e não o App ID".into(),
        "access_denied" => "Você cancelou no GitHub".into(),
        "expired_token" => "O código venceu. Peça outro".into(),
        outro => format!("O GitHub não aceitou o pedido ({})", outro.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(40).collect::<String>()),
    }
}

/// Transforma a resposta do GitHub em um acesso pronto para usar.
fn acesso_de(v: &Value, client_id: &str, fica: bool) -> Option<Acesso> {
    let token = v["access_token"].as_str()?.to_string();
    let renova = v["refresh_token"].as_str().filter(|s| !s.is_empty());
    let guardado = Guardado {
        client_id: client_id.into(),
        renova: renova.is_some(),
        valor: renova.unwrap_or(&token).into(),
    };
    // um minuto de folga para não vencer no meio de um pedido
    let vence = v["expires_in"].as_u64().map(|s| Instant::now() + Duration::from_secs(s.saturating_sub(60)));
    Some(Acesso { token, vence, guardado, fica, falta_gravar: false, vez: 0 })
}

impl Conta {
    pub fn nova(pasta: PathBuf) -> Self {
        Self { pasta, rede: Default::default(), dentro: Default::default(), enviados: Default::default() }
    }

    /// O arquivo do computador vale mais que o identificador que vem no programa.
    fn app(&self) -> Option<App> {
        let daqui = std::fs::read(self.pasta.join("github.json")).ok().and_then(|b| serde_json::from_slice::<App>(&b).ok());
        let veio = serde_json::from_str::<App>(include_str!("../github.json")).ok();
        [daqui, veio].into_iter().flatten().find(App::valido)
    }

    fn app_ou_erro(&self) -> R<App> {
        self.app().ok_or_else(|| "Falta registrar o JRUST no GitHub".into())
    }

    /// `vez` é a sessão que está na memória; `None` quando o acesso veio do cofre.
    fn renova(&self, app: &App, g: &Guardado, fica: bool, vez: Option<u64>) -> Result<String, Falha> {
        let v = posta(
            "/login/oauth/access_token",
            &[("client_id", &app.client_id), ("grant_type", "refresh_token"), ("refresh_token", &g.valor)],
        )
        .map_err(Falha::Outra)?;
        if let Some(mut a) = acesso_de(&v, &app.client_id, fica) {
            let token = a.token.clone();
            let mut d = tranca(&self.dentro);
            // a pessoa pode ter cancelado enquanto o GitHub respondia
            if d.acesso.as_ref().map(|a| a.vez) != vez {
                return Err(Falha::Outra("A entrada foi cancelada".into()));
            }
            a.vez = vez.unwrap_or(0);
            a.falta_gravar = fica && grava_cofre(&a.guardado).is_err();
            let insistir = a.falta_gravar;
            d.acesso = Some(a);
            drop(d);
            if insistir {
                self.insiste();
            }
            return Ok(token);
        }
        match v["error"].as_str().unwrap_or("") {
            "bad_refresh_token" | "unauthorized" | "expired_token" => Err(Falha::Venceu),
            e => Err(Falha::Outra(explica(e))),
        }
    }

    /// O acesso antigo já não vale: tenta guardar o novo por alguns minutos, sem depender de outra consulta.
    fn insiste(&self) {
        let dentro = self.dentro.clone();
        std::thread::spawn(move || {
            for _ in 0..60 {
                std::thread::sleep(Duration::from_secs(5));
                match tranca(&dentro).acesso.as_mut() {
                    Some(a) if a.falta_gravar => a.falta_gravar = grava_cofre(&a.guardado).is_err(),
                    _ => return,
                }
            }
        });
    }

    /// Chamar só com `rede` trancada.
    fn token(&self, forca: bool) -> Result<String, Falha> {
        let app = self.app_ou_erro().map_err(Falha::Outra)?;
        let (g, fica, vez) = {
            let mut d = tranca(&self.dentro);
            if let Some(a) = d.acesso.as_mut().filter(|a| a.falta_gravar) {
                a.falta_gravar = grava_cofre(&a.guardado).is_err();
            }
            match &d.acesso {
                Some(a) if a.guardado.client_id == app.client_id => {
                    if !forca && a.vence.is_none_or(|v| v > Instant::now()) {
                        return Ok(a.token.clone());
                    }
                    (a.guardado.clone(), a.fica, Some(a.vez))
                }
                _ => match le_cofre() {
                    Some(g) if g.client_id == app.client_id => (g, true, d.acesso.as_ref().map(|a| a.vez)),
                    _ => return Err(Falha::Venceu),
                },
            }
        };
        if g.renova {
            return self.renova(&app, &g, fica, vez);
        }
        if forca {
            return Err(Falha::Venceu);
        }
        let token = g.valor.clone();
        tranca(&self.dentro).acesso = Some(Acesso { token: token.clone(), vence: None, guardado: g, fica, falta_gravar: false, vez: 0 });
        Ok(token)
    }

    /// Faz a consulta e renova o acesso uma vez se ele tiver vencido.
    fn consulta(&self, caminho: &str) -> Result<Value, Falha> {
        let t = self.token(false)?;
        match pega(&t, caminho) {
            Err(Falha::Venceu) => pega(&self.token(true)?, caminho),
            r => r,
        }
    }

    fn esquece(&self) -> R<()> {
        let mut d = tranca(&self.dentro);
        d.acesso = None;
        d.pedido = None;
        d.plano = None;
        drop(d);
        limpa_cofre()
    }

    fn quem(&self) -> Result<Value, Falha> {
        self.consulta("/user").map(|u| pessoa(&u))
    }

    fn aviso(&self) -> Option<&'static str> {
        tranca(&self.dentro).acesso.as_ref().filter(|a| a.falta_gravar).map(|_| "O Windows não deixou guardar o acesso. Ao fechar o programa, você vai precisar entrar de novo")
    }

    /// Várias consultas ao mesmo tempo, com as respostas na ordem pedida.
    fn consultas(&self, caminhos: &[String]) -> Result<Vec<Value>, Falha> {
        let t = self.token(false)?;
        let mut v = vec![];
        for lote in caminhos.chunks(AO_MESMO_TEMPO) {
            let r: Vec<_> = std::thread::scope(|s| {
                let f: Vec<_> = lote.iter().map(|c| s.spawn(|| pega(&t, c))).collect();
                f.into_iter().map(|f| f.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
            });
            for (c, r) in lote.iter().zip(r) {
                // o acesso venceu no meio: renova uma vez só, fora das threads
                v.push(if r == Err(Falha::Venceu) { self.consulta(c)? } else { r? });
            }
        }
        Ok(v)
    }

    /// Lê todas as páginas de cada caminho até o limite. O segundo valor diz se ficou algo de fora.
    fn paginas(&self, caminhos: &[String], campo: &str) -> Result<Vec<(Vec<Value>, bool)>, Falha> {
        let url = |c: &str, p: usize| format!("{c}?per_page=100&page={p}");
        let primeiras = self.consultas(&caminhos.iter().map(|c| url(c, 1)).collect::<Vec<_>>())?;
        let restam: Vec<usize> = primeiras.iter().map(|v| paginas_de(v, campo)).collect();
        let outras: Vec<String> = caminhos.iter().zip(&restam).flat_map(|(c, n)| (2..=(*n).min(MAX_PAGINAS)).map(|p| url(c, p))).collect();
        let mut outras = self.consultas(&outras)?.into_iter();
        Ok(primeiras.into_iter().zip(restam).map(|(v, n)| {
            let l = std::iter::once(v).chain(outras.by_ref().take(n.min(MAX_PAGINAS).saturating_sub(1)));
            (l.flat_map(|mut v| if let Value::Array(l) = v[campo].take() { l } else { vec![] }).collect(), n > MAX_PAGINAS)
        }).collect())
    }

    fn lista(&self) -> Result<Value, Falha> {
        let mut repos = vec![];
        let (inst, mut cortou) = self.paginas(&["/user/installations".into()], "installations")?.remove(0);
        let inst: Vec<_> = inst.iter().filter_map(|i| Some((i["id"].as_u64()?, i["permissions"]["contents"] == "write"))).collect();
        let caminhos: Vec<_> = inst.iter().map(|(id, _)| format!("/user/installations/{id}/repositories")).collect();
        for ((_, grava), (l, c)) in inst.iter().zip(self.paginas(&caminhos, "repositories")?) {
            repos.extend(l.iter().map(|r| resumo(r, *grava)));
            cortou |= c;
        }
        repos.sort_by(|a, b| b["quando"].as_str().cmp(&a["quando"].as_str()));
        Ok(json!({ "repos": repos, "cortou": cortou }))
    }
}

/// Quantas páginas de 100 a lista tem. Sem `total_count`, vale o tamanho da primeira.
fn paginas_de(v: &Value, campo: &str) -> usize {
    let n = v[campo].as_array().map_or(0, Vec::len);
    if n < 100 { 1 } else { v["total_count"].as_u64().map_or(1, |t| (t as usize).div_ceil(100).max(1)) }
}

fn pessoa(u: &Value) -> Value {
    json!({ "login": u["login"].as_str().unwrap_or(""), "nome": u["name"].as_str().unwrap_or("") })
}

/// `grava`: a pessoa já deu ao JRUST a permissão de escrita nos arquivos desta conta.
fn resumo(r: &Value, grava: bool) -> Value {
    let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
    // o que falta para salvar aqui; vazio quando dá
    let falta = if r["archived"] == true {
        "arquivado"
    } else if r["permissions"]["push"] != true {
        "acesso"
    } else if !grava {
        "permissao"
    } else {
        ""
    };
    json!({ "nome": t("full_name"), "sobre": t("description"), "lingua": t("language"), "quando": t("pushed_at"), "privado": r["private"].as_bool().unwrap_or(true), "falta": falta })
}

/// Endereços que o programa pode abrir. A interface escolhe pelo nome, nunca manda um endereço.
fn endereco(qual: &str, app: Option<&App>, repo: &str) -> R<String> {
    Ok(match qual {
        "codigo" => format!("{SITE}/login/device"),
        "cadastro" => format!("{SITE}/signup"),
        "autorizados" => format!("{SITE}/settings/apps/authorizations"),
        "registro" => format!(
            "{SITE}/settings/apps/new?name=JRUST%20Studio&description=Est%C3%BAdio%20visual%20para%20criar%20mods%20de%20Minecraft&url=https%3A%2F%2Fgithub.com&public=true&webhook_active=false&metadata=read&contents=write"
        ),
        "seguranca" => format!("{SITE}/settings/security"),
        "novo" => format!("{SITE}/new"),
        "aprovar" => format!("{SITE}/settings/installations"),
        "permissoes" => format!("{SITE}/settings/apps/{}/permissions", app.ok_or("Falta registrar o JRUST no GitHub")?.slug),
        "registrados" => format!("{SITE}/settings/apps"),
        "projetos" => format!("{SITE}/apps/{}/installations/new", app.ok_or("Falta registrar o JRUST no GitHub")?.slug),
        "repo" => {
            let ok = |s: &str| !s.is_empty() && s != "." && s != ".." && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
            match repo.split_once('/') {
                Some((d, n)) if ok(d) && ok(n) => format!("{SITE}/{d}/{n}"),
                _ => return Err("Repositório inválido".into()),
            }
        }
        _ => return Err("Endereço desconhecido".into()),
    })
}

pub(crate) async fn fora<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|_| "Algo falhou dentro do programa".to_string())?
}

/// `venceu` diz para a tela pedir login de novo; os outros erros mantêm a conta.
fn saida(c: &Conta, r: Result<Value, Falha>) -> R<Value> {
    match r {
        Ok(v) => Ok(v),
        Err(Falha::Venceu) => {
            c.esquece()?;
            Ok(json!({ "venceu": true }))
        }
        Err(Falha::Outra(e)) => Err(e),
    }
}

#[tauri::command]
pub async fn gh_estado(conta: State<'_, Conta>) -> R<Value> {
    let c = conta.inner().clone();
    fora(move || {
        let _r = tranca(&c.rede);
        let Some(app) = c.app() else { return Ok(json!({ "pronto": false })) };
        let tem = tranca(&c.dentro).acesso.is_some() || le_cofre().is_some_and(|g| g.client_id == app.client_id);
        let mut v = json!({ "pronto": true, "app": app, "guardado": tem });
        if tem {
            match c.quem() {
                Ok(u) => {
                    v["conta"] = u;
                }
                Err(Falha::Venceu) => {
                    c.esquece()?;
                    v["guardado"] = json!(false);
                }
                Err(Falha::Outra(e)) => v["erro"] = json!(e),
            }
            v["aviso"] = json!(c.aviso());
        }
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn gh_config(client_id: String, slug: String, conta: State<'_, Conta>) -> R<()> {
    let c = conta.inner().clone();
    fora(move || {
        let slug = slug.trim().trim_end_matches('/').rsplit('/').next().unwrap_or("").to_lowercase();
        let novo = App { client_id: client_id.trim().into(), slug };
        if !novo.valido() {
            return Err("Confira o Client ID e o link do aplicativo".into());
        }
        let _r = tranca(&c.rede);
        let trocou = c.app().is_some_and(|a| a.client_id != novo.client_id);
        let parcial = c.pasta.join("github.json.novo");
        std::fs::create_dir_all(&c.pasta)
            .and_then(|_| std::fs::write(&parcial, serde_json::to_vec_pretty(&novo).unwrap_or_default()))
            .and_then(|_| std::fs::rename(&parcial, c.pasta.join("github.json")))
            .map_err(|_| "Não consegui guardar o registro neste PC".to_string())?;
        // só depois de gravar: o acesso antigo é de outro registro e não serve mais
        if trocou { c.esquece() } else { Ok(()) }
    })
    .await
}

#[tauri::command]
pub async fn gh_codigo(fica: bool, conta: State<'_, Conta>) -> R<Value> {
    let c = conta.inner().clone();
    fora(move || {
        let _r = tranca(&c.rede);
        let app = c.app_ou_erro()?;
        let v = posta("/login/device/code", &[("client_id", &app.client_id)])?;
        let (Some(codigo), Some(mostra)) = (v["device_code"].as_str(), v["user_code"].as_str()) else {
            return Err(explica(v["error"].as_str().unwrap_or("")));
        };
        let mut d = tranca(&c.dentro);
        d.vez += 1;
        let vez = d.vez;
        d.pedido = Some(Pedido { vez, codigo: codigo.into(), fica, app });
        Ok(json!({ "vez": vez, "codigo": mostra, "intervalo": v["interval"].as_u64().unwrap_or(5) }))
    })
    .await
}

/// Pergunta uma vez se a pessoa já confirmou. A tela chama de novo depois do intervalo.
#[tauri::command]
pub async fn gh_espera(vez: u64, conta: State<'_, Conta>) -> R<Value> {
    let c = conta.inner().clone();
    fora(move || {
        let _r = tranca(&c.rede);
        let (codigo, fica, app) = match &tranca(&c.dentro).pedido {
            Some(p) if p.vez == vez => (p.codigo.clone(), p.fica, p.app.clone()),
            _ => return Ok(json!({ "cancelado": true })),
        };
        let v = posta(
            "/login/oauth/access_token",
            &[("client_id", &app.client_id), ("device_code", &codigo), ("grant_type", "urn:ietf:params:oauth:grant-type:device_code")],
        )?;
        let Some(mut a) = acesso_de(&v, &app.client_id, fica) else {
            return match v["error"].as_str().unwrap_or("") {
                "authorization_pending" => Ok(json!({ "espera": true })),
                "slow_down" => Ok(json!({ "espera": true, "intervalo": v["interval"].as_u64().unwrap_or(10) })),
                e => {
                    tranca(&c.dentro).pedido.take_if(|p| p.vez == vez);
                    Ok(json!({ "fim": explica(e) }))
                }
            };
        };
        // nada é guardado antes de saber quem entrou e se a pessoa não desistiu
        let quem = match pega(&a.token, "/user").or_else(|_| pega(&a.token, "/user")) {
            Ok(u) => pessoa(&u),
            Err(_) => {
                tranca(&c.dentro).pedido.take_if(|p| p.vez == vez);
                return Ok(json!({ "fim": "O GitHub confirmou, mas não consegui ler a conta. Tente entrar de novo" }));
            }
        };
        let mut d = tranca(&c.dentro);
        if d.pedido.take_if(|p| p.vez == vez).is_none() {
            return Ok(json!({ "cancelado": true }));
        }
        if fica {
            a.falta_gravar = grava_cofre(&a.guardado).is_err();
        } else {
            limpa_cofre()?;
        }
        a.vez = vez;
        d.plano = None;
        let insistir = a.falta_gravar;
        d.acesso = Some(a);
        drop(d);
        if insistir {
            c.insiste();
        }
        Ok(json!({ "conta": quem, "aviso": c.aviso() }))
    })
    .await
}

/// Desfaz só a tentativa pedida, mesmo que ela tenha acabado de dar certo.
#[tauri::command]
pub async fn gh_cancela(vez: u64, conta: State<'_, Conta>) -> R<()> {
    let c = conta.inner().clone();
    fora(move || {
        let mut d = tranca(&c.dentro);
        d.pedido.take_if(|p| p.vez == vez);
        if d.acesso.take_if(|a| a.vez == vez).is_some() {
            limpa_cofre()?;
        }
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn gh_repos(conta: State<'_, Conta>) -> R<Value> {
    let c = conta.inner().clone();
    fora(move || {
        let _r = tranca(&c.rede);
        let r = c.lista().map(|mut v| {
            v["aviso"] = json!(c.aviso());
            v
        });
        saida(&c, r)
    })
    .await
}

impl Fala for Conta {
    /// Chamar só com `rede` trancada.
    fn pede(&self, metodo: &str, caminho: &str, corpo: Option<&Value>) -> Result<(u16, Value), Falha> {
        match fala(&self.token(false)?, metodo, caminho, corpo) {
            Err(Falha::Venceu) => fala(&self.token(true)?, metodo, caminho, corpo),
            r => r,
        }
    }
}

/// Repositório em que este projeto foi salvo da última vez.
#[tauri::command]
pub async fn gh_ligado(id: String, raiz: State<'_, Raiz>) -> R<Value> {
    let r = raiz.inner().clone();
    fora(move || Ok(crate::salvar::ligado(&r.projeto(&id)?))).await
}

/// Compara o projeto com o GitHub e devolve o resumo para a pessoa conferir. Só lê, não envia nada.
#[tauri::command]
pub async fn gh_prepara(id: String, repo: String, conta: State<'_, Conta>, raiz: State<'_, Raiz>) -> R<Value> {
    let (c, z) = (conta.inner().clone(), raiz.inner().clone());
    fora(move || {
        let pasta = z.projeto(&id)?;
        let _r = tranca(&c.rede);
        tranca(&c.dentro).plano = None;
        let r = c.lista().and_then(|l| {
            let Some(r) = l["repos"].as_array().and_then(|l| l.iter().find(|r| r["nome"] == repo.as_str())) else {
                return Err(Falha::Outra("O JRUST não pode ver este repositório. Escolha-o no GitHub e tente de novo".into()));
            };
            if r["falta"] != "" {
                return Ok(json!({ "falta": r["falta"] }));
            }
            let mut p = prepara(&c, &pasta, &repo)?;
            if p.nada() {
                return Ok(p.liga());
            }
            let mut d = tranca(&c.dentro);
            d.vez += 1;
            p.vez = d.vez;
            let v = p.resumo();
            d.plano = Some(p);
            Ok(v)
        });
        saida(&c, r)
    })
    .await
}

/// Envia exatamente o que foi conferido. O número só vale uma vez, e só depois de `gh_prepara`.
#[tauri::command]
pub async fn gh_salva(vez: u64, mensagem: String, conta: State<'_, Conta>) -> R<Value> {
    let c = conta.inner().clone();
    fora(move || {
        let _r = tranca(&c.rede);
        let Some(p) = tranca(&c.dentro).plano.take_if(|p| p.vez == vez) else {
            return Err("Esta confirmação não vale mais. Confira as mudanças de novo".into());
        };
        let r = salva(&c, &p, &mensagem, &mut tranca(&c.enviados));
        saida(&c, r)
    })
    .await
}

#[tauri::command]
pub async fn gh_sair(conta: State<'_, Conta>) -> R<()> {
    let c = conta.inner().clone();
    fora(move || {
        let _r = tranca(&c.rede);
        c.esquece()
    })
    .await
}

#[tauri::command]
pub fn gh_abre(qual: String, repo: Option<String>, app: AppHandle, conta: State<'_, Conta>) -> R<()> {
    let url = endereco(&qual, conta.app().as_ref(), repo.as_deref().unwrap_or(""))?;
    app.opener().open_url(url, None::<&str>).map_err(|_| "Não consegui abrir o navegador".into())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn app(id: &str, s: &str) -> App {
        App { client_id: id.into(), slug: s.into() }
    }

    #[test]
    fn registro_valida() {
        assert!(app("Iv23liABCDEF12345678", "jrust-studio").valido());
        assert!(!app("", "").valido());
        assert!(!app("Iv23liABC&x=1234", "jrust").valido());
        assert!(!app("Iv23liABCDEF12345678", "../outro").valido());
    }

    #[test]
    fn enderecos_so_do_github() {
        let a = app("Iv23liABCDEF12345678", "jrust-studio");
        assert_eq!(endereco("projetos", Some(&a), "").unwrap(), "https://github.com/apps/jrust-studio/installations/new");
        assert_eq!(endereco("repo", None, "eu/meu-mod").unwrap(), "https://github.com/eu/meu-mod");
        for ruim in ["", "eu", "eu/../x", "eu/..", "https://mau.com/x", "eu/x?y"] {
            assert!(endereco("repo", None, ruim).is_err(), "{ruim}");
        }
        assert!(endereco("https://mau.com", None, "").is_err());
        assert!(endereco("projetos", None, "").is_err());
    }

    #[test]
    fn repositorio_diz_o_que_falta_para_salvar() {
        let r = |push: bool, arq: bool| json!({ "full_name": "eu/mod", "archived": arq, "permissions": { "push": push } });
        assert_eq!(resumo(&r(true, false), true)["falta"], "");
        assert_eq!(resumo(&r(true, false), false)["falta"], "permissao");
        assert_eq!(resumo(&r(false, false), true)["falta"], "acesso");
        assert_eq!(resumo(&r(true, true), true)["falta"], "arquivado");
        assert_eq!(resumo(&json!({}), true)["falta"], "acesso");
    }

    #[test]
    fn conta_as_paginas_que_faltam() {
        let v = |n: usize, t: Value| json!({ "l": vec![0; n], "total_count": t });
        assert_eq!(paginas_de(&v(3, json!(3)), "l"), 1);
        assert_eq!(paginas_de(&v(100, json!(100)), "l"), 1);
        assert_eq!(paginas_de(&v(100, json!(101)), "l"), 2);
        assert_eq!(paginas_de(&v(100, json!(1250)), "l"), 13);
        assert_eq!(paginas_de(&json!({}), "l"), 1);
    }

    #[test]
    fn acesso_que_vence_guarda_so_a_renovacao() {
        let v = json!({ "access_token": "a", "refresh_token": "r", "expires_in": 28800 });
        let a = acesso_de(&v, "id", true).unwrap();
        assert!(a.guardado.renova && a.guardado.valor == "r" && a.vence.is_some());
        let a = acesso_de(&json!({ "access_token": "a" }), "id", true).unwrap();
        assert!(!a.guardado.renova && a.guardado.valor == "a" && a.vence.is_none());
        assert!(acesso_de(&json!({ "error": "authorization_pending" }), "id", true).is_none());
    }

    /// Fala com o GitHub de verdade: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn github_responde() {
        let r = posta("/login/device/code", &[("client_id", "Iv23liNAOEXISTE00000")]);
        assert!(r.unwrap_err().contains("Client ID"));
        assert!(matches!(pega("invalido", "/user"), Err(Falha::Venceu)));
    }
}
