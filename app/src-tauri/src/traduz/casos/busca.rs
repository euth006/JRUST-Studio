use teste::jogo::{self, *};
thread_local!(static AGORA: std::cell::Cell<i64> = const { std::cell::Cell::new(0) });
struct Faz;
impl Motor for Faz {
    fn largura(&self, t: &str) -> i32 { SemJogo.largura(t) }
    fn quebra(&self, t: &str, l: i32) -> Vec<String> { SemJogo.quebra(t, l) }
    fn traduz(&self, c: &str, a: &[String]) -> String { SemJogo.traduz(c, a) }
    fn no_mundo(&self) -> bool { true }
    fn coberto(&self) -> bool { false }
    fn agora(&self) -> i64 { AGORA.get() }
}
fn ve(x: i32, y: i32) {
    let g = Pincel::default();
    Gui.tela().unwrap().desenha(g.clone(), x, y, 0.0).unwrap();
    let m = |v: f32| (v * 1000.0) as i64;
    for t in g.tracos() {
        match t {
            Traco::Caixa([a, b, c, d], k) => println!("C {a} {b} {c} {d} {k}"),
            Traco::Texto(t, [x, y], k, s) => println!("T {t}|{x} {y} {k} {s}"),
            Traco::TextoF(t, [x, y], e, k, s) => println!("TF {t}|{} {} {} {k} {s}", m(x), m(y), m(e)),
            Traco::Corta([a, b, c, d]) => println!("K {a} {b} {c} {d}"),
            Traco::Solta => println!("S"),
            Traco::Mao => println!("M"),
            Traco::Escreve => println!("E"),
            t => println!("{t:?}"),
        }
    }
    println!("--");
}
jogo::com_motor(std::rc::Rc::new(Faz), || {
    jogo::janela(120, 75);
    Gui.abre(Some(teste::busca::Busca::novo())).unwrap();
    jogo::tique();
    ve(20, 30);
    println!("{}", jogo::rola(20.0, 40.0, 0.0, -3.0));
    ve(112, 60);
    jogo::clica(20.0, 40.0, 1, 0);
    ve(0, 0);
    AGORA.set(1000);
    jogo::clica(110.0, 45.0, 0, 0);
    jogo::arrasta(110.0, 55.0, 0.0, 10.0, 0, 0);
    ve(0, 0);
    jogo::solta(0);
    jogo::arrasta(110.0, 70.0, 0.0, 15.0, 0, 0);
    ve(0, 0);
    AGORA.set(2000);
    jogo::clica(10.0, 5.0, 0, 0);
    "hab io".chars().for_each(|c| drop(jogo::digita(c)));
    ve(0, 0);
    jogo::tecla("key.keyboard.backspace", 2);
    ve(0, 0);
    jogo::tecla("key.keyboard.left", 1);
    ve(0, 0);
    jogo::tecla("key.keyboard.delete", 0);
    AGORA.set(2400);
    ve(0, 0);
    jogo::tecla("key.keyboard.a", 2);
    jogo::digita('a');
    ve(20, 5);
    "bcdefghijk".chars().for_each(|c| drop(jogo::digita(c)));
    ve(0, 0);
    jogo::tecla("key.keyboard.home", 0);
    ve(0, 0);
    // apagar tudo tira o foco do campo, no meio da tecla
    jogo::tecla("key.keyboard.a", 2);
    jogo::tecla("key.keyboard.delete", 0);
    println!("{}", jogo::digita('x'));
    ve(0, 0);
});
