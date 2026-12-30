package m;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.ContainerObjectSelectionList;

abstract class ListaMae<E extends ListaMae.Linha<E>> extends ContainerObjectSelectionList<E> {
   ListaMae(Minecraft m, int l, int a, int y) {
      super(m, l, a, y, 15);
   }

   abstract void barra(GuiGraphicsExtractor var1, int var2, int var3);

   protected void extractScrollbar(GuiGraphicsExtractor g) {
      this.barra(g, g.mouseX(), g.mouseY());
   }

   abstract static class Linha<E extends ListaMae.Linha<E>> extends ContainerObjectSelectionList.Entry<E> {
      static int marcadas;

      static void marca(boolean sobre) {
         if (sobre) {
            marcadas++;
         }
      }

      abstract void conteudo(GuiGraphicsExtractor var1, int var2, int var3, boolean var4);

      public void extractContent(GuiGraphicsExtractor g, boolean sobre) {
         this.conteudo(g, g.mouseX(), g.mouseY(), sobre);
      }
   }
}
