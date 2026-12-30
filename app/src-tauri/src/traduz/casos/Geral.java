package m;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.Deque;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;
import java.util.Random;
import java.util.function.BiFunction;
import java.util.function.Consumer;
import java.util.function.Supplier;
public class Geral {
   static int[] conta = new int[3];
   static int vetorSoma() { int[] v = {1, 2, 3}; int i = 0; v[0] += 5; v[1]++; --v[2]; v[i++] *= 2; int a = v[2]++; return v[0] * 100 + v[1] * 10 + v[2] + i * 1000 + a; }
   static int vetor2() { int[][] m = new int[3][4]; m[1][2] = 5; m[1][2] += 2; return m[1][2] + m.length + m[0].length; }
   static Integer talvez(int n) { return n > 0 ? n : null; }
   static int numeroNulo() { Integer a = talvez(3); Integer b = talvez(-1); int r = a; if (b == null) r += 10; return r; }
   static String mapaNulo() { Map<String, Integer> m = new HashMap<>(); m.put("a", 1); Integer x = m.get("b"); return x == null ? "nada" : "tem " + x; }
   static int anonima() { Runnable r = new Runnable() { public void run() { conta[0] += 2; } }; r.run(); r.run(); return conta[0]; }
   static int comparador() { List<String> l = new ArrayList<>(List.of("bb", "a", "ccc")); l.sort(new Comparator<String>() { public int compare(String a, String b) { return b.length() - a.length(); } }); return l.get(0).length(); }
   record Ponto(double x, double y) { double soma() { return x + y; } }
   sealed interface Forma permits Circulo, Quadrado {}
   record Circulo(double r) implements Forma {}
   record Quadrado(double l) implements Forma {}
   static double area(Forma f) { return switch (f) { case Circulo c -> c.r() * 3; case Quadrado q -> q.l() * q.l(); }; }
   static String formas() { return area(new Circulo(2)) + " " + area(new Quadrado(3)); }
   static String desmonta(Object o) { if (o instanceof Ponto(double x, double y)) return "p" + (x + y); return "nao"; }
   static String usaDesmonta() { return desmonta(new Ponto(1, 2)) + desmonta("a"); }
   enum Cor { VERMELHO { int v() { return 1; } }, AZUL { int v() { return 2; } }; abstract int v(); }
   static int cores() { int s = 0; for (Cor c : Cor.values()) s += c.v(); return s; }
   static int bloco; static { bloco = 4; for (int i = 0; i < 3; i++) bloco += i; }
   static int blocoEstatico() { return bloco; }
   static String fluxo() { return List.of(3, 1, 2).stream().map(n -> n * 2).filter(n -> n > 2).sorted().map(String::valueOf).collect(java.util.stream.Collectors.joining(",")); }
   static int mapaMescla() { Map<String, Integer> m = new HashMap<>(); m.merge("a", 1, Integer::sum); m.merge("a", 5, Integer::sum); return m.computeIfAbsent("b", k -> 9) + m.get("a"); }
   static long sorteio() { Random r = new Random(42); return r.nextInt(100) * 1000L + r.nextInt(8); }
   static String sorteios() { Random r = new Random(7L); return r.nextInt() + " " + r.nextInt(5, 9) + " " + r.nextInt(-3, 5) + " " + r.nextDouble() + " " + r.nextFloat() + " " + r.nextBoolean() + " " + r.nextLong() + " " + r.nextGaussian() + " " + r.nextGaussian(); }
   static String guardas(Object o) { return switch (o) { case Circulo c when c.r() > 5 -> "grande"; case Circulo c -> "c" + c.r(); case Ponto(var x, double y) -> "p" + x * y; case String t -> t; default -> "?"; }; }
   static String usaGuardas() { return guardas(new Circulo(9)) + guardas(new Circulo(1)) + guardas(new Ponto(2, 3)) + guardas("t") + guardas(new Quadrado(1)); }
   static String semValor(Forma f) { String r = "-"; switch (f) { case Circulo c -> r = "c"; case Quadrado q -> { r = "q"; r += q.l(); } } return r; }
   static String usaSemValor() { return semValor(new Circulo(1)) + semValor(new Quadrado(2)); }
   static class Registro { static final List<String> NOMES = new ArrayList<>(); static final int QUANTOS; static { NOMES.add("a"); NOMES.add("b"); QUANTOS = NOMES.size(); } static final int DEPOIS = NOMES.size(); static int soma() { return QUANTOS + DEPOIS; } }
   static String registro() { Registro.NOMES.add("c"); return Registro.NOMES + " " + Registro.QUANTOS + Registro.DEPOIS + Registro.soma(); }
   static int enumMapa() { EnumMap<Cor, Integer> m = new EnumMap<>(Cor.class); m.put(Cor.AZUL, 3); return m.get(Cor.AZUL); }
   static String construtorTexto() { StringBuilder b = new StringBuilder(); for (char c = 'a'; c < 'e'; c++) b.append(c); b.insert(0, "<").reverse().setLength(3); return b.toString(); }
   static float angulo(float a) { return (float) Math.toRadians(a) + (float) Math.sin(a) + (float) Math.atan2(1, a); }
   static String usaAngulo() { return "" + angulo(30); }
   static int bits() { int x = 0xFF00FF; return (x >> 16 & 255) | (x << 3) ^ ~x; }
   static Optional<String> opt(boolean b) { return b ? Optional.of("s") : Optional.empty(); }
   static String opcional() { return opt(true).map(s -> s + "!").orElse("n") + opt(false).orElse("n"); }
   static String fila() { Deque<Integer> d = new ArrayDeque<>(); d.push(1); d.addLast(2); d.offerFirst(0); return d.pop() + "" + d.peekLast() + d.size(); }
   static int rotulo() { int s = 0; fora: for (int i = 0; i < 5; i++) { for (int j = 0; j < 5; j++) { if (j == 3) continue fora; if (i == 3) break fora; s += i * j; } } return s; }
   static String formato() { return String.format(Locale.ROOT, "%02d:%05.2f %s %x %-4s|", 7, 3.14159, "a", 255, "b") + String.format("%5d|%-3d|%05d|%c%b", -42, 7, -42, 'z', true); }
   static int fechamento() { int[] n = {0}; Consumer<Integer> c = x -> n[0] += x; c.accept(4); c.accept(5); return n[0]; }
   static String bifuncao() { BiFunction<Integer, Integer, Integer> f = Math::max; Supplier<List<String>> s = ArrayList::new; return "" + f.apply(3, 8) + s.get().size(); }
   public static void main(String[] args) {
      System.out.println("vetorSoma " + vetorSoma());
      System.out.println("vetor2 " + vetor2());
      System.out.println("numeroNulo " + numeroNulo());
      System.out.println("mapaNulo " + mapaNulo());
      System.out.println("anonima " + anonima());
      System.out.println("comparador " + comparador());
      System.out.println("formas " + formas());
      System.out.println("usaDesmonta " + usaDesmonta());
      System.out.println("cores " + cores());
      System.out.println("blocoEstatico " + blocoEstatico());
      System.out.println("fluxo " + fluxo());
      System.out.println("mapaMescla " + mapaMescla());
      System.out.println("sorteio " + sorteio());
      System.out.println("sorteios " + sorteios());
      System.out.println("usaGuardas " + usaGuardas());
      System.out.println("usaSemValor " + usaSemValor());
      System.out.println("registro " + registro());
      System.out.println("enumMapa " + enumMapa());
      System.out.println("construtorTexto " + construtorTexto());
      System.out.println("usaAngulo " + usaAngulo());
      System.out.println("bits " + bits());
      System.out.println("opcional " + opcional());
      System.out.println("fila " + fila());
      System.out.println("rotulo " + rotulo());
      System.out.println("formato " + formato());
      System.out.println("fechamento " + fechamento());
      System.out.println("bifuncao " + bifuncao());
   }
}
