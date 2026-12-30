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

/// Os casos em que o Rust compilava, mas dava outro valor. O esperado veio do Java 21 rodando a mesma classe.
#[test]
fn contas_nomes_e_ordem_iguais_aos_do_java() {
    let java = r#"package m;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.Set;
public class R {
   private int n = 1;
   private int x;
   private List<String> nomes = new ArrayList<>();
   R(int x) { x = 10; }
   int campo() { return x; }
   int inc() { n += 5; return n; }
   int soma() { return n + inc(); }
   String junta() { return n + ":" + inc() + ":" + n; }
   int caso() { switch (n) { case 1: n = 7; break; default: n = 0; } return n; }
   int passa() { for (String s : nomes) { nomes = new ArrayList<>(); } return nomes.size(); }
   static int aperta() { return (byte)255; }
   static String apertos() { return (short)40000 + " " + (int)(char)-1 + " " + (int)5000000000L + " " + (byte)-129 + " " + (byte)'é'; }
   static int nomes() { int fooBar = 1; int foo_bar = 2; return fooBar * 10 + foo_bar; }
   static int fooBar() { return 3; }
   static int foo_bar() { return 4; }
   static int metodos() { return fooBar() * 10 + foo_bar(); }
   static String guarda() { int[] a = new int[3]; int i = 1; int r = a[i++] = 9; return r + " " + i + " " + a[1] + " " + a[2]; }
   static String tira() { List<String> l = new ArrayList<>(); l.add("abc"); l.add("xyz"); return l.remove(0).substring(1) + l.size(); }
   static String posicao() { List<Integer> l = new ArrayList<>(); l.add(7); l.add(0); l.remove(0); int p = 0; l.remove(p); return "" + l.size(); }
   static String valor() { List<Integer> l = new ArrayList<>(); l.add(7); l.add(1); Integer v = 7; l.remove(v); l.remove((Integer)1); return "" + l.size(); }
   static String longos() { List<Long> l = new ArrayList<>(); l.add(7L); l.remove(7L); return "" + l.size(); }
   static String dorme() { try { Thread.sleep(-1); return "nada"; } catch (IllegalArgumentException e) { return e.getMessage(); } catch (InterruptedException e) { return "x"; } }
   static int um(List<String> l) { l.add("a"); return l.size(); }
   static String padrao() { List<String> l = new ArrayList<>(); Map<Integer, Integer> m = new HashMap<>(); return m.getOrDefault(um(l), um(l)) + " " + m.getOrDefault(9, 4); }
   static int padraoNome(Map<Integer, Integer> m, int padrao) { return m.getOrDefault(padrao, 1); }
   static int depois(int antes) { int b = antes++; return antes * 10 + b; }
   static String cap() { int i = 2; List<String> l = new ArrayList<>(i++); try { l = new ArrayList<>(-i); } catch (IllegalArgumentException e) { return i + e.getMessage(); } return "nada"; }
   static String repetido(String a) { try { return "" + Set.of("b", a).size(); } catch (IllegalArgumentException e) { return e.getMessage(); } }
   static String pula(List<String> l, long k) { try { return "" + l.stream().skip(k).count(); } catch (IllegalArgumentException e) { return e.getMessage(); } }
   static int acha(String s, int c) { return s.indexOf(c); }
   static String letras(String s) { StringBuilder o = new StringBuilder(); for (int i = 0; i < s.length(); i++) { o.append(s.charAt(i)); } return o.toString(); }
   static String oitavas() { return "\0001\101\47\477"; }
   static String escolhe(boolean b) { return "" + (b ? 'a' : 0); }
   static long agora(Hora h) { return h.ler(); }
   static boolean relogio() { return agora(System::currentTimeMillis) > 0L; }
   static String arvore() { No a = new No("a", new ArrayList<>()); No b = new No("b", List.of(a)); return b.toString() + b.equals(new No("b", List.of(new No("a", List.of())))); }
   static int afirma(int a) { assert a > 0 : "menor"; return a; }
   interface Hora { long ler(); }
   record No(String nome, List<No> filhos) {}
   public static void main(String[] z) {
      System.out.println(new R(1).campo());
      System.out.println(new R(1).soma());
      System.out.println(new R(1).junta());
      System.out.println(new R(1).caso());
      System.out.println(new R(1).passa());
      System.out.println(aperta());
      System.out.println(apertos());
      System.out.println(nomes());
      System.out.println(metodos());
      System.out.println(guarda());
      System.out.println(tira());
      System.out.println(posicao());
      System.out.println(valor());
      System.out.println(longos());
      System.out.println(dorme());
      System.out.println(padrao());
      Map<Integer, Integer> m = new HashMap<>();
      m.put(5, 6);
      System.out.println(padraoNome(m, 5));
      System.out.println(depois(4));
      System.out.println(cap());
      System.out.println(repetido("b") + " " + repetido("c"));
      System.out.println(pula(List.of("a", "b"), -1) + " " + pula(List.of("a", "b"), 1));
      System.out.println(acha("a😀b", 0x1F600) + " " + acha("a😀b", 'b') + " " + acha("a", 'z'));
      System.out.println(letras("a😀b"));
      System.out.println(oitavas().replace("\0", "0"));
      System.out.println(escolhe(true));
      System.out.println(relogio());
      System.out.println(arvore());
      System.out.println(afirma(-1));
   }
}"#;
    let (s, c) = roda("contas", &[("m.R", java)], "teste::r::R::main(Vetor::de(vec![])).unwrap();");
    assert_eq!(estado(&c, "m.R"), "toda", "{c:#?}");
    assert_eq!(
        s.lines().collect::<Vec<_>>(),
        [
            "0",
            "7",
            "1:6:6",
            "7",
            "0",
            "-1",
            "-25536 65535 705032704 127 -23",
            "12",
            "34",
            "9 2 9 0",
            "bc1",
            "0",
            "0",
            "0",
            "timeout value is negative",
            "2 4",
            "6",
            "54",
            "3Illegal Capacity: -3",
            "duplicate element: b 2",
            "-1 1",
            "1 3 -1",
            "a😀b",
            "01A''7",
            "a",
            "true",
            "No[nome=b, filhos=[No[nome=a, filhos=[]]]]true",
            "-1",
        ]
    );
}

#[test]
fn o_que_o_rust_faria_diferente_nao_conta_como_convertido() {
    let java = r#"package m;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
public class D {
   int n;
   static D novo() { return new D(); }
   static int conta(List<String> l) { l.add("a"); return l.size(); }
   static void vista(List<String> l) { l.subList(0, 1).clear(); }
   static int soma(List<String> l) { int t = l.size(); for (String s : l) { t += s.length(); } return t; }
   static int solta(List<String> l) { l.clear(); return 0; }
   static List<String> mesma(List<String> l) { return l; }
   static int passa(List<String> l) { return soma(l.subList(0, 1)); }
   static int limpa(List<String> l) { return solta(l.subList(0, 1)); }
   static int devolve(List<String> l) { return mesma(l.subList(0, 1)).size(); }
   static List<String> guarda(List<String> l) { List<String> v = l.subList(0, 1); return v; }
   static void chaves(Map<String, String> m) { m.keySet().remove("a"); }
   static void duvida(List<Integer> l) { l.remove(l.get(0)); }
   static int alvo() { return novo().n += 1; }
   static boolean caixas(Integer a, Integer b) { return a == b; }
   static int le(List<String> l) { int t = 0; for (String s : l.subList(0, 1)) { t += s.length(); } return t + l.subList(0, 1).size() + new ArrayList<>(l.subList(0, 1)).size(); }
}"#;
    let t = traduz("teste", &[("m.D".into(), Ok(java.into()))], &mut |_| Ok(vec![])).unwrap();
    let bons: Vec<&str> = t.classes[0]["metodos"].as_array().unwrap().iter().filter(|m| m["ok"] == true).map(|m| m["nome"].as_str().unwrap()).collect();
    assert_eq!(bons, ["novo", "conta", "soma", "solta", "mesma", "passa", "le", "construtor"]);
}

#[test]
fn java_cortado_ou_incomum_nao_trava_nem_derruba() {
    let java = r#"package m; import java.util.List; @Deprecated(since = "1") public class F<T> extends G implements H { @A int[] x = {1, 2}; enum E { A(1), B { } ; int y; } record R(int a) { R { a = 1; } }
static { x = 1; } int f(int a, String... b) throws X { assert a > 0 : "x"; for (int i = 0, j = 1; i < 1; i++) { continue; } for (var s : b) { break; } do { a++; } while (a < 3);
try (var r = g()) { a = (int) 'c'; } catch (A | B e) { throw e; } finally { } switch (a) { case 1: return 1; default: } l: while (true) { break l; }
Runnable q = () -> { }; int z = switch (a) { case 1, 2 -> 3; default -> { yield 4; } }; synchronized (this) { } return a > 1 ? b.length : new int[]{1}[0]; } }"#;
    for (i, _) in java.char_indices() {
        let _ = le_so(java[..i].into());
    }
    for c in ["int x = {1}; ", "int x = {}; ", "var x = {1}; "] {
        let (e, m) = le_so(format!("package m; class F {{ static void f() {{ {c} }} }}"));
        assert!(e == "nada" && m.contains('{'), "{m}");
    }
    // cada List.of é lido duas vezes: sem limite, 60 níveis não terminariam
    let java = format!("package m; import java.util.List; class F {{ static void f() {{ var x = {}1{}; }} }}", "List.of(".repeat(60), ")".repeat(60));
    let t = traduz("teste", &[("m.F".into(), Ok(java))], &mut |_| Ok(vec![])).unwrap();
    assert!(t.classes[0]["metodos"][0]["motivo"].as_str().unwrap().contains("contas demais"), "{:#?}", t.classes);
}

#[test]
fn todas_as_classes_do_arquivo_entram() {
    let f = |n: &str, t: &str| (n.to_string(), Ok(t.to_string()));
    let ab = "package m; public class A { static int a() { return B.b(); } } class B { static int b() { return 2; } } interface C { int c(); }";
    let t = traduz("teste", &[f("m.A", ab), f("m.B", "package m; class B { static int outra() { return 3; } }")], &mut |_| Ok(vec![])).unwrap();
    let nomes: Vec<&str> = t.classes.iter().map(|c| c["nome"].as_str().unwrap()).collect();
    assert_eq!(nomes, ["m.A", "m.B", "m.C"]);
    assert!(t.classes.iter().all(|c| c["estado"] == "toda"), "{:#?}", t.classes);
    // a primeira que chegou é a que vale
    assert!(t.arquivos["src/b.rs"].contains("fn b()"), "{}", t.arquivos["src/b.rs"]);
    assert_eq!(le_so("package m; class A { } lixo".into()).0, "nada");
}

#[test]
fn nomes_que_o_projeto_rust_ja_usa() {
    let classe = |p: &str, n: &str, c: &str| (format!("{p}.{n}"), format!("package {p}; public class {n} {{ {c} }}"));
    let v = [
        classe("m", "Lib", "public static int v() { return 1; }"),
        classe("m", "Main", "public static int v() { return Lib.v() * 10 + 2; }"),
        classe("m", "Apoio", "public static int v() { return Main.v() * 10 + 3; }"),
        classe("m.a", "Mod", "public static int v() { return 4; }"),
        classe("m.a", "Config", "public int v() { return 5; } public static Config cria() { return new Config(); }"),
        classe("m.a", "Faz", "public static Config faz() { return Config.cria(); }"),
        classe("m.b", "Config", "static int v() { return 6; } static int texto() { return 7; } static int fooBar() { return 8; } static int foo_bar() { return 9; }"),
        ("m.b.Usa".into(), "package m.b; import m.Apoio; import m.a.Faz; import m.a.Mod; public class Usa { static int v() { return Config.v() * 100000 + Faz.faz().v() * 10000 + Mod.v() * 1000 + Apoio.v(); } static int w() { return Config.texto() * 100 + Config.fooBar() * 10 + Config.foo_bar(); } }".into()),
    ];
    let v: Vec<(&str, &str)> = v.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let (s, c) = roda("nomes", &v, "println!(\"{} {}\", teste::b::usa::Usa::v(), teste::b::usa::Usa::w());");
    assert!(c.iter().all(|c| c["estado"] == "toda"), "{c:#?}");
    assert_eq!(s, "654123 789\n");
}

#[test]
fn trim_so_tira_ate_o_espaco_comum() {
    // no Java, `trim` deixa o espaço de largura fixa e o U+2003, e tira os caracteres de controle
    let java = r#"package m; public class A { public static String nome(String a) { return a.trim() + "!"; } }"#;
    let (s, c) = roda("trim", &[("m.A", java)], r#"println!("{:?}", teste::a::A::nome(" \t\u{0}oi eu\n ".to_string())); println!("{:?}", teste::a::A::nome("\u{2003}x\u{a0}".to_string()));"#);
    assert_eq!(estado(&c, "m.A"), "toda", "{c:#?}");
    assert_eq!(s, "\"oi eu!\"\n\"\\u{2003}x\\u{a0}!\"\n");
}
