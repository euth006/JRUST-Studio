package net.minecraft.world.entity;

public enum HumanoidArm {
   LEFT,
   RIGHT;

   public HumanoidArm getOpposite() {
      return this == LEFT ? RIGHT : LEFT;
   }

   public String getSerializedName() {
      return this == LEFT ? "left" : "right";
   }
}
