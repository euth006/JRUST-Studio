package com.google.gson;

import com.google.gson.internal.LazilyParsedNumber;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import jrust.JsonLido;

public abstract class JsonElement {
   public abstract JsonElement deepCopy();

   abstract void escreve(StringBuilder s);

   abstract String tipo();

   public boolean isJsonArray() {
      return this instanceof JsonArray;
   }

   public boolean isJsonObject() {
      return this instanceof JsonObject;
   }

   public boolean isJsonPrimitive() {
      return this instanceof JsonPrimitive;
   }

   public boolean isJsonNull() {
      return this instanceof JsonNull;
   }

   public JsonObject getAsJsonObject() {
      if (this instanceof JsonObject o) {
         return o;
      }
      throw new IllegalStateException("Not a JSON Object: " + this.toString());
   }

   public JsonArray getAsJsonArray() {
      if (this instanceof JsonArray a) {
         return a;
      }
      throw new IllegalStateException("Not a JSON Array: " + this.toString());
   }

   public JsonPrimitive getAsJsonPrimitive() {
      if (this instanceof JsonPrimitive p) {
         return p;
      }
      throw new IllegalStateException("Not a JSON Primitive: " + this.toString());
   }

   public JsonNull getAsJsonNull() {
      if (this instanceof JsonNull n) {
         return n;
      }
      throw new IllegalStateException("Not a JSON Null: " + this.toString());
   }

   public boolean getAsBoolean() {
      throw new UnsupportedOperationException(this.tipo());
   }

   public Number getAsNumber() {
      throw new UnsupportedOperationException(this.tipo());
   }

   public String getAsString() {
      throw new UnsupportedOperationException(this.tipo());
   }

   public double getAsDouble() {
      throw new UnsupportedOperationException(this.tipo());
   }

   public float getAsFloat() {
      throw new UnsupportedOperationException(this.tipo());
   }

   public long getAsLong() {
      throw new UnsupportedOperationException(this.tipo());
   }

   public int getAsInt() {
      throw new UnsupportedOperationException(this.tipo());
   }

   public String toString() {
      StringBuilder s = new StringBuilder();
      this.escreve(s);
      return s.toString();
   }

   static void aspas(StringBuilder s, String t) {
      s.append('"');

      for (int i = 0; i < t.length(); i++) {
         char c = t.charAt(i);
         if (c == '"' || c == '\\') {
            s.append('\\').append(c);
         } else if (c == '\t') {
            s.append("\\t");
         } else if (c == '\b') {
            s.append("\\b");
         } else if (c == '\n') {
            s.append("\\n");
         } else if (c == '\r') {
            s.append("\\r");
         } else if (c == '\f') {
            s.append("\\f");
         } else if (c < 32 || c == 8232 || c == 8233) {
            String h = Integer.toHexString(c);
            s.append("\\u").append("0000".substring(h.length())).append(h);
         } else {
            s.append(c);
         }
      }

      s.append('"');
   }
}

public final class JsonNull extends JsonElement {
   public static final JsonNull INSTANCE = new JsonNull();

   public JsonNull() {
   }

   public JsonNull deepCopy() {
      return INSTANCE;
   }

   void escreve(StringBuilder s) {
      s.append("null");
   }

   String tipo() {
      return "JsonNull";
   }

   public boolean equals(Object o) {
      return o instanceof JsonNull;
   }

   public int hashCode() {
      return 0;
   }
}

public final class JsonPrimitive extends JsonElement {
   private final boolean eh;
   private final boolean logico;
   private final Number numero;
   private final String texto;

   public JsonPrimitive(Boolean b) {
      this.eh = true;
      this.logico = b;
      this.numero = null;
      this.texto = null;
   }

   public JsonPrimitive(Number n) {
      this.eh = false;
      this.logico = false;
      this.numero = n;
      this.texto = null;
   }

   public JsonPrimitive(String s) {
      this.eh = false;
      this.logico = false;
      this.numero = null;
      this.texto = s;
   }

   public JsonPrimitive(Character c) {
      this.eh = false;
      this.logico = false;
      this.numero = null;
      this.texto = String.valueOf(c);
   }

   public JsonPrimitive deepCopy() {
      return this;
   }

   public boolean isBoolean() {
      return this.eh;
   }

   public boolean isNumber() {
      return this.numero != null;
   }

   public boolean isString() {
      return this.texto != null;
   }

   public boolean getAsBoolean() {
      return this.eh ? this.logico : Boolean.parseBoolean(this.getAsString());
   }

   public Number getAsNumber() {
      if (this.numero != null) {
         return this.numero;
      } else if (this.texto != null) {
         return new LazilyParsedNumber(this.texto);
      } else {
         throw new UnsupportedOperationException("Primitive is neither a number nor a string");
      }
   }

   public String getAsString() {
      if (this.texto != null) {
         return this.texto;
      } else if (this.numero != null) {
         return this.numero.toString();
      } else {
         return String.valueOf(this.logico);
      }
   }

   public double getAsDouble() {
      return this.numero != null ? this.numero.doubleValue() : Double.parseDouble(this.getAsString());
   }

   public float getAsFloat() {
      return this.numero != null ? this.numero.floatValue() : Float.parseFloat(this.getAsString());
   }

   public long getAsLong() {
      return this.numero != null ? this.numero.longValue() : Long.parseLong(this.getAsString());
   }

   public int getAsInt() {
      return this.numero != null ? this.numero.intValue() : Integer.parseInt(this.getAsString());
   }

   void escreve(StringBuilder s) {
      if (this.texto != null) {
         JsonElement.aspas(s, this.texto);
      } else {
         s.append(this.getAsString());
      }
   }

   String tipo() {
      return "JsonPrimitive";
   }

   public boolean equals(Object o) {
      if (o instanceof JsonPrimitive p) {
         if (this.numero != null && p.numero != null) {
            return LazilyParsedNumber.iguais(this.numero, p.numero);
         }
         return this.isBoolean() == p.isBoolean() && this.isString() == p.isString() && this.getAsString().equals(p.getAsString());
      }
      return false;
   }

   public int hashCode() {
      return this.numero != null ? Double.hashCode(this.numero.doubleValue()) : this.getAsString().hashCode();
   }
}

public final class JsonArray extends JsonElement {
   private final List<JsonElement> itens;

   public JsonArray() {
      this.itens = new ArrayList<>();
   }

   public JsonArray(int n) {
      this.itens = new ArrayList<>(n);
   }

   public JsonArray deepCopy() {
      JsonArray a = new JsonArray();

      for (JsonElement e : this.itens) {
         a.add(e.deepCopy());
      }

      return a;
   }

   public void add(Boolean b) {
      this.itens.add(new JsonPrimitive(b));
   }

   public void add(Character c) {
      this.itens.add(new JsonPrimitive(c));
   }

   public void add(Number n) {
      this.itens.add(n == null ? JsonNull.INSTANCE : new JsonPrimitive(n));
   }

   public void add(String s) {
      this.itens.add(s == null ? JsonNull.INSTANCE : new JsonPrimitive(s));
   }

   public void add(JsonElement e) {
      this.itens.add(e == null ? JsonNull.INSTANCE : e);
   }

   public void addAll(JsonArray a) {
      this.itens.addAll(a.itens);
   }

   public JsonElement set(int i, JsonElement e) {
      return this.itens.set(i, e == null ? JsonNull.INSTANCE : e);
   }

   public JsonElement remove(int i) {
      return this.itens.remove(i);
   }

   public boolean contains(JsonElement e) {
      return this.itens.contains(e);
   }

   public int size() {
      return this.itens.size();
   }

   public boolean isEmpty() {
      return this.itens.isEmpty();
   }

   public JsonElement get(int i) {
      return this.itens.get(i);
   }

   public List<JsonElement> asList() {
      return this.itens;
   }

   private JsonElement unico() {
      int n = this.itens.size();
      if (n == 1) {
         return this.itens.get(0);
      }
      throw new IllegalStateException("Array must have size 1, but has size " + n);
   }

   public boolean getAsBoolean() {
      return this.unico().getAsBoolean();
   }

   public Number getAsNumber() {
      return this.unico().getAsNumber();
   }

   public String getAsString() {
      return this.unico().getAsString();
   }

   public double getAsDouble() {
      return this.unico().getAsDouble();
   }

   public float getAsFloat() {
      return this.unico().getAsFloat();
   }

   public long getAsLong() {
      return this.unico().getAsLong();
   }

   public int getAsInt() {
      return this.unico().getAsInt();
   }

   void escreve(StringBuilder s) {
      s.append('[');

      for (int i = 0; i < this.itens.size(); i++) {
         if (i > 0) {
            s.append(',');
         }

         this.itens.get(i).escreve(s);
      }

      s.append(']');
   }

   String tipo() {
      return "JsonArray";
   }

   public boolean equals(Object o) {
      return o == this || o instanceof JsonArray a && a.itens.equals(this.itens);
   }

   public int hashCode() {
      return this.itens.hashCode();
   }
}

public final class JsonObject extends JsonElement {
   private final Map<String, JsonElement> membros = new LinkedHashMap<>();

   public JsonObject() {
   }

   public JsonObject deepCopy() {
      JsonObject o = new JsonObject();

      for (Map.Entry<String, JsonElement> e : this.membros.entrySet()) {
         o.add(e.getKey(), e.getValue().deepCopy());
      }

      return o;
   }

   public void add(String nome, JsonElement e) {
      this.membros.put(nome, e == null ? JsonNull.INSTANCE : e);
   }

   public JsonElement remove(String nome) {
      return this.membros.remove(nome);
   }

   public void addProperty(String nome, String s) {
      this.membros.put(nome, s == null ? JsonNull.INSTANCE : new JsonPrimitive(s));
   }

   public void addProperty(String nome, Number n) {
      this.membros.put(nome, n == null ? JsonNull.INSTANCE : new JsonPrimitive(n));
   }

   public void addProperty(String nome, Boolean b) {
      this.membros.put(nome, new JsonPrimitive(b));
   }

   public void addProperty(String nome, Character c) {
      this.membros.put(nome, new JsonPrimitive(c));
   }

   public int size() {
      return this.membros.size();
   }

   public boolean isEmpty() {
      return this.membros.isEmpty();
   }

   public boolean has(String nome) {
      return this.membros.containsKey(nome);
   }

   public JsonElement get(String nome) {
      return this.membros.get(nome);
   }

   public JsonPrimitive getAsJsonPrimitive(String nome) {
      return (JsonPrimitive)this.membros.get(nome);
   }

   public JsonArray getAsJsonArray(String nome) {
      return (JsonArray)this.membros.get(nome);
   }

   public JsonObject getAsJsonObject(String nome) {
      return (JsonObject)this.membros.get(nome);
   }

   public Map<String, JsonElement> asMap() {
      return this.membros;
   }

   void escreve(StringBuilder s) {
      s.append('{');
      boolean depois = false;

      for (Map.Entry<String, JsonElement> e : this.membros.entrySet()) {
         if (depois) {
            s.append(',');
         }

         depois = true;
         JsonElement.aspas(s, e.getKey());
         s.append(':');
         e.getValue().escreve(s);
      }

      s.append('}');
   }

   String tipo() {
      return "JsonObject";
   }

   public boolean equals(Object o) {
      return o == this || o instanceof JsonObject j && j.membros.equals(this.membros);
   }

   public int hashCode() {
      return this.membros.hashCode();
   }
}

public final class JsonParser {
   private JsonParser() {
   }

   public static JsonElement parseString(String s) {
      return monta(JsonLido.le(s));
   }

   private static JsonElement monta(JsonLido j) {
      int t = j.tipo();
      if (t == 1) {
         return new JsonPrimitive(j.texto().equals("true"));
      } else if (t == 2) {
         return new JsonPrimitive(new LazilyParsedNumber(j.texto()));
      } else if (t == 3) {
         return new JsonPrimitive(j.texto());
      } else if (t == 4) {
         JsonArray a = new JsonArray();

         for (int i = 0; i < j.tamanho(); i++) {
            a.add(monta(j.item(i)));
         }

         return a;
      } else if (t == 5) {
         JsonObject o = new JsonObject();

         for (int i = 0; i < j.tamanho(); i++) {
            o.add(j.nome(i), monta(j.item(i)));
         }

         return o;
      } else {
         return JsonNull.INSTANCE;
      }
   }
}
