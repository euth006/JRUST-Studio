//! Desenha os modelos do mod nas criaturas do Horizon.
use crate::apoio::{Ex, J, nao_convertido};
use crate::bibliotecas::pecas::ModelPart;
use crate::desenhos::{self, Desenho, Quadro};
use mod_api as ml;
use mod_api::{BlockEntityDrawContext, ClientHost, EntityRenderLayer, EntityRenderState, HumanoidPart, LayerTarget, MobRender, PartPose, PlayerModel, PosedParts, RegisterEntityLayersEvent};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

/// Quantas vezes o jogo carregou os recursos, e as criaturas que ele tinha na última.
static VEZ: AtomicU32 = AtomicU32::new(0);
static TIPOS: Mutex<Vec<String>> = Mutex::new(vec![]);
/// Quem ganhou camada: só deles interessa o que `olha` lê.
static ENFEITADOS: Mutex<Vec<String>> = Mutex::new(vec![]);
thread_local! {
    /// A vez em que esta linha de execução montou as camadas dela.
    static MINHA: Cell<u32> = const { Cell::new(0) };
    static ARVORES: RefCell<HashMap<usize, (Weak<ModelPart>, ml::ModelPart)>> = RefCell::default();
    static VISTOS: RefCell<HashMap<u32, Visto>> = RefCell::default();
}
/// O que só dá para perguntar ao jogo fora do desenho.
#[derive(Clone)]
struct Visto {
    invisivel: bool,
    //@veste campo
}
impl Default for Visto {
    fn default() -> Self {
        Visto {
            invisivel: false,
            //@veste vazio
        }
    }
}

fn monta() -> Vec<String> {
    crate::horizon::liga();
    //@mundo
    MINHA.set(VEZ.load(Ordering::Acquire));
    ARVORES.with(|a| a.borrow_mut().clear());
    let tipos = TIPOS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    desenhos::monta(&tipos)
}
/// Um erro interno do código convertido não pode derrubar o jogo.
fn seguro<T>(f: impl FnOnce() -> T) -> Option<T> {
    let r = catch_unwind(AssertUnwindSafe(f)).ok();
    if r.is_none() {
        crate::jogo::roda(Err(Ex::nova("java.lang.Error", Some("erro interno do código convertido, veja o registro do jogo".into()))));
    }
    r
}
/// O jogo chama a cada carga dos recursos.
pub fn registra(e: &mut RegisterEntityLayersEvent<'_>) {
    let tipos = e.layers.entity_types().into_iter().filter(|t| e.layers.is_living(t)).map(|t| t.to_string()).collect();
    *TIPOS.lock().unwrap_or_else(|e| e.into_inner()) = tipos;
    VEZ.fetch_add(1, Ordering::Release);
    let donos = seguro(monta).unwrap_or_default();
    *ENFEITADOS.lock().unwrap_or_else(|e| e.into_inner()) = donos.clone();
    for dono in donos {
        let alvo = match dono.as_str() {
            "wide" => LayerTarget::Player(PlayerModel::Wide),
            "slim" => LayerTarget::Player(PlayerModel::Slim),
            t => LayerTarget::Entity(t.into()),
        };
        if let Err(x) = e.layers.add(alvo, Arc::new(Camada(dono.clone()))) {
            crate::jogo::roda(Err(nao_convertido(&format!("o Horizon recusou o desenho em {dono}: {x:?}"))));
        }
    }
}
/// Antes de cada criatura aparecer: guarda o que as camadas dela vão perguntar.
pub fn olha(h: &dyn ClientHost, dono: &MobRender<'_>) {
    let e_um = |n: &String| if dono.kind == "minecraft:player" { matches!(n.as_str(), "wide" | "slim") } else { n == dono.kind };
    if !ENFEITADOS.lock().unwrap_or_else(|e| e.into_inner()).iter().any(e_um) {
        return;
    }
    let v = (|| {
        let e = h.entity(dono.id)?;
        Some(Visto {
            invisivel: e.is_invisible(h).unwrap_or(false),
            //@veste le
        })
    })();
    VISTOS.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 2048 {
            m.clear();
        }
        m.insert(dono.id, v.unwrap_or_default());
    });
}

/// Todas as camadas do mod em um tipo de criatura.
struct Camada(String);
impl EntityRenderLayer for Camada {
    fn submit(&self, dono: &EntityRenderState, partes: Option<&PosedParts>, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let Some(v) = &dono.living else { return Ok(()) };
        if !draw.model_frame() {
            return Err("sem o espaço do modelo".into());
        }
        let visto = VISTOS.with(|m| m.borrow().get(&dono.id).cloned()).unwrap_or_default();
        let luz = draw.light();
        let q = Quadro {
            id: dono.id as i32,
            pose: pose(v.pose),
            numeros: [dono.age, v.body_rot, v.y_rot, v.x_rot, v.death_time, v.walk_animation_pos, v.walk_animation_speed, v.scale, v.age_scale],
            respostas: [v.is_upside_down, v.is_baby, v.is_in_water, v.has_red_overlay],
            invisivel: visto.invisivel,
            luz: (luz >> 8 & 0xFF | (luz & 0xFF) << 16) as i32,
            partes: partes.map(|p| HumanoidPart::ALL.map(|n| Some(p.get(n)?.pose.to_array()))),
            //@veste passa
        };
        seguro(|| {
            if MINHA.get() != VEZ.load(Ordering::Acquire) {
                monta();
            }
            desenhos::desenha(&self.0, &q, &mut |d| um(draw, d));
        });
        Ok(())
    }
}

fn um(draw: &mut dyn BlockEntityDrawContext, d: Desenho) -> J<()> {
    let luz = d.luz as u32;
    let achou = ARVORES.with(|a| {
        let mut a = a.borrow_mut();
        let k = Rc::as_ptr(&d.raiz) as usize;
        if !a.contains_key(&k) {
            // o modelo que o mod já largou não volta. Enquanto a `Weak` existe, ninguém reusa o endereço dela
            a.retain(|_, v| v.0.strong_count() > 0);
        }
        let (_, t) = a.entry(k).or_insert_with(|| (Rc::downgrade(&d.raiz), arvore(&d.raiz)));
        if let Some(r) = t.get_child_mut(RAIZ) {
            copia(&d.raiz, r);
        }
        draw.push();
        for p in &d.passos {
            match p[..] {
                [x, y, z] => draw.translate([x, y, z]),
                [x, y, z, _] => draw.scale([x, y, z]),
                [x, y, z, graus, a, b, c] => draw.rotate_about([x, y, z], graus, [a, b, c]),
                _ => {}
            }
        }
        draw.set_light(luz >> 16 & 0xFF | (luz & 0xFF) << 8);
        draw.unlit(d.aceso);
        draw.set_glint(d.encantado);
        let achou = draw.model_part(t, &imagem(&d.imagem), d.cor);
        draw.set_glint(false);
        draw.unlit(false);
        draw.pop();
        achou
    });
    if achou { Ok(()) } else { Err(nao_convertido(&format!("o Horizon não achou a imagem {}:{}", d.imagem.0, d.imagem.1))) }
}
/// `n:textures/entity/x.png` é `n:entity/x` no Horizon, e o que é do jogo não leva `minecraft:`.
fn imagem(i: &crate::jogo::Id) -> String {
    let n = i.1.strip_prefix("textures/").unwrap_or(&i.1);
    let n = n.strip_suffix(".png").unwrap_or(n);
    if i.0 == "minecraft" { n.into() } else { format!("{}:{n}", i.0) }
}

/// A raiz do mod pode ter caixas e pose, então ela entra como filha de uma vazia.
const RAIZ: &str = "raiz";
fn arvore(p: &ModelPart) -> ml::ModelPart {
    let mut m = ml::MeshDefinition::new();
    let r = m.root();
    poe(&mut m, r, RAIZ, p);
    let lado = |f: &dyn Fn(&ModelPart) -> i32| maior(p, f).max(1) as u32;
    ml::LayerDefinition::create(m, lado(&|p| *p.largura.borrow()), lado(&|p| *p.altura.borrow())).bake_root()
}
fn maior(p: &ModelPart, f: &dyn Fn(&ModelPart) -> i32) -> i32 {
    p.filhas.pares().iter().map(|(_, c)| maior(c, f)).fold(f(p), i32::max)
}
fn poe(m: &mut ml::MeshDefinition, pai: ml::PartId, nome: &str, p: &ModelPart) {
    let mut c = ml::CubeListBuilder::create();
    for b in p.caixas.itens() {
        let b = b.0.borrow();
        c = c.set_mirror(b[9] != 0.0).tex_offs(b[10] as i32, b[11] as i32).add_box_tex_scaled([b[0], b[1], b[2]], [b[3], b[4], b[5]], ml::CubeDeformation::xyz(b[6], b[7], b[8]), [b[12], b[13]]);
    }
    let eu = m.add_or_replace_child(pai, nome, c, PartPose::ZERO);
    for (n, f) in p.filhas.pares() {
        poe(m, eu, &n, &f);
    }
}
fn copia(de: &ModelPart, para: &mut ml::ModelPart) {
    let x = |c: &RefCell<f32>| *c.borrow();
    para.load_pose(PartPose::from_array([x(&de.x), x(&de.y), x(&de.z), x(&de.x_rot), x(&de.y_rot), x(&de.z_rot), x(&de.x_scale), x(&de.y_scale), x(&de.z_scale)]));
    para.visible = *de.visible.borrow();
    para.skip_draw = *de.skip_draw.borrow();
    for (n, f) in de.filhas.pares() {
        if let Some(p) = para.get_child_mut(&n) {
            copia(&f, p);
        }
    }
}

fn pose(p: mod_api::Pose) -> crate::bibliotecas::pose::Pose {
    use crate::bibliotecas::pose::Pose as N;
    use mod_api::Pose as P;
    match p {
        P::FallFlying => N::FALL_FLYING,
        P::Sleeping => N::SLEEPING,
        P::Swimming => N::SWIMMING,
        P::SpinAttack => N::SPIN_ATTACK,
        P::Crouching => N::CROUCHING,
        P::LongJumping => N::LONG_JUMPING,
        P::Dying => N::DYING,
        P::Croaking => N::CROAKING,
        P::UsingTongue => N::USING_TONGUE,
        P::Sitting => N::SITTING,
        P::Roaring => N::ROARING,
        P::Sniffing => N::SNIFFING,
        P::Emerging => N::EMERGING,
        P::Digging => N::DIGGING,
        P::Sliding => N::SLIDING,
        P::Shooting => N::SHOOTING,
        P::Inhaling => N::INHALING,
        _ => N::STANDING,
    }
}
