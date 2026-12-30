// Preenche o formulário Novo projeto da própria tela, sem janela, e guarda o que ela mandaria criar.
// Uso: node novo.mjs <loader> <minecraft> <saida.json>
import { readFileSync, writeFileSync } from 'node:fs';

const [loader, mc, saida] = process.argv.slice(2);
const html = readFileSync(new URL('../../previa.html', import.meta.url), 'utf8');
const ini = html.indexOf('const JRES='), fim = html.indexOf('/* referencia e visita rapida */');
if (ini < 0 || fim < ini) throw new Error('Não achei o formulário Novo projeto em previa.html');
const campos = { l: loader, n: 'Projeto de teste', i: 'projeto_de_teste', p: 'dev.projeto_de_teste', v: '1.0.0', m: mc, li: 'MIT' };
const nada = { value: '', textContent: '', disabled: false, close() {} };
const $ = s => (s.startsWith('#nv') && s != '#nve' ? { value: campos[s.slice(3)] } : nada);
let pedido;
const GHI = async (comando, dados) => { if (comando != 'pr_novo') throw new Error(comando); pedido = dados; return { id: dados.nome }; };
await new Function('$', 'GHI', 'nvE', 'PR', 'largaPR', 'toast', 'show', 'msgE', html.slice(ini, fim) + '\nreturn criaNv();')($, GHI, {}, {}, () => {}, () => {}, () => {}, e => { throw e; });
if (!pedido) throw new Error('O formulário não criou o projeto: ' + nada.textContent);
writeFileSync(saida, JSON.stringify(pedido));
console.log(Object.keys(pedido.arquivos).join('\n'));
