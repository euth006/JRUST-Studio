// Copia a prévia para dentro do programa e marca a versão na tela de Ajustes.
import { readFileSync, writeFileSync, mkdirSync, rmSync } from 'node:fs';
import { createHash } from 'node:crypto';
const { version } = JSON.parse(readFileSync('package.json', 'utf8'));
let html = readFileSync('../previa.html', 'utf8');
const troca = (de, para) => {
  if (html.split(de).length !== 2) throw new Error('Trecho não encontrado uma única vez: ' + de);
  html = html.replace(de, () => para);
};
troca('<title>JRUST Studio: prévia do layout</title>', '<title>JRUST Studio</title>');
troca('<h1>Ajustes</h1>', `<h1>Ajustes</h1><span class="chip">Versão ${version}, abrir e editar mods, compilar código-fonte, converter para Rust, testar no Minecraft, VS Code, plugins, login e salvar no GitHub são reais. IA e publicar ainda são exemplos</span>`);
// Na prévia, vídeos e fotos ficam dentro do HTML. No programa, cada um vira um arquivo que só é lido quando aparece.
rmSync('interface/midia', { recursive: true, force: true });
mkdirSync('interface/midia', { recursive: true });
let midias = 0;
html = html.replace(/data:(?:image|video)\/(webp|webm|png);base64,([A-Za-z0-9+/=]{3000,})/g, (_, tipo, b64) => {
  const b = Buffer.from(b64, 'base64');
  const nome = `midia/${createHash('sha256').update(b).digest('hex').slice(0, 12)}.${tipo}`;
  writeFileSync('interface/' + nome, b);
  midias++;
  return nome;
});
if (midias != 7) throw new Error(`Esperava 7 mídias na prévia e encontrei ${midias}`);
// O código vai em um arquivo à parte (no Windows, as linhas da prévia podem terminar em \r\n): a abertura aparece antes de ele rodar.
const partes = html.match(/^([^]*\n)<script>\r?\n([^]*)<\/script>(\r?\n<\/body>[^]*)$/);
if (!partes || partes[2].includes('</script')) throw new Error('Não encontrei o código da prévia');
writeFileSync('interface/app.js', partes[2]);
html = partes[1] + '<script src="app.js"></script>' + partes[3];
writeFileSync('interface/index.html', html);
console.log('Interface pronta, versão ' + version);
