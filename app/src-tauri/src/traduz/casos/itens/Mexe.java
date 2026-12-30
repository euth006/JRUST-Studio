package n;

import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.Vec3;

public class Mexe {
   static int n;

   static Player pega(Player p) {
      n++;
      p.heal(2.0F);
      return p;
   }
   static Item.Properties cria() {
      n = 1;
      return new Item.Properties();
   }
   static int valor() {
      n = 2;
      return 16;
   }

   static int duas(Player p) {
      ItemStack a = p.getMainHandItem();
      ItemStack b = p.getMainHandItem();
      a.shrink(1);
      return b.getCount();
   }
   static String troca(Player p) {
      ItemStack a = p.getMainHandItem();
      ItemStack nova = new ItemStack(Items.DIAMOND, 5);
      p.setItemInHand(InteractionHand.MAIN_HAND, nova);
      a.shrink(1);
      nova.shrink(2);
      return a.getCount() + " " + p.getMainHandItem().getCount();
   }
   static double soma() {
      Vec3 p = new Vec3(1.0, 0.0, 0.0);
      return p.add(new Vec3(3.0, 0.0, 0.0)).x();
   }
   static int nivel(Player p) {
      n = 0;
      pega(p).level();
      return n;
   }
   static int emOrdem() {
      cria().stacksTo(valor());
      return n;
   }
   static FoodProperties comida() {
      FoodProperties.Builder b = new FoodProperties.Builder();
      b.nutrition(4);
      b.saturationModifier(0.5F);
      FoodProperties antes = b.build();
      b.nutrition(9);
      return antes;
   }
   static void gasta(Player p, InteractionHand h) {
      p.getItemInHand(h).hurtAndBreak(1, pega(p), h);
   }
   static void pontos(Player p, int quantos) {
      p.giveExperiencePoints(quantos);
   }

   static void tira(Player p) {
      p.giveExperiencePoints(-5);
   }
   static boolean copia(Level l, BlockPos p) {
      return l.setBlockAndUpdate(p.above(), l.getBlockState(p));
   }
   static SoundSource som() {
      return SoundSource.A__B;
   }

   static class Outro extends Item {
      Outro(Item.Properties p) {
         super(p);
      }
      @Override
      public InteractionResult use(Level l, Player p, InteractionHand h) {
         return super.use(l, pega(p), h);
      }
   }
   static class Sobra extends Item {
      Sobra(Item.Properties p) {
         super(p);
      }
      public InteractionResult use(Level l, ServerPlayer p, InteractionHand h) {
         return InteractionResult.FAIL;
      }
   }
}
