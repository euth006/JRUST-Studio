package net.minecraft.client.renderer.entity;

import net.minecraft.client.model.geom.EntityModelSet;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.ModelPart;

public interface EntityRendererProvider {
   public static class Context {
      public EntityModelSet getModelSet() {
         return new EntityModelSet();
      }

      public ModelPart bakeLayer(ModelLayerLocation nome) {
         return this.getModelSet().bakeLayer(nome);
      }
   }
}
