package m;

import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractButton;
import net.minecraft.client.gui.components.ContainerObjectSelectionList;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.components.Tooltip;
import net.minecraft.client.gui.components.events.GuiEventListener;
import net.minecraft.client.gui.narration.NarratableEntry;
import net.minecraft.client.gui.narration.NarratedElementType;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.InputWithModifiers;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;

public final class Fala extends Screen {
   public Fala() {
      super(Component.literal("Tela"));
   }

   public Component getNarrationMessage() {
      return CommonComponents.joinForNarration(new Component[]{this.title, Component.literal("aviso")});
   }

   protected void init() {
      Fala.Botao a = new Fala.Botao("A");
      a.setTooltip(Tooltip.create(Component.literal("dica")));
      this.addRenderableWidget(a);
      this.addRenderableWidget(new EditBox(this.font, 60, 0, 50, 12, Component.literal("campo")));
      Fala.Lista l = new Fala.Lista(this.minecraft);
      l.poe();
      this.addRenderableWidget(l);
   }

   static final class Botao extends AbstractButton {
      Botao(String t) {
         super(0, 0, 40, 20, Component.literal(t));
      }

      public void onPress(InputWithModifiers i) {
      }

      protected void extractContents(GuiGraphicsExtractor g) {
      }

      protected void updateWidgetNarration(NarrationElementOutput o) {
         this.defaultButtonNarrationText(o);
         if (this.getMessage().getString().equals("y")) {
            o.add(NarratedElementType.HINT, "do mod");
         }
      }
   }

   static final class Lista extends ContainerObjectSelectionList<Fala.Linha> {
      Lista(Minecraft m) {
         super(m, 120, 60, 30, 20);
      }

      void poe() {
         this.replaceEntries(List.of(new Fala.Linha("x"), new Fala.Linha("z")));
      }
   }

   static final class Linha extends ContainerObjectSelectionList.Entry<Fala.Linha> {
      private final Fala.Botao um;
      private final Fala.Botao dois = new Fala.Botao("y");

      Linha(String t) {
         this.um = new Fala.Botao(t);
      }

      public void extractContent(GuiGraphicsExtractor g, boolean sobre) {
      }

      public List<? extends GuiEventListener> children() {
         return List.of(this.um, this.dois);
      }

      public List<? extends NarratableEntry> narratables() {
         return List.of(this.um, this.dois);
      }
   }
}
