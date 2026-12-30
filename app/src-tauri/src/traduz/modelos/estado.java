package net.minecraft.client.renderer.entity.state;

import net.minecraft.world.entity.Pose;

public class EntityRenderState {
   public float ageInTicks;
}

class LivingEntityRenderState extends EntityRenderState {
   public float bodyRot;
   public float yRot;
   public float xRot;
   public float deathTime;
   public float walkAnimationPos;
   public float walkAnimationSpeed;
   public float scale = 1.0F;
   public float ageScale = 1.0F;
   public boolean isUpsideDown;
   public boolean isBaby;
   public boolean isInWater;
   public boolean hasRedOverlay;
   public Pose pose = Pose.STANDING;

   public boolean hasPose(Pose pose) {
      return this.pose == pose;
   }
}

class ArmedEntityRenderState extends LivingEntityRenderState {
}

class HumanoidRenderState extends ArmedEntityRenderState {
   public boolean isCrouching;
   public boolean isVisuallySwimming;
}

class AvatarRenderState extends HumanoidRenderState {
   public int id;
}
