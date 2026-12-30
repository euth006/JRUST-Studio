package n;

import n.cliente.ArmaduraLayer;
import n.cliente.ArmaduraModel;
import n.cliente.ChapeuLayer;
import n.cliente.ChapeuModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.player.AbstractClientPlayer;
import net.minecraft.client.renderer.entity.LivingEntityRenderer;
import net.minecraft.client.renderer.entity.player.AvatarRenderer;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.EntityTypes;
import net.minecraft.world.entity.player.PlayerModelType;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.common.Mod;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@Mod("n")
public class Meu {
   private static final ModelLayerLocation ARMADURA = new ModelLayerLocation(Identifier.fromNamespaceAndPath("n", "armadura"), "main");

   public Meu(IEventBus bus) {
      Itens.FILA.register(bus);
      bus.addListener(Meu::modelos);
      bus.addListener(this::camadas);
   }

   private static void modelos(EntityRenderersEvent.RegisterLayerDefinitions event) {
      event.registerLayerDefinition(ChapeuModel.LAYER, ChapeuModel::createBodyLayer);
      event.registerLayerDefinition(ARMADURA, ArmaduraModel::cria);
   }

   private void camadas(EntityRenderersEvent.AddLayers event) {
      for (PlayerModelType tipo : event.getSkins()) {
         AvatarRenderer<AbstractClientPlayer> jogador = event.getPlayerRenderer(tipo);
         if (jogador != null) {
            jogador.addLayer(new ChapeuLayer(jogador, event.getEntityModels()));
            jogador.addLayer(new ArmaduraLayer<>(jogador, new ArmaduraModel<>(event.getContext().bakeLayer(ARMADURA))));
         }
      }

      if (event.getRenderer(EntityTypes.ZOMBIE) instanceof LivingEntityRenderer zumbi) {
         zumbi.addLayer(new ArmaduraLayer(zumbi, new ArmaduraModel(event.getContext().bakeLayer(ARMADURA))));
      }
   }
}
