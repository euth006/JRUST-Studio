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
    let t = traduz("teste", &fontes, true, &mut |a| {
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
   static String[] vetor(java.util.List<String> l) { return l.toArray(new String[0]); }
   B.@Nullable E nota(@Nullable String @Nullable [] x) { return null; }
   public static final class E extends java.io.IOException { E(String s) { super("ops " + s); } }
   static void erra() throws E { throw new E("x"); }
}"#;
    let tela = "package m; import net.minecraft.world.entity.Mob; public class T extends Mob { T() { super(null); } }";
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
    let t = traduz("teste", &f, true, &mut |a| {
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

const MOD: &str = r#"package m;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.KeyMapping.Category;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.common.Mod;
import net.neoforged.neoforge.client.event.ClientTickEvent;
import net.neoforged.neoforge.client.event.ScreenEvent.Init.Post;
import net.neoforged.neoforge.common.NeoForge;
@Mod("m")
public final class Meu {
   private static final Category CAT = new Category(Identifier.fromNamespaceAndPath("m", "main"));
   private static final KeyMapping ABRE = new KeyMapping("key.m.abre", 14, CAT);
   public Meu(IEventBus bus) {
      bus.addListener(e -> { e.registerCategory(CAT); e.register(ABRE); });
      NeoForge.EVENT_BUS.addListener(this::aoAbrir);
      NeoForge.EVENT_BUS.addListener(this::aoTique);
   }
   private void aoAbrir(Post e) {
      Screen s = e.getScreen();
      if (s instanceof TitleScreen) {
         e.addListener(new Botao(6, 8, Cor.ROSA, Component.translatable("m.abre"), () -> Minecraft.getInstance().gui.setScreen(new Lista(s))));
         e.addListener(new Botao(6, 40, Cor.AZUL, Component.literal("falta"), () -> new java.util.zip.ZipFile("x").close()));
      }
   }
   private void aoTique(ClientTickEvent.Post e) {
      while (ABRE.consumeClick()) { Minecraft.getInstance().gui.setScreen(new Lista(Minecraft.getInstance().gui.screen())); }
   }
}
"#;
const BOTAO: &str = r#"package m;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractButton;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.client.input.InputWithModifiers;
import net.minecraft.network.chat.Component;
class Botao extends AbstractButton {
   private final Cor cor;
   private final Runnable faz;
   Botao(int x, int y, Cor cor, Component t, Runnable faz) { super(x, y, 60, 20, t); this.cor = cor; this.faz = faz; }
   public void onPress(InputWithModifiers i) { this.faz.run(); }
   protected void extractContents(GuiGraphicsExtractor g, int mx, int my, float a) {
      g.fill(this.getX(), this.getY(), this.getX() + this.getWidth(), this.getY() + this.getHeight(), this.isHovered() ? -1 : this.cor.rgb);
      g.text(Minecraft.getInstance().font, this.getMessage(), this.getX() + 2, this.getY() + 6, -1, false);
   }
   protected void updateWidgetNarration(NarrationElementOutput o) { this.defaultButtonNarrationText(o); }
}
"#;
const COR: &str = "package m; enum Cor { ROSA(-65281, \"a|b\"), AZUL(-16776961, \"c\"); final int rgb; final String[] partes; Cor(int rgb, String t) { this.rgb = rgb; this.partes = t.split(\"\\\\|\"); } int quantas() { return this.partes.length; } }";
const FUNDO: &str = r#"package m;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
abstract class Fundo extends Screen {
   protected int aberturas;
   Fundo(Component t) { super(t); }
   protected void init() { this.aberturas++; }
   public void extractBackground(GuiGraphicsExtractor g, int mx, int my, float a) { this.extractBlurredBackground(g); }
}
"#;
const LISTA: &str = r#"package m;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
class Lista extends Fundo {
   private final Screen pai;
   private int rolou = 5;
   Lista(Screen pai) { super(Component.literal("Lista")); this.pai = pai; }
   protected void init() { super.init(); this.addRenderableWidget(new Botao(this.width - 60, 0, Cor.AZUL, Component.literal("Sair"), this::onClose)); }
   public void extractRenderState(GuiGraphicsExtractor g, int mx, int my, float a) {
      super.extractRenderState(g, mx, my, a);
      g.enableScissor(0, 0, this.width, 50);
      g.text(this.font, this.title.getString() + this.aberturas + "/" + this.rolou, 1, 2, -1);
      g.disableScissor();
   }
   public boolean mouseScrolled(double x, double y, double dx, double dy) { this.rolou = Math.clamp(this.rolou - (int)Math.round(dy * 2.5), 0, 9); return true; }
   public void onClose() { this.minecraft.gui.setScreen(this.pai); }
}
"#;

#[test]
fn mod_com_botao_tecla_e_tela_funciona_sem_o_jogo() {
    let uso = r#"
    use teste::jogo::{self, Gui, Traco};
    use teste::cor::Cor;
    fn comeca(e: jogo::Eventos) -> J<()> { teste::meu::Meu::novo(e); Ok(()) }
    let teclas = jogo::liga(comeca);
    println!("tecla {} {} {:?}", teclas[0].nome, teclas[0].tecla, teclas[0].categoria);
    println!("enum {} {} {}", Cor::ROSA.quantas(), Cor::AZUL.quantas(), Cor::ROSA.dados().partes.itens().join("+"));
    jogo::janela(200, 100);
    jogo::tela_do_jogo(Some("title"));
    jogo::tela_pronta();
    let ver = |x, y| for t in jogo::desenha(&Gui.tela().unwrap(), x, y, 0.0) { println!("  {t:?}") };
    ver(10, 10);
    println!("fora {} dentro {}", jogo::clica(150.0, 50.0, 0, 0), jogo::clica(10.0, 10.0, 0, 0));
    println!("trocou {}", jogo::troca_pedida());
    ver(0, 0);
    println!("rola {}", jogo::rola(1.0, 1.0, 0.0, -1.0));
    jogo::janela(300, 100);
    ver(299, 0);
    jogo::tecla("key.keyboard.escape", 0);
    println!("voltou {:?}", Gui.tela().unwrap().nativa());
    jogo::tela_pronta();
    jogo::clica(10.0, 45.0, 0, 0);
    for e in jogo::erros() { println!("erro {}", e.texto()); }
    teclas[0].clica();
    jogo::tique();
    println!("abriu {}", Gui.tela().unwrap().nativa().is_none());
"#;
    let (s, c) = roda("tela", &[("m.Meu", MOD), ("m.Botao", BOTAO), ("m.Cor", COR), ("m.Fundo", FUNDO), ("m.Lista", LISTA)], uso);
    assert_eq!(
        s,
        r#"tecla key.m.abre key.keyboard.k Id("m", "main")
enum 2 1 a+b
  Caixa([6, 8, 66, 28], -1)
  Texto("m.abre", [8, 14], -1, false)
  Mao
  Caixa([6, 40, 66, 60], -16776961)
  Texto("falta", [8, 46], -1, false)
fora false dentro true
trocou true
  Borra
  Caixa([140, 0, 200, 20], -16776961)
  Texto("Sair", [142, 6], -1, false)
  Corta([0, 0, 200, 50])
  Texto("Lista1/5", [1, 2], -1, true)
  Solta
rola true
  Borra
  Caixa([240, 0, 300, 20], -1)
  Texto("Sair", [242, 6], -1, false)
  Mao
  Corta([0, 0, 300, 50])
  Texto("Lista2/7", [1, 2], -1, true)
  Solta
voltou Some("title")
erro jrust.NaoConvertido: usa new java.util.zip.ZipFile
abriu true
"#
    );
    assert_eq!((estado(&c, "m.Lista"), estado(&c, "m.Cor"), estado(&c, "m.Meu")), ("toda", "toda", "parte"));
    let m = c.iter().find(|x| x["nome"] == "m.Meu").unwrap()["metodos"].as_array().unwrap().iter().find(|m| m["nome"] == "aoAbrir").unwrap();
    assert_eq!(m["motivo"], "em parte: usa new java.util.zip.ZipFile");
}

/// Traduz sem compilar.
fn so_traduz(java: &[(&str, &str)], atual: bool) -> Traduzido {
    let f: Vec<_> = java.iter().map(|(n, t)| (n.to_string(), Ok(t.to_string()))).collect();
    traduz("teste", &f, atual, &mut |_| Ok(vec![])).unwrap()
}

#[test]
fn so_vai_para_o_horizon_quem_tem_por_onde_comecar() {
    let todos = [("m.Meu", MOD), ("m.Botao", BOTAO), ("m.Cor", COR), ("m.Fundo", FUNDO), ("m.Lista", LISTA)];
    let t = so_traduz(&todos, true);
    let a = t.para_horizon("m", "Meu \"mod\"").unwrap();
    assert!(a["src/lib.rs"].contains("mod_api::horizon_mod") && a["src/lib.rs"].contains(r#"const NOME: &str = "Meu \"mod\"";"#) && a["src/lib.rs"].contains("meu::Meu::novo(eventos)"));
    assert!(a["Cargo.toml"].contains("horizon-mod-api") && a.contains_key("src/horizon.rs"));
    // o projeto que a pessoa abre continua compilando sem o Horizon
    assert!(!t.arquivos["Cargo.toml"].contains("horizon-mod-api") && !t.arquivos.contains_key("src/horizon.rs"));
    assert!(!so_traduz(&todos[1..], true).tem_entrada());
    // antes da 26.3 o número 14 era outra tecla
    let velho = so_traduz(&todos, false);
    assert!(velho.classes.iter().find(|c| c["nome"] == "m.Meu").unwrap().to_string().contains("tecla de antes do Minecraft 26.3"));
}

#[test]
fn lista_nova_nao_perde_o_que_recebe() {
    let ruim = "package m; import java.util.ArrayList; import java.util.List; class A { List<String> f() { return new ArrayList<>(new java.util.zip.ZipFile(\"x\").nada()); } static int g() { List<List<String>> l = new ArrayList<>(List.of(new ArrayList<>())); return l.size(); } }";
    let (s, c) = roda("lista", &[("m.A", ruim)], r#"println!("{}", teste::a::A::g());"#);
    assert_eq!(s, "1\n");
    assert!(c[0]["metodos"].as_array().unwrap().iter().any(|m| m["nome"] == "f" && m["ok"] == false), "{c:?}");
}
