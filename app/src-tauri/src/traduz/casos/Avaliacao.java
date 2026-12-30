package m;

import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.stream.Collectors;

/** Ordem das contas, nomes que o tradutor também usa e números que podem ser null. */
public class Avaliacao {
   static int x;
   static int n;
   static int y = 5;
   static { n = dobro(4); }

   static class B { static { Avaliacao.x = 1; } B(int n) { } }
   enum E { X; static int n; static { n = 7; } static int ler() { return n; } }
   enum K { P, Q; static int n = 3; static int soma() { return n + P.ordinal(); } }
   static class P { int v; }
   interface S { }
   record C(int r) implements S { }
   record D(String r) implements S { }

   static int dobro(int v) { return v * y; }
   static int depois(int x) { return x + 1; }
   static String s() { return "" + n++; }

   static String tipo(Object o) {
      return switch (o) {
         case C c when c.r() > 3 -> "g" + c.r();
         case C c -> "c" + c.r();
         case D d -> d.r();
         default -> "?";
      };
   }
   static String nomes() {
      P novo = new P();
      novo.v = 3;
      novo.v += 2;
      int antes = 0, de = 4, para = 2, mais = 3, fluxo = 1, meio = 9, guardado_2_ = 7, i = 0;
      int[] a = {5, 6};
      int[] v = {1};
      int p = a[antes++];
      v[i++] += guardado_2_;
      String txt = "a";
      String j = List.of("x", "y").stream().map(s -> s + meio).collect(Collectors.joining(depois(fluxo) + ",", "<" + de, para + ">"));
      int erro = 1;
      try {
         String o = null;
         o.length();
      } catch (NullPointerException e) {
         erro++;
      }
      a[erro - 1] += depois(mais);
      return novo.v + " " + antes + p + j + txt.substring(0, 1) + a[1] + erro + K.soma() + v[0];
   }
   static String numeros() {
      Integer x = 5;
      boolean b = x > 3;
      Integer y = b ? x : (Integer) 2;
      int z = b ? x : 7;
      Integer w = b ? null : 0;
      Integer q = b ? 1 : null;
      Double d = b ? 1.5 : 2;
      Map<String, Integer> m = new HashMap<>();
      m.put("a", 3);
      int k = m.containsKey("a") ? m.get("a") : 0;
      Integer f = m.containsKey("z") ? m.get("z") : 0;
      return y + " " + z + w + q + d + k + f;
   }
   static String nulo() {
      Integer x = null;
      try {
         Integer y = true ? x : 1;
         return "" + y;
      } catch (NullPointerException e) {
         return "nulo";
      }
   }
   static String vetores() {
      int[][] t = new int[2][3];
      t[1][2] = 4;
      int r = new int[0][2000000000].length;
      try {
         int[][] u = new int[0][-1];
      } catch (NegativeArraySizeException e) {
         r--;
      }
      return "" + t[1][2] + t[0][2] + r;
   }
   public static void main(String[] args) {
      System.out.println(n + " " + y);
      new B(x++);
      System.out.println(x);
      System.out.println(E.ler());
      n = 0;
      System.out.println(List.of("a", "b").stream().collect(Collectors.joining(s(), s(), s())));
      System.out.println(List.of(1, 2).stream().map(v -> s()).collect(Collectors.joining(s())));
      System.out.println(tipo(new C(4)) + tipo(new C(1)) + tipo(new D("k")) + tipo("a"));
      System.out.println(nomes());
      System.out.println(numeros());
      System.out.println(nulo());
      System.out.println(vetores());
      System.out.println(String.format("%5d|%-4s|%d|%03d", 7, "ab", 15, 4));
   }
}
