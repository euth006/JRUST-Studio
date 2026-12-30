package m;

import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.IllegalFormatException;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;
import java.util.Set;

public final class Igual {
   static final class Frase {
      static final Frase VAZIA = fixa("");
      private final String chave;
      private final String reserva;
      private final Object[] partes;

      private Frase(String chave, String reserva, Object[] partes) {
         this.chave = chave;
         this.reserva = reserva;
         this.partes = partes;
      }

      static Frase de(String chave, String reserva, Object... partes) {
         return new Frase(chave, reserva == null ? chave : reserva, partes == null ? new Object[0] : (Object[])partes.clone());
      }

      static Frase fixa(String t) {
         return new Frase(null, t == null ? "" : t, new Object[0]);
      }

      String monta() {
         return formata(this.reserva, this.partes);
      }

      private static String formata(String molde, Object[] partes) {
         if (partes.length == 0) {
            return molde;
         }

         try {
            return String.format(Locale.ROOT, molde, partes);
         } catch (IllegalFormatException e) {
            return "molde ruim: " + molde;
         }
      }

      public boolean equals(Object o) {
         return o instanceof Frase t && Objects.equals(this.chave, t.chave) && this.reserva.equals(t.reserva) && Arrays.equals(this.partes, t.partes);
      }

      public int hashCode() {
         return Objects.hash(this.chave, this.reserva) * 31 + Arrays.hashCode(this.partes);
      }

      public String toString() {
         return this.chave == null ? "'" + this.reserva + "'" : this.chave + "(" + this.reserva + ")";
      }
   }

   static class Ponto {
      final int x;
      int y;

      Ponto(int x, int y) {
         this.x = x;
         this.y = y;
      }

      public boolean equals(Object outro) {
         if (this == outro) {
            return true;
         } else if (outro == null || this.getClass() != outro.getClass()) {
            return false;
         } else {
            Ponto p = (Ponto)outro;
            return this.x == p.x && this.y == p.y;
         }
      }

      public int hashCode() {
         return 31 * this.x + this.y;
      }
   }

   record Par(Frase f, Ponto p) {
   }

   private static String junta(String sep, String... ps) {
      StringBuilder s = new StringBuilder();

      for (String p : ps) {
         s.append(p).append(sep);
      }

      return s.append(ps.length).toString();
   }

   private static int soma(int... ns) {
      int t = 0;

      for (int n : ns) {
         t += n;
      }

      return t;
   }

   public static void main(String[] args) {
      Frase a = Frase.de("k", "%s tem %d de %s", "Ana", 3, true);
      Frase b = Frase.de("k", "%s tem %d de %s", "Ana", 3, true);
      Frase c = Frase.de("k", "%s tem %d de %s", "Ana", 4, true);
      System.out.println(a.equals(b) + " " + a.equals(c) + " " + a.equals(null) + " " + a.equals("k") + " " + Frase.VAZIA.equals(Frase.fixa(null)) + " " + (a == b) + " " + Objects.equals(a, b));
      System.out.println(a.monta() + "; " + Frase.de("x", null, 1).monta() + "; " + Frase.de("y", "%s %s", 1).monta() + "; " + Frase.de("z", "%d%%", "a").monta() + "; " + Frase.de("w", "%.2f|%5d|%-4s|%05d|%2$s", 1.005, 7, "b", 42).monta() + "; " + Frase.de("q", "%q", 1).monta());
      System.out.println(a + " " + Frase.VAZIA + " " + a.equals(c));
      Set<Ponto> s = new HashSet<>();
      s.add(new Ponto(1, 2));
      s.add(new Ponto(1, 2));
      s.add(new Ponto(2, 1));
      Map<Frase, Integer> m = new HashMap<>();
      m.put(a, 1);
      m.put(b, 2);
      m.put(c, 3);
      System.out.println(s.size() + " " + s.contains(new Ponto(2, 1)) + s.contains(new Ponto(2, 2)) + " " + m.size() + m.get(a) + m.get(c) + " " + List.of(a, b, c).indexOf(c));
      System.out.println(new Par(a, new Ponto(1, 1)).equals(new Par(b, new Ponto(1, 1))) + " " + new Par(a, new Ponto(1, 1)).equals(new Par(b, new Ponto(1, 0))));
      System.out.println(junta(",") + " " + junta(",", "a") + " " + junta("-", "a", "b") + " " + junta("+", new String[]{"x", "y", "z"}) + " " + soma() + " " + soma(1, 2, 3));
   }
}
