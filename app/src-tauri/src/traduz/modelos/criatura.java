package net.minecraft.world.entity;

import java.util.HashMap;
import java.util.Map;

public final class EntityType {
   private static final Map<String, EntityType> TODOS = new HashMap<>();
   public final String nome;

   private EntityType(String nome) {
      this.nome = nome;
   }

   /** O tipo de um nome é sempre o mesmo objeto. */
   public static EntityType de(String nome) {
      EntityType t = TODOS.get(nome);
      if (t == null) {
         t = new EntityType(nome);
         TODOS.put(nome, t);
      }
      return t;
   }
}
