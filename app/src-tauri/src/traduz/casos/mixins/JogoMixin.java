package n.mixin;

import n.Diario;
import net.minecraft.client.Minecraft;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin({Minecraft.class})
public class JogoMixin {
   @Inject(
      method = {"tick()V"},
      at = {@At("HEAD")}
   )
   private void n$antes(CallbackInfo ci) {
      Diario.poe("antes " + (((Minecraft)(Object)this).level == null));
   }

   @Inject(
      method = {"tick"},
      at = {@At(value = "TAIL")}
   )
   private void n$depois(CallbackInfo ci) {
      Diario.poe("depois");
   }

   @Inject(
      method = {"tick"},
      at = {@At("HEAD")},
      cancellable = true
   )
   private void n$para(CallbackInfo ci) {
      ci.cancel();
   }

   @Inject(
      method = {"stop"},
      at = {@At("HEAD")}
   )
   private void n$fim(CallbackInfo ci) {
      Diario.poe("fim");
   }

   @Inject(
      method = {"getFps"},
      at = {@At("RETURN")},
      cancellable = true
   )
   private void n$fps(CallbackInfoReturnable<Integer> cir) {
      cir.setReturnValue(1);
   }
}
