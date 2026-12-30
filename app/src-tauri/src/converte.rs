//! Leva o conteúdo de um mod Java para um pacote do Horizon (.hmod): recursos, dados e blocos e itens simples.
//! Código Java nunca entra no pacote nem é lido aqui; o Rust que saiu dele entra por `com_codigo`. O que ficou de fora sai no relatório, com o motivo.

use crate::github::R;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Arquivos do mod pelo caminho dentro do pacote. `None` é um arquivo grande demais para ler.
pub(crate) type Arquivos = BTreeMap<String, Option<Vec<u8>>>;

#[derive(Debug, Default)]
pub(crate) struct Saida {
    pub id: String,
    pub arquivos: BTreeMap<String, Vec<u8>>,
    pub blocos: Vec<String>,
    pub itens: Vec<String>,
    /// Arquivos de `data/` que foram.
    pub dados: usize,
    /// Caminho e motivo.
    pub fora: Vec<(String, String)>,
    pub avisos: Vec<String>,
    /// Classes Java, sem as internas: é o que precisa ser reescrito.
    pub classes: Vec<String>,
}

impl Saida {
    /// Falso quando tudo o que o mod faz é código: um pacote só com textos e texturas não faria nada no jogo.
    pub fn tem_conteudo(&self) -> bool {
        self.blocos.len() + self.itens.len() + self.dados > 0 || (self.classes.is_empty() && self.arquivos.len() > 1)
    }
}

/// A versão do Horizon para a qual o código é compilado, e a do Minecraft que ela roda.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Alvo {
    pub jogo: String,
    horizon: String,
    mixins: String,
}
impl Alvo {
    /// A mais nova quando este JRUST foi feito. Só vale sem internet.
    pub fn de_reserva() -> Alvo {
        Alvo { jogo: "26.4.1".into(), horizon: "fbf1ec3bd1fa6b7749fb4e9c66f58f94a2e6c5b6".into(), mixins: "4b21053b491513f3991272cca1898e39889de06c".into() }
    }
    /// Lê o `sdk.json` que o Horizon publica com cada versão.
    pub fn le(v: &Value) -> Option<Alvo> {
        let hash = |v: &Value| v.as_str().filter(|x| x.len() == 40 && x.bytes().all(|b| b.is_ascii_hexdigit())).map(String::from);
        let jogo = v["build"]["game"].as_str().filter(|x| !x.is_empty() && x.len() < 40 && x.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b)))?;
        Some(Alvo { jogo: jogo.into(), horizon: hash(&v["build"]["commit"])?, mixins: hash(&v["mixins"]["rev"])? })
    }
}
/// Junta ao pacote o código em Rust e diz para qual versão ele é.
pub(crate) fn com_codigo(s: &mut Saida, codigo: BTreeMap<String, String>, a: &Alvo) -> R<()> {
    let m = s.arquivos.get("horizon-mod.toml").and_then(|b| std::str::from_utf8(b).ok()).ok_or("Sem horizon-mod.toml")?;
    let mut m: toml::Table = toml::from_str(m).map_err(|e| e.to_string())?;
    let n: toml::Table = [("game", &a.jogo), ("horizon", &a.horizon), ("mixins", &a.mixins)].into_iter().map(|(k, x)| (k.to_string(), x.as_str().into())).collect();
    m.insert("native".into(), n.into());
    // quem declara os itens é o código, com o que o mod pede de cada um; o Horizon recusa o mesmo nome duas vezes
    if codigo.contains_key("src/horizon_itens.rs") {
        s.arquivos.retain(|c, _| !(c.starts_with("data/") && c.contains("/horizon/item/")));
        m.insert("side".into(), "both".into());
    }
    s.arquivos.insert("horizon-mod.toml".into(), toml::to_string(&m).map_err(|e| e.to_string())?.into_bytes());
    s.arquivos.extend(codigo.into_iter().map(|(n, t)| (n, t.into_bytes())));
    Ok(())
}

/// Limites do Horizon para o conteúdo de um mod.
pub(crate) const MAX_ARQ: u64 = 16 << 20;
pub(crate) const MAX_TUDO: usize = 512 << 20;
/// Primeira versão do jogo com os formatos de dados que o Horizon lê hoje.
const DADOS_DE: (u32, u32) = (26, 3);
const JAVA: &str = "Depende de código Java";

fn nome_de_aparelho(p: &str) -> bool {
    let r = p.split('.').next().unwrap_or("");
    matches!(r, "con" | "prn" | "aux" | "nul") || (r.len() == 4 && (r.starts_with("com") || r.starts_with("lpt")) && r.as_bytes()[3].is_ascii_digit())
}

fn caminho_serve(c: &str) -> bool {
    c.split('/').all(|p| !p.is_empty() && p.len() <= 255 && !p.starts_with("..") && !p.ends_with('.') && !nome_de_aparelho(p) && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b)))
}

fn executavel(c: &str, b: &[u8]) -> bool {
    ["exe", "dll", "so", "dylib", "jar", "class", "sh", "bat", "cmd", "ps1", "wasm"].iter().any(|e| c.ends_with(&format!(".{e}")))
        || [&b"MZ"[..], b"\x7fELF", b"#!", b"\0asm", b"\xca\xfe\xba\xbe", b"\xcf\xfa\xed\xfe", b"\xce\xfa\xed\xfe"].iter().any(|m| b.starts_with(m))
}

/// O mod foi feito para uma versão do jogo com os formatos de dados atuais?
pub(crate) fn dados_atuais(mc: &str) -> bool {
    let ini = mc.trim_start_matches(|c: char| !c.is_ascii_digit());
    let mut n = ini.split(|c: char| !c.is_ascii_digit()).map(|x| x.parse::<u32>().unwrap_or(0));
    (n.next().unwrap_or(0), n.next().unwrap_or(0)) >= DADOS_DE
}

fn versao_serve(v: &str) -> bool {
    let (nucleo, resto) = v.split_at(v.find(['-', '+']).unwrap_or(v.len()));
    let zeros = ".0".repeat(2usize.saturating_sub(nucleo.matches('.').count()));
    semver::Version::parse(&format!("{nucleo}{zeros}{resto}")).is_ok()
}

/// Descrição, autores e endereço, que a tela não usa mas o Horizon mostra.
fn ficha(arqs: &BTreeMap<&str, &Option<Vec<u8>>>) -> (Option<String>, Vec<String>, Option<String>) {
    let txt = |c: &str| arqs.get(c).and_then(|b| b.as_deref()).map(|b| String::from_utf8_lossy(b).into_owned());
    let s = |v: &Value| v.as_str().map(|x| x.trim().to_string()).filter(|x| !x.is_empty());
    let pessoas = |v: &Value| match v {
        Value::String(t) => t.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
        Value::Array(l) => l.iter().filter_map(|p| s(p).or_else(|| s(&p["name"]))).collect(),
        _ => vec![],
    };
    let url = |l: &[&Value]| l.iter().filter_map(|v| s(v)).find(|u| u.len() <= 2048 && (u.starts_with("https://") || u.starts_with("http://")));
    if let Some(v) = txt("fabric.mod.json").and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        return (s(&v["description"]), pessoas(&v["authors"]), url(&[&v["contact"]["homepage"], &v["contact"]["sources"]]));
    }
    for c in ["META-INF/neoforge.mods.toml", "META-INF/mods.toml"] {
        if let Some(v) = txt(c).and_then(|t| toml::from_str::<Value>(&t).ok()) {
            let m = &v["mods"][0];
            return (s(&m["description"]), pessoas(&m["authors"]), url(&[&m["displayURL"], &m["modUrl"]]));
        }
    }
    (None, vec![], None)
}

/// Por que este dado não funciona sem o Java do mod. `existe` diz se um id do mod foi para o pacote.
fn trava(v: &Value, meu: &str, estrito: bool, existe: &dyn Fn(&str) -> bool) -> Option<String> {
    let falta = |s: &str| s.strip_prefix(meu).is_some_and(|r| r.starts_with(':')) && !existe(s);
    let olha = |s: &str| falta(s).then(|| format!("Usa {s}, que não foi convertido"));
    match v {
        Value::String(s) if estrito => olha(s),
        Value::Array(l) => l.iter().find_map(|x| trava(x, meu, estrito, existe)),
        Value::Object(o) => o.iter().find_map(|(k, x)| {
            if k.ends_with(":conditions") || k.ends_with(":load_conditions") {
                return Some("Tem uma condição do carregador de mods Java".into());
            }
            if k == "type" {
                if let Some(t) = x.as_str().filter(|t| t.split_once(':').is_some_and(|(n, _)| n != "minecraft")) {
                    return Some(format!("{JAVA}: o tipo {t}"));
                }
            }
            if k == "random_sequence" {
                return None;
            }
            let cita = matches!(k.as_str(), "id" | "Name" | "item" | "items" | "block" | "blocks");
            olha(k).or_else(|| trava(x, meu, estrito || (cita && !x.is_object()), existe))
        }),
        _ => None,
    }
}

pub(crate) fn converte(quem: &Value, arqs: &Arquivos) -> R<Saida> {
    let t = |k: &str| quem[k].as_str().map(str::trim).filter(|x| !x.is_empty());
    let meu = t("id").ok_or("Não achei a identificação do mod. O pacote precisa do fabric.mod.json ou do mods.toml")?;
    let id: String = meu.chars().map(|c| if c == '-' || c == '.' { '_' } else { c }).collect();
    if !(1..=64).contains(&id.len()) || !caminho_serve(meu) || matches!(id.as_str(), "minecraft" | "c" | "horizon") {
        return Err(format!("O Horizon não aceita a identificação {meu}"));
    }
    let mut s = Saida { id: id.clone(), ..Default::default() };
    // código-fonte: os recursos ficam na raiz do pacote depois de compilar
    let mut raiz: BTreeMap<&str, &Option<Vec<u8>>> = BTreeMap::new();
    for (n, b) in arqs {
        let c = ["src/main/resources/", "src/generated/resources/"].iter().find_map(|p| n.strip_prefix(p)).unwrap_or(n);
        raiz.entry(c).or_insert(b);
        let nome = n.rsplit('/').next().unwrap_or(n);
        if [".class", ".java", ".kt"].iter().any(|e| n.ends_with(e)) && (n.ends_with(".java") || !nome.contains('$')) && !nome.starts_with("package-info") && !nome.starts_with("module-info") && !n.starts_with("src/test/") {
            s.classes.push(n.clone());
        } else if n.ends_with(".jar") && n.starts_with("META-INF/") {
            s.fora.push((n.clone(), "É outro mod ou biblioteca em Java, embutido neste".into()));
        }
    }
    let atuais = dados_atuais(t("mc").unwrap_or(""));

    // 1. o que o Horizon aceita ler, sem olhar ainda para quem depende de quem
    let mut json: BTreeMap<String, Value> = BTreeMap::new();
    for (&c, b) in &raiz {
        let mut p = c.splitn(3, '/');
        let (Some(topo @ ("assets" | "data")), Some(ns), Some(resto)) = (p.next(), p.next(), p.next()) else { continue };
        let tag = topo == "data" && resto.starts_with("tags/");
        let comum = matches!(ns, "minecraft" | "c") && (tag || (topo == "assets" && ns == "minecraft" && resto.starts_with("atlases/")));
        let porque = if ns != meu && !comum {
            "Está no espaço de nomes de outro mod ou do jogo"
        } else if !caminho_serve(c) {
            "O nome tem letras maiúsculas ou sinais que o Horizon recusa"
        } else if b.is_none() {
            "Passa de 16 MB, o limite do Horizon"
        } else if topo == "data" && !tag && !atuais {
            "O formato dos dados é de outra versão do jogo"
        } else {
            let mut b = b.as_deref().unwrap_or_default();
            if executavel(c, b) {
                "O Horizon não aceita arquivos executáveis"
            } else {
                if c.ends_with(".json") || c.ends_with(".mcmeta") {
                    b = b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(b);
                    match serde_json::from_slice(b) {
                        Ok(v) => json.insert(c.to_string(), v),
                        Err(_) => {
                            s.fora.push((c.to_string(), "O JSON tem erro de escrita".into()));
                            continue;
                        }
                    };
                }
                s.arquivos.insert(c.to_string(), b.to_vec());
                continue;
            }
        };
        s.fora.push((c.to_string(), porque.into()));
    }

    // 2. blocos e itens simples; o resto depende do código que os registra
    let nome_em = |c: &str, pasta: &str| c.strip_prefix(&format!("assets/{meu}/{pasta}/")).and_then(|r| r.strip_suffix(".json")).map(String::from);
    let mut declara: Vec<(String, Value)> = vec![];
    let com_item = |n: &str| ["items", "models/item"].iter().any(|p| json.contains_key(&format!("assets/{meu}/{p}/{n}.json")));
    let mut de_bloco = vec![];
    for (c, v) in &json {
        let Some(n) = nome_em(c, "blockstates") else { continue };
        de_bloco.push(n.clone());
        if v["variants"].as_object().is_some_and(|o| o.len() == 1 && o.contains_key("")) {
            s.blocos.push(format!("{meu}:{n}"));
            declara.push((format!("data/{meu}/horizon/block/{n}.json"), serde_json::json!({ "template": "minecraft:stone", "item": com_item(&n) })));
        } else {
            s.arquivos.remove(c);
            s.fora.push((c.clone(), "O bloco tem estados, e quem os define é o código Java".into()));
        }
    }
    let chaves: BTreeSet<String> = json.iter().filter(|(c, _)| nome_em(c, "lang").is_some()).filter_map(|(_, v)| v.as_object()).flat_map(|o| o.keys().cloned()).collect();
    let nomes: BTreeSet<String> = json.keys().filter_map(|c| nome_em(c, "items").or_else(|| nome_em(c, "models/item"))).collect();
    for n in nomes {
        let bloco = s.blocos.contains(&format!("{meu}:{n}"));
        if !bloco && (de_bloco.contains(&n) || !chaves.contains(&format!("item.{meu}.{}", n.replace('/', ".")))) {
            continue;
        }
        if !bloco {
            s.itens.push(format!("{meu}:{n}"));
            declara.push((format!("data/{meu}/horizon/item/{n}.json"), serde_json::json!({ "template": "minecraft:stick" })));
        }
        let def = format!("assets/{meu}/items/{n}.json");
        if !json.contains_key(&def) {
            declara.push((def, serde_json::json!({ "model": { "type": "minecraft:model", "model": format!("{meu}:item/{n}") } })));
        }
    }

    // 3. dados que citam o que não foi. Tirar um pode travar outro, então repete até parar
    let meus = format!("data/{meu}/");
    let pasta = |c: &str| c.strip_prefix(&meus).map(|r| r.split('/').next().unwrap_or("").to_string());
    loop {
        let existe = |x: &str| {
            let n = x.split_once(':').map_or(x, |p| p.1);
            s.blocos.iter().chain(&s.itens).any(|i| i == x) || s.arquivos.contains_key(&format!("{meus}loot_table/{n}.json"))
        };
        let sai: Vec<(String, String)> = json
            .iter()
            .filter(|(c, _)| s.arquivos.contains_key(*c))
            .filter_map(|(c, v)| {
                let p = pasta(c).filter(|p| p != "tags")?;
                trava(v, meu, p == "recipe" || p == "loot_table", &existe).map(|m| (c.clone(), m))
            })
            .collect();
        if sai.is_empty() {
            break;
        }
        for (c, m) in sai {
            s.arquivos.remove(&c);
            s.fora.push((c, m));
        }
    }
    // um arquivo de geração de mundo cita os outros: faltando um, o mundo não abre
    let mundo = |c: &str| pasta(c).is_some_and(|p| p == "worldgen");
    if s.fora.iter().any(|(c, _)| mundo(c)) {
        let resto: Vec<String> = s.arquivos.keys().filter(|c| mundo(c)).cloned().collect();
        for c in resto {
            s.arquivos.remove(&c);
            s.fora.push((c, "Outra parte da geração de mundo ficou de fora, e uma depende da outra".into()));
        }
    }
    s.dados = s.arquivos.keys().filter(|c| c.starts_with("data/")).count();
    let registra = !s.blocos.is_empty() || !s.itens.is_empty();
    for (c, v) in declara {
        // a declaração que o autor escreveu fica
        if !s.arquivos.contains_key(&c) {
            s.arquivos.insert(c, serde_json::to_vec_pretty(&v).map_err(|e| e.to_string())?);
        }
    }

    // 4. a ficha
    let (desc, autores, url) = ficha(&raiz);
    let mut m = toml::Table::new();
    let versao = t("versao").unwrap_or("");
    let v = if versao_serve(versao) { versao } else {
        s.avisos.push(format!("O Horizon não lê a versão \"{versao}\". No pacote ficou 0.1.0"));
        "0.1.0"
    };
    for (k, x) in [("id", id.as_str()), ("name", t("nome").unwrap_or(meu)), ("version", v), ("api", "0.2"), ("side", if registra || s.dados > 0 { "both" } else { "client" })] {
        m.insert(k.into(), x.into());
    }
    m.insert("capabilities".into(), vec!["registries"].into());
    if id != meu {
        m.insert("namespaces".into(), vec![meu].into());
    }
    if let Some(d) = desc {
        m.insert("description".into(), d.into());
    }
    if !autores.is_empty() {
        m.insert("authors".into(), autores.into());
    }
    let licenca = t("licenca");
    if let Some(l) = licenca {
        m.insert("license".into(), l.into());
    }
    match (licenca, url) {
        (Some(l), Some(u)) if !versao.is_empty() && [meu, versao, l].iter().all(|x| x.len() <= 256) => {
            let de: toml::Table = [("id", meu), ("version", versao), ("license", l), ("url", &u)].into_iter().map(|(k, x)| (k.to_string(), x.into())).collect();
            m.insert("ported_from".into(), de.into());
        }
        _ => s.avisos.push("O mod original não informa licença e endereço. Antes de publicar, preencha ported_from no horizon-mod.toml".into()),
    }
    if s.arquivos.values().map(Vec::len).sum::<usize>() > MAX_TUDO {
        return Err("O conteúdo passa de 512 MB, o limite do Horizon".into());
    }
    s.arquivos.insert("horizon-mod.toml".into(), toml::to_string(&m).map_err(|e| e.to_string())?.into_bytes());
    s.fora.sort();
    Ok(s)
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    const TOML: &str = "license=\"MIT\"\n[[mods]]\nmodId=\"rubi\"\ndisplayName=\"Rubi\"\nversion=\"1.2\"\nauthors=\"Ana, Beto\"\ndescription='''\nPedras vermelhas.\n'''\ndisplayURL=\"https://exemplo.com/rubi\"\n";

    fn quem(id: &str, mc: &str) -> Value {
        json!({ "loader": "NeoForge", "id": id, "nome": "Rubi", "versao": "1.2", "mc": mc, "licenca": "MIT" })
    }

    fn arqs(l: &[(&str, &str)]) -> Arquivos {
        l.iter().map(|(n, b)| (n.to_string(), Some(b.as_bytes().to_vec()))).collect()
    }

    fn faz(mc: &str, l: &[(&str, &str)]) -> Saida {
        converte(&quem("rubi", mc), &arqs(l)).unwrap()
    }

    fn js(s: &Saida, c: &str) -> Value {
        serde_json::from_slice(s.arquivos.get(c).unwrap_or_else(|| panic!("sem {c}: {:?}", s.fora))).unwrap()
    }

    fn manifesto(s: &Saida) -> toml::Table {
        toml::from_str(std::str::from_utf8(&s.arquivos["horizon-mod.toml"]).unwrap()).unwrap()
    }

    fn motivo<'a>(s: &'a Saida, c: &str) -> &'a str {
        s.fora.iter().find(|f| f.0 == c).map_or("", |f| &f.1)
    }

    const BLOCO: &str = r#"{"variants":{"":{"model":"rubi:block/pedra"}}}"#;

    #[test]
    fn manifesto_sai_da_ficha_do_mod_java() {
        let m = manifesto(&faz("[26.3,)", &[("META-INF/neoforge.mods.toml", TOML), ("assets/rubi/lang/en_us.json", "{}")]));
        assert_eq!((m["id"].as_str(), m["name"].as_str(), m["version"].as_str(), m["api"].as_str()), (Some("rubi"), Some("Rubi"), Some("1.2"), Some("0.2")));
        assert_eq!((m["description"].as_str(), m["license"].as_str()), (Some("Pedras vermelhas."), Some("MIT")));
        assert_eq!(m["authors"], toml::Value::from(vec!["Ana", "Beto"]));
        assert_eq!(m["capabilities"], toml::Value::from(vec!["registries"]));
        assert_eq!((m["ported_from"]["id"].as_str(), m["ported_from"]["url"].as_str()), (Some("rubi"), Some("https://exemplo.com/rubi")));
    }

    #[test]
    fn codigo_entra_com_a_versao_do_horizon_no_manifesto() {
        let v = json!({ "build": { "commit": "a".repeat(40), "game": "26.5" }, "mixins": { "rev": "b".repeat(40) } });
        let a = Alvo::le(&v).unwrap();
        let mut s = faz("[26.3]", &[("assets/rubi/lang/en_us.json", r#"{"item.rubi.gema":"Gema"}"#), ("assets/rubi/models/item/gema.json", "{}")]);
        com_codigo(&mut s, [("src/lib.rs".to_string(), "// oi".to_string())].into(), &a).unwrap();
        let m = manifesto(&s);
        assert_eq!((m["native"]["game"].as_str(), m["native"]["horizon"].as_str(), m["native"]["mixins"].as_str()), (Some("26.5"), Some(&*"a".repeat(40)), Some(&*"b".repeat(40))));
        assert_eq!((m["id"].as_str(), s.arquivos["src/lib.rs"].as_slice()), (Some("rubi"), &b"// oi"[..]));
        // resposta estranha não vira versão
        for ruim in [json!({}), json!({ "build": { "commit": "x", "game": "26.5" }, "mixins": { "rev": "b".repeat(40) } }), json!({ "build": { "commit": "a".repeat(40), "game": "26\n5" }, "mixins": { "rev": "b".repeat(40) } })] {
            assert_eq!(Alvo::le(&ruim), None);
        }
        // sem itens no código, quem os declara é o pacote
        assert!(s.arquivos.contains_key("data/rubi/horizon/item/gema.json"));
        com_codigo(&mut s, [("src/horizon_itens.rs".to_string(), String::new())].into(), &a).unwrap();
        assert!(!s.arquivos.contains_key("data/rubi/horizon/item/gema.json"));
        assert_eq!(manifesto(&s)["side"].as_str(), Some("both"));
    }

    #[test]
    fn id_com_hifen_guarda_o_nome_antigo_nos_arquivos() {
        let s = converte(&quem("meu-rubi", "[26.3]"), &arqs(&[("assets/meu-rubi/lang/en_us.json", "{}")])).unwrap();
        let m = manifesto(&s);
        assert_eq!((m["id"].as_str(), &m["namespaces"]), (Some("meu_rubi"), &toml::Value::from(vec!["meu-rubi"])));
        assert!(s.arquivos.contains_key("assets/meu-rubi/lang/en_us.json"));
        assert!(m.get("ported_from").is_none(), "sem endereço do original o Horizon recusa ported_from");
    }

    #[test]
    fn versao_que_o_horizon_nao_le_vira_outra_com_aviso() {
        let mut q = quem("rubi", "[26.3]");
        q["versao"] = json!("mc26.3-v2");
        let s = converte(&q, &arqs(&[("assets/rubi/lang/en_us.json", "{}")])).unwrap();
        assert_eq!(manifesto(&s)["version"].as_str(), Some("0.1.0"));
        assert!(s.avisos.iter().any(|a| a.contains("mc26.3-v2")));
    }

    #[test]
    fn sem_id_ou_com_id_reservado_nao_converte() {
        for id in ["", "minecraft", "horizon", "c", "con"] {
            assert!(converte(&quem(id, "[26.3]"), &arqs(&[("assets/x/a.txt", "x")])).is_err(), "{id}");
        }
    }

    #[test]
    fn bloco_simples_e_item_simples_sao_declarados() {
        let s = faz("[26.3]", &[
            ("assets/rubi/blockstates/pedra.json", BLOCO),
            ("assets/rubi/models/item/pedra.json", "{}"),
            ("assets/rubi/models/item/gema.json", "{}"),
            ("assets/rubi/models/item/arco_puxando.json", "{}"),
            ("assets/rubi/lang/en_us.json", r#"{"item.rubi.gema":"Ruby"}"#),
        ]);
        assert_eq!((s.blocos.as_slice(), s.itens.as_slice()), (&["rubi:pedra".to_string()][..], &["rubi:gema".to_string()][..]));
        assert_eq!(js(&s, "data/rubi/horizon/block/pedra.json"), json!({ "template": "minecraft:stone", "item": true }));
        assert_eq!(js(&s, "data/rubi/horizon/item/gema.json"), json!({ "template": "minecraft:stick" }));
        // desde a 1.21.4 o item precisa de uma definição que aponta o modelo
        assert_eq!(js(&s, "assets/rubi/items/gema.json")["model"], json!({ "type": "minecraft:model", "model": "rubi:item/gema" }));
        assert_eq!(manifesto(&s)["side"].as_str(), Some("both"));
    }

    #[test]
    fn bloco_com_estados_fica_de_fora_com_motivo() {
        let c = "assets/rubi/blockstates/forno.json";
        let s = faz("[26.3]", &[(c, r#"{"variants":{"lit=true":{"model":"a"},"lit=false":{"model":"b"}}}"#), ("assets/rubi/lang/en_us.json", r#"{"item.rubi.forno":"x"}"#), ("assets/rubi/models/item/forno.json", "{}")]);
        assert!(s.blocos.is_empty() && s.itens.is_empty() && !s.arquivos.contains_key(c));
        assert!(motivo(&s, c).contains("estados"));
    }

    #[test]
    fn receita_de_item_que_nao_foi_fica_de_fora() {
        let (boa, ruim) = ("data/rubi/recipe/boa.json", "data/rubi/recipe/ruim.json");
        let r = |i: &str| format!(r#"{{"type":"minecraft:crafting_shapeless","ingredients":["minecraft:stone"],"result":{{"id":"{i}"}}}}"#);
        let s = faz("[26.3]", &[("assets/rubi/blockstates/pedra.json", BLOCO), (boa, &r("rubi:pedra")), (ruim, &r("rubi:maquina"))]);
        assert!(s.arquivos.contains_key(boa) && !s.arquivos.contains_key(ruim));
        assert!(motivo(&s, ruim).contains("rubi:maquina"));
        assert_eq!(s.dados, 1);
    }

    #[test]
    fn dado_que_depende_de_java_ou_do_loader_fica_de_fora() {
        let (tipo, cond) = ("data/rubi/recipe/tipo.json", "data/rubi/recipe/cond.json");
        let s = faz("[26.3]", &[(tipo, r#"{"type":"rubi:moer"}"#), (cond, r#"{"neoforge:conditions":[],"type":"minecraft:smelting"}"#)]);
        assert!(motivo(&s, tipo).contains("rubi:moer") && motivo(&s, cond).contains("condição"));
        assert_eq!(s.dados, 0);
    }

    #[test]
    fn tabela_de_itens_pode_citar_a_propria_sequencia() {
        let c = "data/rubi/loot_table/blocks/pedra.json";
        let s = faz("[26.3]", &[("assets/rubi/blockstates/pedra.json", BLOCO), (c, r#"{"type":"minecraft:block","random_sequence":"rubi:blocks/pedra","pools":[{"entries":[{"type":"minecraft:item","name":"rubi:pedra"}]}]}"#)]);
        assert!(s.arquivos.contains_key(c), "{:?}", s.fora);
    }

    #[test]
    fn dados_de_outra_versao_do_jogo_ficam_de_fora_menos_as_tags() {
        let (r, t) = ("data/rubi/recipe/a.json", "data/minecraft/tags/block/walls.json");
        for (mc, vai) in [("[1.21.1,1.22)", false), ("[26.2]", false), ("", false), ("[26.3]", true), (">=26.4.1", true), ("~26.3", true), ("27.0", true)] {
            let s = faz(mc, &[(r, r#"{"type":"minecraft:smelting"}"#), (t, r#"{"values":[]}"#)]);
            assert_eq!((s.arquivos.contains_key(r), s.arquivos.contains_key(t)), (vai, true), "{mc}");
        }
    }

    #[test]
    fn so_entra_o_que_o_horizon_aceita() {
        let mut a = arqs(&[
            ("assets/rubi/lang/en_us.json", "\u{feff}{}"),
            ("assets/rubi/textures/Grande.png", "x"),
            ("assets/rubi/quebrado.json", "{"),
            ("assets/rubi/nada.bin", "MZ\0"),
            ("assets/rubi/roda.sh", "echo"),
            ("assets/outro/lang/en_us.json", "{}"),
            ("assets/minecraft/textures/block/stone.png", "x"),
            ("assets/minecraft/atlases/blocks.json", "{}"),
            ("data/neoforge/tags/item/a.json", "{}"),
            ("data/c/tags/item/gems.json", "{}"),
            ("rubi/Rubi.class", "x"),
            ("META-INF/jarjar/lib.jar", "x"),
        ]);
        a.insert("assets/rubi/video.bin".into(), None);
        let s = converte(&quem("rubi", "[26.3]"), &a).unwrap();
        let foi: Vec<_> = s.arquivos.keys().map(String::as_str).collect();
        assert_eq!(foi, ["assets/minecraft/atlases/blocks.json", "assets/rubi/lang/en_us.json", "data/c/tags/item/gems.json", "horizon-mod.toml"]);
        assert_eq!(s.arquivos["assets/rubi/lang/en_us.json"], b"{}");
        for c in ["assets/rubi/textures/Grande.png", "assets/rubi/quebrado.json", "assets/rubi/nada.bin", "assets/rubi/roda.sh", "assets/rubi/video.bin", "assets/outro/lang/en_us.json", "assets/minecraft/textures/block/stone.png", "data/neoforge/tags/item/a.json", "META-INF/jarjar/lib.jar"] {
            assert!(!motivo(&s, c).is_empty(), "{c}");
        }
    }

    #[test]
    fn mod_que_e_so_codigo_nao_tem_conteudo() {
        let s = faz("[26.3]", &[("assets/rubi/lang/en_us.json", "{}"), ("rubi/Tela.class", "x"), ("rubi/Tela$1.class", "x")]);
        assert!(!s.tem_conteudo());
        assert_eq!(s.classes, ["rubi/Tela.class"]);
        assert!(faz("[26.3]", &[("assets/rubi/textures/a.png", "x")]).tem_conteudo(), "sem código, os recursos são o mod");
        assert!(faz("[26.3]", &[("assets/rubi/blockstates/pedra.json", BLOCO), ("rubi/A.class", "x")]).tem_conteudo());
    }

    #[test]
    fn geracao_de_mundo_vai_inteira_ou_nao_vai() {
        let (a, b) = ("data/rubi/worldgen/configured_feature/a.json", "data/rubi/worldgen/placed_feature/b.json");
        let (ta, tb) = (r#"{"type":"minecraft:ore","config":{"state":{"Name":"rubi:pedra"}}}"#, r#"{"feature":"rubi:a","placement":[]}"#);
        let s = faz("[26.3]", &[("assets/rubi/blockstates/pedra.json", BLOCO), (a, ta), (b, tb)]);
        assert_eq!(s.dados, 2, "{:?}", s.fora);
        let s = faz("[26.3]", &[(a, ta), (b, tb)]);
        assert_eq!(s.dados, 0);
        assert!(motivo(&s, a).contains("rubi:pedra") && motivo(&s, b).contains("geração de mundo"));
    }

    #[test]
    fn codigo_fonte_usa_a_pasta_de_recursos() {
        let s = faz("[26.3]", &[("src/main/resources/assets/rubi/blockstates/pedra.json", BLOCO), ("src/main/java/rubi/A.java", "class A {}"), ("src/main/java/rubi/B$C.java", "class B$C {}"), ("rubi/A$1.class", "")]);
        // num arquivo do autor, o `$` faz parte do nome; num compilado, é uma classe de dentro de outra
        assert_eq!((s.blocos.len(), s.classes.as_slice()), (1, &["src/main/java/rubi/A.java".to_string(), "src/main/java/rubi/B$C.java".into()][..]));
        assert!(s.arquivos.contains_key("assets/rubi/blockstates/pedra.json"));
    }
}
