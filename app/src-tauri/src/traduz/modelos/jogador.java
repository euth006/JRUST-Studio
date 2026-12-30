package net.minecraft.client.model.player;

import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelPart;

public class PlayerModel extends HumanoidModel {
   public final ModelPart jacket;
   public final ModelPart rightSleeve;
   public final ModelPart leftSleeve;
   public final ModelPart rightPants;
   public final ModelPart leftPants;

   public PlayerModel(ModelPart root, boolean slim) {
      super(root);
      this.leftSleeve = this.leftArm.getChild("left_sleeve");
      this.rightSleeve = this.rightArm.getChild("right_sleeve");
      this.leftPants = this.leftLeg.getChild("left_pants");
      this.rightPants = this.rightLeg.getChild("right_pants");
      this.jacket = this.body.getChild("jacket");
   }
}
