// Usa a janela do app instalado: abre um mod, converte para Rust, compila um projeto e guarda as telas.
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const espera = ms => new Promise(r => setTimeout(r, ms));
const confere = (ok, oque) => { if (!ok) throw new Error('Falhou: ' + oque); console.log('ok  ' + oque); };
const base = join(process.env.RUNNER_TEMP, 'mods');

let alvo;
for (let i = 0; i < 60 && !alvo; i++) {
  await espera(1000);
  alvo = await fetch('http://127.0.0.1:9222/json').then(r => r.json()).then(l => l.find(t => t.type == 'page')).catch(() => null);
}
if (!alvo) throw new Error('A janela do app não abriu');
const ws = new WebSocket(alvo.webSocketDebuggerUrl);
await new Promise((sim, nao) => { ws.onopen = sim; ws.onerror = nao; });
let n = 0;
const fila = new Map(), falhas = [];
ws.onmessage = e => {
  const m = JSON.parse(e.data);
  if (m.id) { fila.get(m.id)(m); fila.delete(m.id); }
  if (m.method == 'Runtime.exceptionThrown') falhas.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
};
const cdp = (method, params = {}) => new Promise(r => { fila.set(++n, r); ws.send(JSON.stringify({ id: n, method, params })); });
const js = async expression => {
  const { result: r } = await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
  return r.result.value;
};
const ate = async (oque, expression, s = 60) => {
  for (let i = 0; i < s * 2; i++) { if (await js(expression)) return confere(true, oque); await espera(500); }
  await tela('falha');
  throw new Error('Não aconteceu: ' + oque);
};
const tela = async nome => {
  const { result } = await cdp('Page.captureScreenshot', { format: 'jpeg', quality: 60 });
  writeFileSync(join('telas', nome + '.jpg'), Buffer.from(result.data, 'base64'));
  console.log('TELA ' + nome + ' ' + result.data);
};
await cdp('Runtime.enable');
await ate('a interface carregou', `typeof GHI == 'function' && typeof V == 'object'`);

// vídeos e fotos ficam em arquivos ao lado da página, e a segurança do app precisa deixar abrir
await ate('o vídeo da entrada abriu', `$$('#lgv video').length==2&&$$('#lgv video').every(v=>v.readyState>=2)`);
for (const f of ['estrada', 'lago', 'costa', 'padrao']) confere(await js(`poeFundo('${f}')`), 'o fundo ' + f + ' abre');

// a versão que a tela mostra
await js(`go('ajustes')`);
confere((await js(`document.body.innerText`)).includes('Versão ' + process.env.VERSAO), 'Ajustes mostra a versão ' + process.env.VERSAO);
await tela('ajustes');
const up = await js(`GHI('up_ve',{beta:false}).then(r=>JSON.stringify(r),e=>'erro: '+e)`);
console.log('Atualizações:', up);
if (process.env.VERSAO.includes('-')) {
  // como quem baixou a Beta à mão: canal guardado como Estável, sem nunca ter escolhido
  // consulta e leitura juntas: a procura automática ao abrir pode começar entre duas chamadas
  const canal = JSON.parse(await js(`AT.beta=0;AT.escolheu=0;gravaA();verUp().then(()=>JSON.stringify({beta:AT.beta,st:UP.st,volta:!!UP.p?.volta,erro:UP.erro}))`));
  console.log('Canal:', canal);
  confere(canal.beta == 1 && canal.st == 'atual' && !canal.volta, 'quem instala a Beta fica no canal Beta, sem oferta de voltar');
}

// um mod Java pequeno, com lógica e uma textura
const mod = join(base, 'mod'), fora = join(base, 'saida');
mkdirSync(join(mod, 'exemplo'), { recursive: true });
mkdirSync(join(fora, 'assets/exemplo/lang'), { recursive: true });
writeFileSync(join(mod, 'exemplo/Conta.java'), `package exemplo;
public class Conta {
    private int total;
    public Conta(int inicio) { this.total = inicio; }
    public int soma(int[] v) { for (int x : v) { if (x % 2 == 0) { total += x; } } return total; }
    public static String nome(String a) { return a.trim() + "!"; }
}`);
writeFileSync(join(fora, 'fabric.mod.json'), JSON.stringify({ schemaVersion: 1, id: 'exemplo', version: '1.0.0', name: 'Exemplo', license: 'MIT', depends: { minecraft: '26.3' } }));
writeFileSync(join(fora, 'assets/exemplo/lang/en_us.json'), '{"item.exemplo.pedra":"Stone"}');
mkdirSync(join(fora, 'assets/exemplo/models/item'), { recursive: true });
writeFileSync(join(fora, 'assets/exemplo/models/item/pedra.json'), '{"parent":"minecraft:item/generated","textures":{"layer0":"minecraft:item/stick"}}');
execFileSync('javac', ['-d', fora, join(mod, 'exemplo/Conta.java')], { stdio: 'inherit' });
const jar = join(base, 'exemplo-1.0.0.jar');
execFileSync('jar', ['cf', jar, '-C', fora, '.'], { stdio: 'inherit' });

// do mesmo jeito que arrastar o arquivo para a janela
await js(`void soltou([${JSON.stringify(jar)}])`);
await ate('o .jar abriu', `!!PR.a?.itens?.some(i=>i.c.endsWith('Conta.class'))`);
await js(`document.querySelector('#topo [data-mode="rust"]').click(); go('converter')`);
await ate('o botão Converter para Rust apareceu', `!!document.querySelector('[data-rsg]')`);
await ate('o Java da classe apareceu', `(CR.j||'').includes('soma')`);
await js(`document.querySelector('[data-rsg]').click()`);
await ate('a conversão terminou', `!!CR.r`, 400);
const r = JSON.parse(await js(`JSON.stringify({toda:CR.r.toda,parte:CR.r.parte,nada:CR.r.nada,codigo:CR.r.codigo})`));
console.log(r);
confere(r.toda == 1 && r.nada == 0 && Object.values(r.codigo).join('').includes('fn soma'), 'a classe foi convertida inteira');
await espera(1000);
await tela('convertido');

const hm = JSON.parse(await js(`GHI('pr_hmod',{id:PR.a.id}).then(r=>JSON.stringify(r))`));
console.log('.hmod:', hm.nome, hm.recursos, hm.fora);
confere(hm.arquivo && hm.recursos > 0, 'o .hmod foi gerado com os recursos');

// um projeto com Cargo: primeiro com erro, depois certo
const cr = join(base, 'projeto-cargo');
mkdirSync(join(cr, 'src'), { recursive: true });
writeFileSync(join(cr, 'Cargo.toml'), '[package]\nname = "projeto-cargo"\nversion = "0.1.0"\nedition = "2021"\n');
writeFileSync(join(cr, 'src/main.rs'), 'fn main() {\n    let x: i32 = "a";\n}\n');
const compila = async () => {
  await js(`GHI('cp_abre',{id:PR.a.id}).then(()=>1)`);
  for (let i = 0; i < 240; i++) {
    const v = JSON.parse(await js(`GHI('cp_ve',{id:PR.a.id,de:0}).then(r=>JSON.stringify(r))`));
    if (!v.aberto) return v;
    await espera(500);
  }
  throw new Error('A compilação não terminou');
};
await js(`void importaF(${JSON.stringify(cr)})`);
await ate('o projeto Cargo foi importado', `PR.a?.id?.includes('projeto-cargo')`);
let c = await compila();
confere(c.codigo != 0 && c.erros.some(e => JSON.stringify(e).includes('main.rs')), 'o erro aponta o arquivo');
const pasta = await js(`PR.a.pasta`);
writeFileSync(join(pasta, 'src/main.rs'), 'fn main() {}\n');
c = await compila();
confere(c.codigo == 0, 'o projeto corrigido compilou');
await js(`document.querySelector('#dlg')?.close?.(); go('modr')`);
await espera(800);
await tela('projeto');

// as notas ficam na pasta de cada projeto e não passam de um para o outro
await js(`go('notas'); $('#ntx').value='nota do projeto Cargo'; $('#ntx').dispatchEvent(new Event('input',{bubbles:true}))`);
const outro = await js(`GHI('pr_lista').then(l=>{PR.l=l;return l.projetos.find(p=>p.id!=PR.a.id).id})`);
await js(`void abreP(achaP(${JSON.stringify(outro)}))`);
await ate('o outro projeto abriu', `PR.a?.id==${JSON.stringify(outro)}&&dados?.id==PR.a.id`);
confere(JSON.parse(readFileSync(join(pasta, '.jrust/notas.json'), 'utf8')).n[0].x == 'nota do projeto Cargo', 'trocar de projeto gravou a nota na pasta');
confere(await js(`!NT.some(x=>x.x.includes('Cargo'))`), 'a nota não apareceu no outro projeto');

// os plugins que vêm com o app
await js(`tab.plu=1; go('plugins')`);
confere(await js(`$$('[data-prn]').length`) == 2, 'os dois plugins prontos aparecem');
await js(`$('[data-prn="jar-to-rust"]').click()`);
await ate('o jar-to-rust foi instalado desligado', `PLR.some(p=>p.id=='jar-to-rust'&&!p.on)`);
await tela('plugins');

confere(!falhas.length, 'nenhum erro na interface ' + falhas.join('\n'));
ws.close();
