// Testes dos plugins que vêm com o JRUST. Rodam o programa do plugin como o app roda: evento na entrada, ações na saída.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createRequire } from 'node:module';

const fonte = join(import.meta.dirname, 'src-tauri/plugins');
const { leZip, classe, simbolos } = createRequire(import.meta.url)(join(fonte, 'comum/pacote.js'));

const nova = () => mkdtempSync(join(tmpdir(), 'jrust-pl-'));
/** Monta a pasta do plugin do mesmo jeito que o app: os arquivos dele mais o pacote.js. */
function instala(id) {
  const p = nova();
  cpSync(join(fonte, id), p, { recursive: true });
  cpSync(join(fonte, 'comum/pacote.js'), join(p, 'pacote.js'));
  return p;
}
function roda(plugin, evento, projeto, raiz = nova()) {
  const env = { ...process.env, JRUST_PASTA: raiz };
  delete env.JRUST_PROJETO;
  if (projeto) env.JRUST_PROJETO = projeto;
  const r = spawnSync(process.execPath, ['main.js'], { cwd: plugin, input: JSON.stringify({ evento }) + '\n', env, encoding: 'utf8' });
  assert.equal(r.status, 0, r.stderr);
  return { raiz, acoes: r.stdout.trim().split('\n').filter(Boolean).map(l => JSON.parse(l)) };
}
const tela = r => r.acoes.find(a => a.tipo == 'tela').html;

/** Um projeto como o JRUST deixa no disco: classes só no pacote, o resto também na pasta. */
function projeto(java, soltos = {}, nome = 'Mod <b>x') {
  const t = nova(), src = join(t, 'src'), out = join(t, 'out'), p = join(t, process.platform == 'win32' ? 'Mod' : nome);
  for (const [n, c] of Object.entries(java)) { mkdirSync(join(src, n, '..'), { recursive: true }); writeFileSync(join(src, n), c); }
  mkdirSync(out);
  execFileSync('javac', ['--release', '17', '-d', out, ...Object.keys(java).map(n => join(src, n))]);
  mkdirSync(join(p, '.jrust'), { recursive: true });
  for (const [n, c] of Object.entries(soltos)) for (const b of [out, p]) { mkdirSync(join(b, n, '..'), { recursive: true }); writeFileSync(join(b, n), c); }
  execFileSync('jar', ['cf', join(p, '.jrust/original.jar'), '-C', out, '.']);
  writeFileSync(join(p, '.jrust/projeto.json'), JSON.stringify({ pacote: 'original.jar', sha: '', extraidos: Object.keys(soltos) }));
  return p;
}
const exemplo = () => projeto({
  'ex/Conta.java': 'package ex; public class Conta { public static int soma(int a, int b) { return a + b; } }',
  'ex/Sorte.java': 'package ex; public class Sorte { int x = new java.util.Random(7).nextInt(9); String u = "https://exemplo.com/a?<i>"; Class<?> c() throws Exception { return Class.forName("ex.Conta"); } }',
  'ex/Nativa.java': 'package ex; public class Nativa { public static native int le_a(String s, int[] v); static { System.loadLibrary("n"); } }',
}, { 'fabric.mod.json': '{"id":"ex"}', 'natives/n.dll': 'não é uma dll' });

test('o leitor de zip devolve os arquivos do pacote', () => {
  const z = leZip(readFileSync(join(exemplo(), '.jrust/original.jar')));
  assert.equal(z.find(e => e.n == 'fabric.mod.json').le().toString(), '{"id":"ex"}');
  assert.ok(z.some(e => e.n == 'ex/Conta.class'));
  assert.throws(() => leZip(Buffer.from('isto não é um zip')), /defeito/);
});

test('o leitor de classe acha nomes, textos, chamadas e métodos nativos', () => {
  const z = leZip(readFileSync(join(exemplo(), '.jrust/original.jar')));
  const n = classe(z.find(e => e.n == 'ex/Nativa.class').le());
  assert.deepEqual([n.nome, n.java, n.nativos], ['ex/Nativa', 17, [['le_a', '(Ljava/lang/String;[I)I']]]);
  assert.ok(n.refs.includes('java/lang/System.loadLibrary'));
  assert.ok(classe(z.find(e => e.n == 'ex/Sorte.class').le()).textos.includes('https://exemplo.com/a?<i>'));
  assert.throws(() => classe(Buffer.from('nada')), /classe/);
});

test('uma interface não entra em "Comece por estas"', () => {
  const p = projeto({ 'ex/Contrato.java': 'package ex; public interface Contrato { int x(); }', 'ex/Conta.java': 'package ex; public class Conta { int d(int a) { return a * 2; } }' });
  const h = tela(roda(instala('jar-to-rust'), 'analisar', p)).split('Comece por estas')[1];
  assert.ok(h.includes('ex.Conta') && !h.includes('ex.Contrato'));
});

test('conta a dependência que só aparece no tipo de um campo ou de um método', () => {
  const p = projeto({ 'ex/Base.java': 'package ex; public class Base { int d(int a) { return a * 2; } }', 'ex/Campo.java': 'package ex; public class Campo { Base b; int d(int a) { return a * 3; } }', 'ex/Metodo.java': 'package ex; public class Metodo { Base[] d(Base a) { return null; } }' });
  const h = tela(roda(instala('jar-to-rust'), 'analisar', p)).split('Comece por estas')[1];
  assert.equal(h.match(/1 classe do mod/g).length, 2);
  assert.equal(h.match(/nenhuma outra do mod/g).length, 1);
});

test('avisa quando a ficha do projeto não abre, em vez de dizer que não há classes', () => {
  const p = exemplo();
  writeFileSync(join(p, '.jrust/projeto.json'), '{');
  const h = tela(roda(instala('jar-to-rust'), 'analisar', p));
  assert.match(h, /projeto\.json não abre/);
});

test('analisar de novo não troca os relatórios anteriores', () => {
  const p = exemplo(), raiz = nova();
  for (const pl of [instala('jar-to-rust'), comRea(instala('rea'), `console.log(JSON.stringify({normalized_result:{exports:[],imports:[]}}))`)]) {
    roda(pl, 'analisar', p, raiz);
    const g = join(raiz, 'Gerados'), n = readdirSync(g).at(-1), a = existsSync(join(g, n, 'exports-1.json')) ? join(g, n, 'exports-1.json') : join(g, n);
    writeFileSync(a, 'minha anotação');
    roda(pl, 'analisar', p, raiz);
    assert.equal(readFileSync(a, 'utf8'), 'minha anotação');
  }
  assert.equal(readdirSync(join(raiz, 'Gerados')).length, 4);
});

test('os símbolos seguem a regra de nomes do JNI', () => {
  assert.deepEqual(simbolos('ex/Nativa', 'le_a', '(Ljava/lang/String;[I)I'), ['Java_ex_Nativa_le_1a', 'Java_ex_Nativa_le_1a__Ljava_lang_String_2_3I']);
  assert.equal(simbolos('a/Ação', 'x', '()V')[0], 'Java_a_A_000e7_000e3o_x');
});

test('jar-to-rust sem mod aberto pede um mod e não inventa análise', () => {
  const pl = instala('jar-to-rust');
  assert.match(tela(roda(pl, 'abrir')), /data-pev="analisar"/);
  const r = roda(pl, 'analisar');
  assert.match(tela(r), /Abra um mod/);
  assert.ok(!existsSync(join(r.raiz, 'Gerados')));
});

test('jar-to-rust analisa o mod, escapa o que vem dele e salva o relatório', () => {
  const p = exemplo(), r = roda(instala('jar-to-rust'), 'analisar', p), h = tela(r);
  assert.match(h, /3 classes/);
  assert.match(h, /Java 17/);
  assert.match(h, /java\.util\.Random/);
  assert.match(h, /Reflexão/);
  assert.match(h, /Código nativo/);
  assert.match(h, /ex\.Conta/);
  assert.ok(h.includes('https://exemplo.com/a?&lt;i&gt;') && !h.includes('a?<i>') && !h.includes('<b>x'));
  const md = readdirSync(join(r.raiz, 'Gerados'));
  assert.equal(md.length, 1);
  assert.match(readFileSync(join(r.raiz, 'Gerados', md[0]), 'utf8'), /java\.util\.Random/);
});

test('jar-to-rust diz que não há classes quando o projeto só tem código-fonte', () => {
  const t = nova();
  writeFileSync(join(t, 'A.java'), 'class A {}');
  assert.match(tela(roda(instala('jar-to-rust'), 'analisar', t)), /não tem classes compiladas/);
});

// Aqui a pasta é importada diretamente, sem copiar o pacote.js dos plugins embutidos.
function revisao(p) {
  const raiz = nova(), plugin = join(fonte, 'rust-no-copyright');
  const manifesto = JSON.parse(readFileSync(join(plugin, 'plugin.json')));
  assert.equal(manifesto.linguagem, 'Python');
  assert.deepEqual(manifesto.partes, ['tela']);
  function evento(evento, sessao = '', versao = '') {
    const env = { ...process.env, JRUST_PASTA: raiz, JRUST_PROJETO: p ?? '' };
    return JSON.parse(execFileSync('python', ['-X', 'utf8', 'main.py'], {
      cwd: plugin, env, input: JSON.stringify({ evento, sessao, versao }), encoding: 'utf8'
    }));
  }
  const h = evento('analisar').html;
  const sessao = h.match(/data-sessao="(rust-no-copyright-[a-z0-9_]+)"/)?.[1];
  const dir = join(raiz, 'Gerados', sessao || '');
  const executar = (acao, v) => evento(acao, sessao, v);
  function prever({ nomes = {}, textos = {}, readme = null }) {
    writeFileSync(join(dir, 'plano.json'), JSON.stringify({ nomes, textos, readme }));
    return executar('prever').html;
  }
  return { h, dir, prever, executar, ler: nome => JSON.parse(readFileSync(join(dir, nome))) };
}
const versaoPrevia = h => {
  assert.match(h, /data-pev="gerar"/);
  return h.match(/data-versao="([a-f0-9]{64})"/)[1];
};

test('rust-no-copyright renomeia classes, referências, JSON e README em cópia lida pelo jar-to-rust', () => {
  const p = projeto({
    'ex/Velho.java': 'package ex; public class Velho { static class Dentro {} public String nome(){ return "Copyright Ana\\0\\ud83d\\ude80"; } }',
    'ex/Inicio.java': 'package ex; public class Inicio { static Velho eco(Velho v){ return v; } public static void main(String[] args) throws Exception { Class.forName("ex.Velho$Dentro"); String s=eco(new Velho()).nome(); System.out.print(s.startsWith("Copyright Bia") && s.endsWith("\\0\\ud83d\\ude80") ? "ok" : "erro"); } }'
  }, { 'Velho.json': '{"classe":"ex.Velho"}', 'README.md': 'Texto antigo', LICENSE: 'Própria' });
  const original = join(p, '.jrust/original.jar'), antes = readFileSync(original);
  writeFileSync(join(p, 'Velho.json'), '{"classe":"ex.Velho","authors":["Ana"],"license":"MIT","url":"https://site/<b>"}');
  const r = revisao(p);
  assert.match(r.h, /Autoria/);
  assert.match(r.h, /Direitos/);
  assert.match(r.h, /Licença/);
  assert.match(r.h, /site\/&lt;b&gt;/);
  assert.ok(r.ler('relatorio.json').arquivos.some(f => f.apis?.includes('java/lang/Class.forName')));
  const v = versaoPrevia(r.prever({ nomes: { Velho: 'Atualizado' }, textos: { Ana: 'Bia' }, readme: '# Novo' }));
  const h = r.executar('gerar', v).html;
  assert.match(h, /Cópia criada/);
  const a = r.executar('abrirjar', h.match(/data-versao="(copia-\w+)"/)[1]);
  assert.equal(a.tipo, 'pacote');
  const zip = leZip(readFileSync(a.caminho)), ler = n => zip.find(e => e.n == n).le().toString();
  assert.equal(ler('README.md'), '# Novo');
  assert.equal(ler('LICENSE'), 'Própria');
  assert.deepEqual(JSON.parse(ler('Atualizado.json')).authors, ['Bia']);
  assert.equal(JSON.parse(ler('Atualizado.json')).classe, 'ex.Atualizado');
  assert.ok(!zip.some(f => f.n.includes('Velho')));
  assert.equal(execFileSync('java', ['-cp', a.caminho, 'ex.Inicio'], { encoding: 'utf8' }), 'ok');
  assert.deepEqual(readFileSync(original), antes);
  assert.equal(readFileSync(join(p, 'README.md'), 'utf8'), 'Texto antigo');
  const copia = nova();
  mkdirSync(join(copia, '.jrust'));
  cpSync(a.caminho, join(copia, '.jrust/original.jar'));
  writeFileSync(join(copia, '.jrust/projeto.json'), JSON.stringify({ pacote: 'original.jar', extraidos: [] }));
  assert.match(tela(roda(instala('jar-to-rust'), 'analisar', copia)), /3 classes/);
});

test('rust-no-copyright confere a prévia e compila a cópia Rust com a nova referência', () => {
  const p = nova();
  writeFileSync(join(p, 'lib.rs'), '// SPDX-License-Identifier: MIT\npub mod antigo;\n');
  writeFileSync(join(p, 'antigo.rs'), 'pub fn dobro(a: i32) -> i32 { a * 2 }');
  writeFileSync(join(p, 'Cargo.toml'), '[package]\nname="antigo"\nlicense="MIT"\nauthors=["Ana"]\n');
  writeFileSync(join(p, 'som.bin'), Buffer.from([0, 1, 2]));
  const r = revisao(p);
  assert.match(r.h, /SPDX/);
  assert.match(r.h, /leitura parcial/);
  const v = versaoPrevia(r.prever({ nomes: { antigo: 'novo' } }));
  const outro = versaoPrevia(r.prever({ nomes: { antigo: 'segundo' }, textos: { Ana: '', MIT: 'Apache-2.0' } }));
  assert.match(r.executar('gerar', v).html, /mudou/);
  assert.match(r.executar('gerar', outro).html, /Cópia criada/);
  const destino = join(r.dir, readdirSync(r.dir).find(n => n.startsWith('copia-')), 'fontes');
  assert.deepEqual(readFileSync(join(destino, 'som.bin')), Buffer.from([0, 1, 2]));
  assert.ok(existsSync(join(destino, 'segundo.rs')));
  assert.match(readFileSync(join(destino, 'Cargo.toml'), 'utf8'), /license="Apache-2.0"\nauthors=\[""\]/);
  assert.match(readFileSync(join(destino, 'lib.rs'), 'utf8'), /SPDX-License-Identifier: Apache-2.0/);
  execFileSync('rustc', ['--crate-type=lib', '--emit=metadata', 'lib.rs', '--out-dir', r.dir], { cwd: destino });
  writeFileSync(join(p, 'lib.rs'), 'pub mod mudou;');
  assert.match(r.executar('gerar', outro).html, /mudou desde a análise/);
  assert.equal(readdirSync(r.dir).filter(n => n.startsWith('copia-')).length, 1);
});

test('rust-no-copyright sinaliza falta de projeto, assinaturas, classes inválidas e conflitos', () => {
  assert.match(revisao().h, /Abra um JAR/);
  const p = nova();
  writeFileSync(join(p, 'antes.json'), '{"a":"b","c":"d"}');
  writeFileSync(join(p, 'depois.json'), '{}');
  const r = revisao(p);
  assert.match(r.prever({ nomes: { antes: 'depois' } }), /Colisão/);
  assert.match(r.prever({ nomes: { antes: 'DEPOIS' } }), /Colisão/);
  assert.match(r.prever({ textos: { a: 'c' } }), /repetida/);
  assert.match(r.prever({ nomes: { antes: '../fora' } }), /inválido/);
  assert.match(r.prever({}), /Nenhuma mudança/);
  writeFileSync(join(p, 'M.class'), 'inválido');
  mkdirSync(join(p, 'META-INF'));
  writeFileSync(join(p, 'META-INF/TEST.SF'), 'assinatura de teste');
  const bloqueado = revisao(p);
  assert.match(bloqueado.h, /Pacote assinado/);
  assert.match(bloqueado.h, /classe ilegível/);
  assert.doesNotMatch(bloqueado.h, /data-pev="gerar"/);
});

test('rust-no-copyright examina JAR interno sem alterá-lo e reconhece campos JSON com escapes', () => {
  const p = nova(), d = nova(), interno = join(p, 'lib.jar');
  writeFileSync(join(d, 'NOTICE'), 'Copyright Ana');
  execFileSync('jar', ['cf', interno, '-C', d, '.']);
  writeFileSync(join(p, 'dados.json'), '{"\\u0061uthors": [\n"\\u0041na"\n]}');
  writeFileSync(join(p, 'ajuda.lang'), 'Equipe = Ana');
  const r = revisao(p);
  assert.match(r.h, /lib.jar!\/NOTICE/);
  assert.ok(r.ler('relatorio.json').ocorrencias.some(([tipo, n]) => tipo == 'Menção a autor' && n == 'ajuda.lang'));
  assert.ok(r.ler('relatorio.json').ocorrencias.some(([tipo, n, _, s]) => tipo == 'Autoria' && n == 'dados.json' && s.includes('Ana')));
  const v = versaoPrevia(r.prever({ textos: { Ana: 'Bia "B"' }, readme: '# Teste' }));
  const h = r.executar('gerar', v).html;
  assert.match(h, /Cópia criada/);
  const destino = join(r.dir, readdirSync(r.dir).find(n => n.startsWith('copia-')), 'fontes');
  assert.deepEqual(readFileSync(join(destino, 'lib.jar')), readFileSync(interno));
  assert.equal(readFileSync(join(destino, 'README.md'), 'utf8'), '# Teste');
  assert.deepEqual(JSON.parse(readFileSync(join(destino, 'dados.json'))), { authors: ['Bia "B"'] });
});

test('rust-no-copyright recusa no JAR a troca que mudaria o que o programa faz', () => {
  const r = revisao(projeto({ 'm/A.java': `package m;
    class B { int gB(){ return 1; } } class C extends B { int xC(){ return 2; } }
    class D { static int xD(){ return 1; } static int yD(){ return 2; } }
    class E { public String xE(){ return ""; } }
    class F implements Runnable { public void run(){} }
    class G { int f(StringBuilder s){ return s.length(); } }
    class H { static int f(String s){ switch(s){ case "Ana": return 1; default: return 0; } } }
    class I { static int f(String s){ switch(s){ case "a": return 1; case "b": return 2; case "c": return 3; default: return 0; } } }
    class K { static int I = 1; static int f(){ return I; } }
    class L { static String xL(){ return "xL"; } }` }));
  const nega = (nomes, textos, motivo) => assert.match(r.prever({ nomes, textos }), motivo);
  nega({ xC: 'gB' }, {}, /ficariam com o mesmo nome/);
  nega({ xD: 'yD' }, {}, /ficariam com o mesmo nome/);
  nega({ xE: 'toString' }, {}, /toda classe herda/);
  nega({ run: 'roda' }, {}, /não está no projeto/);
  nega({ length: 'tamanho' }, {}, /não está no projeto/);
  nega({}, { Ana: 'Bia' }, /caso de switch/);
  nega({ b: 'z' }, {}, /caso de switch/); // com hashes seguidos, o javac usa tableswitch
  nega({ K: 'Z', I: 'J' }, {}, /ao mesmo tempo/); // o nome do campo e o tipo int são o mesmo texto na classe
  nega({}, { xL: 'z' }, /ao mesmo tempo/);
});

test('rust-no-copyright troca pacotes, tipos genéricos e membros sem quebrar a classe, e guarda pastas e binários', () => {
  const p = projeto({
    'm/n/A.java': `package m.n; import java.util.*;
      public class A<T extends A<T>> { static int I = 7; interface Faz { int valor(int a); } class Dentro {}
        static A eco(int i, A a, long[] l){ return a; }
        static <X extends A<?> & Runnable> Map<String, List<? super X>> g(Map<X, A<?>[]> m, int k){ return null; }
        static int soma(Faz f){ return f.valor(1); }
        public static void main(String[] s) throws Exception {
          int extra = 4; Faz f = a -> a + extra;
          for (var m : A.class.getDeclaredMethods()) m.toGenericString();
          String quem = "Ana"; switch (quem.length() > 9 ? "x1" : "x2") { case "x2": quem += "!"; }
          System.out.print(eco(0, new A(), null).getClass().getName() + " " + I + " " + soma(f) + " " + quem + " "
            + (A.class.getResource("/dados/") != null) + " " + A.class.getResourceAsStream("/dados.bin").read());
        } }`,
  }, { 'dados.bin': 'Ana', 'dados/x.txt': 'Ana' });
  const r = revisao(p);
  const h = r.executar('gerar', versaoPrevia(r.prever({ nomes: { 'm.n': 'p.q', valor: 'conta' }, textos: { Ana: 'Bia' } }))).html;
  assert.match(h, /Cópia criada/);
  const jar = join(r.dir, readdirSync(r.dir).find(n => n.startsWith('copia-')), 'mod.jar');
  assert.equal(execFileSync('java', ['-Xverify:all', '-cp', jar, 'p.q.A'], { encoding: 'utf8' }), 'p.q.A 7 5 Bia! true 65');
});

test('rust-no-copyright não recusa a troca que não muda nada', () => {
  const p = projeto({ 'm/A.java': `package m;
    class M extends java.util.ArrayList<String> { public static final String VELHO = "v"; }
    class N extends java.util.ArrayList<String> { static int NOVO2 = 1; } class O extends N { static int VELHO2 = 2; }
    class P { static int f(){ return O.NOVO2 + O.VELHO2; } }
    class H { static int h(String s){ return s.hashCode(); } static boolean v(String s){ switch(h(s)){ case 2524: return s.equals("OK"); default: return false; } } }
    class Q extends java.awt.Point { public int ANTIGO = 7; Object f() throws Exception { return Q.class.getField("x"); } }` });
  const r = revisao(p);
  const passa = (nomes, textos) => assert.ok(versaoPrevia(r.prever({ nomes, textos })));
  passa({ VELHO: 'NOVO' }, {});
  assert.match(r.prever({ nomes: { ANTIGO: 'x' } }), /não está no projeto/); // a classe procura `x` por reflexão
  assert.match(r.prever({ textos: { OK: 'Pronto' } }), /caso de switch/); // 2524 é o hash de OK
  assert.match(r.prever({ nomes: { VELHO2: 'NOVO2' } }), /não está no projeto|mesmo nome/);
});

test('rust-no-copyright olha só o código nos fontes Java e deixa de fora a saída dos subprojetos', () => {
  const p = nova();
  for (const [n, c] of [['build.gradle', ''], ['common/src/main/java/Velha.java', '// Migrar para Nova\nclass Velha { String s = "outra // \\" coisa"; /* Nova */ char c = \'"\'; }'],
    ['common/build/classes/Velha.txt', 'x'], ['common/src/main/java/build/Fica.java', 'package build; class Fica { int usada; String t = "Texto"; }'], ['common/src/main/resources/src/a.json', '{}'], ['common/src/main/resources/run/b.json', '{}']]) { mkdirSync(join(p, n, '..'), { recursive: true }); writeFileSync(join(p, n), c); }
  const r = revisao(p);
  assert.match(r.h, /common\/build • pasta de saída/);
  for (const n of ['usada', 'Texto']) assert.match(r.prever({ nomes: { Velha: n } }), /já existe em/);
  assert.match(r.executar('gerar', versaoPrevia(r.prever({ nomes: { Velha: 'Nova' } }))).html, /Cópia criada/);
  const destino = join(r.dir, readdirSync(r.dir).find(n => n.startsWith('copia-')), 'fontes/common');
  assert.ok(existsSync(join(destino, 'src/main/resources/run/b.json')) && existsSync(join(destino, 'src/main/java/build/Fica.java')) && !existsSync(join(destino, 'build')));
});

test('rust-no-copyright recusa um switch malformado', () => {
  const py = `import sys; sys.dont_write_bytecode = True; sys.path.insert(0, sys.argv[1])
from pacote import casos
import struct
for c in (b"\\xaa\\0\\0\\0" + struct.pack(">iii", 0, 4, -1), b"\\xab\\0\\0\\0" + struct.pack(">ii", 0, -1), b"\\xaa\\0\\0\\0" + struct.pack(">iii", 0, 0, 9)):
    try: casos(c); print("passou")
    except ValueError: print("recusou")`;
  const s = execFileSync('python', ['-c', py, join(import.meta.dirname, 'src-tauri/plugins/rust-no-copyright')], { encoding: 'utf8', timeout: 20000 });
  assert.deepEqual(s.trim().split(/\s+/), ['recusou', 'recusou', 'recusou']);
});

test('rust-no-copyright não junta nomes nos fontes, leva módulos chamados run e avisa o que ficou de fora', () => {
  const p = nova();
  writeFileSync(join(p, 'lib.rs'), 'pub mod run;\npub fn f() -> i32 { let x = 1; let y = 2; x }');
  for (const [n, c] of [['run/mod.rs', 'pub fn valor() -> i32 { 1 }'], ['sub/Cargo.toml', ''], ['sub/target/a.rs', 'fn z() {}']]) { mkdirSync(join(p, n, '..'), { recursive: true }); writeFileSync(join(p, n), c); }
  const r = revisao(p);
  assert.match(r.h, /sub\/target • pasta de saída/);
  assert.match(r.prever({ nomes: { x: 'y' } }), /já existe em lib.rs/);
  assert.match(r.prever({ nomes: { x: 'w', y: 'w' } }), /outra coisa já usa/);
  const h = r.prever({ readme: 'a'.repeat(2000) + 'fim' });
  assert.match(h, /Faltam 3 caracteres/);
  assert.match(r.executar('gerar', versaoPrevia(h)).html, /Cópia criada/);
  const destino = join(r.dir, readdirSync(r.dir).find(n => n.startsWith('copia-')), 'fontes');
  assert.ok(existsSync(join(destino, 'run/mod.rs')) && !existsSync(join(destino, 'sub/target')));
});

test('rust-no-copyright mostra o caminho do campo num JSON fundo e largo', () => {
  const p = nova();
  writeFileSync(join(p, 'a.json'), JSON.stringify({ ['k'.repeat(1 << 20)]: Array(20000).fill('\n'), b: [{ author: 'Ana' }] }));
  const r = revisao(p);
  assert.ok(r.ler('relatorio.json').ocorrencias.some(o => o[0] == 'Autoria' && o[2] == '$.b[0].author'));
});

test('REA não baixa nada sozinha: abre a tela com o botão e avisa se pedirem análise antes', () => {
  const pl = instala('rea');
  assert.match(tela(roda(pl, 'abrir')), /data-pev="baixar"/);
  const r = roda(pl, 'analisar', exemplo());
  assert.match(tela(r), /data-pev="baixar"/);
  assert.ok(!existsSync(join(pl, 'dados')) && !existsSync(join(r.raiz, 'Gerados')));
});

/** Uma REA de mentira, só para o caminho do plugin: responde como a 7.2.0 respondeu nos testes com o programa real. */
function comRea(pl, corpo) {
  const d = join(pl, 'dados/rea-7.2.0/node_modules/rea-agents');
  mkdirSync(join(d, 'scripts'), { recursive: true });
  writeFileSync(join(d, 'package.json'), '{"version":"7.2.0"}');
  writeFileSync(join(d, 'scripts/rea.mjs'), corpo);
  return pl;
}

test('REA liga o método nativo à biblioteca e salva a evidência', () => {
  const pl = comRea(instala('rea'), `const [c]=process.argv.slice(2);
const r=c=='inspect-native-exports'?{artifact:{sha256:'aa'},architecture:'amd64',exports:[{name:'Java_ex_Nativa_le_1a',address:'0x10'},{name:'Java_ex_Sumiu_x',address:'0x20'}]}:{imports:[{name:'WS2_32.dll',functions:[]}]};
console.log(JSON.stringify({normalized_result:r}));`);
  const r = roda(pl, 'analisar', exemplo()), h = tela(r);
  assert.match(h, /natives\/n\.dll/);
  assert.match(h, /1 de 1/);
  assert.match(h, /WS2_32\.dll/);
  assert.match(h, /1 export.* sem classe/);
  const g = join(r.raiz, 'Gerados', readdirSync(join(r.raiz, 'Gerados'))[0]);
  assert.match(readFileSync(join(g, 'jni.tsv'), 'utf8'), /natives\/n\.dll\tex\.Nativa\tle_a\t.*\tJava_ex_Nativa_le_1a\t0x10/);
  assert.equal(readdirSync(g).filter(f => f.endsWith('.json')).length, 2);
  assert.deepEqual(readdirSync(join(pl, 'dados')), ['rea-7.2.0']);
});

test('REA mostra o motivo quando a biblioteca não pôde ser lida, sem contar como ligada', () => {
  const pl = comRea(instala('rea'), `console.log(JSON.stringify({code:'unsupported_target',message:'Only PE and ELF'}));process.exit(1)`);
  const h = tela(roda(pl, 'analisar', exemplo()));
  assert.match(h, /não leu/);
  assert.match(h, /Only PE and ELF/);
  assert.doesNotMatch(h, /1 de 1/);
});

test('REA diz que não tem o que acrescentar a um mod sem bibliotecas nativas', () => {
  const r = roda(comRea(instala('rea'), 'process.exit(9)'), 'analisar', projeto({ 'A.java': 'class A {}' }));
  assert.match(tela(r), /não tem bibliotecas nativas/);
  assert.ok(!existsSync(join(r.raiz, 'Gerados')));
});

// Baixa a REA de verdade (cerca de 240 MB em disco). Rode com JRUST_REA_REAL=1 e JRUST_JAR=um .jar com bibliotecas nativas.
test('REA real', { skip: !process.env.JRUST_REA_REAL }, () => {
  const pl = instala('rea'), p = nova();
  assert.match(tela(roda(pl, 'baixar')), /data-pev="analisar"/);
  mkdirSync(join(p, '.jrust'));
  cpSync(process.env.JRUST_JAR, join(p, '.jrust/original.jar'));
  writeFileSync(join(p, '.jrust/projeto.json'), '{"pacote":"original.jar","extraidos":[]}');
  const r = roda(pl, 'analisar', p), g = join(r.raiz, 'Gerados');
  console.log(readFileSync(join(g, readdirSync(g)[0], 'relatorio.md'), 'utf8'));
  assert.match(tela(r), /\d+ de \d+/);
  rmSync(pl, { recursive: true });
});
