package n;

import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.player.PlayerModel;
import net.minecraft.client.renderer.entity.state.HumanoidRenderState;
import net.minecraft.util.Mth;

public final class Passo {
   public static void anda(HumanoidModel<?> m, HumanoidRenderState s) {
      m.rightLeg.xRot = Mth.cos(s.walkAnimationPos * 0.6662F) * 1.4F * s.walkAnimationSpeed;
      m.leftLeg.x = m.leftLeg.x + 0.25F;
      if (m instanceof PlayerModel) {
         m.leftLeg.yScale = 2.0F;
      }
   }
}
