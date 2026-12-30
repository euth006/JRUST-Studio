package net.minecraft.client.renderer.entity.layers;

import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.model.EntityModel;
import net.minecraft.client.model.Model;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.entity.LivingEntityRenderer;
import net.minecraft.client.renderer.entity.RenderLayerParent;
import net.minecraft.client.renderer.entity.state.EntityRenderState;
import net.minecraft.client.renderer.entity.state.LivingEntityRenderState;
import net.minecraft.client.renderer.rendertype.RenderTypes;
import net.minecraft.resources.Identifier;

public abstract class RenderLayer {
   private final RenderLayerParent doPai;

   public RenderLayer(RenderLayerParent pai) {
      this.doPai = pai;
   }

   public EntityModel gancho$jrust$pai() {
      EntityModel m = this.doPai.getModel();
      if (m == null) {
         throw new IllegalStateException("o Horizon não entrega o corpo desta criatura");
      }
      return m;
   }

   public abstract void gancho$jrust$desenha(PoseStack pilha, SubmitNodeCollector coletor, int luz, EntityRenderState estado, float yRot, float xRot);

   protected static void coloredCutoutModelCopyLayerRender(Model modelo, Identifier imagem, PoseStack pilha, SubmitNodeCollector coletor, int luz, LivingEntityRenderState estado, int cor, int vez) {
      if (!estado.isInvisible) {
         renderColoredCutoutModel(modelo, imagem, pilha, coletor, luz, estado, cor, vez);
      }
   }

   protected static void renderColoredCutoutModel(Model modelo, Identifier imagem, PoseStack pilha, SubmitNodeCollector coletor, int luz, LivingEntityRenderState estado, int cor, int vez) {
      coletor.order(vez).submitModel(modelo, estado, pilha, RenderTypes.entityCutout(imagem), luz, LivingEntityRenderer.getOverlayCoords(estado, 0.0F), cor, null, estado.outlineColor);
   }
}
