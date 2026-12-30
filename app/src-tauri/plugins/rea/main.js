// REA (github.com/morluto/rea, licença MIT): lê as bibliotecas nativas do mod sem executá-las.
// A REA não vem com o JRUST. Ela é baixada do npm quando a pessoa pede, para a pasta "dados" deste plugin.
const fs = require('node:fs'), path = require('node:path'), crypto = require('node:crypto');
const { spawn } = require('node:child_process');
const { leZip, classe, simbolos, projeto, acao, html, nomeArq, tabela } = require('./pacote.js');

const VERSAO = '7.2.0', DADOS = path.join(__dirname, 'dados'), CASA = path.join(DADOS, 'rea-' + VERSAO);
const REA = path.join(CASA, 'node_modules/rea-agents/scripts/rea.mjs');
const evento = JSON.parse(fs.readFileSync(0, 'utf8') || '{}'), pasta = process.env.JRUST_PROJETO;
const tem = () => fs.existsSync(REA);

const [a, b, c] = process.versions.node.split('.').map(Number), desde = (y, z) => b > y || b == y && c >= z;
const nodeServe = a == 22 && desde(23, 4) || a == 24 && desde(22, 1) || a == 26 && desde(12, 1) || a > 26;

const tela = h => acao({ tipo: 'tela', titulo: 'REA', html: `<p style="margin:0 0 14px">Alguns mods trazem código pronto em .dll e .so, que o Converter não lê. A REA mostra quais métodos do Java chamam esse código e do que ele depende.</p>${h}<p class="dica">Ela não lê as classes Java, não traduz para Rust e não mostra o código das funções. Para as classes, use o Converter.</p>` });
const inicio = (aviso = '', resultado = '') => tela(aviso + (tem()
  ? `<div class="btns"><button class="btn w" data-pev="analisar">Analisar bibliotecas nativas</button></div>`
  : nodeServe
    ? `<p>A REA ${VERSAO} ainda não está neste PC. Ela vem do npm e ocupa cerca de 245 MB.</p><div class="btns"><button class="btn w" data-pev="baixar">Baixar a REA</button></div>`
    : `<p role="alert">A REA precisa do Node.js 22.23.4, 24.22.1 ou 26.12.1, ou de uma versão mais nova dessas linhas. Este PC tem o ${process.versions.node}.</p>`) + resultado);
const erro = t => `<p role="alert">${html(t)}</p>`;

function executa(args, cwd) {
  return new Promise(ok => {
    const f = spawn(process.execPath, args, { cwd, windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'] }), s = [], e = [];
    f.stdout.on('data', d => s.push(d));
    f.stderr.on('data', d => e.push(d));
    f.on('error', x => ok({ cod: -1, s: '', e: x.message }));
    f.on('close', cod => ok({ cod, s: Buffer.concat(s).toString(), e: Buffer.concat(e).toString() }));
  });
}

async function baixa() {
  if (tem()) return inicio();
  const bin = path.dirname(process.execPath);
  const npm = ['node_modules/npm/bin/npm-cli.js', '../lib/node_modules/npm/bin/npm-cli.js'].map(x => path.join(bin, x)).find(x => fs.existsSync(x));
  if (!nodeServe) return inicio();
  if (!npm) return inicio(erro('Não achei o npm junto do Node.js. Instale o Node.js pelo site oficial e tente de novo.'));
  const parte = path.join(DADOS, 'baixando');
  fs.rmSync(parte, { recursive: true, force: true });
  fs.mkdirSync(parte, { recursive: true });
  fs.writeFileSync(path.join(parte, 'package.json'), '{"private":true}');
  // sem scripts de instalação: nada do pacote roda enquanto baixa
  const r = await executa([npm, 'install', '--ignore-scripts', '--no-audit', '--no-fund', '--save-exact', 'rea-agents@' + VERSAO], parte);
  if (r.cod || !fs.existsSync(path.join(parte, 'node_modules/rea-agents/scripts/rea.mjs'))) {
    console.error(r.e);
    fs.rmSync(parte, { recursive: true, force: true });
    return inicio(erro('A REA não foi instalada. ' + (r.e.match(/npm (?:error|ERR!) (?!code)(.+)/)?.[1] ?? 'Confira a internet e tente de novo.')));
  }
  // o antivírus pode segurar a pasta por um instante
  fs.rmSync(CASA, { recursive: true, force: true });
  for (let i = 0; ; i++) try { fs.renameSync(parte, CASA); break; } catch (e) { if (i > 20) throw e; await new Promise(k => setTimeout(k, 250)); }
  inicio(`<p>REA ${VERSAO} instalada.</p>`);
}

/** Roda um comando da REA e devolve a evidência completa. */
async function pergunta(comando, arq) {
  const r = await executa([REA, comando, arq, '--detail', 'complete', '--json'], DADOS);
  let v;
  try { v = JSON.parse(r.s); } catch { throw new Error((r.e || r.s).trim().slice(0, 200) || 'a REA fechou sem responder'); }
  if (r.cod || !v.normalized_result) throw new Error(String(v.message ?? 'a REA não respondeu').split(arq).join('o arquivo').slice(0, 240));
  return v;
}

function junta() {
  const libs = new Map(), nativos = [], ruins = [];
  const ve = (lista, de) => {
    for (const e of lista) {
      const n = de + e.n;
      try {
        if (/\.(dll|so|dylib|jnilib)$/i.test(e.n)) {
          const d = e.le(), s = crypto.createHash('sha256').update(d).digest('hex');
          if (libs.has(s)) libs.get(s).n.push(n); else libs.set(s, { n: [n], d, s });
        } else if (e.n.endsWith('.class')) {
          const k = classe(e.le());
          for (const [m, desc] of k.nativos) nativos.push({ c: k.nome.replaceAll('/', '.'), m, desc, s: simbolos(k.nome, m, desc) });
        } else if (e.n.endsWith('.jar') && !de) ve(leZip(e.le()), n + '!/');
      } catch (x) { ruins.push(`${n}: ${x.message}`); }
    }
  };
  ve(projeto(pasta), '');
  return { libs: [...libs.values()], nativos, ruins };
}

async function analisa() {
  if (!tem()) return inicio();
  if (!pasta) return inicio(erro('Abra um mod antes de analisar.'));
  const { libs, nativos, ruins } = junta(), nome = path.basename(pasta), falhas = ruins.length ? erro(`Não pude ler ${ruins.length} arquivos do mod, como ${ruins[0]}`) : '';
  if (!libs.length) return inicio(falhas, `<h2 style="margin-top:20px">${html(nome)}</h2><p>Este mod não tem bibliotecas nativas${nativos.length ? `, mas declara ${nativos.length} métodos native. A biblioteca deles vem de fora` : ''}. A REA não tem o que acrescentar aqui.</p>`);
  fs.mkdirSync(DADOS, { recursive: true });
  const tmp = fs.mkdtempSync(path.join(DADOS, 'lendo-'));
  try {
    const conhecidos = new Set(nativos.flatMap(x => x.s)), ligados = new Set();
    const le = async (l, i) => {
      const arq = path.join(tmp, i + path.extname(l.n[0]).toLowerCase());
      fs.writeFileSync(arq, l.d);
      if ([0xcafebabe, 0xfeedface, 0xfeedfacf, 0xcefaedfe, 0xcffaedfe].includes(l.d.length > 3 && l.d.readUInt32BE(0))) { l.erro = 'é uma biblioteca do macOS, e esta leitura só aceita .dll e .so'; return; }
      const pe = l.d.length > 1 && l.d.toString('latin1', 0, 2) == 'MZ' || /\.dll$/i.test(arq);
      try {
        const x = l.ex = await pergunta('inspect-native-exports', arq), r = x.normalized_result;
        // uma .dll de 32 bits pode exportar o nome decorado: _Java_x@8
        const tab = new Map(r.exports.filter(e => e.name).map(e => [e.name.replace(/^_?(Java_.*?)(@\d+)?$/, '$1'), e.address ?? e.value ?? e.rva ?? '']));
        l.arq = r.architecture;
        l.liga = nativos.map(k => { const s = k.s.find(s => tab.has(s)); if (s) ligados.add(k); return [k, s, s ? tab.get(s) : '']; });
        l.sobra = [...tab.keys()].filter(k => k.startsWith('Java_') && !conhecidos.has(k)).length;
        l.onload = tab.has('JNI_OnLoad');
      } catch (e) { l.erro = e.message; return; }
      try {
        const x = l.de = await pergunta(pe ? 'inspect-pe-imports' : 'inspect-elf-dependencies', arq), r = x.normalized_result;
        l.precisa = ((pe ? r.imports : r.needed) ?? []).map(d => typeof d == 'string' ? d : d.name ?? d.library).filter(Boolean);
      } catch (e) { l.semDep = e.message; }
    };
    const fila = libs.map((l, i) => () => le(l, i));
    await Promise.all([0, 1, 2, 3].map(async () => { while (fila.length) await fila.shift()(); }));

    const g = path.join(process.env.JRUST_PASTA, 'Gerados', nomeArq(nome) + ' - REA');
    fs.mkdirSync(g, { recursive: true });
    // só as respostas da análise anterior saem: a pasta pode ter anotações da pessoa
    for (const f of fs.readdirSync(g)) if (/^(exports|dependencias)-\d+\.json$/.test(f)) fs.rmSync(path.join(g, f));
    let tsv = 'biblioteca\tclasse\tmetodo\tdescritor\texport\tendereco\n';
    libs.forEach((l, i) => {
      for (const [k, s, e] of l.liga ?? []) tsv += [l.n[0], k.c, k.m, k.desc, s ?? '-', e || '-'].join('\t') + '\n';
      if (l.ex) fs.writeFileSync(path.join(g, `exports-${i + 1}.json`), JSON.stringify(l.ex));
      if (l.de) fs.writeFileSync(path.join(g, `dependencias-${i + 1}.json`), JSON.stringify(l.de));
    });
    fs.writeFileSync(path.join(g, 'jni.tsv'), tsv);
    const linha = l => [l.n.join(', '), l.arq ?? '?',
      l.erro ? `A REA não leu: ${l.erro}` : `${l.liga.filter(x => x[1]).length} de ${nativos.length}${l.sobra ? `. ${l.sobra} ${l.sobra == 1 ? 'export' : 'exports'} Java_ sem classe` : ''}${l.onload ? '. JNI_OnLoad pode registrar outros' : ''}`,
      l.erro ? '' : l.precisa ? l.precisa.join(', ') || 'nada' : `A REA não leu: ${l.semDep}`];
    const cab = ['Biblioteca', 'Processador', 'Métodos native ligados', 'Depende de'], soltos = nativos.filter(k => !ligados.has(k));
    const resumo = `${libs.length} ${libs.length == 1 ? 'biblioteca diferente' : 'bibliotecas diferentes'} e ${nativos.length} ${nativos.length == 1 ? 'método native' : 'métodos native'} no Java.`;
    const falta = soltos.length ? `Sem função encontrada em nenhuma biblioteca: ${soltos.slice(0, 20).map(k => `${k.c}.${k.m}`).join(', ')}${soltos.length > 20 ? ` e mais ${soltos.length - 20}` : ''}.` : '';
    const cel = s => String(s).replace(/[\r\n]+/g, ' ').replaceAll('|', '\\|');
    fs.writeFileSync(path.join(g, 'relatorio.md'), `# ${nome}: bibliotecas nativas\n\n${resumo}\n\n| ${cab.join(' | ')} |\n|---|---|---|---|\n${libs.map(l => `| ${linha(l).map(cel).join(' | ')} |`).join('\n')}\n\n${falta}\n\nLido com a REA ${VERSAO}, sem executar nada. Os arquivos .json são as respostas completas dela.\n`);
    inicio(falhas, `<h2 style="margin-top:20px">${html(nome)}</h2><p>${resumo}</p>${tabela(cab, libs.map(linha))}${falta ? `<p>${html(falta)}</p>` : ''}<p class="dica">Relatório e lista completa em ${html(g)}</p>`);
  } finally { fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5 }); }
}

({ abrir: async () => inicio(), baixar: baixa, analisar: analisa })[evento.evento]?.().catch(e => inicio(erro('Algo deu errado: ' + e.message)));
