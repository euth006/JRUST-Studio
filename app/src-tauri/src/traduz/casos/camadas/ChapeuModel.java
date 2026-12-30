package n.cliente;

import net.minecraft.client.model.EntityModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.PartPose;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.CubeListBuilder;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.model.geom.builders.MeshDefinition;
import net.minecraft.client.model.geom.builders.PartDefinition;
import net.minecraft.client.renderer.entity.state.AvatarRenderState;
import net.minecraft.resources.Identifier;
import net.minecraft.util.Mth;

public class ChapeuModel extends EntityModel<AvatarRenderState> {
   public static final ModelLayerLocation LAYER = new ModelLayerLocation(Identifier.fromNamespaceAndPath("n", "chapeu"), "main");
   private final ModelPart chapeu;
   private final ModelPart pena;

   public ChapeuModel(ModelPart root) {
      super(root);
      this.chapeu = root.getChild("chapeu");
      this.pena = this.chapeu.getChild("pena");
   }

   public static LayerDefinition createBodyLayer() {
      MeshDefinition meshdefinition = new MeshDefinition();
      PartDefinition partdefinition = meshdefinition.getRoot();
      PartDefinition chapeu = partdefinition.addOrReplaceChild(
         "chapeu",
         CubeListBuilder.create()
            .texOffs(0, 0)
            .addBox(-5.0F, -9.0F, -5.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.25F))
            .texOffs(0, 11)
            .mirror()
            .addBox(-3.0F, -13.0F, -3.0F, 6.0F, 4.0F, 6.0F),
         PartPose.offset(0.0F, 1.0F, 0.0F)
      );
      chapeu.addOrReplaceChild(
         "pena", CubeListBuilder.create().texOffs(24, 11).addBox(-0.5F, -4.0F, 0.0F, 1.0F, 4.0F, 2.0F), PartPose.offsetAndRotation(3.0F, -12.0F, 0.0F, 0.0F, 0.0F, 0.5F)
      );
      return LayerDefinition.create(meshdefinition, 64, 32);
   }

   @Override
   public void setupAnim(AvatarRenderState state) {
      super.setupAnim(state);
      this.pena.zRot = this.pena.zRot + Mth.sin(state.ageInTicks * 0.1F) * 0.2F;
      this.pena.visible = !state.isCrouching;
   }
}
