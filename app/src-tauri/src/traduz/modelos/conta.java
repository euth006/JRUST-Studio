package net.minecraft.util;

public class Mth {
   public static final float PI = (float)Math.PI;
   public static final float HALF_PI = (float)(Math.PI / 2);
   public static final float TWO_PI = (float)(Math.PI * 2);
   public static final float DEG_TO_RAD = (float)(Math.PI / 180.0);
   public static final float RAD_TO_DEG = 180.0F / (float)Math.PI;
   public static final float EPSILON = 1.0E-5F;

   /* O jogo guarda 65536 senos numa tabela e usa o mais perto. */
   private static float seno(long i) {
      return (float)Math.sin((double)(i & 65535L) / 10430.378350470453);
   }

   public static float sin(double x) {
      return x >= 0.0 ? seno((long)(x * 10430.378350470453 + 0.5)) : -seno((long)(-x * 10430.378350470453 + 0.5));
   }

   public static float cos(double x) {
      double y = x >= 0.0 ? x : -x;
      return seno((long)(y * 10430.378350470453 + 16384.0 + 0.5));
   }

   public static float sqrt(float x) {
      return (float)Math.sqrt((double)x);
   }

   public static int floor(float x) {
      return (int)Math.floor((double)x);
   }

   public static int floor(double x) {
      return (int)Math.floor(x);
   }

   public static float abs(float x) {
      return Math.abs(x);
   }

   public static int abs(int x) {
      return Math.abs(x);
   }

   public static int clamp(int x, int a, int b) {
      return Math.min(Math.max(x, a), b);
   }

   public static float clamp(float x, float a, float b) {
      return x < a ? a : Math.min(x, b);
   }

   public static double clamp(double x, double a, double b) {
      return x < a ? a : Math.min(x, b);
   }

   public static float square(float x) {
      return x * x;
   }

   public static float lerp(float t, float a, float b) {
      return a + t * (b - a);
   }

   public static double lerp(double t, double a, double b) {
      return a + t * (b - a);
   }

   public static float wrapDegrees(float x) {
      float r = x % 360.0F;
      if (r >= 180.0F) {
         r -= 360.0F;
      }

      if (r < -180.0F) {
         r += 360.0F;
      }

      return r;
   }

   public static float rotLerp(float t, float a, float b) {
      return a + t * wrapDegrees(b - a);
   }

   public static float triangleWave(float x, float n) {
      return (Math.abs(x % n - n * 0.5F) - n * 0.25F) / (n * 0.25F);
   }
}
