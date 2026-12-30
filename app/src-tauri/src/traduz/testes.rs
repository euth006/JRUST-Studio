use super::*;
use std::path::PathBuf;
use std::process::Command;

fn pasta(n: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("jrust-traduz-{n}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}
fn cargo(p: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO")).args(args).arg("--offline").current_dir(p).env("CARGO_TARGET_DIR", p.join("target")).output().unwrap()
}
/// Traduz, compila e roda `uso` com o resultado. Devolve o que ele escreveu e o relatório.
fn roda(n: &str, java: &[(&str, &str)], uso: &str) -> (String, Vec<Value>) {
    let p = pasta(n);
    let fontes: Vec<_> = java.iter().map(|(n, t)| (n.to_string(), Ok(t.to_string()))).collect();
    let t = traduz("teste", &fontes, &mut |a| {
        let _ = std::fs::remove_dir_all(p.join("src"));
        grava(&p, a)?;
        let o = cargo(&p, &["check", "--message-format=json", "--quiet"]);
        let e = erros_do_cargo(&String::from_utf8_lossy(&o.stdout));
        assert!(o.status.success() || !e.is_empty(), "{}", String::from_utf8_lossy(&o.stderr));
        Ok(e)
    })
    .unwrap();
    std::fs::write(p.join("src/main.rs"), format!("use teste::apoio::*;\nfn main() {{\n{uso}\n}}\n")).unwrap();
    let o = cargo(&p, &["run", "--quiet"]);
    let s = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(o.status.success(), "{}\n{s}", String::from_utf8_lossy(&o.stderr));
    std::fs::remove_dir_all(p).unwrap();
    (s, t.classes)
}
fn estado<'a>(c: &'a [Value], n: &str) -> &'a str {
    c.iter().find(|x| x["nome"] == n).unwrap()["estado"].as_str().unwrap()
}

#[test]
fn faz_o_mesmo_que_o_java() {
    let java = r#"package m;
import java.util.ArrayList;
import java.util.List;
public final class A {
   static String junta(List<String> l) {
      StringBuilder o = new StringBuilder();
      for (String s : l) { if (s == null || s.isEmpty()) { continue; } o.append(s).append('\n').append('{').append(1.0); }
      return o.toString();
   }
   static int volta(int a) { return a * 31 + (a >>> 3) - (byte)a; }
   static int laco(int n) {
      int t = 0;
      for (int i = 0; i < n; i++) { if (i % 2 == 0) { continue; } if (i > 7) { break; } t += i; }
      return t;
   }
   static String tenta(String s) {
      try {
         return "v" + Integer.parseInt(s);
      } catch (NumberFormatException e) {
         return e.getMessage();
      } 
   }
   static List<Integer> partilha() {
      List<Integer> a = new ArrayList<>();
      List<Integer> b = a;
      b.add(1);
      a.add(2);
      return b;
   }
   static String achado(String s) { String r = null; if (s.length() > 2) { r = s.substring(1); } return r; }
   static int tam(String s) { return achado(s).length(); }
   static String qual(int n) { return switch (n) { case 1, 2 -> "pouco"; default -> n + "" + 'x'; }; }
}"#;
    let (s, c) = roda(
        "igual",
        &[("m.A", java)],
        r#"use teste::a::A;
    let l = |v: &[&str]| Lista::nova(v.iter().map(|x| x.to_string()).collect());
    println!("{:?}", A::junta(l(&["a", "", "é"])).unwrap());
    println!("{} {}", A::volta(i32::MAX), A::volta(-200));
    println!("{:?}", A::laco(20).unwrap());
    println!("{} | {}", A::tenta("12".into()).unwrap().unwrap(), A::tenta("1x".into()).unwrap().unwrap());
    println!("{}", A::partilha().unwrap().texto());
    println!("{:?} {:?}", A::achado("abc".into()).unwrap(), A::achado("ab".into()).unwrap());
    println!("{}", A::tam("ab".into()).unwrap_err().texto());
    println!("{} {}", A::qual(2), A::qual(9));"#,
    );
    // os valores vieram do Java 21 rodando a mesma classe
    assert_eq!(s, "\"a\\n{1.0é\\n{1.0\"\n-1879048223 536864631\n16\nv12 | For input string: \"1x\"\n[1, 2]\nSome(\"bc\") None\njava.lang.NullPointerException\npouco 9x\n");
    assert_eq!(estado(&c, "m.A"), "toda", "{c:#?}");
}

#[test]
fn diz_o_que_nao_converteu() {
    let java = r#"package m;
import net.minecraft.client.Minecraft;
public class B {
   private int n = 1;
   public int soma(int a) { n += a; return n; }
   public void tela() { Minecraft.getInstance().stop(); }
   public void usa() { tela(); }
   static String[] vetor(java.util.List<String> l) { return l.toArray(String[]::new); }
   B.@Nullable E nota(@Nullable String @Nullable [] x) { return null; }
   public static final class E extends java.io.IOException { E(String s) { super("ops " + s); } }
   static void erra() throws E { throw new E("x"); }
}"#;
    let tela = "package m; import net.minecraft.client.gui.screens.Screen; public class T extends Screen { T() { super(null); } }";
    let (s, c) = roda("parte", &[("m.B", java), ("m.T", tela), ("m.Q", "package m; class Q { ??? }"), ("m.G", "package m; class G { T tela; int n() { return 1; } }")], "let b = teste::b::B::novo(); b.soma(2); println!(\"{}\", b.soma(3)); let e = teste::b::B::erra().unwrap_err(); println!(\"{} {}\", e.texto(), e.eh(\"java.io.IOException\"));");
    assert_eq!(s, "6\nm.B$E: ops x true\n");
    assert_eq!([estado(&c, "m.B"), estado(&c, "m.T"), estado(&c, "m.Q")], ["parte", "nada", "nada"]);
    // quem guarda uma classe que ficou de fora diz qual, sem depender do erro do Rust
    assert_eq!(c.iter().find(|x| x["nome"] == "m.G").unwrap()["motivo"], "usa T, que não foi convertida");
    let b = c.iter().find(|x| x["nome"] == "m.B").unwrap();
    let m = |n: &str| b["metodos"].as_array().unwrap().iter().find(|x| x["nome"] == n).unwrap().clone();
    assert!(m("tela")["motivo"].as_str().unwrap().contains("Minecraft"), "{b:#}");
    assert!(m("vetor")["motivo"].is_string() && m("nota")["ok"] == true, "{b:#}");
    // compila, mas chama um que não foi convertido
    assert_eq!((m("usa")["ok"].as_bool(), m("usa")["depende"].as_str()), (Some(true), Some("B.tela")));
    assert!(c.iter().find(|x| x["nome"] == "m.T").unwrap()["motivo"].as_str().unwrap().contains("do Minecraft"));
}

#[test]
fn metodo_que_o_rust_recusa_sai_do_convertido() {
    let f = vec![("m.C".to_string(), Ok("package m; class C { static int a() { return 1; } static int b() { return a(); } }".to_string()))];
    let mut n = 0;
    let t = traduz("teste", &f, &mut |a| {
        n += 1;
        let s = &a["src/c.rs"];
        let l = s.lines().position(|l| l.contains("return 1;"));
        Ok(l.map(|l| ("src/c.rs".to_string(), l + 1, "não gostei".to_string())).into_iter().collect())
    })
    .unwrap();
    assert_eq!(n, 2);
    let m = &t.classes[0]["metodos"];
    assert!(m[0]["motivo"].as_str().unwrap().contains("não gostei") && m[1]["depende"] == "C.a", "{m:#}");
    assert!(t.arquivos["src/c.rs"].contains("NÃO CONVERTIDO"));
}

/// Traduz uma classe sem chamar o Rust. Devolve o estado e o motivo.
fn le_so(java: String) -> (String, String) {
    let t = traduz("teste", &[("m.F".into(), Ok(java))], &mut |_| Ok(vec![])).unwrap();
    (t.classes[0]["estado"].as_str().unwrap().into(), t.classes[0]["motivo"].to_string())
}
fn com_expr(e: &str) -> String {
    format!("package m; class F {{ static int f(int a) {{ return {e}; }} }}")
}

#[test]
fn codigo_fundo_demais_vira_aviso() {
    let n = 100_000;
    let em = |a: &str, meio: &str, b: &str| format!("{}{meio}{}", a.repeat(n), b.repeat(n));
    let corpo = |c: String| format!("package m; class F {{ static void f(int a) {{ {c} }} }}");
    for (nome, java) in [
        ("parênteses", com_expr(&em("(", "a", ")"))),
        ("não", com_expr(&em("!", "a", ""))),
        ("cast", com_expr(&em("(int)", "a", ""))),
        ("soma", com_expr(&em("a+", "a", ""))),
        ("chamadas", com_expr(&em("", "a", ".b()"))),
        ("índices", com_expr(&em("", "a", "[0]"))),
        ("depois", com_expr(&em("", "a", "++"))),
        ("escolhas", com_expr(&em("a?a:", "a", ""))),
        ("lambdas", com_expr(&em("a->", "a", ""))),
        ("argumentos", com_expr(&em("f(", "a", ")"))),
        // cada nível abre um parêntese e continua com uma conta comprida
        ("misturado", com_expr(&format!("{}a{}", "(".repeat(900), format!("{})", "+a".repeat(900)).repeat(900)))),
        ("atribui", corpo(em("a=", "a", ";").replacen(&";".repeat(n), ";", 1))),
        ("blocos", corpo(em("{", "", "}"))),
        ("ifs", corpo(em("if(a>0)", ";", ""))),
        ("rótulos", corpo(em("x:", ";", ""))),
        ("elses", corpo(em("if(a>0){}else ", "{}", ""))),
        ("tipos", format!("package m; class F {{ {} x; }}", em("L<", "L", ">"))),
        ("curingas", format!("package m; class F {{ L<{} L> x; }}", "? extends ".repeat(n))),
        ("classes", format!("package m; {}", em("class F {", "", "}"))),
    ] {
        let (estado, motivo) = le_so(java);
        assert!(estado == "nada" && motivo.contains("níveis demais"), "{nome}: {estado} {motivo}");
    }
}

#[test]
fn codigo_comprido_de_verdade_continua_convertendo() {
    for java in [
        com_expr(&format!("{}a{}", "(".repeat(150), ")".repeat(150))),
        com_expr(&format!("a{}", "+a".repeat(3000))),
        format!("package m; class F {{ static int f(int a) {{ {}{{ return 0; }} }} }}", (0..300).map(|i| format!("if (a == {i}) {{ return {i}; }} else ")).collect::<String>()),
        // muitas contas curtas em métodos seguidos não se somam
        format!("package m; class F {{ {} }}", (0..300).map(|i| format!("static int f{i}(int a) {{ return a{}; }}\n", "+a".repeat(100))).collect::<String>()),
    ] {
        let (estado, motivo) = le_so(java);
        assert_eq!(estado, "toda", "{motivo}");
    }
}

#[test]
fn casts_seguidos_nao_travam_a_leitura() {
    let t = std::time::Instant::now();
    assert_eq!(le_so(com_expr(&format!("{}a", "(int)".repeat(22)))).0, "toda");
    assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
}
