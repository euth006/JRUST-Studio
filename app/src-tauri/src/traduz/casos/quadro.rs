use teste::jogo::{self, *};
use teste::quadro::Quadro;
fn ve(x: i32, y: i32) {
    let t = jogo::desenha(&Gui.tela().unwrap(), x, y, 0.0);
    let v: Vec<String> = t.iter().map(|t| match t {
        Traco::Caixa(_, k) => k.to_string(),
        t => format!("{t:?}"),
    }).collect();
    println!("{x} {y}: {}", v.join(" "));
}
jogo::janela(120, 90);
Gui.abre(Some(Quadro::novo())).unwrap();
jogo::tique();
ve(5, 5);
ve(5, 35);
// Tab: vale a peça com o foco, até o mouse andar mais de 7 pontos
jogo::tecla("key.keyboard.tab", 0);
ve(5, 35);
ve(5, 38);
ve(5, 45);
jogo::tecla("key.keyboard.tab", 0);
ve(5, 65);
jogo::tecla("key.keyboard.tab", 0);
ve(5, 65);
jogo::rola(5.0, 65.0, 0.0, 1.0);
ve(5, 65);
let png: Vec<i8> = [137u8, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 3, 0, 0, 0, 2, 8, 6, 0, 0, 0, 157, 116, 102, 26, 0, 0, 0, 17, 73, 68, 65, 84, 120, 156, 99, 96, 100, 98, 102, 129, 97, 6, 100, 14, 0, 3, 8, 0, 61, 6, 185, 164, 149, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130].into_iter().map(|x| x as i8).collect();
for n in ["a", "a", "b"] {
    println!("{}", Quadro::guarda(n.into(), Vetor::de(png.clone())).unwrap());
}
println!("{}", Quadro::largura(Vetor::de(png.clone())).unwrap());
for (id, l, a, p) in jogo::texturas() {
    println!("{} {l}x{a} {}", format!("{}:{}", id.0, id.1), p.len());
}
