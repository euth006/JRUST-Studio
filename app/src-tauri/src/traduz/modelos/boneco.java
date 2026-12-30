package net.minecraft.client.model;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.Map;
import net.minecraft.client.model.EntityModel;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.PartPose;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.CubeListBuilder;
import net.minecraft.client.model.geom.builders.MeshDefinition;
import net.minecraft.client.model.geom.builders.PartDefinition;
import net.minecraft.client.model.player.PlayerModel;
import net.minecraft.client.renderer.entity.state.AvatarRenderState;
import net.minecraft.client.renderer.entity.state.EntityRenderState;
import net.minecraft.client.renderer.entity.state.HumanoidRenderState;
import net.minecraft.client.renderer.entity.state.LivingEntityRenderState;
import net.minecraft.world.entity.HumanoidArm;
import net.minecraft.world.entity.Pose;

public class HumanoidModel extends EntityModel {
   public final ModelPart head;
   public final ModelPart hat;
   public final ModelPart body;
   public final ModelPart rightArm;
   public final ModelPart leftArm;
   public final ModelPart rightLeg;
   public final ModelPart leftLeg;

   public HumanoidModel(ModelPart root) {
      super(root);
      this.head = root.getChild("head");
      this.hat = this.head.getChild("hat");
      this.body = root.getChild("body");
      this.rightArm = root.getChild("right_arm");
      this.leftArm = root.getChild("left_arm");
      this.rightLeg = root.getChild("right_leg");
      this.leftLeg = root.getChild("left_leg");
   }

   public static MeshDefinition createMesh(CubeDeformation g, float y) {
      MeshDefinition m = new MeshDefinition();
      PartDefinition r = m.getRoot();
      PartDefinition head = r.addOrReplaceChild("head", CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, g), PartPose.offset(0.0F, 0.0F + y, 0.0F));
      head.addOrReplaceChild("hat", CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, g.extend(0.5F)), PartPose.ZERO);
      r.addOrReplaceChild("body", CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, g), PartPose.offset(0.0F, 0.0F + y, 0.0F));
      r.addOrReplaceChild("right_arm", CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, g), PartPose.offset(-5.0F, 2.0F + y, 0.0F));
      r.addOrReplaceChild("left_arm", CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, g), PartPose.offset(5.0F, 2.0F + y, 0.0F));
      r.addOrReplaceChild("right_leg", CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, g), PartPose.offset(-1.9F, 12.0F + y, 0.0F));
      r.addOrReplaceChild("left_leg", CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, g), PartPose.offset(1.9F, 12.0F + y, 0.0F));
      return m;
   }

   /** O Horizon já animou o corpo: aqui as partes acompanham as dele. */
   public void setupAnim(EntityRenderState estado) {
      super.setupAnim(estado);
      if (Montagem.dele != estado) {
         throw new UnsupportedOperationException("HumanoidModel.setupAnim com um estado que não é o da criatura desenhada");
      }
      Montagem.imita(this);
   }

   public void translateToHand(HumanoidRenderState estado, HumanoidArm arm, com.mojang.blaze3d.vertex.PoseStack pilha) {
      this.root.translateAndRotate(pilha);
      this.getArm(arm).translateAndRotate(pilha);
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
   /** O corpo que o Horizon está desenhando, enquanto as camadas dele rodam. */
   public static HumanoidModel atual;
   /** O estado que as camadas dele receberam. */
   public static EntityRenderState dele;

   private static ModelPart parte(float[] v, int i, Map<String, ModelPart> filhas) {
      int k = i * 18;
      ModelPart p = new ModelPart(new ArrayList<>(), filhas);
      p.setInitialPose(new PartPose(v[k + 9], v[k + 10], v[k + 11], v[k + 12], v[k + 13], v[k + 14], v[k + 15], v[k + 16], v[k + 17]));
      p.loadPose(new PartPose(v[k], v[k + 1], v[k + 2], v[k + 3], v[k + 4], v[k + 5], v[k + 6], v[k + 7], v[k + 8]));
      return p;
   }

   private static ModelPart com(float[] v, int i, String nome) {
      Map<String, ModelPart> f = new HashMap<>();
      f.put(nome, parte(v, i + 1, new HashMap<>()));
      return parte(v, i, f);
   }

   /** Doze partes, na ordem de `HumanoidPart`: a pose de agora e a de descanso. */
   public static PlayerModel monta(float[] v) {
      Map<String, ModelPart> f = new HashMap<>();
      f.put("head", com(v, 0, "hat"));
      f.put("body", com(v, 2, "jacket"));
      f.put("right_arm", com(v, 4, "right_sleeve"));
      f.put("left_arm", com(v, 6, "left_sleeve"));
      f.put("right_leg", com(v, 8, "right_pants"));
      f.put("left_leg", com(v, 10, "left_pants"));
      return new PlayerModel(new ModelPart(new ArrayList<>(), f), false);
   }

   /** O mesmo para as camadas. Só o jogador tem um `PlayerModel`. */
   public static HumanoidModel corpo(float[] v, boolean jogador) {
      PlayerModel m = monta(v);
      return jogador ? m : new HumanoidModel(m.root());
   }

   public static void imita(HumanoidModel m) {
      HumanoidModel a = atual;
      if (a != null) {
         segue(m.head, a.head);
         segue(m.body, a.body);
         segue(m.rightArm, a.rightArm);
         segue(m.leftArm, a.leftArm);
         segue(m.rightLeg, a.rightLeg);
         segue(m.leftLeg, a.leftLeg);
      }
   }

   private static void segue(ModelPart p, ModelPart a) {
      PartPose i = a.getInitialPose();
      p.x = p.x + (a.x - i.x());
      p.y = p.y + (a.y - i.y());
      p.z = p.z + (a.z - i.z());
      p.setRotation(a.xRot, a.yRot, a.zRot);
      p.xScale = p.xScale * a.xScale;
      p.yScale = p.yScale * a.yScale;
      p.zScale = p.zScale * a.zScale;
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
      emGente(s, pose);
      preenche(s, pose, f, b);
      return s;
   }

   public static void emGente(HumanoidRenderState s, Pose pose) {
      s.isCrouching = pose == Pose.CROUCHING;
      s.isVisuallySwimming = pose == Pose.SWIMMING;
   }

   public static void preenche(LivingEntityRenderState s, Pose pose, float[] f, boolean[] b) {
      s.pose = pose;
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
   }
}
