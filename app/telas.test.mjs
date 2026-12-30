// Testes de tela: abre o programa de verdade e usa a janela como uma pessoa, com mouse e teclado.
// Rodar no Windows, dentro de app: npm run interface && npm run telas:montar && npm run telas
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { after, afterEach, before, test } from 'node:test';

const espera = ms => new Promise(r => setTimeout(r, ms));
const base = mkdtempSync(join(tmpdir(), 'jrust-telas-'));
const s = JSON.stringify;
let app, ws, n = 0;
const fila = new Map(), falhas = [];

/* ---------- a janela ---------- */
const cdp = (method, params = {}) => new Promise((sim, nao) => {
  const id = ++n, t = setTimeout(() => nao(new Error('A janela parou de responder em ' + method)), 30000);
  fila.set(id, m => { clearTimeout(t); m.error ? nao(new Error(method + ': ' + m.error.message)) : sim(m.result); });
  ws.send(s({ id, method, params }));
});
const js = async expression => {
  const r = await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
  return r.result.value;
};
const ate = async (oque, expression, seg = 20) => {
  for (const fim = Date.now() + seg * 1000; Date.now() < fim; await espera(100)) {
    const v = await js(expression);
    if (v) return v;
  }
  throw new Error(`Não aconteceu em ${seg} s: ${oque}`);
};
/* o ponto de um elemento, só quando está à vista, ligado e sem nada por cima */
const ponto = (sel, texto) => `(()=>{for(const e of document.querySelectorAll(${s(sel)})){
  if(!e.offsetWidth||e.disabled||${s(texto ?? '')}&&!e.textContent.includes(${s(texto ?? '')}))continue;
  e.scrollIntoView({block:'center',inline:'nearest'});const r=e.getBoundingClientRect(),x=r.x+r.width/2,y=r.y+r.height/2,q=document.elementFromPoint(x,y);
  if(q&&e.contains(q))return{x,y}}return null})()`;
/* o que estava no caminho do clique */
const porque = async sel => '\n' + await js(`(()=>{const E=[...document.querySelectorAll(${s(sel)})],d=document.querySelector('#dlg');return 'Tela: '+cur+', janela '+innerWidth+'x'+innerHeight+(d.open?', caixa aberta: '+d.innerText.slice(0,200):'')+E.slice(0,3).map(e=>{const r=e.getBoundingClientRect(),q=document.elementFromPoint(r.x+r.width/2,r.y+r.height/2);return '\\n'+e.outerHTML.slice(0,150)+' em '+[r.x,r.y,r.width,r.height].map(Math.round)+(e.disabled?', desligado':'')+', por cima: '+(q?.outerHTML.slice(0,150)??'nada')}).join('')})()`);
const clica = async (sel, texto, seg) => {
  const p = await ate(`dar para clicar em ${sel} ${texto ?? ''}`, ponto(sel, texto), seg).catch(async e => { e.message += await porque(sel); throw e; });
  for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) await cdp('Input.dispatchMouseEvent', { type, ...p, button: type == 'mouseMoved' ? 'none' : 'left', clickCount: type == 'mouseMoved' ? 0 : 1 });
};
const tecla = async (key, code, vk, modifiers = 0) => {
  for (const type of ['rawKeyDown', 'keyUp']) await cdp('Input.dispatchKeyEvent', { type, key, code, windowsVirtualKeyCode: vk, modifiers });
};
const CTRL = 2;
/* troca o texto inteiro de um campo */
const escreve = async (sel, texto) => {
  await clica(sel);
  await tecla('a', 'KeyA', 65, CTRL);
  // no WebView2 o Ctrl+A de fora nem sempre seleciona; garante que só o texto novo fique
  await js(`document.querySelector(${s(sel)}).select()`);
  await cdp('Input.insertText', { text: texto });
};
const vejo = (texto, seg, onde = 'body') => ate(`aparecer "${texto}"`, `!!document.querySelector(${s(onde)})?.innerText.includes(${s(texto)})`, seg);
const menu = async (tela, texto) => { await clica(`#painel [data-go="${tela}"]`, texto); await ate('abrir ' + tela, `cur==${s(tela)}`); };
const abreArquivo = async caminho => {
  await escreve('#prq', caminho.split('/').pop());
  await clica(`#prl [data-pra="${caminho}"]`);
  await ate(caminho + ' abrir', `PR.s==${s(caminho)}&&!PR.lendo&&!!PR.c`);
};
/* o Rust chama soltou() com os caminhos quando alguém arrasta arquivos do Explorador */
const arrasta = async (caminho, nome) => { await js(`void soltou([${s(caminho)}])`); await vejo(nome, 30, '#topo .proj'); };

/* ---------- os mods ---------- */
const poe = (pasta, arquivos) => { for (const [c, t] of Object.entries(arquivos)) { mkdirSync(dirname(join(pasta, c)), { recursive: true }); writeFileSync(join(pasta, c), t); } };
const fabric = (id, name) => s({ schemaVersion: 1, id, version: '1.0.0', name, license: 'MIT', depends: { minecraft: '26.3' } });
const jar = (nome, recursos, classes) => {
  const fonte = join(base, nome + '-fonte'), fora = join(base, nome + '-pacote'), pronto = join(base, nome + '.jar');
  poe(fora, recursos);
  poe(fonte, classes);
  execFileSync('javac', ['-d', fora, ...Object.keys(classes).map(c => join(fonte, c))], { stdio: 'inherit' });
  execFileSync('jar', ['cf', pronto, '-C', fora, '.'], { stdio: 'inherit' });
  return pronto;
};
/* classes que movem o modelo pelo código, com os nomes que o Minecraft usa */
const animadas = p => ({
  [p + '/ModelPart.java']: `package ${p}; public class ModelPart { public float xRot; }`,
  [p + '/GolemModel.java']: `package ${p}; public class GolemModel { ModelPart braco = new ModelPart(); public void setupAnim(float t) { braco.xRot = t * 2; } }`,
});
const mods = {};

before(async () => {
  mods.exemplo = jar('exemplo', {
    'fabric.mod.json': fabric('exemplo', 'Mod de Exemplo'),
    'assets/exemplo/lang/en_us.json': '{\n  "item.exemplo.pedra": "Stone"\n}\n',
  }, {
    'exemplo/Conta.java': `package exemplo; public class Conta { private int total; public Conta(int i) { total = i; }
      public int soma(int[] v) { for (int x : v) { if (x % 2 == 0) { total += x; } } return total; } }`,
  });
  mods.codigo = jar('codigo', { 'fabric.mod.json': fabric('codigo', 'Anima no Codigo') }, animadas('codigo'));
  mods.modelo = jar('modelo', {
    'fabric.mod.json': fabric('modelo', 'Anima com Modelo'),
    'assets/modelo/geo/bicho.geo.json': s({ format_version: '1.12.0', 'minecraft:geometry': [{ description: { identifier: 'geometry.bicho', texture_width: 16, texture_height: 16 }, bones: [{ name: 'corpo', pivot: [0, 0, 0], cubes: [{ origin: [-4, 0, -4], size: [8, 8, 8], uv: [0, 0] }] }] }] }),
    'assets/modelo/animations/bicho.animation.json': s({ format_version: '1.8.0', animations: { andar: { loop: true, animation_length: 1, bones: { corpo: { rotation: { '0.0': [0, 0, 0], '1.0': [0, 90, 0] } } } } } }),
  }, animadas('modelo'));
  mods.cargo = join(base, 'projeto-cargo');
  poe(mods.cargo, {
    'Cargo.toml': '[package]\nname = "projeto-cargo"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n',
    'src/main.rs': 'fn main() {\n    let x: i32 = "a";\n}\n',
  });

  mkdirSync('telas', { recursive: true });
  // sem internet para o programa: o aviso de versão nova depende do que está publicado e abriria no meio dos testes
  app = spawn(join('src-tauri', 'target', 'debug', 'jrust-studio.exe'), { stdio: 'inherit', env: { ...process.env, JRUST_RAIZ: join(base, 'JRUST teste'), WEBVIEW2_USER_DATA_FOLDER: join(base, 'webview'), HTTPS_PROXY: 'http://127.0.0.1:9', ALL_PROXY: 'http://127.0.0.1:9' } });
  let alvo;
  for (let i = 0; i < 60 && !alvo; i++) {
    await espera(1000);
    alvo = await fetch('http://127.0.0.1:9222/json').then(r => r.json()).then(l => l.find(t => t.type == 'page' && /^(https?:\/\/tauri\.localhost|tauri:)/.test(t.url))).catch(() => null);
  }
  assert.ok(alvo, 'A janela do app não abriu');
  ws = new WebSocket(alvo.webSocketDebuggerUrl);
  await new Promise((sim, nao) => { ws.onopen = sim; ws.onerror = nao; });
  ws.onmessage = e => {
    const m = JSON.parse(e.data);
    if (m.id) { fila.get(m.id)?.(m); fila.delete(m.id); }
    if (m.method == 'Runtime.exceptionThrown') falhas.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
  };
  await cdp('Runtime.enable');
});

after(() => {
  ws?.close();
  app?.kill();
  try { rmSync(base, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); } catch {}
});

afterEach(async t => {
  if (ws) {
    const { data } = await cdp('Page.captureScreenshot', { format: 'jpeg', quality: 40 });
    // o endereço dos artefatos nem sempre abre: a tela da falha vai também no registro
    if (!t.passed) console.log('TELA ' + t.name + ' ' + data);
    writeFileSync(join('telas', t.name.replace(/[^\p{L}\d]+/gu, '-') + '.jpg'), Buffer.from(data, 'base64'));
  }
  assert.deepEqual(falhas.splice(0), [], 'a interface não pode ter erros');
});

/* ---------- os fluxos ---------- */
test('abre sem login e mostra os projetos', async () => {
  await ate('a interface carregar', `typeof GHI=='function'&&typeof V=='object'`, 60);
  await clica('[data-lgsem]', 'Começar sem login');
  await clica('[data-vis="-1"]', 'Pular');
  await vejo('Projetos', 10, '#main');
  await vejo('Novo projeto', 10, '#main');
});

test('abre um mod .jar', async () => {
  await arrasta(mods.exemplo, 'Mod de Exemplo');
  await abreArquivo('exemplo/Conta.class');
  await vejo('soma', 60, '.palco');
});

test('edita um arquivo e salva no disco sem mudar o pacote original', async () => {
  const antes = readFileSync(mods.exemplo), arq = 'assets/exemplo/lang/en_us.json';
  await abreArquivo(arq);
  await clica('[data-mdp="cod"]', 'Código');
  await escreve('#prtx', '{\n  "item.exemplo.pedra": "Pedra ção"\n}\n');
  await vejo('Não salvo', 5, '#prs');
  await tecla('s', 'KeyS', 83, CTRL);
  await ate('salvar', `document.querySelector('#prs').textContent=='Salvo'`);
  assert.equal(readFileSync(join(await js('PR.a.pasta'), arq), 'utf8'), '{\n  "item.exemplo.pedra": "Pedra ção"\n}\n');
  assert.ok(antes.equals(readFileSync(mods.exemplo)), 'o .jar original mudou');
  await clica('[data-mdp="vis"]', 'Campos');
  assert.equal(await js(`document.querySelector('.cjs input').value`), 'Pedra ção');
});

test('converte o Java do mod para Rust', async () => {
  await clica('#topo [data-mode="rust"]');
  await menu('converter');
  await clica('[data-rsg]', 'Converter para Rust', 60);
  await vejo('Código convertido para Rust', 400, '#dlg');
  await clica('#dlg [data-dx]', 'Fechar');
  await vejo('Classe convertida', 10, '#main');
  const rust = await js(`document.querySelector('#crr').innerText`);
  assert.match(rust, /fn soma/);
  assert.doesNotMatch(rust, /todo!/, 'a tela mostra o rascunho, não o código convertido');
});

test('compila um projeto, aponta o erro e compila depois da correção', async () => {
  await arrasta(mods.cargo, 'projeto-cargo');
  await clica('#topo [data-cpl]', 'Compilar');
  await clica('#dlg [data-cpk]', 'Compilar');
  await vejo('Não compilou: 1 erro', 180, '#cpn');
  await clica('#cpn [data-cpe]', 'main.rs:2');
  await ate('o erro abrir o arquivo', `PR.s=='src/main.rs'&&document.querySelector('#prlc')?.textContent.startsWith('Ln 2')`);
  await escreve('#prtx', 'fn main() {}\n');
  await clica('#topo [data-cpl]', 'Compilar');
  await vejo('Compilou em', 180, '#cpn');
  assert.equal(readFileSync(join(await js('PR.a.pasta'), 'src/main.rs'), 'utf8'), 'fn main() {}\n');
});

test('GitHub pede login e não finge que entrou', async () => {
  await menu('github');
  await clica('#main [data-entrar]', 'Entrar com GitHub');
  await vejo('Continuar com GitHub', 10, '#login');
  await clica('[data-lgsem]');
  await ate('o login fechar', `document.querySelector('#login').hidden`);
  await clica('[data-pfm]');
  await vejo('Não conectado ao GitHub', 10, '#pfm');
  await tecla('Escape', 'Escape', 27);
  assert.equal(await js(`!!document.querySelector('[data-ghreal],[data-sair]')`), false);
});

test('troca o idioma em todas as telas e volta', async () => {
  const troca = async v => {
    await js(`(()=>{const e=document.querySelector('#idi');e.value=${s(v)};for(const q of['input','change'])e.dispatchEvent(new Event(q,{bubbles:true}))})()`);
  };
  await menu('ajustes');
  await troca('en');
  await vejo('Settings', 5, '#painel');
  await menu('inicio');
  await vejo('New project', 5, '#main');
  await menu('github');
  await vejo('Sign in with GitHub', 5, '#main');
  await menu('ajustes');
  await troca('pt');
  await menu('github');
  await vejo('Entrar com GitHub', 5, '#main');
});

/* este teste falhava às vezes nos scripts antigos, sem causa conhecida: por isso as 20 voltas */
test('lista as classes animadas 20 vezes seguidas', async () => {
  await arrasta(mods.modelo, 'Anima com Modelo');
  await arrasta(mods.codigo, 'Anima no Codigo');
  const abre = async nome => { await menu('inicio'); await clica('[data-abp]', nome); await vejo(nome, 20, '#topo .proj'); await menu('animacoes'); };
  for (let i = 1; i <= 20; i++) {
    try {
      await abre('Anima com Modelo');
      await vejo('GolemModel', 10, '#arl');
      await ate('o modelo aparecer', `!!document.querySelector('#ar')&&AR.d?.B?.length==1&&!!AR.d.cl?.andar`, 10);
      await abre('Anima no Codigo');
      await ate('a classe aparecer', `[...document.querySelectorAll('#main [data-ara]')].map(e=>e.textContent)=='GolemModel.class'`, 10);
    } catch (e) { throw new Error(`Volta ${i} de 20: ${e.message}\n${await js(`JSON.stringify({cur,id:PR.a?.id,v:PR.v,oculta:document.hidden,ar:{id:AR.id,L:AR.L,Lk:AR.Lk,s:AR.s,lendo:AR.lendo,erros:AR.d?.erros},aviso:document.querySelector('#toast').textContent})`)}`); }
  }
  await clica('#main [data-ara]', 'GolemModel');
  await vejo('setupAnim', 60, '.palco');
});
