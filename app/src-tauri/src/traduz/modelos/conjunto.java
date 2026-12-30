package net.minecraft.client.model.geom;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Supplier;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.resources.Identifier;

public record ModelLayerLocation(Identifier model, String layer) {
   public String toString() {
      return this.model.getNamespace() + ":" + this.model.getPath() + "#" + this.layer;
   }
}

public class EntityModelSet {
   private static final Map<ModelLayerLocation, Supplier<LayerDefinition>> MOLDES = new LinkedHashMap<>();
   private static final Map<ModelLayerLocation, LayerDefinition> PRONTOS = new HashMap<>();

   public static void registra(ModelLayerLocation nome, Supplier<LayerDefinition> molde) {
      MOLDES.put(nome, molde);
   }

   public static List<ModelLayerLocation> nomes() {
      PRONTOS.clear();
      return new ArrayList<>(MOLDES.keySet());
   }

   /** O jogo faz cada molde uma vez, ao carregar os recursos, e tira dele quantas peças pedirem. */
   public static void prepara(ModelLayerLocation nome) {
      Supplier<LayerDefinition> m = MOLDES.get(nome);
      PRONTOS.put(nome, m.get());
   }

   public ModelPart bakeLayer(ModelLayerLocation nome) {
      LayerDefinition m = PRONTOS.get(nome);
      if (m == null) {
         throw new IllegalArgumentException("No model for layer " + nome);
      }
      return m.bakeRoot();
   }
}
