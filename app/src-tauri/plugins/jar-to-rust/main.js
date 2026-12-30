// jar-to-rust: a análise da skill de mesmo nome, sem IA. Quem converte o código é o Converter do JRUST.
const fs = require('node:fs'), path = require('node:path');
const { classe, projeto, acao, html, nomeArq, tabela } = require('./pacote.js');

const evento = JSON.parse(fs.readFileSync(0, 'utf8') || '{}');
const pasta = process.env.JRUST_PROJETO;

/** Bibliotecas que costumam vir copiadas dentro do mod. Não são código do autor. */
const DE_FORA = /^(com\/google|org\/apache|org\/slf4j|org\/spongepowered|com\/llamalad7|kotlinx?|scala|io\/netty|okhttp3|okio|org\/json|org\/yaml|org\/objectweb|org\/jetbrains|org\/intellij|javax)\/|\/(shaded|shadow|relocated|libs)\//;

/** [o que procurar nas chamadas, nome, o que fazer em Rust, impede a tradução direta] */
const REGRAS = [
  [/^java\/lang\/(reflect\/|Class\.(forName|getDeclared|getMethod|getField|newInstance))/, 'Reflexão', 'Rust não tem equivalente. Troque por match, traits ou um registro explícito.', 1],
  [/URLClassLoader\.|\.define(Hidden)?Class$/, 'Carrega classes em tempo de execução', 'Não tem tradução. Decida antes como o Rust vai receber essa parte.', 1],
  [/^java\/lang\/(System|Runtime)\.load(Library)?$/, 'Código nativo', 'Parte do mod está em .dll ou .so, fora do Java. O plugin REA mostra quais métodos.', 1],
  [/^javax\/script\//, 'Scripts', 'Rust não roda JavaScript sozinho. Reescreva o script ou use a crate boa_engine.', 1],
  [/ObjectInputStream\.readObject$/, 'Objetos gravados pelo Java', 'Só o Java lê este formato direito. Defina outro formato e migre os dados.', 1],
  [/^(java\/awt|javax\/swing|javafx)\//, 'Janelas do Java', 'A interface precisa ser refeita com egui, iced ou slint.', 1],
  [/^java\/net\/(Socket|ServerSocket|URL|HttpURLConnection|http\/)|^okhttp3\//, 'Rede', 'reqwest para HTTP, std::net ou tokio para sockets.'],
  [/^io\/netty\//, 'Netty', 'tokio. Mantenha a ordem dos bytes do protocolo.'],
  [/^java\/lang\/(ProcessBuilder\.|Runtime\.exec$)/, 'Abre outros programas', 'std::process::Command.'],
  [/^javax\/crypto\//, 'Criptografia', 'Crates da RustCrypto, como aes e cbc. Confira modo e padding.'],
  [/^java\/sql\//, 'Banco de dados', 'sqlx ou rusqlite.'],
  [/^com\/google\/gson\/|^com\/fasterxml\/jackson\//, 'JSON', 'serde e serde_json.'],
  [/^org\/(slf4j|apache\/logging)\//, 'Registro de mensagens', 'tracing.'],
  [/^java\/util\/concurrent\/|^java\/lang\/Thread\./, 'Threads', 'std::thread, rayon ou tokio. Mutex não é reentrante como o synchronized.'],
  [/^java\/util\/Random\./, 'java.util.Random', 'A crate rand gera outra sequência. Com semente fixa, reimplemente o gerador do Java.'],
  [/^java\/lang\/(String|Object)\.hashCode$/, 'hashCode', 'O hash do Rust é outro. Se o valor é salvo ou entra em conta, copie a fórmula do Java.'],
  [/^java\/lang\/Math\.round$/, 'Math.round', 'Em .5 negativo o resultado muda. Use (x + 0.5).floor().'],
  [/^java\/lang\/Math\.floorMod$/, 'Math.floorMod', 'rem_euclid só dá igual com divisor positivo.'],
  [/^java\/lang\/String\.(length|charAt|substring)$/, 'Posições em texto', 'O Java conta em UTF-16 e o len() do Rust conta bytes. Acentos e emojis mudam o resultado.'],
  [/^java\/util\/(HashMap|HashSet)\.(entrySet|keySet|values|iterator|forEach)$/, 'Percorre HashMap ou HashSet', 'A ordem no Rust muda a cada execução. Use IndexMap ou BTreeMap se ela importa.'],
  [/^java\/io\/Data(Output|Input)(Stream)?\.(write|read)UTF$/, 'writeUTF e readUTF', 'É UTF-8 modificado, com tamanho em 2 bytes big-endian.'],
];
const TIPOS = [[/^fabric\.mod\.json$/, 'Fabric'], [/^quilt\.mod\.json$/, 'Quilt'], [/^META-INF\/neoforge\.mods\.toml$/, 'NeoForge'], [/^META-INF\/mods\.toml$/, 'Forge'], [/^mcmod\.info$/, 'Forge antigo'], [/^(paper-)?plugin\.yml$/, 'plugin de servidor'], [/^horizon-mod\.toml$/, 'Horizon']];

const ponto = s => s.replaceAll('/', '.');
const q = (n, um, varios) => `${n.toLocaleString('pt-BR')} ${n == 1 ? um : varios}`;
const tela = h => acao({ tipo: 'tela', titulo: 'jar-to-rust', html: h });
const intro = '<p style="margin:0 0 14px">Lê as classes do mod aberto, sem rodar nada, e mostra o que pensar antes de converter. A conversão é feita na tela Converter.</p>';
const botoes = (t = 'Analisar o mod') => `<div class="btns"><button class="btn w" data-pev="analisar">${t}</button><button class="btn" data-go="converter">Abrir Converter</button></div>`;

function analisa() {
  const arq = projeto(pasta), C = [], ruins = [];
  let fora = 0;
  for (const e of arq) {
    if (!e.n.endsWith('.class') || /(^|\/)(package|module)-info\.class$/.test(e.n) || e.n.startsWith('META-INF/')) continue;
    if (DE_FORA.test(e.n)) { fora++; continue; }
    try { C.push(classe(e.le())); } catch (x) { ruins.push(`${e.n}: ${x.message}`); }
  }
  const nomes = new Set(C.map(c => c.nome)), achados = new Map(), urls = new Map();
  for (const c of C) {
    c.jogo = [...c.refs, ...c.citadas].some(r => /^\[*L?(net\/minecraft|com\/mojang)\//.test(r));
    for (const [rx, nome, , impede] of REGRAS) if (c.refs.some(r => rx.test(r))) {
      achados.set(nome, [...achados.get(nome) ?? [], c.nome]);
      if (impede) c.impede = 1;
    }
    if (c.nativos.length) c.impede = 1;
    c.usa = [...new Set(c.citadas)].filter(x => x != c.nome && nomes.has(x) && !x.startsWith(c.nome + '$')).length;
    for (const t of c.textos) for (const u of t.match(/(?:https?|wss?):\/\/[^\s"'\u0000-\u001f]+/g) ?? []) urls.set(u, c.nome);
  }
  return {
    C, ruins, fora, urls: [...urls],
    java: C.reduce((m, c) => Math.max(m, c.java), 0),
    tipo: TIPOS.filter(([rx]) => arq.some(e => rx.test(e.n))).map(x => x[1]),
    mixins: arq.filter(e => /mixins?[^/]*\.json$/.test(e.n)).length,
    internos: arq.filter(e => e.n.endsWith('.jar')).map(e => e.n),
    jogo: C.filter(c => c.jogo).length,
    curtos: C.filter(c => !c.nome.includes('$') && c.nome.split('/').pop().length <= 2).length,
    achados: REGRAS.filter(r => achados.has(r[1])).map(r => [r[1], achados.get(r[1]), r[2], r[3]]),
    // folhas primeiro: com código (interface não conta), sem o jogo, sem impedimento e com menos dependências do próprio mod
    comeco: C.filter(c => !c.jogo && !c.impede && !c.contrato && !c.nome.includes('$')).sort((a, b) => a.usa - b.usa || a.nome.localeCompare(b.nome)),
  };
}

function relatorio(a, nome) {
  const lista = (l, n = 12) => l.slice(0, n).map(ponto).join(', ') + (l.length > n ? ` e mais ${l.length - n}` : '');
  const linhas = f => a.achados.filter(x => !!x[3] == f).map(([n, cl, faz]) => [n, q(cl.length, 'classe', 'classes'), faz, lista(cl, 3)]);
  const resumo = [`${q(a.C.length, 'classe', 'classes')} do mod, feitas para Java ${a.java}.${a.tipo.length ? ` Tipo: ${a.tipo.join(', ')}.` : ''}`];
  if (a.jogo) resumo.push(`${q(a.jogo, 'classe usa', 'classes usam')} o código do Minecraft. Elas dependem do que o Horizon oferece.`);
  if (a.mixins) resumo.push(`${q(a.mixins, 'arquivo de mixin', 'arquivos de mixin')}. Mixins mudam o Minecraft por dentro e não têm tradução direta.`);
  if (a.fora) resumo.push(`${q(a.fora, 'classe é', 'classes são')} de bibliotecas embutidas e ficaram de fora. Em Rust, elas viram crates.`);
  if (a.internos.length) resumo.push(`${q(a.internos.length, 'jar interno não foi analisado', 'jars internos não foram analisados')}: ${lista(a.internos, 4)}.`);
  if (a.curtos * 4 > a.C.length) resumo.push(`${a.curtos} de ${a.C.length} classes têm nomes de até 2 letras. O código parece embaralhado.`);
  if (a.ruins.length) resumo.push(`${q(a.ruins.length, 'classe não pôde ser lida', 'classes não puderam ser lidas')}: ${a.ruins.slice(0, 3).join('; ')}.`);
  const partes = [
    ['Impede a tradução direta', ['O quê', 'Onde', 'Em Rust', 'Classes'], linhas(true)],
    ['Muda em Rust', ['O quê', 'Onde', 'Em Rust', 'Classes'], linhas(false)],
    ['Comece por estas', ['Classe', 'Depende de'], a.comeco.slice(0, 15).map(c => [ponto(c.nome), c.usa ? q(c.usa, 'classe do mod', 'classes do mod') : 'nenhuma outra do mod'])],
    ['Endereços no código', ['Endereço', 'Classe'], a.urls.slice(0, 40).map(([u, c]) => [u, ponto(c)])],
  ].filter(p => p[2].length);
  const cel = s => String(s).replace(/[\r\n]+/g, ' ').replaceAll('|', '\\|');
  return {
    html: `<h2 style="margin-top:20px">${html(nome)}</h2>${resumo.map(r => `<p>${html(r)}</p>`).join('')}${partes.map(([t, c, l]) => `<h2 style="margin-top:20px">${t}</h2>${tabela(c, l)}`).join('')}`,
    md: `# ${nome}: análise para Rust\n\n${resumo.join('\n\n')}\n${partes.map(([t, c, l]) => `\n## ${t}\n\n| ${c.join(' | ')} |\n|${c.map(() => '---').join('|')}|\n${l.map(x => `| ${x.map(cel).join(' | ')} |`).join('\n')}\n`).join('')}\nFeito pela leitura das classes. Uma chamada encontrada é um indício: confira no código antes de decidir.\n`,
  };
}

if (evento.evento == 'abrir') tela(intro + botoes());
else if (evento.evento == 'analisar') {
  if (!pasta) tela(`${intro}<p role="alert">Abra um mod antes de analisar.</p>${botoes()}`);
  else try {
    const a = analisa(), nome = path.basename(pasta);
    if (!a.C.length) tela(`${intro}<p>${a.ruins.length ? 'Nenhuma classe deste projeto pôde ser lida.' : 'Este projeto não tem classes compiladas. Compile o mod e abra o .jar.'}</p>${botoes()}`);
    else {
      const r = relatorio(a, nome), g = path.join(process.env.JRUST_PASTA, 'Gerados'), arq = path.join(g, nomeArq(nome) + ' - jar-to-rust.md');
      fs.mkdirSync(g, { recursive: true });
      fs.writeFileSync(arq, r.md);
      tela(`${intro}${botoes('Analisar de novo')}${r.html}<p class="dica">Uma chamada encontrada é um indício. Relatório salvo em ${html(arq)}</p>`);
    }
  } catch (e) { tela(`${intro}<p role="alert">Não consegui analisar: ${html(e.message)}</p>${botoes()}`); }
}
