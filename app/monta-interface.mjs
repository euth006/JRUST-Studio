// Copia a prévia para dentro do programa e marca a versão na tela de Ajustes.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
const { version } = JSON.parse(readFileSync('package.json', 'utf8'));
let html = readFileSync('../previa.html', 'utf8');
const troca = (de, para) => {
  if (html.split(de).length !== 2) throw new Error('Trecho não encontrado uma única vez: ' + de);
  html = html.replace(de, () => para);
};
troca('<title>JRUST Studio: prévia do layout</title>', '<title>JRUST Studio</title>');
troca('<h1>Ajustes</h1>', `<h1>Ajustes</h1><span class="chip">Versão ${version}, abrir e editar mods, compilar código-fonte, converter para Rust, testar no Minecraft, VS Code, plugins, login e salvar no GitHub são reais. IA e publicar ainda são exemplos</span>`);
mkdirSync('interface', { recursive: true });
writeFileSync('interface/index.html', html);
console.log('Interface pronta, versão ' + version);
