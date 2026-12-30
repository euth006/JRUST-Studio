package net.minecraft.client.model.geom.builders;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.LinkedHashMap;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.PartPose;

public class CubeDeformation {
   public static final CubeDeformation NONE = new CubeDeformation(0.0F, 0.0F, 0.0F);
   public final float growX;
   public final float growY;
   public final float growZ;

   public CubeDeformation(float x, float y, float z) {
      this.growX = x;
      this.growY = y;
      this.growZ = z;
   }

   public CubeDeformation(float g) {
      this(g, g, g);
   }

   public CubeDeformation extend(float g) {
      return new CubeDeformation(this.growX + g, this.growY + g, this.growZ + g);
   }

   public CubeDeformation extend(float x, float y, float z) {
      return new CubeDeformation(this.growX + x, this.growY + y, this.growZ + z);
   }
}

class CubeListBuilder {
   /** Lugar, tamanho, folga, espelho, e canto e escala da imagem. */
   public final List<float[]> caixas = new ArrayList<>();
   private int u;
   private int v;
   private boolean espelho;

   public static CubeListBuilder create() {
      return new CubeListBuilder();
   }

   public CubeListBuilder texOffs(int u, int v) {
      this.u = u;
      this.v = v;
      return this;
   }

   public CubeListBuilder mirror() {
      return this.mirror(true);
   }

   public CubeListBuilder mirror(boolean espelho) {
      this.espelho = espelho;
      return this;
   }

   private CubeListBuilder caixa(float x, float y, float z, float l, float a, float p, CubeDeformation g, boolean espelho, float eu, float ev) {
      this.caixas.add(new float[]{x, y, z, l, a, p, g.growX, g.growY, g.growZ, espelho ? 1.0F : 0.0F, this.u, this.v, eu, ev});
      return this;
   }

   public CubeListBuilder addBox(String nome, float x, float y, float z, int l, int a, int p, CubeDeformation g, int u, int v) {
      this.texOffs(u, v);
      return this.caixa(x, y, z, l, a, p, g, this.espelho, 1.0F, 1.0F);
   }

   public CubeListBuilder addBox(String nome, float x, float y, float z, int l, int a, int p, int u, int v) {
      this.texOffs(u, v);
      return this.caixa(x, y, z, l, a, p, CubeDeformation.NONE, this.espelho, 1.0F, 1.0F);
   }

   public CubeListBuilder addBox(float x, float y, float z, float l, float a, float p) {
      return this.caixa(x, y, z, l, a, p, CubeDeformation.NONE, this.espelho, 1.0F, 1.0F);
   }

   public CubeListBuilder addBox(String nome, float x, float y, float z, float l, float a, float p) {
      return this.caixa(x, y, z, l, a, p, CubeDeformation.NONE, this.espelho, 1.0F, 1.0F);
   }

   public CubeListBuilder addBox(String nome, float x, float y, float z, float l, float a, float p, CubeDeformation g) {
      return this.caixa(x, y, z, l, a, p, g, this.espelho, 1.0F, 1.0F);
   }

   public CubeListBuilder addBox(float x, float y, float z, float l, float a, float p, boolean espelho) {
      return this.caixa(x, y, z, l, a, p, CubeDeformation.NONE, espelho, 1.0F, 1.0F);
   }

   public CubeListBuilder addBox(float x, float y, float z, float l, float a, float p, CubeDeformation g, float eu, float ev) {
      return this.caixa(x, y, z, l, a, p, g, this.espelho, eu, ev);
   }

   public CubeListBuilder addBox(float x, float y, float z, float l, float a, float p, CubeDeformation g) {
      return this.caixa(x, y, z, l, a, p, g, this.espelho, 1.0F, 1.0F);
   }
}

class PartDefinition {
   private final List<float[]> caixas;
   private final PartPose pose;
   private final Map<String, PartDefinition> filhas = new LinkedHashMap<>();

   PartDefinition(List<float[]> caixas, PartPose pose) {
      this.caixas = caixas;
      this.pose = pose;
   }

   public PartDefinition addOrReplaceChild(String nome, CubeListBuilder caixas, PartPose pose) {
      return this.addOrReplaceChild(nome, new PartDefinition(new ArrayList<>(caixas.caixas), pose));
   }

   public PartDefinition addOrReplaceChild(String nome, PartDefinition nova) {
      PartDefinition velha = this.filhas.put(nome, nova);
      if (velha != null) {
         nova.filhas.putAll(velha.filhas);
      }
      return nova;
   }

   public PartDefinition clearRecursively() {
      for (String nome : new ArrayList<>(this.filhas.keySet())) {
         this.clearChild(nome).clearRecursively();
      }
      return this;
   }

   public PartDefinition clearChild(String nome) {
      if (this.filhas.get(nome) == null) {
         throw new IllegalArgumentException("No child with name: " + nome);
      }
      return this.addOrReplaceChild(nome, CubeListBuilder.create(), this.filhas.get(nome).pose);
   }

   public PartDefinition getChild(String nome) {
      return this.filhas.get(nome);
   }

   public ModelPart bake(int largura, int altura) {
      Map<String, ModelPart> f = new LinkedHashMap<>();
      for (Map.Entry<String, PartDefinition> e : this.filhas.entrySet()) {
         f.put(e.getKey(), e.getValue().bake(largura, altura));
      }
      ModelPart p = new ModelPart(this.caixas, f);
      p.largura = largura;
      p.altura = altura;
      p.setInitialPose(this.pose);
      p.loadPose(this.pose);
      return p;
   }
}

class MeshDefinition {
   private final PartDefinition root = new PartDefinition(new ArrayList<>(), PartPose.ZERO);

   public PartDefinition getRoot() {
      return this.root;
   }
}

class LayerDefinition {
   private final MeshDefinition mesh;
   private final int largura;
   private final int altura;

   private LayerDefinition(MeshDefinition mesh, int largura, int altura) {
      this.mesh = mesh;
      this.largura = largura;
      this.altura = altura;
   }

   public static LayerDefinition create(MeshDefinition mesh, int largura, int altura) {
      return new LayerDefinition(mesh, largura, altura);
   }

   public ModelPart bakeRoot() {
      return this.mesh.getRoot().bake(this.largura, this.altura);
   }
}
