package m;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Quais passos de um fluxo o Java roda, a ordem dos campos estáticos e o que cada coleção acha. */
public class Passos {
    static final List<String> NOMES = nomes();
    static final int QUANTOS = conta();
    static final String JUNTOS = String.join("-", NOMES) + LIMITE();
    static final int LIMITE = 2 + 3;

    static List<String> nomes() {
        List<String> l = new ArrayList<>();
        l.add("a");
        l.add("b" + LIMITE);
        return l;
    }

    static int conta() {
        return NOMES.size();
    }

    static int LIMITE() {
        return LIMITE;
    }

    static int um(int x) {
        System.out.print("[" + x + "]");
        return 10 / x;
    }

    static String tenta(int qual, List<Integer> l) {
        try {
            return switch (qual) {
                case 0 -> "" + l.stream().map(x -> um(x)).skip(1).toList();
                case 1 -> "" + l.stream().map(x -> um(x)).count();
                case 2 -> "" + l.stream().map(x -> um(x)).skip(1).limit(5).count();
                case 3 -> "" + l.stream().filter(x -> um(x) > 3).skip(1).count();
                case 4 -> "" + l.stream().map(x -> um(x)).limit(1).toList();
                case 5 -> "" + l.stream().map(x -> um(x)).sorted().count();
                case 6 -> "" + l.stream().map(x -> um(x)).sorted().limit(1).toList();
                case 7 -> "" + l.stream().map(x -> um(x)).distinct().count();
                case 8 -> "" + l.stream().skip(9).count() + l.stream().limit(9).count();
                default -> "" + l.stream().map(x -> um(x)).sorted((a, b) -> b - a).findFirst().isPresent();
            };
        } catch (ArithmeticException e) {
            return "divisão por zero";
        }
    }

    public static void main(String[] args) {
        System.out.println(NOMES + " " + QUANTOS + " " + JUNTOS);
        for (int i = 0; i < 10; i++) {
            System.out.println(i + " " + tenta(i, List.of(5, 1, 2)));
            System.out.println(i + " " + tenta(i, List.of(0, 1)));
            System.out.println(i + " " + tenta(i, List.of(2, 0)));
        }
        Map<Byte, String> m = new HashMap<>();
        m.put((byte) -1, "x");
        System.out.println(m.remove((byte) 255) + " " + m.size());
        System.out.println(Set.of(1L, 4294967297L).size() + " " + List.of(1.0, 2.5).contains(1.0));
        List<Integer> l = new ArrayList<>(List.of(7, 8, 9));
        Integer k = 8;
        l.remove(k);
        l.remove(0);
        System.out.println(l);
    }
}
