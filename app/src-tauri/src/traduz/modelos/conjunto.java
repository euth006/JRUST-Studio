package net.minecraft.client.model.geom;

import java.util.HashMap;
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
   private static final Map<ModelLayerLocation, Supplier<LayerDefinition>> MOLDES = new HashMap<>();

   public static void registra(ModelLayerLocation nome, Supplier<LayerDefinition> molde) {
      MOLDES.put(nome, molde);
   }

   public ModelPart bakeLayer(ModelLayerLocation nome) {
      Supplier<LayerDefinition> m = MOLDES.get(nome);
      if (m == null) {
         throw new IllegalArgumentException("No model for layer " + nome);
      }
      return m.get().bakeRoot();
   }
}
