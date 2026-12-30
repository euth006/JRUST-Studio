package m;

import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.ContainerObjectSelectionList;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.components.ContainerObjectSelectionList.Entry;
import net.minecraft.client.gui.components.events.GuiEventListener;
import net.minecraft.client.gui.narration.NarratableEntry;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;

final class Rolo extends ContainerObjectSelectionList<Rolo.Item> {
   private final Busca tela;

   Rolo(Minecraft m, Busca tela, int l, int a) {
      super(m, l, a, 20, 15);
      this.tela = tela;
      this.setX(5);
   }

   void mostra(List<String> v) {
      this.replaceEntries(v.stream().map(t -> new Rolo.Item(t)).toList());
      this.refreshScrollAmount();
   }

   public int getRowWidth() {
      return this.width - 10;
   }

   public int getRowLeft() {
      return this.getX();
   }

   protected int scrollBarX() {
      return this.getRight() - 6;
   }

   protected void extractListBackground(GuiGraphicsExtractor g) {
   }

   protected void extractListSeparators(GuiGraphicsExtractor g) {
   }

   protected void extractScrollbar(GuiGraphicsExtractor g, int mx, int my) {
      if (this.scrollable()) {
         g.fill(this.scrollBarX(), this.scrollBarY(), this.getRight(), this.scrollBarY() + this.scrollerHeight(), this.isOverScrollbar(mx, my) ? -1 : -2);
      }
   }

   final class Item extends Entry<Rolo.Item> {
      private final String nome;
      private final EditBox campo;

      Item(String nome) {
         this.nome = nome;
         this.campo = new EditBox(Rolo.this.minecraft.font, 0, 0, 30, 10, Component.literal(nome));
      }

      public void extractContent(GuiGraphicsExtractor g, int mx, int my, boolean sobre, float a) {
         g.pose().pushMatrix();
         g.pose().translate(this.getX() + 1.5F, this.getY());
         g.pose().scale(2.0F, 2.0F);
         g.text(Rolo.this.minecraft.font, this.nome, 0, 0, sobre ? -1 : -3);
         g.pose().popMatrix();
      }

      public boolean mouseClicked(MouseButtonEvent e, boolean duplo) {
         if (super.mouseClicked(e, duplo)) {
            return true;
         }

         Rolo.this.tela.escolhe(this.nome + e.button() + duplo);
         return true;
      }

      public List<? extends GuiEventListener> children() {
         return List.of(this.campo);
      }

      public List<? extends NarratableEntry> narratables() {
         return List.of(this.campo);
      }
   }
}
