package m;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Supplier;

public final class Formas {
   interface Nomeado {
      String nome();

      default String titulo() {
         return "<" + this.nome() + ">" + this.extra(1);
      }

      int extra(int n);

      static String junta(List<Nomeado> l) {
         StringBuilder o = new StringBuilder();

         for (Nomeado x : l) {
            o.append(x.titulo());
         }

         return o.toString();
      }
   }

   interface Medido extends Nomeado {
      double area();

      default int extra(int n) {
         return n * 10;
      }
   }

   abstract static class Peca implements Medido {
      private static int criadas = 0;
      protected final String nome;
      protected int vezes;
      String nota;

      Peca(String nome) {
         this.nome = nome.trim();
         criadas++;
      }

      public String nome() {
         return this.nome;
      }

      protected abstract double lado();

      double dobro() {
         this.vezes++;
         return this.lado() * 2.0 + this.ajuste();
      }

      private double ajuste() {
         return 0.5;
      }

      String diz() {
         return "peca " + this.nome + this.vezes + (this.nota == null ? "-" : this.nota);
      }

      boolean mesma(Peca o) {
         return this == o || this.nome.equals(o.nome) && this.ajuste() == o.ajuste();
      }
   }

   static class Quadrado extends Peca {
      private final double l;

      Quadrado(String n, double l) {
         super(n + " q");
         this.l = l;
      }

      protected double lado() {
         return this.l;
      }

      public double area() {
         return this.l * this.l;
      }

      String diz() {
         return "quadrado/" + super.diz();
      }
   }

   static final class Cubo extends Quadrado {
      Cubo(double l) {
         super("cubo", l);
         this.vezes = 5;
         this.nota = "!";
      }

      public double area() {
         return super.area() * 6.0;
      }

      String diz() {
         return "cubo/" + super.diz();
      }

      public String titulo() {
         return "[" + super.titulo() + "]";
      }

      double ajuste() {
         return 99.0;
      }
   }

   record Ponto(String nome, int peso) implements Nomeado, Runnable {
      public int extra(int n) {
         return this.peso + n;
      }

      public void run() {
         LOG.add("corre " + this.nome);
      }
   }

   enum Cor implements Nomeado {
      AZUL,
      ROXO;

      public String nome() {
         return this.name().toLowerCase(java.util.Locale.ROOT);
      }

      public int extra(int n) {
         return this.ordinal() - n;
      }
   }

   interface Conta {
      int faz(int a, int b);

      default int duas(int a) {
         return this.faz(a, a);
      }

      static Conta soma() {
         return (a, b) -> a + b;
      }
   }

   static final class Vezes implements Conta {
      private final int k;

      Vezes(int k) {
         this.k = k;
      }

      public int faz(int a, int b) {
         return a * b * this.k;
      }
   }

   private static final Object TRANCA = new Object();
   private static final List<String> LOG = new ArrayList<>();

   static String qual(Object o) {
      if (o instanceof String s) {
         return "texto " + s;
      } else if (o instanceof Integer n) {
         return "inteiro " + (n + 1);
      } else if (o instanceof Quadrado q) {
         return "quadrado " + q.diz();
      } else if (o instanceof Nomeado n) {
         return "nomeado " + n.nome();
      } else {
         return o == null ? "nada" : "outro";
      }
   }

   static String troca(Nomeado n) {
      try {
         return ((Peca)n).diz();
      } catch (ClassCastException e) {
         return "nao e peca";
      }
   }

   static Peca escolhe(boolean b) {
      return b ? new Quadrado("a", 1.0) : new Cubo(2.0);
   }

   static int roda(Conta c, Runnable r) {
      r.run();
      return c.duas(3) + c.faz(1, 2);
   }

   public static void main(String[] args) {
      Quadrado q = new Quadrado("  um", 3.0);
      Cubo c = new Cubo(2.0);
      Ponto p = new Ponto("pt", 7);
      List<Nomeado> l = new ArrayList<>(List.of(q, c, p, Cor.ROXO));
      System.out.println(Nomeado.junta(l));
      List<Peca> ps = new ArrayList<>();
      ps.add(q);
      ps.add(c);

      for (Peca x : ps) {
         x.nota = x.nota == null ? "n" : x.nota + "m";
         x.vezes += 2;
         System.out.println(x.diz() + " " + x.dobro() + " " + x.area() + " " + x.mesma(q) + " " + x.titulo() + " " + x.vezes);
      }

      System.out.println(Peca.criadas + " " + l.contains(new Ponto("pt", 7)) + l.contains(new Cubo(2.0)) + l.contains(Cor.AZUL) + l.indexOf(Cor.ROXO) + l.indexOf(c));
      Map<Nomeado, Integer> m = new HashMap<>();
      m.put(new Ponto("a", 1), 1);
      m.put(new Ponto("a", 1), 2);
      m.put(q, 3);
      m.put(Cor.AZUL, 4);
      System.out.println(m.size() + " " + m.get(new Ponto("a", 1)) + m.get(q) + m.get(Cor.AZUL) + m.get(c));
      System.out.println(qual("x") + ", " + qual(4) + ", " + qual(c) + ", " + qual(p) + ", " + qual(Cor.AZUL) + ", " + qual(null) + ", " + qual(TRANCA) + ", " + qual(ps.get(0)));
      System.out.println(troca(c) + ", " + troca(p));
      Peca e = escolhe(true);
      Peca f = escolhe(false);
      Nomeado g = e;
      System.out.println(e.nome() + f.nome() + (e == g) + (g == f) + (e != f) + e.equals(f) + g.equals(e) + p.equals(new Ponto("pt", 7)));
      System.out.println(roda(new Vezes(2), p) + " " + roda(Conta.soma(), () -> LOG.add("lambda")) + " " + roda((a, b) -> a - b, p) + LOG);
      Supplier<Nomeado> s = () -> Cor.AZUL;
      Object o = p;
      System.out.println(s.get().titulo() + (o == p) + o.equals(new Ponto("pt", 7)) + o + "/" + String.valueOf((Object)Cor.ROXO));
   }
}
