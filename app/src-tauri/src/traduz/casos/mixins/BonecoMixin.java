package n.mixin;

import n.Passo;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.player.PlayerModel;
import net.minecraft.client.renderer.entity.state.AvatarRenderState;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.Pose;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin({PlayerModel.class})
public abstract class BonecoMixin extends HumanoidModel<AvatarRenderState> {
   @Shadow
   @Final
   public ModelPart leftSleeve;
   @Unique
   private static final float n$FORCA = 0.5F;

   public BonecoMixin(ModelPart root) {
      super(root);
   }

   @Inject(
      method = {"setupAnim(Lnet/minecraft/client/renderer/entity/state/AvatarRenderState;)V"},
      at = {@At("TAIL")}
   )
   private void n$acena(AvatarRenderState state, CallbackInfo ci) {
      if (!state.isBaby) {
         float t = state.ageInTicks * 0.3F;
         this.rightArm.xRot = -Mth.PI + state.xRot * (float) (Math.PI / 180.0);
         this.rightArm.zRot = this.rightArm.zRot + Mth.sin(t) * n$FORCA;
         this.leftArm.xRot = Mth.lerp(0.25F, this.leftArm.xRot, Mth.cos(-t));
         this.leftSleeve.loadPose(this.leftArm.storePose());
         this.n$inclina(this.head, state.isCrouching ? 2.0F : 1.0F);
         Passo.anda((PlayerModel)(Object)this, state);
         if (state.hasPose(Pose.SWIMMING)) {
            this.body.resetPose();
         }
      }
   }

   @Unique
   private void n$inclina(ModelPart p, float quanto) {
      p.y += quanto;
      p.setRotation(p.xRot, Mth.clamp(p.yRot, -0.5F, 0.5F), this.body.zRot);
   }
}
