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
fn passa(q: i64) {
    AGORA.set(q);
    jogo::tique();
    println!("{q}: {}", jogo::falas().join(" | "));
}
jogo::com_motor(std::rc::Rc::new(Faz), || {
    jogo::janela(120, 90);
    Gui.abre(Some(teste::fala::Fala::novo())).unwrap();
    passa(0);
    jogo::desenha(&Gui.tela().unwrap(), 5, 5, 0.0);
    // nos dois primeiros segundos, só o que foi dito ao abrir
    passa(800);
    passa(2001);
    for q in [3000, 4000, 5000, 6000] {
        AGORA.set(q);
        jogo::tecla("key.keyboard.tab", 0);
        passa(q + 200);
        passa(q + 201);
    }
    passa(9000);
});
