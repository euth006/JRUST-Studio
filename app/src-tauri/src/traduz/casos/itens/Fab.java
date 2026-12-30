package n;

import java.util.function.Function;
import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.creativetab.v1.CreativeModeTabEvents;
import net.fabricmc.fabric.api.networking.v1.ServerPlayConnectionEvents;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.item.CreativeModeTabs;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.Rarity;

public class Fab implements ModInitializer {
   public static final String ID = "n";
   public static final Item VARINHA = registra("varinha", Varinha::new, new Item.Properties().durability(64).rarity(Rarity.RARE).fireResistant());
   public static final Item RUBI = registra("rubi", Item::new, new Item.Properties().stacksTo(16));

   private static Item registra(String nome, Function<Item.Properties, Item> faz, Item.Properties props) {
      ResourceKey<Item> chave = ResourceKey.create(Registries.ITEM, Identifier.fromNamespaceAndPath(ID, nome));
      Item item = faz.apply(props.setId(chave));
      return Registry.register(BuiltInRegistries.ITEM, chave, item);
   }

   @Override
   public void onInitialize() {
      CreativeModeTabEvents.modifyOutputEvent(CreativeModeTabs.COMBAT).register(saida -> saida.accept(VARINHA));
      ServerPlayConnectionEvents.JOIN.register((handler, sender, server) -> {
         ServerPlayer jogador = handler.player;
         ItemStack mao = jogador.getItemInHand(InteractionHand.MAIN_HAND);
         if (mao.is(Items.STICK)) {
            mao.setCount(1);
            jogador.addItem(new ItemStack(RUBI));
         }
         jogador.sendSystemMessage(Component.literal("Oi, ").append(jogador.getName()));
      });
   }
}
