package n;

import net.minecraft.network.chat.Component;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.CreativeModeTabs;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.Rarity;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.common.Mod;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.BuildCreativeModeTabContentsEvent;
import net.neoforged.neoforge.event.entity.player.PlayerEvent;
import net.neoforged.neoforge.registries.DeferredItem;
import net.neoforged.neoforge.registries.DeferredRegister;

@Mod("n")
public class Meu {
   public static final DeferredRegister.Items ITENS = DeferredRegister.createItems("n");
   public static final DeferredItem<Varinha> VARINHA = ITENS.registerItem("varinha", Varinha::new, p -> p.durability(64).rarity(Rarity.RARE).fireResistant());
   public static final DeferredItem<Item> RUBI = ITENS.registerSimpleItem("rubi", () -> new Item.Properties().stacksTo(16));
   public static final DeferredItem<Item> BOLO = ITENS.registerItem(
      "bolo", Item::new, p -> p.food(new FoodProperties.Builder().nutrition(4).saturationModifier(0.3F).alwaysEdible().build())
   );

   public Meu(IEventBus bus) {
      ITENS.register(bus);
      bus.addListener(this::abas);
      NeoForge.EVENT_BUS.addListener(this::entrou);
   }

   private void abas(BuildCreativeModeTabContentsEvent event) {
      if (event.getTabKey() == CreativeModeTabs.INGREDIENTS) {
         event.accept(RUBI);
         event.accept(new ItemStack(BOLO.get()));
      }
   }

   private void entrou(PlayerEvent.PlayerLoggedInEvent event) {
      Player player = event.getEntity();
      ItemStack mao = player.getMainHandItem();
      if (mao.is(Items.STICK) && mao.getCount() > 2) {
         mao.shrink(1);
         player.addItem(new ItemStack(RUBI.get(), 3));
      } else if (mao.isEmpty()) {
         player.setItemInHand(InteractionHand.MAIN_HAND, VARINHA.toStack());
      }
      player.sendSystemMessage(Component.literal("Oi, ").append(player.getName()));
   }
}
