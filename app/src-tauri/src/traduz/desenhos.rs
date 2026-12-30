//! Os modelos do mod: monta as camadas que ele põe nas criaturas e diz o que cada uma desenha.
use crate::apoio::*;
use crate::bibliotecas::{boneco::Montagem, donos::Donos, estado::*, pecas::ModelPart, pose::Pose};
use crate::jogo::{Id, roda};
use std::cell::RefCell;
use std::rc::Rc;

type Passo = Rc<dyn Fn() -> J<()>>;
thread_local! {
    static MOLDES: RefCell<Vec<Passo>> = const { RefCell::new(vec![]) };
    static CAMADAS: RefCell<Vec<Passo>> = const { RefCell::new(vec![]) };
}
/// Refaz os modelos e as camadas, como o Minecraft ao carregar os recursos. `tipos` são as criaturas do
/// jogo; volta quem ganhou camada: `wide` e `slim` são os dois corpos do jogador.
pub fn monta(tipos: &[String]) -> Vec<String> {
    let todos = |v: &'static std::thread::LocalKey<RefCell<Vec<Passo>>>| v.with(|v| v.borrow().clone()).into_iter().for_each(|f| roda(f()));
    roda(Donos::comeca(Lista::nova(tipos.to_vec())));
    todos(&MOLDES);
    //@moldes
    todos(&CAMADAS);
    //@fabric
    match Donos::enfeitados() {
        Ok(v) => v.itens().into_iter().collect(),
        Err(e) => {
            roda(Err(e));
            vec![]
        }
    }
}
//@neoforge

/// A posição, o giro e a escala de uma parte.
pub type P9 = [f32; 9];
/// O dono das camadas neste quadro. A ordem dos números e das respostas é a de `Montagem.preenche`.
pub struct Quadro {
    pub id: i32,
    pub pose: Pose,
    pub numeros: [f32; 9],
    pub respostas: [bool; 4],
    pub invisivel: bool,
    /// Como o Java guarda: a dos blocos nos bits de baixo e a do céu a partir do 16.
    pub luz: i32,
    /// Só em quem tem corpo de gente, na ordem de `Montagem.monta`.
    pub partes: Option<[Option<P9>; 12]>,
    //@veste campo
}
/// Uma árvore de peças para desenhar, já na pose deste quadro.
pub struct Desenho {
    pub raiz: Rc<ModelPart>,
    /// O que o mod fez na `PoseStack`; veja `PoseStack.passos`.
    pub passos: Vec<Vec<f32>>,
    pub imagem: Id,
    pub aceso: bool,
    pub encantado: bool,
    pub luz: i32,
    pub cor: u32,
}

/// Onde cada parte fica em um corpo parado.
fn parada(i: usize) -> P9 {
    let (x, y) = match i {
        4 => (-5.0, 2.0),
        6 => (5.0, 2.0),
        8 => (-1.9, 12.0),
        10 => (1.9, 12.0),
        _ => (0.0, 0.0),
    };
    [x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]
}
fn estado(q: &Quadro, jogador: bool) -> J<Rc<dyn LivingEntityRenderStateDyn>> {
    let (f, b) = (Vetor::de(q.numeros.to_vec()), Vetor::de(q.respostas.to_vec()));
    macro_rules! comum {
        ($s:ident) => {{
            *$s.is_invisible.borrow_mut() = q.invisivel;
            *$s.light_coords.borrow_mut() = q.luz;
            Montagem::preenche($s.clone(), q.pose, f, b)?;
            Ok($s)
        }};
    }
    if jogador {
        let s = AvatarRenderState::novo();
        *s.id.borrow_mut() = q.id;
        Montagem::em_gente(s.clone(), q.pose);
        //@veste poe
        comum!(s)
    } else if q.partes.is_some() {
        let s = HumanoidRenderState::novo();
        Montagem::em_gente(s.clone(), q.pose);
        //@veste poe
        comum!(s)
    } else {
        let s = LivingEntityRenderState::novo();
        comum!(s)
    }
}
/// Desenha as camadas de `dono`. Uma camada que falha não desenha nada, e as outras seguem.
pub fn desenha(dono: &str, q: &Quadro, cada: &mut dyn FnMut(Desenho) -> J<()>) {
    let jogador = matches!(dono, "wide" | "slim");
    let partes = q.partes.iter().flat_map(|p| p.iter().enumerate()).flat_map(|(i, p)| [p.unwrap_or(parada(i)), parada(i)]).flatten().collect();
    let feito = Donos::olha(dono.to_string(), jogador, Vetor::de(partes)).and_then(|_| {
        // todas as camadas recebem o mesmo estado, e o que uma muda nele a seguinte vê
        let (estado, mut pedidos) = (estado(q, jogador)?, vec![]);
        for i in 0..Donos::quantas(dono.to_string())? {
            roda(Donos::pede(dono.to_string(), i, estado.clone(), q.luz).map(|l| pedidos.extend(l.itens())));
        }
        for p in Donos::ordena(Lista::nova(pedidos))?.itens() {
            roda((|| {
                Donos::anima(p.clone())?;
                let (Some(raiz), Some(tipo)) = (p.parte.borrow().clone(), p.tipo.borrow().clone()) else { return Ok(()) };
                let passos = p.passos.borrow().iter().flat_map(|l| l.itens()).map(|v| v.0.borrow().clone()).collect();
                let argb = *p.cor_.borrow() as u32;
                // o jogo descarta o que é quase transparente
                if argb >> 24 < 26 {
                    return Ok(());
                }
                let mut cor = argb & 0xFF_FFFF;
                // a imagem de quem se feriu fica avermelhada: a linha 3 da textura de cobertura
                if *p.ferido.borrow() >> 16 == 3 && !tipo.aceso {
                    let menos = |c: u32| (c as f32 * 0.7).round() as u32;
                    cor = cor & 0xFF_0000 | menos(cor >> 8 & 0xFF) << 8 | menos(cor & 0xFF);
                }
                cada(Desenho { raiz, passos, imagem: tipo.imagem.clone(), aceso: tipo.aceso, encantado: tipo.encantado, luz: *p.luz.borrow(), cor })
            })());
        }
        Ok(())
    });
    roda(feito);
    roda(Donos::olha(dono.to_string(), jogador, Vetor::de(vec![])));
}
