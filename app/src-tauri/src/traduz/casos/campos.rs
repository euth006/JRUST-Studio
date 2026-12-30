use std::rc::Rc;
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
jogo::com_motor(Rc::new(Faz), || {
    jogo::janela(200, 100);
    // diminuir o limite com o texto rolado e uma parte marcada
    let c = Campo::novo(0, 0, 20, 12, Componente::letra(""));
    c.troca("abcdef").unwrap();
    c.limita(2).unwrap();
    jogo::tela_do_jogo(Some("title"));
    let t = Gui.tela().unwrap();
    t.base().poe(c.clone());
    let textos = || jogo::desenha(&t, 0, 0, 0.0).into_iter().filter_map(|x| if let Traco::Texto(t, ..) = x { Some(t) } else { None }).collect::<String>();
    println!("limite {} {}", c.valor(), textos());
    c.limita(9).unwrap();
    t.base().foca(Some(c.clone()));
    jogo::digita('z');
    println!("depois {}", c.valor());

    // dois cliques seguidos: iguais aos do Minecraft, que conta pela tela
    let novo = |x: i32, v: &str| { let c = Campo::novo(x, 20, 80, 12, Componente::letra("")); c.troca(v).unwrap(); t.base().poe(c.clone()); c };
    let (a, b) = (novo(0, "um"), novo(100, "ola meu bem"));
    let clica = |q: i64, x: f64, y: f64| { AGORA.set(q); jogo::clica(x, y, 0, 0) };
    clica(1000, 5.0, 25.0);
    clica(1100, 102.0, 25.0);
    jogo::digita('X');
    println!("na mesma tela {} | {}", a.valor(), b.valor());
    b.troca("ola meu bem").unwrap();
    // um clique que ninguém recebeu não conta como o primeiro
    println!("no vazio {}", clica(2000, 50.0, 90.0));
    clica(2100, 102.0, 25.0);
    jogo::digita('Y');
    println!("depois do vazio {}", b.valor());
    // no começo da segunda palavra, a marca vai do começo da primeira ao fim da segunda
    b.troca("ola meu bem").unwrap();
    let x = 104.0 + SemJogo.largura("ola ") as f64;
    clica(3000, x, 25.0);
    clica(3100, x, 25.0);
    jogo::digita('Z');
    println!("palavra {}", b.valor());

    // quem espera um trabalho terminar: o último chega primeiro, e o erro de um não cala os outros
    let f = Futuro::novo(Rc::new(|| Ok("ok".to_string())));
    f.quando(Rc::new(|v, _| Ok(println!("um {}", v.unwrap()))));
    f.quando(Rc::new(|_, _| { println!("dois"); Err(Ex::nova("java.lang.IllegalStateException", Some("x".into()))) }));
    f.quando(Rc::new(|v, _| Ok(println!("tres {}", v.unwrap()))));
    jogo::tique();
    println!("erros {}", jogo::erros().iter().map(|e| e.texto()).collect::<Vec<_>>().join(";"));
});
