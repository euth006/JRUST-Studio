package m;

import com.electronwill.nightconfig.core.Config;
import com.electronwill.nightconfig.core.UnmodifiableConfig;
import com.electronwill.nightconfig.toml.TomlParser;
import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonParseException;
import com.mojang.blaze3d.platform.NativeImage;
import com.mojang.logging.LogUtils;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.StringReader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.Collection;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;
import java.util.jar.Attributes.Name;
import java.util.jar.Manifest;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;
import java.util.zip.ZipInputStream;
import org.slf4j.Logger;

public final class Leitor {
   private static final Logger LOG = LogUtils.getLogger();
   private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
   private Set<String> nomes = new LinkedHashSet<>(Set.of("um"));
   private boolean liga = true;

   static String ficha(byte[] b) {
      Config c = new TomlParser().parse(new StringReader(new String(b, StandardCharsets.UTF_8)));
      List<UnmodifiableConfig> mods = (List<UnmodifiableConfig>)c.get("mods");
      String s = "";

      for (UnmodifiableConfig m : mods) {
         s = s + texto(m, "modId", "?") + "/" + texto(m, "autores", "ninguém") + "/" + texto(m, "nada", "falta") + ";";
         Object deps = c.get(List.of("dependencies", (String)m.get("modId")));
         if (deps instanceof Collection) {
            for (Object o : (Collection)deps) {
               if (o instanceof UnmodifiableConfig d) {
                  s = s + texto(d, "modId", "") + texto(d, "obriga", "nada") + ",";
               }
            }
         }
      }

      return s + new TreeSet<>(c.valueMap().keySet()) + c.valueMap().size();
   }

   private static String texto(UnmodifiableConfig c, String k, String f) {
      Object v = c.get(List.of(k));
      String t = v instanceof Collection<?> many ? String.join(", ", many.stream().map(String::valueOf).toList()) : String.valueOf(v);
      return v != null && !t.isBlank() ? t : f;
   }

   static String dentro(byte[] b) throws IOException {
      String s = "";

      ZipEntry e;
      try (ZipInputStream z = new ZipInputStream(new ByteArrayInputStream(b))) {
         while ((e = z.getNextEntry()) != null) {
            s = s + e.getName() + " " + z.readAllBytes().length + ";";
         }
      }

      return s;
   }

   static String abre(Path p) {
      try (ZipFile z = new ZipFile(p.toFile())) {
         String s = "";
         ZipEntry e = z.getEntry("a.toml");

         try (InputStream in = z.getInputStream(e)) {
            s = s + ficha(in.readAllBytes()) + e.getSize();
         }

         ZipEntry d = z.getEntry("d.jar");

         try (InputStream in = z.getInputStream(d)) {
            s = s + "|" + dentro(in.readAllBytes());
         }

         ZipEntry f = z.getEntry("M.MF");

         try (InputStream in = z.getInputStream(f)) {
            s = s + "|" + new Manifest(in).getMainAttributes().getValue(Name.IMPLEMENTATION_VERSION);
         }

         ZipEntry g = z.getEntry("i.png");

         try (InputStream in = z.getInputStream(g)) {
            NativeImage i = NativeImage.read(in.readAllBytes());
            s = s + "|" + i.getWidth() + "x" + i.getHeight();
         }

         return s + "|" + (z.getEntry("falta") == null);
      } catch (IOException | RuntimeException x) {
         LOG.warn("não abriu {}", p.getFileName(), x);
         return "erro";
      }
   }

   static String json(String t) {
      try {
         Leitor l = GSON.fromJson(t, Leitor.class);
         return l == null ? "nulo" : GSON.toJson(l);
      } catch (JsonParseException x) {
         return "json ruim";
      }
   }

   public static void main(String[] a) {
      System.out.println(abre(Path.of(a[0], "x.zip")));
      System.out.println(abre(Path.of(a[0], "y.zip")));
      System.out.println(json("{\"liga\":false,\"nomes\":[\"b\",\"a<é\",\"b\"],\"sobra\":{\"x\":[1,null]}}"));
      System.out.println(json("{}") + json("") + json("{\"nomes\":3}") + json("[") + json("{\"nomes\":[]}"));
   }
}
