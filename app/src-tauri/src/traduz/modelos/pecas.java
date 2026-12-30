package net.minecraft.client.model.geom;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.NoSuchElementException;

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
   public boolean visible = true;
   public boolean skipDraw;
   private PartPose initialPose = PartPose.ZERO;
   /** Cada caixa em catorze números, na ordem de `CubeListBuilder.caixas`, e o tamanho da imagem. */
   public final List<float[]> caixas;
   public final Map<String, ModelPart> filhas;
   public int largura;
   public int altura;

   public ModelPart(List<float[]> caixas, Map<String, ModelPart> filhas) {
      this.caixas = caixas;
      this.filhas = filhas;
   }

   public boolean hasChild(String nome) {
      return this.filhas.containsKey(nome);
   }

   public ModelPart getChild(String nome) {
      ModelPart p = this.filhas.get(nome);
      if (p == null) {
         throw new NoSuchElementException("Can't find part " + nome);
      }
      return p;
   }

   public List<ModelPart> getAllParts() {
      List<ModelPart> l = new ArrayList<>();
      this.junta(l);
      return l;
   }

   private void junta(List<ModelPart> l) {
      l.add(this);
      for (ModelPart p : this.filhas.values()) {
         p.junta(l);
      }
   }

   public boolean isEmpty() {
      return this.caixas.isEmpty();
   }

   public void translateAndRotate(com.mojang.blaze3d.vertex.PoseStack pilha) {
      pilha.translate(this.x / 16.0F, this.y / 16.0F, this.z / 16.0F);
      pilha.gira(0.0F, 0.0F, 1.0F, Math.toDegrees(this.zRot));
      pilha.gira(0.0F, 1.0F, 0.0F, Math.toDegrees(this.yRot));
      pilha.gira(1.0F, 0.0F, 0.0F, Math.toDegrees(this.xRot));
      pilha.scale(this.xScale, this.yScale, this.zScale);
   }

   public void offsetPos(org.joml.Vector3f v) {
      this.x = this.x + v.x();
      this.y = this.y + v.y();
      this.z = this.z + v.z();
   }

   public void offsetRotation(org.joml.Vector3f v) {
      this.xRot = this.xRot + v.x();
      this.yRot = this.yRot + v.y();
      this.zRot = this.zRot + v.z();
   }

   public void offsetScale(org.joml.Vector3f v) {
      this.xScale = this.xScale + v.x();
      this.yScale = this.yScale + v.y();
      this.zScale = this.zScale + v.z();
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
