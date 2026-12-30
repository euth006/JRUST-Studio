package n.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.Hud;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin({Hud.class})
public abstract class HudMixin {
   @Shadow
   @Final
   private Minecraft minecraft;

   @Inject(
      method = {"extractRenderState"},
      at = {@At("TAIL")}
   )
   private void n$marca(GuiGraphicsExtractor g, CallbackInfo ci) {
      g.fill(1, 2, g.guiWidth() - 3, 4, -65536);
   }
}
