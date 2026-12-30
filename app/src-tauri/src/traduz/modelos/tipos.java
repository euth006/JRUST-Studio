package net.minecraft.client.renderer.rendertype;

import net.minecraft.resources.Identifier;

/** Como desenhar: a imagem, se brilha no escuro e se tem o brilho de encantado. */
public class RenderType {
   public final Identifier imagem;
   public final boolean aceso;
   public final boolean encantado;

   public RenderType(Identifier imagem, boolean aceso, boolean encantado) {
      this.imagem = imagem;
      this.aceso = aceso;
      this.encantado = encantado;
   }
}

public class RenderTypes {
   public static RenderType armorCutoutNoCull(Identifier i) {
      return new RenderType(i, false, false);
   }

   public static RenderType armorCutoutNoCullGlint(Identifier i) {
      return new RenderType(i, false, true);
   }

   public static RenderType entitySolid(Identifier i) {
      return new RenderType(i, false, false);
   }

   public static RenderType entityCutout(Identifier i) {
      return new RenderType(i, false, false);
   }

   public static RenderType entityCutout(Identifier i, boolean contorno) {
      return new RenderType(i, false, false);
   }

   public static RenderType entityCutoutCull(Identifier i) {
      return new RenderType(i, false, false);
   }

   public static RenderType entityCutoutZOffset(Identifier i) {
      return new RenderType(i, false, false);
   }

   public static RenderType entityTranslucent(Identifier i) {
      return new RenderType(i, false, false);
   }

   public static RenderType entityTranslucent(Identifier i, boolean contorno) {
      return new RenderType(i, false, false);
   }

   public static RenderType entityTranslucentCull(Identifier i) {
      return new RenderType(i, false, false);
   }

   public static RenderType entityTranslucentEmissive(Identifier i) {
      return new RenderType(i, true, false);
   }

   public static RenderType eyes(Identifier i) {
      return new RenderType(i, true, false);
   }
}
