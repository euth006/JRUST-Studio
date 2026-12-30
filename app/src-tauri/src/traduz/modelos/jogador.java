package net.minecraft.client.model.player;

import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelPart;

public class PlayerModel extends HumanoidModel {
   public final ModelPart jacket;
   public final ModelPart rightSleeve;
   public final ModelPart leftSleeve;
   public final ModelPart rightPants;
   public final ModelPart leftPants;

   public PlayerModel(ModelPart head, ModelPart hat, ModelPart body, ModelPart jacket, ModelPart rightArm, ModelPart rightSleeve, ModelPart leftArm, ModelPart leftSleeve, ModelPart rightLeg, ModelPart rightPants, ModelPart leftLeg, ModelPart leftPants) {
      super(head, hat, body, rightArm, leftArm, rightLeg, leftLeg);
      this.jacket = jacket;
      this.rightSleeve = rightSleeve;
      this.leftSleeve = leftSleeve;
      this.rightPants = rightPants;
      this.leftPants = leftPants;
   }
}
