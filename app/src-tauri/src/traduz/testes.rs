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
    roda_de(n, java, &Pacote::default(), &|_| uso.into())
}
/// `uso` recebe como o jogo começaria o mod.
fn roda_de(n: &str, java: &[(&str, &str)], pacote: &Pacote, uso: &dyn Fn(&str) -> String) -> (String, Vec<Value>) {
    let p = pasta(n);
    let fontes: Vec<_> = java.iter().map(|(n, t)| (n.to_string(), Ok(t.to_string()))).collect();
    let t = traduz("teste", &fontes, true, pacote, &mut |a| {
        let _ = std::fs::remove_dir_all(p.join("src"));
        grava(&p, a)?;
        let o = cargo(&p, &["check", "--message-format=json", "--quiet"]);
        let e = erros_do_cargo(&String::from_utf8_lossy(&o.stdout));
        assert!(o.status.success() || !e.is_empty(), "{}", String::from_utf8_lossy(&o.stderr));
        Ok(e)
    })
    .unwrap();
    let uso = uso(t.entrada.as_deref().unwrap_or(""));
    std::fs::write(p.join("src/main.rs"), format!("use teste::apoio::*;\nfn main() {{\n{uso}\n}}\n")).unwrap();
    let o = cargo(&p, &["run", "--quiet"]);
    let s = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(o.status.success(), "{}\n{s}\n{:#?}", String::from_utf8_lossy(&o.stderr), motivos(&t.classes));
    std::fs::remove_dir_all(p).unwrap();
    (s, t.classes)
}
/// O que ficou de fora e por quê.
fn motivos(c: &[Value]) -> Vec<String> {
    let um = |x: &Value| x["motivo"].as_str().map(|m| format!("{}: {m}", x["nome"]));
    c.iter().flat_map(|c| um(c).into_iter().chain(c["metodos"].as_array().into_iter().flatten().filter_map(|m| um(m).map(|m| format!("{} {m}", c["nome"]))))).collect()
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
   public void tela() { Minecraft.getInstance().updateReportEnvironment(null); }
   public void usa() { tela(); }
   static String[] vetor(java.util.List<String> l) { return l.toArray(new String[0]); }
   B.@Nullable E nota(@Nullable String @Nullable [] x) { return null; }
   public static final class E extends java.io.IOException { E(String s) { super("ops " + s); } }
   static final class R implements AutoCloseable { int n; public void close() { n = 1; } }
   static int recurso(R r) { try (r) { return r.n; } }
   static int recurso2() { try (R r = new R()) { return r.n; } }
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
    // o close() do mod não pode sumir calado
    assert!(m("recurso")["motivo"].as_str().unwrap().contains("fechado") && m("recurso2")["motivo"].as_str().unwrap().contains("close()"), "{b:#}");
    // compila, mas chama um que não foi convertido
    assert_eq!((m("usa")["ok"].as_bool(), m("usa")["depende"].as_str()), (Some(true), Some("B.tela")));
    assert!(c.iter().find(|x| x["nome"] == "m.T").unwrap()["motivo"].as_str().unwrap().contains("do Minecraft"));
}

#[test]
fn metodo_que_o_rust_recusa_sai_do_convertido() {
    let f = vec![("m.C".to_string(), Ok("package m; class C { static int a() { return 1; } static int b() { return a(); } }".to_string()))];
    let mut n = 0;
    let t = traduz("teste", &f, true, &Pacote::default(), &mut |a| {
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
         e.addListener(new Botao(6, 40, Cor.AZUL, Component.literal("falta"), () -> new java.util.Scanner("x").close()));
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
erro jrust.NaoConvertido: usa new java.util.Scanner
abriu true
"#
    );
    assert_eq!((estado(&c, "m.Lista"), estado(&c, "m.Cor"), estado(&c, "m.Meu")), ("toda", "toda", "parte"));
    let m = c.iter().find(|x| x["nome"] == "m.Meu").unwrap()["metodos"].as_array().unwrap().iter().find(|m| m["nome"] == "aoAbrir").unwrap();
    assert_eq!(m["motivo"], "em parte: usa new java.util.Scanner");
}

/// Traduz sem compilar.
fn so_traduz(java: &[(&str, &str)], atual: bool) -> Traduzido {
    let f: Vec<_> = java.iter().map(|(n, t)| (n.to_string(), Ok(t.to_string()))).collect();
    traduz("teste", &f, atual, &Pacote::default(), &mut |_| Ok(vec![])).unwrap()
}

#[test]
fn so_vai_para_o_horizon_quem_tem_por_onde_comecar() {
    let todos = [("m.Meu", MOD), ("m.Botao", BOTAO), ("m.Cor", COR), ("m.Fundo", FUNDO), ("m.Lista", LISTA)];
    let t = so_traduz(&todos, true);
    let a = t.para_horizon("m", "Meu \"mod\"", &[]).unwrap();
    assert!(a["src/lib.rs"].contains("mod_api::horizon_mod") && a["src/lib.rs"].contains(r#"const NOME: &str = "Meu \"mod\"";"#) && a["src/lib.rs"].contains("meu::Meu::novo(eventos)"));
    assert!(a["Cargo.toml"].contains("horizon-mod-api") && a.contains_key("src/horizon.rs"));
    // o projeto que a pessoa abre continua compilando sem o Horizon
    assert!(!t.arquivos["Cargo.toml"].contains("horizon-mod-api") && !t.arquivos.contains_key("src/horizon.rs"));
    assert!(!so_traduz(&todos[1..], true).tem_entrada());
    // antes da 26.3 o número 14 era outra tecla
    let velho = so_traduz(&todos, false);
    assert!(velho.classes.iter().find(|c| c["nome"] == "m.Meu").unwrap().to_string().contains("tecla de antes do Minecraft 26.3"));
}

const FABRIC: &str = r#"package f;
import com.mojang.blaze3d.platform.InputConstants.Type;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientLifecycleEvents;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper;
import net.fabricmc.fabric.api.client.screen.v1.ScreenEvents;
import net.fabricmc.fabric.api.client.screen.v1.Screens;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.KeyMapping.Category;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
public final class Cliente implements ClientModInitializer {
   private static final Category CAT = Category.register(Identifier.fromNamespaceAndPath("f", "main"));
   private static KeyMapping abre;
   static int tiques;
   static String diario = "";
   public void onInitializeClient() {
      diario = diario + "cliente " + Servicos.PLATAFORMA.nome() + " " + Servicos.PLATAFORMA.tem("outro") + " " + FabricLoader.getInstance().isDevelopmentEnvironment();
      abre = KeyMappingHelper.registerKeyMapping(new KeyMapping("key.f.abre", 104, CAT));
      KeyMappingHelper.registerKeyMapping(new KeyMapping("key.f.outra", Type.KEYBOARD, 324, Category.MISC));
      KeyMappingHelper.registerKeyMapping(new KeyMapping("key.f.mouse", Type.MOUSE, 3, CAT));
      try { KeyMappingHelper.registerKeyMapping(abre); } catch (IllegalArgumentException e) { diario = diario + "|" + e.getMessage(); }
      ClientLifecycleEvents.CLIENT_STARTED.register(mc -> diario = diario + "|comecou " + tiques);
      ClientTickEvents.END_CLIENT_TICK.register(Cliente::aoTique);
      ClientTickEvents.END_CLIENT_TICK.register(mc -> tiques++);
      ScreenEvents.AFTER_INIT.register((mc, tela, l, a) -> {
         if (tela instanceof TitleScreen) {
            Screens.getWidgets(tela).add(new Botao(l - 60, a - 20, Cor.ROSA, Component.literal("oi"), () -> diario = diario + "|clicou"));
         }
      });
   }
   private static void aoTique(Minecraft mc) {
      while (abre.consumeClick()) { diario = diario + "|abre " + (mc.level == null); }
   }
}
"#;
const COMUM: &str = "package f; import net.fabricmc.api.ModInitializer; public class Comum implements ModInitializer { private int n = 2; public void onInitialize() { Cliente.diario = Cliente.diario + \"comum\" + this.n + \" \"; } }";
const SERVICOS: &str = "package f; import java.util.ServiceLoader; public final class Servicos { public static final Plataforma PLATAFORMA = load(Plataforma.class); private static <T> T load(Class<T> c) { return ServiceLoader.load(c).findFirst().orElseThrow(() -> new NullPointerException(\"sem \" + c.getName())); } }";
const PLATAFORMA: &str = "package f; public interface Plataforma { String nome(); boolean tem(String id); }";
const NO_FABRIC: &str = "package f; import net.fabricmc.loader.api.FabricLoader; public class NoFabric implements Plataforma { public String nome() { return \"Fabric\"; } public boolean tem(String id) { return FabricLoader.getInstance().isModLoaded(id); } }";

const FABRIC_JSON: &str = "\u{feff}{\"id\":\"f\",\"entrypoints\":{\"client\":[{\"adapter\":\"default\",\"value\":\"f.Cliente\"}],\"main\":[\"f.Comum\",\"f.Sumiu\"],\"modmenu\":[\"f.Outra\"]}}";

fn do_fabric() -> Vec<(&'static str, &'static str)> {
    // o botão e a cor são os mesmos do mod do NeoForge
    vec![("f.Cliente", FABRIC), ("f.Comum", COMUM), ("f.Servicos", SERVICOS), ("f.Plataforma", PLATAFORMA), ("f.NoFabric", NO_FABRIC)]
}

#[test]
fn mod_do_fabric_comeca_e_responde_ao_jogo() {
    let (botao, cor) = (BOTAO.replace("package m;", "package f;"), COR.replace("package m;", "package f;"));
    let mut todos = do_fabric();
    todos.extend([("f.Botao", botao.as_str()), ("f.Cor", cor.as_str())]);
    let c = Pacote { comecos: Comecos::do_fabric(FABRIC_JSON), ..Default::default() };
    let uso = r#"
    use teste::jogo::{self, Gui};
    use teste::cliente::Cliente;
    fn comeca(eventos: jogo::Eventos) -> J<()> { ENTRADA }
    let teclas = jogo::liga(comeca);
    for e in jogo::erros() { println!("erro {}", e.texto()); }
    for t in &teclas { println!("tecla {} {} {:?}", t.nome, t.tecla, t.categoria); }
    jogo::janela(200, 100);
    jogo::tique();
    jogo::tela_do_jogo(Some("title"));
    jogo::tela_pronta();
    println!("{}", jogo::desenha(&Gui.tela().unwrap(), 0, 0, 0.0).len());
    println!("clicou {}", jogo::clica(141.0, 81.0, 0, 0));
    teclas[0].clica();
    jogo::tique();
    println!("{} {}", Cliente::diario(|x| x.borrow().clone()), Cliente::tiques(|x| *x.borrow()));
    for e in jogo::erros() { println!("erro {}", e.texto()); }
"#;
    let (s, c) = roda_de("fabric", &todos, &c, &|e| uso.replace("ENTRADA", &e.replace("comum::", "teste::comum::").replace("cliente::", "teste::cliente::").replace("apoio::nao", "nao")));
    assert_eq!(
        s,
        r#"erro jrust.NaoConvertido: o fabric.mod.json começa por f.Sumiu, que não existe no mod
tecla key.f.abre key.keyboard.f13 Id("f", "main")
tecla key.f.outra key.keyboard.324 Id("minecraft", "misc")
tecla key.f.mouse key.mouse.right Id("f", "main")
2
clicou true
comum2 cliente Fabric false false|Attempted to register a key mapping twice: key.f.abre|comecou 0|clicou|abre true 2
"#
    );
    for x in &c {
        // `load` recebe uma classe: some, porque quem chama já cria o serviço
        assert!(x["estado"] == "toda" || x["nome"] == "f.Servicos" || x["nome"] == "f.Botao", "{x}");
    }
}

#[test]
fn so_comeca_pelo_que_o_fabric_mod_json_diz() {
    let entrada = |json: &str| {
        let f: Vec<_> = do_fabric().iter().map(|(n, t)| (n.to_string(), Ok(t.to_string()))).collect();
        traduz("teste", &f, true, &Pacote { comecos: Comecos::do_fabric(json), ..Default::default() }, &mut |_| Ok(vec![])).unwrap().entrada
    };
    let e = entrada(r#"{"entrypoints":{"client":["f.Cliente"]}}"#).unwrap();
    assert!(e.contains("on_initialize_client") && !e.contains("Comum"), "{e}");
    assert_eq!(entrada(r#"{"entrypoints":{"client":["f.Sumiu"]}}"#), None);
    assert_eq!(entrada("{}"), None);
    // um método solto ou um campo no lugar da classe
    assert_eq!(entrada(r#"{"entrypoints":{"client":["f.Cliente::comeca"]}}"#), None);
}

#[test]
fn servico_com_duas_classes_fica_por_fazer() {
    let mut v = do_fabric();
    v.push(("f.Outra", "package f; public class Outra implements Plataforma { public String nome() { return \"\"; } public boolean tem(String id) { return true; } }"));
    let t = so_traduz(&v, true);
    assert!(t.classes.iter().find(|c| c["nome"] == "f.Servicos").unwrap().to_string().contains("mais de uma classe faz Plataforma"), "{:?}", t.classes);
}

#[test]
fn lista_nova_nao_perde_o_que_recebe() {
    let ruim = "package m; import java.util.ArrayList; import java.util.List; class A { List<String> f() { return new ArrayList<>(new java.util.zip.ZipFile(\"x\").nada()); } static int g() { List<List<String>> l = new ArrayList<>(List.of(new ArrayList<>())); return l.size(); } }";
    let (s, c) = roda("lista", &[("m.A", ruim)], r#"println!("{}", teste::a::A::g());"#);
    assert_eq!(s, "1\n");
    assert!(c[0]["metodos"].as_array().unwrap().iter().any(|m| m["nome"] == "f" && m["ok"] == false), "{c:?}");
}

/// Traduz uma classe sem chamar o Rust. Devolve o estado e o motivo.
fn le_so(java: String) -> (String, String) {
    let t = traduz("teste", &[("m.F".into(), Ok(java))], true, &Pacote::default(), &mut |_| Ok(vec![])).unwrap();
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
    let t = traduz("teste", &[("m.D".into(), Ok(java.into()))], true, &Pacote::default(), &mut |_| Ok(vec![])).unwrap();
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
    let t = traduz("teste", &[("m.F".into(), Ok(java))], true, &Pacote::default(), &mut |_| Ok(vec![])).unwrap();
    assert!(t.classes[0]["metodos"][0]["motivo"].as_str().unwrap().contains("contas demais"), "{:#?}", t.classes);
}

#[test]
fn todas_as_classes_do_arquivo_entram() {
    let f = |n: &str, t: &str| (n.to_string(), Ok(t.to_string()));
    let ab = "package m; public class A { static int a() { return B.b(); } } class B { static int b() { return 2; } } interface C { int c(); }";
    let t = traduz("teste", &[f("m.A", ab), f("m.B", "package m; class B { static int outra() { return 3; } }")], true, &Pacote::default(), &mut |_| Ok(vec![])).unwrap();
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
        classe("m", "Option", "public static String de(String s) { return s; } public static int v(String s) { String t = de(s); return t == null ? 1 : t.length(); }"),
        ("m.b.Usa".into(), "package m.b; import m.Apoio; import m.Option; import m.a.Faz; import m.a.Mod; public class Usa { static int v() { return Config.v() * 100000 + Faz.faz().v() * 10000 + Mod.v() * 1000 + Apoio.v(); } static int w() { return Option.v(null) * 10000 + Option.v(\"abc\") * 1000 + Config.texto() * 100 + Config.fooBar() * 10 + Config.foo_bar(); } }".into()),
    ];
    let v: Vec<(&str, &str)> = v.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let (s, c) = roda("nomes", &v, "println!(\"{} {}\", teste::b::usa::Usa::v(), teste::b::usa::Usa::w().unwrap());");
    assert!(c.iter().all(|c| c["estado"] == "toda"), "{c:#?}");
    assert_eq!(s, "654123 13789\n");
}

#[test]
fn trim_so_tira_ate_o_espaco_comum() {
    // no Java, `trim` deixa o espaço de largura fixa e o U+2003, e tira os caracteres de controle
    let java = r#"package m; public class A { public static String nome(String a) { return a.trim() + "!"; } }"#;
    let (s, c) = roda("trim", &[("m.A", java)], r#"println!("{:?}", teste::a::A::nome(" \t\u{0}oi eu\n ".to_string())); println!("{:?}", teste::a::A::nome("\u{2003}x\u{a0}".to_string()));"#);
    assert_eq!(estado(&c, "m.A"), "toda", "{c:#?}");
    assert_eq!(s, "\"oi eu!\"\n\"\\u{2003}x\\u{a0}!\"\n");
}

const REGRAS: &str = r#"package m;

import java.io.IOException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.function.Supplier;

public final class R {
   private static R unico;
   static int vezes;
   static String nota = "n";
   private final List<String> ditos = new ArrayList<>();
   private final Linha linha;
   private final String fim;

   R() {
      this.ditos.add("a");
      this.linha = new Linha(3);
      this.fim = this.junta();
      vezes++;
   }

   static R pega() {
      if (unico == null) {
         unico = new R();
      }

      return unico;
   }

   String junta() {
      return this.ditos + "/" + this.linha.soma();
   }

   String mostra() {
      return this.fim;
   }

   static void zera() {
      unico = null;
      nota += "z";
   }

   static int le(String s) throws IOException {
      if (s.isEmpty()) {
         throw new Vazio("nada");
      } else {
         return Integer.parseInt(s);
      }
   }

   static String tenta(String s) {
      int n;
      String como;
      try {
         n = le(s);
         como = "certo";
      } catch (IOException | RuntimeException e) {
         como = e instanceof Vazio v ? "vazio " + v.getMessage() : "ruim";
         n = -1;
      }

      return como + n;
   }

   static String ordena(List<String> l) {
      return String.join(",", l.stream().sorted(Comparator.comparing(String::length).thenComparing(x -> x, String.CASE_INSENSITIVE_ORDER).thenComparing(x -> x)).toList());
   }

   static String mapa() {
      Map<String, Integer> m = new LinkedHashMap<>();
      m.put("x", 1);
      m.put("y", 2);
      String r = "";

      for (Map.Entry<String, Integer> e : m.entrySet()) {
         r = r + e.getKey() + e.getValue();
      }

      m.clear();
      return r + m.size();
   }

   static String nomeia(int n) {
      String k = switch (n) {
         case 1 -> "um";
         case 2 -> null;
         default -> "muitos";
      };
      return k == null ? "-" : k;
   }

   static String formata(double d) {
      return String.format(Locale.ROOT, "%.1f|%.2f %s", d, d, "ok");
   }

   static String vetores(String[] v, byte[] a, byte[] b) {
      return Arrays.stream(v).filter(x -> x.length() > 1).findFirst().orElse("nenhum") + Arrays.equals(a, b);
   }

   static String escolhe(int n) {
      Object var10000;
      switch (n) {
         case 0:
            var10000 = "zero";
            break;
         default:
            var10000 = "outro";
      }

      String s = (String)var10000;
      return s;
   }

   final class Linha {
      private final int n;
      private final Supplier<Integer> dobro;

      Linha(int n) {
         this.n = n;
         this.dobro = () -> this.n * 2 + R.this.ditos.size();
      }

      int soma() {
         R.this.ditos.add("b");
         return this.dobro.get();
      }
   }

   static class Vazio extends IOException {
      Vazio(String s) {
         super(s);
      }
   }
}
"#;

const USA_REGRAS: &str = r#"package m;
import java.util.List;
public class U{public static void main(String[] x){
 R a=R.pega();System.out.println(a.mostra()+" "+(a==R.pega())+" "+R.vezes);R.zera();System.out.println((a==R.pega())+" "+R.vezes+R.nota);
 System.out.println(R.tenta("12")+" "+R.tenta("")+" "+R.tenta("x"));
 System.out.println(R.ordena(List.of("b","B","aa","C","Aa","a","é","É")));
 System.out.println(R.mapa()+" "+R.nomeia(1)+R.nomeia(2)+R.nomeia(3));
 for(double d:new double[]{0.25,1.005,0.05,-0.04,12345.678,1e10,0,9.96})System.out.println(R.formata(d));
 System.out.println(R.vetores(new String[]{"a","bb"},new byte[]{1},new byte[]{1})+R.vetores(new String[]{},new byte[]{1},new byte[]{}));
 System.out.println(R.escolhe(0)+R.escolhe(5));}}
"#;

#[test]
fn classes_internas_campos_que_mudam_e_try_com_valor() {
    let (s, c) = roda(
        "regras",
        &[("m.R", REGRAS), ("m.U", USA_REGRAS)],
        "teste::u::U::main(Vetor::de(vec![])).unwrap();",
    );
    // os valores vieram do Java 21 rodando a mesma classe
    assert_eq!(s, "[a]/8 true 1\nfalse 2nz\ncerto12 vazio nada-1 ruim-1\na,B,b,C,É,é,Aa,aa\nx1y20 um-muitos\n0.3|0.25 ok\n1.0|1.01 ok\n0.1|0.05 ok\n-0.0|-0.04 ok\n12345.7|12345.68 ok\n10000000000.0|10000000000.00 ok\n0.0|0.00 ok\n10.0|9.96 ok\nbbtruenenhumfalse\nzerooutro\n");
    assert_eq!([estado(&c, "m.R"), estado(&c, "m.R$Linha"), estado(&c, "m.R$Vazio"), estado(&c, "m.U")], ["toda"; 4], "{c:#?}");
}

/// Uma ficha `.toml`, um `.jar` dentro do outro, um manifesto e um PNG de 3 por 2.
fn zip_de_teste() -> Vec<u8> {
    use base64::Engine;
    use std::io::Write;
    let faz = |v: &[(&str, &[u8])]| {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        for (n, b) in v {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap().into_inner()
    };
    let png = base64::engine::general_purpose::STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAMAAAACCAYAAACddGYaAAAAEUlEQVR4nGNgZGJmgWEGZA4AAwgAPQa5pJUAAAAASUVORK5CYII=").unwrap();
    let ficha = "# ficha\n[[mods]]\nmodId = \"um\"\nautores = [\"Ana\", \"Zé\"]\n[[mods]]\nmodId = \"dois\"\nautores = \"  \"\n[[dependencies.um]]\nmodId = \"dois\"\nobriga = true\n[[dependencies.um]]\nmodId = 'três'\n";
    faz(&[("a.toml", ficha.as_bytes()), ("d.jar", &faz(&[("p/", b""), ("p/q.txt", b"abc")])), ("M.MF", b"Manifest-Version: 1.0\r\nImplementation-Version: 1.2\r\n .3\r\n\r\n"), ("i.png", &png)])
}
#[test]
fn zip_toml_json_manifesto_e_png_como_no_java() {
    let d = pasta("leitor-dados");
    std::fs::write(d.join("x.zip"), zip_de_teste()).unwrap();
    std::fs::write(d.join("y.zip"), "nada").unwrap();
    let (s, c) = roda("leitor", &[("m.Leitor", include_str!("casos/Leitor.java"))], &format!("teste::leitor::Leitor::main(Vetor::de(vec![{:?}.to_string()])).unwrap();", d.to_string_lossy()));
    std::fs::remove_dir_all(d).unwrap();
    // leitor.txt é o que o Java 21 escreve, com o night-config 3.8.3 e o Gson 2.14
    assert_eq!(s, include_str!("casos/leitor.txt").replace('\r', ""));
    assert_eq!(estado(&c, "m.Leitor"), "toda", "{c:#?}");
}
#[test]
fn lista_que_rola_e_campo_de_texto() {
    let (s, c) = roda("busca", &[("m.Rolo", include_str!("casos/Rolo.java")), ("m.Busca", include_str!("casos/Busca.java"))], include_str!("casos/busca.rs"));
    // busca.txt veio do mesmo código em Java, com uma imitação das telas do Minecraft também em Java
    assert_eq!(s, include_str!("casos/busca.txt").replace('\r', ""));
    assert_eq!([estado(&c, "m.Rolo"), estado(&c, "m.Busca")], ["toda"; 2], "{c:#?}");
}
#[test]
fn mae_abstrata_ou_generica_entre_o_mod_e_o_minecraft() {
    // a mesma tela de `lista_que_rola_e_campo_de_texto`, com as classes do meio e os métodos de desenho
    // de um parâmetro só, como na 26.4.1: o resultado tem de ser o mesmo
    let (s, c) = roda(
        "maes",
        &[("m.Rolo", include_str!("casos/RoloFilho.java")), ("m.Busca", include_str!("casos/BuscaFilha.java")), ("m.ListaMae", include_str!("casos/ListaMae.java")), ("m.TelaMae", include_str!("casos/TelaMae.java"))],
        include_str!("casos/busca.rs"),
    );
    assert_eq!(s, include_str!("casos/busca.txt").replace('\r', ""));
    assert_eq!(["m.Rolo", "m.Busca", "m.ListaMae", "m.TelaMae"].map(|n| estado(&c, n)), ["toda"; 4], "{c:#?}");
}
#[test]
fn destaque_e_texturas_da_26_4_1() {
    let (s, c) = roda("quadro", &[("m.Quadro", include_str!("casos/Quadro.java")), ("m.TelaMae", include_str!("casos/TelaMae.java")), ("m.BotaoMae", include_str!("casos/BotaoMae.java"))], include_str!("casos/quadro.rs"));
    // conferido lendo AbstractWidget.isHighlighted, MouseHandler e KeyboardHandler da 26.4.1
    assert_eq!(s, include_str!("casos/quadro.txt").replace('\r', ""));
    assert_eq!(["m.Quadro", "m.TelaMae", "m.BotaoMae"].map(|n| estado(&c, n)), ["toda"; 3], "{c:#?}");
}
#[test]
fn narrador_le_a_tela_como_no_minecraft() {
    let (s, c) = roda("fala", &[("m.Fala", include_str!("casos/Fala.java"))], include_str!("casos/fala.rs"));
    // feito à mão, lendo Screen, ScreenNarrationCollector, AbstractWidget e ContainerObjectSelectionList da 26.4.1
    assert_eq!(s, include_str!("casos/fala.txt").replace('\r', ""), "{:#?}", motivos(&c));
    assert_eq!(["m.Fala", "m.Fala$Botao", "m.Fala$Linha"].map(|n| estado(&c, n)), ["toda"; 3], "{c:#?}");
    assert!(!format!("{c:?}").contains("ainda não chama"), "{c:#?}");
}
#[test]
fn campos_cliques_e_trabalhos_como_no_minecraft() {
    let (s, _) = roda("campos", &[("m.Meu", MOD), ("m.Botao", BOTAO), ("m.Cor", COR), ("m.Fundo", FUNDO), ("m.Lista", LISTA)], include_str!("casos/campos.rs"));
    // conferido lendo MouseHandler e EditBox da 26.4.1; a ordem dos trabalhos, no Java 21
    assert_eq!(s, include_str!("casos/campos.txt").replace('\r', ""));
}
#[test]
fn arquivos_grandes_nao_travam_a_leitura() {
    let (s, _) = roda("arquivos", &[("m.Leitor", include_str!("casos/Leitor.java"))], include_str!("casos/arquivos.rs"));
    assert_eq!(s, include_str!("casos/arquivos.txt").replace('\r', ""));
}
#[test]
fn contas_mapas_filas_e_funcoes_da_biblioteca() {
    let (s, c) = roda("biblioteca", &[("m.Contas", include_str!("casos/Contas.java"))], "teste::contas::Contas::main(Vetor::de(vec![])).unwrap();");
    // contas.txt é o que o Java 21 escreve
    assert_eq!(s, include_str!("casos/contas.txt").replace('\r', ""));
    assert_eq!(estado(&c, "m.Contas"), "toda", "{c:#?}");
}
#[test]
fn interfaces_heranca_e_object() {
    let (s, c) = roda("formas", &[("m.Formas", include_str!("casos/Formas.java"))], "teste::formas::Formas::main(Vetor::de(vec![])).unwrap();");
    // formas.txt é o que o Java 21 escreve
    assert_eq!(s, include_str!("casos/formas.txt").replace('\r', ""));
    assert!(c.iter().all(|c| c["estado"] == "toda"), "{c:#?}");
}
#[test]
fn ordem_dos_construtores_e_qual_metodo_vale() {
    let (s, c) = roda("ordem", &[("m.Ordem", include_str!("casos/Ordem.java"))], "teste::ordem::Ordem::main(Vetor::de(vec![])).unwrap();");
    assert_eq!(s, include_str!("casos/ordem.txt").replace('\r', ""));
    assert!(c.iter().all(|c| c["estado"] == "toda"), "{c:#?}");
}
#[test]
fn heranca_e_object_com_duvida_ficam_por_fazer() {
    let java = r#"package m;
public class H {
   static int fora = 8;
   static class Mae { int v; Mae() { int fora = 3; this.v = fora; this.liga(); } void liga() { } int le() { return this.v; } }
   static class Sombra extends Mae { int w; Sombra() { this.w = H.fora + fora; } }
   static class Troca extends Mae { int w = 5; void liga() { this.v = this.w; } }
   static class Certa extends Mae { int w; Certa() { this.w = 2; } }
   static boolean mesmo(Object a, Object b) { return a == b; }
   static boolean igual(Object a, Object b) { return a.equals(b); }
   static int certa() { return new Certa().le(); }
   static int troca() { return new Troca().le(); }
}"#;
    let t = so_traduz(&[("m.H", java)], true);
    let bons: Vec<&str> = t.classes.iter().find(|c| c["nome"] == "m.H").unwrap()["metodos"].as_array().unwrap().iter().filter(|m| m["ok"] == true).map(|m| m["nome"].as_str().unwrap()).collect();
    assert_eq!(bons, ["igual", "certa", "construtor"]);
    assert_eq!(["m.H$Mae", "m.H$Certa", "m.H$Sombra", "m.H$Troca"].map(|n| estado(&t.classes, n)), ["toda", "toda", "nada", "nada"], "{:#?}", t.classes);
}
#[test]
fn equals_proprio_parametros_soltos_e_molde_de_texto() {
    let (s, c) = roda("igualdade", &[("m.Igual", include_str!("casos/Igual.java"))], "teste::igual::Igual::main(Vetor::de(vec![])).unwrap();");
    assert_eq!(s, include_str!("casos/igual.txt").replace('\r', ""));
    assert!(c.iter().all(|c| c["estado"] == "toda"), "{c:#?}");
}
#[test]
fn json_do_gson_como_no_java() {
    let (s, c) = roda("json", &[("m.Dados", include_str!("casos/Dados.java"))], "teste::dados::Dados::main(Vetor::de(vec![])).unwrap();");
    // dados.txt é o que o Java 21 escreve com o Gson 2.15
    assert_eq!(s, include_str!("casos/dados.txt").replace('\r', ""));
    // as classes do Gson são do JRUST, e não entram na conta do mod
    assert_eq!(c.len(), 2);
    assert!(c.iter().all(|c| c["estado"] == "toda"), "{c:#?}");
}
#[test]
fn vetores_e_matrizes_do_joml_como_no_java() {
    let (s, c) = roda("vetores", &[("m.Vetores", include_str!("casos/Vetores.java"))], "teste::vetores::Vetores::main(Vetor::de(vec![])).unwrap();");
    // vetores.txt é o que o Java 21 escreve com o JOML 1.10.9
    let (s, certo) = (s.replace('\r', ""), include_str!("casos/vetores.txt").replace('\r', ""));
    let erros: Vec<_> = s.lines().zip(certo.lines()).filter(|(a, b)| a != b).take(20).collect();
    assert!(erros.is_empty(), "{erros:#?}");
    assert_eq!(s.lines().count(), certo.lines().count());
    assert!(c.iter().all(|c| c["estado"] == "toda"), "{c:#?}");
}
#[test]
fn numero_real_como_chave_compara_pelos_bits() {
    let (s, c) = roda("reais", &[("m.Reais", include_str!("casos/Reais.java"))], "teste::reais::Reais::main(Vetor::de(vec![])).unwrap();");
    // reais.txt é o que o Java 21 escreve
    assert_eq!(s, include_str!("casos/reais.txt").replace('\r', ""));
    assert_eq!(estado(&c, "m.Reais"), "toda", "{c:#?}");
}
#[test]
fn passos_do_fluxo_e_ordem_dos_estaticos_como_no_java() {
    let (s, c) = roda("passos", &[("m.Passos", include_str!("casos/Passos.java"))], "teste::passos::Passos::main(Vetor::de(vec![])).unwrap();");
    // passos.txt é o que o Java 21 escreve
    assert_eq!(s, include_str!("casos/passos.txt").replace('\r', ""));
    assert_eq!(estado(&c, "m.Passos"), "toda", "{c:#?}");
}
#[test]
fn colecao_com_outro_tipo_de_numero_fica_por_fazer() {
    let java = "package m; import java.util.List; import java.util.Map; import java.util.Set; class O { Integer length = 0; } class C {
        static String mapa(Map<Byte, String> m) { return m.remove(255); }
        static String le(Map<Long, String> m) { return m.get(1); }
        static boolean tem(Set<Long> s) { return s.contains(1); }
        static int onde(List<Long> l) { return l.indexOf(1); }
        static void tira(List<Integer> l, O o) { l.remove(o.length); }
        static int soltos() { return Set.of(1, 4294967297L).size(); }
        static String certo(Map<Byte, String> m) { return m.get((byte) 1); } }";
    let t = so_traduz(&[("m.C", java)], true);
    let c = t.classes.iter().find(|c| c["nome"] == "m.C").unwrap();
    for m in c["metodos"].as_array().unwrap() {
        assert_eq!(m["ok"] == true, m["nome"] == "certo" || m["nome"] == "construtor", "{m}");
    }
}
#[test]
fn estatico_que_depende_da_ordem_de_carga_fica_por_fazer() {
    let java = "package m;
        class Volta { static final int X = le(); static final int Y = X; static int le() { return Y; } }
        class Depois { static final int A = le(); static final int B = Integer.parseInt(\"3\"); static int le() { return B; } }
        class Muda { static int n = 1; static final int A = le(); static int le() { return n; } }
        class Um { static final int X = Dois.Z + 1; } class Dois { static final int Z = le(); static int le() { return Um.X; } }
        class Bom { static final int A = 2; static final int B = le(); static int le() { return A; } }";
    let t = so_traduz(&[("m.Volta", java)], true);
    for (n, bom) in [("m.Volta", false), ("m.Depois", false), ("m.Muda", false), ("m.Um", false), ("m.Dois", false), ("m.Bom", true)] {
        assert_eq!(estado(&t.classes, n) == "toda", bom, "{n}: {:#?}", t.classes);
    }
}
#[test]
fn vetor_com_dimensoes_demais_e_recusado_logo() {
    let com = |n: usize| java::le(&format!("package m; class C {{ int{} x; }}", "[]".repeat(n))).is_ok();
    assert!(com(255) && !com(256) && !com(200_000));
}
#[test]
fn classes_de_fora_escritas_de_novo_convertem_inteiras() {
    let falta = |a: &str| a.lines().filter(|l| l.contains("NÃO CONVERTIDO") || l.contains("não convertido,")).map(String::from).collect::<Vec<_>>();
    // com todas juntas, nada fica de fora
    let todas: String = MODELOS.iter().map(|m| format!("import {}; ", m.1.split(' ').next().unwrap())).collect();
    let t = so_traduz(&[("m.U", &format!("package m; {todas} class U {{ }}"))], true);
    for (n, ..) in MODELOS {
        assert_eq!(falta(&t.arquivos[&format!("src/bibliotecas/{n}.rs")]), [""; 0], "{n}");
    }
    for (n, nomes, fonte) in MODELOS {
        let java = format!("package m; import {}; class U {{ }}", nomes.split(' ').next().unwrap());
        let a = java::le(&java).unwrap();
        let p = rust::Projeto::novo(vec![a]);
        let sem: Vec<_> = p.sem.iter().map(|(i, m)| format!("{}: {m}", p.cs[*i].fqn)).collect();
        assert!(sem.is_empty(), "{sem:#?}");
        let t = so_traduz(&[("m.U", &java)], true);
        let a = &t.arquivos[&format!("src/bibliotecas/{n}.rs")];
        // sozinha, só pode faltar o método que usa outra delas, e que o mod não teria como chamar sem a outra
        let falta: Vec<_> = falta(a).into_iter().filter(|l| !["PoseStack", "Vector3f", "Axis", "Quaternionfc"].iter().any(|t| l.contains(t))).collect();
        assert_eq!(falta, [""; 0], "{n}");
        // a licença de quem escreveu vai junto com o código
        assert_eq!(fonte.contains("Copyright"), a.contains("Copyright"), "{n}");
        assert_eq!(t.classes.len(), 1);
    }
}

#[test]
fn outros_programas_e_arquivos_do_mod_como_no_java() {
    let java = include_str!("casos/Programas.java");
    assert_eq!(recursos_pedidos(&[("m.Programas".into(), Ok(java.into()))]), ["m/falta.bin", "m/guardado.bin"]);
    let p = Pacote { recursos: [("m/guardado.bin".to_string(), Some(b"a\0\"\\\xff".to_vec())), ("m/falta.bin".to_string(), None)].into(), ..Default::default() };
    let d = pasta("programas-saida");
    std::fs::create_dir_all(&d).unwrap();
    let (s, c) = roda_de("programas", &[("m.Programas", java)], &p, &|_| format!("println!(\"{{}}\", teste::programas::Programas::tudo(Caminho::de({:?}).unwrap()).unwrap());", d.to_string_lossy()));
    assert_eq!(s, include_str!("casos/programas.txt").replace('\r', ""));
    std::fs::remove_dir_all(d).unwrap();
    let falta: Vec<_> = c.iter().flat_map(|c| c["metodos"].as_array().unwrap()).filter(|m| !m["motivo"].is_null()).map(|m| m["nome"].as_str().unwrap()).collect();
    assert_eq!(falta, ["main"]);
}

#[test]
fn usa_o_java_mais_novo_do_computador() {
    // o ajudante de um mod do 26.4 pede o Java 25, e o PATH de muita gente ainda traz o 8 ou o 21
    let d = pasta("javas");
    for (n, v) in [("oito", "1.8.0_202"), ("vinte-e-um", "21.0.1"), ("jogo", "25.0.5.1"), ("outro", "25.0.1")] {
        std::fs::create_dir_all(d.join(n)).unwrap();
        std::fs::write(d.join(n).join("release"), format!("IMPLEMENTOR=\"x\"\nJAVA_VERSION=\"{v}\"\n")).unwrap();
    }
    let java = "package m; public class Nada { static int um() { return 1; } }";
    let usa = |n: &[&str]| {
        let v = n.iter().map(|n| format!("{:?}.into()", d.join(n).to_string_lossy())).collect::<Vec<_>>().join(", ");
        format!("println!(\"{{}}\", std::path::Path::new(&teste::apoio::java_mais_novo(vec![{v}])).file_name().map_or(\"nenhum\".into(), |n| n.to_string_lossy().into_owned()));")
    };
    let main = [usa(&["oito", "vinte-e-um", "jogo", "outro"]), usa(&["oito"]), usa(&["falta"]), usa(&["falta", "vinte-e-um", "oito"])].concat();
    let (s, _) = roda("java-mais-novo", &[("m.Nada", java)], &main);
    std::fs::remove_dir_all(&d).unwrap();
    assert_eq!(s, "jogo\noito\nfalta\nvinte-e-um\n");
}

#[test]
fn fechar_o_jogo_e_um_pedido_a_quem_o_roda() {
    let java = "package m; import net.minecraft.client.Minecraft; public class Sai { static void sai() { Minecraft.getInstance().stop(); } }";
    let main = r#"use teste::jogo::{self, *};
struct Faz(std::cell::Cell<u32>, bool);
impl Motor for Faz {
    fn largura(&self, t: &str) -> i32 { SemJogo.largura(t) }
    fn quebra(&self, t: &str, l: i32) -> Vec<String> { SemJogo.quebra(t, l) }
    fn traduz(&self, c: &str, a: &[String]) -> String { SemJogo.traduz(c, a) }
    fn no_mundo(&self) -> bool { true }
    fn coberto(&self) -> bool { false }
    fn fecha(&self) -> bool { self.0.set(self.0.get() + 1); self.1 }
}
for aceita in [true, false] {
    let f = std::rc::Rc::new(Faz(Default::default(), aceita));
    jogo::com_motor(f.clone(), || teste::sai::Sai::sai());
    println!("{} {}", f.0.get(), jogo::erros().len());
}"#;
    let (s, c) = roda("sai", &[("m.Sai", java)], main);
    // quando o jogo não aceita, o jogador fica sabendo
    assert_eq!(s, "1 0\n1 1\n");
    assert_eq!(estado(&c, "m.Sai"), "toda", "{c:#?}");
}
#[test]
fn pontos_da_revisao_como_no_java() {
    let (s, c) = roda("revisao", &[("m.Revisao", include_str!("casos/Revisao.java"))], "teste::revisao::Revisao::main(Vetor::de(vec![])).unwrap();");
    // revisao.txt é o que o Java 21 escreve
    let quer = include_str!("casos/revisao.txt").replace('\r', "");
    let difere: Vec<_> = s.lines().zip(quer.lines()).filter(|(a, b)| a != b).collect();
    let falta: Vec<String> = c.iter().filter(|c| c["estado"] != "toda").map(|c| format!("{} {} {:?} {}", c["nome"], c["motivo"], motivos(std::slice::from_ref(c)), c["avisos"])).collect();
    assert!(difere.is_empty() && falta.is_empty() && s == quer, "{difere:#?}\n{falta:#?}");
}
#[test]
fn avaliacao_como_no_java() {
    let (s, c) = roda("avaliacao", &[("m.Avaliacao", include_str!("casos/Avaliacao.java"))], "teste::avaliacao::Avaliacao::main(Vetor::de(vec![])).unwrap();");
    // avaliacao.txt é o que o Java 21 escreve
    assert_eq!(s, include_str!("casos/avaliacao.txt").replace('\r', ""));
    assert_eq!(motivos(&c), [""; 0]);
}
/// Cada um destes sairia diferente do Java.
#[test]
fn avaliacao_que_fica_por_fazer() {
    let casos = [
        ("static int x; static { x = ler(); } static int y = 7; static int ler() { return y; } static int f() { return x; }", "bloco static"),
        ("static int x; static { x = Integer.reverse(1) + 1; } static int f() { return x; }", "bloco static"),
        ("static boolean f() { java.util.ArrayDeque<Integer> q = new java.util.ArrayDeque<>(); return q.peek() == q.poll(); }", "podem ser null com =="),
        ("static final int N = 1; interface I { int N = 2; int get(); } static int f() { I i = new I() { public int get() { return N; } }; return i.get(); }", "constante da interface"),
        ("static int f(Object x) { return switch (x) { case String s -> 1; case null, default -> 2; }; }", "case null"),
        ("static String f() { StringBuilder b = new StringBuilder(); return String.format(\"%2s\", b, b.append(\"x\")); }", "pode mudar antes"),
        ("static String f() { return String.format(\"%+4d\", 7); }", "%+4d"),
        ("static int x = 1; static { x = Integer.reverse(1); } static int f() { return x; }", "bloco static"),
        ("static String f() { return String.format(\"%18446744073709551615d\", 1); }", "%18446744073709551615d"),
    ];
    for (corpo, quer) in casos {
        let t = so_traduz(&[("m.A", &format!("package m; class A {{ {corpo} }}"))], true);
        let m = motivos(&t.classes);
        assert!(m.iter().any(|m| m.contains(quer)), "{corpo}\n{m:#?}");
    }
}
/// O que se parece com um caso recusado, e não é.
#[test]
fn avaliacao_que_nao_pode_ser_recusada() {
    let java = r#"package m;
        class A {
            static int limite = 64;
            static { Integer.reverse(1); System.out.println("limite"); }
            static int getLimite() { return limite; }
            interface Calculo { int BASE = 10; int aplicar(int valor); }
            static int esconde() { Calculo f = BASE -> BASE + 1; return f.aplicar(3); }
            static class Registro { int n; void addListener(Testa f) { if (f.passa("a")) n++; } }
            interface Testa { boolean passa(String s); }
            static int ouve() { Registro r = new Registro(); r.addListener((String s) -> s.length() == 1); return r.n; }
        }"#;
    let t = so_traduz(&[("m.A", java)], true);
    let feitos: Vec<&str> = t.classes.iter().flat_map(|c| c["metodos"].as_array().unwrap()).filter(|m| m["ok"] == true).filter_map(|m| m["nome"].as_str()).collect();
    for quer in ["getLimite", "esconde", "ouve"] {
        assert!(feitos.contains(&quer), "{quer}: {:#?}", t.classes);
    }
}
/// `T extends List<T>` num modelo é convertido ou recusado.
#[test]
fn modelo_com_generico_que_fala_dele_mesmo() {
    let java = "package n; import java.util.*; import net.minecraft.client.model.EntityModel; import net.minecraft.client.model.geom.ModelPart; import net.minecraft.client.renderer.entity.state.LivingEntityRenderState;
        public class Meu<T extends List<T>, U extends Map<V, V>, V extends Map<U, U>> extends EntityModel<LivingEntityRenderState> { T dados; U outros; public Meu(ModelPart p) { super(p); } }";
    assert!(!so_traduz(&[("n.Meu", java), SO_ENTRADA], true).classes.is_empty());
}
/// A ordem só precisa ser um número quando há com quem disputar, e o `*` perde para a classe do pacote.
#[test]
fn mixin_sozinho_e_classe_do_mesmo_pacote() {
    let mixin = |n: &str, nota: &str| (format!("n.{n}"), format!("package n; import net.minecraft.client.*; import org.spongepowered.asm.mixin.*; import org.spongepowered.asm.mixin.injection.*; import org.spongepowered.asm.mixin.injection.callback.CallbackInfo; @Mixin({nota}) class {n} {{ static int k; @Inject(method = \"tick\", at = @At(\"HEAD\")) private void n$a(CallbackInfo ci) {{ k++; }} }}"));
    let ve = |v: Vec<(String, String)>| {
        let v: Vec<_> = v.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        so_traduz(&v, true).classes
    };
    let com = "value = Minecraft.class, priority = Ordem.NORMAL";
    let c = ve(vec![mixin("Um", com)]);
    assert_eq!(estado(&c, "n.Um"), "toda", "{c:#?}");
    let c = ve(vec![mixin("Um", com), mixin("Dois", "Minecraft.class")]);
    assert!(motivos(&c).iter().any(|m| m.contains("a ordem entre os mixins")), "{c:#?}");
    let c = ve(vec![mixin("Um", "Minecraft.class"), ("n.Minecraft".into(), "package n; class Minecraft { void tick() { } }".into())]);
    assert_ne!(estado(&c, "n.Um"), "toda", "{c:#?}");
}
#[test]
fn pontos_da_revisao_que_ficam_por_fazer() {
    let java = r#"package m; import java.util.List; import java.util.ArrayList;
        class Mae { int valor(int n) { return 1; } Object lista() { return null; } }
        class Caixa extends Mae { int valor(Integer n) { return 2; } }
        class Volta extends Mae { List<String> lista() { return new ArrayList<>(); } }
        interface Eu { int faz(Eu e, int n); }
        class Um implements Eu { public int faz(Eu e, int n) { return n <= 1 ? 1 : n * e.faz(e, n - 1); } }
        class C {
            static int fatorial() { return new Um().faz(new Um(), 5); }
            static int vazio() { int n = new Integer[1][0]; return n; }
            static Integer[] cheio() { return new Integer[2]; }
            static Integer[] semNada() { return new Integer[0]; } }"#
        .replace("new Integer[1][0]", "(new Integer[1])[0]");
    let t = so_traduz(&[("m.Mae", &java)], true);
    let bons = |n: &str| -> Vec<String> { t.classes.iter().find(|c| c["nome"] == n).unwrap()["metodos"].as_array().unwrap().iter().filter(|m| m["ok"] == true).map(|m| m["nome"].as_str().unwrap().into()).collect() };
    assert_ne!(estado(&t.classes, "m.Caixa"), "toda", "{:#?}", t.classes);
    assert_ne!(estado(&t.classes, "m.Volta"), "toda", "{:#?}", t.classes);
    assert_eq!(bons("m.C"), ["fatorial", "semNada", "construtor"], "{:#?}", t.classes);
    assert_eq!([estado(&t.classes, "m.Eu"), estado(&t.classes, "m.Um")], ["toda", "toda"], "{:#?}", t.classes);
}
/// Um estático que depende de código que não foi convertido vira o erro de sempre, e não derruba o jogo.
#[test]
fn estatico_nao_convertido_e_meio_emoji_viram_erro() {
    let java = r#"package m; class E { static final int N = falta(); static int falta() { return Thread.activeCount(); } static int le() { return N; }
        static String meio(String s) { return s.substring(0, 1); } }"#;
    let (s, c) = roda("estatico", &[("m.E", java)], r#"println!("{} {}", teste::e::E::le().unwrap_err().eh(NAO_CONVERTIDO), teste::e::E::meio("😀".into()).unwrap_err().eh(NAO_CONVERTIDO));"#);
    assert_eq!(s, "true true\n");
    let le = c[0]["metodos"].as_array().unwrap().iter().find(|m| m["nome"] == "le").unwrap().clone();
    assert!(le["depende"].is_string(), "{c:#?}");
}
#[test]
fn arquivo_do_mod_e_anotacao_escritos_de_outro_jeito() {
    let f = |t: &str| vec![("m.A".to_string(), Ok(t.to_string()))];
    assert_eq!(recursos_pedidos(&f("X.class.getResourceAsStream( \"/a.txt\"); X.class.getResourceAsStream(\n   \"/b.txt\" ); y.getResourceAsStream(nome + \"/c\")")), ["a.txt", "b.txt"]);
    let e = |a: &str| java::le(&format!("package m; {a}(\"m\") public class A {{}}")).unwrap().classes[0].entrada;
    assert!(e("@Mod") && e("@net.neoforged.fml.common.Mod") && !e("@Mod.EventBusSubscriber"));
}
#[test]
fn java_comum_de_mods_como_no_java() {
    let (s, c) = roda("geral", &[("m.Geral", include_str!("casos/Geral.java"))], "teste::geral::Geral::main(Vetor::de(vec![])).unwrap();");
    // geral.txt é o que o Java 21 escreve
    let quer = include_str!("casos/geral.txt").replace('\r', "");
    let difere: Vec<_> = s.lines().zip(quer.lines()).filter(|(a, b)| a != b).collect();
    let falta: Vec<String> = c.iter().filter(|c| c["estado"] != "toda").map(|c| format!("{} {} {:?} {}", c["nome"], c["motivo"], motivos(std::slice::from_ref(c)), c["avisos"])).collect();
    assert!(difere.is_empty() && falta.is_empty() && s == quer, "{difere:#?}\n{falta:#?}");
}

const VARINHA: &str = include_str!("casos/itens/Varinha.java");
const SIMULADO: &str = include_str!("casos/itens/simulado.rs");
const USA_VARINHA: &str = r#"
    let ana = Ente { id: 7, uuid: Some(0x1234) };
    let varinha = itens()[0].clone();
    let jogo = |cliente, agachado, vida, bloco| Rc::new(Simulado { cliente, agachado, vida, mao: std::cell::RefCell::new(Some((varinha.base().id().unwrap(), 1))), bloco });
    let mostra = |r: J<Resultado>| match r { Ok(r) => println!("{r:?}"), Err(e) => println!("erro {}", e.texto()) };
    for (c, a, v) in [(false, false, 10.0), (true, false, 10.0), (false, false, 20.0), (false, true, 10.0)] {
        mostra(com_lado(jogo(c, a, v, "stone"), || varinha.clone().usa(Nivel, ana, false)));
    }
    let uso = Uso { quem: ana, outra: false, lugar: Lugar(3, 70, -4), face: Lugar(0, 1, 0), ponto: Ponto(3.5, 71.0, -3.5) };
    for (c, b) in [(false, "stone"), (true, "stone"), (false, "dirt")] {
        mostra(com_lado(jogo(c, false, 10.0, b), || varinha.clone().usa_em(uso)));
    }
    let vaca = Ente { id: 9, uuid: None };
    for outra in [false, true] {
        mostra(com_lado(jogo(false, false, 10.0, "stone"), || varinha.clone().usa_em_criatura(Pilha::lida(varinha.base().id().unwrap(), 1), ana, vaca, outra)));
    }
    let linhas = Rc::new(|c: Componente| { println!("  {}", c.puro()); Ok(()) });
    varinha.clone().dica(Pilha::lida(varinha.base().id().unwrap(), 1), (), (), linhas, ()).map_err(|e| e.texto()).unwrap();
"#;
const VARINHA_USADA: &str = r#"  som minecraft:block.amethyst_block.chime Ponto(1.5, 64.0, -2.5) Players 1.0 1.5 menos Some("Ana")
  cura Ana 4.0
  EfeitoAtivo { efeito: "minecraft:regeneration", tiques: 100, forca: 1, ambiente: false, visivel: true, icone: true }
  espera varinha 40
  gasta false 1
  diz a Ana: item.n.varinha.usou[Ana] false
Sucesso
  som minecraft:block.amethyst_block.chime Ponto(1.5, 64.0, -2.5) Players 1.0 1.5 menos Some("Ana")
Sucesso
Passa
DoJogo
  põe torch BlockPos{x=3, y=71, z=-4} 3
  diz a Ana: Luz em 3, 71 true
Sucesso
Sucesso
Passa
  queima vaca 50
Consome
Falha
  item.n.varinha.dica
  x1
"#;

#[test]
fn itens_do_neoforge_entram_no_jogo() {
    let uso = r#"
    use teste::{jogo::{self, *}, mundo::*};
    use std::rc::Rc;
    fn comeca(eventos: Eventos) -> J<()> { ENTRADA }
    liga(comeca);
    faz_itens();
    for i in itens() { println!("{:?} {:?}", i.base().id().unwrap(), i.base().0); }
    for a in ["ingredients", "combat"] { println!("{a} {:?}", aba(Id("minecraft".into(), a.into()))); }
    let ana_ = Ente { id: 7, uuid: Some(0x1234) };
    for m in [Some(("stick", 5)), Some(("stick", 2)), None] {
        println!("entrou com {m:?}");
        let s = Rc::new(Simulado { cliente: false, agachado: false, vida: 20.0, mao: std::cell::RefCell::new(m.map(|(i, n)| (Id("minecraft".into(), i.into()), n))), bloco: "stone" });
        com_lado(s, || entrou(ana_));
    }
    for e in erros() { println!("erro {}", e.texto()); }
"#;
    let (s, c) = roda_de("itens", &[("n.Meu", include_str!("casos/itens/Meu.java")), ("n.Varinha", VARINHA)], &Pacote::default(), &|e| format!("{}{USA_VARINHA}\n{SIMULADO}", uso.replace("ENTRADA", &e.replace("meu::", "teste::meu::"))));
    assert_eq!(motivos(&c), Vec::<String>::new());
    assert_eq!(
        s,
        r#"Id("n", "varinha") DadosDoItem { id: Some(Id("n", "varinha")), pilha: Some(1), uso: Some(64), raridade: Some(Rare), comida: None, sem_fogo: true, espera: None, veste: None }
Id("n", "rubi") DadosDoItem { id: Some(Id("n", "rubi")), pilha: Some(16), uso: None, raridade: None, comida: None, sem_fogo: false, espera: None, veste: None }
Id("n", "bolo") DadosDoItem { id: Some(Id("n", "bolo")), pilha: None, uso: None, raridade: None, comida: Some(Comida { fome: 4, modificador: 0.3, sempre: true }), sem_fogo: false, espera: None, veste: None }
ingredients [Id("n", "rubi"), Id("n", "bolo")]
combat []
entrou com Some(("stick", 5))
  conta false 4
  dá a Ana rubi 3
  diz a Ana: Oi, Ana false
entrou com Some(("stick", 2))
  diz a Ana: Oi, Ana false
entrou com None
  na mão false Some((Id("n", "varinha"), 1))
  diz a Ana: Oi, Ana false
"#
        .to_string()
            + VARINHA_USADA
    );
}

#[test]
fn itens_do_fabric_entram_no_jogo() {
    let uso = r#"
    use teste::{jogo::{self, *}, mundo::*};
    use std::rc::Rc;
    fn comeca(eventos: Eventos) -> J<()> { ENTRADA }
    liga(comeca);
    faz_itens();
    for i in itens() { println!("{:?} {:?}", i.base().id().unwrap(), i.base().0); }
    for a in ["ingredients", "combat"] { println!("{a} {:?}", aba(Id("minecraft".into(), a.into()))); }
    let ana_ = Ente { id: 7, uuid: Some(0x1234) };
    let s = Rc::new(Simulado { cliente: false, agachado: false, vida: 20.0, mao: std::cell::RefCell::new(Some((Id("minecraft".into(), "stick".into()), 5))), bloco: "stone" });
    com_lado(s, || entrou(ana_));
    for e in erros() { println!("erro {}", e.texto()); }
"#;
    let p = Pacote { comecos: Comecos::do_fabric(r#"{"entrypoints":{"main":["n.Fab"]}}"#), ..Default::default() };
    let (s, c) = roda_de("itens_fabric", &[("n.Fab", include_str!("casos/itens/Fab.java")), ("n.Varinha", VARINHA)], &p, &|e| format!("{}{USA_VARINHA}\n{SIMULADO}", uso.replace("ENTRADA", &e.replace("fab::", "teste::fab::"))));
    assert_eq!(motivos(&c), Vec::<String>::new());
    assert_eq!(
        s,
        r#"Id("n", "varinha") DadosDoItem { id: Some(Id("n", "varinha")), pilha: Some(1), uso: Some(64), raridade: Some(Rare), comida: None, sem_fogo: true, espera: None, veste: None }
Id("n", "rubi") DadosDoItem { id: Some(Id("n", "rubi")), pilha: Some(16), uso: None, raridade: None, comida: None, sem_fogo: false, espera: None, veste: None }
ingredients []
combat [Id("n", "varinha")]
  conta false 1
  dá a Ana rubi 1
  diz a Ana: Oi, Ana false
"#.to_string() + VARINHA_USADA
    );
}

#[test]
fn itens_no_horizon_saem_do_codigo() {
    let t = so_traduz(&[("n.Meu", include_str!("casos/itens/Meu.java")), ("n.Varinha", VARINHA)], true);
    let a = t.para_horizon("n", "Meu", &["n:rubi".into(), "n:solto".into()]).unwrap();
    let l = &a["src/lib.rs"];
    for quer in ["mod horizon_itens;", r#"const SIMPLES: &[&str] = &["n:rubi", "n:solto"];"#, "horizon_itens::declara(e.items, c);", "horizon_itens::registra(r);", "horizon_itens::entrou(host, e.player);", "horizon_itens::aba(host, e.tab, e.items);"] {
        assert!(l.contains(quer), "falta {quer}");
    }
    assert!(a.contains_key("src/horizon_itens.rs"));
    // sem itens, nada disso entra
    let a = so_traduz(&[("m.Meu", MOD), ("m.Botao", BOTAO), ("m.Cor", COR), ("m.Fundo", FUNDO), ("m.Lista", LISTA)], true).para_horizon("m", "Meu", &["m:rubi".into()]).unwrap();
    assert!(!a["src/lib.rs"].contains("horizon_itens") && !a.contains_key("src/horizon_itens.rs"));
}

/// O Java não tem o jogo para rodar aqui: o que se espera é o que as regras dele dizem.
#[test]
fn pilhas_ordem_e_objetos_dos_itens_como_no_java() {
    let uso = r#"
    use teste::{mexe::Mexe, jogo::{Componente, Id}, mundo::*, bibliotecas::mao::InteractionHand};
    use std::rc::Rc;
    let ana = Ente { id: 7, uuid: Some(0x1234) };
    let jogo = || Rc::new(Simulado { cliente: false, agachado: false, vida: 20.0, mao: std::cell::RefCell::new(Some((Id("minecraft".into(), "stick".into()), 3))), bloco: "stone" });
    println!("{}", com_lado(jogo(), || Mexe::duas(ana)).unwrap());
    println!("{}", com_lado(jogo(), || Mexe::troca(ana)).unwrap());
    println!("{:?}", Mexe::soma());
    println!("{}", com_lado(jogo(), || Mexe::nivel(ana)).unwrap());
    println!("{}", Mexe::em_ordem());
    println!("{:?}", Mexe::comida());
    com_lado(jogo(), || Mexe::gasta(ana, InteractionHand::MAIN_HAND)).unwrap();
    println!("{:?}", com_lado(jogo(), || Mexe::pontos(ana, -5)).map_err(|e| e.eh(NAO_CONVERTIDO)));
"#;
    let (s, c) = roda_de("mexe", &[("n.Mexe", include_str!("casos/itens/Mexe.java"))], &Pacote::default(), &|_| format!("{uso}\n{SIMULADO}"));
    assert_eq!(s, "  conta false 2\n2\n  na mão false Some((Id(\"minecraft\", \"diamond\"), 5))\n  conta false 3\n2 3\n4.0\n  cura Ana 2.0\n1\n2\nComida { fome: 4, modificador: 0.5, sempre: false }\n  cura Ana 2.0\n  gasta false 1\nErr(true)\n");
    let m = motivos(&c).join("\n");
    for quer in ["tira pontos de experiência", "copia um bloco com o estado dele", "chama super.use com outros valores", "A__B"] {
        assert!(m.contains(quer), "falta {quer} em {m}");
    }
    // `use` com `ServerPlayer` é outro método, que o jogo não chama
    let t = so_traduz(&[("n.Mexe", include_str!("casos/itens/Mexe.java")), SO_ENTRADA], true);
    let a = t.para_horizon("n", "Mexe", &[]).unwrap();
    let sobra = a.values().find_map(|x| x.split_once("impl ItemV for MexeSobra ").map(|x| x.1.split_once("\n}").unwrap().0.to_string())).unwrap();
    assert!(!sobra.contains("fn usa("), "{sobra}");
}
const MIXINS: &[(&str, &str)] = &[
    ("n.Passo", include_str!("casos/mixins/Passo.java")),
    ("n.Diario", include_str!("casos/mixins/Diario.java")),
    ("n.mixin.Acesso", include_str!("casos/mixins/Acesso.java")),
    ("n.mixin.BonecoMixin", include_str!("casos/mixins/BonecoMixin.java")),
    ("n.mixin.HudMixin", include_str!("casos/mixins/HudMixin.java")),
    ("n.mixin.JogoMixin", include_str!("casos/mixins/JogoMixin.java")),
    ("n.mixin.OutrosMixin", include_str!("casos/mixins/OutrosMixin.java")),
    ("n.mixin.TituloMixin", include_str!("casos/mixins/TituloMixin.java")),
    ("n.mixin.TodosMixin", include_str!("casos/mixins/TodosMixin.java")),
];

/// As poses esperadas saíram do Java, com `ModelPart` e `Mth` da 26.4.1.
#[test]
fn mixins_mudam_a_pose_como_no_java() {
    let uso = r#"
    use teste::{jogo, bonecos::*, bibliotecas::pose::Pose};
    fn comeca(eventos: jogo::Eventos) -> J<()> { ENTRADA }
    jogo::liga(comeca);
    for e in jogo::erros() { println!("{}", e.texto()); }
    let poe = |i: usize| { let f = i as f32; ([f + 0.5, f + 1.5, f + 2.5, 0.1 * f, 0.7, -0.2, 1.0, 1.0, 1.0], [f, f + 1.0, f + 2.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]) };
    for (k, pose) in [Pose::CROUCHING, Pose::SWIMMING, Pose::STANDING].into_iter().enumerate() {
        println!("caso {k}");
        let q = Quadro { id: 3, pose, numeros: [33.25, 0.0, 12.5, -20.0, 0.0, 1.7, 0.9, 1.0, 1.0], respostas: [false, k == 2, false, false] };
        for (i, p) in posa(true, &std::array::from_fn(|i| Some(poe(i))), q) { println!("  {i} {p:?}"); }
    }
    // num zumbi só vale o que está em HumanoidModel, e parte que ele não tem não volta
    let q = Quadro { id: 4, pose: Pose::STANDING, numeros: [0.0; 9], respostas: [false; 4] };
    println!("{:?}", posa(false, &std::array::from_fn(|i| (i != 3).then(|| poe(i))), q));
    println!("{} {}", humano(|n| PARTES.contains(&n)), humano(|n| n != "hat"));
"#;
    let (s, _) = roda_de("mixins_pose", MIXINS, &Pacote::default(), &|e| liga_mixins(uso, e));
    assert_eq!(
        s,
        r#"jrust.NaoConvertido: n.mixin.JogoMixin.n$para: usa o CallbackInfo, para parar Minecraft.tick ou trocar o resultado dele
jrust.NaoConvertido: n.mixin.JogoMixin.n$fim: entra em Minecraft.stop, e o JRUST ainda não conhece um momento igual no Horizon
jrust.NaoConvertido: n.mixin.JogoMixin.n$fps: entra em Minecraft.getFps, e o JRUST ainda não conhece um momento igual no Horizon
jrust.NaoConvertido: n.mixin.OutrosMixin.n$pulo: muda o meio de um método de LivingEntity com @ModifyConstant, e o Horizon não tem esse método
jrust.NaoConvertido: n.mixin.OutrosMixin.n$passo: muda o meio de um método de LivingEntity com @Redirect, e o Horizon não tem esse método
caso 0
  0 [0.5, 3.5, 2.5, 0.0, 0.5, -0.2, 1.0, 1.0, 1.0]
  1 [1.5, 2.5, 14.0, 0.1, 0.7, -0.2, 1.0, 1.0, 1.0]
  4 [4.5, 5.5, 6.5, -3.4906585, 0.7, -0.46143728, 1.0, 1.0, 1.0]
  6 [6.5, 7.5, 8.5, 0.23689759, 0.7, -0.2, 1.0, 1.0, 1.0]
  7 [6.5, 7.5, 8.5, 0.23689759, 0.7, -0.2, 1.0, 1.0, 1.0]
  8 [8.5, 9.5, 10.5, 0.5346755, 0.7, -0.2, 1.0, 1.0, 1.0]
  10 [10.75, 11.5, 12.5, 1.0, 0.7, -0.2, 1.0, 2.0, 1.0]
caso 1
  0 [0.5, 2.5, 2.5, 0.0, 0.5, -0.2, 1.0, 1.0, 1.0]
  1 [1.5, 2.5, 14.0, 0.1, 0.7, -0.2, 1.0, 1.0, 1.0]
  2 [2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]
  4 [4.5, 5.5, 6.5, -3.4906585, 0.7, -0.46143728, 1.0, 1.0, 1.0]
  6 [6.5, 7.5, 8.5, 0.23689759, 0.7, -0.2, 1.0, 1.0, 1.0]
  7 [6.5, 7.5, 8.5, 0.23689759, 0.7, -0.2, 1.0, 1.0, 1.0]
  8 [8.5, 9.5, 10.5, 0.5346755, 0.7, -0.2, 1.0, 1.0, 1.0]
  10 [10.75, 11.5, 12.5, 1.0, 0.7, -0.2, 1.0, 2.0, 1.0]
caso 2
  1 [1.5, 2.5, 14.0, 0.1, 0.7, -0.2, 1.0, 1.0, 1.0]
[(1, [1.5, 2.5, 1.5, 0.1, 0.7, -0.2, 1.0, 1.0, 1.0])]
true false
"#
    );
}
fn liga_mixins(uso: &str, e: &str) -> String {
    uso.replace("ENTRADA", &format!("use teste::{{apoio, bonecos, mixin}};\n    {e}"))
}

#[test]
fn mixins_do_jogo_do_hud_e_das_telas_viram_ganchos() {
    let uso = r#"
    use teste::{diario::Diario, jogo};
    fn comeca(eventos: jogo::Eventos) -> J<()> { ENTRADA }
    jogo::liga(comeca);
    let _ = jogo::erros();
    jogo::janela(200, 100);
    jogo::tique();
    jogo::tique();
    for t in ["title", "paused"] { jogo::tela_do_jogo(Some(t)); jogo::tela_pronta(); }
    println!("{}", Diario::texto(|x| x.borrow().clone()));
    println!("{:?}", jogo::desenha_hud(0.5));
    for e in jogo::erros() { println!("{}", e.texto()); }
"#;
    let (s, c) = roda_de("mixins_jogo", MIXINS, &Pacote::default(), &|e| liga_mixins(uso, e));
    assert_eq!(s, "antes true|depois|antes true|titulo 200x100|\n[Caixa([1, 2, 197, 4], -65536)]\n");
    for (n, quer) in [("Boneco", "toda"), ("Hud", "toda"), ("Titulo", "toda"), ("Jogo", "parte"), ("Todos", "parte"), ("Outros", "nada")] {
        assert_eq!(estado(&c, &format!("n.mixin.{n}Mixin")), quer, "{n}");
    }
    assert_eq!(estado(&c, "n.mixin.Acesso"), "nada");
    // o que o JRUST escreveu em volta deles não aparece no relatório
    assert!(!format!("{c:?}").contains("gancho$"));
}

#[test]
fn mixins_seguem_prioridade_assinatura_e_campos_como_no_java() {
    let mixin = |n: &str, valor: &str, corpo: &str| (format!("n.mixin.{n}"), format!("package n.mixin; import n.Diario; import net.minecraft.client.*; import net.minecraft.client.model.player.PlayerModel; import net.minecraft.client.model.geom.*; import org.spongepowered.asm.mixin.*; import org.spongepowered.asm.mixin.injection.*; import org.spongepowered.asm.mixin.injection.callback.CallbackInfo; @Mixin({valor}) public abstract class {n} {{ {corpo} }}"));
    let gancho = |metodo: &str, texto: &str| format!("@Inject(method = \"{metodo}\", at = @At(\"HEAD\")) private void n$a(CallbackInfo ci) {{ Diario.poe(\"{texto}\"); }}");
    let java = [
        ("n.Diario".to_string(), include_str!("casos/mixins/Diario.java").to_string()),
        mixin("Alto", "value = Minecraft.class, priority = 1500", &gancho("tick", "alto")),
        mixin("Baixo", "value = Minecraft.class, priority = 500", &gancho("Lnet/minecraft/client/Minecraft;tick()V", "baixo").replace("(CallbackInfo", "(org.spongepowered.asm.mixin.injection.callback.CallbackInfo")),
        mixin("Dono", "Minecraft.class", &gancho("tick(I)V", "outro")),
        mixin("Manga", "PlayerModel.class", "@Shadow @Final public ModelPart leftSleeve; @Inject(method = \"setupAnim\", at = @At(\"TAIL\")) private void n$a(CallbackInfo ci) { leftSleeve.xRot = 1.0F; }"),
        mixin("Pose", "PlayerModel.class", "@Shadow @Final public ModelPart leftSleeve; @Inject(method = \"setupAnim\", at = @At(\"TAIL\")) private void n$a(CallbackInfo ci) { this.leftSleeve.setInitialPose(PartPose.offset(20.0F, 0.0F, 0.0F)); }"),
        mixin("Conta", "Minecraft.class", "@Unique private static int n; @Unique private int valor = ++n; @Unique private static void gancho$0() { } @Inject(method = \"tick\", at = @At(\"TAIL\")) private void n$a(CallbackInfo ci) { Diario.poe(\"fim\"); }"),
    ];
    let java: Vec<_> = java.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
    let uso = r#"
    use teste::{diario::Diario, jogo};
    fn comeca(eventos: jogo::Eventos) -> J<()> { ENTRADA }
    jogo::liga(comeca);
    let _ = jogo::erros();
    jogo::tique();
    println!("{}", Diario::texto(|x| x.borrow().clone()));
"#;
    let (s, c) = roda_de("mixins_ordem", &java, &Pacote::default(), &|e| liga_mixins(uso, e));
    assert_eq!(s, "baixo|alto|\n");
    assert_eq!(["Alto", "Baixo", "Manga"].map(|n| estado(&c, &format!("n.mixin.{n}"))), ["toda"; 3], "{c:#?}");
    let m = motivos(&c).join("\n");
    assert!(m.contains("n.mixin.Dono") && m.contains("n.mixin.Pose"), "{m}");
    assert!(c.iter().find(|c| c["nome"] == "n.mixin.Conta").unwrap()["avisos"].to_string().contains("valor"), "{c:#?}");
}
#[test]
fn so_valem_os_mixins_da_lista_do_pacote() {
    let l = lista_de_mixins(&[r#"{"package":"n.mixin","mixins":["HudMixin"],"client":["sub.Outro"],"server":["TodosMixin"]}"#.into()]).unwrap();
    assert_eq!(lista_de_mixins(&["{ // solto".into()]), None);
    assert_eq!(l, ["n.mixin.HudMixin", "n.mixin.sub.Outro"]);
    let f: Vec<_> = MIXINS.iter().map(|(n, t)| (n.to_string(), Ok(t.to_string()))).collect();
    let t = traduz("teste", &f, true, &Pacote { mixins: Some(l), ..Default::default() }, &mut |_| Ok(vec![])).unwrap();
    let e = t.entrada.unwrap();
    assert!(e.contains("em_hud") && !e.contains("em_modelo") && !e.contains("em_tique") && !e.contains("nao_convertido"), "{e}");
    assert!(t.classes.iter().find(|c| c["nome"] == "n.mixin.TodosMixin").unwrap().to_string().contains("a lista de mixins do pacote não traz esta classe"));
}

#[test]
fn mixins_no_horizon_usam_os_ganchos_dele() {
    let t = so_traduz(MIXINS, true);
    let a = t.para_horizon("n", "Meu", &[]).unwrap();
    let l = &a["src/lib.rs"];
    for quer in ["mod horizon_bonecos;", "fn living_model_posed(", "horizon_bonecos::posa(", "fn render_gui_post(", "horizon::hud("] {
        assert!(l.contains(quer), "falta {quer}");
    }
    assert!(a.contains_key("src/horizon_bonecos.rs"));
    // quem só mexe no HUD não pede as poses, que custam a cada quadro
    let a = so_traduz(&MIXINS[4..5], true).para_horizon("n", "Meu", &[]).unwrap();
    assert!(a["src/lib.rs"].contains("fn render_gui_post(") && !a["src/lib.rs"].contains("living_model_posed") && !a.contains_key("src/horizon_bonecos.rs"));
}

const CAMADAS: &[(&str, &str)] = &[
    ("n.Itens", include_str!("casos/camadas/Itens.java")),
    ("n.cliente.ArmaduraLayer", include_str!("casos/camadas/ArmaduraLayer.java")),
    ("n.cliente.ArmaduraModel", include_str!("casos/camadas/ArmaduraModel.java")),
    ("n.cliente.ChapeuLayer", include_str!("casos/camadas/ChapeuLayer.java")),
    ("n.cliente.ChapeuModel", include_str!("casos/camadas/ChapeuModel.java")),
    ("n.Meu", include_str!("casos/camadas/Meu.java")),
];
/// Mostra o que cada camada desenha: a imagem, os passos, e a pose e as caixas de cada peça.
const DESENHA: &str = r#"
    use teste::{desenhos::*, jogo, mundo::Pilha, bibliotecas::{pecas::ModelPart, pose::Pose}};
    fn comeca(eventos: jogo::Eventos) -> J<()> { ENTRADA }
    // no Horizon quem chama é `horizon_desenhos`
    fn itens() { teste::mundo::faz_itens(); }
    fn n(v: &[f32]) -> String { v.iter().map(|x| format!("{:.3}", x + 0.0)).collect::<Vec<_>>().join(" ") }
    fn mostra(nome: &str, p: &ModelPart, f: usize) {
        let x = |c: &std::cell::RefCell<f32>| *c.borrow();
        println!("{}{nome}{} [{}]", " ".repeat(f), if *p.visible.borrow() { "" } else { " escondida" }, n(&[x(&p.x), x(&p.y), x(&p.z), x(&p.x_rot), x(&p.y_rot), x(&p.z_rot)]));
        for c in p.caixas.itens() { println!("{} caixa {}", " ".repeat(f), n(&c.0.borrow())); }
        let mut v = p.filhas.pares();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        for (n, p) in v { mostra(&n, &p, f + 1); }
    }
    jogo::liga(comeca);
    itens();
    println!("{:?}", monta(&["minecraft:cow".into(), "minecraft:zombie".into()]));
    println!("{:?}", monta(&["minecraft:cow".into(), "minecraft:zombie".into()]));
    let braco = |x: f32| Some([x, 2.0, 0.0, 0.5, 0.0, 0.0, 1.0, 1.0, 1.0]);
    let q = |invisivel, veste: bool| Quadro {
        id: 3, pose: Pose::STANDING, numeros: [33.25, 0.0, 12.5, -20.0, 0.0, 1.7, 0.9, 1.0, 1.0], respostas: [false, false, false, veste], invisivel, luz: 0xF0_0050,
        partes: Some([Some([0.0, 1.0, 0.0, -0.5, 0.25, 0.0, 1.0, 1.0, 1.0]), None, None, None, braco(-5.0), None, braco(5.0), None, None, None, None, None]),
        veste: std::array::from_fn(|i| if veste && i == 1 { Pilha::lida(jogo::Id("n".into(), "peitoral".into()), 1) } else { Pilha::vazia_() }),
    };
    for (dono, q) in [("wide", q(false, false)), ("slim", q(true, false)), ("minecraft:zombie", q(false, true)), ("minecraft:cow", q(false, true))] {
        println!("== {dono}");
        desenha(dono, &q, &mut |d| {
            println!("{}:{} aceso={} luz={:x} cor={:06x}", d.imagem.0, d.imagem.1, d.aceso, d.luz, d.cor);
            for p in &d.passos { println!("  passo {}", n(p)); }
            mostra("raiz", &d.raiz, 1);
            Ok(())
        });
    }
    for e in jogo::erros() { println!("{}", e.texto()); }
"#;

/// As caixas, as poses e os passos foram conferidos com os vértices que o Java da 26.4.1 desenha.
#[test]
fn modelos_do_mod_desenham_como_no_java() {
    let (s, c) = roda_de("camadas", CAMADAS, &Pacote::default(), &|e| DESENHA.replace("ENTRADA", &format!("use teste::*;\n    {e}")));
    // no Windows, o git traz o arquivo com `\r\n`
    assert_eq!(s, include_str!("casos/camadas/desenhos.txt").replace("\r\n", "\n"));
    assert_eq!(motivos(&c), [""; 0]);
    assert!(!format!("{c:?}").contains("gancho$"));
}

/// Quem ganha camada em um mod que só tem o chapéu e `outras`.
fn enfeitados(pasta: &str, outras: &[(&'static str, &'static str)], pacote: &Pacote) -> String {
    let java: Vec<_> = CAMADAS.iter().filter(|c| c.0.contains("Chapeu")).chain(outras).copied().collect();
    let uso = r#"
    use teste::{desenhos::monta, jogo};
    fn comeca(eventos: jogo::Eventos) -> J<()> { ENTRADA }
    jogo::liga(comeca);
    println!("{:?}", monta(&["minecraft:zombie".into()]));
    for e in jogo::erros() { println!("{}", e.texto()); }
"#;
    let (s, c) = roda_de(pasta, &java, pacote, &|e| uso.replace("ENTRADA", &format!("use teste::*;\n    {e}")));
    assert_eq!(motivos(&c), [""; 0]);
    s
}
#[test]
fn modelos_do_mod_entram_pelo_fabric() {
    let pacote = Pacote { comecos: Comecos::do_fabric(r#"{"entrypoints":{"client":["n.Fab"]}}"#), ..Default::default() };
    assert_eq!(enfeitados("camadas_fabric", &[("n.Fab", include_str!("casos/camadas/Fab.java"))], &pacote), "[\"wide\", \"slim\"]\n");
}
const SO_ENTRADA: (&str, &str) = ("n.Meu", "package n; import net.neoforged.fml.common.Mod; @Mod(\"n\") public class Meu { public Meu() { } }");
/// Quase todo mod do NeoForge pede estes eventos pela anotação, sem passar pelo `IEventBus`.
#[test]
fn modelos_do_mod_entram_pela_anotacao_do_neoforge() {
    assert_eq!(enfeitados("camadas_anotacao", &[SO_ENTRADA, ("n.cliente.Assina", include_str!("casos/camadas/Assina.java"))], &Pacote::default()), "[\"slim\"]\n");
}

/// O estado e os pedidos são de todas as camadas, cada definição é feita uma vez, e vale o tipo escrito na lambda.
#[test]
fn camadas_dividem_o_estado_e_a_ordem_como_no_java() {
    let camada = |n: &str, corpo: &str| {
        let t = include_str!("casos/camadas/ChapeuLayer.java").replace("ChapeuLayer", n);
        let (a, b) = (t.find("      if (state.isInvisible)").unwrap(), t.rfind("      poseStack.popPose();").unwrap());
        (format!("n.cliente.{n}"), format!("{}{corpo}{}", &t[..a], &t[b..]).replace("poseStack.popPose();", ""))
    };
    let pede = |ordem: i32, imagem: &str| format!("collector.order({ordem}).submitModel(this.model, state, poseStack, RenderTypes.entityCutout({imagem}), light, OverlayTexture.NO_OVERLAY, state.outlineColor);");
    let java = [
        ("n.cliente.ChapeuModel".to_string(), include_str!("casos/camadas/ChapeuModel.java").to_string()),
        camada("Um", &format!("state.isInvisible = true; {}", pede(10, "TEXTURA"))),
        camada("Dois", &format!("if (state.isInvisible) {{ {} }}", pede(0, "OLHOS"))),
        ("n.Meu".to_string(), r#"package n; import n.cliente.ChapeuModel; import n.cliente.Um; import n.cliente.Dois; import net.minecraft.client.model.geom.builders.LayerDefinition; import net.minecraft.client.player.AbstractClientPlayer; import net.minecraft.client.renderer.entity.player.AvatarRenderer; import net.minecraft.world.entity.player.PlayerModelType; import net.neoforged.bus.api.IEventBus; import net.neoforged.fml.common.Mod; import net.neoforged.neoforge.client.event.EntityRenderersEvent;
            @Mod("n") public class Meu {
                static int feitas;
                static int chamadas;
                static LayerDefinition cria() { feitas++; return ChapeuModel.createBodyLayer(); }
                public Meu(IEventBus bus) {
                    bus.addListener((EntityRenderersEvent.AddLayers e) -> { chamadas++; });
                    bus.addListener((EntityRenderersEvent.RegisterLayerDefinitions e) -> e.registerLayerDefinition(ChapeuModel.LAYER, Meu::cria));
                    bus.addListener(Meu::camadas);
                }
                private static void camadas(EntityRenderersEvent.AddLayers e) {
                    AvatarRenderer<AbstractClientPlayer> r = e.getPlayerRenderer(PlayerModelType.WIDE);
                    r.addLayer(new Um(r, e.getEntityModels()));
                    r.addLayer(new Dois(r, e.getEntityModels()));
                    System.out.println("feitas " + feitas + " chamadas " + chamadas);
                }
            }"#.to_string()),
    ];
    let java: Vec<_> = java.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
    let uso = r#"
    use teste::{desenhos::*, jogo, bibliotecas::pose::Pose};
    fn comeca(eventos: jogo::Eventos) -> J<()> { ENTRADA }
    jogo::liga(comeca);
    println!("{:?}", monta(&[]));
    let q = Quadro { id: 3, pose: Pose::STANDING, numeros: [0.0; 9], respostas: [false; 4], invisivel: false, luz: 0, partes: Some([None; 12]) };
    desenha("wide", &q, &mut |d| { println!("{}", d.imagem.1); Ok(()) });
    for e in jogo::erros() { println!("{}", e.texto()); }
"#;
    let (s, c) = roda_de("camadas_juntas", &java, &Pacote::default(), &|e| uso.replace("ENTRADA", &format!("use teste::*;\n    {e}")));
    assert_eq!(motivos(&c), [""; 0]);
    assert_eq!(s, "feitas 1 chamadas 1\n[\"wide\"]\ntextures/entity/olhos.png\ntextures/entity/chapeu.png\n");
}
/// Duas sobrecargas: o jogo chama a que troca a da mãe.
#[test]
fn sobrecargas_dos_modelos_e_dos_eventos_ficam_separadas() {
    let modelo = include_str!("casos/camadas/ChapeuModel.java").replace("   @Override\n", "").replace("   @Override\r\n", "").replace(
        "   public void setupAnim(AvatarRenderState state) {",
        "   public void setupAnim(net.minecraft.client.renderer.entity.state.HumanoidRenderState s) { this.pena.zRot = 9.0F; }\n   public void setupAnim(AvatarRenderState state) {",
    );
    let assina = "package n.cliente; import net.neoforged.bus.api.SubscribeEvent; import net.neoforged.fml.common.EventBusSubscriber; import net.neoforged.neoforge.client.event.EntityRenderersEvent.AddLayers; import net.neoforged.neoforge.client.event.EntityRenderersEvent.RegisterLayerDefinitions; import net.minecraft.world.entity.player.PlayerModelType;
        @EventBusSubscriber(modid = \"n\") public class Assina {
            @SubscribeEvent static void f(RegisterLayerDefinitions e) { e.registerLayerDefinition(ChapeuModel.LAYER, ChapeuModel::createBodyLayer); }
            @SubscribeEvent static void f(AddLayers e) { var r = e.getPlayerRenderer(PlayerModelType.SLIM); r.addLayer(new ChapeuLayer(r, e.getEntityModels())); }
        }";
    let uso = r#"
    use teste::{desenhos::*, jogo, bibliotecas::pose::Pose};
    fn comeca(eventos: jogo::Eventos) -> J<()> { ENTRADA }
    jogo::liga(comeca);
    println!("{:?}", monta(&[]));
    let q = Quadro { id: 3, pose: Pose::STANDING, numeros: [0.0; 9], respostas: [false; 4], invisivel: false, luz: 0, partes: Some([None; 12]) };
    desenha("slim", &q, &mut |d| { println!("{:?}", *d.raiz.filhas.pares()[0].1.filhas.pares()[0].1.z_rot.borrow()); Ok(()) });
    for e in jogo::erros() { println!("{}", e.texto()); }
"#;
    let java = [("n.cliente.ChapeuModel", modelo.as_str()), ("n.cliente.ChapeuLayer", include_str!("casos/camadas/ChapeuLayer.java")), ("n.cliente.Assina", assina), SO_ENTRADA];
    let (s, c) = roda_de("camadas_sobrecarga", &java, &Pacote::default(), &|e| uso.replace("ENTRADA", &format!("use teste::*;\n    {e}")));
    assert_eq!(motivos(&c), [""; 0]);
    assert_eq!(s, "[\"slim\"]\n0.5\n0.5\n");
}
#[test]
fn modelos_do_mod_no_horizon_usam_as_camadas_dele() {
    let a = so_traduz(CAMADAS, true).para_horizon("n", "Meu", &[]).unwrap();
    for quer in ["mod horizon_desenhos;", "pub mod desenhos;", "horizon_desenhos::registra(e);", "horizon_desenhos::olha(host, e.entity);"] {
        assert!(a["src/lib.rs"].contains(quer), "falta {quer}");
    }
    let d = &a["src/horizon_desenhos.rs"];
    assert!(d.contains("mundo::faz_itens();") && d.contains("horizon_itens::veste(h, e)") && !d.contains("//@") && !a["src/desenhos.rs"].contains("//@"));
    // quem não olha o que a criatura veste não pergunta ao jogo a cada quadro
    let chapeu: Vec<_> = CAMADAS.iter().filter(|c| c.0.contains("Chapeu")).copied().chain([SO_ENTRADA]).collect();
    let a = so_traduz(&chapeu, true).para_horizon("n", "Meu", &[]).unwrap();
    assert!(a.contains_key("src/horizon_desenhos.rs") && !a["src/horizon_desenhos.rs"].contains("veste"));
}
