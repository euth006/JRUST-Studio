//! Plugins: o JRUST lê a pasta, roda e aplica o que o plugin responde. Não há lista de permissões.
//! Cada plugin é um programa: recebe um evento em JSON pela entrada e responde uma ação em JSON por linha.

use crate::github::{fora, R};
use crate::projeto::{acha, dentro, grava_inteiro, sem_janela, Raiz};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;
use tauri::{State, WebviewWindow};

#[derive(Deserialize)]
struct Manifesto {
    nome: String,
    linguagem: String,
    #[serde(default)]
    descricao: String,
    #[serde(default)]
    partes: Vec<String>,
    /// Troca o comando padrão da linguagem. É assim que qualquer programa vira plugin.
    #[serde(default)]
    comando: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct Estado {
    #[serde(default)]
    ligados: BTreeSet<String>,
    #[serde(default)]
    parados: bool,
}

#[derive(Clone)]
pub struct Plugins {
    raiz: Raiz,
    config: PathBuf,
    trava: Arc<Mutex<()>>,
    rodando: Arc<Mutex<HashMap<String, Vec<u32>>>>,
    sem: bool,
}

/// Plugins que vêm com o JRUST: pasta de cada um e os arquivos dela. Só vão para o disco quando a pessoa instala.
const PRONTOS: [(&str, [(&str, &str); 3]); 2] = [
    ("REA", [
        ("plugin.json", include_str!("../plugins/rea/plugin.json")),
        ("main.js", include_str!("../plugins/rea/main.js")),
        ("pacote.js", include_str!("../plugins/comum/pacote.js")),
    ]),
    ("jar-to-rust", [
        ("plugin.json", include_str!("../plugins/jar-to-rust/plugin.json")),
        ("main.js", include_str!("../plugins/jar-to-rust/main.js")),
        ("pacote.js", include_str!("../plugins/comum/pacote.js")),
    ]),
];

/// Programa e argumentos de cada linguagem.
fn comando(l: &str) -> Option<(&'static str, &'static [&'static str])> {
    Some(match l {
        "Python" => ("python", &["-X", "utf8", "main.py"]),
        "JavaScript" => ("node", &["main.js"]),
        "TypeScript" => ("node", &["main.ts"]),
        "Rust" => ("cargo", &["run", "--release", "--quiet"]),
        "Java" => ("java", &["-Dstdout.encoding=UTF-8", "-Dfile.encoding=UTF-8", "Main.java"]),
        "Kotlin" => ("kotlinc", &["-script", "main.kts"]),
        "Lua" => ("lua", &["main.lua"]),
        "C#" => ("dotnet", &["run", "main.cs"]),
        "WebAssembly" => ("wasmtime", &["main.wat"]),
        _ => return None,
    })
}

fn versao(p: &Path, mx: &mut u128, n: &mut usize) {
    for i in fs::read_dir(p).into_iter().flatten().flatten() {
        let nome = i.file_name().to_string_lossy().into_owned();
        let Ok(m) = i.metadata() else { continue };
        if m.is_dir() {
            if !nome.starts_with('.') && !["target", "node_modules", "__pycache__", "bin", "obj", "dados"].contains(&nome.as_str()) {
                versao(&i.path(), mx, n);
            }
        } else if nome != "Cargo.lock" {
            *n += 1;
            *mx = (*mx).max(m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis()));
        }
    }
}

impl Plugins {
    pub fn novo(raiz: Raiz, config: PathBuf) -> Self {
        let sem = std::env::args().any(|a| a == "--sem-plugins");
        Self { raiz, config, trava: Default::default(), rodando: Default::default(), sem }
    }

    fn pasta(&self) -> PathBuf {
        self.raiz.0.join("Plugins")
    }

    fn um(&self, id: &str) -> R<(PathBuf, Manifesto)> {
        let p = dentro(&self.pasta(), id)?;
        if id.contains(['/', '\\']) {
            return Err("Plugin inválido".into());
        }
        let b = fs::read(p.join("plugin.json")).map_err(|_| "Falta o plugin.json")?;
        let m = serde_json::from_slice(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&b)).map_err(|e| format!("Erro no plugin.json: {e}"))?;
        Ok((p, m))
    }

    fn estado(&self) -> Estado {
        fs::read(self.config.join("plugins.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    fn muda(&self, f: impl FnOnce(&mut Estado)) -> R<()> {
        let _t = self.trava.lock().unwrap_or_else(|e| e.into_inner());
        let mut e = self.estado();
        f(&mut e);
        grava_inteiro(&self.config.join("plugins.json"), &serde_json::to_vec(&e).map_err(|e| e.to_string())?)
    }

    fn lista(&self) -> Value {
        let e = self.estado();
        let mut l = vec![];
        for i in fs::read_dir(self.pasta()).into_iter().flatten().flatten().filter(|i| i.path().is_dir()) {
            let id = i.file_name().to_string_lossy().into_owned();
            if id.starts_with('.') {
                continue;
            }
            let (mut mx, mut n) = (0, 0);
            versao(&i.path(), &mut mx, &mut n);
            let comum = json!({ "id": id, "on": e.ligados.contains(&id), "v": format!("{mx}-{n}"), "pasta": i.path().to_string_lossy() });
            let mut v = match self.um(&id) {
                Ok((p, m)) => json!({ "n": m.nome, "l": m.linguagem, "d": m.descricao, "pt": m.partes, "falta": prepara(&p, &m).err() }),
                Err(x) => json!({ "n": id, "l": "", "d": "", "pt": [], "falta": x }),
            };
            v.as_object_mut().unwrap().extend(comum.as_object().unwrap().clone());
            l.push(v);
        }
        json!({ "plugins": l, "parados": e.parados || self.sem, "pasta": self.pasta().to_string_lossy() })
    }

    /// Roda o plugin até ele terminar. Sem limite de tempo: quem decide parar é a pessoa.
    fn roda(&self, id: &str, evento: &Value, projeto: Option<&str>) -> R<(Vec<Value>, String)> {
        let e = self.estado();
        if e.parados || self.sem || !e.ligados.contains(id) {
            return Err("Este plugin está desligado".into());
        }
        let (p, m) = self.um(id)?;
        let mut c = prepara(&p, &m)?;
        let txt = |k: &str| evento[k].as_str().unwrap_or("").to_string();
        sem_janela(&mut c)
            .current_dir(&p)
            .env("PYTHONIOENCODING", "utf-8")
            .env("JRUST_EVENTO", txt("evento"))
            .env("JRUST_ARQUIVO", txt("arquivo"))
            .env("JRUST_PASTA", &self.raiz.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(pr) = projeto.and_then(|x| self.raiz.projeto(x).ok()) {
            c.env("JRUST_PROJETO", pr);
        }
        let mut f = c.spawn().map_err(|e| format!("Não consegui iniciar o plugin: {e}"))?;
        let pid = f.id();
        self.rodando.lock().unwrap_or_else(|e| e.into_inner()).entry(id.into()).or_default().push(pid);
        let linha = format!("{evento}\n");
        let (mut ent, mut err) = (f.stdin.take().unwrap(), f.stderr.take().unwrap());
        // três caminhos ao mesmo tempo: se um enche, os outros não travam
        std::thread::spawn(move || ent.write_all(linha.as_bytes()));
        let erros = std::thread::spawn(move || {
            let mut b = vec![];
            let _ = err.read_to_end(&mut b);
            b
        });
        let mut b = vec![];
        let _ = f.stdout.take().unwrap().read_to_end(&mut b);
        let fim = f.wait();
        {
            let mut r = self.rodando.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(l) = r.get_mut(id) {
                l.retain(|x| *x != pid);
            }
        }
        let (mut acoes, mut reg) = (vec![], String::new());
        for l in String::from_utf8_lossy(&b).lines().map(|l| l.trim().trim_start_matches('\u{feff}')).filter(|l| !l.is_empty()) {
            match serde_json::from_str::<Value>(l) {
                Ok(v) if v.is_object() => acoes.push(v),
                Ok(Value::Array(a)) => acoes.extend(a),
                _ => reg += &format!("{l}\n"),
            }
        }
        reg += &String::from_utf8_lossy(&erros.join().unwrap_or_default());
        if !fim.is_ok_and(|s| s.success()) {
            reg += "\nO plugin terminou com erro.";
        }
        let corta = reg.char_indices().rev().nth(8000).map_or(0, |(i, _)| i);
        Ok((acoes, reg[corta..].trim().to_string()))
    }

    pub fn para_todos(&self) {
        let ids: Vec<String> = self.rodando.lock().unwrap_or_else(|e| e.into_inner()).keys().cloned().collect();
        ids.iter().for_each(|i| para(self, i));
    }

    fn cria(&self, nome: &str, arquivos: &HashMap<String, String>) -> R<String> {
        let b = crate::projeto::nome_limpo(nome);
        let id = (1..).map(|n| if n == 1 { b.clone() } else { format!("{b} {n}") }).find(|n| !self.pasta().join(n).exists()).unwrap_or_default();
        let p = self.pasta().join(&id);
        // um plugin antigo com o mesmo nome pode ter ficado ligado
        self.muda(|e| { e.ligados.remove(&id); })?;
        for (c, t) in arquivos {
            grava_inteiro(&dentro(&p, c)?, t.as_bytes())?;
        }
        Ok(id)
    }

    /// Os que vêm com o JRUST: "novo", "igual" ao desta versão ou "mudado" (de outra versão, ou editado pela pessoa).
    fn prontos(&self) -> Vec<Value> {
        PRONTOS.iter().filter_map(|(id, arq)| {
            let m: Manifesto = serde_json::from_str(arq[0].1).ok()?;
            let p = self.pasta().join(id);
            let igual = arq.iter().all(|(n, t)| fs::read(p.join(n)).is_ok_and(|b| b == t.as_bytes()));
            let estado = if !p.exists() { "novo" } else if igual { "igual" } else { "mudado" };
            Some(json!({ "id": id, "n": m.nome, "l": m.linguagem, "d": m.descricao, "pt": m.partes, "estado": estado }))
        }).collect()
    }

    /// Grava um plugin pronto. Um novo entra desligado; repor troca só os arquivos do JRUST e guarda a pasta "dados".
    fn instala_pronto(&self, id: &str) -> R<String> {
        let (id, arq) = PRONTOS.iter().find(|p| p.0 == id).ok_or("Este plugin não vem com o JRUST")?;
        let p = self.pasta().join(id);
        if !p.exists() {
            self.muda(|e| { e.ligados.remove(*id); })?;
        } else {
            // sem o plugin.json não dá para saber de quem é a pasta: nada nela é trocado
            let (_, m) = self.um(id).map_err(|e| format!("{e}, na pasta {id}. Corrija esse arquivo ou renomeie a pasta e tente de novo"))?;
            if m.nome != *id {
                return Err(format!("Já existe outro plugin na pasta {id}"));
            }
            // o programa que o plugin baixou também volta ao original: ele é baixado de novo quando a pessoa pedir
            let dados = p.join("dados");
            for i in fs::read_dir(&dados).into_iter().flatten().flatten() {
                let n = i.file_name().to_string_lossy().into_owned();
                if n.starts_with("rea-") || n == "baixando" {
                    fs::remove_dir_all(i.path()).map_err(|_| "Pare o plugin e tente de novo: há arquivos dele em uso")?;
                }
            }
        }
        for (n, t) in arq {
            grava_inteiro(&dentro(&p, n)?, t.as_bytes())?;
        }
        Ok(id.to_string())
    }
}

#[tauri::command]
pub async fn pl_prontos(pl: State<'_, Plugins>) -> R<Vec<Value>> {
    let p = pl.inner().clone();
    fora(move || Ok(p.prontos())).await
}

#[tauri::command]
pub async fn pl_pronto(id: String, pl: State<'_, Plugins>) -> R<String> {
    let p = pl.inner().clone();
    fora(move || p.instala_pronto(&id)).await
}

/// Copia uma pasta de plugin para a do JRUST. Ela entra desligada.
#[tauri::command]
pub async fn pl_instala(caminho: String, pl: State<'_, Plugins>) -> R<String> {
    let p = pl.inner().clone();
    fora(move || {
        let de = PathBuf::from(&caminho);
        if !de.join("plugin.json").is_file() {
            return Err("Falta o plugin.json".into());
        }
        let b = crate::projeto::nome_limpo(&de.file_name().unwrap_or_default().to_string_lossy());
        if p.pasta().join(&b).exists() {
            return Err(format!("Já existe um plugin na pasta {b}"));
        }
        let mut l = vec![];
        crate::projeto::anda(&de, &de, &mut l)?;
        let parte = p.pasta().join(format!(".{b}.parte"));
        let _ = fs::remove_dir_all(&parte);
        for (n, c) in l {
            let d = dentro(&parte, &n)?;
            fs::create_dir_all(d.parent().unwrap_or(&parte)).map_err(|e| e.to_string())?;
            fs::copy(c, d).map_err(|e| e.to_string())?;
        }
        p.muda(|e| { e.ligados.remove(&b); })?;
        fs::rename(&parte, p.pasta().join(&b)).map_err(|_| "Não consegui copiar o plugin")?;
        Ok(b)
    })
    .await
}

fn prepara(p: &Path, m: &Manifesto) -> R<Command> {
    let (prog, args): (String, Vec<String>) = match m.comando.split_first() {
        Some((a, r)) => (a.clone(), r.to_vec()),
        None => {
            let (a, r) = comando(&m.linguagem).ok_or("Diga em \"comando\", no plugin.json, como abrir este plugin")?;
            (a.into(), r.iter().map(|s| s.to_string()).collect())
        }
    };
    let da_pasta = p.join(&prog);
    let exe = if da_pasta.is_file() {
        da_pasta
    } else {
        let sem = prog.strip_suffix(".exe").unwrap_or(&prog);
        acha(sem).ok_or_else(|| format!("Falta instalar {} ({sem}) neste PC para abrir este plugin", m.linguagem))?
    };
    let mut c = Command::new(exe);
    c.args(args);
    Ok(c)
}

#[tauri::command]
pub async fn pl_lista(pl: State<'_, Plugins>) -> R<Value> {
    let p = pl.inner().clone();
    fora(move || Ok(p.lista())).await
}

#[tauri::command]
pub async fn pl_liga(id: String, on: bool, pl: State<'_, Plugins>) -> R<()> {
    let p = pl.inner().clone();
    fora(move || {
        p.muda(|e| {
            if on { e.ligados.insert(id.clone()); } else { e.ligados.remove(&id); }
        })?;
        if !on { para(&p, &id); }
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn pl_parados(on: bool, pl: State<'_, Plugins>) -> R<()> {
    let p = pl.inner().clone();
    fora(move || {
        p.muda(|e| e.parados = on)?;
        if on {
            p.para_todos();
        }
        Ok(())
    })
    .await
}

fn para(p: &Plugins, id: &str) {
    let r = p.rodando.lock().unwrap_or_else(|e| e.into_inner());
    for pid in r.get(id).into_iter().flatten() {
        let _ = sem_janela(Command::new("taskkill").args(["/T", "/F", "/PID", &pid.to_string()])).output();
    }
}

#[tauri::command]
pub async fn pl_para(id: String, pl: State<'_, Plugins>) -> R<()> {
    let p = pl.inner().clone();
    fora(move || { para(&p, &id); Ok(()) }).await
}

#[tauri::command]
pub async fn pl_cria(nome: String, arquivos: HashMap<String, String>, pl: State<'_, Plugins>) -> R<String> {
    let p = pl.inner().clone();
    fora(move || p.cria(&nome, &arquivos)).await
}

/// Ações "js" rodam na própria janela, com o mesmo alcance da interface do studio.
#[tauri::command]
pub async fn pl_roda(id: String, evento: Value, projeto: Option<String>, janela: WebviewWindow, pl: State<'_, Plugins>) -> R<Value> {
    let p = pl.inner().clone();
    fora(move || {
        let (acoes, reg) = p.roda(&id, &evento, projeto.as_deref())?;
        let mut resto = vec![];
        for a in acoes {
            if a["tipo"] != "js" {
                resto.push(a);
                continue;
            }
            let c = match a["arquivo"].as_str() {
                Some(f) => fs::read_to_string(p.um(&id)?.0.join(f)).map_err(|_| format!("O plugin pediu {f}, que não existe na pasta dele"))?,
                None => a["codigo"].as_str().unwrap_or("").to_string(),
            };
            janela.eval(c).map_err(|e| e.to_string())?;
        }
        Ok(json!({ "acoes": resto, "registro": reg }))
    })
    .await
}

#[tauri::command]
pub async fn pl_abre_em(id: String, com: String, pl: State<'_, Plugins>) -> R<()> {
    let p = pl.inner().clone();
    fora(move || {
        let c = dentro(&p.pasta(), &id)?;
        if com == "code" { crate::projeto::no_vscode(&c, None) } else { tauri_plugin_opener::reveal_item_in_dir(c).map_err(|_| "Não consegui abrir a pasta".into()) }
    })
    .await
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn prontos_entram_desligados_e_repor_guarda_os_dados() {
        let b = std::env::temp_dir().join(format!("jrust-pr-{}", std::process::id()));
        let _ = fs::remove_dir_all(&b);
        let p = Plugins::novo(Raiz(b.join("raiz")), b.join("config"));
        let estado = |id: &str| p.prontos().iter().find(|x| x["id"] == id).unwrap()["estado"].as_str().unwrap().to_string();
        assert_eq!(p.prontos().len(), 2);
        for (id, _) in PRONTOS {
            assert_eq!(estado(id), "novo");
            assert_eq!(p.instala_pronto(id).unwrap(), id);
            assert_eq!(estado(id), "igual");
            assert_eq!(p.um(id).unwrap().1.nome, id);
            assert!(p.roda(id, &json!({}), None).is_err(), "{id} entrou ligado");
        }
        let rea = p.pasta().join("REA");
        fs::create_dir_all(rea.join("dados/rea-7.2.0")).unwrap();
        fs::write(rea.join("dados/x"), "guardado").unwrap();
        fs::write(rea.join("main.js"), "// mudei").unwrap();
        p.muda(|e| { e.ligados.insert("REA".into()); }).unwrap();
        assert_eq!(estado("REA"), "mudado");
        p.instala_pronto("REA").unwrap();
        assert_eq!(estado("REA"), "igual");
        assert_eq!(fs::read_to_string(rea.join("dados/x")).unwrap(), "guardado");
        assert!(p.estado().ligados.contains("REA"));
        assert!(!rea.join("dados/rea-7.2.0").exists());
        fs::write(rea.join("plugin.json"), "{").unwrap();
        fs::write(rea.join("main.js"), "// de alguém").unwrap();
        assert!(p.instala_pronto("REA").unwrap_err().contains("plugin.json"));
        assert_eq!(fs::read_to_string(rea.join("main.js")).unwrap(), "// de alguém");
        fs::write(rea.join("plugin.json"), r#"{"nome":"De outra pessoa","linguagem":"Python"}"#).unwrap();
        assert!(p.instala_pronto("REA").is_err());
        assert!(p.instala_pronto("../fora").is_err());
        let _ = fs::remove_dir_all(&b);
    }

    /// Roda de verdade o modelo de cada linguagem que a tela oferece.
    /// `modelos.json` sai da própria interface.
    #[test]
    #[ignore = "usa as linguagens instaladas neste PC"]
    fn modelos_rodam() {
        let m: HashMap<String, HashMap<String, String>> = serde_json::from_slice(&fs::read(std::env::var("JRUST_MODELOS").unwrap()).unwrap()).unwrap();
        let b = std::env::temp_dir().join(format!("jrust-pl-{}", std::process::id()));
        let _ = fs::remove_dir_all(&b);
        let p = Plugins::novo(Raiz(b.join("raiz")), b.join("config"));
        std::thread::scope(|s| {
            for (l, arq) in &m {
                let p = &p;
                s.spawn(move || {
                    let id = p.cria(&l.replace('#', "S"), arq).unwrap();
                    let ev = json!({ "evento": "abrir", "texto": "ação \"certa\"" });
                    assert!(p.roda(&id, &ev, None).is_err(), "{l} rodou desligado");
                    p.muda(|e| { e.ligados.insert(id.clone()); }).unwrap();
                    match p.roda(&id, &ev, None) {
                        Ok((a, reg)) => {
                            assert!(a.iter().any(|a| a["tipo"] == "aviso" && a["texto"].as_str().unwrap().contains("Olá")), "{l}: {a:?} {reg}");
                            println!("rodou: {l}");
                        }
                        Err(e) => { assert!(e.starts_with("Falta instalar"), "{l}: {e}"); println!("sem teste: {l}: {e}"); }
                    }
                });
            }
        });
        p.muda(|e| e.parados = true).unwrap();
        assert!(p.roda("Python", &json!({}), None).is_err());
        let _ = fs::remove_dir_all(&b);
    }
}
