package n.mixin;

import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.renderer.entity.state.HumanoidRenderState;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin({HumanoidModel.class})
public class TodosMixin<T extends HumanoidRenderState> {
   @Shadow
   @Final
   public ModelPart hat;

   @Inject(
      method = {"setupAnim"},
      at = {@At("RETURN")}
   )
   private void n$chapeu(T state, CallbackInfo ci) {
      HumanoidModel<T> eu = (HumanoidModel<T>)(Object)this;
      this.hat.z = eu.head.y + state.yRot;
   }
}
