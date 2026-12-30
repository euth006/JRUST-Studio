package net.minecraft.client.renderer;

import net.minecraft.client.renderer.texture.UvMapping;
import com.mojang.blaze3d.vertex.PoseStack;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.model.Model;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.renderer.entity.state.EntityRenderState;
import net.minecraft.client.renderer.rendertype.RenderType;
import net.minecraft.resources.Identifier;

/** Um desenho pedido. O jogo anima o modelo e desenha depois que a camada volta. */
public class Pedido {
   public Model modelo;
   public EntityRenderState estado;
   public ModelPart parte;
   public List<float[]> passos;
   public RenderType tipo;
   public int luz;
   public int ferido;
   public int cor;
   public int ordem;
}

public class OrderedSubmitNodeCollector {
   protected final List<Pedido> pedidos;
   private final int vez;

   public OrderedSubmitNodeCollector(List<Pedido> pedidos, int vez) {
      this.pedidos = pedidos;
      this.vez = vez;
   }

   public void submitModel(Model modelo, EntityRenderState estado, PoseStack pilha, RenderType tipo, int luz, int ferido, int cor, UvMapping imagem, int contorno) {
      this.poe(modelo, estado, modelo.root(), pilha, tipo, luz, ferido, cor);
   }

   public void submitModel(Model modelo, EntityRenderState estado, PoseStack pilha, RenderType tipo, int luz, int ferido, int contorno) {
      this.poe(modelo, estado, modelo.root(), pilha, tipo, luz, ferido, -1);
   }

   public void submitModel(Model modelo, EntityRenderState estado, PoseStack pilha, Identifier imagem, int luz, int ferido, int contorno) {
      this.poe(modelo, estado, modelo.root(), pilha, modelo.renderType(imagem), luz, ferido, -1);
   }

   public void submitModelPart(ModelPart parte, PoseStack pilha, RenderType tipo, int luz, int ferido, UvMapping imagem) {
      this.poe(null, null, parte, pilha, tipo, luz, ferido, -1);
   }

   public void submitModelPart(ModelPart parte, PoseStack pilha, RenderType tipo, int luz, int ferido, UvMapping imagem, int cor) {
      this.poe(null, null, parte, pilha, tipo, luz, ferido, cor);
   }

   private void poe(Model modelo, EntityRenderState estado, ModelPart parte, PoseStack pilha, RenderType tipo, int luz, int ferido, int cor) {
      Pedido p = new Pedido();
      p.modelo = modelo;
      p.estado = estado;
      p.parte = parte;
      p.passos = pilha.passos();
      p.tipo = tipo;
      p.luz = luz;
      p.ferido = ferido;
      p.cor = cor;
      p.ordem = this.vez;
      this.pedidos.add(p);
   }
}

public class SubmitNodeCollector extends OrderedSubmitNodeCollector {
   public SubmitNodeCollector(List<Pedido> pedidos) {
      super(pedidos, 0);
   }

   public OrderedSubmitNodeCollector order(int vez) {
      return new OrderedSubmitNodeCollector(this.pedidos, vez);
   }
}
