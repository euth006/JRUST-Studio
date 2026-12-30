package n;

import n.cliente.ChapeuLayer;
import n.cliente.ChapeuModel;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.rendering.v1.LivingEntityRenderLayerRegistrationCallback;
import net.fabricmc.fabric.api.client.rendering.v1.ModelLayerRegistry;
import net.minecraft.client.renderer.entity.player.AvatarRenderer;

public class Fab implements ClientModInitializer {
   public void onInitializeClient() {
      ModelLayerRegistry.registerModelLayer(ChapeuModel.LAYER, ChapeuModel::createBodyLayer);
      LivingEntityRenderLayerRegistrationCallback.EVENT.register((entityType, entityRenderer, registrationHelper, context) -> {
         if (entityRenderer instanceof AvatarRenderer<?> avatar) {
            registrationHelper.register(new ChapeuLayer(avatar, context.getModelSet()));
         }
      });
   }
}
