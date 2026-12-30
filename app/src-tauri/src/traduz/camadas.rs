//! Modelos e camadas do mod: as classes que estendem `EntityModel` ou `RenderLayer`. No Java elas são
//! genéricas, e o estado e o modelo mudam de tipo em cada uma. Aqui, como o próprio Java faz ao compilar,
//! cada variável de tipo vira o limite dela, e uma ponte recebe o estado comum e o entrega com o tipo certo.
use super::java::*;
use super::mixins::{anda, curto, tipo, PONTE};
use std::collections::HashMap;

const CAMADA: &str = "net.minecraft.client.renderer.entity.layers.RenderLayer";
const MODELOS: &[&str] = &["net.minecraft.client.model.Model", MODELO, "net.minecraft.client.model.HumanoidModel", "net.minecraft.client.model.player.PlayerModel"];
const MODELO: &str = "net.minecraft.client.model.EntityModel";
const ESTADO: &str = "net.minecraft.client.renderer.entity.state.EntityRenderState";
const PILHA: &str = "com.mojang.blaze3d.vertex.PoseStack";
const COLETOR: &str = "net.minecraft.client.renderer.SubmitNodeCollector";

#[derive(Clone, PartialEq)]
enum Base {
    Modelo,
    /// O tipo do corpo que a camada enfeita, e os parâmetros da classe que o escreveu.
    Camada(TipoJ, Vec<String>),
}

fn todas(c: &mut Classe, f: &mut dyn FnMut(&mut Classe)) {
    f(c);
    c.internas.iter_mut().for_each(|c| todas(c, f));
}

/// Ajeita as classes do mod antes do tradutor.
pub fn prepara(arqs: &mut [Arquivo]) {
    let mut bases: HashMap<String, Base> = HashMap::new();
    loop {
        let antes = bases.len();
        for a in arqs.iter_mut() {
            let imports = a.imports.clone();
            for c in &mut a.classes {
                todas(c, &mut |c| {
                    let Some(m) = c.mae.as_ref().filter(|_| !bases.contains_key(&c.nome)) else { return };
                    let de_fora = imports.iter().find(|i| curto(i) == curto(&m.nome)).map_or(m.nome.as_str(), |i| i);
                    let b = if de_fora == CAMADA {
                        Base::Camada(m.args.get(1).cloned().unwrap_or_else(|| tipo(MODELO)), c.parametros.clone())
                    } else if MODELOS.contains(&de_fora) {
                        Base::Modelo
                    } else {
                        match bases.get(curto(&m.nome)) {
                            // o corpo é o que esta classe escolheu para a variável da mãe
                            Some(Base::Camada(t, ps)) => match ps.iter().position(|p| *p == t.nome) {
                                Some(k) => Base::Camada(m.args.get(k).cloned().unwrap_or_else(|| tipo(MODELO)), c.parametros.clone()),
                                None => Base::Camada(t.clone(), vec![]),
                            },
                            Some(b) => b.clone(),
                            None => return,
                        }
                    };
                    bases.insert(c.nome.clone(), b);
                });
            }
        }
        if bases.len() == antes {
            break;
        }
    }
    for a in arqs {
        for c in &mut a.classes {
            todas(c, &mut |c| {
                if let Some(b) = bases.get(&c.nome) {
                    ajeita(c, b);
                }
            });
        }
    }
}

fn ajeita(c: &mut Classe, b: &Base) {
    let ps = std::mem::take(&mut c.parametros);
    let mut limites: Vec<TipoJ> = std::mem::take(&mut c.limites).into_iter().map(|l| l.unwrap_or_else(|| tipo("Object"))).collect();
    // `S extends T, T extends X`
    for _ in 0..limites.len() {
        let l = limites.clone();
        limites.iter_mut().for_each(|t| {
            if let Some(k) = ps.iter().position(|p| *p == t.nome) {
                *t = l[k].clone();
            }
        });
    }
    let apaga = |t: &mut TipoJ| apaga(t, &ps, &limites, &mut vec![]);
    c.generica = false;
    // o estado que a mãe escolheu, e que separa o método que troca o dela de outro com o mesmo nome
    let do_estado = c.mae.as_ref().and_then(|m| m.args.first()).cloned().map(|mut t| {
        apaga(&mut t);
        t.nome
    });
    c.mae.iter_mut().for_each(|m| m.args.clear());
    c.campos.iter_mut().for_each(|f| apaga(&mut f.tipo));
    let corpo = match b {
        Base::Camada(t, _) => {
            let mut t = t.clone();
            apaga(&mut t);
            // `?`
            Some(if t.nome.starts_with('?') { tipo(MODELO) } else { t })
        }
        Base::Modelo => None,
    };
    for m in &mut c.metodos {
        m.params.iter_mut().map(|p| &mut p.0).chain([&mut m.volta]).for_each(apaga);
        for s in m.corpo.iter_mut().flatten() {
            if !ps.is_empty() {
                tipos(s, &apaga);
            }
            if let Some(t) = &corpo {
                anda(s, &mut |e| {
                    if matches!(e, E::Chama(d, n, v) if n == "getParentModel" && v.is_empty() && d.as_deref().is_none_or(|d| *d == E::Este)) {
                        *e = E::Cast(t.clone(), Box::new(E::Chama(Some(Box::new(E::Este)), format!("{PONTE}pai"), vec![])));
                    }
                });
            }
        }
    }
    let (metodo, nome, params, k): (_, _, &[&str], _) = match b {
        Base::Modelo => ("setupAnim", "anima", &[ESTADO], 0),
        Base::Camada(..) => ("submit", "desenha", &[PILHA, COLETOR, "int", ESTADO, "float", "float"], 3),
    };
    let ms: Vec<&Metodo> = c.metodos.iter().filter(|m| m.nome == metodo && m.params.len() == params.len() && !m.estatico && m.corpo.is_some()).collect();
    let certo = |m: &&&Metodo| do_estado.as_ref().is_some_and(|t| curto(t) == curto(&m.params[k].0.nome));
    let Some(m) = ms.iter().find(certo).or(ms.first()) else { return };
    let varios = ms.len() > 1 && !ms.iter().any(|m| certo(&m));
    let args = (0..params.len()).map(|i| E::Nome(format!("p{i}"))).map(|e| if e == E::Nome(format!("p{k}")) { E::Cast(m.params[k].0.clone(), Box::new(e)) } else { e }).collect();
    let corpo = vec![if varios { S::Fora(format!("mais de um {metodo}, e não sei qual o jogo chama")) } else { S::Expr(E::Chama(Some(Box::new(E::Este)), metodo.into(), args)) }];
    c.metodos.push(Metodo { nome: format!("{PONTE}{nome}"), generico: false, volta: tipo("void"), params: params.iter().enumerate().map(|(i, t)| (tipo(t), format!("p{i}"))).collect(), estatico: false, privado: false, varia: false, corpo: Some(corpo) });
}

/// As coleções e funções do Java, que no tradutor continuam genéricas.
const GENERICAS: &[&str] = &["Iterable", "Iterator", "Collection", "List", "ArrayList", "LinkedList", "Set", "HashSet", "LinkedHashSet", "TreeSet", "Map", "HashMap", "LinkedHashMap", "TreeMap", "Entry", "Deque", "ArrayDeque", "Queue", "Optional", "Supplier", "Consumer", "BiConsumer", "Function", "BiFunction", "Predicate", "BiPredicate", "UnaryOperator", "BinaryOperator", "Stream"];
/// Cada variável de tipo vira o limite dela. `dentro` são as que já viraram até aqui: em `T extends List<T>`, o
/// `T` de dentro é só um objeto.
fn apaga(t: &mut TipoJ, ps: &[String], limites: &[TipoJ], dentro: &mut Vec<usize>) {
    let k = ps.iter().position(|p| *p == t.nome);
    if let Some(k) = k {
        if dentro.contains(&k) || dentro.len() > 3 {
            *t = TipoJ { dims: t.dims, ..tipo("Object") };
            return;
        }
        *t = TipoJ { dims: t.dims, ..limites[k].clone() };
        dentro.push(k);
    }
    if !GENERICAS.contains(&curto(&t.nome)) {
        t.args.retain(|x| !ps.contains(&x.nome));
    }
    t.args.iter_mut().for_each(|x| apaga(x, ps, limites, dentro));
    if k.is_some() {
        dentro.pop();
    }
}

/// Passa por todos os tipos escritos em um comando.
fn tipos(s: &mut S, f: &dyn Fn(&mut TipoJ)) {
    anda(s, &mut |e| match e {
        E::Cast(t, _) | E::Eh(_, t, _) | E::Abre(_, t, _) | E::Novo(t, ..) | E::NovoVetor(t, ..) => f(t),
        E::Lambda(_, s) => locais(s, f),
        _ => {}
    });
    locais(s, f);
}
fn locais(s: &mut S, f: &dyn Fn(&mut TipoJ)) {
    match s {
        S::Local(t, ..) => f(t),
        S::Bloco(v) => v.iter_mut().for_each(|s| locais(s, f)),
        S::Se(_, a, b) => [Some(a), b.as_mut()].into_iter().flatten().for_each(|s| locais(s, f)),
        S::Enquanto(_, b) | S::Faz(b, _) | S::Rotulo(_, b) => locais(b, f),
        S::Cada(t, _, _, b) => {
            f(t);
            locais(b, f);
        }
        S::Para(a, _, _, b) => {
            a.iter_mut().for_each(|s| locais(s, f));
            locais(b, f);
        }
        S::Tenta(a, b, p, c) => a.iter_mut().chain(b).chain(p.iter_mut().flat_map(|p| &mut p.corpo)).chain(c.iter_mut().flatten()).for_each(|s| locais(s, f)),
        S::Escolhe(_, c) => c.iter_mut().flat_map(|c| &mut c.corpo).for_each(|s| locais(s, f)),
        _ => {}
    }
}
