//! Scripts do Gradle que um projeto novo leva para compilar sem copiar nada à mão.
//! As versões do loader vêm do repositório oficial dele, na hora de criar.

use crate::github::{manda, R};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Pedido {
    pub loader: String,
    pub mc: String,
    pub id: String,
}

const FABRIC_LOADER: &str = "https://maven.fabricmc.net/net/fabricmc/fabric-loader/maven-metadata.xml";
const FABRIC_API: &str = "https://maven.fabricmc.net/net/fabricmc/fabric-api/fabric-api/maven-metadata.xml";
const NEOFORGE: &str = "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml";
const FORGE: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml";

pub type Arquivos = Vec<(&'static str, Vec<u8>)>;

/// "1.21.1" vira [1, 21, 1]; qualquer coisa que não seja uma versão lançada vira None.
fn numeros(v: &str) -> Option<Vec<u32>> {
    let l: Vec<u32> = v.split('.').map(|x| x.parse().ok().filter(|_| x.bytes().all(|b| b.is_ascii_digit()))).collect::<Option<_>>()?;
    (2..=3).contains(&l.len()).then_some(l)
}

/// A versão mais nova que serve. Beta só quando não há estável.
fn mais_nova(xml: &str, serve: impl Fn(&str) -> bool) -> Option<String> {
    let l = xml.split("<version>").skip(1).filter_map(|t| t.split("</version>").next()).map(str::trim);
    l.filter(|v| serve(v) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b)))
        .max_by_key(|v| {
            let teste = ["beta", "alpha", "rc", "pre", "snapshot"].iter().any(|x| v.contains(x));
            (!teste, v.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse::<u64>().ok()).collect::<Vec<_>>())
        })
        .map(String::from)
}

/// Lê um endereço do repositório de um loader.
pub fn busca(u: &str) -> R<String> {
    let site = u.split('/').nth(2).unwrap_or(u);
    let p = ureq::http::Request::get(u).body(()).map_err(|e| e.to_string())?;
    let mut r = manda(20, p).map_err(|_| format!("Não consegui falar com {site}. Confira a internet"))?;
    if r.status().as_u16() != 200 {
        return Err(format!("{site} respondeu com erro ({}). Tente de novo daqui a pouco", r.status().as_u16()));
    }
    r.body_mut().read_to_string().map_err(|_| format!("A resposta de {site} veio incompleta. Tente de novo"))
}

/// Os scripts do loader, prontos para gravar na pasta do projeto. O do Horizon não usa Gradle e volta vazio.
pub fn scripts(p: &Pedido, busca: impl Fn(&str) -> R<String>) -> R<Arquivos> {
    if p.loader == "hor" {
        return Ok(vec![]);
    }
    if p.id.is_empty() || !p.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') {
        return Err("Mod id inválido".into());
    }
    let mc = p.mc.as_str();
    let n = numeros(mc).ok_or("Escreva uma versão lançada do Minecraft, como 26.3 ou 1.21.1")?;
    // do 26.1 em diante, o Minecraft vem com os nomes originais
    let aberto = n[0] >= 26;
    let java = if aberto { 25 } else if n >= vec![1, 20, 5] { 21 } else if n >= vec![1, 18] { 17 } else if n >= vec![1, 17] { 16 } else { 8 };
    let sem = |l: &str| format!("O {l} não tem versão para o Minecraft {mc}");
    // campos do modelo, linhas do gradle.properties e o Java que roda o Gradle
    let (construir, ajuste, campos, versoes, jdk): (&str, &str, Vec<(&str, String)>, String, u32) = match p.loader.as_str() {
        "fab" => {
            let fim = format!("+{mc}");
            let api = mais_nova(&busca(FABRIC_API)?, |v| v.ends_with(&fim)).ok_or_else(|| sem("Fabric"))?;
            let loader = mais_nova(&busca(FABRIC_LOADER)?, |_| true).ok_or_else(|| sem("Fabric"))?;
            let (loom, usa, nomes) = if aberto { ("fabric-loom", "implementation", "") } else { ("fabric-loom-remap", "modImplementation", "    mappings loom.officialMojangMappings()\n") };
            let c = vec![("LOOM", format!("net.fabricmc.{loom}")), ("IMPL", usa.into()), ("MAPPINGS", nomes.into())];
            // o Loom pede o Java 25 para rodar, mesmo quando o mod é para um Minecraft mais antigo
            (include_str!("../modelos/fabric.gradle"), include_str!("../modelos/fabric-settings.gradle"), c, format!("minecraft_version={mc}\nloader_version={loader}\nfabric_api_version={api}\n"), 25)
        }
        "neo" => {
            if n < vec![1, 20, 5] {
                return Err("Os scripts prontos do NeoForge valem do Minecraft 1.20.5 em diante".into());
            }
            // 1.26.3 não existe, e pareceria o NeoForge 26.3.x
            if n[0] == 1 && n[1] >= 26 {
                return Err(sem("NeoForge"));
            }
            // o 1.21.1 usa o NeoForge 21.1.x; o 26.3 usa o 26.3.0.x
            let (a, b, c) = (n[0], n[1], n.get(2).unwrap_or(&0));
            let ini = if aberto { format!("{a}.{b}.{c}.") } else { format!("{b}.{c}.") };
            let v = mais_nova(&busca(NEOFORGE)?, |v| v.starts_with(&ini)).ok_or_else(|| sem("NeoForge"))?;
            (include_str!("../modelos/neoforge.gradle"), include_str!("../modelos/settings.gradle"), vec![], format!("neo_version={v}\n"), java)
        }
        "forge" => {
            if n < vec![1, 20, 6] {
                return Err("Os scripts prontos do Forge valem do Minecraft 1.20.6 em diante".into());
            }
            let ini = format!("{mc}-");
            let v = mais_nova(&busca(FORGE)?, |v| v.starts_with(&ini)).ok_or_else(|| sem("Forge"))?;
            let nomes = if aberto { String::new() } else { format!("    mappings channel: 'official', version: '{mc}'\n\n") };
            (include_str!("../modelos/forge.gradle"), include_str!("../modelos/settings.gradle"), vec![("MAPPINGS", nomes)], format!("forge_version={v}\nnet.minecraftforge.gradle.merge-source-sets=true\n"), java)
        }
        _ => return Err("Loader desconhecido".into()),
    };
    let preenche = |t: &str| {
        let t = t.replace("@@ID@@", &p.id).replace("@@JAVA@@", &java.to_string()).replace("@@JDK@@", &jdk.to_string());
        campos.iter().fold(t, |t, (k, v)| t.replace(&format!("@@{k}@@"), v)).into_bytes()
    };
    Ok(vec![
        ("build.gradle", preenche(construir)),
        ("settings.gradle", preenche(ajuste)),
        ("gradle.properties", format!("org.gradle.jvmargs=-Xmx2G\norg.gradle.parallel=true\n\n{versoes}").into_bytes()),
        (".gitignore", b".gradle/\nbuild/\nrun/\n.idea/\n".to_vec()),
        ("gradlew", include_bytes!("../modelos/gradle/gradlew").to_vec()),
        ("gradlew.bat", include_bytes!("../modelos/gradle/gradlew.bat").to_vec()),
        ("gradle/wrapper/gradle-wrapper.jar", include_bytes!("../modelos/gradle/gradle-wrapper.jar").to_vec()),
        ("gradle/wrapper/gradle-wrapper.properties", include_bytes!("../modelos/gradle/gradle-wrapper.properties").to_vec()),
        ("gradle/gradle-daemon-jvm.properties", preenche(include_str!("../modelos/gradle/gradle-daemon-jvm.properties"))),
    ])
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pedido(loader: &str, mc: &str) -> Pedido {
        Pedido { loader: loader.into(), mc: mc.into(), id: "meu_mod".into() }
    }

    /// Um pedaço do que cada repositório responde, fora de ordem de propósito.
    fn repositorio(u: &str) -> R<String> {
        let l: &[&str] = match u {
            FABRIC_LOADER => &["0.4.0+build.121", "0.20.1", "0.19.3", "0.21.0-beta.1"],
            FABRIC_API => &["0.42.0+1.16", "0.116.9+1.21.1", "0.116.19+1.21.1", "0.102.0+1.21", "0.170.0+26.3"],
            NEOFORGE => &["20.4.250", "21.0.167", "21.1.9", "21.1.269", "21.1.268", "26.3.0.119", "26.3.0.120-beta", "26.4.1.6-beta", "26.4.1.7-beta"],
            FORGE => &["1.21.1-52.1.9", "1.21.1-52.1.10", "1.20.1-47.4.0", "26.3-65.0.2"],
            _ => return Err(format!("endereço inesperado: {u}")),
        };
        Ok(format!("<metadata><versioning><versions>{}</versions></versioning></metadata>", l.iter().map(|v| format!("<version>{v}</version>\n")).collect::<String>()))
    }

    fn feito(loader: &str, mc: &str) -> std::collections::HashMap<&'static str, String> {
        scripts(&pedido(loader, mc), repositorio).unwrap().into_iter().map(|(c, b)| (c, String::from_utf8_lossy(&b).into_owned())).collect()
    }

    #[test]
    fn leva_o_gradle_e_nao_deixa_campo_por_preencher() {
        for (l, mc) in [("fab", "26.3"), ("fab", "1.21.1"), ("neo", "26.3"), ("neo", "1.21.1"), ("forge", "26.3"), ("forge", "1.21.1")] {
            let f = feito(l, mc);
            for c in ["build.gradle", "settings.gradle", "gradle.properties", "gradlew", "gradlew.bat", "gradle/wrapper/gradle-wrapper.jar", "gradle/wrapper/gradle-wrapper.properties", "gradle/gradle-daemon-jvm.properties", ".gitignore"] {
                assert!(f.contains_key(c), "{l} {mc}: falta {c}");
            }
            assert!(f["settings.gradle"].contains("rootProject.name = 'meu_mod'"));
            assert!(f.iter().all(|(c, t)| c.ends_with(".jar") || !t.contains("@@")), "{l} {mc}");
        }
        // com fim de linha do Windows, o gradlew não roda no Linux nem no Mac
        assert!(!feito("fab", "26.3")["gradlew"].contains('\r'));
    }

    #[test]
    fn escolhe_a_versao_mais_nova_do_loader_para_o_minecraft() {
        let p = |l, mc| feito(l, mc).remove("gradle.properties").unwrap();
        let f = p("fab", "1.21.1");
        assert!(f.contains("loader_version=0.20.1\n") && f.contains("fabric_api_version=0.116.19+1.21.1\n"), "{f}");
        assert!(p("neo", "1.21.1").contains("neo_version=21.1.269\n"));
        assert!(p("neo", "1.21").contains("neo_version=21.0.167\n"));
        assert!(p("neo", "26.3").contains("neo_version=26.3.0.119\n"), "a estável vale mais que o beta");
        assert!(p("neo", "26.4.1").contains("neo_version=26.4.1.7-beta\n"), "sem estável, o beta mais novo");
        assert!(p("forge", "1.21.1").contains("forge_version=1.21.1-52.1.10\n"));
    }

    #[test]
    fn usa_o_java_e_o_plugin_que_o_minecraft_pede() {
        let (novo, velho) = (feito("fab", "26.3"), feito("fab", "1.21.1"));
        assert!(novo["build.gradle"].contains("'net.fabricmc.fabric-loom'") && !novo["build.gradle"].contains("mappings") && novo["build.gradle"].contains("release = 25"));
        assert!(velho["build.gradle"].contains("'net.fabricmc.fabric-loom-remap'") && velho["build.gradle"].contains("officialMojangMappings") && velho["build.gradle"].contains("release = 21"));
        // o Loom roda no Java 25 mesmo quando o mod é para um Minecraft mais antigo
        assert!(velho["gradle/gradle-daemon-jvm.properties"].contains("toolchainVersion=25\n"));
        assert!(feito("neo", "1.21.1")["gradle/gradle-daemon-jvm.properties"].contains("toolchainVersion=21\n"));
        assert!(feito("neo", "26.3")["build.gradle"].contains("JavaLanguageVersion.of(25)"));
    }

    #[test]
    fn diz_o_motivo_quando_nao_da_para_montar() {
        let e = |l, mc| scripts(&pedido(l, mc), repositorio).err().unwrap();
        assert!(e("fab", "26.9").contains("Fabric") && e("fab", "26.9").contains("26.9"));
        assert!(e("neo", "1.20.4").contains("1.20.5"));
        assert!(e("forge", "1.20.1").contains("1.20.6"));
        for mc in ["", "26.x", "26.3'\n", "26"] {
            assert!(e("neo", mc).contains("26.3"), "{mc:?}");
        }
        assert!(scripts(&pedido("fab", "26.3"), |_| Err("sem internet".into())).err().unwrap().contains("sem internet"));
        let ruim = Pedido { id: "a'; exec".into(), ..pedido("fab", "26.3") };
        assert!(scripts(&ruim, repositorio).is_err());
        // o do Horizon não usa Gradle: a tela já cria tudo o que ele pede
        assert!(scripts(&pedido("hor", "26.3"), repositorio).unwrap().is_empty());
    }
}
