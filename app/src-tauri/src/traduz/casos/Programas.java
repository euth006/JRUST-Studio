package m;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Instant;
import java.util.concurrent.TimeUnit;

/** Outros programas, o próprio processo e arquivos guardados dentro do mod. */
public class Programas {
   interface Comeco {
      Process roda(long pid, long desde) throws IOException;
   }

   static Process chama(Path pasta, String... resto) throws IOException {
      return new ProcessBuilder("cargo", resto[0]).directory(pasta.toFile()).redirectErrorStream(true).redirectOutput(pasta.resolve("saida.log").toFile()).start();
   }

   static String espera(Process p) {
      try {
         return p.waitFor(30L, TimeUnit.SECONDS) + " " + (p.exitValue() == 0);
      } catch (InterruptedException e) {
         Thread.currentThread().interrupt();
         return "parou";
      }
   }

   static String liga(Comeco c) throws IOException {
      ProcessHandle eu = ProcessHandle.current();
      long desde = eu.info().startInstant().map(Instant::toEpochMilli).orElseThrow(() -> new IOException("sem horário"));
      long agora = System.currentTimeMillis();
      return (desde <= agora + 1000 && desde > agora - 3600000) + " " + (eu.pid() > 0) + " " + espera(c.roda(eu.pid(), desde));
   }

   static String guardado(String qual) throws IOException {
      try (InputStream in = qual.equals("tem") ? Programas.class.getResourceAsStream("/m/guardado.bin") : Programas.class.getResourceAsStream("/m/falta.bin")) {
         if (in == null) {
            return "null";
         }

         byte[] b = in.readAllBytes();
         return b.length + ":" + b[0] + ":" + b[b.length - 1];
      }
   }

   public static void main(String[] args) throws IOException {
      Path pasta = Files.createTempDirectory("jrust-programas");
      System.out.println(tudo(pasta));
   }

   static String tudo(Path pasta) throws IOException {
      String o = liga((pid, desde) -> chama(pasta, "--version")) + "\n";
      o = o + Files.readString(pasta.resolve("saida.log")).startsWith("cargo ") + "\n";
      o = o + espera(chama(pasta, "--opcao-que-nao-existe")) + " " + Files.readString(pasta.resolve("saida.log")).contains("error") + "\n";

      try {
         new ProcessBuilder("jrust-programa-que-nao-existe").directory(pasta.toFile()).start();
         o = o + "abriu\n";
      } catch (IOException e) {
         o = o + "não abriu: " + e.getMessage().startsWith("Cannot run program \"jrust-programa-que-nao-existe\"") + "\n";
      }

      String fim = "fim";
      o = o + String.join("|", "um", "\"" + fim + "\"", "") + String.join("-", fim, "x") + "\n";
      return o + guardado("tem") + " " + guardado("falta");
   }
}
