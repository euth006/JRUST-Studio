package net.minecraft.world;

import net.minecraft.world.entity.HumanoidArm;

public enum InteractionHand {
   MAIN_HAND,
   OFF_HAND;

   public HumanoidArm asArm(HumanoidArm principal) {
      return this == MAIN_HAND ? principal : principal.getOpposite();
   }
}
