package n.cliente;

import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.math.Axis;
import net.minecraft.client.model.geom.EntityModelSet;
import net.minecraft.client.model.player.PlayerModel;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.entity.LivingEntityRenderer;
import net.minecraft.client.renderer.entity.RenderLayerParent;
import net.minecraft.client.renderer.entity.layers.RenderLayer;
import net.minecraft.client.renderer.entity.state.AvatarRenderState;
import net.minecraft.client.renderer.rendertype.RenderTypes;
import net.minecraft.client.renderer.texture.OverlayTexture;
import net.minecraft.resources.Identifier;

public class ChapeuLayer extends RenderLayer<AvatarRenderState, PlayerModel> {
   private static final Identifier TEXTURA = Identifier.fromNamespaceAndPath("n", "textures/entity/chapeu.png");
   private static final Identifier OLHOS = Identifier.fromNamespaceAndPath("n", "textures/entity/olhos.png");
   private final ChapeuModel model;

   public ChapeuLayer(RenderLayerParent<AvatarRenderState, PlayerModel> parent, EntityModelSet modelos) {
      super(parent);
      this.model = new ChapeuModel(modelos.bakeLayer(ChapeuModel.LAYER));
   }

   @Override
   public void submit(PoseStack poseStack, SubmitNodeCollector collector, int light, AvatarRenderState state, float yRot, float xRot) {
      if (state.isInvisible) {
         return;
      }

      poseStack.pushPose();
      this.getParentModel().getHead().translateAndRotate(poseStack);
      poseStack.translate(0.0F, -0.125F, 0.0F);
      poseStack.scale(1.1F, 1.1F, 1.1F);
      collector.submitModel(this.model, state, poseStack, RenderTypes.entityCutout(TEXTURA), light, LivingEntityRenderer.getOverlayCoords(state, 0.0F), -13108, null, state.outlineColor);
      poseStack.rotateDegrees(Axis.YP, 90.0F);
      poseStack.rotate(Axis.XN.rotationDegrees(30.0F));
      collector.submitModel(this.model, state, poseStack, RenderTypes.eyes(OLHOS), 15728880, OverlayTexture.NO_OVERLAY, state.outlineColor);
      poseStack.popPose();
   }
}
