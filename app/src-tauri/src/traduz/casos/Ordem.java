package m;

import java.util.ArrayList;
import java.util.List;

public final class Ordem {
   private static final List<String> LOG = new ArrayList<>();

   static String nota(String s) {
      LOG.add(s);
      return s;
   }

   abstract static class Base {
      static int total = 0;
      final String a = nota("campo da base");
      final String nome;
      final long quadrado;
      int conta = 1;

      Base(String nome, long n) {
         nota("base " + this.une(nome, ","));
         nome = nome.trim();
         this.nome = nome;
         this.quadrado = n * n;
         total++;
      }

      abstract String passo(int n);

      String passo(String s) {
         return "base:" + s;
      }

      String une(String a, String b) {
         return a + b;
      }

      String todos() {
         return this.passo(this.conta) + this.passo(this.nome);
      }
   }

   static class Meio extends Base {
      final String b = nota("campo do meio " + this.nome);
      final int tamanho = this.nome.length();

      Meio(String quem, int k) {
         super(quem, k);
         nota("meio " + this.b);
         this.conta += this.tamanho;
      }

      String passo(int n) {
         return "meio" + n;
      }
   }

   static final class Ponta extends Meio {
      String une(String[] s) {
         return "nao e este" + s.length;
      }

      private final List<String> partes = new ArrayList<>();

      Ponta() {
         super(nota(" ponta "), 100000);
         this.partes.add(this.nome + this.quadrado);
         nota("ponta");
      }

      String passo(int n) {
         return super.passo(n + 1) + this.partes;
      }

      String passo(String s) {
         return "ponta:" + super.passo(s);
      }
   }

   interface Um {
      default String quem() {
         return "um";
      }

      int peso();
   }

   interface Dois extends Um {
      default String quem() {
         return "dois " + this.peso();
      }
   }

   static class Velho implements Um {
      public int peso() {
         return 1;
      }
   }

   static final class Novo extends Velho implements Dois {
   }

   record Par(Um um, Object o, float f) {
   }

   private static int soma(int n) {
      int valor;
      try {
         valor = Integer.parseInt("" + n) + 1;
      } finally {
         LOG.add("fim");
      }

      return valor;
   }

   static Um acha(int n) {
      return n == 0 ? null : (n == 1 ? new Velho() : new Novo());
   }

   public static void main(String[] args) {
      Base m = new Meio("  mei", 3);
      Base p = new Ponta();
      System.out.println(LOG);
      System.out.println(m.todos() + " " + m.quadrado + " " + m.conta + " " + p.todos() + " " + p.quadrado + " " + Base.total);
      Um x = new Velho();
      Um y = new Novo();
      System.out.println(x.quem() + ", " + y.quem() + ", " + (acha(0) == null) + (acha(1) instanceof Dois) + (acha(2) instanceof Dois) + (acha(0) instanceof Um));
      Par a = new Par(x, "t", 0.0F);
      System.out.println(a.equals(new Par(x, "t", 0.0F)) + " " + a.equals(new Par(y, "t", 0.0F)) + " " + a.equals(new Par(x, "t", -0.0F)) + " " + a.equals(new Par(x, 5, 0.0F)));
      Object[] os = new Object[]{"a", 2, 2.5F, 'c', true, 7L};
      StringBuilder s = new StringBuilder();

      for (Object o : os) {
         s.append(o).append(o instanceof Integer ? "#" : ";");
      }

      System.out.println(s + " " + soma(4));
      List<Object> l = new ArrayList<>();
      l.add(1);
      l.add("1");
      l.add(1L);
      System.out.println(l.contains(1) + " " + l.contains("1") + " " + l.contains(2) + " " + l.size());

      try {
         System.out.println((String)l.get(0));
      } catch (ClassCastException e) {
         System.out.println("cast");
      }
   }
}
