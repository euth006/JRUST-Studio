//! Leva a pose dos modelos do Horizon para o mod, e de volta.
use crate::bonecos::{self, PARTES, Quadro};
use mod_api::{EntityRenderState, FrameModelPoseEdit, PartPose};
use std::panic::{AssertUnwindSafe, catch_unwind};

pub fn posa(dono: &EntityRenderState, camada: &str, modelo: &mut FrameModelPoseEdit) {
    let Some(v) = &dono.living else { return };
    if !bonecos::humano(|n| modelo.index(n).is_some()) {
        return;
    }
    let quadro = Quadro {
        id: dono.id as i32,
        pose: pose(v.pose),
        numeros: [dono.age, v.body_rot, v.y_rot, v.x_rot, v.death_time, v.walk_animation_pos, v.walk_animation_speed, v.scale, v.age_scale],
        respostas: [v.is_upside_down, v.is_baby, v.is_in_water, v.has_red_overlay],
    };
    let onde = PARTES.map(|n| modelo.index(n));
    let partes = onde.map(|i| Some((modelo.pose(i?)?.to_array(), modelo.initial_pose(i?)?.to_array())));
    let feito = catch_unwind(AssertUnwindSafe(|| {
        crate::horizon::liga();
        bonecos::posa(bonecos::de_jogador(camada), &partes, quadro)
    }));
    let mudou = feito.unwrap_or_else(|_| {
        crate::jogo::roda(Err(crate::apoio::Ex::nova("java.lang.Error", Some("erro interno do código convertido, veja o registro do jogo".into()))));
        vec![]
    });
    for (i, p) in mudou {
        // o jogo recusa número que não existe, e a parte fica como estava
        onde[i].map(|k| modelo.set_pose(k, PartPose::from_array(p)));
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
