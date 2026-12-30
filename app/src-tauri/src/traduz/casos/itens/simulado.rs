/// Um jogo de mentira: anota o que o mod pede e guarda só o que está na mão.
struct Simulado { cliente: bool, agachado: bool, vida: f32, mao: std::cell::RefCell<Option<(Id, i32)>>, bloco: &'static str }
fn nome(e: Ente) -> String { if e.jogador() { "Ana".into() } else { "vaca".into() } }
impl Lado for Simulado {
    fn cliente(&self) -> bool { self.cliente }
    fn nome(&self, e: Ente) -> String { nome(e) }
    fn posicao(&self, _: Ente) -> Ponto { Ponto(1.5, 64.0, -2.5) }
    fn giro(&self, _: Ente) -> (f32, f32) { (90.0, 10.0) }
    fn olhar(&self, _: Ente) -> Ponto { Ponto(0.0, 0.0, 1.0) }
    fn olhos(&self, _: Ente) -> Ponto { Ponto(1.5, 65.62, -2.5) }
    fn agachado(&self, _: Ente) -> bool { self.agachado }
    fn correndo(&self, _: Ente) -> bool { false }
    fn no_chao(&self, _: Ente) -> bool { true }
    fn na_agua(&self, _: Ente) -> bool { false }
    fn em_chamas(&self, _: Ente) -> bool { false }
    fn vida(&self, _: Ente) -> f32 { self.vida }
    fn vida_maxima(&self, _: Ente) -> f32 { 20.0 }
    fn criativo(&self, _: Ente) -> bool { false }
    fn sem_gasto(&self, _: Ente) -> bool { false }
    fn fome(&self, _: Ente) -> i32 { 20 }
    fn na_mao(&self, _: Ente, outra: bool) -> Option<(Id, i32)> { if outra { None } else { self.mao.borrow().clone() } }
    fn em_espera(&self, _: Ente, _: &Id) -> bool { false }
    fn diz(&self, e: Ente, t: &Componente, acima: bool) { println!("  diz a {}: {} {acima}", nome(e), t.puro()) }
    fn cura(&self, e: Ente, n: f32) { println!("  cura {} {n:?}", nome(e)) }
    fn poe_vida(&self, _: Ente, n: f32) { println!("  vida {n:?}") }
    fn poe_efeito(&self, _: Ente, x: &EfeitoAtivo) -> bool { println!("  {x:?}"); true }
    fn tira_efeito(&self, _: Ente, x: &str) -> bool { println!("  tira {x}"); true }
    fn queima(&self, e: Ente, t: i32) { println!("  queima {} {t}", nome(e)) }
    fn apaga(&self, _: Ente) { println!("  apaga") }
    fn leva(&self, _: Ente, p: Ponto) { println!("  leva {p:?}") }
    fn velocidade(&self, _: Ente) -> Ponto { Ponto::default() }
    fn empurra(&self, _: Ente, p: Ponto) { println!("  empurra {p:?}") }
    fn poe_velocidade(&self, _: Ente, p: Ponto) { println!("  velocidade {p:?}") }
    fn alimenta(&self, _: Ente, a: i32, b: f32) { println!("  alimenta {a} {b:?}") }
    fn experiencia(&self, _: Ente, n: i32) { println!("  experiência {n}") }
    fn niveis(&self, _: Ente, n: i32) { println!("  níveis {n}") }
    fn espera(&self, _: Ente, i: &Id, t: i32) { println!("  espera {} {t}", i.1) }
    fn poe_na_mao(&self, _: Ente, outra: bool, i: Option<(&Id, i32)>) -> J<()> { println!("  na mão {outra} {i:?}"); *self.mao.borrow_mut() = i.map(|x| (x.0.clone(), x.1)); Ok(()) }
    fn conta_na_mao(&self, _: Ente, outra: bool, n: i32) -> J<()> { println!("  conta {outra} {n}"); if let Some(x) = &mut *self.mao.borrow_mut() { x.1 = n } Ok(()) }
    fn gasta(&self, _: Ente, outra: bool, n: i32) -> J<i32> { println!("  gasta {outra} {n}"); Ok(1) }
    fn da(&self, e: Ente, i: &Id, n: i32) -> J<()> { println!("  dá a {} {} {n}", nome(e), i.1); Ok(()) }
    fn som(&self, m: Option<Ente>, p: Ponto, s: &str, c: Canal_, v: f32, t: f32) { println!("  som {s} {p:?} {c:?} {v:?} {t:?} menos {:?}", m.map(nome)) }
    fn bloco(&self, _: Lugar) -> Option<Id> { Some(Id("minecraft".into(), self.bloco.into())) }
    fn poe_bloco(&self, p: Lugar, b: &Id, a: i32) -> J<bool> { println!("  põe {} {} {a}", b.1, p.texto()); Ok(true) }
    fn quebra(&self, p: Lugar, s: bool) -> J<bool> { println!("  quebra {} {s}", p.texto()); Ok(true) }
    fn chove(&self) -> bool { false }
    fn hora(&self) -> i64 { 0 }
}
