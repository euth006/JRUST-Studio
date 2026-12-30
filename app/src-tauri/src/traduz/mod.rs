//! Converte o código Java de um mod em um projeto Rust. Regras fixas, sem IA e sem internet.
//! Só conta como convertido o que o Rust compilou.

mod camadas;
mod java;
mod mixins;
mod rust;

pub use mixins::da_lista as lista_de_mixins;

use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

pub type R<T> = Result<T, String>;

const APOIO: &str = include_str!("apoio.rs");
const JOGO: &str = include_str!("jogo.rs");
const BONECOS: &str = include_str!("bonecos.rs");
const MUNDO: &str = include_str!("mundo.rs");
/// Classes do Minecraft e de bibliotecas que o JRUST escreveu de novo em Java, para traduzir junto com o
/// mod: nome do arquivo, classes que trazem o arquivo e o Java.
const MODELOS: &[(&str, &str, &str)] = &[
    ("braco", "net.minecraft.world.entity.HumanoidArm", include_str!("modelos/braco.java")),
    ("conta", "net.minecraft.util.Mth", include_str!("modelos/conta.java")),
    ("pose", "net.minecraft.world.entity.Pose", include_str!("modelos/pose.java")),
    ("pecas", "net.minecraft.client.model.geom.ModelPart net.minecraft.client.model.geom.PartPose", include_str!("modelos/pecas.java")),
    ("boneco", "net.minecraft.client.model.HumanoidModel net.minecraft.client.model.Montagem", include_str!("modelos/boneco.java")),
    ("jogador", "net.minecraft.client.model.player.PlayerModel", include_str!("modelos/jogador.java")),
    ("estado", "net.minecraft.client.renderer.entity.state.EntityRenderState net.minecraft.client.renderer.entity.state.LivingEntityRenderState net.minecraft.client.renderer.entity.state.HumanoidRenderState net.minecraft.client.renderer.entity.state.AvatarRenderState", include_str!("modelos/estado.java")),
    ("moldes", "net.minecraft.client.model.geom.builders.CubeDeformation net.minecraft.client.model.geom.builders.CubeListBuilder net.minecraft.client.model.geom.builders.PartDefinition net.minecraft.client.model.geom.builders.MeshDefinition net.minecraft.client.model.geom.builders.LayerDefinition", include_str!("modelos/moldes.java")),
    ("modelo", "net.minecraft.client.model.Model net.minecraft.client.model.EntityModel", include_str!("modelos/modelo.java")),
    ("tipos", "net.minecraft.client.renderer.rendertype.RenderType net.minecraft.client.renderer.rendertype.RenderTypes", include_str!("modelos/tipos.java")),
    ("vermelho", "net.minecraft.client.renderer.texture.OverlayTexture", include_str!("modelos/vermelho.java")),
    ("uv", "net.minecraft.client.renderer.texture.UvMapping", include_str!("modelos/uv.java")),
    ("pilha", "com.mojang.blaze3d.vertex.PoseStack", include_str!("modelos/pilha.java")),
    ("eixo", "com.mojang.math.Axis", include_str!("modelos/eixo.java")),
    ("coletor", "net.minecraft.client.renderer.SubmitNodeCollector net.minecraft.client.renderer.OrderedSubmitNodeCollector net.minecraft.client.renderer.Pedido", include_str!("modelos/coletor.java")),
    ("camada", "net.minecraft.client.renderer.entity.layers.RenderLayer", include_str!("modelos/camada.java")),
    ("donos", "net.minecraft.client.renderer.entity.RenderLayerParent net.minecraft.client.renderer.entity.EntityRenderer net.minecraft.client.renderer.entity.LivingEntityRenderer net.minecraft.client.renderer.entity.Donos", include_str!("modelos/donos.java")),
    ("avatar", "net.minecraft.client.renderer.entity.player.AvatarRenderer", include_str!("modelos/avatar.java")),
    ("conjunto", "net.minecraft.client.model.geom.ModelLayerLocation net.minecraft.client.model.geom.EntityModelSet", include_str!("modelos/conjunto.java")),
    ("contexto", "net.minecraft.client.renderer.entity.EntityRendererProvider", include_str!("modelos/contexto.java")),
    ("criatura", "net.minecraft.world.entity.EntityType net.minecraft.world.entity.EntityTypes", include_str!("modelos/criatura.java")),
    ("corpo", "net.minecraft.world.entity.player.PlayerModelType", include_str!("modelos/corpo.java")),
    ("neoforge", "net.neoforged.neoforge.client.event.EntityRenderersEvent", include_str!("modelos/neoforge.java")),
    ("fabric", "net.fabricmc.fabric.api.client.rendering.v1.ModelLayerRegistry net.fabricmc.fabric.api.client.rendering.v1.LivingEntityRenderLayerRegistrationCallback", include_str!("modelos/fabric.java")),
    ("mao", "net.minecraft.world.InteractionHand", include_str!("modelos/mao.java")),
    ("gson", "com.google.gson.JsonElement com.google.gson.JsonObject com.google.gson.JsonArray com.google.gson.JsonPrimitive com.google.gson.JsonNull com.google.gson.JsonParser", include_str!("modelos/gson.java")),
    ("joml", "org.joml.Vector3f org.joml.Vector4f org.joml.Quaternionf org.joml.Matrix3f org.joml.Matrix4f org.joml.Vector3fc org.joml.Vector4fc org.joml.Quaternionfc org.joml.Matrix3fc org.joml.Matrix4fc", include_str!("modelos/joml.java")),
];
const PACOTES: &str = include_str!("pacotes.rs");
const HORIZON: &str = include_str!("horizon.rs");
/// O começo do mod no Horizon: cada método é um momento do jogo.
const GANCHOS: &str = r#"
#[derive(Default)]
struct DoJrust;

#[mod_api::horizon_mod]
impl mod_api::Hooks for DoJrust {
    fn register(&self, r: &mut dyn mod_api::Registrar, c: &mod_api::RegistrationContext) {
        horizon::registra(r, c);
    }
    fn client_tick_pre(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::ClientTickPreEvent) {
        horizon::tique(host);
    }
    fn screen_init_post(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::ScreenInitPostEvent<'_>) {
        horizon::tela_abriu(host, e.screen);
    }
    fn screen_render_post(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::ScreenRenderPostEvent<'_>) {
        horizon::desenha(host, e.draw, e.screen);
    }
    fn screen_mouse_button_pressed_pre(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>) -> mod_api::Flow {
        horizon::clica(host, e.screen, e.button, e.modifiers)
    }
    fn screen_mouse_scrolled_pre(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::ScreenMouseScrolledPreEvent<'_>) -> mod_api::Flow {
        horizon::rola(host, e.screen, e.scroll)
    }
    fn screen_key_pressed_pre(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::ScreenKeyPressedPreEvent<'_>) -> mod_api::Flow {
        horizon::tecla(host, e.screen, e.key, e.modifiers)
    }
    fn screen_mouse_dragged_pre(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::ScreenMouseDraggedPreEvent<'_>) -> mod_api::Flow {
        horizon::arrasta(host, e.screen, e.delta, e.button, e.modifiers)
    }
    fn screen_mouse_button_released_pre(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>) -> mod_api::Flow {
        horizon::solta(host, e.screen, e.button)
    }
    fn screen_char_typed_pre(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::ScreenCharTypedPreEvent<'_>) -> mod_api::Flow {
        horizon::digita(host, e.screen, e.c)
    }
}
"#;
const HORIZON_ITENS: &str = include_str!("horizon_itens.rs");
/// Os ganchos a mais de um mod com itens. Vão antes do primeiro de `GANCHOS`.
const GANCHOS_DE_ITENS: &str = r#"
    fn items(&self, c: &mod_api::RegistrationContext, e: &mut mod_api::ItemsEvent<'_>) {
        horizon_itens::declara(e.items, c);
    }
    fn player_logged_in(&self, host: &mut dyn mod_api::ServerHost, e: &mut mod_api::PlayerLoggedInEvent<'_>) {
        horizon_itens::entrou(host, e.player);
    }
    fn build_creative_mode_tab_contents(&self, host: &mut dyn mod_api::ClientHost, e: &mut mod_api::BuildCreativeModeTabContentsEvent<'_>) {
        horizon_itens::aba(host, e.tab, e.items);
    }"#;
/// Os desenhos do mod nas criaturas; as linhas `//@` só entram em quem usa cada parte.
fn desenhos(modelo: &str, tem: impl Fn(&str) -> bool, veste: bool) -> String {
    let neoforge = r#"
use crate::bibliotecas::neoforge::{EntityRenderersEventAddLayers, EntityRenderersEventRegisterLayerDefinitions};
pub fn em_moldes(f: Rc<dyn Fn(Rc<EntityRenderersEventRegisterLayerDefinitions>) -> J<()>>) {
    MOLDES.with(|v| v.borrow_mut().push(Rc::new(move || f(EntityRenderersEventRegisterLayerDefinitions::novo()))));
}
pub fn em_camadas(f: Rc<dyn Fn(Rc<EntityRenderersEventAddLayers>) -> J<()>>) {
    CAMADAS.with(|v| v.borrow_mut().push(Rc::new(move || f(EntityRenderersEventAddLayers::novo()))));
}"#;
    let lugares = ["head", "chest", "legs", "feet"];
    let campo = "/// Cabeça, peito, pernas e pés.\n    pub veste: [crate::mundo::Pilha; 4],";
    let poe = lugares.iter().enumerate().map(|(i, n)| format!("*s.{n}_equipment.borrow_mut() = q.veste[{i}].clone();")).collect::<Vec<_>>().join("\n        ");
    [
        ("//@neoforge", neoforge, tem("neoforge")),
        ("//@fabric", "roda(crate::bibliotecas::fabric::Evento::avisa());", tem("fabric")),
        ("//@moldes", "roda((|| {\n        for n in crate::bibliotecas::conjunto::EntityModelSet::nomes()?.itens() {\n            roda(crate::bibliotecas::conjunto::EntityModelSet::prepara(n));\n        }\n        Ok(())\n    })());", tem("conjunto")),
        ("//@mundo", "crate::mundo::faz_itens();", tem("mundo")),
        ("//@veste campo", campo, veste),
        ("//@veste poe", &poe, veste),
        ("//@veste vazio", "veste: std::array::from_fn(|_| crate::mundo::Pilha::vazia_()),", veste),
        ("//@veste le", "veste: crate::horizon_itens::veste(h, e),", veste),
        ("//@veste passa", "veste: visto.veste,", veste),
    ]
    .iter()
    .fold(modelo.to_string(), |s, (a, b, usa)| if *usa { s.replace(a, b) } else { s.replace(a, "") })
}
const DESENHOS: &str = include_str!("desenhos.rs");
const HORIZON_DESENHOS: &str = include_str!("horizon_desenhos.rs");
const GANCHO_DE_DESENHOS: &str = r#"
    fn register_entity_layers(&self, _: &mod_api::RegistrationContext, e: &mut mod_api::RegisterEntityLayersEvent<'_>) {
        horizon_desenhos::registra(e);
    }
    fn render_worn_equipment(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::RenderWornEquipmentEvent<'_>) {
        horizon_desenhos::olha(host, e.entity);
    }"#;
const HORIZON_BONECOS: &str = include_str!("horizon_bonecos.rs");
/// Só em quem tem um mixin de pose: o Horizon monta as poses de cada modelo para quem ouve este gancho.
const GANCHO_DE_BONECOS: &str = r#"
    fn living_model_posed(&self, _: &dyn mod_api::LoopContext, e: &mut mod_api::LivingModelPosedEvent<'_>) {
        horizon_bonecos::posa(e.entity, e.layer, e.model);
    }"#;
const GANCHO_DO_HUD: &str = r#"
    fn render_gui_post(&self, host: &dyn mod_api::ClientHost, e: &mut mod_api::RenderGuiPostEvent<'_>) {
        horizon::hud(host, e.draw);
    }"#;
/// Quantas vezes o Rust pode recusar métodos antes de o tradutor desistir.
const RODADAS: usize = 12;
/// Espaço para o código mais fundo que `java.rs` aceita. O Windows só reserva; a memória entra conforme o uso.
const PILHA: usize = 512 << 20;

pub struct Traduzido {
    /// Caminho dentro do projeto e conteúdo.
    pub arquivos: BTreeMap<String, String>,
    pub classes: Vec<Value>,
    /// Como começar o mod, quando a classe `@Mod` dele foi convertida.
    entrada: Option<String>,
    com_hud: bool,
}
impl Traduzido {
    /// Falso quando o código convertido não tem por onde o jogo começar.
    pub fn tem_entrada(&self) -> bool {
        self.entrada.is_some()
    }
    /// Os arquivos do código dentro de um `.hmod`: o mesmo projeto, ligado ao jogo.
    /// `simples` são os itens que o pacote mostra ter, para os que o código não registrar.
    pub fn para_horizon(&self, id: &str, nome: &str, simples: &[String]) -> Option<BTreeMap<String, String>> {
        let e = self.entrada.as_ref()?;
        let mut a = self.arquivos.clone();
        let itens = a.contains_key("src/mundo.rs");
        let mut ganchos = GANCHOS.to_string();
        if itens {
            ganchos = ganchos.replacen("DoJrust {\n    fn register", &format!("DoJrust {{{GANCHOS_DE_ITENS}\n    fn register"), 1).replacen("horizon::registra(r, c);", "horizon::registra(r, c);\n        horizon_itens::registra(r);", 1);
            ganchos = format!("mod horizon_itens;\nconst SIMPLES: &[&str] = &{simples:?};\n{ganchos}");
            a.insert("src/horizon_itens.rs".into(), HORIZON_ITENS.into());
        }
        let poe = |g: &str, a: &mut String| *a = a.replacen("DoJrust {\n    fn", &format!("DoJrust {{{g}\n    fn"), 1);
        if self.com_hud {
            poe(GANCHO_DO_HUD, &mut ganchos);
        }
        if a.contains_key("src/bonecos.rs") {
            poe(GANCHO_DE_BONECOS, &mut ganchos);
            ganchos.insert_str(0, "mod horizon_bonecos;\n");
            a.insert("src/horizon_bonecos.rs".into(), HORIZON_BONECOS.into());
        }
        if let Some(d) = a.get("src/desenhos.rs") {
            let veste = d.contains("pub veste:");
            poe(GANCHO_DE_DESENHOS, &mut ganchos);
            ganchos.insert_str(0, "mod horizon_desenhos;\n");
            a.insert("src/horizon_desenhos.rs".into(), desenhos(HORIZON_DESENHOS, |n| itens && n == "mundo", veste));
        }
        let lib = a.get_mut("src/lib.rs")?;
        *lib += &format!("mod horizon;\n\nconst ID: &str = {id:?};\nconst NOME: &str = {nome:?};\n\nfn comeca(eventos: jogo::Eventos) -> apoio::J<()> {{\n    {e}\n}}\n{ganchos}");
        a.insert("src/horizon.rs".into(), HORIZON.into());
        a.insert("Cargo.toml".into(), format!("[package]\nname = \"mod-{id}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[dependencies]\n# o Horizon põe a pasta .horizon/sdk aqui quando compila o mod\nhorizon-mod-api = {{ path = \".horizon/sdk/api/crates/horizon-mod-api\" }}\n"));
        Some(a)
    }
}

/// O que a conversão usa do pacote do mod, além das classes.
#[derive(Default)]
pub struct Pacote {
    /// Só nos mods do Fabric.
    pub comecos: Option<Comecos>,
    /// Os arquivos de `recursos_pedidos`. `None` é um arquivo que o pacote não tem.
    pub recursos: BTreeMap<String, Option<Vec<u8>>>,
    /// As classes de `lista_de_mixins`. `None` liga todas.
    pub mixins: Option<Vec<String>>,
}
/// O maior arquivo que vai dentro do código convertido.
pub const MAIOR_RECURSO: usize = 1 << 20;
/// Os arquivos do próprio mod que o código abre com `getResourceAsStream("/...")`.
pub fn recursos_pedidos(fontes: &[(String, R<String>)]) -> Vec<String> {
    fn um(x: &str) -> Option<&str> {
        x.trim_start().strip_prefix('(')?.trim_start().strip_prefix("\"/")?.split('"').next()
    }
    let mut v: Vec<String> = fontes.iter().filter_map(|f| f.1.as_ref().ok()).flat_map(|t| t.split("getResourceAsStream").skip(1).filter_map(um)).filter(|n| !n.contains('\\')).map(String::from).collect();
    v.sort();
    v.dedup();
    v
}

/// As classes por onde o `fabric.mod.json` manda começar: as comuns e as do cliente, nesta ordem.
#[derive(Default)]
pub struct Comecos {
    comuns: Vec<String>,
    do_cliente: Vec<String>,
}
impl Comecos {
    pub fn do_fabric(json: &str) -> Option<Comecos> {
        let v: Value = serde_json::from_str(json.trim_start_matches('\u{feff}')).ok()?;
        let le = |k: &str| v["entrypoints"][k].as_array().into_iter().flatten().filter_map(|x| x.as_str().or_else(|| x["value"].as_str())).map(String::from).collect();
        Some(Comecos { comuns: le("main"), do_cliente: le("client") })
    }
    /// Cada classe e o método dela que o Fabric chama.
    fn todos(&self) -> impl Iterator<Item = (&str, &'static str)> {
        self.comuns.iter().map(|c| (c.as_str(), "onInitialize")).chain(self.do_cliente.iter().map(|c| (c.as_str(), "onInitializeClient")))
    }
}

/// Confere o projeto gerado. Devolve os erros do Rust: arquivo, linha a partir de 1 e mensagem.
pub type Confere<'a> = dyn FnMut(&BTreeMap<String, String>) -> R<Vec<(String, usize, String)>> + Send + 'a;

/// `fontes` é o nome de cada classe de fora e o Java dela, ou por que ele não saiu. `atual` diz se o
/// mod é para o Minecraft 26.3 ou mais novo, que mudou o número das teclas.
pub fn traduz(id: &str, fontes: &[(String, R<String>)], atual: bool, pacote: &Pacote, confere: &mut Confere) -> R<Traduzido> {
    std::thread::scope(|s| {
        let t = std::thread::Builder::new().stack_size(PILHA).spawn_scoped(s, || na_pilha_grande(id, fontes, atual, pacote, confere)).map_err(|_| "Sem memória para converter")?;
        t.join().unwrap_or_else(|_| Err("A conversão parou por um erro interno".into()))
    })
}

fn na_pilha_grande(id: &str, fontes: &[(String, R<String>)], atual: bool, pacote: &Pacote, confere: &mut Confere) -> R<Traduzido> {
    let (mut arqs, mut ruins) = (vec![], vec![]);
    for (n, f) in fontes {
        match f.as_ref().map_err(|e| e.clone()).and_then(|t| java::le(t)) {
            Ok(a) => arqs.push(a),
            Err(e) => ruins.push((n.clone(), e)),
        }
    }
    let mix = mixins::prepara(&mut arqs, pacote.mixins.as_deref());
    camadas::prepara(&mut arqs);
    let mut p = rust::Projeto::novo(arqs);
    p.atual = atual;
    p.jogo.set(!mix.ganchos.is_empty());
    p.recursos = pacote.recursos.iter().map(|(n, b)| (n.clone(), b.is_some())).collect();
    for _ in 0..RODADAS {
        let prontas = p.traduz();
        let (mut arquivos, onde) = monta(id, &p, &prontas);
        if p.usa_recursos.get() {
            arquivos.insert("src/recursos.rs".into(), recursos(pacote));
            *arquivos.get_mut("src/lib.rs").unwrap() += "mod recursos;\n";
        }
        if mix.com_bonecos() {
            arquivos.insert("src/bonecos.rs".into(), BONECOS.into());
            *arquivos.get_mut("src/lib.rs").unwrap() += "pub mod bonecos;\n";
        }
        if arquivos.contains_key("src/bibliotecas/donos.rs") {
            let d = desenhos(DESENHOS, |n| arquivos.contains_key(&format!("src/bibliotecas/{n}.rs")), p.veste);
            arquivos.insert("src/desenhos.rs".into(), d);
            *arquivos.get_mut("src/lib.rs").unwrap() += "pub mod desenhos;\n";
        }
        let erros = confere(&arquivos)?;
        if erros.is_empty() {
            let entrada = pacote.comecos.as_ref().map_or_else(|| p.entrada(&prontas), |c| p.entrada_do_fabric(&prontas, c.todos())).filter(|_| p.jogo.get());
            let liga = mix.liga(|c, m, a| p.chamada_fixa(&prontas, c, m, a));
            // um mod só de mixins começa por eles
            let entrada = if mix.ganchos.is_empty() { entrada } else { Some(entrada.unwrap_or("Ok(())".into())) }.map(|e| liga + &e);
            let assinam: String = p
                .assinantes()
                .iter()
                .map(|(c, m, f)| match p.chamada_de(&prontas, *c, *m, "e") {
                    Ok(x) => format!("desenhos::{f}(std::rc::Rc::new(|e| {x}));\n    "),
                    Err(x) => format!("jogo::roda(Err(apoio::nao_convertido({:?})));\n    ", format!("{}.{}: {x}", p.cs[*c].fqn, p.cs[*c].c.metodos[*m].nome)),
                })
                .collect();
            let entrada = entrada.map(|e| assinam + &e);
            return Ok(Traduzido { arquivos, classes: relatorio(&p, &prontas, ruins, &mix), entrada, com_hud: mix.com_hud() });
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

/// Os arquivos do mod que o código abre, guardados como texto do Rust.
fn recursos(p: &Pacote) -> String {
    let v: String = p.recursos.iter().filter_map(|(n, b)| Some(format!("        {n:?} => b\"{}\",\n", b.as_ref()?.escape_ascii()))).collect();
    format!("//! Arquivos que vieram dentro do mod.\nuse crate::apoio::Entrada;\n\n#[rustfmt::skip]\npub fn abre(nome: &str) -> Option<Entrada> {{\n    let b: &[u8] = match nome {{\n{v}        _ => return None,\n    }};\n    Some(Entrada::de(b.to_vec()))\n}}\n")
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
            let mut us: Vec<String> = prontas.iter().enumerate().filter(|(j, _)| p.cs[*j].modulo == c.modulo).filter_map(|(_, x)| x.as_ref()).flat_map(|x| x.usa.iter()).filter(|j| p.cs[**j].modulo != c.modulo && !p.sem.contains_key(j)).flat_map(|j| p.nomes(*j).into_iter().map(|n| format!("use crate::{}::{n};\n", p.cs[*j].modulo))).collect();
            us.sort();
            us.dedup();
            // código de outra pessoa leva junto o aviso de licença dela
            let aviso = MODELOS.iter().filter(|m| c.modelo && c.modulo == format!("bibliotecas::{}", m.0)).find_map(|m| m.2.split_inclusive("*/").next().filter(|x| x.starts_with("/*"))).map(|x| format!("{x}\n")).unwrap_or_default();
            arqs.insert(a.clone(), format!("{aviso}use crate::apoio::*;\n{}{}{}use std::cell::RefCell;\nuse std::rc::Rc;\n", if p.mundo.get() { "use crate::jogo::*;\nuse crate::mundo::*;\n" } else if p.jogo.get() { "use crate::jogo::*;\n" } else { "" }, if p.pacotes.get() { "use crate::pacotes::*;\n" } else { "" }, us.concat()));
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
            arqs.insert("src/lib.rs".into(), format!("//! Convertido de Java pelo JRUST Studio. O que ficou para revisar está marcado com `NÃO CONVERTIDO`.\n#![allow(dead_code, unused, unreachable_code, clippy::all)]\n\n#[macro_use]\npub mod apoio;\n{}{}{l}", if p.mundo.get() { "pub mod jogo;\npub mod mundo;\n" } else if p.jogo.get() { "pub mod jogo;\n" } else { "" }, if p.pacotes.get() { "pub mod pacotes;\n" } else { "" }));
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
    if p.jogo.get() {
        arqs.insert("src/jogo.rs".into(), JOGO.into());
    }
    if p.mundo.get() {
        arqs.insert("src/mundo.rs".into(), MUNDO.into());
    }
    if p.pacotes.get() {
        // as telas não conhecem as imagens; quem usa as duas recebe a ligação
        let liga = if p.jogo.get() { "impl crate::jogo::Pixels for Imagem {\n    fn pixels(self) -> (i32, i32, Vec<u8>) {\n        (self.largura(), self.altura(), self.rgba().to_vec())\n    }\n}\n" } else { "" };
        arqs.insert("src/pacotes.rs".into(), format!("{PACOTES}{liga}"));
    }
    arqs.insert("Cargo.toml".into(), format!("[package]\nname = \"{id}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = \"1.89\"\npublish = false\n\n[workspace]\n"));
    (arqs, onde)
}

/// Situação de cada classe: `toda`, `parte` ou `nada`.
fn relatorio(p: &rust::Projeto, prontas: &[Option<rust::Pronta>], ruins: Vec<(String, String)>, mix: &mixins::Mixins) -> Vec<Value> {
    let dep = p.dependem(prontas);
    let mut v: Vec<Value> = prontas
        .iter()
        .enumerate()
        .filter(|(i, _)| !p.cs[*i].modelo)
        .map(|(i, x)| {
            let nome = &p.cs[i].fqn;
            let Some(x) = x else {
                return json!({ "nome": nome, "estado": "nada", "arquivo": null, "motivo": p.sem.get(&i), "metodos": [], "avisos": [] });
            };
            let mixin = mix.classes.contains(nome);
            let avisos: Vec<&String> = x.avisos.iter().chain(mix.avisos.get(nome).into_iter().flatten()).collect();
            // o que o JRUST escreveu em volta de um mixin não é do mod
            let ms: Vec<Value> = x.metodos.iter().filter(|m| !(m.nome.starts_with(mixins::PONTE) || mixin && m.nome == "construtor")).map(|m| json!({ "nome": m.nome, "ok": m.motivo.is_none(), "motivo": m.motivo, "depende": dep.get(&m.chave) })).collect();
            let bons = ms.iter().filter(|m| m["ok"] == true && m["depende"].is_null()).count();
            let algum = bons > 0 || x.metodos.iter().any(|m| m.motivo.as_ref().is_some_and(|m| m.starts_with("em parte")));
            let estado = if bons == ms.len() && avisos.is_empty() { "toda" } else if !algum && !ms.is_empty() { "nada" } else { "parte" };
            json!({ "nome": nome, "estado": estado, "arquivo": arquivo(&p.cs[i].modulo), "motivo": null, "metodos": ms, "avisos": avisos })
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
