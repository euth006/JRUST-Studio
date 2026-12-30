package net.minecraft.client.model.geom;

public class ModelPart {
   public float x;
   public float y;
   public float z;
   public float xRot;
   public float yRot;
   public float zRot;
   public float xScale = 1.0F;
   public float yScale = 1.0F;
   public float zScale = 1.0F;
   private PartPose initialPose;

   public ModelPart(PartPose initialPose) {
      this.initialPose = initialPose;
      this.loadPose(initialPose);
   }

   public PartPose storePose() {
      return PartPose.offsetAndRotation(this.x, this.y, this.z, this.xRot, this.yRot, this.zRot);
   }

   public PartPose getInitialPose() {
      return this.initialPose;
   }

   public void setInitialPose(PartPose pose) {
      this.initialPose = pose;
   }

   public void resetPose() {
      this.loadPose(this.initialPose);
   }

   public void loadPose(PartPose pose) {
      this.x = pose.x();
      this.y = pose.y();
      this.z = pose.z();
      this.xRot = pose.xRot();
      this.yRot = pose.yRot();
      this.zRot = pose.zRot();
      this.xScale = pose.xScale();
      this.yScale = pose.yScale();
      this.zScale = pose.zScale();
   }

   public void setPos(float x, float y, float z) {
      this.x = x;
      this.y = y;
      this.z = z;
   }

   public void setRotation(float xRot, float yRot, float zRot) {
      this.xRot = xRot;
      this.yRot = yRot;
      this.zRot = zRot;
   }
}

record PartPose(float x, float y, float z, float xRot, float yRot, float zRot, float xScale, float yScale, float zScale) {
   public static final PartPose ZERO = offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.0F);

   public static PartPose offset(float x, float y, float z) {
      return offsetAndRotation(x, y, z, 0.0F, 0.0F, 0.0F);
   }

   public static PartPose rotation(float xRot, float yRot, float zRot) {
      return offsetAndRotation(0.0F, 0.0F, 0.0F, xRot, yRot, zRot);
   }

   public static PartPose offsetAndRotation(float x, float y, float z, float xRot, float yRot, float zRot) {
      return new PartPose(x, y, z, xRot, yRot, zRot, 1.0F, 1.0F, 1.0F);
   }

   public PartPose translated(float x, float y, float z) {
      return new PartPose(this.x + x, this.y + y, this.z + z, this.xRot, this.yRot, this.zRot, this.xScale, this.yScale, this.zScale);
   }

   public PartPose withScale(float s) {
      return new PartPose(this.x, this.y, this.z, this.xRot, this.yRot, this.zRot, s, s, s);
   }

   public PartPose scaled(float s) {
      return this.scaled(s, s, s);
   }

   public PartPose scaled(float x, float y, float z) {
      return new PartPose(this.x * x, this.y * y, this.z * z, this.xRot, this.yRot, this.zRot, this.xScale * x, this.yScale * y, this.zScale * z);
   }
}
