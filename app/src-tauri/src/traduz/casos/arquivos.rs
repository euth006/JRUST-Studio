use std::time::Instant;
use teste::pacotes::*;
// num arquivo grande, o tempo cresce com o tamanho, e não com o quadrado dele
let rapido = |n: &str, f: &mut dyn FnMut() -> String| { let t = Instant::now(); let r = f(); let ok = t.elapsed().as_secs() < 10; println!("{n} {r} {}", if ok { "a tempo" } else { "DEMOROU" }) };
let le = |t: &str| le_toml(t).map(|c| c.pares().len()).map_err(|e| e.texto());
let n = 60_000;
rapido("listas", &mut || { let c = le_toml(&"[[mods]]\nmodId = \"a\"\n".repeat(n)).unwrap(); c.ponto("mods").unwrap().eh_lista().unwrap().itens().len().to_string() });
rapido("chaves", &mut || format!("{:?}", le(&(0..n).map(|i| format!("chave-comprida-{i} = 1\n")).collect::<String>())));
rapido("tabelas", &mut || format!("{:?}", le(&(0..n).map(|i| format!("[a{i}.b]\n[a{i}]\n")).collect::<String>())));
println!("repetida {:?}", le("[a]\n[a]\n"));
println!("fundo bom {:?}", le(&format!("{}x = 1\n", "a.".repeat(100))));
let f = |t: String| le(&t).is_err();
println!("fundo demais {} {} {}", f(format!("{}x = 1\n", "a.".repeat(20_000))), f(format!("[{}x]\n", "a.".repeat(20_000))), f((0..400).fold("1".into(), |v, _| format!("{{{}x = {v}}}", "a.".repeat(50))).replacen("{", "b = {", 1)));
let maior = |t: String| le(&t).is_ok();
println!("no limite {} {}", maior(format!("{}x = 1\n", "a.".repeat(400))), maior((0..400).map(|i| format!("[[{}a]]\n", "a.".repeat(i))).collect()));

let bits = |n: usize, v: &[(u32, u32)]| { let (mut o, mut k) = (vec![], 0); for (x, q) in v.iter().cycle().take(n * v.len()) { for i in 0..*q { if k % 8 == 0 { o.push(0u8) } let u = o.len() - 1; o[u] |= ((x >> i & 1) as u8) << (k % 8); k += 1; } } (o, k) };
// blocos vazios, com os códigos fixos, e um último bloco também vazio
rapido("blocos", &mut || { let (mut d, k) = bits(400_000, &[(0b010, 3), (0, 7)]); if k % 8 != 0 { d.push(0) } d.extend([3, 0]); infla(&d).unwrap().0.len().to_string() });

// uma imagem pequena com muito mais dados do que ela usa
let png = |l: u32, a: u32, dados: &[u8]| { let mut o = b"\x89PNG\r\n\x1a\n".to_vec(); let mut p = |t: &[u8], d: &[u8]| { o.extend((d.len() as u32).to_be_bytes()); o.extend(t); o.extend(d); o.extend([0; 4]) }; p(b"IHDR", &[l.to_be_bytes(), a.to_be_bytes()].concat().into_iter().chain([8, 0, 0, 0, 0]).collect::<Vec<_>>()); p(b"IDAT", dados); p(b"IEND", &[]); o };
let cru = |v: &[u8]| { let mut o = vec![0x78, 1]; for (i, c) in v.chunks(65535).enumerate() { o.push(((i + 1) * 65535 >= v.len()) as u8); o.extend((c.len() as u16).to_le_bytes()); o.extend((!(c.len() as u16)).to_le_bytes()); o.extend(c); } o };
println!("certa {:?}", Imagem::le(&png(1, 2, &cru(&[0, 7, 0, 9]))).unwrap().rgba());
println!("sobra pouco {}", Imagem::le(&png(1, 1, &cru(&[0; 70_000]))).is_ok());
let muito = cru(&vec![0; 3_000_000]);
println!("sobra muito {} {}", Imagem::le(&png(1, 1, &muito)).is_ok(), infla_ate(&muito[2..], 100).unwrap().0.len() < 100_000);
println!("falta {}", Imagem::le(&png(16384, 16384, &cru(&[0; 10]))).is_ok());
