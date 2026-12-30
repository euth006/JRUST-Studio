//! Os modelos com corpo de gente: o mod muda a pose de cada parte depois que o jogo animou o corpo.
use crate::apoio::*;
use crate::bibliotecas::{boneco::Montagem, estado::AvatarRenderState, jogador::PlayerModel, pose::Pose};
use std::cell::RefCell;
use std::rc::Rc;

/// As partes na ordem em que `posa` recebe as poses.
pub const PARTES: [&str; 12] = ["head", "hat", "body", "jacket", "right_arm", "right_sleeve", "left_arm", "left_sleeve", "right_leg", "right_pants", "left_leg", "left_pants"];
/// Posição, giro e escala.
pub type P9 = [f32; 9];

type Muda = Rc<dyn Fn(Rc<PlayerModel>, Rc<AvatarRenderState>) -> J<()>>;
thread_local!(static MUDAM: RefCell<Vec<(bool, Muda)>> = const { RefCell::new(vec![]) });
/// `so_jogador` é um mixin de `PlayerModel`; o outro, de `HumanoidModel`, vale para os mobs também.
pub fn em_modelo(so_jogador: bool, f: Muda) {
    MUDAM.with(|v| v.borrow_mut().push((so_jogador, f)));
}
/// Se o modelo `camada` é um `HumanoidModel`. Outros mobs, como o golem de ferro, têm braços e pernas, mas
/// não têm chapéu dentro da cabeça, e os illagers têm os braços cruzados à parte.
pub fn humano(tem: impl Fn(&str) -> bool) -> bool {
    ["head", "hat", "body", "right_arm", "left_arm", "right_leg", "left_leg"].into_iter().all(&tem) && !tem("arms")
}
/// Se `camada` é o corpo ou a armadura de um jogador.
pub fn de_jogador(camada: &str) -> bool {
    ["minecraft:player#", "minecraft:player_slim#"].iter().any(|p| camada.starts_with(p))
}
/// O estado do dono do modelo neste quadro. A ordem dos números e das respostas é a de `Montagem.estado`.
pub struct Quadro {
    pub id: i32,
    pub pose: Pose,
    pub numeros: [f32; 9],
    pub respostas: [bool; 4],
}
/// Deixa o mod mudar as poses. `partes` traz a pose de agora e a de descanso; volta o que mudou.
pub fn posa(jogador: bool, partes: &[Option<(P9, P9)>; 12], q: Quadro) -> Vec<(usize, P9)> {
    let v: Vec<Muda> = MUDAM.with(|v| {
        // no Java, o de HumanoidModel roda antes, dentro do `super.setupAnim`
        let v = v.borrow();
        v.iter().filter(|x| !x.0).chain(v.iter().filter(|x| x.0 && jogador)).map(|x| x.1.clone()).collect()
    });
    if v.is_empty() {
        return vec![];
    }
    const PARADA: P9 = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let feito = (|| {
        let m = Montagem::monta(Vetor::de(partes.iter().flat_map(|p| p.map_or([PARADA; 2], |(a, b)| [a, b])).flatten().collect()))?;
        let antes = Montagem::desmonta(m.clone())?.0.take();
        let s = Montagem::estado(q.id, q.pose, Vetor::de(q.numeros.to_vec()), Vetor::de(q.respostas.to_vec()))?;
        for f in v {
            crate::jogo::roda(f(m.clone(), s.clone()));
        }
        Ok((antes, Montagem::desmonta(m)?.0.take()))
    })();
    let (antes, depois) = match feito {
        Ok(x) => x,
        Err(e) => {
            crate::jogo::roda(Err(e));
            return vec![];
        }
    };
    let um = |v: &[f32], i: usize| -> P9 { std::array::from_fn(|k| v[i * 9 + k]) };
    (0..12).filter(|i| partes[*i].is_some() && um(&antes, *i) != um(&depois, *i)).map(|i| (i, um(&depois, i))).collect()
}
