package net.minecraft.client.renderer.texture;

public class OverlayTexture {
   public static final int NO_OVERLAY = 655360;

   public static int u(float branco) {
      return (int)(branco * 15.0F);
   }

   public static int v(boolean ferido) {
      return ferido ? 3 : 10;
   }

   public static int pack(int u, int v) {
      return u | v << 16;
   }

   public static int pack(float branco, boolean ferido) {
      return pack(u(branco), v(ferido));
   }
}
