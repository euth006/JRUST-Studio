//! Apoio das telas convertidas pelo JRUST Studio: o pedaço da interface do Minecraft que o mod usa,
//! escrito do zero em Rust. Não conversa com o jogo: quem liga os dois é `horizon.rs`. Licença MIT.
#![allow(dead_code, non_snake_case, clippy::all)]

use crate::apoio::*;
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
    cliques: u32,
}
thread_local! {
    static JOGO: RefCell<Estado> = RefCell::new(Estado {
        motor: Rc::new(SemJogo), tela: None, tamanho: (0, 0), trocou: false, fila: vec![], erros: vec![], atalhos: vec![],
        em_tela: vec![], em_tique: vec![], em_teclas: vec![], cliques: 0,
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
        }
        // fora de um mundo, sem tela é a tela inicial
        let t = t.or_else(|| (!motor().no_mundo()).then(|| Nativa::nova("title") as Tela));
        com(|e| (e.tela, e.trocou) = (t.clone(), true));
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
    b.refaz()
}

pub fn em_segundo_plano(a: Acao) {
    com(|e| e.fila.push(a));
}
pub fn milis() -> i64 {
    thread_local!(static INI: std::time::Instant = std::time::Instant::now());
    INI.with(|i| i.elapsed().as_millis() as i64)
}

// ---- textos ----

/// `Component`, sem cores nem estilos.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Componente {
    Letra(Rc<str>),
    Chave(Rc<str>, Rc<[Componente]>),
    Junto(Rc<[Componente]>),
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
        }
    }
}
/// `FormattedCharSequence`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Frase(pub String);

/// O que a fonte sabe medir e escrever.
pub trait Escrito {
    fn escrito(&self) -> String;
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
}
impl Escrito for Frase {
    fn escrito(&self) -> String {
        self.0.clone()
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
        Lista::nova(motor().quebra(&t.puro(), l).into_iter().map(Frase).collect())
    }
    /// `plainSubstrByWidth`.
    pub fn cabe(&self, t: &str, l: i32) -> String {
        let m = motor();
        let mut r = String::new();
        for c in t.chars() {
            r.push(c);
            if m.largura(&r) > l {
                r.pop();
                break;
            }
        }
        r
    }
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
    Dica(String),
}

/// `GuiGraphicsExtractor`: anota o desenho, que `horizon.rs` repete no jogo.
#[derive(Clone, Default)]
pub struct Pincel(Rc<RefCell<Vec<Traco>>>, Rc<RefCell<Vec<[i32; 4]>>>);
impl Pincel {
    pub fn tracos(&self) -> Vec<Traco> {
        self.0.borrow().clone()
    }
    fn poe(&self, t: Traco) {
        self.0.borrow_mut().push(t);
    }
    pub fn caixa(&self, x0: i32, y0: i32, x1: i32, y1: i32, cor: i32) {
        self.poe(Traco::Caixa([x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)], cor));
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
        if (cor as u32) >> 24 != 0 {
            self.poe(Traco::Texto(t.escrito(), [x, y], cor, sombra));
        }
    }
    pub fn texto_no_meio(&self, t: &(impl Escrito + ?Sized), x: i32, y: i32, cor: i32) {
        self.texto(t, x - Fonte.largura(t) / 2, y, cor, true);
    }
    pub fn corta(&self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let mut c = [x0, y0, x1.max(x0), y1.max(y0)];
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
}
impl TelaBase {
    pub fn nova(title: Componente) -> TelaBase {
        TelaBase { width: RefCell::new(0), height: RefCell::new(0), title, font: Fonte, minecraft: Jogo, pecas: RefCell::default(), foco: RefCell::default(), eu: RefCell::new(None) }
    }
    pub fn pecas(&self) -> Vec<Peca> {
        self.pecas.borrow().clone()
    }
    /// `addRenderableWidget`.
    pub fn poe(&self, p: Peca) {
        self.pecas.borrow_mut().push(p);
    }
    pub fn foca(&self, p: Option<Peca>) {
        if let Some(a) = self.foco.replace(p.clone()) {
            *a.base().focused.borrow_mut() = false;
        }
        if let Some(p) = p {
            *p.base().focused.borrow_mut() = true;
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
        self.pecas().iter().try_for_each(|p| pinta(p, &g, mx, my, a))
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
}
impl PartialEq for dyn PecaV {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::addr_eq(self, o)
    }
}
/// `InputWithModifiers`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Modos(pub i32);
/// `NarrationElementOutput`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Narracao;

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
        *self.visible.borrow() && *self.active.borrow() && {
            let c = self.caixa();
            x >= c[0] as f64 && y >= c[1] as f64 && x < c[2] as f64 && y < c[3] as f64
        }
    }
    /// `isActive`.
    pub fn ativa(&self) -> bool {
        *self.visible.borrow() && *self.active.borrow()
    }
}
/// `AbstractWidget.extractRenderState`.
fn pinta(p: &Peca, g: &Pincel, mx: i32, my: i32, a: f32) -> J<()> {
    let b = p.base();
    if !*b.visible.borrow() {
        return Ok(());
    }
    let sobre = g.aparece(mx, my) && dentro(b.caixa(), mx, my);
    *b.isHovered.borrow_mut() = sobre;
    p.clone().conteudo(g.clone(), mx, my, a)?;
    if sobre {
        if b.ativa() {
            g.poe(Traco::Mao);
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
        roda(t.tique());
    }
    for f in com(|e| e.em_tique.clone()) {
        roda(f(EvTique));
    }
}
fn aperta(p: &Peca, modos: i32) -> J<()> {
    com(|e| e.cliques += 1);
    p.clone().aperta(Modos(modos))
}
/// Clique do mouse. Devolve se algum botão do mod recebeu.
pub fn clica(x: f64, y: f64, botao: i32, modos: i32) -> bool {
    let Some(t) = Gui.tela() else { return false };
    let Some(p) = t.base().pecas().into_iter().find(|p| p.base().recebe(x, y)) else { return false };
    if botao != 0 {
        return false;
    }
    roda(aperta(&p, modos));
    // o clique pode ter trocado os botões da tela
    if t.base().pecas().iter().any(|q| **q == *p) {
        t.base().foca(Some(p));
    }
    true
}
pub fn rola(x: f64, y: f64, dx: f64, dy: f64) -> bool {
    Gui.tela().is_some_and(|t| match t.rola(x, y, dx, dy) {
        Ok(r) => r,
        Err(e) => {
            roda(Err(e));
            true
        }
    })
}
/// `Screen.keyPressed`: Esc fecha, Tab e setas andam pelos botões, Enter e espaço apertam.
pub fn tecla(nome: &str, modos: i32) -> bool {
    let Some(t) = Gui.tela() else { return false };
    let b = t.base();
    let passo = match nome.trim_start_matches("key.keyboard.") {
        "escape" if t.nativa().is_none() => {
            roda(t.clone().sai_com_esc().and_then(|s| if s { t.clone().fecha() } else { Ok(()) }));
            return true;
        }
        "enter" | "keypad.enter" | "space" => {
            let Some(p) = b.foco.borrow().clone().filter(|p| p.base().ativa()) else { return false };
            roda(aperta(&p, modos));
            return true;
        }
        _ if t.nativa().is_some() => return false,
        "tab" if modos & 1 == 0 => 1,
        "tab" => -1,
        "down" | "right" => 1,
        "up" | "left" => -1,
        _ => return false,
    };
    let v: Vec<Peca> = b.pecas().into_iter().filter(|p| p.base().ativa()).collect();
    if !v.is_empty() {
        let n = v.len() as i32;
        let k = v.iter().position(|p| *p.base().focused.borrow()).map_or(if passo > 0 { 0 } else { n - 1 }, |k| (k as i32 + passo).rem_euclid(n));
        b.foca(Some(v[k as usize].clone()));
    }
    true
}

// ---- eventos do NeoForge ----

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
/// Liga o mod: o construtor dele roda e diz quais teclas quer. Só a primeira chamada em cada linha de execução vale.
pub fn liga(mod_: fn(Eventos) -> J<()>) -> Vec<Rc<Atalho>> {
    thread_local!(static LIGOU: Cell<bool> = const { Cell::new(false) });
    if !LIGOU.replace(true) {
        roda(mod_(Eventos));
        for f in com(|e| e.em_teclas.clone()) {
            roda(f(EvTeclas));
        }
    }
    com(|e| e.atalhos.clone())
}
