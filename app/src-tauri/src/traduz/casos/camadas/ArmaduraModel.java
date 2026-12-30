package n.cliente;

import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.PartPose;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.CubeListBuilder;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.model.geom.builders.MeshDefinition;
import net.minecraft.client.renderer.entity.state.HumanoidRenderState;

public class ArmaduraModel<S extends HumanoidRenderState> extends HumanoidModel<S> {
   private final ModelPart ombreira;

   public ArmaduraModel(ModelPart root) {
      super(root);
      this.ombreira = this.rightArm.getChild("ombreira");
      this.head.visible = false;
   }

   public static LayerDefinition cria() {
      MeshDefinition mesh = HumanoidModel.createMesh(new CubeDeformation(1.0F), 0.0F);
      mesh.getRoot().getChild("right_arm").addOrReplaceChild("ombreira", CubeListBuilder.create().texOffs(40, 0).addBox(-5.0F, -4.0F, -3.0F, 6.0F, 3.0F, 6.0F), PartPose.ZERO);
      return LayerDefinition.create(mesh, 64, 32);
   }

   @Override
   public void setupAnim(S state) {
      super.setupAnim(state);
      this.ombreira.xRot = -this.rightArm.xRot * 0.5F;
   }
}
