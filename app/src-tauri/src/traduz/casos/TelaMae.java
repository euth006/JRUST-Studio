package m;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

abstract class TelaMae extends Screen {
   TelaMae(Component t) {
      super(t);
   }

   abstract void porCima(GuiGraphicsExtractor var1);

   public void extractBackground(GuiGraphicsExtractor g) {
      if (this.minecraft.level == null) {
         this.extractPanorama(g);
      }

      this.extractBlurredBackground(g);
      this.minecraft.gui.hud.extractDeferredSubtitles();
   }

   public void extractRenderState(GuiGraphicsExtractor g) {
      super.extractRenderState(g);
      this.porCima(g);
   }
}
