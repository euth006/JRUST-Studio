//! Converte o código Java de um mod em um projeto Rust. Regras fixas, sem IA e sem internet.
//! Só conta como convertido o que o Rust compilou.

mod java;
mod rust;

use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

pub type R<T> = Result<T, String>;

const APOIO: &str = include_str!("apoio.rs");
/// Quantas vezes o Rust pode recusar métodos antes de o tradutor desistir.
const RODADAS: usize = 12;
/// Espaço para o código mais fundo que `java.rs` aceita. O Windows só reserva; a memória entra conforme o uso.
const PILHA: usize = 512 << 20;

pub struct Traduzido {
    /// Caminho dentro do projeto e conteúdo.
    pub arquivos: BTreeMap<String, String>,
    pub classes: Vec<Value>,
}

/// Confere o projeto gerado. Devolve os erros do Rust: arquivo, linha a partir de 1 e mensagem.
pub type Confere<'a> = dyn FnMut(&BTreeMap<String, String>) -> R<Vec<(String, usize, String)>> + Send + 'a;

/// `fontes` é o nome de cada classe de fora e o Java dela, ou por que ele não saiu.
pub fn traduz(id: &str, fontes: &[(String, R<String>)], confere: &mut Confere) -> R<Traduzido> {
    std::thread::scope(|s| {
        let t = std::thread::Builder::new().stack_size(PILHA).spawn_scoped(s, || na_pilha_grande(id, fontes, confere)).map_err(|_| "Sem memória para converter")?;
        t.join().unwrap_or_else(|_| Err("A conversão parou por um erro interno".into()))
    })
}

fn na_pilha_grande(id: &str, fontes: &[(String, R<String>)], confere: &mut Confere) -> R<Traduzido> {
    let (mut arqs, mut ruins) = (vec![], vec![]);
    for (n, f) in fontes {
        match f.as_ref().map_err(|e| e.clone()).and_then(|t| java::le(t)) {
            Ok(a) => arqs.push(a),
            Err(e) => ruins.push((n.clone(), e)),
        }
    }
    let mut p = rust::Projeto::novo(arqs);
    for _ in 0..RODADAS {
        let prontas = p.traduz();
        let (arquivos, onde) = monta(id, &p, &prontas);
        let erros = confere(&arquivos)?;
        if erros.is_empty() {
            return Ok(Traduzido { arquivos, classes: relatorio(&p, &prontas, ruins) });
        }
        let mut novo = false;
        for (a, l, m) in erros {
            let Some((i, k)) = onde.get(&a).and_then(|v| v.iter().find(|x| x.0 <= l && l <= x.1)).map(|x| x.2.clone()) else {
                return Err(format!("O Rust gerado não compila em {a}, linha {l}: {m}"));
            };
            match k {
                Some(k) => novo |= p.barrados.insert(k, format!("o Rust recusou: {m}")).is_none(),
                None => novo |= p.sem.insert(i, format!("o Rust recusou: {m}")).is_none(),
            }
        }
        if !novo {
            return Err("O Rust gerado não compila, e o erro não está em um método só".into());
        }
    }
    Err("O Rust recusou o código muitas vezes seguidas".into())
}

type Onde = HashMap<String, Vec<(usize, usize, (usize, Option<String>))>>;

fn arquivo(modulo: &str) -> String {
    format!("src/{}.rs", modulo.replace("r#", "").replace("::", "/"))
}

fn monta(id: &str, p: &rust::Projeto, prontas: &[Option<rust::Pronta>]) -> (BTreeMap<String, String>, Onde) {
    let mut arqs: BTreeMap<String, String> = BTreeMap::new();
    let mut onde: Onde = HashMap::new();
    let mut mods: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (i, pr) in prontas.iter().enumerate() {
        let Some(pr) = pr else { continue };
        let c = &p.cs[i];
        let a = arquivo(&c.modulo);
        if !arqs.contains_key(&a) {
            let mut us: Vec<String> = prontas.iter().enumerate().filter(|(j, _)| p.cs[*j].modulo == c.modulo).filter_map(|(_, x)| x.as_ref()).flat_map(|x| x.usa.iter()).filter(|j| p.cs[**j].modulo != c.modulo && !p.sem.contains_key(j)).map(|j| format!("use crate::{}::{};\n", p.cs[*j].modulo, p.cs[*j].rust)).collect();
            us.sort();
            us.dedup();
            arqs.insert(a.clone(), format!("use crate::apoio::*;\n{}use std::cell::RefCell;\nuse std::rc::Rc;\n", us.concat()));
            let mut m = c.modulo.as_str();
            loop {
                let (pai, f) = m.rsplit_once("::").unwrap_or(("", m));
                let v = mods.entry(pai.into()).or_default();
                if !v.iter().any(|x| x == f) {
                    v.push(f.into());
                }
                if pai.is_empty() {
                    break;
                }
                m = pai;
            }
        }
        let t = arqs.get_mut(&a).unwrap();
        t.push('\n');
        let n = t.lines().count();
        t.push_str(&pr.codigo);
        let v = onde.entry(a).or_default();
        // primeiro os métodos; o que sobrar é da classe
        v.extend(pr.linhas.iter().zip(&pr.metodos).map(|((x, y), m)| (n + x + 1, n + y, (i, Some(m.chave.clone())))));
        v.push((n + 1, t.lines().count(), (i, None)));
    }
    for (pai, v) in &mods {
        let l: String = v.iter().map(|m| format!("pub mod {m};\n")).collect();
        if pai.is_empty() {
            arqs.insert("src/lib.rs".into(), format!("//! Convertido de Java pelo JRUST Studio. O que ficou para revisar está marcado com `NÃO CONVERTIDO`.\n#![allow(dead_code, unused, unreachable_code, clippy::all)]\n\n#[macro_use]\npub mod apoio;\n{l}"));
        } else {
            let a = arquivo(pai);
            let t = arqs.remove(&a).unwrap_or_default();
            // a classe tem o mesmo nome do pacote: as linhas dela descem
            let d = l.lines().count();
            onde.get_mut(&a).into_iter().flatten().for_each(|x| (x.0, x.1) = (x.0 + d, x.1 + d));
            arqs.insert(a, l + &t);
        }
    }
    arqs.entry("src/lib.rs".into()).or_insert_with(|| "#[macro_use]\npub mod apoio;\n".into());
    arqs.insert("src/apoio.rs".into(), APOIO.into());
    arqs.insert("Cargo.toml".into(), format!("[package]\nname = \"{id}\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.89\"\npublish = false\n\n[workspace]\n"));
    (arqs, onde)
}

/// Situação de cada classe: `toda`, `parte` ou `nada`.
fn relatorio(p: &rust::Projeto, prontas: &[Option<rust::Pronta>], ruins: Vec<(String, String)>) -> Vec<Value> {
    let dep = p.dependem(prontas);
    let mut v: Vec<Value> = prontas
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let nome = &p.cs[i].fqn;
            let Some(x) = x else {
                return json!({ "nome": nome, "estado": "nada", "arquivo": null, "motivo": p.sem.get(&i), "metodos": [], "avisos": [] });
            };
            let ms: Vec<Value> = x.metodos.iter().map(|m| json!({ "nome": m.nome, "ok": m.motivo.is_none(), "motivo": m.motivo, "depende": dep.get(&m.chave) })).collect();
            let bons = ms.iter().filter(|m| m["ok"] == true && m["depende"].is_null()).count();
            let estado = if bons == ms.len() && x.avisos.is_empty() { "toda" } else if bons == 0 && !ms.is_empty() { "nada" } else { "parte" };
            json!({ "nome": nome, "estado": estado, "arquivo": arquivo(&p.cs[i].modulo), "motivo": null, "metodos": ms, "avisos": x.avisos })
        })
        .chain(ruins.into_iter().map(|(n, e)| json!({ "nome": n, "estado": "nada", "arquivo": null, "motivo": format!("não consegui ler o Java: {e}"), "metodos": [], "avisos": [] })))
        .collect();
    v.sort_by_key(|c| c["nome"].as_str().unwrap_or("").to_string());
    v
}

/// Lê a saída de `cargo check --message-format=json`.
pub fn erros_do_cargo(saida: &str) -> Vec<(String, usize, String)> {
    saida
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["reason"] == "compiler-message" && v["message"]["level"] == "error")
        .filter_map(|v| {
            let m = &v["message"];
            // um erro dentro de `tenta!` aponta para a macro; o que interessa é quem chamou
            let mut s = m["spans"].as_array()?.iter().find(|s| s["is_primary"] == true)?;
            while !s["expansion"]["span"].is_null() {
                s = &s["expansion"]["span"];
            }
            Some((s["file_name"].as_str()?.replace('\\', "/"), s["line_start"].as_u64()? as usize, m["message"].as_str()?.to_string()))
        })
        .collect()
}

/// Grava os arquivos em `pasta`, sem mexer no resto dela.
pub fn grava(pasta: &Path, arqs: &BTreeMap<String, String>) -> R<()> {
    for (n, t) in arqs {
        let a = pasta.join(n);
        std::fs::create_dir_all(a.parent().unwrap_or(pasta)).and_then(|_| std::fs::write(&a, t)).map_err(|e| format!("Não consegui gravar {n}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod testes;
