package n.cliente;

import com.mojang.blaze3d.vertex.PoseStack;
import n.Itens;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.entity.RenderLayerParent;
import net.minecraft.client.renderer.entity.layers.RenderLayer;
import net.minecraft.client.renderer.entity.state.HumanoidRenderState;
import net.minecraft.resources.Identifier;

public class ArmaduraLayer<S extends HumanoidRenderState, M extends HumanoidModel<S>> extends RenderLayer<S, M> {
   private static final Identifier TEXTURA = Identifier.fromNamespaceAndPath("n", "textures/entity/armadura.png");
   private final ArmaduraModel<S> model;

   public ArmaduraLayer(RenderLayerParent<S, M> parent, ArmaduraModel<S> model) {
      super(parent);
      this.model = model;
   }

   @Override
   public void submit(PoseStack poseStack, SubmitNodeCollector collector, int light, S state, float yRot, float xRot) {
      if (state.chestEquipment.is(Itens.PEITORAL.get())) {
         this.model.leftLeg.visible = this.getParentModel().hat.x == 0.0F;
         coloredCutoutModelCopyLayerRender(this.model, TEXTURA, poseStack, collector, light, state, -1, 1);
      }
   }
}
