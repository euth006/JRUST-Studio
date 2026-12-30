package com.mojang.blaze3d.vertex;

import java.util.ArrayList;
import java.util.List;

/** Guarda os passos em vez da matriz, porque é em passos que o Horizon desenha. */
public class PoseStack {
   private final List<float[]> passos = new ArrayList<>();
   private final List<Integer> marcas = new ArrayList<>();

   /** Mover é `x, y, z`; escalar, `x, y, z, 0`; girar, `eixo x, y, z, graus, e o centro x, y, z`. */
   public List<float[]> passos() {
      return new ArrayList<>(this.passos);
   }

   public void translate(float x, float y, float z) {
      this.passos.add(new float[]{x, y, z});
   }

   public void translate(double x, double y, double z) {
      this.translate((float)x, (float)y, (float)z);
   }

   public void scale(float x, float y, float z) {
      if (x != 1.0F || y != 1.0F || z != 1.0F) {
         this.passos.add(new float[]{x, y, z, 0.0F});
      }
   }

   public void gira(float x, float y, float z, double graus) {
      this.giraEm(x, y, z, graus, 0.0F, 0.0F, 0.0F);
   }

   private void giraEm(float x, float y, float z, double graus, float px, float py, float pz) {
      if (graus != 0.0) {
         this.passos.add(new float[]{x, y, z, (float)graus, px, py, pz});
      }
   }

   public void rotateDegrees(com.mojang.math.Axis eixo, float graus) {
      this.gira(eixo.x, eixo.y, eixo.z, graus);
   }

   public void rotate(com.mojang.math.Axis eixo, float giro) {
      this.gira(eixo.x, eixo.y, eixo.z, Math.toDegrees(giro));
   }

   public void rotate(org.joml.Quaternionfc q) {
      this.rotateAround(q, 0.0F, 0.0F, 0.0F);
   }

   public void rotateAround(org.joml.Quaternionfc q, float px, float py, float pz) {
      double x = q.x();
      double y = q.y();
      double z = q.z();
      double t = Math.sqrt(x * x + y * y + z * z);
      if (t > 0.0) {
         this.giraEm((float)(x / t), (float)(y / t), (float)(z / t), Math.toDegrees(2.0 * Math.atan2(t, q.w())), px, py, pz);
      }
   }

   public void pushPose() {
      this.marcas.add(this.passos.size());
   }

   public void popPose() {
      if (this.marcas.isEmpty()) {
         throw new IllegalStateException("popPose sem pushPose");
      }
      int n = this.marcas.remove(this.marcas.size() - 1);
      while (this.passos.size() > n) {
         this.passos.remove(this.passos.size() - 1);
      }
   }

   public boolean isEmpty() {
      return this.marcas.isEmpty();
   }
}
