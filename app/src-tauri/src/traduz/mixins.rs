//! Mixins: o código que o mod enfia nos métodos do Minecraft. O Horizon não tem esses métodos, mas avisa
//! o mod nos mesmos momentos. Aqui, o `@Inject` que cai num momento desses vira um método comum, que recebe
//! o objeto do jogo como primeiro parâmetro. O resto é recusado com o motivo.
use super::java::*;
use super::R;
use std::collections::HashMap;

/// O momento do jogo em que o Horizon chama o mod.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hora {
    AntesDoTique,
    DepoisDoTique,
    Hud,
    /// Uma tela do jogo, pelo nome dela em `jogo.rs`.
    Tela(&'static str),
    /// Todo modelo com corpo de gente.
    Boneco,
    Jogador,
}
use Hora::*;

struct Alvo {
    metodo: &'static str,
    /// `HEAD` ou `TAIL`. `RETURN` vale como `TAIL` nos métodos que só têm uma saída.
    onde: &'static [&'static str],
    params: &'static [&'static str],
    hora: Hora,
}
const FIM: &[&str] = &["TAIL", "RETURN"];
const PINCEL: &str = "net.minecraft.client.gui.GuiGraphicsExtractor";
const TELA: &str = "net.minecraft.client.gui.screens.Screen";
const JOGADOR: &str = "net.minecraft.client.model.player.PlayerModel";
const BONECO: &str = "net.minecraft.client.model.HumanoidModel";
const ESTADO: &str = "net.minecraft.client.renderer.entity.state.AvatarRenderState";
const GENTE: &str = "net.minecraft.client.renderer.entity.state.HumanoidRenderState";
const JANELAS: &str = "net.fabricmc.fabric.api.client.screen.v1.Screens";

/// A classe do jogo, o tipo com que o mod convertido a vê e os métodos com um momento igual no Horizon.
const ALVOS: &[(&str, &str, &[Alvo])] = &[
    ("net.minecraft.client.Minecraft", "net.minecraft.client.Minecraft", &[Alvo { metodo: "tick", onde: &["HEAD"], params: &[], hora: AntesDoTique }, Alvo { metodo: "tick", onde: FIM, params: &[], hora: DepoisDoTique }]),
    ("net.minecraft.client.gui.Hud", "net.minecraft.client.gui.Hud", &[Alvo { metodo: "extractRenderState", onde: &["TAIL"], params: &[PINCEL], hora: Hud }]),
    ("net.minecraft.client.gui.screens.TitleScreen", TELA, &[Alvo { metodo: "init", onde: FIM, params: &[], hora: Tela("title") }]),
    ("net.minecraft.client.gui.screens.PauseScreen", TELA, &[Alvo { metodo: "init", onde: FIM, params: &[], hora: Tela("paused") }]),
    (BONECO, BONECO, &[Alvo { metodo: "setupAnim", onde: FIM, params: &[GENTE], hora: Boneco }]),
    (JOGADOR, JOGADOR, &[Alvo { metodo: "setupAnim", onde: FIM, params: &[ESTADO], hora: Jogador }]),
];

pub struct Gancho {
    pub classe: String,
    /// O método do mod, para o relatório e para os avisos.
    pub metodo: String,
    /// O método que o JRUST escreveu em volta dele, sempre com os mesmos parâmetros.
    pub ponte: String,
    pub hora: Hora,
}
#[derive(Default)]
pub struct Mixins {
    pub ganchos: Vec<Gancho>,
    pub classes: Vec<String>,
    /// Por classe.
    pub avisos: HashMap<String, Vec<String>>,
    /// `classe.metodo: motivo` do que o jogo chamaria e o mod convertido não tem.
    pub faltam: Vec<String>,
}
pub const PONTE: &str = "gancho$";

/// As classes que os arquivos `*.mixins.json` do pacote ligam na janela do jogo. `None` se algum não abre.
pub fn da_lista(jsons: &[String]) -> Option<Vec<String>> {
    let mut o = vec![];
    for j in jsons {
        let v: serde_json::Value = serde_json::from_str(j.trim_start_matches('\u{feff}')).ok()?;
        let p = v["package"].as_str().unwrap_or("");
        o.extend(["mixins", "client"].iter().flat_map(|k| v[k].as_array().into_iter().flatten()).filter_map(|x| x.as_str()).map(|x| format!("{p}.{x}").trim_start_matches('.').to_string()));
    }
    Some(o)
}

pub fn tipo(n: &str) -> TipoJ {
    TipoJ { nome: n.into(), args: vec![], dims: 0 }
}
pub fn curto(n: &str) -> &str {
    n.rsplit('.').next().unwrap_or(n)
}
fn inteiro(imports: &[String], n: &str) -> String {
    imports.iter().find(|i| curto(i) == n).cloned().unwrap_or_else(|| n.into())
}

impl Mixins {
    /// O que liga cada mixin ao jogo quando o mod começa. `chama` escreve a chamada de um método estático.
    pub fn liga(&self, chama: impl Fn(&str, &str, &str) -> R<String>) -> String {
        let mut o = String::new();
        let mut falta = |m: String| o += &format!("jogo::roda(Err(apoio::nao_convertido({m:?})));\n    ");
        self.faltam.iter().cloned().for_each(&mut falta);
        let mut certos = vec![];
        for g in &self.ganchos {
            let args = match g.hora {
                AntesDoTique | DepoisDoTique => "jogo::Jogo",
                Hud => "(), g",
                Tela(_) => "e.0",
                Boneco | Jogador => "m, s",
            };
            match chama(&g.classe, &g.ponte, args) {
                Ok(c) => certos.push(match g.hora {
                    AntesDoTique => format!("eventos.em_cabeca(std::rc::Rc::new(|| {c}));"),
                    DepoisDoTique => format!("eventos.em_tique(std::rc::Rc::new(|_| {c}));"),
                    Hud => format!("eventos.em_hud(std::rc::Rc::new(|g| {c}));"),
                    Tela(t) => format!("eventos.em_tela(std::rc::Rc::new(|e| if e.0.nativa() == Some({t:?}) {{ {c} }} else {{ Ok(()) }}));"),
                    Boneco => format!("bonecos::em_modelo(false, std::rc::Rc::new(|m, s| {c}));"),
                    Jogador => format!("bonecos::em_modelo(true, std::rc::Rc::new(|m, s| {c}));"),
                }),
                Err(e) => falta(format!("{}.{}: {e}", g.classe, g.metodo)),
            }
        }
        certos.iter().for_each(|c| o += &format!("{c}\n    "));
        o
    }
    pub fn com_bonecos(&self) -> bool {
        self.ganchos.iter().any(|g| matches!(g.hora, Boneco | Jogador))
    }
    pub fn com_hud(&self) -> bool {
        self.ganchos.iter().any(|g| g.hora == Hud)
    }
}

/// Troca os `@Mixin` do mod por classes comuns.
pub fn prepara(arqs: &mut [Arquivo], lista: Option<&[String]>) -> Mixins {
    let mut m = Mixins::default();
    for a in arqs {
        for c in &mut a.classes {
            if let Some(x) = c.mixin.take() {
                let fqn = if a.pacote.is_empty() { c.nome.clone() } else { format!("{}.{}", a.pacote, c.nome) };
                m.classes.push(fqn.clone());
                let ligado = lista.is_none_or(|l| l.contains(&fqn));
                classe(c, *x, &fqn, &mut a.imports, ligado, &mut m);
            }
        }
    }
    m
}

fn classe(c: &mut Classe, x: Mixin, fqn: &str, imports: &mut Vec<String>, ligado: bool, m: &mut Mixins) {
    let alvos: Vec<String> = x.alvos.iter().filter_map(|a| match a {
        Valor::Classe(n) => Some(inteiro(imports, n)),
        Valor::Txt(n) => Some(n.replace('/', ".")),
        _ => None,
    }).collect();
    let alvo = match &alvos[..] {
        [a] => ALVOS.iter().find(|x| x.0 == a),
        _ => None,
    };
    let nome = alvos.iter().map(|a| curto(a)).collect::<Vec<_>>().join(" e ");
    let mut avisos = vec![];
    for i in std::mem::take(&mut c.interfaces) {
        avisos.push(format!("no Java, {nome} passa a ser também {}; aqui não", i.nome));
    }
    if !ligado {
        avisos.push("a lista de mixins do pacote não traz esta classe, e o jogo não a usa".into());
    }
    if c.metodos.iter().zip(&x.metodos).any(|(_, n)| n.iter().any(|n| n.nome == "Inject")) && alvo.is_some_and(|a| a.0 == BONECO) {
        avisos.push("no jogo, a mudança entra depois da animação própria de cada mob, e no Java entra antes".into());
    }
    (c.mae, c.generica, c.parametros, c.abstrata, c.interna, c.especie) = (None, false, vec![], false, false, Especie::Classe);

    let texto = format!("{c:?}");
    let mut este = "este".to_string();
    while texto.contains(&format!("{este:?}")) {
        este.push('_');
    }
    let do_jogo = |n: &[Nota]| n.iter().any(|n| n.nome == "Shadow");
    let proprios: Vec<(String, bool)> = c.metodos.iter().zip(&x.metodos).filter(|(_, n)| !do_jogo(n)).map(|(m, _)| (m.nome.clone(), m.estatico)).collect();
    let guardados: Vec<String> = c.campos.iter().filter(|f| !f.estatico && !x.sombras.contains(&f.nome)).map(|f| f.nome.clone()).collect();
    c.campos.retain(|f| f.estatico && !x.sombras.contains(&f.nome));
    for t in ["net.minecraft.client.model.Montagem", ESTADO, JOGADOR].iter().filter(|_| alvo.is_some_and(|a| a.1 == BONECO || a.1 == JOGADOR)) {
        imports.push(t.to_string());
    }

    let mut pontes = vec![];
    for (mut me, notas) in std::mem::take(&mut c.metodos).into_iter().zip(x.metodos) {
        if me.nome.is_empty() || do_jogo(&notas) {
            continue;
        }
        let r = (|| -> R<()> {
            let inj = notas.iter().find(|n| n.nome == "Inject");
            if inj.is_none() && me.estatico && !notas.iter().any(|n| MUDAM.contains(&n.nome.as_str())) {
                return Ok(());
            }
            if let Some(n) = notas.iter().find(|n| MUDAM.contains(&n.nome.as_str())) {
                return Err(match n.nome.as_str() {
                    "Accessor" | "Invoker" => format!("lê o interior de {nome} com @{}, e o Horizon não tem essa classe", n.nome),
                    "Override" => format!("troca um método de {nome}, e o Horizon não tem essa classe"),
                    _ => format!("muda o meio de um método de {nome} com @{}, e o Horizon não tem esse método", n.nome),
                });
            }
            let Some(a) = alvo else {
                return Err(match alvos.len() {
                    0 | 1 => format!("muda {}, e o JRUST ainda não conhece um momento igual no Horizon", if nome.is_empty() { "uma classe" } else { &nome }),
                    _ => format!("muda várias classes do jogo de uma vez: {nome}"),
                });
            };
            let quando = inj.map(|n| momento(n, a, &nome)).transpose()?;
            if let Some(q) = &quando {
                let k = me.params.iter().position(|p| p.0.nome.starts_with("CallbackInfo")).ok_or("um @Inject sem CallbackInfo")?;
                if k + 1 < me.params.len() {
                    return Err("captura variáveis de dentro do método do jogo".into());
                }
                let ci = me.params.pop().unwrap().1;
                if format!("{:?}", me.corpo).contains(&format!("Nome({ci:?})")) {
                    return Err(format!("usa o CallbackInfo, para parar {nome}.{} ou trocar o resultado dele", q.metodo));
                }
                if !me.params.is_empty() && me.params.len() != q.params.len() {
                    return Err(format!("recebe outros parâmetros, diferentes dos de {nome}.{}", q.metodo));
                }
                me.params.iter_mut().zip(q.params).for_each(|(p, t)| p.0 = tipo(t));
                me.generico = false;
            }
            let mut erro = None;
            me.corpo.iter_mut().flatten().for_each(|s| anda(s, &mut |e| troca(e, a, &este, &proprios, &guardados, &mut erro)));
            if let Some(e) = erro {
                return Err(e);
            }
            me.params.insert(0, (tipo(a.1), este.clone()));
            me.estatico = true;
            if let Some(q) = quando.filter(|_| ligado) {
                let ponte = format!("{PONTE}{}", pontes.len());
                let ps: Vec<(TipoJ, String)> = std::iter::once((a.1, este.clone())).chain(q.params.iter().enumerate().map(|(i, t)| (*t, format!("p{i}")))).map(|(t, n)| (tipo(t), n)).collect();
                let args = ps.iter().take(me.params.len()).map(|p| E::Nome(p.1.clone())).collect();
                pontes.push(Metodo { nome: ponte.clone(), generico: false, volta: tipo("void"), params: ps, estatico: true, privado: false, varia: false, corpo: Some(vec![S::Expr(E::Chama(None, me.nome.clone(), args))]) });
                m.ganchos.push(Gancho { classe: fqn.into(), metodo: me.nome.clone(), ponte, hora: q.hora });
            }
            Ok(())
        })();
        if let Err(e) = r {
            if ligado && notas.iter().any(|n| n.nome == "Inject" || MUDAM[..MUDAM.len() - 2].contains(&n.nome.as_str())) {
                m.faltam.push(format!("{fqn}.{}: {e}", me.nome));
            }
            me = Metodo { estatico: true, params: vec![], generico: false, varia: false, volta: tipo("void"), corpo: Some(vec![S::Fora(e)]), ..me };
        }
        c.metodos.push(me);
    }
    c.metodos.extend(pontes);
    if !avisos.is_empty() {
        m.avisos.insert(fqn.into(), avisos);
    }
}

/// Anotações que mudam o jogo de um jeito que os ganchos do Horizon não cobrem. As duas últimas só leem.
const MUDAM: &[&str] = &[
    "Overwrite", "Redirect", "ModifyArg", "ModifyArgs", "ModifyConstant", "ModifyVariable", "ModifyReturnValue", "ModifyExpressionValue", "ModifyReceiver", "WrapOperation", "WrapWithCondition", "WrapMethod", "Override", "Accessor", "Invoker",
];

/// O momento do Horizon que faz o papel de um `@Inject`.
fn momento<'a>(n: &Nota, a: &'a (&str, &str, &[Alvo]), nome: &str) -> R<&'a Alvo> {
    let um = |v: &[Valor]| match v {
        [Valor::Txt(t)] => Some(t.clone()),
        _ => None,
    };
    let metodo = um(n.valores("method")).ok_or("entra em mais de um método do jogo")?;
    // `Lnet/x/Y;nome(...)V`, `nome(...)V`, `nome*` ou `nome`
    let curto = metodo.split('(').next().unwrap_or("");
    let curto = curto.rsplit(';').next().unwrap_or("").trim_end_matches('*');
    let at = match n.valores("at") {
        [Valor::Nota(x)] if x.args.iter().all(|a| a.0 == "value") => um(x.valores("value")),
        _ => None,
    };
    let at = at.filter(|_| n.valores("slice").is_empty()).ok_or_else(|| format!("entra no meio de {nome}.{curto}, e o Horizon não tem esse método"))?;
    if !a.2.iter().any(|x| x.metodo == curto) {
        return Err(format!("entra em {nome}.{curto}, e o JRUST ainda não conhece um momento igual no Horizon"));
    }
    a.2.iter().find(|x| x.metodo == curto && x.onde.contains(&at.as_str())).ok_or_else(|| format!("entra em {nome}.{curto} em {at}, e o Horizon só avisa em {}", a.2.iter().filter(|x| x.metodo == curto).map(|x| x.onde[0]).collect::<Vec<_>>().join(" e ")))
}

/// `this` vira o objeto que o jogo entrega.
fn troca(e: &mut E, a: &(&str, &str, &[Alvo]), este: &str, proprios: &[(String, bool)], guardados: &[String], erro: &mut Option<String>) {
    let eu = || E::Nome(este.to_string());
    let dono = |x: &Option<Box<E>>| x.as_deref().is_none_or(|x| *x == E::Este);
    match e {
        E::Cast(t, x) if (t.nome == "Object" || t.nome == curto(a.0) || t.nome == curto(a.1)) && so_este(x) => *e = eu(),
        E::Este => *e = eu(),
        E::Campo(x, n) if **x == E::Este && guardados.contains(n) => *erro = Some(format!("guarda {n} em cada {} do jogo", curto(a.0))),
        E::Ref(x, n) if **x == E::Este => *erro = Some(format!("usa this::{n} num mixin")),
        E::Chama(x, n, v) if dono(x) => match proprios.iter().find(|p| p.0 == *n) {
            Some((_, true)) => {}
            Some((_, false)) => {
                *x = None;
                v.insert(0, eu());
            }
            None if a.1 == TELA && n == "addRenderableWidget" && v.len() == 1 => {
                *x = Some(Box::new(E::Chama(Some(Box::new(E::Nome(JANELAS.into()))), "getWidgets".into(), vec![eu()])));
                *n = "add".into();
            }
            None => *x = Some(Box::new(eu())),
        },
        _ => {}
    }
}
fn so_este(e: &E) -> bool {
    match e {
        E::Este => true,
        E::Cast(_, x) => so_este(x),
        _ => false,
    }
}

/// Passa por todas as expressões de um comando, de fora para dentro.
pub fn anda(s: &mut S, f: &mut dyn FnMut(&mut E)) {
    match s {
        S::Bloco(v) => v.iter_mut().for_each(|s| anda(s, f)),
        S::Local(_, _, e) | S::Volta(e) => e.iter_mut().for_each(|e| anda_e(e, f)),
        S::Expr(e) | S::Rende(e) | S::Lanca(e) => anda_e(e, f),
        S::Se(e, a, b) => {
            anda_e(e, f);
            anda(a, f);
            b.iter_mut().for_each(|b| anda(b, f));
        }
        S::Enquanto(e, b) | S::Faz(b, e) | S::Cada(_, _, e, b) => {
            anda_e(e, f);
            anda(b, f);
        }
        S::Para(a, c, p, b) => {
            a.iter_mut().for_each(|s| anda(s, f));
            c.iter_mut().chain(p).for_each(|e| anda_e(e, f));
            anda(b, f);
        }
        S::Tenta(r, c, p, fim) => {
            r.iter_mut().chain(c).chain(p.iter_mut().flat_map(|p| &mut p.corpo)).chain(fim.iter_mut().flatten()).for_each(|s| anda(s, f));
        }
        S::Escolhe(e, c) => {
            anda_e(e, f);
            casos(c, f);
        }
        S::Rotulo(_, b) => anda(b, f),
        S::Quebra(_) | S::Segue(_) | S::Fora(_) => {}
    }
}
fn casos(c: &mut [Caso], f: &mut dyn FnMut(&mut E)) {
    for c in c {
        c.rotulos.iter_mut().for_each(|e| anda_e(e, f));
        c.corpo.iter_mut().for_each(|s| anda(s, f));
    }
}
fn anda_e(e: &mut E, f: &mut dyn FnMut(&mut E)) {
    f(e);
    match e {
        E::Campo(a, _) | E::Un(_, a) | E::Pos(_, a) | E::Cast(_, a) | E::Eh(a, ..) | E::Abre(a, ..) | E::Ref(a, _) => anda_e(a, f),
        E::Indice(a, b) | E::Bin(_, a, b) | E::Atrib(_, a, b) => {
            anda_e(a, f);
            anda_e(b, f);
        }
        E::Cond(a, b, c) => [a, b, c].into_iter().for_each(|e| anda_e(e, f)),
        E::Chama(a, _, v) => a.iter_mut().map(|a| &mut **a).chain(v).for_each(|e| anda_e(e, f)),
        E::Ctor(_, v) | E::Novo(_, v, _) => v.iter_mut().for_each(|e| anda_e(e, f)),
        E::NovoVetor(_, a, b) => a.iter_mut().chain(b.iter_mut().flatten()).for_each(|e| anda_e(e, f)),
        E::Lambda(_, s) => anda(s, f),
        E::Switch(a, c) => {
            anda_e(a, f);
            casos(c, f);
        }
        E::Int(_) | E::Long(_) | E::Real(..) | E::Char(_) | E::Txt(_) | E::Bool(_) | E::Nulo | E::Este | E::EsteDe(_) | E::Nome(_) | E::ClasseDe(_) => {}
    }
}
