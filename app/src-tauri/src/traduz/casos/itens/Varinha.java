package n;

import java.util.function.Consumer;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.effect.MobEffects;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.component.TooltipDisplay;
import net.minecraft.world.item.context.UseOnContext;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Blocks;

public class Varinha extends Item {
   private static final int ESPERA = 40;
   private final float cura;

   public Varinha(Item.Properties props) {
      super(props);
      this.cura = 4.0F;
   }

   @Override
   public InteractionResult use(Level level, Player player, InteractionHand hand) {
      ItemStack stack = player.getItemInHand(hand);
      if (player.isShiftKeyDown()) {
         return super.use(level, player, hand);
      }
      if (player.getHealth() >= player.getMaxHealth()) {
         return InteractionResult.PASS;
      }
      level.playSound(player, player.getX(), player.getY(), player.getZ(), SoundEvents.AMETHYST_BLOCK_CHIME, SoundSource.PLAYERS, 1.0F, 1.5F);
      if (!level.isClientSide()) {
         player.heal(this.cura);
         player.addEffect(new MobEffectInstance(MobEffects.REGENERATION, 100, 1));
         player.getCooldowns().addCooldown(stack, ESPERA);
         stack.hurtAndBreak(1, player, hand);
         player.sendSystemMessage(Component.translatable("item.n.varinha.usou", player.getName()));
      }
      return InteractionResult.SUCCESS;
   }

   @Override
   public InteractionResult useOn(UseOnContext context) {
      Level level = context.getLevel();
      BlockPos pos = context.getClickedPos();
      if (!level.getBlockState(pos).is(Blocks.STONE)) {
         return InteractionResult.PASS;
      }
      if (context.getPlayer() instanceof ServerPlayer jogador) {
         level.setBlockAndUpdate(pos.above(), Blocks.TORCH.defaultBlockState());
         jogador.sendOverlayMessage(Component.literal("Luz em " + pos.getX() + ", " + (pos.getY() + 1)));
      }
      return InteractionResult.SUCCESS;
   }

   @Override
   public InteractionResult interactLivingEntity(ItemStack stack, Player player, LivingEntity target, InteractionHand hand) {
      if (hand == InteractionHand.OFF_HAND) {
         return InteractionResult.FAIL;
      }
      target.igniteForSeconds(2.5F);
      return InteractionResult.CONSUME;
   }

   @Override
   public void appendHoverText(ItemStack stack, Item.TooltipContext context, TooltipDisplay display, Consumer<Component> lines, TooltipFlag flag) {
      super.appendHoverText(stack, context, display, lines, flag);
      lines.accept(Component.translatable("item.n.varinha.dica"));
      lines.accept(Component.literal("x" + stack.getCount()));
   }
}
