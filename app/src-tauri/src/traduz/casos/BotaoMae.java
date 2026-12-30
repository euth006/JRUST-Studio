package m;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractButton;
import net.minecraft.network.chat.Component;

abstract class BotaoMae extends AbstractButton {
   BotaoMae(int x, int y, Component t) {
      super(x, y, 60, 20, t);
   }

   abstract void pinta(GuiGraphicsExtractor var1, boolean var2);

   protected void extractContents(GuiGraphicsExtractor g) {
      this.pinta(g, this.isActive() && this.isHighlighted());
   }
}
