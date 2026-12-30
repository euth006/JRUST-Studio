package m;

import java.nio.ByteBuffer;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.IntUnaryOperator;
import java.util.function.Supplier;

public class Revisao {
   static class P { static int V = 1; static int soma() { return 10; } }
   static class Q extends P { static int V = 2; static int soma() { return 20; } }
   static class R extends Q { static int le() { return V + soma(); } }

   static int conta = 0;
   static int proximo() { return ++conta; }
   static class Mae { int a = proximo(); int b; Mae(int b) { this.b = b; } }
   static class Filha extends Mae { int c = proximo(); Filha() { super(proximo()); } }

   static class Quebra { static int ruim = Integer.parseInt("x"); static int bom = 7; static int le() { return bom; } }
   static class QuebraFim { static final int RUIM = Integer.parseInt("y"); static final List<String> BOM = List.of("a"); }
   static class QuebraNova { static final int RUIM = Integer.parseInt("z"); int n = 3; }
   static class Certa { static final int DEZ = Integer.parseInt("10"); static final int VINTE = dobro(DEZ); static int dobro(int n) { return n * 2; } }
   static class HerdaQuebra extends Quebra { static int outro() { return 1; } }

   static class Caixa { int v; Caixa dentro; int[] itens = new int[2]; Caixa(int v) { this.v = v; } int le() { return v; } }
   String texto = "a";
   Caixa caixa = new Caixa(1);
   Caixa outra() { conta++; return caixa; }
   int troca() { caixa = new Caixa(50); return 9; }

   static final String A = "base";
   static final String B = A;
   static String nada() { return null; }
   static int[] semVetor() { return null; }

   static String cast() { Object x; x = "ok"; return (String) x; }
   static Object castDeObject() { Object x; x = "ok"; return (Object) x; }
   static Object castDireto(Object o) { Object y = (Object) o; return (Object) y; }
   static String trocaTexto() { String s = "&aVerde"; String d = "a"; return s.replace("&", "$") + s.replace(d, "&") + s.replace('&', '#'); }
   static int estaticoHerdado() { return R.le(); }
   static String ordemDoSuper() { conta = 0; Filha f = new Filha(); return f.a + " " + f.b + " " + f.c; }
   static String estaticoQueLanca() {
      String r = "";
      try { r += Quebra.le(); } catch (ExceptionInInitializerError e) { r += "inicio"; }
      try { r += Quebra.bom; } catch (NoClassDefFoundError e) { r += " " + e.getMessage(); }
      try { r += QuebraFim.BOM.size(); } catch (ExceptionInInitializerError e) { r += " fim"; }
      try { r += new QuebraNova().n; } catch (ExceptionInInitializerError e) { r += " nova"; }
      try { r += HerdaQuebra.outro(); } catch (NoClassDefFoundError e) { r += " herda"; }
      return r + " " + Certa.VINTE;
   }
   static String referencia() {
      Revisao r = new Revisao();
      return r.guarda();
   }
   String guarda() {
      Supplier<Integer> f = this.texto::length;
      Supplier<Integer> g = texto::length;
      Supplier<Integer> h = outra()::le;
      texto = "abcd";
      caixa = new Caixa(5);
      int antes = conta;
      return f.get() + " " + g.get() + " " + h.get() + h.get() + " " + (conta - antes);
   }
   static String indiceUmaVez() {
      AtomicInteger[] a = new AtomicInteger[]{new AtomicInteger(5), new AtomicInteger(7)};
      int i = 0;
      int r = a[i++].incrementAndGet();
      return r + " " + i + " " + a[0].get() + " " + a[1].get();
   }
   static int vetorQueMuda() {
      int[] v = {1, 1, 1};
      int s = 0;
      for (int x : v) { s += x; v[2] = 6; }
      return s;
   }
   static String limites() { return Math.clamp(5L, 0L, 4294967298L) + " " + Math.clamp(9L, 1, 3) + " " + Math.clamp(4294967299L, 0L, 4294967298L); }
   static int bufferDoVetor() { byte[] b = new byte[4]; ByteBuffer x = ByteBuffer.wrap(b); b[3] = 7; return x.getInt(0); }
   static String numeroRuim() {
      String r = "";
      for (String s : new String[]{"2x", "1.5", "abc", "1.5d", "-3e2", "x"}) {
         try { r += Double.parseDouble(s) + ","; } catch (NumberFormatException e) { r += e.getMessage() + ","; }
      }
      return r;
   }
   static String guardaNoCampo() {
      Caixa x = new Caixa(4);
      Caixa y = x;
      x.v = (x = new Caixa(10)).v + 1;
      return x.v + " " + y.v;
   }
   static String guardaNoCampoQueMuda() {
      Revisao r = new Revisao();
      Caixa y = r.caixa;
      r.caixa.v = r.troca();
      return y.v + " " + r.caixa.v;
   }
   static String somaNoCampo() {
      Revisao r = new Revisao();
      conta = 0;
      int a = r.outra().v++;
      int b = ++r.outra().v;
      r.outra().v += 4;
      r.outra().v--;
      return a + " " + b + " " + r.caixa.v + " " + conta;
   }
   static String nuloDepoisDoArgumento() {
      int i = 0;
      String s = nada();
      try { s.charAt(i++); } catch (NullPointerException e) { i += 10; }
      return "" + i;
   }
   static String indiceAntesDoNulo() {
      int[] v = semVetor();
      int[] w = new int[1];
      String r = "";
      try { r += v[w[9]]; } catch (ArrayIndexOutOfBoundsException e) { r += "indice"; } catch (NullPointerException e) { r += "nulo"; }
      try { v[0] = w[9]; } catch (ArrayIndexOutOfBoundsException e) { r += " indice"; } catch (NullPointerException e) { r += " nulo"; }
      return r;
   }
   static String formatoComSobra() {
      try { return String.format("ok", "x".repeat(-1)); } catch (IllegalArgumentException e) { return "erro"; }
   }
   static int trancaNula() {
      String s = nada();
      try { synchronized (s) { return 7; } } catch (NullPointerException e) { return 1; }
   }
   static String tiraSe() {
      List<String> l = new ArrayList<>(List.of("x", "a"));
      l.removeIf(s -> { if (s.equals("x")) { l.set(1, "b"); return true; } return false; });
      return l.toString();
   }
   static int comentario() {
      int r = 1;
      // some \u000a r = 9;
      return r;
   }
   static String escapes() { return "\u0041\\u0041\u00e9" + '\u0042'; }
   static final int[][] TABELA = {{1, 2}, {3, 4, 5}, {}};
   static String vetorDeVetores() {
      int[][] n = new int[][]{{7}, {8, 9}};
      String[][] t = {{"a"}, {"b", "c"}};
      int[][][] f = {{{1}, {2}}, {{3}}};
      return TABELA[1][2] + TABELA.length + TABELA[2].length + " " + n[1][1] + t[1][1] + f[1][0][0];
   }
   static double longoParaReal() { double d = 3000000000L; return d + 1.5 * -5000000000L; }
   static int parametroDaFuncao() { IntUnaryOperator f = n -> { n += 2; n++; return n * 2; }; return f.applyAsInt(4); }
   static String constanteDeConstante() { return B + B.length(); }

   public static void main(String[] args) {
      try { System.out.println("cast " + cast()); } catch (Throwable e) { System.out.println("cast erro"); }
      try { System.out.println("castDeObject " + castDeObject()); } catch (Throwable e) { System.out.println("castDeObject erro"); }
      try { System.out.println("trocaTexto " + trocaTexto()); } catch (Throwable e) { System.out.println("trocaTexto erro"); }
      try { System.out.println("estaticoHerdado " + estaticoHerdado()); } catch (Throwable e) { System.out.println("estaticoHerdado erro"); }
      try { System.out.println("ordemDoSuper " + ordemDoSuper()); } catch (Throwable e) { System.out.println("ordemDoSuper erro"); }
      try { System.out.println("estaticoQueLanca " + estaticoQueLanca()); } catch (Throwable e) { System.out.println("estaticoQueLanca erro"); }
      try { System.out.println("referencia " + referencia()); } catch (Throwable e) { System.out.println("referencia erro"); }
      try { System.out.println("indiceUmaVez " + indiceUmaVez()); } catch (Throwable e) { System.out.println("indiceUmaVez erro"); }
      try { System.out.println("vetorQueMuda " + vetorQueMuda()); } catch (Throwable e) { System.out.println("vetorQueMuda erro"); }
      try { System.out.println("limites " + limites()); } catch (Throwable e) { System.out.println("limites erro"); }
      try { System.out.println("bufferDoVetor " + bufferDoVetor()); } catch (Throwable e) { System.out.println("bufferDoVetor erro"); }
      try { System.out.println("numeroRuim " + numeroRuim()); } catch (Throwable e) { System.out.println("numeroRuim erro"); }
      try { System.out.println("guardaNoCampo " + guardaNoCampo()); } catch (Throwable e) { System.out.println("guardaNoCampo erro"); }
      try { System.out.println("guardaNoCampoQueMuda " + guardaNoCampoQueMuda()); } catch (Throwable e) { System.out.println("guardaNoCampoQueMuda erro"); }
      try { System.out.println("somaNoCampo " + somaNoCampo()); } catch (Throwable e) { System.out.println("somaNoCampo erro"); }
      try { System.out.println("nuloDepoisDoArgumento " + nuloDepoisDoArgumento()); } catch (Throwable e) { System.out.println("nuloDepoisDoArgumento erro"); }
      try { System.out.println("indiceAntesDoNulo " + indiceAntesDoNulo()); } catch (Throwable e) { System.out.println("indiceAntesDoNulo erro"); }
      try { System.out.println("formatoComSobra " + formatoComSobra()); } catch (Throwable e) { System.out.println("formatoComSobra erro"); }
      try { System.out.println("trancaNula " + trancaNula()); } catch (Throwable e) { System.out.println("trancaNula erro"); }
      try { System.out.println("tiraSe " + tiraSe()); } catch (Throwable e) { System.out.println("tiraSe erro"); }
      try { System.out.println("comentario " + comentario()); } catch (Throwable e) { System.out.println("comentario erro"); }
      try { System.out.println("escapes " + escapes()); } catch (Throwable e) { System.out.println("escapes erro"); }
      try { System.out.println("vetorDeVetores " + vetorDeVetores()); } catch (Throwable e) { System.out.println("vetorDeVetores erro"); }
      try { System.out.println("longoParaReal " + longoParaReal()); } catch (Throwable e) { System.out.println("longoParaReal erro"); }
      try { System.out.println("parametroDaFuncao " + parametroDaFuncao()); } catch (Throwable e) { System.out.println("parametroDaFuncao erro"); }
      try { System.out.println("constanteDeConstante " + constanteDeConstante()); } catch (Throwable e) { System.out.println("constanteDeConstante erro"); }
      try { System.out.println("castDireto " + castDireto("a")); } catch (Throwable e) { System.out.println("castDireto erro"); }
   }
}
