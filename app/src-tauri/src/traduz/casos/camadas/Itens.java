package n;

import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.Item;
import net.neoforged.neoforge.registries.DeferredItem;
import net.neoforged.neoforge.registries.DeferredRegister;

public class Itens {
   public static final DeferredRegister.Items FILA = DeferredRegister.createItems("n");
   public static final DeferredItem<Item> PEITORAL = FILA.registerItem("peitoral", Item::new, p -> p.stacksTo(1).equippable(EquipmentSlot.CHEST));
}
