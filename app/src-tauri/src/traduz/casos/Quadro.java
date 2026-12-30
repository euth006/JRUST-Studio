package m;

import com.mojang.blaze3d.platform.NativeImage;
import java.io.IOException;
import java.util.HashMap;
import java.util.Map;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.input.InputWithModifiers;
import net.minecraft.client.renderer.texture.ExternalTextureProvider;
import net.minecraft.client.renderer.texture.TextureResources;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;

public final class Quadro extends TelaMae {
   private static final Map<Identifier, TextureResources> ABERTAS = new HashMap<>();
   private Quadro.Botao solto;

   public Quadro() {
      super(Component.literal("Quadro"));
   }

   protected void init() {
      this.addRenderableWidget(new Quadro.Botao(0, 0, "um"));
      this.addRenderableWidget(new Quadro.Botao(0, 30, "dois"));
      this.solto = new Quadro.Botao(0, 60, "solto");
   }

   void porCima(GuiGraphicsExtractor g) {
      desenha(this.solto, g);
   }

   static void desenha(AbstractWidget w, GuiGraphicsExtractor g) {
      w.extractRenderState(g);
   }

   public static int guarda(String nome, byte[] png) throws IOException {
      Identifier id = Identifier.fromNamespaceAndPath("m", nome);
      NativeImage imagem = NativeImage.read(png);

      try (imagem) {
         TextureResources nova = TextureResources.from2dImage(id::toString, imagem);
         Minecraft.getInstance().getTextureManager().registerProvider(id, new ExternalTextureProvider(nova));
         TextureResources velha = ABERTAS.put(id, nova);
         if (velha != null) {
            velha.close();
         }
      }

      return ABERTAS.size();
   }

   // o que o Vineflower escreve para um `try (dele)`
   public static int largura(byte[] png) throws IOException {
      NativeImage imagem = NativeImage.read(png);
      NativeImage var2 = imagem;

      int n;
      try {
         n = imagem.getWidth();
      } catch (Throwable var6) {
         if (var2 != null) {
            try {
               var2.close();
            } catch (Throwable var5) {
               var6.addSuppressed(var5);
            }
         }

         throw var6;
      }

      if (var2 != null) {
         var2.close();
      }

      return n;
   }

   static final class Botao extends BotaoMae {
      Botao(int x, int y, String t) {
         super(x, y, Component.literal(t));
      }

      public void onPress(InputWithModifiers i) {
      }

      void pinta(GuiGraphicsExtractor g, boolean aceso) {
         g.fill(this.getX(), this.getY(), this.getRight(), this.getBottom(), aceso ? 1 : 2);
      }
   }
}
