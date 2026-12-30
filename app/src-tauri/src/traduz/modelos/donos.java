package net.minecraft.client.renderer.entity;

import com.mojang.blaze3d.vertex.PoseStack;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.LinkedHashMap;
import net.minecraft.client.model.EntityModel;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.Model;
import net.minecraft.client.model.Montagem;
import net.minecraft.client.renderer.Pedido;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.entity.layers.RenderLayer;
import net.minecraft.client.renderer.entity.player.AvatarRenderer;
import net.minecraft.client.renderer.entity.state.EntityRenderState;
import net.minecraft.client.renderer.entity.state.LivingEntityRenderState;
import net.minecraft.client.renderer.texture.OverlayTexture;

public interface RenderLayerParent {
   EntityModel getModel();
}

public class EntityRenderer {
}

public class LivingEntityRenderer extends EntityRenderer implements RenderLayerParent {
   /** Só existe enquanto as camadas desenham. */
   public EntityModel modelo;
   public final List<RenderLayer> camadas = new ArrayList<>();

   /** Os donos já existem, e o Horizon ainda não disse como é o corpo de nenhum. */
   public static boolean montando;

   public EntityModel getModel() {
      if (montando) {
         throw new IllegalStateException("o Horizon só entrega o modelo na hora de desenhar");
      }
      return this.modelo;
   }

   public final boolean addLayer(RenderLayer camada) {
      return this.camadas.add(camada);
   }

   public static int getOverlayCoords(LivingEntityRenderState estado, float branco) {
      return OverlayTexture.pack(OverlayTexture.u(branco), OverlayTexture.v(estado.hasRedOverlay));
   }
}

/** Quem desenha cada criatura: pelo tipo dela, ou `wide` e `slim` para os jogadores. */
public final class Donos {
   public static final Map<String, LivingEntityRenderer> TODOS = new LinkedHashMap<>();

   public static void comeca(List<String> tipos) {
      TODOS.clear();
      LivingEntityRenderer.montando = true;
      TODOS.put("wide", new AvatarRenderer());
      TODOS.put("slim", new AvatarRenderer());
      for (String t : tipos) {
         TODOS.put(t, new LivingEntityRenderer());
      }
   }

   /** Quem recebeu alguma camada. */
   public static List<String> enfeitados() {
      List<String> l = new ArrayList<>();
      for (Map.Entry<String, LivingEntityRenderer> e : TODOS.entrySet()) {
         if (!e.getValue().camadas.isEmpty()) {
            l.add(e.getKey());
         }
      }
      return l;
   }

   public static int quantas(String dono) {
      LivingEntityRenderer d = TODOS.get(dono);
      return d == null ? 0 : d.camadas.size();
   }

   /** O corpo que as camadas de `dono` vão ver. `partes` vazio é um corpo que o Horizon não entrega. */
   public static void olha(String dono, boolean jogador, float[] partes) {
      HumanoidModel m = null;
      if (partes.length > 0) {
         m = Montagem.corpo(partes, jogador);
      }
      Montagem.atual = m;
      Montagem.dele = null;
      LivingEntityRenderer.montando = false;
      LivingEntityRenderer d = TODOS.get(dono);
      if (d != null) {
         d.modelo = m;
      }
   }

   /** O que a camada `i` pede para desenhar. */
   public static List<Pedido> pede(String dono, int i, LivingEntityRenderState estado, int luz) {
      List<Pedido> l = new ArrayList<>();
      Montagem.dele = estado;
      TODOS.get(dono).camadas.get(i).gancho$jrust$desenha(new PoseStack(), new SubmitNodeCollector(l), luz, estado, estado.yRot, estado.xRot);
      return l;
   }

   /** O jogo junta os pedidos de todas as camadas, e só depois desenha, nesta ordem. */
   public static List<Pedido> ordena(List<Pedido> todos) {
      List<Pedido> l = new ArrayList<>(todos);
      l.sort((a, b) -> Integer.compare(a.ordem, b.ordem));
      return l;
   }

   /** O jogo só anima o modelo na hora de desenhar. */
   public static void anima(Pedido p) {
      Model m = p.modelo;
      EntityRenderState e = p.estado;
      if (m != null && e != null) {
         m.gancho$jrust$anima(e);
      }
   }
}
