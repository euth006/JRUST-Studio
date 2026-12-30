// Leitura do mod para os plugins do JRUST. Só lê bytes: nada do mod é carregado nem executado.
const fs = require('node:fs'), path = require('node:path'), zlib = require('node:zlib');

const MAX_ITEM = 512 << 20;

/** Arquivos de um .zip ou .jar: [{ n: nome, le() }]. O conteúdo só é descompactado quando alguém chama le(). */
function leZip(b) {
  const defeito = () => new Error('O pacote está com defeito ou não é um .jar');
  let f = b.length - 22;
  while (f >= 0 && b.length - f < 65558 && b.readUInt32LE(f) != 0x06054b50) f--;
  if (f < 0 || b.readUInt32LE(f) != 0x06054b50) throw defeito();
  const total = b.readUInt16LE(f + 10), l = [];
  let p = b.readUInt32LE(f + 16);
  if (total == 0xffff || p == 0xffffffff) throw new Error('Este pacote usa ZIP64, que o plugin ainda não lê');
  try {
    for (let i = 0; i < total; i++) {
      if (b.readUInt32LE(p) != 0x02014b50) throw defeito();
      const metodo = b.readUInt16LE(p + 10), menor = b.readUInt32LE(p + 20), maior = b.readUInt32LE(p + 24), tn = b.readUInt16LE(p + 28), em = b.readUInt32LE(p + 42);
      const n = b.toString('utf8', p + 46, p + 46 + tn);
      p += 46 + tn + b.readUInt16LE(p + 30) + b.readUInt16LE(p + 32);
      if (n.endsWith('/')) continue;
      l.push({ n, le() {
        if (maior > MAX_ITEM) throw new Error(n + ' é grande demais');
        const ini = em + 30 + b.readUInt16LE(em + 26) + b.readUInt16LE(em + 28), d = b.subarray(ini, ini + menor);
        if (metodo == 0) return d;
        if (metodo == 8) return zlib.inflateRawSync(d, { maxOutputLength: Math.max(maior, 1) });
        throw new Error(n + ' usa uma compressão que o plugin não lê');
      } });
    }
  } catch (e) { throw e instanceof RangeError ? defeito() : e; }
  return l;
}

/** O que a classe declara e cita, lido do .class. */
function classe(b) {
  if (b.length < 10 || b.readUInt32BE(0) != 0xcafebabe) throw new Error('Não é uma classe Java');
  const n = b.readUInt16BE(8), c = Array(n), tam = { 3: 4, 4: 4, 5: 8, 6: 8, 7: 2, 8: 2, 9: 4, 10: 4, 11: 4, 12: 4, 15: 3, 16: 2, 17: 4, 18: 4, 19: 2, 20: 2 };
  let p = 10;
  const u2 = () => (p += 2, b.readUInt16BE(p - 2));
  for (let i = 1; i < n; i++) {
    const t = b[p++];
    if (t == 1) { const l = u2(); c[i] = [1, b.toString('utf8', p, p + l)]; p += l; continue; }
    if (!tam[t]) throw new Error('Classe com defeito');
    c[i] = [t, b.readUInt16BE(p), tam[t] == 4 ? b.readUInt16BE(p + 2) : 0];
    p += tam[t];
    if (t == 5 || t == 6) i++;
  }
  const tipos = d => [...d.matchAll(/L([^;]+);/g)].map(m => m[1]), txt = i => c[i]?.[1] ?? '', cls = i => i ? txt(txt(i)) : '';
  const flags = u2();
  const nome = cls(u2()), mae = cls(u2()), interfaces = Array.from({ length: u2() }, () => cls(u2())), nativos = [], descs = [];
  for (const metodo of [0, 1]) for (let q = u2(); q > 0; q--) {
    const f = u2(), m = txt(u2()), d = txt(u2());
    descs.push(d);
    for (let a = u2(); a > 0; a--) { p += 2; p += 4 + b.readUInt32BE(p); }
    if (metodo && f & 0x100) nativos.push([m, d]);
  }
  return {
    nome, mae, interfaces, nativos, contrato: !!(flags & 0x200), java: b.readUInt16BE(6) - 44,
    textos: c.filter(x => x?.[0] == 8).map(x => txt(x[1])),
    refs: c.filter(x => x?.[0] == 10 || x?.[0] == 11).map(x => cls(x[1]) + '.' + txt(txt(x[2]))),
    // um tipo pode aparecer só num campo ou na assinatura de um método, sem entrada própria de classe
    citadas: [...new Set([...c.filter(x => x?.[0] == 7).map(x => txt(x[1])).flatMap(n => n[0] == '[' ? tipos(n) : [n]), ...[...descs, ...c.filter(x => x?.[0] == 12).map(x => txt(x[2])), ...c.filter(x => x?.[0] == 16).map(x => txt(x[1]))].flatMap(tipos)])],
  };
}

/** Nome curto e nome longo que o JNI procura na biblioteca para um método native. */
function simbolos(cl, metodo, desc) {
  const troca = s => s.replace(/[^A-Za-z0-9]/g, ch => ({ '/': '_', _: '_1', ';': '_2', '[': '_3' })[ch] ?? '_0' + ch.charCodeAt(0).toString(16).padStart(4, '0'));
  const curto = `Java_${troca(cl)}_${troca(metodo)}`;
  return [curto, curto + '__' + troca(desc.slice(1, desc.indexOf(')')))];
}

/** Arquivos do projeto aberto. As classes ficam no pacote guardado; o que foi extraído ou mudado vale pela pasta. */
function projeto(pasta) {
  const m = new Map();
  let ficha = null;
  // sem ficha é código-fonte; com ficha estragada, o pacote sumiria da análise sem aviso
  try { ficha = JSON.parse(fs.readFileSync(path.join(pasta, '.jrust/projeto.json'), 'utf8')); } catch (e) { if (e.code != 'ENOENT') throw new Error('o arquivo .jrust/projeto.json não abre'); }
  if (ficha?.pacote && path.basename(ficha.pacote) == ficha.pacote) {
    const saiu = new Set(ficha.extraidos);
    for (const e of leZip(fs.readFileSync(path.join(pasta, '.jrust', ficha.pacote)))) if (!saiu.has(e.n)) m.set(e.n, e);
  }
  const fora = ficha ? [] : ['build', 'target', 'node_modules', 'out', 'run'];
  (function anda(d) {
    for (const i of fs.readdirSync(path.join(pasta, d), { withFileTypes: true })) {
      const n = d + i.name;
      if (i.name.startsWith('.')) continue;
      if (i.isDirectory()) { if (!fora.includes(i.name)) anda(n + '/'); }
      else if (i.isFile()) m.set(n, { n, le: () => fs.readFileSync(path.join(pasta, n)) });
    }
  })('');
  return [...m.values()];
}

/** Responde uma ação ao JRUST. */
const acao = a => process.stdout.write(JSON.stringify(a) + '\n');
const html = v => String(v ?? '').replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`.replace('&#60;', '&lt;').replace('&#62;', '&gt;').replace('&#38;', '&amp;'));
/** Nome de arquivo que o Windows aceita. */
const nomeArq = s => s.replace(/[<>:"/\\|?*\u0000-\u001f]/g, '_').replace(/[. ]+$/, '') || 'mod';
/** Cria em Gerados uma pasta que ainda não existe: a análise anterior e as anotações nela ficam como estão. */
function pastaNova(nome) {
  const g = path.join(process.env.JRUST_PASTA, 'Gerados');
  fs.mkdirSync(g, { recursive: true });
  for (let i = 1; ; i++) try { const p = path.join(g, nome + (i > 1 ? ' ' + i : '')); fs.mkdirSync(p); return p; } catch (e) { if (e.code != 'EEXIST') throw e; }
}
/** Grava um relatório em Gerados sem trocar um que já existe. */
function arquivoNovo(nome, fim, texto) {
  const g = path.join(process.env.JRUST_PASTA, 'Gerados');
  fs.mkdirSync(g, { recursive: true });
  for (let i = 1; ; i++) try { const p = path.join(g, nome + (i > 1 ? ' ' + i : '') + fim); fs.writeFileSync(p, texto, { flag: 'wx' }); return p; } catch (e) { if (e.code != 'EEXIST') throw e; }
}
const tabela = (cab, linhas) => `<table class="cmp"><thead><tr>${cab.map(c => `<th>${html(c)}</th>`).join('')}</tr></thead><tbody>${linhas.map(l => `<tr>${l.map(c => `<td style="overflow-wrap:anywhere">${html(c)}</td>`).join('')}</tr>`).join('')}</tbody></table>`;

module.exports = { leZip, classe, simbolos, projeto, acao, html, nomeArq, tabela, pastaNova, arquivoNovo };
