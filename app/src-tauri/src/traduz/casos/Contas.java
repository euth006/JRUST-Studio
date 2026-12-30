package m;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.Deque;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.Set;
import java.util.TreeMap;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.BiConsumer;
import java.util.function.BooleanSupplier;
import java.util.function.DoubleSupplier;
import java.util.function.IntConsumer;

public final class Contas {
   enum Cor { AZUL, VERDE, ROXO }

   private static final List<String> TRANCA = new ArrayList<>();
   private static float ultimo = Float.NaN;

   static float mistura(float a, float b, float t) {
      return a + (b - a) * Math.max(0.0F, Math.min(1.0F, t));
   }

   static String reais() {
      float n = Float.NaN;
      String r = Math.min(-0.0F, 0.0F) + " " + Math.max(-0.0F, 0.0F) + " " + Math.min(n, 1.0F) + " " + Math.max(2.0, n) + " " + Math.max(3, 2.5F);
      r = r + " " + Math.abs(-3) + " " + Math.abs(Integer.MIN_VALUE) + " " + Math.abs(-2.5F) + " " + Math.abs(-7L) + " " + Math.abs(-0.0);
      r = r + " " + Math.floor(-1.5) + " " + Math.ceil(1.2) + " " + Math.sqrt(2.0F) + " " + (float)Math.sin(1.0) + " " + (float)Math.cos(1.0) + " " + (int)Math.floor(9.99);
      r = r + " " + (float)Math.pow(2.0, 0.5) + " " + (float)Math.exp(1.0) + " " + (float)Math.atan2(1.0, -1.0) + " " + (float)Math.hypot(3.0, 4.0) + " " + (float)Math.toRadians(90.0F) + " " + (float)Math.toDegrees(Math.PI);
      return r + " " + Math.signum(-4.0F) + " " + Math.floorMod(-7, 3) + " " + Math.floorDiv(-7, 3) + " " + Math.rint(2.5) + " " + Math.clamp(5.0F, 0.0F, 1.0F) + " " + Math.clamp(-5.0, 0.5, 1.0);
   }

   static String numeros(float x) {
      ultimo = x;
      return Float.isFinite(x) + " " + Float.isNaN(ultimo) + " " + Float.isInfinite(x) + " " + Double.isNaN(x) + " " + (x == Float.POSITIVE_INFINITY) + " " + Float.compare(x, 0.0F) + " " + Integer.compare(3, 5);
   }

   static String le(String s) {
      try {
         return Float.parseFloat(s) + "/" + Double.parseDouble(s);
      } catch (NumberFormatException e) {
         return e.getMessage();
      }
   }

   static String mapas() {
      Map<Cor, Integer> a = new EnumMap<>(Cor.class);
      a.put(Cor.ROXO, 3);
      a.put(Cor.AZUL, 1);
      Map<String, List<String>> b = new TreeMap<>();
      b.computeIfAbsent("z", k -> new ArrayList<>()).add("1");
      b.computeIfAbsent("b", k -> new ArrayList<>()).add("2");
      b.computeIfAbsent("z", k -> new ArrayList<>()).add("3");
      Map<String, Integer> c = new LinkedHashMap<>();
      c.putIfAbsent("q", 1);
      Integer velho = c.putIfAbsent("q", 9);
      c.merge("q", 4, Integer::sum);
      c.merge("w", 5, Integer::sum);
      Map<String, Integer> d = new ConcurrentHashMap<>();
      d.putAll(c);
      Map<String, Integer> e = new LinkedHashMap<>(c);
      c.put("fora", 0);
      int soma = 0;

      for (int x : e.values()) {
         soma += x;
      }

      StringBuilder o = new StringBuilder();
      b.forEach((k, v) -> o.append(k).append(v));
      e.remove("w");
      return a + " " + b + " " + o + " " + soma + " " + velho + " " + d.size() + " " + e + " " + c.containsValue(0) + " " + Map.copyOf(e) + " " + a.equals(new HashMap<>(a));
   }

   static String listas() {
      List<Integer> l = new ArrayList<>(List.of(5, 3, 9, 4));
      l.sort(Comparator.comparingInt(x -> x));
      String r = l + "";
      l.removeIf(x -> x > 4);
      Collections.reverse(l);
      List<String> nada = Collections.emptyList();
      return r + l + Collections.unmodifiableList(l) + nada.size();
   }

   record Ponto(float x, double y, String nome) {
   }

   static String filas() {
      Deque<String> f = new ArrayDeque<>();
      f.addLast("a");
      f.push("b");
      f.offer("c");
      String r = f.peekFirst() + f.peekLast() + f.size() + f;
      r = r + f.pop() + f.pollLast() + f.poll() + f.poll() + f.isEmpty();
      Set<Ponto> s = new HashSet<>();
      s.add(new Ponto(1.0F, 0.0, "p"));
      s.add(new Ponto(1.0F, -0.0, "p"));
      s.add(new Ponto(Float.NaN, 0.0, "q"));
      r = r + s.size() + s.contains(new Ponto(Float.NaN, 0.0, "q")) + s.contains(new Ponto(1.0F, 0.0, "q"));
      AtomicInteger n = new AtomicInteger(3);
      Runnable mais = () -> n.incrementAndGet();
      mais.run();
      mais.run();
      return r + n.get() + n.getAndIncrement() + n.addAndGet(-10) + VEZES.get() + soma(4) + VEZES.get();
   }

   private static final ThreadLocal<Integer> VEZES = ThreadLocal.withInitial(() -> 10);

   static String soma(int n) {
      VEZES.set(VEZES.get() + n);
      return ";";
   }

   static String ordens() {
      List<Ponto> l = new ArrayList<>(List.of(new Ponto(2.0F, 1.0, "b"), new Ponto(-1.0F, 1.0, "a"), new Ponto(Float.NaN, 0.5, "c")));
      l.sort((a, b) -> Float.compare(a.x(), b.x()));
      String r = l.get(0).nome() + l.get(1).nome() + l.get(2).nome();
      l.sort(Comparator.comparingDouble(Ponto::y));
      Collections.sort(NOMES);
      NOMES.forEach(x -> {
         if (x == null || VEZES == null) {
            VEZES.remove();
         }

         Objects.requireNonNull(x);
         ORDEM.add(x);
      });
      int k = (l.isEmpty() ? 0 : 1) + (NOMES.isEmpty() ? 0 : 2);
      return r + k + ORDEM + l.get(0).nome() + l.get(1).nome() + l.get(2).nome() + NOMES;
   }

   private static final List<String> ORDEM = new ArrayList<>();
   private static final List<String> NOMES = new ArrayList<>(List.of("z", "k"));

   static double guardado(DoubleSupplier f, BooleanSupplier q) {
      return q.getAsBoolean() ? f.getAsDouble() : -1.0;
   }

   static String funcoes() {
      List<String> l = new ArrayList<>();
      BiConsumer<String, Integer> p = (a, b) -> l.add(a + b);
      IntConsumer i = x -> l.add("i" + x);
      p.accept("a", 2);
      i.accept(7);
      return l + " " + guardado(() -> 2.5, () -> l.size() == 2) + guardado(() -> 2.5, () -> false);
   }

   static String nulos(String s) {
      try {
         return Objects.requireNonNull(s, "faltou o s") + Objects.requireNonNullElse(s, "x") + Objects.equals(s, "a") + Objects.equals(null, s);
      } catch (NullPointerException e) {
         return e.getMessage() + Objects.requireNonNullElse(s, "x") + Objects.equals(s, null);
      }
   }

   static int presa(int n) {
      synchronized (TRANCA) {
         if (n > 3) {
            return n * 2;
         }
      }

      return n;
   }

   static boolean relogio() {
      long a = System.nanoTime();
      return System.nanoTime() - a >= 0L;
   }

   static String letras(String s) {
      int n = 0;
      int m = 0;

      for (char c : s.toCharArray()) {
         if (Character.isDigit(c)) {
            n++;
         } else if (Character.isWhitespace(c)) {
            m++;
         }
      }

      int[] v = new int[3];
      java.util.Arrays.fill(v, 7);
      return n + "," + m + "," + v[2] + Boolean.TRUE;
   }

   public static void main(String[] args) {
      System.out.println(mistura(1.0F, 3.0F, 0.25F) + " " + mistura(1.0F, 3.0F, 9.0F));
      System.out.println(reais());

      for (float x : new float[]{1.5F, Float.NaN, Float.POSITIVE_INFINITY, Float.NEGATIVE_INFINITY, Float.MAX_VALUE}) {
         System.out.println(numeros(x));
      }

      for (String s : new String[]{"1.5", " 2 ", "x", "", "1e40", "-0", "NaN", "3f", "inf"}) {
         System.out.println(le(s));
      }

      System.out.println(mapas());
      System.out.println(listas());
      System.out.println(filas());
      System.out.println(ordens());
      System.out.println(funcoes());
      System.out.println(nulos("a") + " " + nulos(null));
      System.out.println(presa(2) + " " + presa(4) + " " + relogio());
      System.out.println(letras("ab 12Bé"));
   }
}
