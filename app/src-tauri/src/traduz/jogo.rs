//! Apoio das telas convertidas pelo JRUST Studio: o pedaço da interface do Minecraft que o mod usa,
//! escrito do zero em Rust. Não conversa com o jogo: quem liga os dois é `horizon.rs`. Licença MIT.
#![allow(dead_code, non_snake_case, clippy::all)]

use crate::apoio::*;
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

pub type Acao = Rc<dyn Fn() -> J<()>>;

// ---- o jogo ----

/// O que só o jogo de verdade sabe responder.
pub trait Motor {
    fn largura(&self, texto: &str) -> i32;
    fn quebra(&self, texto: &str, largura: i32) -> Vec<String>;
    fn traduz(&self, chave: &str, args: &[String]) -> String;
    /// Se há um mundo aberto.
    fn no_mundo(&self) -> bool;
    /// Se algo cobre a tela, como o carregamento.
    fn coberto(&self) -> bool;
    /// A pasta do jogo.
    fn pasta(&self) -> String {
        std::env::current_dir().map_or(".".into(), |p| p.to_string_lossy().into())
    }
    /// A versão de um mod carregado.
    fn versao_do_mod(&self, _id: &str) -> Option<String> {
        None
    }
    /// Milésimos de segundo de um relógio que só anda para a frente.
    fn agora(&self) -> i64 {
        thread_local!(static INI: std::time::Instant = std::time::Instant::now());
        INI.with(|i| i.elapsed().as_millis() as i64)
    }
    /// Pede para o jogo fechar, salvando o mundo. `false` quando ele não aceita.
    fn fecha(&self) -> bool {
        false
    }
    fn copia(&self, _texto: &str) {}
    fn cola(&self) -> String {
        String::new()
    }
}
/// Sem jogo por perto: letras de 6 pixels e textos sem tradução. Serve para testar.
pub struct SemJogo;
impl Motor for SemJogo {
    fn largura(&self, t: &str) -> i32 {
        t.chars().count() as i32 * 6
    }
    fn quebra(&self, t: &str, l: i32) -> Vec<String> {
        let (max, mut v) = ((l / 6).max(1) as usize, vec![]);
        for linha in t.split('\n') {
            let mut c: Vec<char> = linha.chars().collect();
            while c.len() > max {
                // quebra no último espaço que cabe; sem espaço, no meio da palavra
                let k = c[..=max].iter().rposition(|x| *x == ' ').filter(|k| *k > 0);
                v.push(c[..k.unwrap_or(max)].iter().collect());
                c.drain(..k.map_or(max, |k| k + 1));
            }
            v.push(c.into_iter().collect());
        }
        v
    }
    fn traduz(&self, chave: &str, args: &[String]) -> String {
        if args.is_empty() { chave.into() } else { format!("{chave}[{}]", args.join(", ")) }
    }
    fn no_mundo(&self) -> bool {
        false
    }
    fn coberto(&self) -> bool {
        false
    }
}

struct Estado {
    motor: Rc<dyn Motor>,
    tela: Option<Tela>,
    tamanho: (i32, i32),
    /// O mod trocou de tela, e o jogo ainda não sabe.
    trocou: bool,
    fila: Vec<Acao>,
    erros: Vec<Ex>,
    atalhos: Vec<Rc<Atalho>>,
    em_tela: Vec<Rc<dyn Fn(EvTela) -> J<()>>>,
    em_tique: Vec<Rc<dyn Fn(EvTique) -> J<()>>>,
    em_teclas: Vec<Rc<dyn Fn(EvTeclas) -> J<()>>>,
    em_cabeca: Vec<Rc<dyn Fn() -> J<()>>>,
    /// Um tique já começou, e o fim dele ainda não foi avisado.
    no_tique: bool,
    em_hud: Vec<Rc<dyn Fn(Pincel) -> J<()>>>,
    cliques: u32,
    texturas: Vec<(Id, i32, i32, Vec<u8>)>,
    avisos: Vec<(String, String)>,
    /// Quem recebeu o último clique e passa a ter o foco.
    clicada: Option<Peca>,
    /// A peça que o ponteiro está arrastando.
    presa: Option<Peca>,
    /// Quando, com que botão e em que tela foi o último clique que alguém recebeu.
    ultimo: Option<(i64, i32, Weak<dyn TelaV>)>,
    /// `getLastInputType`: o teclado foi o último a mexer na tela.
    teclado: bool,
    /// Onde o ponteiro está, e onde estava quando o teclado passou a valer.
    ponteiro: [i32; 2],
    ancora: [i32; 2],
    /// O que o narrador ainda vai dizer.
    falas: Vec<String>,
}
thread_local! {
    static JOGO: RefCell<Estado> = RefCell::new(Estado {
        motor: Rc::new(SemJogo), tela: None, tamanho: (0, 0), trocou: false, fila: vec![], erros: vec![], atalhos: vec![],
        em_tela: vec![], em_tique: vec![], em_teclas: vec![], em_cabeca: vec![], no_tique: false, em_hud: vec![], cliques: 0,
        texturas: vec![], avisos: vec![], clicada: None, presa: None, ultimo: None, teclado: false, ponteiro: [0; 2], ancora: [0; 2], falas: vec![],
    });
}
fn com<X>(f: impl FnOnce(&mut Estado) -> X) -> X {
    JOGO.with(|j| f(&mut j.borrow_mut()))
}
fn motor() -> Rc<dyn Motor> {
    com(|e| e.motor.clone())
}
/// Usa `m` como jogo enquanto `f` roda.
pub fn com_motor<X>(m: Rc<dyn Motor>, f: impl FnOnce() -> X) -> X {
    struct Volta(Option<Rc<dyn Motor>>);
    impl Drop for Volta {
        fn drop(&mut self) {
            if let Some(m) = self.0.take() {
                com(|e| e.motor = m);
            }
        }
    }
    let _volta = Volta(Some(com(|e| std::mem::replace(&mut e.motor, m))));
    f()
}
/// No Java, um erro solto derruba o jogo. Aqui ele vai para uma lista, que o jogador vê como aviso.
pub fn roda(r: J<()>) {
    if let Err(e) = r {
        com(|j| j.erros.push(e));
    }
}
pub fn erros() -> Vec<Ex> {
    com(|e| std::mem::take(&mut e.erros))
}
/// Quantos botões foram apertados desde a última vez, para o som de clique.
pub fn cliques() -> u32 {
    com(|e| std::mem::take(&mut e.cliques))
}

/// `Minecraft`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jogo;
impl Jogo {
    pub fn mundo(&self) -> Option<Mundo> {
        motor().no_mundo().then_some(Mundo)
    }
    /// `stop`: o jogo fecha depois deste tique.
    pub fn fecha(&self) {
        if !motor().fecha() {
            roda(Err(Ex::nova("java.lang.IllegalStateException", Some("o jogo não aceitou fechar".into()))));
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mundo;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cobertura;

/// `Gui`: quem troca de tela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gui;
impl Gui {
    pub fn tela(&self) -> Option<Tela> {
        com(|e| e.tela.clone())
    }
    pub fn cobertura(&self) -> Option<Cobertura> {
        motor().coberto().then_some(Cobertura)
    }
    pub fn abre(&self, t: Option<Tela>) -> J<()> {
        if let Some(a) = self.tela() {
            a.saiu()?;
        } else {
            // quem estava jogando usava o mouse
            com(|e| e.teclado = false);
        }
        // fora de um mundo, sem tela é a tela inicial
        let t = t.or_else(|| (!motor().no_mundo()).then(|| Nativa::nova("title") as Tela));
        com(|e| (e.tela, e.trocou, e.presa) = (t.clone(), true, None));
        match t {
            Some(t) if t.nativa().is_none() => prepara(&t),
            _ => Ok(()),
        }
    }
}
/// `Screen.init(largura, altura)`.
fn prepara(t: &Tela) -> J<()> {
    let b = t.base();
    *b.eu.borrow_mut() = Some(Rc::downgrade(t));
    let (l, a) = com(|e| e.tamanho);
    (*b.width.borrow_mut(), *b.height.borrow_mut()) = (l, a);
    b.refaz()?;
    // ao abrir, a tela inteira de uma vez; depois, dois segundos de silêncio
    fala_da_tela(t, false, Por::Jogo)?;
    b.calada.set(if com(|e| e.teclado) { i64::MAX } else { milis() + 2000 });
    Ok(())
}

// ---- narrador ----

/// `NarrationTrigger`: o que mexeu na tela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Por {
    Jogo,
    Mouse,
    Teclado,
}
/// `ScreenNarrationCollector`: por tipo e profundidade, o texto, a vez em que apareceu e se já foi dito.
#[derive(Default)]
struct Falas {
    vez: Cell<i64>,
    v: RefCell<std::collections::BTreeMap<(usize, usize), (String, i64, bool)>>,
}
/// `NarrationElementOutput`.
#[derive(Clone)]
pub struct Narracao(Rc<Falas>, usize, Por);
impl Narracao {
    /// `add`: 0 é o título, 1 a posição, 2 a dica e 3 o uso.
    pub fn poe(&self, tipo: usize, texto: String) {
        let vez = self.0.vez.get();
        let mut v = self.0.v.borrow_mut();
        let x = v.entry((tipo, self.1)).or_insert((String::new(), -1, false));
        let dito = x.2 && x.0 == texto && x.1 + 1 >= vez;
        *x = (texto, vez, dito);
    }
    fn chave(&self, tipo: usize, k: &str, a: &[i32]) {
        self.poe(tipo, Componente::chave(k, a.iter().map(|n| Componente::letra(&n.to_string())).collect()).puro());
    }
    /// `nest`.
    fn dentro(&self) -> Narracao {
        Narracao(self.0.clone(), self.1 + 1, self.2)
    }
}
/// `NarrationPriority.of`: 2 com o foco, 1 embaixo do mouse, 0 nenhum.
fn prioridade(foco: bool, sobre: bool, por: Por) -> u8 {
    match (foco, sobre) {
        (_, false) if por == Por::Mouse => 0,
        (true, _) => 2,
        (_, s) => s as u8,
    }
}
/// `Screen.findNarratableWidget`.
fn acha_falada(v: &[Peca], ultima: Option<&Peca>, por: Por) -> J<Option<(usize, u8)>> {
    let (mut melhor, mut reserva) = (None::<(usize, u8)>, None);
    for (i, p) in v.iter().enumerate() {
        match p.clone().importa(por)? {
            2 if ultima.is_none_or(|u| **u != **p) => return Ok(Some((i, 2))),
            2 => reserva = Some((i, 2)),
            n if n > melhor.map_or(0, |m| m.1) => melhor = Some((i, n)),
            _ => {}
        }
    }
    Ok(melhor.or(reserva))
}
/// `AbstractWidget.updateNarration`.
fn fala_da_peca(p: &Peca, o: Narracao) -> J<()> {
    p.clone().fala(o.clone())?;
    if let Some(d) = &*p.base().dica.borrow() {
        o.poe(2, d.puro());
    }
    Ok(())
}
/// `Screen.runNarration`. Com `so_novo`, só o que mudou desde a última vez.
fn fala_da_tela(t: &Tela, so_novo: bool, por: Por) -> J<()> {
    let b = t.base();
    let f = b.falas.clone();
    f.vez.set(f.vez.get() + 1);
    let o = Narracao(f.clone(), 0, por);
    o.poe(0, t.clone().falado()?.puro());
    let v: Vec<Peca> = b.pecas().into_iter().filter(|p| p.base().ativa()).collect();
    let ultima = b.ultima.borrow().clone().filter(|_| por != Por::Teclado);
    match acha_falada(&v, ultima.as_ref(), por)? {
        Some((i, n)) => {
            if n == 2 {
                *b.ultima.borrow_mut() = Some(v[i].clone());
            }
            if v.len() > 1 {
                o.chave(1, "narrator.position.screen", &[i as i32 + 1, v.len() as i32]);
                if n == 2 {
                    o.chave(3, "narration.component_list.usage", &[]);
                }
            }
            fala_da_peca(&v[i], o.dentro())?;
        }
        None => o.chave(3, "narrator.screen.usage", &[]),
    }
    let vez = f.vez.get();
    let mut ditas = vec![];
    for (t, q, dito) in f.v.borrow_mut().values_mut() {
        if *q == vez && !(so_novo && *dito) {
            *dito = true;
            ditas.push(t.clone());
        }
    }
    let texto = ditas.join(". ");
    if !texto.is_empty() {
        com(|e| e.falas.push(texto));
    }
    Ok(())
}
/// `Screen.scheduleNarration`: daqui a `ms`. `ja` acaba com o silêncio de quando a tela abriu.
fn agenda_fala(ms: i64, ja: bool, por: Por) {
    if let Some(t) = Gui.tela().filter(|t| t.nativa().is_none()) {
        let b = t.base();
        b.proxima.set((milis() + ms, por));
        if ja {
            b.calada.set(i64::MIN);
        }
    }
}
/// O que o narrador tem a dizer agora.
pub fn falas() -> Vec<String> {
    com(|e| std::mem::take(&mut e.falas))
}

pub fn em_segundo_plano(a: Acao) {
    com(|e| e.fila.push(a));
}
/// `CompletableFuture`: o trabalho entra na fila do próximo tique, porque o código convertido roda
/// numa linha de execução só.
pub struct Futuro<T>(Rc<RefCell<(Option<Result<T, Ex>>, Vec<Rc<dyn Fn(Option<T>, Option<Ex>) -> J<()>>>)>>);
impl<T: Clone + 'static> Futuro<T> {
    pub fn novo(f: Rc<dyn Fn() -> J<T>>) -> Self {
        let eu = Futuro(Rc::new(RefCell::new((None, vec![]))));
        let e = eu.0.clone();
        em_segundo_plano(Rc::new(move || {
            let r = f();
            if let Err(x) = &r {
                // o que o tradutor não levou não é um erro que o mod saiba tratar
                if x.eh(NAO_CONVERTIDO) {
                    return Err(x.clone());
                }
            }
            let r = r.map_err(|x| Ex::por("java.util.concurrent.CompletionException", x));
            let v = {
                let mut e = e.borrow_mut();
                e.0 = Some(r.clone());
                std::mem::take(&mut e.1)
            };
            // no Java, o último a pedir recebe primeiro, e o erro de um não chega aos outros
            v.iter().rev().for_each(|g| roda(g(r.clone().ok(), r.clone().err())));
            Ok(())
        }));
        eu
    }
    /// `whenComplete`.
    pub fn quando(&self, g: Rc<dyn Fn(Option<T>, Option<Ex>) -> J<()>>) {
        let pronto = self.0.borrow().0.clone();
        match pronto {
            Some(r) => em_segundo_plano(Rc::new(move || g(r.clone().ok(), r.clone().err()))),
            None => self.0.borrow_mut().1.push(g),
        }
    }
}
/// `FMLPaths.GAMEDIR`.
pub fn pasta_do_jogo() -> Caminho {
    Caminho::de(&motor().pasta()).unwrap_or_else(|_| Caminho::de("").unwrap())
}
/// Um mod carregado, visto por outro.
#[derive(Clone, Debug, PartialEq)]
pub struct Carregado {
    pub versao: String,
}
pub fn mod_carregado(id: &str) -> Option<Carregado> {
    motor().versao_do_mod(id).map(|versao| Carregado { versao })
}
/// `IConfigScreenFactory`: no Horizon nenhum mod oferece uma.
#[derive(Clone, Debug, PartialEq)]
pub enum Fabrica {}
impl Fabrica {
    pub fn cria(&self) -> Tela {
        match *self {}
    }
}
/// `TextureManager.register`: quem desenha manda a imagem para a placa de vídeo no próximo tique.
pub fn textura(id: Id, i: impl Pixels) {
    let (l, a, p) = i.pixels();
    com(|e| e.texturas.push((id, l, a, p)));
}
/// Uma imagem pronta: largura, altura e os pontos em RGBA.
pub trait Pixels {
    fn pixels(self) -> (i32, i32, Vec<u8>);
}
pub fn texturas() -> Vec<(Id, i32, i32, Vec<u8>)> {
    com(|e| std::mem::take(&mut e.texturas))
}
/// `SystemToast.add`.
pub fn aviso(t: &Componente, m: &Option<Componente>) {
    let x = (t.puro(), m.as_ref().map_or(String::new(), |m| m.puro()));
    com(|e| e.avisos.push(x));
}
pub fn avisos() -> Vec<(String, String)> {
    com(|e| std::mem::take(&mut e.avisos))
}
/// `Util.getMillis`.
pub fn milis() -> i64 {
    motor().agora()
}

// ---- textos ----

/// `Component`. Dos estilos, só a cor do texto inteiro.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Componente {
    Letra(Rc<str>),
    Chave(Rc<str>, Rc<[Componente]>),
    Junto(Rc<[Componente]>),
    Cor(i32, Rc<Componente>),
}
impl Componente {
    pub fn letra(t: &str) -> Self {
        Componente::Letra(t.into())
    }
    pub fn chave(k: &str, a: Vec<Componente>) -> Self {
        Componente::Chave(k.into(), a.into())
    }
    /// `CommonComponents.joinForNarration`.
    pub fn para_narrar(v: Vec<Componente>) -> Self {
        let mut r = vec![];
        for (i, x) in v.into_iter().enumerate() {
            if i > 0 {
                r.push(Self::letra(". "));
            }
            r.push(x);
        }
        Componente::Junto(r.into())
    }
    /// `getString()`.
    pub fn puro(&self) -> String {
        match self {
            Componente::Letra(t) => t.to_string(),
            Componente::Chave(k, a) => motor().traduz(k, &a.iter().map(|x| x.puro()).collect::<Vec<_>>()),
            Componente::Junto(v) => v.iter().map(|x| x.puro()).collect(),
            Componente::Cor(_, x) => x.puro(),
        }
    }
}
/// `FormattedCharSequence`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Frase(pub String, pub Option<i32>);

/// O que a fonte sabe medir e escrever.
pub trait Escrito {
    fn escrito(&self) -> String;
    /// A cor do próprio texto, que vale mais que a de quem desenha.
    fn cor(&self) -> Option<i32> {
        None
    }
}
impl Escrito for str {
    fn escrito(&self) -> String {
        self.into()
    }
}
impl Escrito for String {
    fn escrito(&self) -> String {
        self.clone()
    }
}
impl Escrito for Componente {
    fn escrito(&self) -> String {
        self.puro()
    }
    fn cor(&self) -> Option<i32> {
        if let Componente::Cor(c, _) = self { Some(*c) } else { None }
    }
}
impl Escrito for Frase {
    fn escrito(&self) -> String {
        self.0.clone()
    }
    fn cor(&self) -> Option<i32> {
        self.1
    }
}

/// `Font`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fonte;
impl Fonte {
    pub fn largura(&self, t: &(impl Escrito + ?Sized)) -> i32 {
        motor().largura(&t.escrito())
    }
    pub fn quebra(&self, t: &Componente, l: i32) -> Lista<Frase> {
        Lista::nova(motor().quebra(&t.puro(), l).into_iter().map(|x| Frase(x, t.cor())).collect())
    }
    /// `plainSubstrByWidth`.
    pub fn cabe(&self, t: &str, l: i32) -> String {
        cabe(t.chars(), l).into_iter().collect()
    }
}

/// O começo de `t` que cabe em `l` pixels.
fn cabe(t: impl Iterator<Item = char>, l: i32) -> Vec<char> {
    let m = motor();
    let mut r = String::new();
    for c in t {
        r.push(c);
        if m.largura(&r) > l {
            r.pop();
            break;
        }
    }
    r.chars().collect()
}

// ---- desenho ----

/// Um passo do desenho. As cores são ARGB, e os retângulos vão de um canto ao outro.
#[derive(Clone, Debug, PartialEq)]
pub enum Traco {
    Caixa([i32; 4], i32),
    Texto(String, [i32; 2], i32, bool),
    Corta([i32; 4]),
    Solta,
    /// Tudo o que veio antes fica borrado.
    Borra,
    /// O panorama do menu. O Horizon já desenha um atrás da tela.
    Panorama,
    /// O ponteiro está sobre um botão que funciona.
    Mao,
    /// O ponteiro está sobre um campo de texto.
    Escreve,
    Dica(String),
    /// Caixa e texto dentro de uma pose: a posição já vem pronta, e o texto, com o tamanho.
    CaixaF([f32; 4], i32),
    TextoF(String, [f32; 2], f32, i32, bool),
    /// Textura inteira ou parte dela: onde vai e de onde sai, de 0 a 1.
    Imagem(Id, [f32; 4], [f32; 4]),
}

/// `GuiGraphicsExtractor`: anota o desenho, que `horizon.rs` repete no jogo.
#[derive(Clone, Default)]
pub struct Pincel(Rc<RefCell<Vec<Traco>>>, Rc<RefCell<Vec<[i32; 4]>>>, Rc<RefCell<Vec<Pose>>>, Rc<Cell<(i32, i32, f32)>>);
/// Quanto a pose aumenta e desloca: x e y de cada um.
#[derive(Clone, Copy, PartialEq)]
struct Pose([f32; 2], [f32; 2]);
impl Pose {
    const NADA: Pose = Pose([1.0; 2], [0.0; 2]);
    fn ponto(&self, x: f32, y: f32) -> [f32; 2] {
        [x * self.0[0] + self.1[0], y * self.0[1] + self.1[1]]
    }
    fn caixa(&self, c: [i32; 4]) -> [f32; 4] {
        let ([a, b], [c, d]) = (self.ponto(c[0] as f32, c[1] as f32), self.ponto(c[2] as f32, c[3] as f32));
        [a, b, c, d]
    }
}
impl Pincel {
    /// Guarda onde está o ponteiro e em que parte do tique o jogo está.
    pub fn aponta(&self, x: i32, y: i32, parte: f32) {
        self.3.set((x, y, parte));
    }
    /// O desenho com `mouseX`, `mouseY` e `partialTicks`.
    pub fn quadro(&self) -> (Pincel, i32, i32, f32) {
        let (x, y, p) = self.3.get();
        (self.clone(), x, y, p)
    }
    /// A última pose é a que vale; a lista guarda as que esperam a volta.
    fn pose(&self) -> Pose {
        self.2.borrow().last().copied().unwrap_or(Pose::NADA)
    }
    fn muda_pose(&self, f: impl FnOnce(&mut Pose)) {
        let mut p = self.2.borrow_mut();
        if p.is_empty() {
            p.push(Pose::NADA);
        }
        f(p.last_mut().unwrap());
    }
    /// `pushMatrix`.
    pub fn guarda_pose(&self) {
        let p = self.pose();
        self.muda_pose(|_| {});
        self.2.borrow_mut().push(p);
    }
    /// `popMatrix`.
    pub fn volta_pose(&self) -> J<()> {
        let mut p = self.2.borrow_mut();
        if p.len() < 2 {
            return Err(Ex::nova("java.lang.IllegalStateException", Some("already at the bottom of the stack".into())));
        }
        p.pop();
        Ok(())
    }
    pub fn anda(&self, x: f32, y: f32) {
        self.muda_pose(|p| p.1 = p.ponto(x, y));
    }
    pub fn aumenta(&self, x: f32, y: f32) {
        self.muda_pose(|p| p.0 = [p.0[0] * x, p.0[1] * y]);
    }
    pub fn imagem(&self, id: Id, c: [i32; 4], uv: [f32; 4]) {
        self.poe(Traco::Imagem(id, self.pose().caixa(c), uv));
    }
    pub fn tracos(&self) -> Vec<Traco> {
        self.0.borrow().clone()
    }
    fn poe(&self, t: Traco) {
        self.0.borrow_mut().push(t);
    }
    pub fn caixa(&self, x0: i32, y0: i32, x1: i32, y1: i32, cor: i32) {
        let (c, p) = ([x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)], self.pose());
        self.poe(if p == Pose::NADA { Traco::Caixa(c, cor) } else { Traco::CaixaF(p.caixa(c), cor) });
    }
    /// `outline`: só a borda, por dentro.
    pub fn borda(&self, x: i32, y: i32, l: i32, a: i32, cor: i32) {
        self.caixa(x, y, x + l, y + 1, cor);
        self.caixa(x, y + a - 1, x + l, y + a, cor);
        self.caixa(x, y + 1, x + 1, y + a - 1, cor);
        self.caixa(x + l - 1, y + 1, x + l, y + a - 1, cor);
    }
    pub fn texto(&self, t: &(impl Escrito + ?Sized), x: i32, y: i32, cor: i32, sombra: bool) {
        // cor sem opacidade não desenha nada
        if (cor as u32) >> 24 == 0 {
            return;
        }
        let cor = t.cor().map_or(cor, |c| (cor & !0xff_ffff) | (c & 0xff_ffff));
        let p = self.pose();
        // a letra só cresce por igual: vale o aumento da largura
        self.poe(if p == Pose::NADA { Traco::Texto(t.escrito(), [x, y], cor, sombra) } else { Traco::TextoF(t.escrito(), p.ponto(x as f32, y as f32), p.0[0], cor, sombra) });
    }
    pub fn texto_no_meio(&self, t: &(impl Escrito + ?Sized), x: i32, y: i32, cor: i32) {
        self.texto(t, x - Fonte.largura(t) / 2, y, cor, true);
    }
    pub fn corta(&self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let c = self.pose().caixa([x0, y0, x1.max(x0), y1.max(y0)]).map(|x| x.floor() as i32);
        let mut c = c;
        // um corte dentro do outro só mostra o que os dois têm
        if let Some(f) = self.1.borrow().last() {
            c = [c[0].max(f[0]), c[1].max(f[1]), c[2].min(f[2]), c[3].min(f[3])];
            c = [c[0], c[1], c[2].max(c[0]), c[3].max(c[1])];
        }
        self.1.borrow_mut().push(c);
        self.poe(Traco::Corta(c));
    }
    pub fn solta(&self) -> J<()> {
        if self.1.borrow_mut().pop().is_none() {
            return Err(Ex::nova("java.lang.IllegalStateException", Some("Scissor stack underflow".into())));
        }
        self.poe(Traco::Solta);
        Ok(())
    }
    fn aparece(&self, x: i32, y: i32) -> bool {
        self.1.borrow().last().is_none_or(|c| dentro(*c, x, y))
    }
}
fn dentro(c: [i32; 4], x: i32, y: i32) -> bool {
    x >= c[0] && y >= c[1] && x < c[2] && y < c[3]
}

// ---- telas ----

pub type Tela = Rc<dyn TelaV>;
/// Os métodos de `Screen` que um mod pode trocar.
pub trait TelaV {
    fn base(&self) -> &TelaBase;
    /// O objeto como ele é, para o `instanceof`.
    fn qualquer(self: Rc<Self>) -> Rc<dyn Any>;
    /// O nome da tela, quando ela é do próprio jogo.
    fn nativa(&self) -> Option<&str> {
        None
    }
    fn init(self: Rc<Self>) -> J<()> {
        Ok(())
    }
    fn desenha(self: Rc<Self>, g: Pincel, mx: i32, my: i32, a: f32) -> J<()> {
        self.base().desenha(g, mx, my, a)
    }
    fn fundo(self: Rc<Self>, g: Pincel, mx: i32, my: i32, a: f32) -> J<()> {
        self.base().fundo(g, mx, my, a)
    }
    /// `getNarrationMessage`.
    fn falado(self: Rc<Self>) -> J<Componente> {
        Ok(self.base().title.clone())
    }
    fn rola(self: Rc<Self>, _x: f64, _y: f64, _dx: f64, _dy: f64) -> J<bool> {
        Ok(false)
    }
    fn fecha(self: Rc<Self>) -> J<()> {
        self.base().fecha()
    }
    fn saiu(self: Rc<Self>) -> J<()> {
        Ok(())
    }
    fn tique(self: Rc<Self>) -> J<()> {
        Ok(())
    }
    fn sai_com_esc(self: Rc<Self>) -> J<bool> {
        Ok(true)
    }
}
impl PartialEq for dyn TelaV {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::addr_eq(self, o)
    }
}

/// O que `Screen` guarda.
pub struct TelaBase {
    pub width: RefCell<i32>,
    pub height: RefCell<i32>,
    pub title: Componente,
    pub font: Fonte,
    pub minecraft: Jogo,
    pecas: RefCell<Vec<Peca>>,
    foco: RefCell<Option<Peca>>,
    eu: RefCell<Option<Weak<dyn TelaV>>>,
    falas: Rc<Falas>,
    ultima: RefCell<Option<Peca>>,
    /// Quando falar de novo e por quê, e até quando ficar em silêncio.
    proxima: Cell<(i64, Por)>,
    calada: Cell<i64>,
}
impl TelaBase {
    pub fn nova(title: Componente) -> TelaBase {
        TelaBase { width: RefCell::new(0), height: RefCell::new(0), title, font: Fonte, minecraft: Jogo, pecas: RefCell::default(), foco: RefCell::default(), eu: RefCell::new(None), falas: Rc::default(), ultima: RefCell::default(), proxima: Cell::new((i64::MAX, Por::Jogo)), calada: Cell::new(i64::MIN) }
    }
    pub fn pecas(&self) -> Vec<Peca> {
        self.pecas.borrow().clone()
    }
    /// `addRenderableWidget`.
    pub fn poe(&self, p: Peca) {
        self.pecas.borrow_mut().push(p);
    }
    /// Tudo o que recebe o foco, também dentro das listas.
    fn alvos(&self) -> J<Vec<Peca>> {
        let mut v = vec![];
        for p in self.pecas() {
            if p.conteiner() { v.extend(p.dentro_dela()?) } else { v.push(p) }
        }
        Ok(v)
    }
    pub fn foca(&self, p: Option<Peca>) {
        if let Some(a) = self.foco.replace(p.clone()) {
            *a.base().focused.borrow_mut() = false;
        }
        if let Some(p) = p {
            *p.base().focused.borrow_mut() = true;
            p.focou();
        }
    }
    pub fn limpa(&self) {
        self.pecas.borrow_mut().clear();
    }
    /// `rebuildWidgets`. Antes de a tela abrir, não há o que refazer.
    pub fn refaz(&self) -> J<()> {
        self.limpa();
        self.foca(None);
        let eu = self.eu.borrow().as_ref().and_then(Weak::upgrade);
        eu.map_or(Ok(()), |t| t.init())
    }
    pub fn desenha(&self, g: Pincel, mx: i32, my: i32, a: f32) -> J<()> {
        self.pecas().into_iter().try_for_each(|p| p.desenha(g.clone(), mx, my, a))
    }
    pub fn fundo(&self, g: Pincel, _mx: i32, _my: i32, _a: f32) -> J<()> {
        if Jogo.mundo().is_none() {
            g.poe(Traco::Panorama);
        }
        g.poe(Traco::Borra);
        Ok(())
    }
    pub fn panorama(&self, g: &Pincel, _a: f32) {
        g.poe(Traco::Panorama);
    }
    pub fn borra(&self, g: &Pincel) {
        g.poe(Traco::Borra);
    }
    pub fn fecha(&self) -> J<()> {
        Gui.abre(None)
    }
}

/// Uma tela do próprio jogo: `title`, `paused` e as outras. Guarda os botões que os mods puseram nela.
pub struct Nativa(TelaBase, String);
impl Nativa {
    pub fn nova(id: &str) -> Rc<Nativa> {
        Rc::new(Nativa(TelaBase::nova(Componente::letra("")), id.into()))
    }
}
impl TelaV for Nativa {
    fn base(&self) -> &TelaBase {
        &self.0
    }
    fn nativa(&self) -> Option<&str> {
        Some(&self.1)
    }
    fn qualquer(self: Rc<Self>) -> Rc<dyn Any> {
        self
    }
}
/// `tela instanceof X`, para uma tela do mod.
pub fn vira<T: 'static>(t: Option<Tela>) -> Option<Rc<T>> {
    t?.qualquer().downcast().ok()
}
/// `tela instanceof X`, para uma tela do jogo.
pub fn eh_nativa(t: &Option<Tela>, id: &str) -> bool {
    t.as_ref().is_some_and(|t| t.nativa() == Some(id))
}

pub type Peca = Rc<dyn PecaV>;
/// Os métodos de `AbstractButton` que um mod pode trocar.
pub trait PecaV {
    fn base(&self) -> &PecaBase;
    fn aperta(self: Rc<Self>, _t: Modos) -> J<()> {
        Ok(())
    }
    fn conteudo(self: Rc<Self>, _g: Pincel, _mx: i32, _my: i32, _a: f32) -> J<()> {
        Ok(())
    }
    /// `updateWidgetNarration`.
    fn fala(self: Rc<Self>, _o: Narracao) -> J<()> {
        Ok(())
    }
    /// `narrationPriority`.
    fn importa(self: Rc<Self>, por: Por) -> J<u8> {
        let b = self.base();
        Ok(prioridade(*b.focused.borrow(), *b.isHovered.borrow(), por))
    }
    /// `extractRenderState`.
    fn desenha(self: Rc<Self>, g: Pincel, mx: i32, my: i32, a: f32) -> J<()> {
        pinta(&self, &g, mx, my, a)
    }
    /// O desenho do ponteiro em cima dela.
    fn ponteiro(&self) -> Option<Traco> {
        self.base().ativa().then_some(Traco::Mao)
    }
    /// `mouseClicked`: devolve se fez algo com o clique.
    fn clica(self: Rc<Self>, c: Clique, _duplo: bool) -> J<bool> {
        if c.botao != 0 || !self.base().ativa() {
            return Ok(false);
        }
        com(|e| e.cliques += 1);
        self.aperta(Modos(c.modos))?;
        Ok(true)
    }
    fn arrasta(self: Rc<Self>, _c: Clique, _dx: f64, _dy: f64) -> J<bool> {
        Ok(false)
    }
    fn solta(&self) {}
    fn rola(self: Rc<Self>, _dx: f64, _dy: f64) -> J<bool> {
        Ok(false)
    }
    fn tecla(self: Rc<Self>, nome: &str, modos: i32) -> J<bool> {
        if !matches!(nome, "enter" | "keypad.enter" | "space") {
            return Ok(false);
        }
        com(|e| e.cliques += 1);
        self.aperta(Modos(modos))?;
        Ok(true)
    }
    fn digita(self: Rc<Self>, _c: char) -> J<bool> {
        Ok(false)
    }
    fn focou(&self) {}
    /// Uma lista, que tem outras peças dentro.
    fn conteiner(&self) -> bool {
        false
    }
    fn dentro_dela(self: Rc<Self>) -> J<Vec<Peca>> {
        Ok(vec![])
    }
    /// Rola até `p` aparecer.
    fn mostra(self: Rc<Self>, _p: &Peca) -> J<()> {
        Ok(())
    }
}
impl PartialEq for dyn PecaV {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::addr_eq(self, o)
    }
}
/// `InputWithModifiers`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Modos(pub i32);
/// `MouseButtonEvent`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Clique {
    pub x: f64,
    pub y: f64,
    pub botao: i32,
    pub modos: i32,
}
impl Clique {
    /// `button()` da 26.3 em diante, na conta do SDL: 1 esquerdo, 2 meio, 3 direito.
    pub fn numero(&self) -> i32 {
        match self.botao {
            0 => 1,
            1 => 3,
            2 => 2,
            n => n + 1,
        }
    }
    /// `modifiers()` da 26.3 em diante. O Horizon não diz de que lado do teclado: vale o esquerdo.
    pub fn teclas(&self) -> i32 {
        [(1, 1), (2, 64), (4, 256), (8, 1024)].iter().filter(|(m, _)| self.modos & m != 0).map(|x| x.1).sum()
    }
}

/// O que `AbstractWidget` guarda.
pub struct PecaBase {
    pub x: RefCell<i32>,
    pub y: RefCell<i32>,
    pub width: RefCell<i32>,
    pub height: RefCell<i32>,
    pub message: RefCell<Componente>,
    pub active: RefCell<bool>,
    pub visible: RefCell<bool>,
    pub focused: RefCell<bool>,
    pub isHovered: RefCell<bool>,
    pub dica: RefCell<Option<Componente>>,
}
impl PecaBase {
    pub fn nova(x: i32, y: i32, l: i32, a: i32, m: Componente) -> PecaBase {
        let i = RefCell::new;
        PecaBase { x: i(x), y: i(y), width: i(l), height: i(a), message: RefCell::new(m), active: RefCell::new(true), visible: RefCell::new(true), focused: RefCell::new(false), isHovered: RefCell::new(false), dica: RefCell::new(None) }
    }
    pub fn caixa(&self) -> [i32; 4] {
        let (x, y) = (*self.x.borrow(), *self.y.borrow());
        [x, y, x + *self.width.borrow(), y + *self.height.borrow()]
    }
    /// `isMouseOver`: visível, ligada e com o ponteiro em cima.
    fn recebe(&self, x: f64, y: f64) -> bool {
        let c = self.caixa();
        self.ativa() && x >= c[0] as f64 && y >= c[1] as f64 && x < c[2] as f64 && y < c[3] as f64
    }
    /// `defaultButtonNarrationText`.
    pub fn fala_de_botao(&self, o: &Narracao) {
        o.poe(0, Componente::chave("gui.narrate.button", vec![self.message.borrow().clone()]).puro());
        if *self.active.borrow() {
            o.chave(3, if *self.focused.borrow() { "narration.button.usage.focused" } else { "narration.button.usage.hovered" }, &[]);
        }
    }
    /// `isHighlighted`: com o mouse, a peça embaixo dele; com o teclado, a que tem o foco.
    pub fn destacada(&self) -> bool {
        *if com(|e| e.teclado) { &self.focused } else { &self.isHovered }.borrow()
    }
    /// `isActive`.
    pub fn ativa(&self) -> bool {
        *self.visible.borrow() && *self.active.borrow()
    }
}
/// `AbstractWidget.extractRenderState`.
fn pinta<T: PecaV + ?Sized>(p: &Rc<T>, g: &Pincel, mx: i32, my: i32, a: f32) -> J<()> {
    let b = p.base();
    if !*b.visible.borrow() {
        return Ok(());
    }
    let sobre = !com(|e| e.teclado) && g.aparece(mx, my) && dentro(b.caixa(), mx, my);
    *b.isHovered.borrow_mut() = sobre;
    p.clone().conteudo(g.clone(), mx, my, a)?;
    if sobre {
        if let Some(t) = p.ponteiro() {
            g.poe(t);
        }
        if let Some(d) = &*b.dica.borrow() {
            g.poe(Traco::Dica(d.puro()));
        }
    }
    Ok(())
}

// ---- o que o jogo conta para o mod ----

/// Desenha a tela inteira: fundo, conteúdo e botões.
pub fn desenha(t: &Tela, mx: i32, my: i32, a: f32) -> Vec<Traco> {
    let g = Pincel::default();
    g.aponta(mx, my, a);
    // depois de uma tecla, o mouse só volta a valer quando anda mais de 7 pontos
    com(|e| {
        let [x, y] = [mx - e.ancora[0], my - e.ancora[1]];
        e.teclado &= x * x + y * y <= 49;
    });
    if com(|e| std::mem::replace(&mut e.ponteiro, [mx, my])) != [mx, my] {
        agenda_fala(750, false, Por::Mouse);
    }
    // numa tela do jogo, só os botões dos mods são nossos
    if t.nativa().is_none() {
        roda(t.clone().fundo(g.clone(), mx, my, a));
    }
    roda(t.clone().desenha(g.clone(), mx, my, a));
    g.tracos()
}
/// O tamanho da janela mudou, ou a tela acabou de aparecer.
pub fn janela(l: i32, a: i32) {
    if com(|e| std::mem::replace(&mut e.tamanho, (l, a))) != (l, a) {
        if let Some(t) = Gui.tela().filter(|t| t.nativa().is_none()) {
            roda(prepara(&t));
        }
    }
}
/// O tamanho da janela ainda não foi dito.
pub fn sem_tamanho() -> bool {
    com(|e| e.tamanho == (0, 0))
}
/// Uma tela do próprio jogo está aberta; `None` é o jogo sem tela.
pub fn tela_do_jogo(id: Option<&str>) {
    let atual = Gui.tela();
    if atual.as_ref().and_then(|t| t.nativa()) == id && atual.is_some() == id.is_some() {
        return;
    }
    if let Some(t) = atual {
        roda(t.saiu());
    }
    com(|e| e.tela = id.map(|i| Nativa::nova(i) as Tela));
}
/// `ScreenEvent.Init.Post`: os mods põem os botões deles na tela.
pub fn tela_pronta() {
    let Some(t) = Gui.tela() else { return };
    let (l, a) = com(|e| e.tamanho);
    (*t.base().width.borrow_mut(), *t.base().height.borrow_mut()) = (l, a);
    if t.nativa().is_some() {
        t.base().limpa();
        t.base().foca(None);
    }
    for f in com(|e| e.em_tela.clone()) {
        roda(f(EvTela(t.clone())));
    }
}
/// A troca de tela que o mod pediu e o jogo ainda não fez.
pub fn troca_pedida() -> bool {
    com(|e| e.trocou)
}
pub fn troca_feita() {
    com(|e| e.trocou = false);
}
/// Um tique do jogo.
pub fn tique() {
    for f in com(|e| std::mem::take(&mut e.fila)) {
        roda(f());
    }
    if let Some(t) = Gui.tela() {
        roda(t.clone().tique());
        // `handleDelayedNarration`
        let (b, agora) = (t.base(), milis());
        let (quando, por) = b.proxima.get();
        if t.nativa().is_none() && agora > quando && agora > b.calada.get() {
            b.proxima.set((i64::MAX, por));
            roda(fala_da_tela(&t, true, por));
        }
    }
    // o Horizon chama antes do tique: o fim de um e o começo do outro caem juntos, nesta ordem. Quem olha os dois
    // não pode ver o fim de um tique que não começou
    if com(|e| std::mem::replace(&mut e.no_tique, true) || e.em_cabeca.is_empty()) {
        for f in com(|e| e.em_tique.clone()) {
            roda(f(EvTique));
        }
    }
    for f in com(|e| e.em_cabeca.clone()) {
        roda(f());
    }
}
/// O que o mod desenha por cima do HUD.
pub fn desenha_hud(a: f32) -> Vec<Traco> {
    let g = Pincel::default();
    // o HUD não segue o mouse
    g.aponta(i32::MIN, i32::MIN, a);
    for f in com(|e| e.em_hud.clone()) {
        roda(f(g.clone()));
    }
    g.tracos()
}
/// `GuiGraphicsExtractor.guiWidth` e `guiHeight`.
pub fn tamanho_da_janela() -> (i32, i32) {
    com(|e| e.tamanho)
}
/// `ContainerEventHandler.mouseClicked`: o clique vai para a primeira peça embaixo do ponteiro.
/// Devolve ela e se ela fez algo com ele.
fn clica_em(v: &[Peca], c: Clique, duplo: bool) -> J<Option<(Peca, bool)>> {
    let Some(p) = v.iter().find(|p| p.base().recebe(c.x, c.y)) else { return Ok(None) };
    let fez = p.clone().clica(c, duplo)?;
    if fez && !p.conteiner() {
        com(|e| e.clicada = Some(p.clone()));
    }
    Ok(Some((p.clone(), fez)))
}
/// Clique do mouse. Devolve se o mod ficou com ele.
pub fn clica(x: f64, y: f64, botao: i32, modos: i32) -> bool {
    let Some(t) = Gui.tela() else { return false };
    agenda_fala(200, true, Por::Mouse);
    let agora = milis();
    // como em `MouseHandler`: vale o mesmo botão na mesma tela, mesmo que em outra peça
    let duplo = com(|e| {
        e.teclado = false;
        (e.clicada, e.presa) = (None, None);
        e.ultimo.as_ref().is_some_and(|(q, b, u)| *b == botao && agora - q < 250 && std::ptr::addr_eq(u.as_ptr(), Rc::as_ptr(&t)))
    });
    let r = clica_em(&t.base().pecas(), Clique { x, y, botao, modos }, duplo).and_then(|r| {
        // o clique pode ter trocado os botões da tela
        if let Some(p) = com(|e| e.clicada.take()) {
            if t.base().alvos()?.iter().any(|q| **q == *p) {
                t.base().foca(Some(p));
            }
        }
        Ok(r)
    });
    match r {
        Ok(None) => false,
        Ok(Some((p, fez))) => {
            com(|e| {
                e.presa = Some(p).filter(|_| fez && botao == 0);
                if fez {
                    e.ultimo = Some((agora, botao, Rc::downgrade(&t)));
                }
            });
            fez || t.nativa().is_none()
        }
        Err(e) => {
            roda(Err(e));
            true
        }
    }
}
/// O que uma peça respondeu; um erro também conta como resposta.
fn respondeu(r: J<bool>) -> bool {
    r.unwrap_or_else(|e| {
        roda(Err(e));
        true
    })
}
pub fn arrasta(x: f64, y: f64, dx: f64, dy: f64, botao: i32, modos: i32) -> bool {
    let p = com(|e| e.presa.clone()).filter(|_| botao == 0);
    p.is_some_and(|p| respondeu(p.arrasta(Clique { x, y, botao, modos }, dx, dy)))
}
pub fn solta(botao: i32) -> bool {
    if let Some(p) = com(|e| if botao == 0 { e.presa.take() } else { None }) {
        p.solta();
    }
    false
}
pub fn rola(x: f64, y: f64, dx: f64, dy: f64) -> bool {
    let Some(t) = Gui.tela() else { return false };
    com(|e| e.teclado = false);
    let r = t.clone().rola(x, y, dx, dy).and_then(|r| {
        // a tela que não troca `mouseScrolled` passa a roda para a peça embaixo do ponteiro
        let p = t.base().pecas().into_iter().find(|p| p.base().recebe(x, y)).filter(|_| !r);
        p.map_or(Ok(r), |p| p.rola(dx, dy))
    });
    agenda_fala(200, true, Por::Mouse);
    respondeu(r)
}
/// `Screen.keyPressed`: Esc fecha, a peça com o foco recebe a tecla, e Tab e setas andam pelas peças.
pub fn tecla(nome: &str, modos: i32) -> bool {
    let Some(t) = Gui.tela() else { return false };
    let nome = nome.trim_start_matches("key.keyboard.");
    // Tab, setas, Enter e espaço, como em `KeyboardHandler`
    if matches!(nome, "tab" | "left" | "right" | "up" | "down" | "enter" | "keypad.enter" | "space") {
        com(|e| {
            if !std::mem::replace(&mut e.teclado, true) {
                e.ancora = e.ponteiro;
            }
        });
    }
    agenda_fala(200, true, Por::Teclado);
    respondeu(tecla_na(&t, nome, modos))
}
fn tecla_na(t: &Tela, nome: &str, modos: i32) -> J<bool> {
    let b = t.base();
    if nome == "escape" && t.nativa().is_none() {
        if t.clone().sai_com_esc()? {
            t.clone().fecha()?;
        }
        return Ok(true);
    }
    // fora do `if let`: a tecla pode trocar o foco, e o empréstimo não pode estar aberto
    let focada = b.foco.borrow().clone().filter(|p| p.base().ativa());
    if let Some(p) = focada {
        if p.tecla(nome, modos)? {
            return Ok(true);
        }
    }
    let passo = match nome {
        _ if t.nativa().is_some() => return Ok(false),
        "tab" if modos & 1 == 0 => 1,
        "tab" => -1,
        "down" | "right" => 1,
        "up" | "left" => -1,
        _ => return Ok(false),
    };
    let v: Vec<Peca> = b.alvos()?.into_iter().filter(|p| p.base().ativa()).collect();
    if !v.is_empty() {
        let n = v.len() as i32;
        let k = v.iter().position(|p| *p.base().focused.borrow()).map_or(if passo > 0 { 0 } else { n - 1 }, |k| (k as i32 + passo).rem_euclid(n));
        let p = &v[k as usize];
        b.foca(Some(p.clone()));
        b.pecas().into_iter().filter(|c| c.conteiner()).try_for_each(|c| c.mostra(p))?;
    }
    Ok(true)
}
/// Uma letra digitada.
pub fn digita(c: char) -> bool {
    let p = Gui.tela().and_then(|t| t.base().foco.borrow().clone()).filter(|p| p.base().ativa());
    p.is_some_and(|p| respondeu(p.digita(c)))
}

// ---- listas ----

pub type Rolo = Rc<dyn RoloV>;
/// Os métodos de `ContainerObjectSelectionList` que um mod pode trocar.
pub trait RoloV {
    fn rolo(&self) -> &RoloBase;
    fn largura_da_linha(self: Rc<Self>) -> J<i32> {
        Ok(220)
    }
    fn esquerda_da_linha(self: Rc<Self>) -> J<i32> {
        let c = self.rolo().caixa();
        Ok(c[0] + (c[2] - c[0]) / 2 - self.largura_da_linha()? / 2)
    }
    fn x_da_barra(self: Rc<Self>) -> J<i32> {
        Ok(self.clone().esquerda_da_linha()? + self.largura_da_linha()? + 8)
    }
    fn fundo_da_lista(self: Rc<Self>, g: Pincel) -> J<()> {
        let c = self.rolo().caixa();
        g.caixa(c[0], c[1], c[2], c[3], 0x7000_0000);
        Ok(())
    }
    fn divisas(self: Rc<Self>, g: Pincel) -> J<()> {
        let c = self.rolo().caixa();
        g.caixa(c[0], c[1] - 1, c[2], c[1], 0x33ff_ffff);
        g.caixa(c[0], c[3], c[2], c[3] + 1, 0x33ff_ffff);
        Ok(())
    }
    fn barra(self: Rc<Self>, g: Pincel, _mx: i32, _my: i32) -> J<()> {
        let b = self.rolo();
        if b.maximo() > 0 {
            let (x, y, c) = (self.clone().x_da_barra()?, b.y_da_barra(), b.caixa());
            g.caixa(x, c[1], x + 6, c[3], 0xff00_0000_u32 as i32);
            g.caixa(x, y, x + 6, y + b.altura_da_barra(), 0xffc0_c0c0_u32 as i32);
        }
        Ok(())
    }
}
/// O que `ContainerObjectSelectionList` guarda.
pub struct RoloBase {
    peca: PecaBase,
    item: i32,
    linhas: RefCell<Vec<Linha>>,
    rolado: Cell<f64>,
    puxando: Cell<bool>,
}
impl std::ops::Deref for RoloBase {
    type Target = PecaBase;
    fn deref(&self) -> &PecaBase {
        &self.peca
    }
}
impl RoloBase {
    pub fn nova(l: i32, a: i32, y: i32, item: i32) -> RoloBase {
        RoloBase { peca: PecaBase::nova(0, y, l, a, Componente::letra("")), item, linhas: RefCell::default(), rolado: Cell::new(0.0), puxando: Cell::new(false) }
    }
    pub fn linhas(&self) -> Vec<Linha> {
        self.linhas.borrow().clone()
    }
    /// `replaceEntries`. Como no Minecraft, o foco não muda: se estava numa linha que saiu, continua nela.
    pub fn troca_linhas(&self, v: Vec<Linha>) {
        for l in &v {
            *l.linha().height.borrow_mut() = self.item;
        }
        *self.linhas.borrow_mut() = v;
    }
    fn conteudo(&self) -> i32 {
        self.linhas.borrow().iter().map(|l| *l.linha().height.borrow()).sum::<i32>() + 4
    }
    /// `maxScrollAmount`.
    pub fn maximo(&self) -> i32 {
        (self.conteudo() - *self.height.borrow()).max(0)
    }
    /// `scrollerHeight`.
    pub fn altura_da_barra(&self) -> i32 {
        let h = *self.height.borrow();
        ((h.wrapping_mul(h) as f32 / self.conteudo() as f32) as i32).min(h - 8).max(32)
    }
    /// `scrollBarY`.
    pub fn y_da_barra(&self) -> i32 {
        let (y, m) = (*self.y.borrow(), self.maximo());
        if m == 0 { y } else { y.max(self.rolado.get() as i32 * (*self.height.borrow() - self.altura_da_barra()) / m + y) }
    }
    pub fn rolado(&self) -> f64 {
        self.rolado.get()
    }
    pub fn rola_ate(&self, v: f64) {
        self.rolado.set(v.clamp(0.0, self.maximo() as f64));
    }
}
/// `isOverScrollbar`.
pub fn na_barra(r: &Rolo, x: f64, y: f64) -> J<bool> {
    let (b, c) = (r.clone().x_da_barra()? as f64, r.rolo().caixa());
    Ok(x >= b && x <= b + 6.0 && y >= c[1] as f64 && y < c[3] as f64)
}
/// Põe cada linha no lugar dela e devolve todas.
fn arruma<T: RoloV + ?Sized>(r: &Rc<T>) -> J<Vec<Linha>> {
    let (x, l, b) = (r.clone().esquerda_da_linha()?, r.clone().largura_da_linha()?, r.rolo());
    let mut y = *b.y.borrow() + 2 - b.rolado() as i32;
    let v = b.linhas();
    for i in &v {
        let i = i.linha();
        (*i.x.borrow_mut(), *i.y.borrow_mut(), *i.width.borrow_mut()) = (x, y, l);
        y += *i.height.borrow();
    }
    Ok(v)
}
/// A linha embaixo do mouse e a que tem o foco.
fn linhas_vivas<T: RoloV + ?Sized>(r: &Rc<T>) -> J<(Option<usize>, Option<usize>)> {
    let (v, [x, y]) = (arruma(r)?, com(|e| e.ponteiro));
    let sobre = v.iter().position(|l| dentro(l.linha().caixa(), x, y)).filter(|_| r.rolo().recebe(x as f64, y as f64));
    let mut foco = None;
    for (i, l) in v.iter().enumerate() {
        if l.clone().filhos()?.itens().iter().any(|p| *p.base().focused.borrow()) {
            foco = Some(i);
        }
    }
    Ok((sobre, foco))
}
impl<T: RoloV + 'static> PecaV for T {
    fn base(&self) -> &PecaBase {
        &self.rolo().peca
    }
    fn importa(self: Rc<Self>, por: Por) -> J<u8> {
        let (sobre, foco) = linhas_vivas(&self)?;
        Ok(prioridade(foco.is_some(), sobre.is_some(), por))
    }
    /// `ContainerObjectSelectionList.updateWidgetNarration`, e o `updateNarration` da linha.
    fn fala(self: Rc<Self>, o: Narracao) -> J<()> {
        let (sobre, foco) = linhas_vivas(&self)?;
        let Some(i) = (if o.2 == Por::Teclado { foco } else { sobre.or(foco) }) else { return Ok(()) };
        let (v, q) = (self.rolo().linhas(), o.dentro());
        let ps = v[i].clone().faladas()?.itens();
        let ultima = v[i].linha().ultima.borrow().clone();
        if let Some((k, n)) = acha_falada(&ps, ultima.as_ref(), o.2)? {
            if n == 2 {
                *v[i].linha().ultima.borrow_mut() = Some(ps[k].clone());
            }
            if ps.len() > 1 {
                q.chave(1, "narrator.position.object_list", &[k as i32 + 1, ps.len() as i32]);
            }
            fala_da_peca(&ps[k], q.dentro())?;
        }
        if v.len() > 1 {
            o.chave(1, "narrator.position.list", &[i as i32 + 1, v.len() as i32]);
        }
        Ok(())
    }
    fn conteiner(&self) -> bool {
        true
    }
    fn ponteiro(&self) -> Option<Traco> {
        None
    }
    /// `AbstractSelectionList.extractWidgetRenderState`.
    fn conteudo(self: Rc<Self>, g: Pincel, mx: i32, my: i32, a: f32) -> J<()> {
        let (v, c) = (arruma(&self)?, self.rolo().caixa());
        let sobre = self.rolo().recebe(mx as f64, my as f64);
        self.clone().fundo_da_lista(g.clone())?;
        g.corta(c[0], c[1], c[2], c[3]);
        // uma linha em cima da outra não existe: só uma fica embaixo do ponteiro
        for l in v {
            let q = l.linha().caixa();
            if q[3] >= c[1] && q[1] <= c[3] {
                l.conteudo(g.clone(), mx, my, sobre && dentro(q, mx, my), a)?;
            }
        }
        g.solta()?;
        self.clone().divisas(g.clone())?;
        self.barra(g, mx, my)
    }
    fn clica(self: Rc<Self>, c: Clique, duplo: bool) -> J<bool> {
        let b = self.rolo();
        let puxa = c.botao == 0 && b.maximo() > 0 && na_barra(&(self.clone() as Rolo), c.x, c.y)?;
        b.puxando.set(puxa);
        let l = arruma(&self)?.into_iter().find(|l| dentro(l.linha().caixa(), c.x as i32, c.y as i32));
        if let Some(l) = &l {
            l.clone().clica(c, duplo)?;
        }
        Ok(puxa || l.is_some())
    }
    fn arrasta(self: Rc<Self>, c: Clique, _dx: f64, dy: f64) -> J<bool> {
        let (b, q) = (self.rolo(), self.rolo().caixa());
        if !b.puxando.get() {
            return Ok(false);
        }
        let m = b.maximo() as f64;
        b.rola_ate(if c.y < q[1] as f64 {
            0.0
        } else if c.y > q[3] as f64 {
            m
        } else {
            b.rolado() + dy * (m.max(1.0) / (q[3] - q[1] - b.altura_da_barra()) as f64).max(1.0)
        });
        Ok(true)
    }
    fn solta(&self) {
        self.rolo().puxando.set(false);
    }
    fn rola(self: Rc<Self>, _dx: f64, dy: f64) -> J<bool> {
        let b = self.rolo();
        b.rola_ate(b.rolado() - dy * b.item as f64 / 2.0);
        Ok(true)
    }
    fn tecla(self: Rc<Self>, _nome: &str, _modos: i32) -> J<bool> {
        Ok(false)
    }
    fn dentro_dela(self: Rc<Self>) -> J<Vec<Peca>> {
        let mut v = vec![];
        for l in self.rolo().linhas() {
            v.extend(l.filhos()?.itens());
        }
        Ok(v)
    }
    fn mostra(self: Rc<Self>, p: &Peca) -> J<()> {
        let b = self.rolo();
        for l in arruma(&self)? {
            if l.clone().filhos()?.itens().iter().any(|q| **q == **p) {
                let (q, c) = (l.linha().caixa(), b.caixa());
                b.rola_ate(b.rolado() + (q[1] - c[1] - 2).min(0) as f64);
                b.rola_ate(b.rolado() - (c[3] - q[3] - 2).min(0) as f64);
            }
        }
        Ok(())
    }
}

pub type Linha = Rc<dyn LinhaV>;
/// Os métodos de `ContainerObjectSelectionList.Entry` que um mod pode trocar.
pub trait LinhaV {
    fn linha(&self) -> &LinhaBase;
    fn conteudo(self: Rc<Self>, _g: Pincel, _mx: i32, _my: i32, _sobre: bool, _a: f32) -> J<()> {
        Ok(())
    }
    fn clica(self: Rc<Self>, c: Clique, duplo: bool) -> J<bool> {
        clica_filhos(&self, c, duplo)
    }
    fn filhos(self: Rc<Self>) -> J<Lista<Peca>> {
        Ok(Lista::nova(vec![]))
    }
    /// `narratables`.
    fn faladas(self: Rc<Self>) -> J<Lista<Peca>> {
        Ok(Lista::nova(vec![]))
    }
}
/// O que uma linha guarda.
#[derive(Default)]
pub struct LinhaBase {
    pub x: RefCell<i32>,
    pub y: RefCell<i32>,
    pub width: RefCell<i32>,
    pub height: RefCell<i32>,
    ultima: RefCell<Option<Peca>>,
}
impl LinhaBase {
    fn caixa(&self) -> [i32; 4] {
        let (x, y) = (*self.x.borrow(), *self.y.borrow());
        [x, y, x + *self.width.borrow(), y + *self.height.borrow()]
    }
}
/// `super.mouseClicked` de uma linha.
pub fn clica_filhos<T: LinhaV + ?Sized>(l: &Rc<T>, c: Clique, duplo: bool) -> J<bool> {
    Ok(clica_em(&l.clone().filhos()?.itens(), c, duplo)?.is_some())
}

// ---- campo de texto ----

/// `EditBox`. As posições contam letras inteiras, e não as metades do UTF-16.
pub struct Campo {
    peca: PecaBase,
    texto: RefCell<Vec<char>>,
    pub borda: Cell<bool>,
    pub cor: Cell<i32>,
    pub sugestao: RefCell<Option<Componente>>,
    pub avisa: RefCell<Option<Rc<dyn Fn(String) -> J<()>>>>,
    maximo: Cell<usize>,
    /// Primeira letra que aparece, ponteiro e a outra ponta da seleção.
    comeco: Cell<usize>,
    cursor: Cell<usize>,
    marca: Cell<usize>,
    desde: Cell<i64>,
}
impl PartialEq for Campo {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
    }
}
impl Campo {
    pub fn novo(x: i32, y: i32, l: i32, a: i32, nome: Componente) -> Rc<Campo> {
        let i = |n| Cell::new(n);
        Rc::new(Campo { peca: PecaBase::nova(x, y, l, a, nome), texto: RefCell::default(), borda: Cell::new(true), cor: Cell::new(-2039584), sugestao: RefCell::default(), avisa: RefCell::default(), maximo: i(32), comeco: i(0), cursor: i(0), marca: i(0), desde: Cell::new(0) })
    }
    pub fn valor(&self) -> String {
        self.texto.borrow().iter().collect()
    }
    /// `setValue`.
    pub fn troca(&self, t: &str) -> J<()> {
        *self.texto.borrow_mut() = t.chars().take(self.maximo.get()).collect();
        self.anda(self.texto.borrow().len(), false);
        self.mudou()
    }
    /// `setMaxLength`.
    pub fn limita(&self, n: i32) -> J<()> {
        self.maximo.set(n.max(0) as usize);
        if self.texto.borrow().len() > self.maximo.get() {
            self.texto.borrow_mut().truncate(self.maximo.get());
            // o Minecraft deixa o cursor depois do fim e cai ao desenhar; aqui ele volta para o texto
            let tam = self.texto.borrow().len();
            self.marca.set(self.marca.get().min(tam));
            self.anda(self.cursor.get(), true);
            return self.mudou();
        }
        Ok(())
    }
    fn mudou(&self) -> J<()> {
        let f = self.avisa.borrow().clone();
        f.map_or(Ok(()), |f| f(self.valor()))
    }
    fn largura(&self) -> i32 {
        *self.peca.width.borrow() - if self.borda.get() { 8 } else { 0 }
    }
    /// Onde o texto começa.
    fn canto(&self) -> (i32, i32) {
        let (x, y) = (*self.peca.x.borrow(), *self.peca.y.borrow());
        if self.borda.get() { (x + 4, y + (*self.peca.height.borrow() - 8) / 2) } else { (x, y) }
    }
    fn visivel(&self) -> Vec<char> {
        cabe(self.texto.borrow()[self.comeco.get()..].iter().copied(), self.largura())
    }
    /// Leva o cursor até `n`; `marca` deixa a seleção aberta. Rola o texto até o cursor aparecer.
    fn anda(&self, n: usize, marca: bool) {
        let tam = self.texto.borrow().len();
        let n = n.min(tam);
        self.cursor.set(n);
        if !marca {
            self.marca.set(n);
        }
        self.comeco.set(self.comeco.get().min(tam));
        let fim = self.comeco.get() + self.visivel().len();
        if n == self.comeco.get() {
            let volta = cabe(self.texto.borrow().iter().rev().copied(), self.largura()).len();
            self.comeco.set(self.comeco.get().saturating_sub(volta));
        }
        if n > fim {
            self.comeco.set((self.comeco.get() + n - fim).min(tam));
        } else if n < self.comeco.get() {
            self.comeco.set(n);
        }
    }
    fn selecao(&self) -> (usize, usize) {
        let (a, b) = (self.cursor.get(), self.marca.get());
        (a.min(b), a.max(b))
    }
    fn marcado(&self) -> String {
        let (a, b) = self.selecao();
        self.texto.borrow()[a..b].iter().collect()
    }
    /// `insertText`: troca a seleção pelo texto, até o tamanho máximo.
    fn insere(&self, t: &str) -> J<()> {
        let (a, b) = self.selecao();
        let sobra = (self.maximo.get() + b - a).saturating_sub(self.texto.borrow().len());
        if sobra == 0 {
            return Ok(());
        }
        let t: Vec<char> = t.chars().filter(|c| letra_boa(*c)).take(sobra).collect();
        let n = a + t.len();
        self.texto.borrow_mut().splice(a..b, t);
        self.anda(n, false);
        self.mudou()
    }
    fn apaga(&self, ate: usize) -> J<()> {
        let (mut a, mut b) = self.selecao();
        if a == b {
            (a, b) = (a.min(ate), b.max(ate));
        }
        if a == b {
            return Ok(());
        }
        self.texto.borrow_mut().drain(a..b);
        self.anda(a, false);
        self.mudou()
    }
    /// A próxima posição para a frente ou para trás: uma letra, ou uma palavra com Ctrl.
    fn passo(&self, frente: bool, palavra: bool) -> usize {
        let (t, mut i) = (self.texto.borrow(), self.cursor.get());
        match (frente, palavra) {
            (true, false) => (i + 1).min(t.len()),
            (false, false) => i.saturating_sub(1),
            (true, true) => {
                i = t[i..].iter().position(|c| *c == ' ').map_or(t.len(), |k| i + k);
                while i < t.len() && t[i] == ' ' {
                    i += 1;
                }
                i
            }
            (false, true) => {
                while i > 0 && t[i - 1] == ' ' {
                    i -= 1;
                }
                while i > 0 && t[i - 1] != ' ' {
                    i -= 1;
                }
                i
            }
        }
    }
    fn no_ponto(&self, x: f64) -> usize {
        let l = (x.floor() as i32 - self.canto().0).min(self.largura());
        self.comeco.get() + cabe(self.texto.borrow()[self.comeco.get()..].iter().copied(), l).len()
    }
}
/// `StringUtil.isAllowedChatCharacter`.
fn letra_boa(c: char) -> bool {
    c != '§' && c >= ' ' && c != '\u{7f}'
}
impl PecaV for Campo {
    fn base(&self) -> &PecaBase {
        &self.peca
    }
    fn ponteiro(&self) -> Option<Traco> {
        Some(Traco::Escreve)
    }
    fn fala(self: Rc<Self>, o: Narracao) -> J<()> {
        let nome = self.peca.message.borrow().clone();
        o.poe(0, Componente::chave("gui.narrate.editBox", vec![nome, Componente::letra(&self.valor())]).puro());
        Ok(())
    }
    fn focou(&self) {
        self.desde.set(milis());
    }
    fn clica(self: Rc<Self>, c: Clique, duplo: bool) -> J<bool> {
        if c.botao != 0 || !self.peca.ativa() {
            return Ok(false);
        }
        self.anda(self.no_ponto(c.x), c.modos & 1 != 0);
        if duplo {
            // o fim da palavra conta de onde foi o clique, e não do começo dela
            let fim = self.passo(true, true);
            self.anda(self.passo(false, true), false);
            self.anda(fim, true);
        }
        Ok(true)
    }
    fn arrasta(self: Rc<Self>, c: Clique, _dx: f64, _dy: f64) -> J<bool> {
        self.anda(self.no_ponto(c.x), true);
        Ok(true)
    }
    fn digita(self: Rc<Self>, c: char) -> J<bool> {
        if !letra_boa(c) {
            return Ok(false);
        }
        self.insere(&c.to_string())?;
        Ok(true)
    }
    fn tecla(self: Rc<Self>, nome: &str, modos: i32) -> J<bool> {
        let (shift, ctrl) = (modos & 1 != 0, modos & 2 != 0);
        let so_ctrl = modos & 7 == 2;
        match nome {
            "backspace" => self.apaga(self.passo(false, ctrl))?,
            "delete" => self.apaga(self.passo(true, ctrl))?,
            "left" => self.anda(self.passo(false, ctrl), shift),
            "right" => self.anda(self.passo(true, ctrl), shift),
            "home" => self.anda(0, shift),
            "end" => self.anda(self.texto.borrow().len(), shift),
            "a" if so_ctrl => {
                self.anda(self.texto.borrow().len(), false);
                self.marca.set(0);
            }
            "c" if so_ctrl => motor().copia(&self.marcado()),
            "v" if so_ctrl => self.insere(&motor().cola())?,
            "x" if so_ctrl => {
                motor().copia(&self.marcado());
                self.insere("")?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    /// `EditBox.extractWidgetRenderState`. A borda é uma caixa simples, e não a imagem do Minecraft.
    fn conteudo(self: Rc<Self>, g: Pincel, _mx: i32, _my: i32, _a: f32) -> J<()> {
        let foco = *self.peca.focused.borrow();
        if self.borda.get() {
            let c = self.peca.caixa();
            g.caixa(c[0], c[1], c[2], c[3], if foco { -1 } else { 0xffa0_a0a0_u32 as i32 });
            g.caixa(c[0] + 1, c[1] + 1, c[2] - 1, c[3] - 1, 0xff00_0000_u32 as i32);
        }
        let ((x0, y), cor, l) = (self.canto(), self.cor.get(), self.largura());
        let (v, inicio) = (self.visivel(), self.comeco.get());
        let pega = |a: usize, b: usize| v[a..b].iter().collect::<String>();
        let k = self.cursor.get().checked_sub(inicio).filter(|k| *k <= v.len());
        let pisca = foco && (milis() - self.desde.get()) / 300 % 2 == 0;
        let mut x = x0;
        if !v.is_empty() {
            let a = pega(0, k.unwrap_or(v.len()));
            g.texto(&a, x, y, cor, true);
            x += Fonte.largura(&a) + 1;
        }
        let tam = self.texto.borrow().len();
        let meio = self.cursor.get() < tam || tam >= self.maximo.get();
        let mut cx = x;
        match k {
            None => cx = if self.cursor.get() > inicio { x0 + l } else { x0 },
            Some(_) if meio => {
                x -= 1;
                cx = x;
            }
            _ => {}
        }
        if let Some(k) = k.filter(|k| *k < v.len()) {
            g.texto(&pega(k, v.len()), x, y, cor, true);
        }
        if let Some(s) = self.sugestao.borrow().as_ref().filter(|_| v.is_empty() && !foco) {
            g.texto(s, x, y, cor, true);
        }
        let marca = self.marca.get().saturating_sub(inicio).min(v.len());
        if self.marca.get() != self.cursor.get() {
            let mx = x0 + Fonte.largura(&pega(0, marca));
            g.caixa(cx.min(x0 + l), y - 1, (mx - 1).min(x0 + l), y + 10, 0x8000_00ff_u32 as i32);
        }
        if pisca && k.is_some() {
            if meio {
                g.caixa(cx, y - 1, cx + 1, y + 10, cor);
            } else {
                g.texto("_", cx, y, cor, true);
            }
        }
        Ok(())
    }
}

// ---- eventos do NeoForge e do Fabric ----

/// `IEventBus`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eventos;
impl Eventos {
    pub fn em_tela(&self, f: Rc<dyn Fn(EvTela) -> J<()>>) {
        com(|e| e.em_tela.push(f));
    }
    pub fn em_tique(&self, f: Rc<dyn Fn(EvTique) -> J<()>>) {
        com(|e| e.em_tique.push(f));
    }
    /// Um mixin no começo de `Minecraft.tick`.
    pub fn em_cabeca(&self, f: Rc<dyn Fn() -> J<()>>) {
        com(|e| e.em_cabeca.push(f));
    }
    /// Um mixin no fim de `Hud.extractRenderState`.
    pub fn em_hud(&self, f: Rc<dyn Fn(Pincel) -> J<()>>) {
        com(|e| e.em_hud.push(f));
    }
    pub fn em_teclas(&self, f: Rc<dyn Fn(EvTeclas) -> J<()>>) {
        com(|e| e.em_teclas.push(f));
    }
}
/// `ScreenEvent.Init.Post`.
#[derive(Clone)]
pub struct EvTela(pub Tela);
/// `ClientTickEvent.Post`.
#[derive(Clone, Copy)]
pub struct EvTique;
/// `RegisterKeyMappingsEvent`.
#[derive(Clone, Copy)]
pub struct EvTeclas;
impl EvTeclas {
    pub fn registra(&self, a: Rc<Atalho>) {
        com(|e| e.atalhos.push(a));
    }
}
/// `Identifier`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Id(pub String, pub String);
/// `KeyMapping`.
#[derive(Debug, PartialEq)]
pub struct Atalho {
    pub nome: String,
    pub tecla: String,
    pub categoria: Id,
    cliques: Cell<u32>,
}
impl Atalho {
    pub fn novo(nome: &str, tecla: &str, categoria: Id) -> Rc<Atalho> {
        Rc::new(Atalho { nome: nome.into(), tecla: tecla.into(), categoria, cliques: Cell::new(0) })
    }
    /// `consumeClick`.
    pub fn clicou(&self) -> bool {
        let n = self.cliques.get();
        self.cliques.set(n.saturating_sub(1));
        n > 0
    }
    pub fn clica(&self) {
        self.cliques.set(self.cliques.get() + 1);
    }
}
/// `KeyMappingHelper.registerKeyMapping`, do Fabric: a tecla só entra enquanto o mod começa, e uma vez.
pub fn registra_tecla(a: Rc<Atalho>) -> J<Rc<Atalho>> {
    if PRONTO.get() {
        return Err(Ex::nova("java.lang.IllegalStateException", Some("GameOptions has already been initialised".into())));
    }
    let igual = com(|e| e.atalhos.iter().find(|x| x.nome == a.nome).cloned());
    if let Some(x) = igual {
        let m = if Rc::ptr_eq(&x, &a) { format!("Attempted to register a key mapping twice: {}", a.nome) } else { format!("Attempted to register two key mappings with equal ID: {}!", a.nome) };
        return Err(Ex::nova("java.lang.IllegalArgumentException", Some(m)));
    }
    com(|e| e.atalhos.push(a.clone()));
    Ok(a)
}
// O mod já começou nesta linha de execução.
thread_local!(static PRONTO: Cell<bool> = const { Cell::new(false) });
/// Liga o mod: o construtor dele roda e diz quais teclas quer. Só a primeira chamada em cada linha de execução vale.
pub fn liga(mod_: fn(Eventos) -> J<()>) -> Vec<Rc<Atalho>> {
    thread_local!(static LIGOU: Cell<bool> = const { Cell::new(false) });
    if !LIGOU.replace(true) {
        roda(mod_(Eventos));
        for f in com(|e| e.em_teclas.clone()) {
            roda(f(EvTeclas));
        }
        PRONTO.set(true);
    }
    com(|e| e.atalhos.clone())
}
