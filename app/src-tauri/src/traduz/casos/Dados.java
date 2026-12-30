package m;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParseException;
import com.google.gson.JsonParser;
import com.google.gson.JsonPrimitive;
import java.util.Map;

public final class Dados {
   record Cor(String nome, float forca, JsonElement extra) {
   }

   private static Cor le(JsonObject o) {
      JsonElement f = o.get("forca");
      float forca = f != null && f.isJsonPrimitive() && f.getAsJsonPrimitive().isNumber() ? f.getAsFloat() : -1.0F;
      return new Cor(o.has("nome") ? o.get("nome").getAsString() : "sem", forca, o.get("extra"));
   }

   private static String tenta(String t) {
      try {
         return JsonParser.parseString(t).toString();
      } catch (JsonParseException e) {
         return "erro de sintaxe";
      }
   }

   private static String numero(JsonElement e) {
      try {
         return e.getAsInt() + " " + e.getAsLong() + " " + e.getAsDouble() + " " + e.getAsFloat();
      } catch (NumberFormatException x) {
         return "nao e numero";
      } catch (IllegalStateException x) {
         return x.getMessage();
      } catch (UnsupportedOperationException x) {
         return "nada " + x.getMessage();
      }
   }

   private static int conta(JsonElement e) {
      int n = 1;
      if (e.isJsonArray()) {
         for (JsonElement x : e.getAsJsonArray()) {
            n += conta(x);
         }
      } else if (e.isJsonObject()) {
         for (Map.Entry<String, JsonElement> x : e.getAsJsonObject().entrySet()) {
            n += x.getKey().length() + conta(x.getValue());
         }
      }

      return n;
   }

   public static void main(String[] args) {
      JsonObject o = JsonParser.parseString("{\"nome\": \"azul\\n\\u00e9\", \"forca\": 1.50, \"extra\": [1, 2.0, null, {\"a\": true}], \"nome2\": 'x'}").getAsJsonObject();
      System.out.println(o);
      Cor c = le(o);
      System.out.println(c.nome().length() + " " + c.forca() + " " + c.extra() + " " + conta(o) + " " + o.size());

      for (String k : o.keySet()) {
         System.out.print(k + ";");
      }

      System.out.println(le(new JsonObject()).nome() + le(new JsonObject()).extra());
      JsonObject n = new JsonObject();
      n.addProperty("i", 3);
      n.addProperty("f", 0.1F);
      n.addProperty("d", 1.0E10);
      n.addProperty("l", 5L);
      n.addProperty("t", "a\"<b>\t\u2028/\u0001");
      n.addProperty("b", false);
      n.addProperty("nulo", (String)null);
      n.add("o", o.get("extra").deepCopy());
      n.add("nada", null);
      n.addProperty("i", 4);
      JsonArray a = new JsonArray();
      a.add(1);
      a.add("dois");
      a.add(true);
      a.add(n.get("i"));
      a.add(JsonNull.INSTANCE);
      n.add("lista", a);
      System.out.println(n);
      a.set(0, new JsonPrimitive("um"));
      n.remove("o");
      System.out.println(n + " " + a.size() + " " + a.get(4).isJsonNull() + " " + (n.remove("zzz") == null));
      System.out.println(tenta("") + "|" + tenta("  null ") + "|" + tenta("{a:1,'b'=>2;c=[1,,2]}") + "|" + tenta("[1,2") + "|" + tenta("{\"a\":1} x") + "|" + tenta("[01, 1., -0, 1e5, 0x10, NaN, tRue]") + "|" + tenta("// oi\n[1] /* fim */") + "|" + tenta("{\"a\":1,\"b\":2,\"a\":3}") + "|" + tenta("{\"a\"}"));
      System.out.println(numero(new JsonPrimitive("12")) + "; " + numero(JsonParser.parseString("12.9")) + "; " + numero(JsonParser.parseString("99999999999")) + "; " + numero(JsonParser.parseString("-1e3")) + "; " + numero(new JsonPrimitive("a")) + "; " + numero(new JsonPrimitive(7.99)) + "; " + numero(JsonParser.parseString("[5]")) + "; " + numero(a) + "; " + numero(n) + "; " + numero(JsonNull.INSTANCE));
      JsonElement um = JsonParser.parseString("{\"a\":[1,\"x\",true,null]}");
      JsonElement dois = JsonParser.parseString("{ \"a\" : [ 1.0, \"x\", true, null ] }");
      System.out.println(um.equals(dois) + " " + um.equals(JsonParser.parseString("{\"a\":[1,\"x\",true]}")) + " " + new JsonPrimitive(1).equals(new JsonPrimitive(1L)) + " " + new JsonPrimitive("1").equals(new JsonPrimitive(1)) + " " + new JsonPrimitive("true").getAsBoolean() + new JsonPrimitive(1).getAsBoolean());

      try {
         a.getAsJsonObject();
      } catch (IllegalStateException e) {
         System.out.println(e.getMessage());
      }

      try {
         n.getAsJsonArray("t");
      } catch (ClassCastException e) {
         System.out.println("outro tipo");
      }
   }
}
