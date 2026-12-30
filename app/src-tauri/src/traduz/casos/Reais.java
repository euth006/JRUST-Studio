package m;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;

/** Float e Double como chave: o Java compara pelos bits, e não com ==. */
public class Reais {
    private final Map<Float, List<String>> linha = new TreeMap<>();
    private final Map<Float, Integer> vezes = new HashMap<>();

    void poe(float t, String nome) {
        this.linha.computeIfAbsent(t, k -> new ArrayList<>()).add(nome);
        this.vezes.merge(t, 1, Integer::sum);
    }

    String mostra() {
        StringBuilder s = new StringBuilder();
        for (Map.Entry<Float, List<String>> e : this.linha.entrySet()) {
            s.append(e.getKey()).append(' ').append(e.getValue()).append(' ').append(this.vezes.get(e.getKey())).append('\n');
        }
        float soma = 0.0F;
        for (Float t : this.linha.keySet()) {
            soma += t * 2.0F;
        }
        for (float t : this.linha.keySet()) {
            soma -= t;
        }
        return s.append(soma).toString();
    }

    static String tempos(List<Double> v) {
        Set<Double> juntos = new TreeSet<>(v);
        double maior = 0.0;
        for (double x : juntos) {
            maior = Math.max(maior, x);
        }
        return juntos + " " + juntos.contains(0.0) + " " + juntos.contains(-0.0) + " " + juntos.size() + " " + maior;
    }

    public static void main(String[] args) {
        Reais r = new Reais();
        r.poe(1.5F, "b");
        r.poe(0.25F, "a");
        r.poe(1.5F, "c");
        r.poe(-0.0F, "menos");
        r.poe(0.0F, "mais");
        System.out.println(r.mostra());
        float zero = 0.0F;
        Set<Float> nan = new HashSet<>();
        System.out.println(nan.add(zero / zero) + " " + nan.add(zero / zero) + " " + nan.size() + " " + nan.contains(zero / zero));
        List<Double> v = new ArrayList<>();
        v.add(3.5);
        v.add(0.0);
        v.add(3.5);
        v.add(-1.0);
        System.out.println(tempos(v));
        Map<Double, String> m = new LinkedHashMap<>();
        m.put(2.0, "dois");
        m.put(1.0, "um");
        m.putIfAbsent(2.0, "outro");
        System.out.println(m + " " + m.getOrDefault(9.0, "nada") + " " + m.containsKey(1.0) + " " + m.remove(1.0) + " " + m.size());
    }
}
