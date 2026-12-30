package net.fabricmc.fabric.api.client.rendering.v1;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Supplier;
import net.minecraft.client.model.geom.EntityModelSet;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.renderer.entity.Donos;
import net.minecraft.client.renderer.entity.EntityRendererProvider;
import net.minecraft.client.renderer.entity.LivingEntityRenderer;
import net.minecraft.client.renderer.entity.layers.RenderLayer;
import net.minecraft.world.entity.EntityType;

public class ModelLayerRegistry {
   public static void registerModelLayer(ModelLayerLocation nome, Supplier<LayerDefinition> molde) {
      EntityModelSet.registra(nome, molde);
   }
}

public interface LivingEntityRenderLayerRegistrationCallback {
   Evento EVENT = new Evento();

   void registerLayers(EntityType tipo, LivingEntityRenderer dono, RegistrationHelper ajuda, EntityRendererProvider.Context contexto);

   public static class RegistrationHelper {
      private final LivingEntityRenderer dono;

      public RegistrationHelper(LivingEntityRenderer dono) {
         this.dono = dono;
      }

      public void register(RenderLayer camada) {
         this.dono.addLayer(camada);
      }
   }
}

public class Evento {
   private static final List<LivingEntityRenderLayerRegistrationCallback> ouvintes = new ArrayList<>();

   public void register(LivingEntityRenderLayerRegistrationCallback f) {
      ouvintes.add(f);
   }

   /** O Fabric avisa uma vez por criatura, e duas pelo jogador, que tem dois corpos. */
   public static void avisa() {
      for (String n : new ArrayList<>(Donos.TODOS.keySet())) {
         EntityType t = EntityType.de(n.contains(":") ? n : "minecraft:player");
         LivingEntityRenderer d = Donos.TODOS.get(n);
         for (LivingEntityRenderLayerRegistrationCallback f : ouvintes) {
            f.registerLayers(t, d, new LivingEntityRenderLayerRegistrationCallback.RegistrationHelper(d), new EntityRendererProvider.Context());
         }
      }
   }
}
