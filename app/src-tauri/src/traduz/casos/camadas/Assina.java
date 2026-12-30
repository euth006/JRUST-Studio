package n.cliente;

import net.minecraft.client.renderer.entity.player.AvatarRenderer;
import net.minecraft.world.entity.player.PlayerModelType;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@EventBusSubscriber(modid = "n", value = Dist.CLIENT)
public class Assina {
   @SubscribeEvent
   static void moldes(EntityRenderersEvent.RegisterLayerDefinitions event) {
      event.registerLayerDefinition(ChapeuModel.LAYER, ChapeuModel::createBodyLayer);
   }

   @SubscribeEvent
   static void camadas(EntityRenderersEvent.AddLayers event) {
      AvatarRenderer<?> jogador = event.getPlayerRenderer(PlayerModelType.SLIM);
      if (jogador != null) {
         jogador.addLayer(new ChapeuLayer(jogador, event.getEntityModels()));
      }
   }

   static void solto(EntityRenderersEvent.AddLayers event) {
      throw new IllegalStateException("sem a anotação, o jogo não chama");
   }
}
