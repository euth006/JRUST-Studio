package n.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.LivingEntity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Constant;
import org.spongepowered.asm.mixin.injection.ModifyConstant;
import org.spongepowered.asm.mixin.injection.Redirect;

@Mixin({LivingEntity.class})
public abstract class OutrosMixin {
   @Unique
   private int n$conta;

   @ModifyConstant(
      method = {"jumpFromGround"},
      constant = {@Constant(floatValue = 0.2F)}
   )
   private float n$pulo(float x) {
      return x * 2.0F;
   }

   @Redirect(
      method = {"tick"},
      at = @At(value = "INVOKE", target = "Lnet/minecraft/world/entity/LivingEntity;aiStep()V")
   )
   private void n$passo(LivingEntity e) {
      this.n$conta++;
   }
}
