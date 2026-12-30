package com.mojang.math;

import org.joml.Quaternionf;

public class Axis {
   public static final Axis XN = new Axis(-1.0F, 0.0F, 0.0F);
   public static final Axis XP = new Axis(1.0F, 0.0F, 0.0F);
   public static final Axis YN = new Axis(0.0F, -1.0F, 0.0F);
   public static final Axis YP = new Axis(0.0F, 1.0F, 0.0F);
   public static final Axis ZN = new Axis(0.0F, 0.0F, -1.0F);
   public static final Axis ZP = new Axis(0.0F, 0.0F, 1.0F);
   public final float x;
   public final float y;
   public final float z;

   private Axis(float x, float y, float z) {
      this.x = x;
      this.y = y;
      this.z = z;
   }

   public Quaternionf rotation(float giro) {
      return new Quaternionf().rotationXYZ(this.x * giro, this.y * giro, this.z * giro);
   }

   public Quaternionf rotationDegrees(float graus) {
      return this.rotation(graus * (float) (Math.PI / 180.0));
   }
}
