package net.minecraft.client.model;

import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.PartPose;
import net.minecraft.client.model.player.PlayerModel;
import net.minecraft.client.renderer.entity.state.AvatarRenderState;
import net.minecraft.world.entity.HumanoidArm;
import net.minecraft.world.entity.Pose;

public class HumanoidModel {
   public final ModelPart head;
   public final ModelPart hat;
   public final ModelPart body;
   public final ModelPart rightArm;
   public final ModelPart leftArm;
   public final ModelPart rightLeg;
   public final ModelPart leftLeg;

   public HumanoidModel(ModelPart head, ModelPart hat, ModelPart body, ModelPart rightArm, ModelPart leftArm, ModelPart rightLeg, ModelPart leftLeg) {
      this.head = head;
      this.hat = hat;
      this.body = body;
      this.rightArm = rightArm;
      this.leftArm = leftArm;
      this.rightLeg = rightLeg;
      this.leftLeg = leftLeg;
   }

   public ModelPart getArm(HumanoidArm arm) {
      return arm == HumanoidArm.LEFT ? this.leftArm : this.rightArm;
   }

   public ModelPart getHead() {
      return this.head;
   }
}

/** As poses que o Horizon entrega, montadas como o modelo do Minecraft. */
public final class Montagem {
   private static ModelPart parte(float[] v, int i) {
      int k = i * 18;
      ModelPart p = new ModelPart(new PartPose(v[k + 9], v[k + 10], v[k + 11], v[k + 12], v[k + 13], v[k + 14], v[k + 15], v[k + 16], v[k + 17]));
      p.loadPose(new PartPose(v[k], v[k + 1], v[k + 2], v[k + 3], v[k + 4], v[k + 5], v[k + 6], v[k + 7], v[k + 8]));
      return p;
   }

   /** Doze partes, na ordem de `HumanoidPart`: a pose de agora e a de descanso. */
   public static PlayerModel monta(float[] v) {
      return new PlayerModel(parte(v, 0), parte(v, 1), parte(v, 2), parte(v, 3), parte(v, 4), parte(v, 5), parte(v, 6), parte(v, 7), parte(v, 8), parte(v, 9), parte(v, 10), parte(v, 11));
   }

   /** As doze poses, nove números cada. */
   public static float[] desmonta(PlayerModel m) {
      float[] o = new float[108];
      guarda(o, 0, m.head);
      guarda(o, 1, m.hat);
      guarda(o, 2, m.body);
      guarda(o, 3, m.jacket);
      guarda(o, 4, m.rightArm);
      guarda(o, 5, m.rightSleeve);
      guarda(o, 6, m.leftArm);
      guarda(o, 7, m.leftSleeve);
      guarda(o, 8, m.rightLeg);
      guarda(o, 9, m.rightPants);
      guarda(o, 10, m.leftLeg);
      guarda(o, 11, m.leftPants);
      return o;
   }

   private static void guarda(float[] o, int i, ModelPart p) {
      int k = i * 9;
      o[k] = p.x;
      o[k + 1] = p.y;
      o[k + 2] = p.z;
      o[k + 3] = p.xRot;
      o[k + 4] = p.yRot;
      o[k + 5] = p.zRot;
      o[k + 6] = p.xScale;
      o[k + 7] = p.yScale;
      o[k + 8] = p.zScale;
   }

   public static AvatarRenderState estado(int id, Pose pose, float[] f, boolean[] b) {
      AvatarRenderState s = new AvatarRenderState();
      s.id = id;
      s.pose = pose;
      s.isCrouching = pose == Pose.CROUCHING;
      s.isVisuallySwimming = pose == Pose.SWIMMING;
      s.ageInTicks = f[0];
      s.bodyRot = f[1];
      s.yRot = f[2];
      s.xRot = f[3];
      s.deathTime = f[4];
      s.walkAnimationPos = f[5];
      s.walkAnimationSpeed = f[6];
      s.scale = f[7];
      s.ageScale = f[8];
      s.isUpsideDown = b[0];
      s.isBaby = b[1];
      s.isInWater = b[2];
      s.hasRedOverlay = b[3];
      return s;
   }
}
