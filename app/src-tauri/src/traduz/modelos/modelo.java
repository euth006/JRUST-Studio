package net.minecraft.client.model;

import java.util.List;
import java.util.function.Function;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.renderer.entity.state.EntityRenderState;
import net.minecraft.client.renderer.rendertype.RenderType;
import net.minecraft.client.renderer.rendertype.RenderTypes;
import net.minecraft.resources.Identifier;

/** O estado no Java é um tipo à parte em cada modelo; aqui é sempre `EntityRenderState`, e o JRUST escreve a ponte. */
public abstract class Model {
   protected final ModelPart root;
   private final Function<Identifier, RenderType> tipoDele;

   public Model(ModelPart root, Function<Identifier, RenderType> tipo) {
      this.root = root;
      this.tipoDele = tipo;
   }

   public final RenderType renderType(Identifier imagem) {
      return this.tipoDele.apply(imagem);
   }

   public final ModelPart root() {
      return this.root;
   }

   public final List<ModelPart> allParts() {
      return this.root.getAllParts();
   }

   public final void resetPose() {
      for (ModelPart p : this.root.getAllParts()) {
         p.resetPose();
      }
   }

   public void setupAnim(EntityRenderState estado) {
      this.resetPose();
   }

   public void gancho$jrust$anima(EntityRenderState estado) {
      this.setupAnim(estado);
   }
}

public abstract class EntityModel extends Model {
   public static final float MODEL_Y_OFFSET = -1.501F;

   protected EntityModel(ModelPart root) {
      super(root, RenderTypes::entityCutout);
   }

   protected EntityModel(ModelPart root, Function<Identifier, RenderType> tipo) {
      super(root, tipo);
   }
}
