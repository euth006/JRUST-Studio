package net.neoforged.neoforge.client.event;

import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;
import java.util.function.Supplier;
import net.minecraft.client.model.geom.EntityModelSet;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.renderer.entity.Donos;
import net.minecraft.client.renderer.entity.EntityRendererProvider;
import net.minecraft.client.renderer.entity.LivingEntityRenderer;
import net.minecraft.client.renderer.entity.player.AvatarRenderer;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.player.PlayerModelType;

public class EntityRenderersEvent {
   public static class RegisterLayerDefinitions {
      public void registerLayerDefinition(ModelLayerLocation nome, Supplier<LayerDefinition> molde) {
         EntityModelSet.registra(nome, molde);
      }
   }

   public static class AddLayers {
      public Set<PlayerModelType> getSkins() {
         Set<PlayerModelType> s = new LinkedHashSet<>();
         s.add(PlayerModelType.SLIM);
         s.add(PlayerModelType.WIDE);
         return s;
      }

      public AvatarRenderer getPlayerRenderer(PlayerModelType tipo) {
         return (AvatarRenderer)Donos.TODOS.get(tipo == PlayerModelType.SLIM ? "slim" : "wide");
      }

      public LivingEntityRenderer getRenderer(EntityType tipo) {
         return Donos.TODOS.get(tipo.nome);
      }

      public Set<EntityType> getEntityTypes() {
         Set<EntityType> s = new LinkedHashSet<>();
         for (String n : Donos.TODOS.keySet()) {
            if (n.contains(":")) {
               s.add(EntityType.de(n));
            }
         }
         return s;
      }

      public EntityModelSet getEntityModels() {
         return new EntityModelSet();
      }

      public EntityRendererProvider.Context getContext() {
         return new EntityRendererProvider.Context();
      }
   }
}
