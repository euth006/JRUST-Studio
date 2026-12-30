//! Abre o Minecraft que já está instalado neste PC, em uma pasta só do JRUST.
//! Nada é baixado, a pasta .minecraft só é lida e nenhuma conta é usada: o teste roda com o nome Dev.

use crate::github::{fora, R};
use crate::projeto::{do_java, nome_limpo, sem_janela, Raiz};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::State;

#[derive(Default, Clone)]
pub struct Jogos(Arc<Mutex<HashMap<String, Child>>>);

fn dot_minecraft() -> R<PathBuf> {
    Ok(PathBuf::from(std::env::var_os("APPDATA").ok_or("Não achei a pasta AppData")?).join(".minecraft"))
}

/// Junta a versão com aquela de que ela herda. O que é da filha vem primeiro.
fn versao(mc: &Path, id: &str) -> R<(Value, String)> {
    let le = |id: &str| -> R<Value> {
        let t = fs::read(mc.join("versions").join(id).join(format!("{id}.json"))).map_err(|_| format!("Falta a versão {id} do Minecraft neste PC"))?;
        serde_json::from_slice(&t).map_err(|_| format!("O arquivo da versão {id} está com erro"))
    };
    let (mut v, mut raiz) = (le(id)?, id.to_string());
    for _ in 0..4 {
        let Some(pai) = v["inheritsFrom"].as_str().map(String::from) else { break };
        let p = le(&pai)?;
        v["inheritsFrom"] = Value::Null;
        for k in ["libraries"] {
            let mut l = v[k].as_array().cloned().unwrap_or_default();
            l.extend(p[k].as_array().cloned().unwrap_or_default());
            v[k] = l.into();
        }
        for k in ["jvm", "game", "default-user-jvm"] {
            let mut l = p["arguments"][k].as_array().cloned().unwrap_or_default();
            l.extend(v["arguments"][k].as_array().cloned().unwrap_or_default());
            if !l.is_empty() {
                v["arguments"][k] = l.into();
            }
        }
        for (k, x) in p.as_object().into_iter().flatten() {
            if v[k.as_str()].is_null() {
                v[k.as_str()] = x.clone();
            }
        }
        raiz = pai;
    }
    Ok((v, raiz))
}

fn loader(v: &Value) -> &'static str {
    let tem = |x: &str| v["libraries"].as_array().is_some_and(|l| l.iter().any(|b| b["name"].as_str().is_some_and(|n| n.starts_with(x))));
    if tem("org.quiltmc:quilt-loader") {
        "Quilt"
    } else if tem("net.fabricmc:fabric-loader") {
        "Fabric"
    } else if tem("net.neoforged") {
        "NeoForge"
    } else if tem("net.minecraftforge") {
        "Forge"
    } else {
        "Sem loader"
    }
}

/// Regras do launcher oficial, só para Windows de 64 bits e sem recursos extras.
fn vale(r: &Value) -> bool {
    let Some(l) = r.as_array() else { return true };
    let mut ok = false;
    for x in l {
        let os = &x["os"];
        let serve = os["name"].as_str().is_none_or(|n| n == "windows") && os["arch"].as_str().is_none_or(|a| a == "x86_64" || a == "x64") && x["features"].as_object().is_none_or(|f| f.values().all(|v| v == false)) && os["versionRange"]["max"].is_null();
        if serve {
            ok = x["action"] == "allow";
        }
    }
    ok
}

fn textos(v: &Value) -> Vec<String> {
    let mut sai = vec![];
    for a in v.as_array().into_iter().flatten() {
        if let Some(t) = a.as_str() {
            sai.push(t.into());
        } else if vale(&a["rules"]) {
            match &a["value"] {
                Value::String(t) => sai.push(t.clone()),
                Value::Array(l) => sai.extend(l.iter().filter_map(Value::as_str).map(String::from)),
                _ => {}
            }
        }
    }
    sai
}

/// grupo:nome:versao[:tipo][@ext] vira o caminho dentro de libraries.
fn caminho(nome: &str) -> Option<String> {
    let (n, ext) = nome.split_once('@').unwrap_or((nome, "jar"));
    let p: Vec<_> = n.split(':').collect();
    let [g, a, v, resto @ ..] = p.as_slice() else { return None };
    let c = resto.first().map(|c| format!("-{c}")).unwrap_or_default();
    Some(format!("{}/{a}/{v}/{a}-{v}{c}.{ext}", g.replace('.', "/")))
}

/// Bibliotecas do Windows que existem, as que faltam e os pacotes com DLL das versões antigas.
fn bibliotecas(mc: &Path, v: &Value) -> (Vec<PathBuf>, Vec<String>, Vec<PathBuf>) {
    let (mut ha, mut falta, mut dll, mut vistas) = (vec![], vec![], vec![], HashSet::new());
    let base = mc.join("libraries");
    for l in v["libraries"].as_array().into_iter().flatten().filter(|l| vale(&l["rules"])) {
        let nome = l["name"].as_str().unwrap_or_default();
        let p: Vec<_> = nome.split(':').collect();
        let tipo = p.get(3).copied().unwrap_or_default();
        if tipo.starts_with("natives-") && tipo != "natives-windows" {
            continue;
        }
        if let Some(c) = l["natives"]["windows"].as_str() {
            if let Some(c) = l["downloads"]["classifiers"][c.replace("${arch}", "64")]["path"].as_str() {
                dll.push(base.join(c));
            }
            if l["downloads"]["artifact"].is_null() {
                continue;
            }
        }
        if !vistas.insert(format!("{}:{}:{tipo}", p[0], p.get(1).unwrap_or(&""))) {
            continue;
        }
        let Some(c) = l["downloads"]["artifact"]["path"].as_str().map(String::from).or_else(|| caminho(nome)) else { continue };
        let c = base.join(c);
        if c.is_file() { ha.push(c) } else { falta.push(nome.to_string()) }
    }
    (ha, falta, dll)
}

fn java(v: &Value) -> R<PathBuf> {
    let comp = v["javaVersion"]["component"].as_str().unwrap_or("jre-legacy");
    let quer = v["javaVersion"]["majorVersion"].as_u64().unwrap_or(8);
    let dentro = format!(r"runtime\{comp}\windows-x64\{comp}\bin\java.exe");
    let bases = [("LOCALAPPDATA", r"Packages\Microsoft.4297127D64EC6_8wekyb3d8bbwe\LocalCache\Local"), ("APPDATA", ".minecraft"), ("ProgramFiles(x86)", "Minecraft Launcher")];
    if let Some(j) = bases.iter().filter_map(|(e, p)| Some(PathBuf::from(std::env::var_os(e)?).join(p).join(&dentro))).find(|p| p.is_file()) {
        return Ok(j);
    }
    let serve = |p: &PathBuf| {
        let s = sem_janela(Command::new(p).arg("-version")).output().ok()?;
        let t = String::from_utf8_lossy(&s.stderr).into_owned();
        let n = t.split('"').nth(1)?.trim_start_matches("1.").split(['.', '-', '_']).next()?.parse::<u64>().ok()?;
        (n == quer || (quer > 8 && n > quer)).then_some(())
    };
    do_java("java").filter(|p| serve(p).is_some()).ok_or_else(|| format!("Falta o Java {quer} neste PC. O Minecraft Launcher instala ao abrir esta versão uma vez"))
}

/// O .jar do jogo fica na pasta da versão ou na daquela de que ela herda.
fn cliente(mc: &Path, id: &str, raiz: &str) -> Option<PathBuf> {
    [id, raiz].iter().map(|x| mc.join("versions").join(x).join(format!("{x}.jar"))).find(|p| fs::metadata(p).is_ok_and(|m| m.len() > 0))
}

fn instaladas(mc: &Path) -> Vec<Value> {
    let mut l: Vec<_> = fs::read_dir(mc.join("versions")).into_iter().flatten().flatten().filter_map(|p| {
        let id = p.file_name().to_str()?.to_string();
        let (v, raiz) = versao(mc, &id).ok()?;
        let falta = bibliotecas(mc, &v).1.len() + usize::from(cliente(mc, &id, &raiz).is_none()) + usize::from(!mc.join(format!("assets/indexes/{}.json", v["assetIndex"]["id"].as_str().unwrap_or("?"))).is_file());
        let ld = loader(&v);
        Some((falta == 0, id.to_lowercase().starts_with(&ld.to_lowercase()), v["releaseTime"].as_str().unwrap_or_default().to_string(), json!({ "id": id, "loader": ld, "mc": raiz, "falta": falta })))
    }).collect();
    l.sort_by(|a, b| (b.0, b.1, &b.2).cmp(&(a.0, a.1, &a.2)));
    l.into_iter().map(|x| x.3).collect()
}

/// Comando completo, na ordem que o launcher oficial usa.
fn comando(mc: &Path, id: &str, pasta: &Path, ram: u32) -> R<Command> {
    let (v, raiz) = versao(mc, id)?;
    let (mut cp, falta, dll) = bibliotecas(mc, &v);
    let abra = "Abra esta versão uma vez no Minecraft Launcher para completar";
    if !falta.is_empty() {
        return Err(format!("Faltam {} arquivos de {id}. {abra}", falta.len()));
    }
    cp.push(cliente(mc, id, &raiz).ok_or_else(|| format!("Falta o jogo da versão {raiz}. {abra}"))?);
    let nat = pasta.join("natives");
    fs::create_dir_all(&nat).map_err(|_| "Não consegui criar a pasta da instância")?;
    for d in dll {
        let mut z = zip::ZipArchive::new(File::open(&d).map_err(|_| format!("Faltam arquivos de {id}. {abra}"))?).map_err(|_| "Um arquivo do jogo está com erro")?;
        for i in 0..z.len() {
            let mut a = z.by_index(i).map_err(|_| "Um arquivo do jogo está com erro")?;
            let Some(n) = a.enclosed_name().and_then(|n| n.file_name().map(|n| nat.join(n))) else { continue };
            if n.extension().is_some_and(|e| e == "dll") && !n.exists() {
                let mut b = vec![];
                a.read_to_end(&mut b).map_err(|_| "Um arquivo do jogo está com erro")?;
                fs::write(n, b).map_err(|_| "Não consegui preparar o jogo")?;
            }
        }
    }
    let s = |p: &Path| p.to_string_lossy().into_owned();
    let junto = cp.iter().map(|p| s(p)).collect::<Vec<_>>().join(";");
    let troca = [
        ("auth_player_name", "Dev".into()), ("version_name", id.into()), ("game_directory", s(pasta)), ("assets_root", s(&mc.join("assets"))), ("game_assets", s(&mc.join("assets"))),
        ("assets_index_name", v["assetIndex"]["id"].as_str().unwrap_or_default().into()), ("auth_uuid", "380df991f603344ca090369bad2a924a".into()), ("auth_access_token", "0".into()), ("auth_session", "0".into()),
        ("clientid", String::new()), ("auth_xuid", String::new()), ("user_type", "legacy".into()), ("user_properties", "{}".into()), ("version_type", "JRUST Studio".into()),
        ("natives_directory", s(&nat)), ("launcher_name", "JRUST".into()), ("launcher_version", env!("CARGO_PKG_VERSION").into()), ("classpath", junto), ("classpath_separator", ";".into()), ("library_directory", s(&mc.join("libraries"))),
    ];
    let poe = |a: String| troca.iter().fold(a, |a, (k, x)| if a.contains("${") { a.replace(&format!("${{{k}}}"), x) } else { a });
    let mut jvm = textos(&v["arguments"]["default-user-jvm"]);
    jvm.retain(|a| !a.starts_with("-Xm") && a != "-XX:+AlwaysPreTouch");
    jvm.push(format!("-Xmx{}G", ram.clamp(1, 32)));
    let base = textos(&v["arguments"]["jvm"]);
    jvm.extend(if base.is_empty() { ["-Djava.library.path=${natives_directory}", "-cp", "${classpath}"].map(String::from).to_vec() } else { base });
    let jogo = match v["minecraftArguments"].as_str() {
        Some(a) => a.split_whitespace().map(String::from).collect(),
        None => textos(&v["arguments"]["game"]),
    };
    let mut c = Command::new(java(&v)?);
    c.args(jvm.into_iter().map(poe)).arg(v["mainClass"].as_str().ok_or("Esta versão não diz como abrir")?).args(jogo.into_iter().map(poe)).current_dir(pasta);
    Ok(c)
}

fn pasta_de(r: &Raiz, nome: &str) -> PathBuf {
    r.0.join("Instancias").join(nome_limpo(nome.trim()))
}

fn abre(r: &Raiz, j: &Jogos, nome: &str, loader: &str, v: &str, ram: u32, projeto: Option<&str>) -> R<Value> {
    let mc = dot_minecraft()?;
    let mut g = j.0.lock().map_err(|_| "Algo falhou dentro do programa")?;
    let chave = nome_limpo(nome.trim());
    if g.get_mut(&chave).is_some_and(|c| matches!(c.try_wait(), Ok(None))) {
        return Err("Esta instância já está aberta".into());
    }
    let id = instaladas(&mc).into_iter().find(|x| x["loader"] == loader && x["mc"] == v).and_then(|x| x["id"].as_str().map(String::from));
    let id = id.ok_or_else(|| format!("{} {v} não está instalado neste PC", if loader == "Sem loader" { "Minecraft" } else { loader }))?;
    let pasta = pasta_de(r, nome);
    fs::create_dir_all(pasta.join("mods")).map_err(|_| "Não consegui criar a pasta da instância")?;
    // só o pacote que o próprio JRUST pôs ali é trocado; os outros mods ficam como estão
    let meu = pasta.join("mods").join("jrust-em-teste.jar");
    let pronto = projeto.map(|p| r.pacote_de_teste(p, &pasta, loader)).transpose()?;
    if meu.exists() {
        fs::remove_file(&meu).map_err(|_| "O mod do teste anterior está em uso. Feche o jogo e tente de novo")?;
    }
    if let Some(p) = &pronto {
        fs::rename(p, &meu).map_err(|_| "Não consegui copiar o mod para a instância")?;
    }
    let mut c = comando(&mc, &id, &pasta, ram)?;
    let reg = File::create(pasta.join("jrust-registro.log")).map_err(|_| "Não consegui criar o registro do jogo")?;
    c.stdin(Stdio::null()).stderr(reg.try_clone().map_err(|_| "Não consegui criar o registro do jogo")?).stdout(reg);
    let f = sem_janela(&mut c).spawn().map_err(|_| "O Windows não deixou abrir o Java do jogo")?;
    let pid = f.id();
    g.insert(chave, f);
    Ok(json!({ "pid": pid, "versao": id, "mod": pronto.is_some(), "pasta": pasta.to_string_lossy() }))
}

/// Partes novas do registro e se o jogo continua aberto.
fn ve(r: &Raiz, j: &Jogos, nome: &str, de: u64) -> R<Value> {
    let fim = match j.0.lock().map_err(|_| "Algo falhou dentro do programa")?.get_mut(&nome_limpo(nome.trim())).map(Child::try_wait) {
        Some(Ok(None)) => None,
        Some(Ok(Some(s))) => Some(s.code().unwrap_or(-1)),
        _ => Some(-1),
    };
    let mut b = vec![];
    if let Ok(mut f) = File::open(pasta_de(r, nome).join("jrust-registro.log")) {
        if f.seek(SeekFrom::Start(de)).is_ok() {
            let _ = f.take(256 << 10).read_to_end(&mut b);
        }
    }
    // só linhas inteiras, a não ser que o jogo já tenha fechado
    let n = if fim.is_some() { b.len() } else { b.iter().rposition(|x| *x == b'\n').map_or(0, |i| i + 1) };
    let linhas: Vec<_> = String::from_utf8_lossy(&b[..n]).lines().filter(|l| !l.trim().is_empty()).map(String::from).collect();
    Ok(json!({ "aberto": fim.is_none(), "codigo": fim, "linhas": linhas, "de": de + n as u64 }))
}

#[tauri::command]
pub async fn jg_versoes() -> R<Vec<Value>> {
    fora(|| Ok(instaladas(&dot_minecraft()?))).await
}

#[tauri::command]
pub async fn jg_abre(nome: String, loader: String, versao: String, ram: u32, projeto: Option<String>, raiz: State<'_, Raiz>, jogos: State<'_, Jogos>) -> R<Value> {
    let (r, j) = (raiz.inner().clone(), jogos.inner().clone());
    fora(move || abre(&r, &j, &nome, &loader, &versao, ram, projeto.as_deref())).await
}

#[tauri::command]
pub async fn jg_ve(nome: String, de: u64, raiz: State<'_, Raiz>, jogos: State<'_, Jogos>) -> R<Value> {
    let (r, j) = (raiz.inner().clone(), jogos.inner().clone());
    fora(move || ve(&r, &j, &nome, de)).await
}

/// Pede para a janela fechar, como no X; com força só se a pessoa pedir de novo.
#[tauri::command]
pub async fn jg_para(nome: String, forca: bool, jogos: State<'_, Jogos>) -> R<()> {
    let j = jogos.inner().clone();
    fora(move || {
        let mut g = j.0.lock().map_err(|_| "Algo falhou dentro do programa")?;
        let Some(f) = g.get_mut(&nome_limpo(nome.trim())) else { return Ok(()) };
        if !matches!(f.try_wait(), Ok(None)) {
            return Ok(());
        }
        if forca {
            return f.kill().map_err(|_| "Não consegui fechar o jogo".into());
        }
        sem_janela(Command::new("taskkill").args(["/PID", &f.id().to_string()])).output().map(|_| ()).map_err(|_| "Não consegui fechar o jogo".into())
    })
    .await
}

#[tauri::command]
pub async fn jg_pasta(nome: String, raiz: State<'_, Raiz>) -> R<()> {
    let p = pasta_de(raiz.inner(), &nome).join("mods");
    fora(move || {
        fs::create_dir_all(&p).map_err(|_| "Não consegui criar a pasta da instância")?;
        tauri_plugin_opener::open_path(&p, None::<&str>).map_err(|_| "Não consegui abrir a pasta".into())
    })
    .await
}

const LOJA: &str = r"Packages\Microsoft.4297127D64EC6_8wekyb3d8bbwe";

/// O programa do launcher, se ele está neste PC.
fn launcher(qual: &str) -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    let p = base.join(match qual {
        "horizon" => r"Programs\Horizon Launcher",
        "modrinth" => "Modrinth App",
        "curse" => r"Programs\CurseForge Windows",
        "oficial" => return Some(base.join(LOJA)).filter(|p| p.is_dir()),
        _ => return None,
    });
    let l = fs::read_dir(p).ok()?.flatten().map(|x| x.path());
    l.filter(|x| x.extension().is_some_and(|e| e == "exe") && !x.file_name().unwrap_or_default().to_string_lossy().to_lowercase().contains("uninst")).max_by_key(|x| fs::metadata(x).map_or(0, |m| m.len()))
}

#[tauri::command]
pub async fn jg_launchers() -> R<Vec<&'static str>> {
    fora(|| Ok(["horizon", "oficial", "modrinth", "curse"].into_iter().filter(|q| launcher(q).is_some()).collect())).await
}

/// Abre um launcher instalado. O que fazer dentro dele fica com a pessoa.
#[tauri::command]
pub async fn jg_launcher(qual: String) -> R<()> {
    fora(move || {
        let e = launcher(&qual).ok_or("Este launcher não está instalado neste PC")?;
        let mut c = if qual == "oficial" {
            let mut c = Command::new("explorer.exe");
            c.arg(r"shell:AppsFolder\Microsoft.4297127D64EC6_8wekyb3d8bbwe!Minecraft");
            c
        } else {
            let mut c = Command::new(&e);
            c.current_dir(e.parent().unwrap_or(&e));
            c
        };
        c.env_remove("ELECTRON_RUN_AS_NODE").spawn().map(|_| ()).map_err(|_| "Não consegui abrir este launcher".into())
    })
    .await
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn regras_e_caminhos() {
        assert!(vale(&Value::Null));
        assert!(vale(&json!([{ "action": "allow" }, { "action": "disallow", "os": { "name": "osx" } }])));
        assert!(!vale(&json!([{ "action": "allow", "os": { "name": "linux" } }])));
        assert!(!vale(&json!([{ "action": "allow", "features": { "is_demo_user": true } }])));
        assert_eq!(caminho("net.fabricmc:fabric-loader:0.20.1").unwrap(), "net/fabricmc/fabric-loader/0.20.1/fabric-loader-0.20.1.jar");
        assert_eq!(caminho("a.b:c:1:x@zip").unwrap(), "a/b/c/1/c-1-x.zip");
    }

    #[test]
    fn filha_vem_antes_e_herda_o_resto() {
        let b = std::env::temp_dir().join(format!("jrust-t-jogo-{}", std::process::id()));
        for (id, v) in [("1", json!({ "mainClass": "A", "assetIndex": { "id": "9" }, "libraries": [{ "name": "x:y:1" }], "arguments": { "game": ["--a"], "jvm": ["-p"] } })), ("f-1", json!({ "inheritsFrom": "1", "mainClass": "B", "libraries": [{ "name": "net.fabricmc:fabric-loader:2" }, { "name": "x:y:2" }], "arguments": { "jvm": ["-f"] } }))] {
            fs::create_dir_all(b.join("versions").join(id)).unwrap();
            fs::write(b.join(format!("versions/{id}/{id}.json")), v.to_string()).unwrap();
        }
        let (v, raiz) = versao(&b, "f-1").unwrap();
        assert_eq!((raiz.as_str(), loader(&v), v["mainClass"].as_str(), v["assetIndex"]["id"].as_str()), ("1", "Fabric", Some("B"), Some("9")));
        assert_eq!(textos(&v["arguments"]["jvm"]), ["-p", "-f"]);
        assert_eq!(bibliotecas(&b, &v).1, ["net.fabricmc:fabric-loader:2", "x:y:2"]);
        let _ = fs::remove_dir_all(b);
    }

    /// Precisa do Minecraft instalado: cargo test -- --ignored monta_comando --nocapture
    #[test]
    #[ignore]
    fn monta_comando_do_pc() {
        let mc = dot_minecraft().unwrap();
        let l = instaladas(&mc);
        l.iter().for_each(|x| println!("{x}"));
        println!("{:?}", ["horizon", "oficial", "modrinth", "curse"].map(launcher));
        let id = l[0]["id"].as_str().unwrap();
        let p = std::env::temp_dir().join("jrust-t-cmd");
        let c = comando(&mc, id, &p, 4).unwrap();
        let a: Vec<_> = c.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert!(!a.iter().any(|x| x.contains("${")), "{:?}", a.iter().filter(|x| x.contains("${")).collect::<Vec<_>>());
        println!("{:?} {} argumentos", c.get_program(), a.len());
    }
}
