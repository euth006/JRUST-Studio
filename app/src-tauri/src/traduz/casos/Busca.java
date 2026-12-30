package m;

import java.util.List;
import java.util.concurrent.CompletableFuture;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import net.minecraft.util.Util;

public final class Busca extends Screen {
   private final List<String> tudo = List.of("ana", "bia", "caio", "davi", "eva", "fabio", "gabi", "hugo");
   private Rolo rolo;
   private EditBox campo;
   private String nota = "nada";

   public Busca() {
      super(Component.literal("Busca"));
      CompletableFuture.<String>supplyAsync(() -> {
         if (this.tudo.size() > 7) {
            throw new IllegalStateException("cheio");
         }

         return "ok";
      }, Util.backgroundExecutor()).whenCompleteAsync((r, e) -> this.nota = r == null ? "falhou" : r, Minecraft.getInstance());
   }

   protected void init() {
      this.campo = new EditBox(this.font, 5, 2, 40, 12, Component.literal("campo"));
      this.campo.setMaxLength(9);
      this.campo.setHint(Component.literal("busca").withColor(-65536));
      this.campo.setResponder(t -> {
         this.rolo.mostra(this.tudo.stream().filter(x -> x.contains(t)).toList());
         this.rolo.setScrollAmount(0.0);
         if (t.isEmpty()) {
            this.setFocused(null);
         }
      });
      this.addRenderableWidget(this.campo);
      this.rolo = new Rolo(this.minecraft, this, this.width - 10, this.height - 25);
      this.addRenderableWidget(this.rolo);
      this.rolo.mostra(this.tudo);
   }

   void escolhe(String n) {
      this.nota = n;
   }

   public void extractRenderState(GuiGraphicsExtractor g, int mx, int my, float a) {
      super.extractRenderState(g, mx, my, a);
      g.text(this.font, this.nota + this.rolo.scrollAmount(), 60, 2, -1);
   }
}
