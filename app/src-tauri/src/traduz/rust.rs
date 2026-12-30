//! Escreve em Rust as classes lidas por `java.rs`. Cada método sai inteiro ou não sai: o que o
//! tradutor não sabe levar vira `todo!` com o motivo, e entra no relatório.

mod itens;

use super::java::*;
use super::R;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Nada,
    Bool,
    I8,
    I16,
    U16,
    I32,
    I64,
    F32,
    F64,
    Str,
    Cls(usize),
    /// Interface ou classe-mãe do mod: o objeto de verdade só se conhece com o mod rodando.
    Dyn(usize),
    /// Interface do mod com um método só: vira função.
    Fun(usize),
    /// Interface do Java com um método só, como `Runnable`: parâmetros, volta e o nome do método.
    Func(Vec<Ty>, Box<Ty>, &'static str),
    L(&'static str, Vec<Ty>),
    Vet(Box<Ty>),
    /// Pode ser `null`.
    Opt(Box<Ty>),
    Nulo,
    Ex(String),
}
use Ty::*;

/// `Float` e `Double` como chave, que o Java compara pelos bits. Só existem dentro de mapas e conjuntos:
/// quem lê um deles recebe o número.
fn chave(mut a: Vec<Ty>) -> Vec<Ty> {
    if matches!(a[0], F32 | F64) {
        a[0] = L("Real", vec![a[0].clone()]);
    }
    a
}

impl Ty {
    fn num(&self) -> bool {
        matches!(self, I8 | I16 | U16 | I32 | I64 | F32 | F64)
    }
    fn copia(&self) -> bool {
        self.num() || matches!(self, Bool | Nada)
    }
    fn sem_opt(&self) -> &Ty {
        if let Opt(t) = self { t } else { self }
    }
    fn com_opt(self) -> Ty {
        if matches!(self, Opt(_)) { self } else { Opt(Box::new(self)) }
    }
}

/// Um trecho de Rust com o tipo que ele tem no Java.
#[derive(Clone, Debug)]
struct V {
    c: String,
    t: Ty,
    /// É uma variável ou campo: para usar o valor, é preciso copiar.
    lugar: bool,
    /// Texto literal: `c` está entre aspas.
    lit: bool,
    /// De onde veio, para marcar que pode ser `null`.
    vaga: Option<String>,
    /// Junção de textos ainda aberta: formato e argumentos.
    fmt: Option<(String, Vec<String>)>,
    /// O texto literal, sem aspas.
    cru: Option<String>,
}
fn v(c: impl Into<String>, t: Ty) -> V {
    V { c: c.into(), t, lugar: false, lit: false, vaga: None, fmt: None, cru: None }
}

pub struct Info {
    pub c: Classe,
    pub fqn: String,
    pub rust: String,
    /// Caminho do módulo, como `applier::move_plan`.
    pub modulo: String,
    pacote: String,
    imports: Vec<String>,
    fora: Option<usize>,
    excecao: bool,
    /// O que a classe estende do jogo: `Tela`, `Peca`, `Rolo` ou `Linha`.
    pub raiz: Option<&'static str>,
    /// Classes abstratas copiadas para dentro desta. O que elas têm de estático continua nelas.
    herda: Vec<usize>,
    /// Classe-mãe e interfaces do mod, só as diretas.
    acima: Vec<usize>,
    /// Quem guarda um valor deste tipo pode ter na mão um objeto de outra classe.
    aberta: bool,
    /// Uma classe do Minecraft ou de uma biblioteca, escrita de novo para o JRUST. Não conta como do mod.
    pub modelo: bool,
}

/// O que se sabe do mod inteiro. Traduzir de novo até nada mudar resolve quem depende de quem.
#[derive(Default)]
pub struct Projeto {
    pub cs: Vec<Info>,
    nulos: HashSet<String>,
    /// Variáveis escritas com um tipo como `Integer`, que podem ser `null`.
    caixas: HashSet<String>,
    lancam: HashSet<String>,
    /// Classe que não dá para levar e por quê.
    pub sem: HashMap<usize, String>,
    /// Método que o Rust recusou, por `classe#metodo`.
    pub barrados: HashMap<String, String>,
    /// O código usa algo do Minecraft, e precisa de `jogo.rs`.
    pub jogo: std::cell::Cell<bool>,
    /// O código lê .jar, TOML, JSON ou PNG, e precisa de `pacotes.rs`.
    pub pacotes: std::cell::Cell<bool>,
    /// O código usa itens, jogadores ou o mundo, e precisa de `mundo.rs`.
    pub mundo: std::cell::Cell<bool>,
    /// O mod olha o que as criaturas vestem.
    pub veste: bool,
    /// Os arquivos do mod que o código abre, e se cada um existe.
    pub recursos: HashMap<String, bool>,
    pub usa_recursos: std::cell::Cell<bool>,
    /// Classes abstratas que foram inteiras para dentro das que as estendem. Delas só sobra o que é estático.
    absorvidas: HashSet<usize>,
    /// O mod é para o Minecraft 26.3 ou mais novo.
    pub atual: bool,
    /// Campos `final` que só recebem valor depois de o objeto existir.
    tardios: HashSet<String>,
    /// Campos estáticos que ficaram de fora, por `classe.campo`.
    sem_const: HashSet<String>,
    /// Campos que um bloco `static` não convertido deveria preencher, e a chave do bloco.
    sem_bloco: HashMap<String, String>,
    /// Campos estáticos com valor que depende da ordem em que o Java carrega as classes, e por quê.
    fora_de_ordem: HashMap<String, String>,
    /// O que o valor inicial de cada campo estático lê e chama, por `classe.campo`.
    inicio: HashMap<String, BTreeSet<String>>,
    /// Para cada classe, todas as que estão acima dela: as mães, da mais perto à mais longe, e as interfaces.
    todas_acima: Vec<Vec<usize>>,
    /// Interfaces de um método só que, mesmo assim, não são funções: outra a estende, ou uma classe troca um método pronto dela.
    estendidas: HashSet<usize>,
    /// Tipos abertos com algum objeto que não dá para comparar pelo valor.
    sem_igual: HashSet<usize>,
    /// Tipos abertos para os quais o mod faz `instanceof` ou cast.
    descem: HashSet<usize>,
    /// O mod guarda algo como `Object`.
    objeto: std::cell::Cell<bool>,
    mudou: bool,
    /// O que `acha` e `metodo_rust` já responderam sobre cada classe. Só existe depois que as classes não mudam mais.
    lembra: Vec<RefCell<Lembra>>,
}

#[derive(Default)]
struct Lembra {
    achadas: HashMap<String, Option<usize>>,
    metodos: Vec<String>,
}

#[derive(Debug)]
pub struct Saida {
    pub chave: String,
    pub nome: String,
    pub motivo: Option<String>,
    codigo: String,
    chama: BTreeSet<String>,
}

pub struct Pronta {
    pub metodos: Vec<Saida>,
    pub codigo: String,
    /// Linha inicial e final de cada método em `codigo`, contando de 0.
    pub linhas: Vec<(usize, usize)>,
    pub usa: BTreeSet<usize>,
    pub avisos: Vec<String>,
}

const RESERVADAS: &[&str] = &["as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "static", "struct", "trait", "true", "type", "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final", "macro", "override", "priv", "try", "typeof", "unsized", "virtual", "yield"];

/// Métodos que `jogo.rs`, `apoio.rs` e o próprio Rust dão às classes convertidas. Um método do mod com
/// o mesmo nome ganha outro, porque o Rust poderia chamar um no lugar do outro sem avisar.
const DO_APOIO: &[&str] = &[
    "aperta", "arrasta", "barra", "base", "clica", "conteiner", "conteudo", "dentro_dela", "desenha", "digita", "divisas", "esquerda_da_linha", "fecha", "filhos", "focou", "fundo", "fundo_da_lista", "largura_da_linha", "linha",
    "mostra", "nativa", "ponteiro", "qualquer", "rola", "rolo", "sai_com_esc", "saiu", "solta", "tecla", "tique", "x_da_barra", "texto", "escrito", "cor", "clone", "eq", "ne", "hash", "cmp", "partial_cmp", "into", "try_into",
    "borrow", "borrow_mut", "as_ref", "as_mut", "deref", "type_id", "downcast", "eu", "ident", "igual", "espalha", "to_owned", "to_string",
];

pub fn cobra(n: &str) -> String {
    let s = cobra_so(n);
    if DO_APOIO.contains(&s.as_str()) { format!("{s}_") } else { s }
}
fn cobra_so(n: &str) -> String {
    let c: Vec<char> = n.chars().collect();
    let mut s = String::new();
    for (i, x) in c.iter().enumerate() {
        if x.is_uppercase() && i > 0 && c[i - 1] != '_' && (!c[i - 1].is_uppercase() || c.get(i + 1).is_some_and(|y| y.is_lowercase())) {
            s.push('_');
        }
        s.extend(x.to_lowercase());
    }
    let s = s.replace('$', "_");
    if RESERVADAS.contains(&s.as_str()) {
        format!("r#{s}")
    } else if ["self", "super", "crate", "este", "erro", "antes", "novo", "feito"].contains(&s.as_str()) {
        format!("{s}_")
    } else {
        s
    }
}

/// Nome de módulo. Alguns o projeto gerado já usa.
fn modulo(n: &str) -> String {
    let s = cobra_so(n);
    if ["lib", "main", "apoio", "jogo", "pacotes", "horizon", "bonecos", "horizon_bonecos", "desenhos", "horizon_desenhos", "r#mod"].contains(&s.as_str()) { format!("{}_", s.trim_start_matches("r#")) } else { s }
}
/// Nome em Rust de uma variável: `fooBar` e `foo_bar` dariam o mesmo, e uma taparia a outra.
fn funcoes_do_apoio() -> &'static HashSet<&'static str> {
    static NOMES: std::sync::OnceLock<HashSet<&str>> = std::sync::OnceLock::new();
    NOMES.get_or_init(|| [super::APOIO, super::JOGO, super::PACOTES, super::MUNDO].iter().flat_map(|a| a.lines()).filter_map(|l| l.strip_prefix("pub fn ")?.split(['(', '<']).next()).collect())
}
/// Variáveis que o código gerado cria em volta do que veio do Java: uma do mod com o mesmo nome seria escondida.
const POR_DENTRO: &[&str] = &["depois", "mais", "de", "para", "deu", "pronto", "aviso", "dito", "tela", "peca", "fluxo", "meio", "efeito", "tiques", "forca", "ambiente", "visivel"];
fn nome_livre(n: &str, usado: impl Fn(&str) -> bool) -> String {
    let mut s = cobra(n);
    // f_x é onde o construtor guarda o campo x
    if s.starts_with("f_") {
        s.insert(0, '_');
    }
    if s.starts_with("guardado_") {
        s.insert(0, '_');
    }
    // uma variável com o nome de uma função do apoio esconderia a função
    while usado(&s) || funcoes_do_apoio().contains(s.as_str()) || POR_DENTRO.contains(&s.as_str()) {
        s = format!("{}_", s.trim_start_matches("r#"));
    }
    s
}
fn nomes_dos_params(m: &Metodo) -> Vec<String> {
    m.params.iter().fold(vec![], |mut v: Vec<String>, (_, n)| {
        v.push(nome_livre(n, |x| v.iter().any(|y| y == x)));
        v
    })
}
fn em_caixa(t: &TipoJ) -> bool {
    t.dims == 0 && ["Integer", "Long", "Short", "Byte", "Character", "Float", "Double", "Boolean"].contains(&t.nome.rsplit('.').next().unwrap_or(""))
}
/// Se calcular de novo, ou em outra ordem, dá no mesmo.
fn pura(e: &E) -> bool {
    match e {
        E::Int(_) | E::Long(_) | E::Real(..) | E::Char(_) | E::Txt(_) | E::Bool(_) | E::Nulo | E::Este | E::EsteDe(_) | E::Nome(_) | E::ClasseDe(_) => true,
        E::Campo(a, _) | E::Cast(_, a) => pura(a),
        E::Un(o, a) => o != "++" && o != "--" && pura(a),
        E::Bin(_, a, b) => pura(a) && pura(b),
        _ => false,
    }
}
/// Um valor escrito no código.
fn fixo(e: &E) -> bool {
    matches!(e, E::Int(_) | E::Long(_) | E::Real(..) | E::Char(_) | E::Txt(_) | E::Bool(_) | E::Nulo)
}
/// Se calcular muda uma variável ou um campo, à vista. Uma função só muda algo quando roda.
fn efeito(e: &E) -> bool {
    !matches!(e, E::Lambda(..)) && { let d = format!("{e:?}"); ["Atrib(\"", "Pos(\"", "Un(\"++\"", "Un(\"--\""].iter().any(|x| d.contains(x)) }
}
/// Valores fixos e todos diferentes.
fn fixos_diferentes<'e>(v: impl Iterator<Item = &'e E>) -> bool {
    let v: Vec<&E> = v.collect();
    v.len() < 2 || v.iter().enumerate().all(|(i, a)| matches!(a, E::Int(_) | E::Long(_) | E::Char(_) | E::Txt(_) | E::Bool(_)) && !v[..i].contains(a))
}

/// Se o valor vai escrito no código compilado, e existe antes de a classe carregar.
fn constante_do_java(f: &Campo) -> bool {
    fn fixo(e: &E) -> bool {
        match e {
            E::Int(_) | E::Long(_) | E::Real(..) | E::Char(_) | E::Txt(_) | E::Bool(_) => true,
            E::Un(o, a) => o != "++" && o != "--" && fixo(a),
            E::Bin(_, a, b) => fixo(a) && fixo(b),
            _ => false,
        }
    }
    f.fim && f.tipo.dims == 0 && (f.tipo.nome == "String" || PRIMS.contains(&f.tipo.nome.as_str())) && f.valor.as_ref().is_some_and(fixo)
}

/// Exceções do Java que o apoio conhece, pelo nome completo.
fn excecao(fqn: &str) -> bool {
    fqn == "java.lang.Throwable" || include_str!("apoio.rs").contains(&format!("(\"{fqn}\", \""))
}

/// Nomes que o Rust põe em todo arquivo, e que o código gerado usa.
const DO_RUST: &[&str] = &[
    "Rc", "RefCell", "Self", "Option", "Some", "None", "Result", "Ok", "Err", "String", "Vec", "Box", "Clone", "Copy", "Debug", "Default", "Eq", "PartialEq", "Ord", "PartialOrd", "Hash", "Iterator", "IntoIterator", "DoubleEndedIterator",
    "ExactSizeIterator", "Extend", "FromIterator", "Fn", "FnMut", "FnOnce", "AsyncFn", "AsyncFnMut", "AsyncFnOnce", "Drop", "Send", "Sync", "Sized", "Unpin", "Into", "From", "TryInto", "TryFrom", "AsRef", "AsMut", "ToString", "ToOwned",
];
/// Se `apoio.rs`, `jogo.rs` ou `pacotes.rs` já usa este nome.
fn nome_do_apoio(n: &str) -> bool {
    let nome = |l: &str| l.split(|c: char| !c.is_alphanumeric() && c != '_').next() == Some(n);
    super::APOIO.lines().chain(super::JOGO.lines()).chain(super::PACOTES.lines()).chain(super::MUNDO.lines()).any(|l| ["pub struct ", "pub enum ", "pub trait ", "pub type "].iter().any(|p| l.strip_prefix(p).is_some_and(nome)))
}

/// Uma classe interna guarda o objeto de fora num campo, que chega pelo construtor.
fn liga_ao_de_fora(c: &mut Classe, fora: &str) {
    let t = TipoJ { nome: fora.into(), args: vec![], dims: 0 };
    c.campos.insert(0, Campo { nome: FORA.into(), tipo: t.clone(), valor: None, estatico: false, fim: true, fora_do_json: true });
    if !c.metodos.iter().any(|m| m.nome.is_empty()) {
        c.metodos.push(Metodo { nome: String::new(), generico: false, volta: TipoJ { nome: "void".into(), ..t.clone() }, params: vec![], estatico: false, privado: false, varia: false, corpo: Some(vec![]) });
    }
    for m in c.metodos.iter_mut().filter(|m| m.nome.is_empty()) {
        m.params.insert(0, (t.clone(), FORA.into()));
        let v = m.corpo.get_or_insert_default();
        match v.iter_mut().position(|s| matches!(s, S::Expr(E::Ctor(..)))) {
            Some(k) if matches!(v[k], S::Expr(E::Ctor(false, _))) => {
                if let S::Expr(E::Ctor(_, a)) = &mut v[k] {
                    a.insert(0, E::Nome(FORA.into()));
                }
            }
            k => v.insert(k.map_or(0, |k| k + 1), S::Expr(E::Atrib("=".into(), Box::new(E::Campo(Box::new(E::Este), FORA.into())), Box::new(E::Nome(FORA.into()))))),
        }
    }
}
/// O construtor `filha` passa o parâmetro `n` para o da mãe, `y`, que usa o mesmo nome. Dá para usar uma
/// variável só se o tipo é o mesmo e a mãe não muda o valor.
fn fica_igual(y: &Metodo, n: &str, t: &TipoJ, filha: &Metodo) -> bool {
    filha.params.iter().any(|p| p.1 == n && p.0 == *t) && !muda(&format!("{:?}", y.corpo), n)
}
/// Se o código `d`, do construtor da mãe, chama um método que a filha `c` também tem.
fn c_troca(c: &Classe, d: &str) -> bool {
    c.metodos.iter().filter(|m| !m.nome.is_empty()).any(|m| ["Chama(None, ", "Chama(Some(Este), "].iter().any(|p| {
        let p = format!("{p}{:?}, [", m.nome);
        d.match_indices(&p).any(|(i, _)| quantos(&d[i + p.len()..]) == m.params.len())
    }))
}
/// Quantos itens tem a lista escrita em `d`, que já passou do `[`.
fn quantos(d: &str) -> usize {
    let (mut fundo, mut n, mut texto, mut b) = (0, 1, false, d.chars());
    if d.starts_with(']') {
        return 0;
    }
    while let Some(c) = b.next() {
        match c {
            '\\' if texto => {
                b.next();
            }
            '"' => texto = !texto,
            _ if texto => {}
            '[' | '(' | '{' => fundo += 1,
            ']' if fundo == 0 => break,
            ']' | ')' | '}' => fundo -= 1,
            ',' if fundo == 0 => n += 1,
            _ => {}
        }
    }
    n
}
const FORA: &str = "fora$";
/// Começo do nome de um valor calculado antes, por `guarda`.
const GUARDADO: &str = "guardado$";
/// O construtor precisa do objeto pronto: o resto dele roda depois de o objeto existir.
const ANTES: &str = "usa o objeto antes de ele estar pronto";
/// A classe do jogo que o mod estende.
fn raiz_de(fqn: &str) -> Option<&'static str> {
    Some(match fqn {
        "net.minecraft.client.gui.screens.Screen" => "Tela",
        "net.minecraft.client.gui.components.AbstractButton" => "Peca",
        "net.minecraft.client.gui.components.ContainerObjectSelectionList" => "Rolo",
        "net.minecraft.client.gui.components.ContainerObjectSelectionList.Entry" => "Linha",
        "net.minecraft.world.item.Item" => "Item",
        _ => return None,
    })
}
/// O tipo de uma variável que o descompilador chamou de `Object`: toda leitura dela é o mesmo cast.
fn um_so_cast(d: &str, n: &str) -> Option<TipoJ> {
    let alvo = format!("Nome({n:?})");
    let mut r = None;
    for (i, _) in d.match_indices(&alvo) {
        if d[..i].ends_with("Atrib(\"=\", ") {
            continue;
        }
        let t = d[..i].strip_suffix("\", args: [], dims: 0 }, ")?.rsplit_once("Cast(TipoJ { nome: \"")?.1;
        if t.contains('"') || r.is_some_and(|x| x != t) {
            return None;
        }
        r = Some(t);
    }
    Some(TipoJ { nome: r?.into(), args: vec![], dims: 0 })
}

impl Projeto {
    /// Se a classe `i` guarda o objeto de fora.
    fn ligada(&self, i: usize) -> bool {
        self.cs[i].c.campos.first().is_some_and(|f| f.nome == FORA)
    }
    pub fn novo(arqs: Vec<Arquivo>) -> Projeto {
        let comum = arqs.iter().map(|a| a.pacote.split('.').map(String::from).collect::<Vec<_>>()).reduce(|a, b| a.into_iter().zip(b).take_while(|(x, y)| x == y).map(|x| x.0).collect()).unwrap_or_default().len();
        let mut p = Projeto::default();
        for a in arqs {
            for c in a.classes {
                let fqn = if a.pacote.is_empty() { c.nome.clone() } else { format!("{}.{}", a.pacote, c.nome) };
                // a mesma classe em dois arquivos: vale a primeira
                if p.cs.iter().any(|x| x.fqn == fqn) {
                    continue;
                }
                let m = a.pacote.split('.').skip(comum).filter(|x| !x.is_empty()).chain([c.nome.as_str()]).map(modulo).collect::<Vec<_>>().join("::");
                p.junta(c, &a.pacote, &a.imports, &m, None);
            }
        }
        p.poe_modelos();
        // sem isto, todo mod com um mixin de pose levaria os itens junto
        let veste = |m: &str| p.cs.iter().any(|x| !x.modelo && format!("{:?}", x.c).contains(&format!(", {m:?})")));
        p.veste = VESTES.iter().any(|m| veste(m));
        if !p.veste {
            p.cs.iter_mut().filter(|x| x.modelo).for_each(|x| x.c.campos.retain(|f| !VESTES.contains(&f.nome.as_str())));
        }
        for i in 0..p.cs.len() {
            p.cs[i].excecao = p.cs[i].c.mae.clone().is_some_and(|m| matches!(p.tipo(i, &m), Ok(Ex(_))));
        }
        p.achata();
        for i in 0..p.cs.len() {
            if let Some(m) = p.recusa(i) {
                p.sem.insert(i, m);
            }
        }
        p.lembra = p.cs.iter().map(|_| RefCell::default()).collect();
        p
    }
    /// Junta as classes de fora que o mod usa e que o JRUST conhece.
    fn poe_modelos(&mut self) {
        let mut faltam = super::MODELOS.to_vec();
        loop {
            let usa = |m: &(&str, &str, &str)| self.cs.iter().any(|c| c.imports.iter().any(|i| m.1.split(' ').any(|x| i.strip_prefix(x).is_some_and(|r| r.is_empty() || r.starts_with('.')))));
            let (vai, fica): (Vec<_>, Vec<_>) = faltam.into_iter().partition(|m| usa(m));
            if vai.is_empty() {
                return;
            }
            for (n, nomes, fonte) in vai {
                let Ok(a) = super::java::le(fonte) else { continue };
                // o mod trouxe a dele
                if self.cs.iter().any(|c| nomes.split(' ').any(|x| x == c.fqn)) {
                    continue;
                }
                let k = self.cs.len();
                for c in a.classes {
                    self.junta(c, &a.pacote, &a.imports, &format!("bibliotecas::{n}"), None);
                }
                self.cs[k..].iter_mut().for_each(|c| c.modelo = true);
            }
            faltam = fica;
        }
    }
    fn junta(&mut self, mut c: Classe, pac: &str, imp: &[String], modulo: &str, fora: Option<usize>) {
        let (fqn, mut rust) = match fora {
            Some(f) => (format!("{}${}", self.cs[f].fqn, c.nome), format!("{}{}", self.cs[f].rust, c.nome)),
            None => (if pac.is_empty() { c.nome.clone() } else { format!("{pac}.{}", c.nome) }, c.nome.clone()),
        };
        rust = rust.replace('$', "_");
        if DO_RUST.contains(&rust.as_str()) || nome_do_apoio(&rust) {
            rust.push('_');
        }
        // o código escrito em Rust chama estas pelo nome
        if !modulo.starts_with("bibliotecas::") && ["Pose", "Montagem", "Donos", "ModelPart", "PlayerModel", "EntityRenderState", "LivingEntityRenderState", "HumanoidRenderState", "AvatarRenderState"].contains(&rust.as_str()) {
            rust.push('_');
        }
        // um arquivo pode usar as duas
        while self.cs.iter().any(|x| x.rust == rust || format!("{}Dyn", x.rust) == rust || format!("{}Fn", x.rust) == rust) {
            rust.push('_');
        }
        if let Some(f) = fora.filter(|_| c.interna && format!("{c:?}").contains("EsteDe(")) {
            liga_ao_de_fora(&mut c, &self.cs[f].c.nome);
        }
        let internas = std::mem::take(&mut c.internas);
        let i = self.cs.len();
        self.cs.push(Info { c, fqn, rust, modulo: modulo.into(), pacote: pac.into(), imports: imp.to_vec(), fora, excecao: false, raiz: None, herda: vec![], acima: vec![], aberta: false, modelo: false });
        for x in internas {
            self.junta(x, pac, imp, modulo, Some(i));
        }
    }

    /// Quem estende uma classe abstrata do mod recebe uma cópia do que ela tem. O que a filha troca
    /// continua lá com o nome `super$x`, para o `super.x()` dela.
    fn achata(&mut self) {
        self.relaciona();
        let mut feitas = HashSet::new();
        for i in 0..self.cs.len() {
            self.achata_uma(i, &mut feitas);
        }
        for i in 0..self.cs.len() {
            let Some(m) = self.cs[i].c.mae.clone() else { continue };
            self.cs[i].raiz = raiz_de(&self.fqn_lib(i, &m.nome));
        }
        self.absorvidas = (0..self.cs.len()).filter(|i| {
            let c = &self.cs[*i];
            let sobrou = |k: usize| self.cs[k].c.mae.as_ref().is_some_and(|m| self.acha(k, &m.nome) == Some(*i));
            c.c.abstrata && !c.aberta && !c.excecao && self.cs.iter().any(|x| x.herda.contains(i)) && !(0..self.cs.len()).any(sobrou)
        }).collect();
    }
    /// Descobre quem está acima de quem e quais tipos precisam ser abertos.
    fn relaciona(&mut self) {
        for i in 0..self.cs.len() {
            let c = self.cs[i].c.clone();
            if c.especie == Especie::Interface {
                let v: Vec<usize> = c.interfaces.iter().filter_map(|x| self.acha(i, &x.nome)).collect();
                self.estendidas.extend(v);
                continue;
            }
            // quem troca um método pronto da interface não cabe numa função
            for k in c.interfaces.iter().filter_map(|x| self.acha(i, &x.nome)).collect::<Vec<_>>() {
                if self.cs[k].c.metodos.iter().any(|a| a.corpo.is_some() && !a.estatico && c.metodos.iter().any(|b| b.nome == a.nome && b.params.len() == a.params.len())) {
                    self.estendidas.insert(k);
                }
            }
        }
        let mut abertas = HashSet::new();
        for i in 0..self.cs.len() {
            let c = &self.cs[i].c;
            if self.cs[i].excecao {
                continue;
            }
            if c.especie == Especie::Interface {
                if self.funcional(i).is_none() {
                    abertas.insert(i);
                }
            } else if self.sem_jogo(i) {
                if c.abstrata {
                    abertas.insert(i);
                }
                abertas.extend(c.mae.as_ref().and_then(|m| self.acha(i, &m.nome)));
            }
        }
        for i in abertas {
            self.cs[i].aberta = true;
        }
        for i in 0..self.cs.len() {
            let c = &self.cs[i].c;
            let v = c.mae.iter().chain(&c.interfaces).filter_map(|x| self.acha(i, &x.nome)).filter(|m| self.cs[*m].aberta && *m != i).collect();
            self.cs[i].acima = v;
        }
        self.todas_acima = (0..self.cs.len()).map(|i| {
            let mut v = vec![i];
            while let Some(m) = self.cs[v[v.len() - 1]].acima.iter().copied().find(|m| self.cs[*m].c.especie != Especie::Interface && !v.contains(m)) {
                v.push(m);
            }
            let mut k = 0;
            while k < v.len() {
                for a in &self.cs[v[k]].acima {
                    if !v.contains(a) {
                        v.push(*a);
                    }
                }
                k += 1;
            }
            v.remove(0);
            v
        }).collect();
    }
    /// Se nenhuma das mães vem do jogo ou de uma biblioteca.
    fn sem_jogo(&self, i: usize) -> bool {
        let (mut k, mut n) = (i, 0);
        while let Some(m) = &self.cs[k].c.mae {
            n += 1;
            match self.acha(k, &m.nome) {
                Some(j) if n < 50 && !self.cs[j].excecao => k = j,
                _ => return false,
            }
        }
        true
    }
    /// O construtor da mãe `m`, com os argumentos `args`, aberto em comandos: um local para cada
    /// parâmetro e o corpo. Junta em `novos` os nomes que apareceram.
    fn abre_construtor(&self, m: usize, filha: &Metodo, args: &[E], meus: &HashSet<String>, novos: &mut HashSet<String>) -> Option<(Vec<S>, Vec<S>)> {
        let ms: Vec<&Metodo> = self.cs[m].c.metodos.iter().filter(|y| y.nome.is_empty()).collect();
        if ms.is_empty() {
            return args.is_empty().then(Default::default);
        }
        let mut bons = ms.into_iter().filter(|y| y.params.len() == args.len());
        let (Some(y), None) = (bons.next(), bons.next()) else { return None };
        let (mut o, mut passados) = (vec![], HashSet::new());
        for ((t, n), a) in y.params.iter().zip(args) {
            let d = format!("{a:?}");
            if novos.iter().any(|x| d.contains(&format!("Nome({x:?})"))) {
                return None;
            }
            if *a == E::Nome(n.clone()) {
                if !fica_igual(y, n, t, filha) {
                    return None;
                }
                passados.insert(n);
                continue;
            }
            if meus.contains(n) || !novos.insert(n.clone()) {
                return None;
            }
            o.push(S::Local(t.clone(), n.clone(), Some(a.clone())));
        }
        let mut corpo = y.corpo.clone().unwrap_or_default();
        match corpo.first() {
            Some(S::Expr(E::Ctor(false, _))) => return None,
            // a mãe já está achatada: o que era `super(...)` dela já virou código
            Some(S::Expr(E::Ctor(true, a))) if a.is_empty() => {
                corpo.remove(0);
            }
            Some(S::Expr(E::Ctor(true, _))) => return None,
            _ => {}
        }
        for s in &corpo {
            if let S::Local(_, n, _) = s {
                if meus.contains(n) || !novos.insert(n.clone()) {
                    return None;
                }
            }
        }
        // um nome solto do código da mãe não pode virar um parâmetro da filha
        let d = format!("{corpo:?}");
        if meus.iter().any(|n| !passados.contains(n) && d.contains(&format!("Nome({n:?})"))) {
            return None;
        }
        Some((o, corpo))
    }
    /// A filha guarda os campos da mãe e faz o que o construtor dela faz. Os métodos ficam na mãe, e
    /// chamam os da filha pelo tipo aberto.
    fn achata_comum(&mut self, i: usize, m: usize) {
        let (mae, mut c) = (self.cs[m].c.clone(), self.cs[i].c.clone());
        if mae.mae.is_some() || mae.generica || self.ligada(m) || c.campos.iter().any(|f| !f.estatico && mae.campos.iter().any(|g| !g.estatico && g.nome == f.nome)) {
            return;
        }
        // o Java calcula o que vai no `super(...)`, dá os valores iniciais da mãe, roda o construtor dela, e só então faz o mesmo na filha
        let iniciais = |c: &Classe| -> Vec<S> { c.campos.iter().filter(|f| !f.estatico).filter_map(|f| Some(S::Expr(E::Atrib("=".into(), Box::new(E::Campo(Box::new(E::Este), f.nome.clone())), Box::new(f.valor.clone()?))))).collect() };
        let (da_mae, da_filha) = (iniciais(&mae), iniciais(&c));
        let sem_valor = |f: &Campo| Campo { valor: if f.estatico { f.valor.clone() } else { None }, ..f.clone() };
        if !c.metodos.iter().any(|x| x.nome.is_empty()) {
            c.metodos.push(Metodo { nome: String::new(), generico: false, volta: TipoJ { nome: "void".into(), args: vec![], dims: 0 }, params: vec![], estatico: false, privado: false, varia: false, corpo: Some(vec![]) });
        }
        let Some(mut imp) = self.nomes_da_mae(i, m, &format!("{da_mae:?}"), &HashSet::new(), self.cs[i].imports.clone()) else { return };
        for x in c.metodos.iter_mut().filter(|x| x.nome.is_empty()) {
            let mut corpo = x.corpo.clone().unwrap_or_default();
            if matches!(corpo.first(), Some(S::Expr(E::Ctor(false, _)))) {
                continue;
            }
            // os locais que o Java deixa pôr antes do `super(...)`
            let antes = corpo.iter().position(|s| matches!(s, S::Expr(E::Ctor(true, _)))).unwrap_or(0);
            let args = match corpo.get(antes) {
                Some(S::Expr(E::Ctor(true, a))) => {
                    let a = a.clone();
                    corpo.remove(antes);
                    a
                }
                _ => vec![],
            };
            let meus: HashSet<String> = x.params.iter().map(|p| p.1.clone()).chain(corpo[..antes].iter().filter_map(|s| if let S::Local(_, n, _) = s { Some(n.clone()) } else { None })).collect();
            let mut novos = HashSet::new();
            let Some((novo, corpo_dela)) = self.abre_construtor(m, x, &args, &meus, &mut novos) else { return };
            let (d, resto) = (format!("{corpo_dela:?}"), format!("{:?}", &corpo[antes..]));
            // o que a mãe chama no construtor não pode ser trocado pela filha, que ainda não está pronta
            if c_troca(&self.cs[i].c, &format!("{d}{da_mae:?}")) || self.chama_de_fora(m, &format!("{d}{da_mae:?}")) && self.cs[m].fora != self.cs[i].fora || novos.iter().any(|n| resto.contains(&format!("Nome({n:?})"))) {
                return;
            }
            // os valores iniciais não veem os parâmetros nem as variáveis dos construtores
            let vals = format!("{da_mae:?}{da_filha:?}");
            if meus.iter().chain(&novos).any(|n| vals.contains(&format!("Nome({n:?})"))) {
                return;
            }
            match self.nomes_da_mae(i, m, &d, &novos.union(&meus).cloned().collect(), imp) {
                Some(x) => imp = x,
                None => return,
            }
            corpo.splice(antes..antes, novo.into_iter().chain(da_mae.iter().cloned()).chain(corpo_dela).chain(da_filha.iter().cloned()));
            x.corpo = Some(corpo);
        }
        c.campos = mae.campos.iter().filter(|f| !f.estatico).chain(&c.campos).map(sem_valor).collect();
        c.mae = None;
        self.cs[i].herda = self.cs[m].herda.iter().copied().chain([m]).collect();
        (self.cs[i].c, self.cs[i].imports) = (c, imp);
    }
    /// Se o código `d` da classe `m` chama, sem dizer de quem, um método que é da classe em volta dela.
    fn chama_de_fora(&self, m: usize, d: &str) -> bool {
        d.split("Chama(None, \"").skip(1).filter_map(|x| x.split('"').next()).any(|n| !self.todas_acima[m].iter().chain([&m]).any(|k| self.cs[*k].c.metodos.iter().any(|x| x.nome == n)))
    }
    /// A classe de quem é o campo que o nome solto `n` quer dizer dentro da classe `i`.
    fn dono_do_nome(&self, i: usize, n: &str) -> Option<usize> {
        let tem = |k: &usize| self.cs[*k].c.campos.iter().any(|f| f.nome == n) || self.cs[*k].c.constantes.iter().any(|x| x.nome == n);
        let mut k = Some(i);
        while let Some(x) = k {
            // o da mãe conta como dela, e não de quem o herdou
            if let Some(d) = self.todas_acima[x].iter().rev().chain([&x]).copied().find(tem) {
                return Some(d);
            }
            k = self.cs[x].fora;
        }
        None
    }
    /// Os imports da filha com o que falta para o código `d`, que veio da mãe, querer dizer o mesmo.
    fn nomes_da_mae(&self, i: usize, m: usize, d: &str, locais: &HashSet<String>, mut imp: Vec<String>) -> Option<Vec<String>> {
        let mut nomes: Vec<&str> = ["Nome(\"", "nome: \""].iter().flat_map(|p| d.split(p).skip(1)).filter_map(|x| x.split(['"', '.']).next()).filter(|x| !locais.contains(*x)).collect();
        nomes.sort();
        nomes.dedup();
        for n in nomes {
            if self.dono_do_nome(i, n) != self.dono_do_nome(m, n) {
                return None;
            }
            if self.dono_do_nome(m, n).is_some() || !n.starts_with(|c: char| c.is_uppercase()) {
                continue;
            }
            let cheio = |de: usize| self.acha(de, n).map_or_else(|| self.fqn_lib(de, n), |k| self.cs[k].fqn.replace('$', "."));
            let (la, ca) = (cheio(m), cheio(i));
            if la == ca {
                continue;
            }
            if self.acha(i, n).is_some() || imp.iter().any(|x| x.rsplit('.').next() == Some(n)) {
                return None;
            }
            imp.push(la);
        }
        Some(imp)
    }
    /// A classe `m` como a filha `i` a vê: em `extends Mae<Item>`, o `E` dela é `Item`.
    fn com_argumentos(&self, i: usize, m: usize) -> Option<Classe> {
        let mut c = self.cs[m].c.clone();
        if !c.generica {
            return Some(c);
        }
        let args = &self.cs[i].c.mae.as_ref()?.args;
        // uma variável do tipo `E` no meio do código ficaria sem troca
        let corpos = format!("{:?}", c.metodos.iter().filter(|x| !x.estatico).map(|x| &x.corpo).collect::<Vec<_>>());
        if args.len() != c.parametros.len() || c.parametros.iter().any(|p| corpos.contains(&format!("TipoJ {{ nome: {p:?},"))) {
            return None;
        }
        fn troca(t: &mut TipoJ, ps: &[String], args: &[TipoJ]) {
            if let Some(k) = ps.iter().position(|p| *p == t.nome) {
                *t = TipoJ { dims: t.dims + args[k].dims, ..args[k].clone() };
                return;
            }
            t.args.iter_mut().for_each(|x| troca(x, ps, args));
        }
        let ps = std::mem::take(&mut c.parametros);
        let doc = c.metodos.iter_mut().filter(|x| !x.estatico).flat_map(|x| x.params.iter_mut().map(|p| &mut p.0).chain([&mut x.volta]));
        doc.chain(c.campos.iter_mut().filter(|f| !f.estatico).map(|f| &mut f.tipo)).chain(&mut c.mae).for_each(|t| troca(t, &ps, args));
        c.generica = false;
        Some(c)
    }
    fn achata_uma(&mut self, i: usize, feitas: &mut HashSet<usize>) {
        if !feitas.insert(i) || self.cs[i].excecao {
            return;
        }
        let Some(m) = self.cs[i].c.mae.clone().and_then(|m| self.acha(i, &m.nome)) else { return };
        self.achata_uma(m, feitas);
        if self.cs[m].aberta {
            return self.achata_comum(i, m);
        }
        let (Some(mae), mut c) = (self.com_argumentos(i, m), self.cs[i].c.clone()) else { return };
        // sem mãe do jogo não há o que ganhar, e classe comum pode ser usada como tipo
        let Some(avo) = &mae.mae else { return };
        if (!mae.abstrata && raiz_de(&self.fqn_lib(m, &avo.nome)).is_none()) || mae.bloco_estatico || self.ligada(m) {
            return;
        }
        let igual = |a: &Metodo, b: &Metodo| a.nome == b.nome && a.params.len() == b.params.len();
        // no Java, um método privado da mãe e o da filha com o mesmo nome são dois
        if mae.metodos.iter().any(|x| x.privado && !x.nome.is_empty() && c.metodos.iter().any(|y| igual(x, y))) {
            return;
        }
        let mut imp = self.cs[i].imports.clone();
        for x in &self.cs[m].imports {
            let fim = |x: &str| x.rsplit('.').next().unwrap_or("").to_string();
            match imp.iter().find(|y| fim(y) == fim(x)) {
                Some(y) if y != x => return,
                Some(_) => {}
                None => imp.push(x.clone()),
            }
        }
        if self.cs[m].pacote != self.cs[i].pacote || c.campos.iter().any(|f| mae.campos.iter().any(|g| g.nome == f.nome)) {
            return;
        }
        // o construtor da mãe entra no lugar do `super(...)`
        let mut construtores = vec![];
        for (k, x) in c.metodos.iter().enumerate().filter(|(_, x)| x.nome.is_empty()) {
            let mut corpo = x.corpo.clone().unwrap_or_default();
            if matches!(corpo.first(), Some(S::Expr(E::Ctor(false, _)))) {
                continue;
            }
            let args = match corpo.first() {
                Some(S::Expr(E::Ctor(true, a))) => {
                    let a = a.clone();
                    corpo.remove(0);
                    a
                }
                _ => vec![],
            };
            // a mãe sem construtor tem o que o Java cria: vazio
            let padrao = Metodo { nome: String::new(), generico: false, volta: x.volta.clone(), params: vec![], estatico: false, privado: false, varia: false, corpo: Some(vec![]) };
            let deles = || mae.metodos.iter().filter(|y| y.nome.is_empty());
            let mut bons = deles().chain((deles().count() == 0).then_some(&padrao)).filter(|y| y.params.len() == args.len());
            let (Some(y), None) = (bons.next(), bons.next()) else { return };
            let mut novo = vec![];
            let mut corpo_dela = y.corpo.clone().unwrap_or_default();
            for ((t, n), a) in y.params.iter().zip(&args) {
                if *a == E::Nome(n.clone()) {
                    if !fica_igual(y, n, t, x) {
                        return;
                    }
                    continue;
                }
                // o nome já é de um parâmetro da filha, ou aparece no que falta calcular: o da mãe ganha outro
                let mut n = n.clone();
                if x.params.iter().any(|p| p.1 == n) || args.iter().any(|a| format!("{a:?}").contains(&format!("Nome({n:?})"))) {
                    let outro = format!("{n}DaMae");
                    if x.params.iter().chain(&y.params).any(|p| p.1 == outro) || !corpo_dela.iter_mut().all(|s| renomeia_no(s, &n, &outro)) {
                        return;
                    }
                    n = outro;
                }
                novo.push(S::Local(t.clone(), n, Some(a.clone())));
            }
            novo.extend(corpo_dela);
            novo.extend(corpo);
            construtores.push((k, novo));
        }
        for (k, x) in construtores {
            c.metodos[k].corpo = Some(x);
        }
        // quem devolve `this` na mãe devolve a filha aqui
        let eu = |x: &Metodo| Metodo { volta: if x.volta.nome == mae.nome && x.volta.dims == 0 { TipoJ { nome: self.cs[i].c.nome.clone(), ..x.volta.clone() } } else { x.volta.clone() }, ..x.clone() };
        for x in mae.metodos.iter().filter(|x| !x.nome.is_empty() && !x.estatico) {
            match c.metodos.iter().any(|y| igual(x, y)) {
                true if x.corpo.is_none() => {}
                true => c.metodos.push(Metodo { nome: format!("super${}", x.nome), ..eu(x) }),
                false => c.metodos.push(eu(x)),
            }
        }
        c.campos.splice(0..0, mae.campos.iter().filter(|f| !f.estatico).cloned());
        c.mae = mae.mae;
        self.cs[i].herda = self.cs[m].herda.iter().copied().chain([m]).collect();
        (self.cs[i].c, self.cs[i].imports) = (c, imp);
    }

    /// Motivo para nem tentar a classe.
    fn recusa(&self, i: usize) -> Option<String> {
        let c = &self.cs[i].c;
        if c.generica && !self.absorvidas.contains(&i) {
            return Some("a classe é genérica".into());
        }
        if c.especie == Especie::Interface {
            let ruim = |x: &&TipoJ| !self.acha(i, &x.nome).is_some_and(|k| self.cs[k].aberta) && !self.sem_peso(i, &x.nome);
            return c.interfaces.iter().find(ruim).map(|x| format!("estende {}{}", x.nome, self.origem(i, &x.nome)));
        }
        if let Some(m) = c.mae.as_ref().filter(|_| !self.cs[i].excecao && self.cs[i].raiz.is_none()) {
            return Some(format!("estende {}{}", m.nome, self.origem(i, &m.nome)));
        }
        let serve = |x: &TipoJ| match self.acha(i, &x.nome) {
            Some(k) => self.funcional(k).is_some() || self.cs[k].aberta,
            None => self.sem_peso(i, &x.nome) || matches!(self.tipo(i, x), Ok(Func(..))),
        };
        if let Some(x) = c.interfaces.iter().find(|x| !serve(x)) {
            return Some(format!("implementa {}{}", x.nome, self.origem(i, &x.nome)));
        }
        if c.constantes.iter().any(|x| x.corpo) {
            return Some("enum com código em cada constante".into());
        }
        match (self.metodo_igual(i), c.metodos.iter().any(|m| m.nome == "hashCode" && m.params.is_empty())) {
            (None, false) => None,
            (Some(m), true) if matches!(c.especie, Especie::Classe | Especie::Record) && !self.cs[i].aberta && self.cs[i].raiz.is_none() && self.so_olha_o_seu(i, m) => None,
            _ => Some("tem equals ou hashCode próprio".into()),
        }
    }
    /// O `equals(Object)` escrito na classe.
    fn metodo_igual(&self, i: usize) -> Option<usize> {
        self.cs[i].c.metodos.iter().position(|m| m.nome == "equals" && m.params.len() == 1 && m.params[0].0.nome == "Object")
    }
    /// Se o `equals` só aceita objetos da própria classe: o parâmetro só aparece para ver se é um deles.
    fn so_olha_o_seu(&self, i: usize, m: usize) -> bool {
        let (d, n) = (format!("{:?}", self.cs[i].c.metodos[m].corpo), format!("Nome({:?})", self.cs[i].c.metodos[m].params[0].1));
        let minha = |x: &str| x.split('"').next().is_some_and(|x| self.acha(i, x) == Some(i));
        d.match_indices(&n).all(|(k, _)| {
            let (a, b) = (&d[..k], &d[k + n.len()..]);
            b.strip_prefix(", TipoJ { nome: \"").is_some_and(|b| a.ends_with("Eh(") && minha(b))
                || a.ends_with("args: [], dims: 0 }, ") && a.rsplit("Cast(TipoJ { nome: \"").next().is_some_and(minha)
                || a.ends_with("=\", ") && [", Este)", ", Nulo)"].iter().any(|x| b.starts_with(x))
                || a.ends_with("=\", Este, ")
                || a.ends_with("Chama(Some(") && b.starts_with("), \"getClass\", [])")
        })
    }
    fn origem(&self, i: usize, n: &str) -> String {
        match self.fqn_lib(i, n).as_str() {
            f if f.starts_with("net.minecraft.") || f.starts_with("com.mojang.") => ", do Minecraft".into(),
            f if f.starts_with("net.neoforged.") => ", do NeoForge".into(),
            f if f.starts_with("net.minecraftforge.") => ", do Forge".into(),
            f if f.starts_with("net.fabricmc.") => ", do Fabric".into(),
            f if f.starts_with("java.") || self.acha(i, n).is_some() => String::new(),
            f => format!(" ({f})"),
        }
    }
    fn funcional(&self, i: usize) -> Option<usize> {
        let c = &self.cs[i].c;
        let mut m = c.metodos.iter().enumerate().filter(|(_, m)| m.corpo.is_none());
        // um `type` do Rust não pode falar dele mesmo
        let um = m.next().filter(|(_, m)| !m.params.iter().map(|p| &p.0).chain([&m.volta]).any(|t| self.fala_de(i, t))).map(|x| x.0);
        (c.especie == Especie::Interface && c.interfaces.is_empty() && m.next().is_none() && !self.estendidas.contains(&i)).then_some(um).flatten()
    }
    fn fala_de(&self, i: usize, t: &TipoJ) -> bool {
        self.acha(i, &t.nome) == Some(i) || t.args.iter().any(|a| self.fala_de(i, a))
    }
    /// Interfaces do Java que não mudam nada para quem as implementa.
    fn sem_peso(&self, i: usize, n: &str) -> bool {
        self.acha(i, n).is_none() && ["java.lang.AutoCloseable", "java.io.Closeable", "java.io.Serializable", "java.lang.Cloneable", "net.fabricmc.api.ModInitializer", "net.fabricmc.api.ClientModInitializer"].contains(&self.fqn_lib(i, n).as_str())
    }
    /// Onde ficam os métodos e as constantes da classe: um `type` do Rust não pode ter os dele.
    pub fn lar(&self, i: usize) -> String {
        if self.funcional(i).is_some() { format!("{}Fn", self.cs[i].rust) } else { self.cs[i].rust.clone() }
    }
    /// Os nomes que os outros arquivos precisam importar para usar a classe.
    pub fn nomes(&self, i: usize) -> Vec<String> {
        let r = &self.cs[i].rust;
        if self.cs[i].aberta {
            vec![r.clone(), format!("{r}Dyn")]
        } else if self.funcional(i).is_some_and(|_| self.cs[i].c.metodos.len() > 1 || !self.cs[i].c.campos.is_empty()) {
            vec![r.clone(), format!("{r}Fn")]
        } else {
            vec![r.clone()]
        }
    }
    fn sub(&self, a: usize, b: usize) -> bool {
        a == b || self.todas_acima[a].contains(&b)
    }
    /// As classes que podem estar atrás do tipo aberto `t`.
    fn concretas(&self, t: usize) -> Vec<usize> {
        (0..self.cs.len()).filter(|k| self.sub(*k, t) && self.concreta(*k)).collect()
    }
    fn concreta(&self, k: usize) -> bool {
        let c = &self.cs[k];
        c.c.especie != Especie::Interface && !c.c.abstrata && !c.excecao && !self.sem.contains_key(&k)
    }
    /// Método de instância de `t` com esse nome e esses parâmetros.
    fn acha_igual(&self, t: usize, n: &str, ps: &[Ty]) -> Option<usize> {
        self.cs[t].c.metodos.iter().enumerate().position(|(k, m)| m.nome == n && !m.estatico && m.params.len() == ps.len() && self.params(t, k).is_ok_and(|q| q.iter().zip(ps).all(|(a, b)| a.sem_opt() == b.sem_opt())))
    }
    /// O método do tipo aberto por onde se chama `d.m`: o primeiro que o declarou, lá em cima.
    fn vaga_de(&self, d: usize, m: usize) -> R<(usize, usize)> {
        let (ps, r) = (self.params(d, m)?, self.volta(d, m)?);
        let n = &self.cs[d].c.metodos[m].nome;
        let mut v = (d, m);
        for a in &self.todas_acima[d] {
            if self.sem.contains_key(a) {
                continue;
            }
            if let Some(k) = self.acha_igual(*a, n, &ps).filter(|k| !self.cs[*a].c.metodos[*k].privado && self.volta(*a, *k).is_ok_and(|x| x.sem_opt() == r.sem_opt())) {
                // uma classe e uma interface sem parentesco podem ter o mesmo método: serve qualquer uma
                if v.0 == d || self.sub(v.0, *a) {
                    v = (*a, k);
                }
            }
        }
        Ok(v)
    }
    /// O código que roda quando se chama o método num objeto da classe `k`, a partir da mãe `desde`.
    fn implementa(&self, k: usize, n: &str, ps: &[Ty], so_acima: bool) -> Option<(usize, usize)> {
        let tem = |c: usize| self.acha_igual(c, n, ps).filter(|m| self.cs[c].c.metodos[*m].corpo.is_some()).map(|m| (c, m));
        let classe = |c: &usize| self.cs[*c].c.especie != Especie::Interface;
        let todas = &self.todas_acima[k];
        if let Some(x) = (!so_acima).then_some(k).into_iter().chain(todas.iter().copied().filter(classe)).find_map(tem) {
            return Some(x);
        }
        let v: Vec<(usize, usize)> = todas.iter().copied().filter(|c| !classe(c)).filter_map(tem).collect();
        // entre os prontos das interfaces, vale o da mais específica
        v.iter().copied().find(|(a, _)| !v.iter().any(|(b, _)| a != b && self.sub(*b, *a)))
    }
    /// A classe que declarou o campo que `i` tem.
    fn dono_de(&self, i: usize, n: &str) -> usize {
        self.todas_acima[i].iter().copied().rfind(|k| self.cs[*k].c.especie != Especie::Interface && self.cs[*k].c.campos.iter().any(|f| f.nome == n && !f.estatico)).unwrap_or(i)
    }

    /// Classe do mod com esse nome, vista de dentro da classe `de`.
    fn acha(&self, de: usize, nome: &str) -> Option<usize> {
        let Some(l) = self.lembra.get(de) else { return self.procura(de, nome) };
        if let Some(r) = l.borrow().achadas.get(nome) {
            return *r;
        }
        let r = self.procura(de, nome);
        l.borrow_mut().achadas.insert(nome.into(), r);
        r
    }
    fn procura(&self, de: usize, nome: &str) -> Option<usize> {
        if nome.contains('.') && nome.starts_with(|c: char| c.is_lowercase()) {
            return self.cs.iter().position(|x| x.fqn.replace('$', ".") == nome);
        }
        let (a, resto) = nome.split_once('.').map_or((nome, None), |(a, b)| (a, Some(b)));
        let filha = |m: usize, n: &str| self.cs.iter().position(|x| x.fora == Some(m) && x.c.nome == n);
        let mut k = Some(de);
        let mut r = None;
        while let (Some(i), None) = (k, r) {
            r = if self.cs[i].c.nome == a { Some(i) } else { filha(i, a) };
            k = self.cs[i].fora;
        }
        let fqn = self.cs[de].imports.iter().find(|x| x.rsplit('.').next() == Some(a)).cloned().unwrap_or_else(|| if self.cs[de].pacote.is_empty() { a.into() } else { format!("{}.{a}", self.cs[de].pacote) });
        let mut r = r.or_else(|| self.cs.iter().position(|x| x.fqn.replace('$', ".") == fqn))?;
        for n in resto.into_iter().flat_map(|x| x.split('.')) {
            r = filha(r, n)?;
        }
        Some(r)
    }
    /// Nome completo de um tipo que não é do mod.
    fn fqn_lib(&self, de: usize, nome: &str) -> String {
        let a = nome.split('.').next().unwrap_or(nome);
        match self.cs[de].imports.iter().find(|x| x.rsplit('.').next() == Some(a)) {
            Some(x) => format!("{x}{}", &nome[a.len()..]),
            None if nome.contains('.') && a.starts_with(|c: char| c.is_lowercase()) => nome.into(),
            None => format!("java.lang.{nome}"),
        }
    }

    fn falta_classe(&self, i: usize) -> String {
        format!("usa {}, que não foi convertida", self.cs[i].fqn.rsplit('.').next().unwrap_or("").replace('$', "."))
    }
    fn tipo(&self, de: usize, t: &TipoJ) -> R<Ty> {
        if t.dims > 0 {
            return Ok(Vet(Box::new(self.tipo(de, &TipoJ { dims: t.dims - 1, ..t.clone() })?)));
        }
        if let Some(i) = self.acha(de, &t.nome) {
            if self.sem.contains_key(&i) {
                return Err(self.falta_classe(i));
            }
            if self.absorvidas.contains(&i) {
                return Err(format!("usa {} como tipo, e ela virou parte de cada classe que a estende", self.cs[i].c.nome));
            }
            return Ok(if self.cs[i].excecao {
                Ex(self.cs[i].fqn.clone())
            } else if self.funcional(i).is_some() {
                Fun(i)
            } else if self.cs[i].aberta {
                Dyn(i)
            } else {
                Cls(i)
            });
        }
        let f = self.fqn_lib(de, &t.nome);
        let args = |n: usize| -> R<Vec<Ty>> {
            if t.args.len() != n {
                return Err(format!("{} sem dizer o tipo dos itens", t.nome));
            }
            t.args.iter().map(|x| self.tipo(de, x)).collect()
        };
        // o que sai de um arquivo TOML é um `Object`, e aqui um `Valor`
        if t.args.is_empty() && self.cs[de].imports.iter().any(|x| x.starts_with("com.electronwill.nightconfig.")) {
            let valor = L("Valor", vec![]);
            match f.as_str() {
                "java.lang.Object" => return Ok(valor),
                "java.util.List" | "java.util.Collection" => return Ok(L("Lista", vec![valor])),
                _ => {}
            }
        }
        if t.args.first().and_then(|a| self.acha(de, &a.nome)).is_some_and(|k| self.sem_igual.contains(&k)) && matches!(f.rsplit('.').next(), Some(n) if n.ends_with("Map") || n.ends_with("Set")) {
            return Err(format!("{} com chaves que têm uma função dentro", t.nome));
        }
        if let Some(x) = self.tipo_do_mundo(de, t, &f) {
            return x;
        }
        Ok(match f.strip_prefix("java.").unwrap_or(&f) {
            "lang.void" | "lang.Void" => Nada,
            "lang.boolean" | "lang.Boolean" => Bool,
            "lang.byte" | "lang.Byte" => I8,
            "lang.short" | "lang.Short" => I16,
            "lang.char" | "lang.Character" => U16,
            "lang.int" | "lang.Integer" => I32,
            "lang.long" | "lang.Long" => I64,
            "lang.float" | "lang.Float" => F32,
            "lang.double" | "lang.Double" => F64,
            "lang.String" | "lang.CharSequence" => Str,
            "lang.Number" | "com.google.gson.internal.LazilyParsedNumber" => L("Numero", vec![]),
            "jrust.JsonLido" => {
                self.pacotes.set(true);
                L("JsonLido", vec![])
            }
            "lang.Process" => L("Processo", vec![]),
            "lang.ProcessBuilder" => L("Chamada", vec![]),
            "lang.ProcessHandle" => L("Alca", vec![]),
            "lang.ProcessHandle.Info" => L("DadosDoProcesso", vec![]),
            "time.Instant" => L("Instante", vec![]),
            "net.fabricmc.loader.api.FabricLoader" => L("Mods", vec![]),
            "net.fabricmc.loader.api.ModContainer" | "net.fabricmc.loader.api.metadata.ModMetadata" => L("Carregado", vec![]),
            "net.fabricmc.loader.api.Version" => L("Versao", vec![]),
            "lang.Object" => {
                self.objeto.set(true);
                L("Objeto", vec![])
            }
            "util.List" | "util.ArrayList" => L("Lista", args(1)?),
            "util.Set" | "util.HashSet" | "util.LinkedHashSet" | "util.TreeSet" | "util.EnumSet" => L("Conjunto", chave(args(1)?)),
            "util.Collection" => L("Colecao", args(1)?),
            "util.Queue" | "util.Deque" | "util.ArrayDeque" | "util.concurrent.ConcurrentLinkedQueue" | "util.concurrent.ConcurrentLinkedDeque" => L("Fila_", args(1)?),
            "util.concurrent.CopyOnWriteArrayList" => L("Lista", args(1)?),
            "util.concurrent.atomic.AtomicInteger" => L("Atomo", vec![I32]),
            "util.concurrent.atomic.AtomicLong" => L("Atomo", vec![I64]),
            "util.concurrent.atomic.AtomicBoolean" => L("Atomo", vec![Bool]),
            "lang.ThreadLocal" => L("DaLinha", args(1)?),
            "util.Map" | "util.HashMap" | "util.LinkedHashMap" | "util.TreeMap" | "util.EnumMap" | "util.concurrent.ConcurrentMap" | "util.concurrent.ConcurrentHashMap" => L("Mapa", chave(args(2)?)),
            "util.Map.Entry" => L("Par", chave(args(2)?)),
            "util.Optional" => L("Option", args(1)?),
            "util.stream.Stream" => L("Fluxo", args(1)?),
            "nio.file.Path" => L("Caminho", vec![]),
            "nio.channels.FileChannel" => L("Canal", vec![]),
            "nio.channels.FileLock" => L("Tranca", vec![]),
            "nio.ByteBuffer" => L("Bytes", vec![]),
            "io.InputStream" | "security.DigestInputStream" => L("Entrada", vec![]),
            "security.MessageDigest" => L("Soma", vec![]),
            "lang.StringBuilder" => L("Montador", vec![]),
            "util.Random" => L("Sorte", vec![]),
            "lang.Runnable" => Func(vec![], Box::new(Nada), "run"),
            "util.function.Supplier" => Func(vec![], Box::new(args(1)?.remove(0)), "get"),
            "util.function.Consumer" => Func(args(1)?, Box::new(Nada), "accept"),
            "util.function.Predicate" => Func(args(1)?, Box::new(Bool), "test"),
            "util.function.Function" => {
                let mut a = args(2)?;
                let r = a.remove(1);
                Func(a, Box::new(r), "apply")
            }
            "util.function.UnaryOperator" => {
                let a = args(1)?;
                Func(a.clone(), Box::new(a[0].clone()), "apply")
            }
            "util.function.BinaryOperator" => {
                let a = args(1)?;
                Func(vec![a[0].clone(), a[0].clone()], Box::new(a[0].clone()), "apply")
            }
            "util.function.BiConsumer" => Func(args(2)?, Box::new(Nada), "accept"),
            "util.function.BiPredicate" => Func(args(2)?, Box::new(Bool), "test"),
            "util.function.BiFunction" => {
                let mut a = args(3)?;
                let r = a.remove(2);
                Func(a, Box::new(r), "apply")
            }
            "util.function.ToIntFunction" => Func(args(1)?, Box::new(I32), "applyAsInt"),
            "util.function.ToLongFunction" => Func(args(1)?, Box::new(I64), "applyAsLong"),
            "util.function.ToDoubleFunction" => Func(args(1)?, Box::new(F64), "applyAsDouble"),
            "util.function.IntFunction" => Func(vec![I32], Box::new(args(1)?.remove(0)), "apply"),
            "util.function.BooleanSupplier" => Func(vec![], Box::new(Bool), "getAsBoolean"),
            "util.function.IntSupplier" => Func(vec![], Box::new(I32), "getAsInt"),
            "util.function.LongSupplier" => Func(vec![], Box::new(I64), "getAsLong"),
            "util.function.DoubleSupplier" => Func(vec![], Box::new(F64), "getAsDouble"),
            "util.function.IntConsumer" => Func(vec![I32], Box::new(Nada), "accept"),
            "util.function.LongConsumer" => Func(vec![I64], Box::new(Nada), "accept"),
            "util.function.DoubleConsumer" => Func(vec![F64], Box::new(Nada), "accept"),
            "util.function.IntPredicate" => Func(vec![I32], Box::new(Bool), "test"),
            "util.function.IntUnaryOperator" => Func(vec![I32], Box::new(I32), "applyAsInt"),
            "util.function.IntBinaryOperator" => Func(vec![I32, I32], Box::new(I32), "applyAsInt"),
            "util.function.DoubleUnaryOperator" => Func(vec![F64], Box::new(F64), "applyAsDouble"),
            "util.concurrent.CompletableFuture" => {
                self.jogo.set(true);
                L("Futuro", args(1)?)
            }
            _ if f == "org.slf4j.Logger" => L("Registro", vec![]),
            _ if excecao(&f) => Ex(f),
            _ if do_pacote(&f).is_some() => {
                self.pacotes.set(true);
                L(do_pacote(&f).unwrap(), vec![])
            }
            _ => match do_jogo(&f) {
                Some(n) => {
                    self.jogo.set(true);
                    L(n, vec![])
                }
                None => return Err(format!("usa {}{}", t.nome, self.origem(de, &t.nome))),
            },
        })
    }
    fn rs(&self, t: &Ty) -> String {
        match t {
            Nada | Nulo => "()".into(),
            Bool => "bool".into(),
            I8 => "i8".into(),
            I16 => "i16".into(),
            U16 => "u16".into(),
            I32 => "i32".into(),
            I64 => "i64".into(),
            F32 => "f32".into(),
            F64 => "f64".into(),
            Str => "String".into(),
            Ex(_) => "Ex".into(),
            Cls(i) if self.cs[*i].c.especie == Especie::Enum => self.cs[*i].rust.clone(),
            Cls(i) => format!("Rc<{}>", self.cs[*i].rust),
            Dyn(i) => format!("Rc<dyn {}Dyn>", self.cs[*i].rust),
            L("Objeto", _) => "Rc<dyn Objeto>".into(),
            Fun(i) => self.cs[*i].rust.clone(),
            Func(p, r, _) => format!("Rc<dyn Fn({}) -> J<{}>>", p.iter().map(|x| self.rs(x)).collect::<Vec<_>>().join(", "), self.rs(r)),
            L("Tempo" | "Instante", _) => "i64".into(),
            L("Alca" | "DadosDoProcesso", _) => "()".into(),
            L("Atalho", _) => "Rc<Atalho>".into(),
            L("Dica", _) => "Componente".into(),
            L("Categoria", _) => "Id".into(),
            L("Hud" | "Fila" | "Registro" | "Hexa" | "Linha_" | "LeitorToml" | "Mods" | "Texturas" | "Avisos" | "IdAviso", _) => "()".into(),
            L("Leitor" | "Versao", _) => "String".into(),
            L("Arquivo", _) => "Caminho".into(),
            L("Textura" | "Recursos", _) => "Imagem".into(),
            L("Pose", _) => "Pincel".into(),
            L("Campo", _) => "Rc<Campo>".into(),
            L("Fluxo", a) => format!("Fluxo<'static, {}>", self.rs(&a[0])),
            L("Fila_", a) => format!("Lista<{}>", self.rs(&a[0])),
            L("Par", a) => format!("({}, {})", self.rs(&a[0]), self.rs(&a[1])),
            L(n, a) if a.is_empty() => itens::em_rust(n).unwrap_or(n).to_string(),
            L(n, a) => format!("{n}<{}>", a.iter().map(|x| self.rs(x)).collect::<Vec<_>>().join(", ")),
            Vet(x) => format!("Vetor<{}>", self.rs(x)),
            Opt(x) => format!("Option<{}>", self.rs(x)),
        }
    }
    fn nome(&self, t: &Ty) -> String {
        match t {
            Nulo => "null".into(),
            Opt(x) => format!("{} que pode ser null", self.nome(x)),
            _ => self.rs(t),
        }
    }
    fn anula(&mut self, vaga: &str) {
        self.mudou |= self.nulos.insert(vaga.into());
    }
    /// Se o lugar pode guardar `null`: um objeto, ou um número escrito como `Integer` no Java.
    fn aceita_nulo(&self, vaga: &str, t: &Ty) -> bool {
        if !t.copia() || self.caixas.contains(vaga) {
            return true;
        }
        let classe = |i: &str| i.parse::<usize>().ok().and_then(|i| self.cs.get(i));
        if let Some((i, resto)) = vaga.split_once('#') {
            let Some((m, x)) = resto.split_once(':') else { return false };
            let Some(m) = classe(i).and_then(|c| c.c.metodos.get(m.parse::<usize>().ok()?)) else { return false };
            return if x == "r" { em_caixa(&m.volta) } else { x.strip_prefix('p').and_then(|k| m.params.get(k.parse::<usize>().ok()?)).is_some_and(|p| em_caixa(&p.0)) };
        }
        let Some((i, n)) = vaga.split_once('.') else { return false };
        classe(i).is_some_and(|c| c.c.campos.iter().any(|f| f.nome == n && em_caixa(&f.tipo)) || c.c.partes.iter().any(|p| p.1 == n && em_caixa(&p.0)))
    }
    fn com_vaga(&self, t: Ty, vaga: &str) -> Ty {
        if self.nulos.contains(vaga) { t.com_opt() } else { t }
    }
    fn metodo_rust(&self, i: usize, m: usize) -> String {
        let Some(l) = self.lembra.get(i) else { return self.nomes_dos_metodos(i).swap_remove(m) };
        // o construtor que o record não escreveu entra depois, no fim
        if l.borrow().metodos.len() <= m {
            l.borrow_mut().metodos = self.nomes_dos_metodos(i);
        }
        l.borrow().metodos[m].clone()
    }
    fn nomes_dos_metodos(&self, i: usize) -> Vec<String> {
        // os nomes que o próprio código gerado chama e os dos campos estáticos
        let mut usados: HashSet<String> = ["texto", "ordem", "clone", "eq", "ne", "hash"].map(String::from).into();
        usados.extend(self.cs[i].c.campos.iter().filter(|x| x.estatico).map(|x| x.nome.clone()));
        let nome = |x: &Metodo| {
            let b = if x.nome.is_empty() { "novo".into() } else { cobra(&x.nome) };
            let (mut r, mut n) = (b.clone(), 1);
            while !usados.insert(r.clone()) {
                n += 1;
                r = format!("{}_{n}", b.trim_start_matches("r#"));
            }
            r
        };
        self.cs[i].c.metodos.iter().map(nome).collect()
    }
    fn params(&self, i: usize, m: usize) -> R<Vec<Ty>> {
        let me = &self.cs[i].c.metodos[m];
        me.params.iter().enumerate().map(|(k, (t, _))| Ok(self.com_vaga(self.tipo(i, t)?, &format!("{i}#{m}:p{k}")))).collect()
    }
    fn volta(&self, i: usize, m: usize) -> R<Ty> {
        let me = &self.cs[i].c.metodos[m];
        if me.nome.is_empty() {
            return Ok(if self.cs[i].excecao { Ex(self.cs[i].fqn.clone()) } else { Cls(i) });
        }
        Ok(self.com_vaga(self.tipo(i, &me.volta)?, &format!("{i}#{m}:r")))
    }
    /// Campos da instância, com os do record primeiro.
    fn campos(&self, i: usize) -> Vec<Campo> {
        let c = &self.cs[i].c;
        c.partes.iter().map(|(t, n)| Campo { nome: n.clone(), tipo: t.clone(), valor: None, estatico: false, fim: true, fora_do_json: false }).chain(c.campos.iter().filter(|x| !x.estatico).map(|x| Campo { fim: x.fim && !self.tardios.contains(&format!("{i}.{}", x.nome)), ..x.clone() })).collect()
    }
    fn campo_ty(&self, i: usize, c: &Campo) -> R<Ty> {
        let de = if self.todas_acima[i].is_empty() { i } else { self.dono_de(i, &c.nome) };
        Ok(self.com_vaga(self.tipo(de, &c.tipo)?, &format!("{i}.{}", c.nome)))
    }
    /// Se dá para comparar e guardar em conjunto pelo valor.
    fn tem_hash(&self, t: &Ty) -> bool {
        self.tem_hash_(t, &mut HashSet::new())
    }
    fn tem_hash_(&self, t: &Ty, vistos: &mut HashSet<usize>) -> bool {
        match t {
            L("Real", _) => true,
            F32 | F64 | Fun(_) | Func(..) | Ex(_) => false,
            L(n, a) => matches!(*n, "Lista" | "Conjunto" | "Mapa" | "Caminho" | "Option" | "Componente" | "Frase" | "Id" | "Objeto" | "Numero") && a.iter().all(|x| self.tem_hash_(x, vistos)),
            Opt(x) => self.tem_hash_(x, vistos),
            Dyn(i) => !self.sem_igual.contains(i),
            Cls(i) if self.metodo_igual(*i).is_some() => true,
            Cls(i) if self.cs[*i].c.especie == Especie::Record && vistos.insert(*i) => self.campos(*i).iter().all(|c| self.campo_ty(*i, c).is_ok_and(|t| matches!(t, F32 | F64) || self.tem_hash_(&t, vistos))),
            _ => true,
        }
    }
    fn tem_texto(&self, t: &Ty) -> bool {
        self.tem_texto_(t, &mut HashSet::new())
    }
    /// `vistos` são os records em volta: um pode ter uma lista dele mesmo.
    fn tem_texto_(&self, t: &Ty, vistos: &mut HashSet<usize>) -> bool {
        match t {
            Cls(i) if vistos.contains(i) => true,
            Cls(i) => matches!(self.cs[*i].c.especie, Especie::Record | Especie::Enum) && !self.cs[*i].c.metodos.iter().any(|m| m.nome == "toString") && (self.cs[*i].c.especie == Especie::Enum || {
                vistos.insert(*i);
                self.campos(*i).iter().all(|c| self.campo_ty(*i, c).is_ok_and(|t| self.tem_texto_(&t, vistos)))
            }),
            Dyn(_) | Fun(_) | Func(..) | Nada | Vet(_) => false,
            L(n, a) => matches!(*n, "Lista" | "Conjunto" | "Mapa" | "Fila_" | "Caminho" | "Montador" | "Valor" | "Versao" | "Numero" | "Real") && a.iter().all(|x| self.tem_texto_(x, vistos)),
            Opt(x) => self.tem_texto_(x, vistos),
            _ => true,
        }
    }

    /// O construtor que o Java cria sozinho. Vem antes de tudo, porque uma classe pode criar outra que ainda não passou.
    fn poe_construtor(&mut self, i: usize) {
        let c = &self.cs[i].c;
        if c.metodos.iter().any(|m| m.nome.is_empty()) || matches!(c.especie, Especie::Enum | Especie::Interface) || (self.cs[i].aberta && c.abstrata) || self.cs[i].excecao || self.absorvidas.contains(&i) {
            return;
        }
        let corpo = c.partes.iter().map(|(_, n)| S::Expr(E::Atrib("=".into(), Box::new(E::Campo(Box::new(E::Este), n.clone())), Box::new(E::Nome(n.clone()))))).collect();
        let m = Metodo { nome: String::new(), generico: false, volta: TipoJ { nome: "void".into(), args: vec![], dims: 0 }, params: c.partes.clone(), estatico: false, privado: false, varia: false, corpo: Some(corpo) };
        self.cs[i].c.metodos.push(m);
    }

    pub fn traduz(&mut self) -> Vec<Option<Pronta>> {
        (0..self.cs.len()).filter(|i| !self.sem.contains_key(i)).collect::<Vec<_>>().into_iter().for_each(|i| self.poe_construtor(i));
        loop {
            self.mudou = false;
            let mut v = vec![];
            for i in 0..self.cs.len() {
                v.push(if self.sem.contains_key(&i) { None } else { self.classe(i) });
            }
            for i in 0..self.cs.len() {
                if self.cs[i].aberta && !self.sem_igual.contains(&i) && self.concretas(i).into_iter().any(|k| !self.tem_hash(&Cls(k))) {
                    self.mudou |= self.sem_igual.insert(i);
                }
            }
            if !self.mudou {
                self.confere_ordem(&v);
            }
            if !self.mudou {
                return v;
            }
        }
    }

    fn classe(&mut self, i: usize) -> Option<Pronta> {
        let c = self.cs[i].c.clone();
        let nome = self.cs[i].rust.clone();
        let mut p = Pronta { metodos: vec![], codigo: String::new(), linhas: vec![], usa: BTreeSet::new(), avisos: vec![] };
        let mut o = format!("/// `{}`\n", self.cs[i].fqn);
        let falta = |s: &mut Projeto, m: String| {
            s.sem.insert(i, m);
            s.mudou = true;
            None
        };
        if let Some(m) = self.funcional(i) {
            let (ps, r) = match (self.params(i, m), self.volta(i, m)) {
                (Ok(a), Ok(b)) => (a, b),
                (Err(e), _) | (_, Err(e)) => return falta(self, e),
            };
            ps.iter().chain([&r]).for_each(|t| usa(t, &mut p.usa));
            let ps: Vec<_> = ps.iter().map(|t| self.rs(t)).collect();
            o += &format!("pub type {nome} = Rc<dyn Fn({}) -> J<{}>>;\n", ps.join(", "), self.rs(&r));
            if c.metodos.len() == 1 && c.campos.is_empty() {
                p.codigo = o;
                return Some(p);
            }
            o += &format!("pub struct {nome}Fn;\n");
        }
        let (aberta, funcional) = (self.cs[i].aberta, self.funcional(i));
        let nome = self.lar(i);
        let mut campos = vec![];
        let absorvida = self.absorvidas.contains(&i);
        for f in self.campos(i).into_iter().filter(|_| !absorvida) {
            match self.campo_ty(i, &f) {
                Ok(t) => campos.push((f, t)),
                Err(e) => return falta(self, e),
            }
        }
        campos.iter().for_each(|(_, t)| usa(t, &mut p.usa));
        if funcional.is_some() {
        } else if absorvida {
            o += &format!("pub struct {nome};\n");
        } else if aberta && (c.abstrata || c.especie == Especie::Interface) {
            o += &format!("pub struct {nome};\n");
        } else if c.especie == Especie::Enum {
            let ns: Vec<_> = c.constantes.iter().map(|x| x.nome.clone()).collect();
            o += &format!("#[allow(non_camel_case_types)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum {nome} {{\n{}}}\n", ns.iter().map(|n| format!("    {n},\n")).collect::<String>());
            o += &format!("impl {nome} {{\n    pub const TODOS: &'static [{nome}] = &[{}];\n}}\n", ns.iter().map(|n| format!("{nome}::{n}")).collect::<Vec<_>>().join(", "));
            o += &format!("impl Texto for {nome} {{\n    fn texto(&self) -> String {{\n        format!(\"{{self:?}}\")\n    }}\n}}\n");
            o += &format!("impl Ordenavel for {nome} {{\n    fn ordem(a: &Self, b: &Self) -> std::cmp::Ordering {{\n        (*a as i32).cmp(&(*b as i32))\n    }}\n}}\n");
            if !campos.is_empty() {
                match self.dados(i, &campos, &mut p.usa) {
                    Ok(x) => o += &x,
                    Err(e) => return falta(self, format!("dados do enum: {e}")),
                }
            }
        } else if self.cs[i].excecao {
            if !campos.is_empty() {
                return falta(self, "exceção com campos próprios".into());
            }
            o += &format!("pub struct {nome};\n");
        } else {
            let proprio = self.metodo_igual(i).is_some();
            let rec = c.especie == Especie::Record && !proprio;
            let igual = rec && self.tem_hash(&Cls(i));
            // com `dyn` num campo, o `derive` do Rust tenta tirar o valor do lugar
            let real = campos.iter().any(|(_, t)| matches!(t, F32 | F64 | Dyn(_) | L("Objeto", _)));
            if igual && !real {
                o += "#[derive(PartialEq, Eq, Hash)]\n";
            }
            o += &format!("pub struct {nome} {{\n");
            if let Some(r) = self.cs[i].raiz {
                self.jogo.set(true);
                o += &format!("    pub mae_: {r}Base,\n");
            }
            for (f, t) in &campos {
                o += &format!("    pub {}: {},\n", cobra(&f.nome), if f.fim { self.rs(t) } else { format!("RefCell<{}>", self.rs(t)) });
            }
            if proprio {
                o += "    pub eu_: std::rc::Weak<Self>,\n";
            }
            o += "}\n";
            if igual && real {
                // no Java, um record compara os números reais pelos bits
                let um = |f: &Campo, t: &Ty, eu: &str| match t {
                    F32 => format!("bits32({eu}.{})", cobra(&f.nome)),
                    F64 => format!("bits64({eu}.{})", cobra(&f.nome)),
                    _ => format!("{eu}.{}", cobra(&f.nome)),
                };
                let eq = campos.iter().map(|(f, t)| format!("PartialEq::eq(&{}, &{})", um(f, t, "self"), um(f, t, "o"))).collect::<Vec<_>>().join(" && ");
                let h = campos.iter().map(|(f, t)| format!("        std::hash::Hash::hash(&{}, h);\n", um(f, t, "self"))).collect::<String>();
                o += &format!("impl PartialEq for {nome} {{\n    fn eq(&self, o: &Self) -> bool {{\n        {eq}\n    }}\n}}\nimpl Eq for {nome} {{}}\nimpl std::hash::Hash for {nome} {{\n    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {{\n{h}    }}\n}}\n");
            }
            if proprio {
            } else if !rec {
                o += &format!("impl PartialEq for {nome} {{\n    fn eq(&self, o: &Self) -> bool {{\n        std::ptr::eq(self, o)\n    }}\n}}\nimpl Eq for {nome} {{}}\nimpl std::hash::Hash for {nome} {{\n    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {{\n        (self as *const Self as usize).hash(h)\n    }}\n}}\n");
            } else if self.tem_texto(&Cls(i)) {
                let f = campos.iter().map(|(f, _)| format!("{}={{}}", f.nome)).collect::<Vec<_>>().join(", ");
                let a = campos.iter().map(|(f, _)| format!(", self.{}.texto()", cobra(&f.nome))).collect::<String>();
                o += &format!("impl Texto for {nome} {{\n    fn texto(&self) -> String {{\n        format!(\"{}[{f}]\"{a})\n    }}\n}}\n", c.nome);
            }
        }
        if aberta {
            o += &self.trato(i, &mut p.usa);
        }
        o += &format!("impl {nome} {{\n");
        if aberta && self.descem.contains(&i) {
            o += &self.desce_para(i, &mut p.usa);
        }
        for f in c.campos.iter().filter(|x| x.estatico) {
            match self.constante(i, f, &mut p.usa) {
                Ok(x) => o += &x,
                Err(e) => {
                    self.mudou |= self.sem_const.insert(format!("{i}.{}", f.nome));
                    p.avisos.push(format!("campo {}: {e}", f.nome))
                }
            }
        }
        if self.carrega(i) {
            o += &self.poe_carga(i, &mut p.usa);
        }
        for m in 0..c.metodos.len() {
            // quem os faz é a classe de cada objeto, e o construtor da mãe vai dentro do da filha
            if (aberta || funcional.is_some()) && (c.metodos[m].corpo.is_none() || (c.abstrata && c.metodos[m].nome.is_empty())) {
                continue;
            }
            if absorvida && !c.metodos[m].estatico {
                continue;
            }
            // construtor privado e vazio: a classe só tem métodos estáticos
            let s = self.metodo(i, m, &mut p.usa);
            let a = o.lines().count();
            o += &s.codigo;
            p.linhas.push((a, o.lines().count()));
            p.metodos.push(s);
        }
        o += "}\n";
        if let Some(r) = self.cs[i].raiz.filter(|_| !absorvida) {
            o += &self.ligacao(i, r, &p.metodos, &mut p.avisos);
        }
        if let Some(m) = self.metodo_igual(i).filter(|_| self.concreta(i)) {
            match self.compara(i, m, &p) {
                Ok(x) => o += &x,
                Err(e) => return falta(self, e),
            }
        }
        if self.concreta(i) {
            match self.papeis(i, &mut p) {
                Ok(x) => o += &x,
                Err(e) => return falta(self, e),
            }
        }
        p.codigo = o;
        Some(p)
    }

    /// `equals` e `hashCode` da própria classe, para o Rust usar em listas e mapas.
    fn compara(&mut self, i: usize, m: usize, p: &Pronta) -> R<String> {
        let ruim = |n: &str| p.metodos.iter().find(|x| x.nome == n).and_then(|x| x.motivo.clone());
        if let Some(x) = ruim("equals") {
            return Err(format!("equals próprio: {x}"));
        }
        let h = self.cs[i].c.metodos.iter().position(|m| m.nome == "hashCode" && m.params.is_empty()).ok_or("equals sem hashCode")?;
        let (n, t) = (self.cs[i].rust.clone(), self.params(i, m)?.remove(0));
        let mut g = Gera::novo(self, i, format!("{i}#{m}"), true);
        g.fecho = 1;
        let o = g.conv(v("o.eu_.upgrade().unwrap()", Cls(i)), &t, None)?;
        let chama = |s: &Self, k: usize, a: &str| {
            let c = format!("{n}::{}(&self.eu_.upgrade().unwrap(){a})", s.metodo_rust(i, k));
            // uma exceção no meio da procura de um mapa não tem por onde sair
            if s.lancam.contains(&format!("{i}#{k}")) { format!("{c}.unwrap_or_else(|e| panic!(\"{{}}\", e.texto()))") } else { c }
        };
        let eq = chama(self, m, &format!(", {o}"));
        // sem o `hashCode` do mod, todos caem no mesmo lugar do mapa, e o `equals` separa
        let h = if ruim("hashCode").is_some() { "0".into() } else { chama(self, h, "") };
        Ok(format!("impl PartialEq for {n} {{\n    fn eq(&self, o: &Self) -> bool {{\n        std::ptr::eq(self, o) || {eq}\n    }}\n}}\nimpl Eq for {n} {{}}\nimpl std::hash::Hash for {n} {{\n    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {{\n        h.write_i32({h});\n    }}\n}}\n"))
    }
    /// O tipo aberto: um `trait` com os métodos que cada classe faz do seu jeito, e por onde chegar aos campos.
    fn trato(&self, i: usize, us: &mut BTreeSet<usize>) -> String {
        let n = &self.cs[i].rust;
        let maes: String = self.cs[i].acima.iter().filter(|m| !self.sem.contains_key(m)).map(|m| {
            us.insert(*m);
            format!("{}Dyn + ", self.cs[*m].rust)
        }).collect();
        let mut o = format!("pub trait {n}Dyn: {maes}Objeto {{\n");
        for m in self.vagas(i) {
            let (ps, r) = (self.params(i, m).unwrap_or_default(), self.volta(i, m).unwrap_or(Nada));
            ps.iter().chain([&r]).for_each(|t| usa(t, us));
            let ps: String = ps.iter().enumerate().map(|(k, t)| format!(", a{k}: {}", self.rs(t))).collect();
            o += &format!("    fn v{i}_{}(self: Rc<Self>{ps}) -> J<{}>;\n", self.metodo_rust(i, m).trim_start_matches("r#"), self.rs(&r));
        }
        for (f, t) in self.campos_abertos(i) {
            let t = self.rs(&t);
            o += &format!("    fn c{i}_{}(&self) -> {};\n", f.nome.replace('$', "_"), if f.fim { t } else { format!("&RefCell<{t}>") });
        }
        o + &format!("}}\nimpl PartialEq for dyn {n}Dyn {{\n    fn eq(&self, o: &Self) -> bool {{\n        self.igual(o.eu())\n    }}\n}}\nimpl Eq for dyn {n}Dyn {{}}\nimpl std::hash::Hash for dyn {n}Dyn {{\n    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {{\n        h.write_u64(self.espalha())\n    }}\n}}\n")
    }
    /// Os métodos que nascem no tipo aberto `i`.
    fn vagas(&self, i: usize) -> Vec<usize> {
        (0..self.cs[i].c.metodos.len()).filter(|m| {
            let me = &self.cs[i].c.metodos[*m];
            !me.nome.is_empty() && !me.estatico && !me.privado && !me.generico && self.vaga_de(i, *m) == Ok((i, *m))
        }).collect()
    }
    /// Os campos que nascem na classe aberta `i`.
    fn campos_abertos(&self, i: usize) -> Vec<(Campo, Ty)> {
        if self.cs[i].c.especie == Especie::Interface {
            return vec![];
        }
        self.campos(i).into_iter().filter(|f| self.dono_de(i, &f.nome) == i).filter_map(|f| self.campo_ty(i, &f).ok().map(|t| (f, t))).collect()
    }
    /// `instanceof` e cast para um tipo aberto: tenta cada classe que cabe nele.
    fn desce_para(&self, i: usize, us: &mut BTreeSet<usize>) -> String {
        let n = &self.cs[i].rust;
        let mut o = format!("    pub fn de__(o: Rc<dyn std::any::Any>) -> Option<Rc<dyn {n}Dyn>> {{\n");
        for k in self.concretas(i) {
            us.insert(k);
            o += &format!("        let o = match o.downcast::<{}>() {{\n            Ok(x) => return Some(x),\n            Err(o) => o,\n        }};\n", self.cs[k].rust);
        }
        o + "        None\n    }\n"
    }
    /// O que a classe `k` faz em cada tipo aberto acima dela.
    fn papeis(&mut self, k: usize, p: &mut Pronta) -> R<String> {
        let mut acima: Vec<usize> = self.todas_acima[k].iter().copied().chain(self.cs[k].aberta.then_some(k)).filter(|t| !self.sem.contains_key(t)).collect();
        acima.reverse();
        if acima.is_empty() && !self.objeto.get() {
            return Ok(String::new());
        }
        let n = self.cs[k].rust.clone();
        let enu = self.cs[k].c.especie == Especie::Enum;
        let texto = match self.implementa(k, "toString", &[], false) {
            Some((d, m)) if self.volta(d, m) == Ok(Str) => {
                p.usa.insert(d);
                let eu = if self.cs[d].aberta { format!("&(self as Rc<dyn {}Dyn>)", self.cs[d].rust) } else if enu { "*self".into() } else { "&self".into() };
                let c = format!("{}::{}({eu})", self.cs[d].rust, self.metodo_rust(d, m));
                if self.lancam.contains(&format!("{d}#{m}")) { c } else { format!("Ok({c})") }
            }
            None if self.tem_texto(&Cls(k)) => "Ok(Texto::texto(&*self))".into(),
            _ => format!("Err(nao_convertido(\"texto de {n}\"))"),
        };
        let mut o = format!(
            "impl Objeto for {n} {{\n    fn eu(&self) -> &dyn std::any::Any {{\n        self\n    }}\n    fn qualquer_(self: Rc<Self>) -> Rc<dyn std::any::Any> {{\n        self\n    }}\n    fn ident(&self) -> (std::any::TypeId, usize) {{\n        (std::any::TypeId::of::<Self>(), {})\n    }}\n    fn igual(&self, o: &dyn std::any::Any) -> bool {{\n        o.downcast_ref::<{n}>().is_some_and(|o| {})\n    }}\n    fn espalha(&self) -> u64 {{\n        {}\n    }}\n    fn em_texto_(self: Rc<Self>) -> J<String> {{\n        {texto}\n    }}\n}}\n",
            if enu { "*self as usize" } else { "self as *const Self as usize" },
            if self.tem_hash(&Cls(k)) { "self == o" } else { "self.ident() == o.ident()" },
            if self.tem_hash(&Cls(k)) { "espalha(self)" } else { "espalha(&self.ident())" },
        );
        for t in acima {
            p.usa.insert(t);
            o += &format!("impl {}Dyn for {n} {{\n", self.cs[t].rust);
            for m in self.vagas(t) {
                let (ps, r) = (self.params(t, m)?, self.volta(t, m)?);
                let nome = self.cs[t].c.metodos[m].nome.clone();
                let rn = self.metodo_rust(t, m).trim_start_matches("r#").to_string();
                let cab: String = ps.iter().enumerate().map(|(j, t)| format!(", a{j}: {}", self.rs(t))).collect();
                ps.iter().chain([&r]).for_each(|t| usa(t, &mut p.usa));
                let alvo = self.implementa(k, &nome, &ps, false);
                let parte = ps.is_empty() && self.cs[k].c.partes.iter().any(|x| x.1 == nome) && alvo.is_none_or(|a| a.0 != k);
                let de = format!("{t}#{m}:r");
                let mut g = Gera::novo(self, k, format!("{k}@{t}#{m}"), true);
                g.fecho = 1;
                let c = if parte {
                    let f = g.campo(k, Some(("self".into(), Cls(k))), &nome)?.ok_or("record sem o campo")?;
                    g.conv(f, &r, Some(&de)).map(|c| format!("Ok({c})"))
                } else if let Some((c, x)) = alvo {
                    (|| {
                        let mut a = vec![];
                        for (j, (de, para)) in ps.iter().zip(g.p.params(c, x)?).enumerate() {
                            a.push(g.conv(v(format!("a{j}"), de.clone()), &para, Some(&format!("{c}#{x}:p{j}")))?);
                        }
                        let eu = if g.p.cs[c].aberta { format!("&(self as Rc<dyn {}Dyn>)", g.p.cs[c].rust) } else if enu { "*self".into() } else { "&self".into() };
                        g.usa.insert(c);
                        let volta = g.p.volta(c, x)?;
                        let c_ = format!("{}::{}({})", g.p.cs[c].rust, g.p.metodo_rust(c, x), std::iter::once(eu).chain(a).collect::<Vec<_>>().join(", "));
                        let c_ = if g.p.lancam.contains(&format!("{c}#{x}")) { format!("{c_}?") } else { c_ };
                        Ok(if volta == Nada { format!("{c_};\n        Ok(())") } else { format!("Ok({})", g.conv(v(c_, volta), &r, Some(&de))?) })
                    })()
                } else {
                    p.avisos.push(format!("{nome}: a classe não tem este método de {}", g.p.cs[t].c.nome));
                    Err("não tem o método".into())
                };
                if let (Err(e), true) = (&c, parte || alvo.is_some()) {
                    p.avisos.push(format!("{nome}, visto como {}: {e}", g.p.cs[t].c.nome));
                }
                let c = c.unwrap_or_else(|e: String| format!("Err(nao_convertido({:?}))", format!("{}.{nome}: {e}", g.p.cs[k].c.nome)));
                p.usa.append(&mut g.usa);
                o += &format!("    fn v{t}_{rn}(self: Rc<Self>{cab}) -> J<{}> {{\n        {c}\n    }}\n", self.rs(&r));
            }
            for (f, ty) in self.campos_abertos(t) {
                let meu = self.campos(k).into_iter().find(|x| x.nome == f.nome).ok_or_else(|| format!("não achei o campo {}", f.nome))?;
                let (a, b) = (format!("{t}.{}", f.nome), format!("{k}.{}", f.nome));
                // a mãe e a filha guardam o mesmo campo: o que se descobre de um vale para o outro
                if self.nulos.contains(&a) != self.nulos.contains(&b) {
                    self.anula(&a);
                    self.anula(&b);
                }
                if !f.fim && meu.fim {
                    self.mudou |= self.tardios.insert(b);
                }
                let c = cobra(&f.nome);
                usa(&ty, &mut p.usa);
                let (r, c) = match (f.fim, meu.fim) {
                    (true, true) => (self.rs(&ty), format!("self.{c}.clone()")),
                    (true, false) => (self.rs(&ty), format!("valor_de(&self.{c})")),
                    _ => (format!("&RefCell<{}>", self.rs(&ty)), format!("&self.{c}")),
                };
                o += &format!("    fn c{t}_{}(&self) -> {r} {{\n        {c}\n    }}\n", f.nome.replace('$', "_"));
            }
            o += "}\n";
        }
        Ok(o)
    }

    /// Os dados de cada constante de um enum, criados uma vez só.
    fn dados(&mut self, i: usize, campos: &[(Campo, Ty)], us: &mut BTreeSet<usize>) -> R<String> {
        let n = self.cs[i].rust.clone();
        let c = self.cs[i].c.clone();
        let mut v = vec![];
        for k in &c.constantes {
            let mut g = Gera::novo(self, i, format!("{i}.{}", k.nome), true);
            g.fecho = 1;
            let m = g.acha_metodo(i, "", &k.args)?.ok_or("não achei o construtor")?;
            let a = g.argumentos(i, m, &k.args)?;
            if let Some(f) = g.falhou.take() {
                return Err(f);
            }
            if !g.o.is_empty() {
                return Err("valor com variável no meio".into());
            }
            us.append(&mut g.usa);
            let r = format!("{n}::{}({a})", self.metodo_rust(i, m));
            let lanca = self.lancam.contains(&format!("{i}#{m}"));
            if lanca {
                self.mudou |= self.lancam.insert(format!("{i}.{}", k.nome));
            }
            v.push(if lanca { format!("{r}?") } else { r });
        }
        let mut o = format!("pub struct {n}Dados {{\n");
        for (f, t) in campos {
            if !f.fim {
                return Err(format!("{} muda", f.nome));
            }
            o += &format!("    pub {}: {},\n", cobra(&f.nome), self.rs(t));
        }
        let q = v.len();
        o += &format!("}}\nimpl {n} {{\n    fn dados__() -> J<[Rc<{n}Dados>; {q}]> {{\n        thread_local!(static V: J<[Rc<{n}Dados>; {q}]> = (|| -> J<[Rc<{n}Dados>; {q}]> {{ Ok([{}]) }})());\n        V.with(|v| v.clone())\n    }}\n    pub fn dados(&self) -> Rc<{n}Dados> {{\n        Self::dados__().unwrap_or_else(|e| panic!(\"{n}: {{}}\", e.texto()))[*self as usize].clone()\n    }}\n}}\n", v.join(", "));
        Ok(o)
    }
    /// Liga os métodos que o mod trocou aos que o jogo chama.
    fn ligacao(&self, i: usize, raiz: &str, ms: &[Saida], avisos: &mut Vec<String>) -> String {
        let n = &self.cs[i].rust;
        let base = match raiz {
            "Rolo" => "rolo",
            "Linha" => "linha",
            _ => "base",
        };
        let mut o = format!("impl {raiz}V for {n} {{\n    fn {base}(&self) -> &{raiz}Base {{\n        &self.mae_\n    }}\n");
        if raiz == "Tela" {
            o += "    fn qualquer(self: Rc<Self>) -> Rc<dyn std::any::Any> {\n        self\n    }\n";
        }
        if raiz == "Rolo" && ["extractListBackground", "extractListSeparators", "extractScrollbar"].iter().any(|m| !self.cs[i].c.metodos.iter().any(|x| x.nome == *m)) {
            avisos.push("a lista usa o fundo ou a barra do Minecraft, que aqui têm um desenho mais simples".into());
        }
        if raiz == "Item" {
            avisos.extend(self.valores_divididos(i));
        }
        let lista = TROCAS.iter().find(|x| x.0 == raiz).map_or(&[][..], |x| x.1);
        for (m, me) in self.cs[i].c.metodos.iter().enumerate().filter(|x| !x.1.estatico) {
            let Some((_, r, ps, volta)) = lista.iter().find(|x| x.0 == me.nome && (x.2.len() == me.params.len() || sem_ponteiro(x.2).is_some_and(|c| c.len() == me.params.len()))) else {
                if if raiz == "Item" { itens::ITEM_SEM_CHAMADA } else { SEM_CHAMADA }.contains(&me.nome.as_str()) {
                    avisos.push(format!("{}: o código foi lido, mas o jogo ainda não chama esse método no Horizon", me.nome));
                }
                continue;
            };
            // `ServerPlayer` e `Player` aqui são um tipo só; no Java, com outro tipo o método não troca o do jogo
            if raiz == "Item" {
                let outro = |(t, quer): (&(TipoJ, String), &Ty)| match (quer, self.fqn_lib(i, &t.0.nome).as_str()) {
                    (L("Nivel", _), f) => f != "net.minecraft.world.level.Level",
                    (L("Ente", _), "net.minecraft.world.entity.player.Player") => false,
                    (L("Ente", _), f) => f != "net.minecraft.world.entity.LivingEntity" || t.1 == me.params[1].1,
                    _ => false,
                };
                if me.params.iter().zip(ps.iter()).any(outro) {
                    continue;
                }
            }
            let volta = &if *volta == PECAS { L("Lista", vec![L("Peca", vec![])]) } else { volta.clone() };
            // na 26.4.1 o ponteiro e a parte do tique vêm dentro do `GuiGraphicsExtractor`
            let curta = sem_ponteiro(ps).filter(|_| ps.len() != me.params.len());
            let leva = curta.clone().unwrap_or((0..ps.len()).collect());
            if self.params(i, m).ok().map(|v| v.into_iter().map(|t| self.como_troca(t)).collect::<Vec<_>>()) != Some(leva.iter().map(|k| ps[*k].clone()).collect()) || self.volta(i, m).ok().as_ref() != Some(volta) || !ms.iter().any(|s| s.chave == format!("{i}#{m}")) {
                avisos.push(format!("{}: o jogo não consegue chamar esta versão do método", me.nome));
                continue;
            }
            let a: Vec<String> = ps.iter().enumerate().map(|(k, t)| format!(", a{k}: {}", self.rs(t))).collect();
            let b: Vec<String> = leva.iter().map(|k| format!(", {}", self.da_troca(format!("a{k}"), &ps[*k]))).collect();
            let c = format!("{n}::{}(&self{})", self.metodo_rust(i, m), b.concat());
            let aponta = curta.map_or(String::new(), |_| format!("a0.aponta(a1, a2, {});\n        ", ps.iter().position(|t| *t == F32).map_or("a0.quadro().3".into(), |k| format!("a{k}"))));
            let c = match (self.lancam.contains(&format!("{i}#{m}")), volta) {
                (true, _) => c,
                (_, Nada) => format!("{c};\n        Ok(())"),
                _ => format!("Ok({c})"),
            };
            o += &format!("    fn {r}(self: Rc<Self>{}) -> J<{}> {{\n        {aponta}{c}\n    }}\n", a.concat(), self.rs(volta));
        }
        o + "}\n"
    }
    /// A classe por onde o jogo começa o mod, e como chamar o construtor dela.
    pub fn entrada(&self, prontas: &[Option<Pronta>]) -> Option<String> {
        let i = self.cs.iter().enumerate().position(|(i, x)| x.c.entrada && prontas[i].is_some())?;
        let mut v = self.cs[i].c.metodos.iter().enumerate().filter(|x| x.1.nome.is_empty());
        let (m, None) = (v.next()?.0, v.next()) else { return None };
        let a = match self.params(i, m).ok()?.as_slice() {
            [] => "",
            [L("Eventos", _)] => "eventos",
            _ => return None,
        };
        let c = format!("{}::{}::{}({a})", self.cs[i].modulo, self.cs[i].rust, self.metodo_rust(i, m));
        Some(if self.lancam.contains(&format!("{i}#{m}")) { format!("{c}.map(|_| ())") } else { format!("Ok(drop({c}))") })
    }
    /// O Fabric cria cada classe do `fabric.mod.json` e chama um método dela, na ordem do arquivo.
    pub fn entrada_do_fabric<'a>(&self, prontas: &[Option<Pronta>], comecos: impl Iterator<Item = (&'a str, &'static str)>) -> Option<String> {
        let (mut o, mut algum) = (String::new(), false);
        for (classe, n) in comecos {
            let c = self.cs.iter().position(|x| x.fqn == classe).ok_or_else(|| format!("o fabric.mod.json começa por {classe}, que não existe no mod"));
            let c = c.and_then(|i| if prontas[i].is_some() { self.comeco(i, n) } else { None }.ok_or_else(|| format!("{classe}.{n}: o começo do mod não foi convertido")));
            algum |= c.is_ok();
            // o começo que faltou não impede os outros, e o motivo aparece no registro do jogo
            o += &format!("jogo::roda({});\n    ", c.unwrap_or_else(|m| format!("Err(apoio::nao_convertido({m:?}))")));
        }
        algum.then_some(o + "Ok(())")
    }
    /// Os métodos que o NeoForge chama pela anotação para montar os modelos do mod: a classe, o método e a
    /// função de `desenhos.rs` que os recebe.
    pub fn assinantes(&self) -> Vec<(usize, usize, &'static str)> {
        let evento = |i: usize, t: &TipoJ| match self.tipo(i, t) {
            Ok(Cls(k)) => EVENTOS_DE_CAMADAS.iter().find(|e| self.cs[k].fqn == format!("{EV_CAMADAS}${}", e.0)).map(|e| e.1),
            _ => None,
        };
        let da_classe = |(i, x): (usize, &Info)| x.c.metodos.iter().enumerate().filter(|(_, m)| x.c.ouvem.contains(&m.quem()) && m.params.len() == 1).filter_map(|(k, m)| Some((i, k, evento(i, &m.params[0].0)?))).collect::<Vec<_>>();
        self.cs.iter().enumerate().flat_map(da_classe).collect()
    }
    /// O método estático `n` da classe `fqn`, como um `J<()>`, se ele e quem ele chama foram convertidos.
    pub fn chamada_fixa(&self, prontas: &[Option<Pronta>], fqn: &str, n: &str, args: &str) -> R<String> {
        let i = self.cs.iter().position(|x| x.fqn == fqn).ok_or("a classe sumiu")?;
        let m = self.cs[i].c.metodos.iter().position(|x| x.nome == n).ok_or("o método sumiu")?;
        self.chamada_de(prontas, i, m, args)
    }
    /// O mesmo, pelo lugar da classe e do método: o nome pode ter mais de uma versão.
    pub fn chamada_de(&self, prontas: &[Option<Pronta>], i: usize, m: usize, args: &str) -> R<String> {
        let p = prontas[i].as_ref().ok_or_else(|| self.sem.get(&i).cloned().unwrap_or_default())?;
        if let Some(x) = p.metodos.iter().find(|x| x.chave == format!("{i}#{m}")).and_then(|x| x.motivo.clone()) {
            return Err(x);
        }
        let c = format!("{}::{}::{}({args})", self.cs[i].modulo, self.cs[i].rust, self.metodo_rust(i, m));
        Ok(if self.lancam.contains(&format!("{i}#{m}")) { c } else { format!("Ok({c})") })
    }
    /// `new Classe().metodo()`, como um `J<()>`.
    fn comeco(&self, i: usize, n: &str) -> Option<String> {
        let ms = || self.cs[i].c.metodos.iter().enumerate();
        let (c, _) = ms().find(|x| x.1.nome.is_empty() && x.1.params.is_empty())?;
        let (m, _) = ms().find(|x| x.1.nome == n && x.1.params.is_empty())?;
        let (r, novo, metodo) = (format!("{}::{}", self.cs[i].modulo, self.cs[i].rust), self.metodo_rust(i, c), self.metodo_rust(i, m));
        let lanca = |m: usize| self.lancam.contains(&format!("{i}#{m}"));
        if self.cs[i].aberta || self.cs[i].c.abstrata {
            return None;
        }
        let faz = format!("x.{metodo}()");
        let faz = if lanca(m) { faz } else { format!("Ok({faz})") };
        Some(if lanca(c) { format!("{r}::{novo}().and_then(|x| {faz})") } else { format!("{{ let x = {r}::{novo}(); {faz} }}") })
    }

    /// Se carregar a classe `i` pode falhar: algum valor estático dela, ou de uma mãe, lança uma exceção.
    fn carrega(&self, i: usize) -> bool {
        let meu = |k: usize| {
            let c = &self.cs[k].c;
            c.campos.iter().filter(|f| f.estatico).map(|f| &f.nome).chain(c.constantes.iter().map(|x| &x.nome)).any(|n| self.lancam.contains(&format!("{k}.{n}")) && !self.sem_const.contains(&format!("{k}.{n}")))
        };
        let meu = |k: usize| self.cs[k].c.bloco_estatico || meu(k);
        !self.sem.contains_key(&i) && (meu(i) || self.cs[i].herda.iter().any(|k| !self.sem.contains_key(k) && meu(*k)))
    }
    /// A função que dá valor aos campos estáticos que podem falhar.
    fn poe_carga(&self, i: usize, us: &mut BTreeSet<usize>) -> String {
        let mut o = String::new();
        if let Some(m) = self.cs[i].herda.last().filter(|m| self.carrega(**m)) {
            us.insert(*m);
            o += &format!("{}::carrega__, ", self.lar(*m));
        }
        let c = &self.cs[i].c;
        if c.constantes.iter().any(|x| self.lancam.contains(&format!("{i}.{}", x.nome))) {
            o += "|| Self::dados__().map(|_| ()), ";
        }
        let bloco = c.metodos.iter().position(|m| m.nome == BLOCO).map(|m| format!("Self::{}, ", self.metodo_rust(i, m)));
        for (k, f) in c.campos.iter().enumerate() {
            if k == c.campos_antes {
                o += bloco.as_deref().unwrap_or_default();
            }
            let vaga = format!("{i}.{}", f.nome);
            if !f.estatico || constante_do_java(f) || self.sem_const.contains(&vaga) {
                continue;
            }
            let (n, x) = (f.nome.replace('$', "_"), if f.fim { "" } else { "|_| ()" });
            // com um bloco `static`, até os que não falham precisam nascer na ordem
            if self.lancam.contains(&vaga) {
                o += &format!("|| Self::{n}__({x}).map(|_| ()), ");
            } else if bloco.is_some() && !(f.fim && matches!(f.valor, Some(E::Int(_) | E::Long(_) | E::Bool(_) | E::Char(_) | E::Real(..) | E::Txt(_)))) {
                o += &format!("|| {{ let _ = Self::{n}({x}); Ok(()) }}, ");
            }
        }
        if c.campos.len() <= c.campos_antes {
            o += bloco.as_deref().unwrap_or_default();
        }
        format!("    pub fn carrega__() -> J<()> {{\n        thread_local!(static V: Carga = Carga::default());\n        V.with(|v| v.carrega({:?}, &[{o}]))\n    }}\n", self.cs[i].fqn)
    }
    fn constante(&mut self, i: usize, f: &Campo, us: &mut BTreeSet<usize>) -> R<String> {
        let n = &f.nome.replace('$', "_");
        let vaga = format!("{i}.{}", f.nome);
        let t = self.tipo(i, &f.tipo)?;
        let t = if f.fim { t } else { self.com_vaga(t, &vaga) };
        usa(&t, us);
        let e = match &f.valor {
            Some(e) => e.clone(),
            None if f.fim => return Err("campo estático sem valor inicial".into()),
            None if t == Bool => E::Bool(false),
            None if t.num() => E::Int(0),
            None => E::Nulo,
        };
        if let Some(m) = self.fora_de_ordem.get(&vaga) {
            return Err(m.clone());
        }
        let mut g = Gera::novo(self, i, vaga.clone(), true);
        g.fecho = 1;
        let x = g.expr(&e, Some(&t));
        let chama = std::mem::take(&mut g.chama);
        g.p.inicio.insert(vaga.clone(), chama);
        let x = x?;
        if let Some(m) = g.falhou.take() {
            return Err(m);
        }
        if !g.o.is_empty() {
            return Err("valor inicial com variável no meio".into());
        }
        if !f.fim {
            let c = g.conv(x, &t, Some(&vaga))?;
            us.append(&mut g.usa);
            let r = self.rs(&t);
            if self.lancam.contains(&vaga) {
                return Ok(format!("    #[allow(non_snake_case)]\n    pub fn {n}__<X>(f: impl FnOnce(&RefCell<{r}>) -> X) -> J<X> {{\n        thread_local!(static V: J<RefCell<{r}>> = (|| -> J<{r}> {{ Ok({c}) }})().map(RefCell::new));\n        V.with(|v| v.as_ref().map(f).map_err(|e| e.clone()))\n    }}\n"));
            }
            return Ok(format!("    #[allow(non_snake_case)]\n    pub fn {n}<X>(f: impl FnOnce(&RefCell<{r}>) -> X) -> X {{\n        thread_local!(static V: RefCell<{r}> = RefCell::new((|| -> J<{r}> {{ Ok({c}) }})().unwrap_or_else(|e| panic!(\"{n}: {{}}\", e.texto()))));\n        V.with(f)\n    }}\n"));
        }
        if x.lit && matches!(e, E::Txt(_)) {
            return Ok(format!("    pub const {n}: &'static str = {};\n", x.c));
        }
        let simples = matches!(e, E::Int(_) | E::Long(_) | E::Bool(_) | E::Char(_) | E::Real(..));
        let c = g.conv(x, &t, None)?;
        us.append(&mut g.usa);
        let r = self.rs(&t);
        if self.lancam.contains(&vaga) {
            return Ok(format!("    #[allow(non_snake_case)]\n    pub fn {n}__() -> J<{r}> {{\n        thread_local!(static V: J<{r}> = (|| -> J<{r}> {{ Ok({c}) }})());\n        V.with(|v| v.clone())\n    }}\n"));
        }
        Ok(if simples && t.copia() {
            format!("    pub const {n}: {r} = {c};\n")
        } else {
            format!("    #[allow(non_snake_case)]\n    pub fn {n}() -> {r} {{\n        thread_local!(static V: {r} = (|| -> J<{r}> {{ Ok({c}) }})().unwrap_or_else(|e| panic!(\"{n}: {{}}\", e.texto())));\n        V.with(|v| v.clone())\n    }}\n")
        })
    }

    fn metodo(&mut self, i: usize, m: usize, us: &mut BTreeSet<usize>) -> Saida {
        let me = self.cs[i].c.metodos[m].clone();
        let chave = format!("{i}#{m}");
        let rn = self.metodo_rust(i, m);
        let mut s = Saida { chave: chave.clone(), nome: if me.nome.is_empty() { "construtor".into() } else if me.nome == BLOCO { "bloco static".into() } else { me.nome.clone() }, motivo: None, codigo: String::new(), chama: BTreeSet::new() };
        let (ps, r) = match (self.params(i, m), self.volta(i, m)) {
            (Ok(a), Ok(b)) if !me.generico => (a, b),
            (Err(e), _) | (_, Err(e)) => {
                s.motivo = Some(e);
                s.codigo = format!("    // {rn}: não convertido, {}\n", s.motivo.as_deref().unwrap_or(""));
                return s;
            }
            _ => {
                s.motivo = Some("método genérico".into());
                s.codigo = format!("    // {rn}: não convertido, método genérico\n");
                return s;
            }
        };
        ps.iter().chain([&r]).for_each(|t| usa(t, us));
        let mudou = self.mudou;
        let mut falhou = None;
        let corpo = match self.barrados.get(&chave).cloned().or_else(|| self.so_parece_troca(i, m, &ps)) {
            Some(b) => Err(b),
            None => {
                let mut g = Gera::novo(self, i, chave.clone(), me.estatico);
                if me.nome == BLOCO {
                    g.pode_lancar();
                } else if (me.estatico || me.nome.is_empty() && g.p.cs[i].c.especie != Especie::Enum) && g.p.carrega(i) {
                    g.chama_o_bloco(i);
                    let c = g.falha("Self::carrega__()".into());
                    g.l(format!("{c};"));
                }
                let r = g.corpo(m, &me, &ps, &r);
                s.chama = std::mem::take(&mut g.chama);
                falhou = g.falhou.take();
                let (o, mut u) = (std::mem::take(&mut g.o), std::mem::take(&mut g.usa));
                r.map(|_| {
                    us.append(&mut u);
                    o
                })
            }
        };
        let enu = self.cs[i].c.especie == Especie::Enum;
        let mut a: Vec<String> = match self.este_ty(i, me.nome.is_empty()) {
            _ if me.estatico || me.nome.is_empty() => vec![],
            Cls(_) => vec![if enu { "self" } else { "self: &Rc<Self>" }.into()],
            t => vec![format!("este: &{}", self.rs(&t))],
        };
        a.extend(ps.iter().zip(&me.params).zip(nomes_dos_params(&me)).map(|((t, (_, n)), r)| format!("{}{r}: {}", if muda(&format!("{:?}", me.corpo), n) { "mut " } else { "" }, self.rs(t))));
        if corpo.is_err() {
            // quem chama recebe um erro com o motivo, em vez de derrubar o jogo
            self.mudou |= self.lancam.insert(chave.clone());
        }
        let lanca = self.lancam.contains(&chave);
        let rt = if enu && me.nome.is_empty() { format!("Rc<{}Dados>", self.cs[i].rust) } else { self.rs(&r) };
        let rt = if lanca { format!(" -> J<{rt}>") } else if r == Nada { String::new() } else { format!(" -> {rt}") };
        let cab = format!("    pub fn {rn}({}){rt} {{\n", a.join(", "));
        s.codigo = match corpo {
            Ok(o) => {
                s.motivo = falhou.map(|m| format!("em parte: {m}"));
                let nota = s.motivo.as_ref().map_or(String::new(), |m| format!("    /// NÃO CONVERTIDO, {}\n", m.replace('\n', " ")));
                format!("{nota}{cab}{o}    }}\n")
            }
            Err(e) => {
                let t = format!("    /// NÃO CONVERTIDO: {}\n{cab}        Err(nao_convertido({:?}))\n    }}\n", e.replace('\n', " "), format!("{}.{}: {e}", self.cs[i].c.nome, s.nome));
                s.motivo = Some(e);
                // o que o corpo recusado marcou pode ficar: só deixa a assinatura mais larga
                self.mudou |= mudou;
                t
            }
        };
        s
    }

    /// O tipo de `this` dentro da classe.
    fn este_ty(&self, i: usize, construtor: bool) -> Ty {
        if self.funcional(i).is_some() { Fun(i) } else if self.cs[i].aberta && !construtor { Dyn(i) } else { Cls(i) }
    }
    /// Métodos que compilam, mas acabam chamando algum que não foi convertido.
    /// Chamar pelo tipo aberto pode cair em qualquer classe que faz aquele método.
    /// O método tem os tipos de um da mãe só aqui: para o Java, `int` e `Integer` são outros, e a filha fica com os dois.
    fn so_parece_troca(&self, i: usize, m: usize, ps: &[Ty]) -> Option<String> {
        let me = &self.cs[i].c.metodos[m];
        if me.nome.is_empty() || me.estatico {
            return None;
        }
        let fim = |t: &TipoJ| (t.nome.rsplit('.').next().unwrap_or("").to_string(), t.dims);
        let outro = |a: &&usize| self.acha_igual(**a, &me.nome, ps).is_some_and(|k| self.cs[**a].c.metodos[k].params.iter().zip(&me.params).any(|(x, y)| fim(&x.0) != fim(&y.0)));
        self.todas_acima[i].iter().find(outro).map(|a| format!("{} de {} tem parâmetros de outro tipo, e no Java são dois métodos", me.nome, self.cs[*a].c.nome))
    }
    fn feitos(&self) -> HashMap<String, HashSet<String>> {
        let mut feitos: HashMap<String, HashSet<String>> = HashMap::new();
        for k in (0..self.cs.len()).filter(|k| self.concreta(*k)) {
            for t in self.todas_acima[k].iter().copied().chain([k]).filter(|t| self.cs[*t].aberta && !self.sem.contains_key(t)) {
                for m in self.vagas(t) {
                    let Ok(ps) = self.params(t, m) else { continue };
                    if let Some((c, x)) = self.implementa(k, &self.cs[t].c.metodos[m].nome, &ps, false) {
                        feitos.entry(format!("{t}#{m}")).or_default().insert(format!("{c}#{x}"));
                    }
                }
            }
        }
        feitos
    }
    /// O Java dá valor aos campos estáticos na ordem do arquivo, quando a classe carrega; aqui, cada um nasce na
    /// primeira leitura. Só vai o campo em que isso dá no mesmo.
    fn confere_ordem(&mut self, ps: &[Option<Pronta>]) {
        let feitos = self.feitos();
        let vazio = BTreeSet::new();
        let metodos: HashMap<&str, &BTreeSet<String>> = ps.iter().flatten().flat_map(|p| &p.metodos).map(|m| (m.chave.as_str(), &m.chama)).collect();
        let alcanca = |k: &String| {
            let (mut vistos, mut fila) = (BTreeSet::new(), vec![k.clone()]);
            while let Some(x) = fila.pop() {
                let novos = self.inicio.get(&x).or_else(|| metodos.get(x.as_str()).copied()).unwrap_or(&vazio);
                fila.extend(novos.iter().chain(feitos.get(&x).into_iter().flatten()).filter(|y| vistos.insert((*y).clone())).cloned());
            }
            vistos
        };
        let classe = |k: &str| k.split(['.', '#']).next().and_then(|x| x.parse::<usize>().ok()).unwrap_or(usize::MAX);
        let todos: Vec<(String, BTreeSet<String>)> = self.inicio.keys().map(|k| (k.clone(), alcanca(k))).collect();
        let mut tocadas: HashMap<usize, BTreeSet<usize>> = HashMap::new();
        for (k, v) in &todos {
            tocadas.entry(classe(k)).or_default().extend(v.iter().map(|x| classe(x)));
        }
        let mut ruins = vec![];
        for (k, v) in &todos {
            let i = classe(k);
            let onde = |x: &str| self.cs[classe(x)].c.campos.iter().position(|f| x.split_once('.').is_some_and(|x| x.1 == f.nome));
            let ruim = v.iter().filter(|x| x.contains('.')).find_map(|x| {
                let (j, n) = (classe(x), x.split_once('.')?.1);
                Some(if x == k || j == i && onde(x) >= onde(k) {
                    format!("valor inicial que lê {n} antes de ele existir")
                } else if !self.cs[j].c.campos[onde(x)?].fim {
                    format!("valor inicial que depende de {n}, que muda")
                } else if j != i && tocadas.get(&j).is_some_and(|t| t.contains(&i)) {
                    format!("valor inicial que depende da ordem em que o Java carrega {} e {}", self.cs[i].c.nome, self.cs[j].c.nome)
                } else {
                    return None;
                })
            });
            ruins.extend(ruim.map(|m| (k.clone(), m)));
        }
        // o bloco `static` que, por um método, chega a um campo que só ganha valor depois dele
        let mut blocos = vec![];
        for (i, c) in self.cs.iter().enumerate() {
            let Some(b) = c.c.metodos.iter().position(|m| m.nome == BLOCO) else { continue };
            let k = format!("{i}#{b}");
            let v = alcanca(&k);
            let tarde = c.c.campos.iter().skip(c.c.campos_antes).find(|f| f.estatico && f.valor.is_some() && !constante_do_java(f) && v.contains(&format!("{i}.{}", f.nome)));
            blocos.extend(tarde.map(|f| (k, format!("bloco static que chega a {}, que só ganha valor depois", f.nome))));
        }
        // sem o bloco, o campo que ele preenche ficaria com outro valor, calado
        let dep = self.dependem(ps);
        for s in ps.iter().flatten().flat_map(|p| &p.metodos).filter(|s| dep.contains_key(&s.chave) || s.motivo.as_ref().is_some_and(|m| !m.starts_with("em parte"))) {
            let i = classe(&s.chave);
            let Some(b) = self.cs[i].c.metodos.iter().find(|m| m.nome == BLOCO).filter(|_| self.apelido(&s.chave).ends_with(".bloco static")) else { continue };
            let (v, d) = (alcanca(&s.chave), format!("{:?}", b.corpo));
            for f in self.cs[i].c.campos.iter().filter(|f| f.estatico && !constante_do_java(f)) {
                let k = format!("{i}.{}", f.nome);
                // um texto igual ao nome do campo não é o campo
                let d = d.replace(&format!("Txt({:?})", f.nome), "");
                if v.contains(&k) || d.contains("Fora(") || d.contains(&format!("{:?})", f.nome)) || d.contains(&format!("{:?}, ", f.nome)) {
                    self.mudou |= self.sem_bloco.insert(k, s.chave.clone()).is_none();
                }
            }
        }
        for (k, m) in blocos {
            self.mudou |= self.barrados.insert(k, m).is_none();
        }
        for (k, m) in ruins {
            self.mudou |= self.fora_de_ordem.insert(k, m).is_none();
        }
    }
    pub fn dependem(&self, ps: &[Option<Pronta>]) -> HashMap<String, String> {
        let todos: HashMap<&str, &Saida> = ps.iter().flatten().flat_map(|p| &p.metodos).map(|m| (m.chave.as_str(), m)).collect();
        let feitos = self.feitos();
        // o valor inicial de um campo estático chama métodos como um método qualquer
        let campos: Vec<(&String, &BTreeSet<String>)> = self.inicio.iter().collect();
        let mut ruins: HashMap<String, String> = todos.values().filter(|m| m.motivo.is_some()).map(|m| (m.chave.clone(), String::new())).collect();
        loop {
            let novos: Vec<_> = todos.values().map(|m| (&m.chave, &m.chama)).chain(campos.iter().copied()).filter(|(k, _)| !ruins.contains_key(*k)).filter_map(|(k, chama)| chama.iter().flat_map(|c| std::iter::once(c).chain(feitos.get(c).into_iter().flatten())).filter(|c| *c != k).find(|c| ruins.contains_key(*c)).map(|c| (k.clone(), self.apelido(c)))).collect();
            if novos.is_empty() {
                break;
            }
            ruins.extend(novos);
        }
        ruins.retain(|_, v| !v.is_empty());
        ruins
    }
    fn apelido(&self, chave: &str) -> String {
        if let Some((i, n)) = chave.split_once('.') {
            return format!("{}.{n}", self.cs[i.parse::<usize>().unwrap_or(0)].c.nome);
        }
        let (i, m) = chave.split_once('#').unwrap_or(("0", "0"));
        let c = &self.cs[i.parse::<usize>().unwrap_or(0)].c;
        let n = &c.metodos[m.parse::<usize>().unwrap_or(0)].nome;
        format!("{}.{}", c.nome, if n.is_empty() { "construtor" } else if n == BLOCO { "bloco static" } else { n })
    }
}

fn usa(t: &Ty, s: &mut BTreeSet<usize>) {
    match t {
        Cls(i) | Dyn(i) | Fun(i) => {
            s.insert(*i);
        }
        L(_, a) => a.iter().for_each(|x| usa(x, s)),
        Func(a, r, _) => a.iter().chain([&**r]).for_each(|x| usa(x, s)),
        Vet(x) | Opt(x) => usa(x, s),
        _ => {}
    }
}
/// Troca o nome de uma variável. Devolve `false` se achou algo que não sabe percorrer.
fn renomeia_no(s: &mut S, de: &str, para: &str) -> bool {
    match s {
        S::Expr(e) => renomeia(e, de, para),
        S::Local(_, n, e) => n != de && n != para && e.as_mut().is_none_or(|e| renomeia(e, de, para)),
        S::Bloco(v) => v.iter_mut().all(|s| renomeia_no(s, de, para)),
        S::Se(e, a, b) => renomeia(e, de, para) && renomeia_no(a, de, para) && b.as_mut().is_none_or(|b| renomeia_no(b, de, para)),
        _ => !format!("{s:?}").contains(&format!("{de:?}")),
    }
}
fn renomeia(e: &mut E, de: &str, para: &str) -> bool {
    let r = |e: &mut E| renomeia(e, de, para);
    match e {
        E::Nome(n) => {
            if n == de {
                *n = para.into();
            }
            true
        }
        E::Campo(a, _) | E::Un(_, a) | E::Pos(_, a) | E::Cast(_, a) => r(a),
        E::Bin(_, a, b) | E::Atrib(_, a, b) | E::Indice(a, b) => r(a) && r(b),
        E::Cond(a, b, c) => r(a) && r(b) && r(c),
        E::Chama(a, _, v) => a.as_mut().is_none_or(|a| r(a)) && v.iter_mut().all(r),
        E::Abre(a, ..) => r(a),
        E::Ctor(_, v) | E::Novo(_, v, _) => v.iter_mut().all(r),
        _ => !format!("{e:?}").contains(&format!("{de:?}")),
    }
}
/// Se o código muda a variável `n` depois de criada.
fn muda(d: &str, n: &str) -> bool {
    let alvo = format!("Nome({n:?})");
    d.match_indices(&alvo).any(|(i, _)| {
        let a = d[..i].trim_end_matches("\", ");
        a.len() < i && { let o = a.rsplit('"').next().unwrap_or(""); let k = &a[..a.len() - o.len()]; k.ends_with("Atrib(\"") || ((o == "++" || o == "--") && (k.ends_with("Un(\"") || k.ends_with("Pos(\""))) }
    })
}

/// Nome em `jogo.rs` de um tipo do Minecraft ou do NeoForge. Os nomes são os da 26.3 em diante.
fn do_jogo(fqn: &str) -> Option<&'static str> {
    Some(match fqn.strip_prefix("net.minecraft.").or(fqn.strip_prefix("net.neoforged."))? {
        "client.Minecraft" => "Jogo",
        "client.gui.Gui" => "Gui",
        "client.gui.Hud" => "Hud",
        "client.gui.Font" => "Fonte",
        "client.gui.GuiGraphicsExtractor" => "Pincel",
        "client.gui.screens.Screen" => "Tela",
        "client.gui.components.AbstractWidget" | "client.gui.components.AbstractButton" => "Peca",
        "client.gui.components.Tooltip" => "Dica",
        "client.renderer.texture.TextureResources" => "Recursos",
        "client.gui.narration.NarrationElementOutput" => "Narracao",
        "client.input.InputWithModifiers" => "Modos",
        "client.KeyMapping" => "Atalho",
        "client.KeyMapping.Category" => "Categoria",
        "network.chat.Component" | "network.chat.MutableComponent" => "Componente",
        "resources.Identifier" => "Id",
        "util.FormattedCharSequence" => "Frase",
        "client.gui.components.EditBox" => "Campo",
        "client.gui.components.events.GuiEventListener" | "client.gui.narration.NarratableEntry" => "Peca",
        "client.gui.components.toasts.SystemToast.SystemToastId" => "IdAviso",
        "client.input.MouseButtonEvent" => "Clique",
        "bus.api.IEventBus" => "Eventos",
        "neoforge.client.event.ScreenEvent.Init.Post" => "EvTela",
        "neoforge.client.event.ClientTickEvent.Post" => "EvTique",
        "neoforge.client.event.RegisterKeyMappingsEvent" => "EvTeclas",
        _ => return None,
    })
}
/// Nome em `pacotes.rs` de um tipo das bibliotecas que vêm com o Java e com o Minecraft.
fn do_pacote(fqn: &str) -> Option<&'static str> {
    Some(match fqn {
        "java.util.zip.ZipFile" => "Zip",
        "java.util.zip.ZipEntry" => "ZipItem",
        "java.util.zip.ZipInputStream" => "ZipFluxo",
        "java.util.jar.Manifest" | "java.util.jar.Attributes" => "Manifesto",
        "com.google.gson.Gson" | "com.google.gson.GsonBuilder" => "Gson",
        "com.mojang.blaze3d.platform.NativeImage" => "Imagem",
        _ => match fqn.strip_prefix("com.electronwill.nightconfig.")? {
            "core.Config" | "core.UnmodifiableConfig" | "core.CommentedConfig" | "core.UnmodifiableCommentedConfig" => "Config",
            _ => return None,
        },
    })
}
/// Tela do próprio jogo, pelo nome que o Horizon dá a ela.
fn tela_nativa(fqn: &str) -> Option<&'static str> {
    Some(match fqn.strip_prefix("net.minecraft.client.gui.screens.")? {
        "TitleScreen" => "title",
        "PauseScreen" => "paused",
        _ => return None,
    })
}
/// O que a criatura veste, em `HumanoidRenderState`.
const VESTES: &[&str] = &["headEquipment", "chestEquipment", "legsEquipment", "feetEquipment"];
const EV_CAMADAS: &str = "net.neoforged.neoforge.client.event.EntityRenderersEvent";
const EVENTOS_DE_CAMADAS: &[(&str, &str)] = &[("RegisterLayerDefinitions", "em_moldes"), ("AddLayers", "em_camadas")];
/// Os métodos que o jogo chama: nome no Java, nome em `jogo.rs`, parâmetros e volta.
type Troca = (&'static str, &'static str, &'static [Ty], Ty);
const PINCEL: Ty = L("Pincel", vec![]);
const CLIQUE: Ty = L("Clique", vec![]);
/// `List<GuiEventListener>`: uma constante do Rust não guarda o tipo inteiro.
const PECAS: Ty = L("Pecas", vec![]);
/// Quais parâmetros sobram quando o `Pincel` já diz onde está o ponteiro.
fn sem_ponteiro(ps: &[Ty]) -> Option<Vec<usize>> {
    let v: Vec<usize> = (0..ps.len()).filter(|k| !matches!(ps[*k], I32 | F32)).collect();
    (ps.first() == Some(&PINCEL) && v.len() < ps.len()).then_some(v)
}
const TROCAS: &[(&str, &[Troca])] = &[
    ("Item", &[
        ("use", "usa", &[L("Nivel", vec![]), L("Ente", vec![]), L("Mao", vec![])], L("Resultado", vec![])),
        ("useOn", "usa_em", &[L("Uso", vec![])], L("Resultado", vec![])),
        ("interactLivingEntity", "usa_em_criatura", &[L("Pilha", vec![]), L("Ente", vec![]), L("Ente", vec![]), L("Mao", vec![])], L("Resultado", vec![])),
        ("appendHoverText", "dica", &[L("Pilha", vec![]), L("ParteDaDica", vec![]), L("ParteDaDica", vec![]), L("LinhasDaDica", vec![]), L("ParteDaDica", vec![])], Nada),
    ]),
    ("Rolo", &[
        ("getRowWidth", "largura_da_linha", &[], I32),
        ("getRowLeft", "esquerda_da_linha", &[], I32),
        ("scrollBarX", "x_da_barra", &[], I32),
        ("extractListBackground", "fundo_da_lista", &[PINCEL], Nada),
        ("extractListSeparators", "divisas", &[PINCEL], Nada),
        ("extractScrollbar", "barra", &[PINCEL, I32, I32], Nada),
    ]),
    ("Linha", &[
        ("extractContent", "conteudo", &[PINCEL, I32, I32, Bool, F32], Nada),
        ("mouseClicked", "clica", &[CLIQUE, Bool], Bool),
        ("children", "filhos", &[], PECAS),
        ("narratables", "faladas", &[], PECAS),
    ]),
    ("Tela", &[
        ("init", "init", &[], Nada),
        ("getNarrationMessage", "falado", &[], L("Componente", vec![])),
        ("extractRenderState", "desenha", &[PINCEL, I32, I32, F32], Nada),
        ("extractBackground", "fundo", &[PINCEL, I32, I32, F32], Nada),
        ("mouseScrolled", "rola", &[F64, F64, F64, F64], Bool),
        ("onClose", "fecha", &[], Nada),
        ("removed", "saiu", &[], Nada),
        ("tick", "tique", &[], Nada),
        ("shouldCloseOnEsc", "sai_com_esc", &[], Bool),
    ]),
    ("Peca", &[
        ("onPress", "aperta", &[L("Modos", vec![])], Nada),
        ("updateWidgetNarration", "fala", &[L("Narracao", vec![])], Nada),
        ("extractContents", "conteudo", &[PINCEL, I32, I32, F32], Nada),
    ]),
];
/// Métodos do Minecraft que o mod pode trocar e que ninguém chama do lado de cá.
const SEM_CHAMADA: &[&str] = &["getNarrationMessage", "narratables", "updateWidgetNarration", "isPauseScreen", "mouseClicked", "mouseReleased", "mouseDragged", "mouseMoved", "keyPressed", "keyReleased", "charTyped", "repositionElements", "added", "resize", "extractWidgetRenderState", "extractTooltip"];
/// Se o código só lê a coleção `n`: percorre ou chama um método de leitura, sem guardar nem passar adiante.
fn so_lida(d: &str, n: &str) -> bool {
    let alvo = format!("Nome({n:?})");
    d.match_indices(&alvo).all(|(i, _)| {
        let (a, b) = (&d[..i], &d[i + alvo.len()..]);
        let le = a.ends_with("Chama(Some(") && LEITURAS.iter().any(|m| b.starts_with(&format!("), {m:?}, ")));
        // Cada(tipo, "x", coleção, corpo)
        let percorre = a.strip_suffix("\", ").and_then(|a| a.rsplit_once('"')).is_some_and(|(a, _)| a.ends_with(" }, "));
        le || percorre
    })
}

struct Laco {
    java: Option<String>,
    quebra: String,
    /// `continue 'x` ou `break 'x`.
    segue: String,
}
struct Local {
    rust: String,
    t: Ty,
    vaga: String,
    /// O tipo escrito no Java, quando se sabe: `int` e `Integer` são o mesmo `Ty`.
    java: Option<TipoJ>,
    /// O nome de um `instanceof X nome`: é um `Option`, mas onde o Java deixa usá-lo ele nunca é `null`.
    achada: bool,
}
/// Quantas expressões um método pode ter, contando as que são lidas mais de uma vez.
const EXPRESSOES: usize = 300_000;
/// Métodos do Java que devolvem uma vista: ela acompanha a coleção de onde saiu.
const VISTAS: &[&str] = &["subList", "keySet", "reversed", "entrySet", "values", "valueMap"];
/// Métodos que só leem a coleção, na hora.
const LEITURAS: &[&str] = &["size", "isEmpty", "contains", "stream", "forEach", "get", "getFirst", "getLast", "indexOf", "toString", "equals"];

struct Gera<'a> {
    p: &'a mut Projeto,
    i: usize,
    chave: String,
    estatico: bool,
    o: String,
    escopos: Vec<HashMap<String, Local>>,
    vistos: HashMap<String, usize>,
    /// Bloco do `try` em volta. `None` separa uma função da outra.
    tenta: Vec<Option<String>>,
    lacos: Vec<Laco>,
    rotulo: Option<String>,
    este: String,
    este_t: Ty,
    /// Construtor antes do objeto existir: campos já preenchidos.
    pre: Option<HashSet<String>>,
    /// Quantas funções anônimas estão em volta.
    fecho: usize,
    volta: Option<Ty>,
    vaga_volta: Option<String>,
    corpo: String,
    ident: usize,
    usa: BTreeSet<usize>,
    chama: BTreeSet<String>,
    rot: usize,
    /// Por que uma função dentro do código ficou de fora.
    falhou: Option<String>,
    lidas: usize,
    /// Os `let` de `guarda`, à espera de quem os vai escrever.
    guardados: Vec<String>,
    /// Quem pediu a próxima expressão só vai ler o resultado, na hora.
    so_le: bool,
    /// A próxima expressão é `super.metodo(...)`, e o resultado dela volta para o jogo sem ninguém olhar.
    volta_super: bool,
}

type Args<'x> = &'x [E];

impl<'a> Gera<'a> {
    fn novo(p: &'a mut Projeto, i: usize, chave: String, estatico: bool) -> Self {
        let este_t = p.este_ty(i, false);
        Gera { este: if matches!(este_t, Cls(_)) { "self" } else { "este" }.into(), este_t, p, i, chave, estatico, o: String::new(), escopos: vec![HashMap::new()], vistos: HashMap::new(), tenta: vec![None], lacos: vec![], rotulo: None, pre: None, fecho: 0, volta: None, vaga_volta: None, corpo: String::new(), ident: 2, usa: BTreeSet::new(), chama: BTreeSet::new(), rot: 0, falhou: None, lidas: 0, guardados: vec![], volta_super: false, so_le: false }
    }
    fn l(&mut self, s: impl AsRef<str>) {
        self.o += &"    ".repeat(self.ident);
        self.o += s.as_ref();
        self.o += "\n";
    }
    fn dentro<X>(&mut self, f: impl FnOnce(&mut Self) -> R<X>) -> R<X> {
        self.ident += 1;
        self.escopos.push(HashMap::new());
        let r = f(self);
        self.escopos.pop();
        self.ident -= 1;
        r
    }
    fn novo_rot(&mut self, x: &str) -> String {
        self.rot += 1;
        format!("'{x}{}", self.rot)
    }
    fn declara(&mut self, n: &str, t: Ty) -> (String, Ty, String) {
        let k = self.vistos.entry(n.into()).or_default();
        *k += 1;
        let vaga = format!("{}:{n}{k}", self.chave);
        let t = self.p.com_vaga(t, &vaga);
        usa(&t, &mut self.usa);
        let rust = nome_livre(n, |x| self.escopos.iter().flatten().any(|(m, l)| m != n && l.rust == x));
        self.escopos.last_mut().unwrap().insert(n.into(), Local { rust: rust.clone(), t: t.clone(), vaga: vaga.clone(), java: None, achada: false });
        (rust, t, vaga)
    }
    fn anota(&mut self, n: &str, t: &TipoJ) {
        if let Some(l) = self.escopos.last_mut().and_then(|s| s.get_mut(n)).filter(|_| t.nome != "var") {
            l.java = Some(t.clone());
        }
    }
    /// O tipo da expressão no Java, quando dá para saber sem dúvida.
    fn tipo_java(&self, e: &E) -> Option<TipoJ> {
        let int = || Some(TipoJ { nome: "int".into(), args: vec![], dims: 0 });
        let campo = |i: usize, n: &str| self.p.cs[i].c.campos.iter().find(|f| f.nome == n).map(|f| f.tipo.clone()).or_else(|| self.p.cs[i].c.partes.iter().find(|p| p.1 == n).map(|p| p.0.clone()));
        match e {
            E::Int(_) | E::Long(_) | E::Char(_) | E::Real(..) | E::Bool(_) | E::Bin(..) => int(),
            E::Un(o, _) if o != "++" && o != "--" => int(),
            E::Un(_, a) | E::Pos(_, a) | E::Atrib(_, a, _) => self.tipo_java(a),
            E::Cast(t, _) => Some(t.clone()),
            E::Nome(n) => match self.local(n) {
                Some(l) => l.java.clone(),
                None => campo(self.i, n),
            },
            E::Campo(a, n) if **a == E::Este => campo(self.i, n),
            E::Campo(_, n) if n == "length" && !self.p.cs.iter().any(|c| c.c.campos.iter().any(|f| f.nome == *n) || c.c.partes.iter().any(|f| f.1 == *n)) => int(),
            E::Indice(a, _) => self.tipo_java(a).and_then(|t| Some(TipoJ { dims: t.dims.checked_sub(1)?, ..t })),
            E::Chama(None, n, _) => {
                let mut v = self.p.cs[self.i].c.metodos.iter().filter(|m| m.nome == *n).map(|m| &m.volta);
                let t = v.next()?;
                v.all(|x| x == t).then(|| t.clone())
            }
            E::Chama(Some(_), n, _) if ["size", "length", "charAt", "indexOf", "lastIndexOf"].contains(&n.as_str()) && !self.p.cs.iter().any(|c| c.c.metodos.iter().any(|m| m.nome == *n)) => int(),
            _ => None,
        }
    }
    /// Se um número está numa caixa (`Integer`) ou solto (`int`).
    fn em_caixa(&self, e: &E) -> Option<bool> {
        let t = self.tipo_java(e).filter(|t| t.dims == 0)?;
        match t.nome.as_str() {
            "int" | "long" | "short" | "byte" | "char" | "float" | "double" | "boolean" => Some(false),
            "Integer" | "Long" | "Short" | "Byte" | "Character" | "Float" | "Double" | "Boolean" => Some(true),
            _ => None,
        }
    }

    /// Usa um `J<T>`: no erro, sai do método ou do `try` em volta.
    fn falha(&mut self, c: String) -> String {
        if let Some(Some(l)) = self.tenta.last() {
            return format!("tenta!({l}, {c})");
        }
        self.pode_lancar();
        format!("{c}?")
    }
    fn pode_lancar(&mut self) {
        // o valor inicial de um campo estático também pode falhar
        if self.fecho == 0 || (self.fecho == 1 && !self.chave.contains('#')) {
            self.p.mudou |= self.p.lancam.insert(self.chave.clone());
        }
    }
    fn lanca(&mut self, c: &str) -> String {
        if let Some(Some(l)) = self.tenta.last() {
            return format!("break {l} Err({c});");
        }
        self.pode_lancar();
        format!("return Err({c});")
    }

    // ---- valores ----

    fn fecha(&self, x: V) -> V {
        match &x.fmt {
            Some((f, a)) => v(if a.is_empty() { format!("{:?}.to_string()", f.replace("{{", "{").replace("}}", "}")) } else { format!("format!({f:?}, {})", a.join(", ")) }, Str),
            None => x,
        }
    }
    /// O valor, pronto para guardar.
    fn dono(&self, x: V) -> String {
        let x = self.fecha(x);
        if x.lit {
            format!("{}.to_string()", x.c)
        } else if x.lugar && !x.t.copia() && !self.eh_enum(&x.t) {
            format!("{}.clone()", x.c)
        } else {
            x.c
        }
    }
    fn eh_enum(&self, t: &Ty) -> bool {
        match t {
            Cls(i) => self.p.cs[*i].c.especie == Especie::Enum,
            Opt(x) => x.copia() || self.eh_enum(x),
            _ => false,
        }
    }
    fn refe(&self, x: V) -> String {
        let x = self.fecha(x);
        if x.lit { x.c } else { format!("&{}", x.c) }
    }
    /// Um objeto que não é `null`; se for, lança a exceção do Java.
    fn cheio(&mut self, x: V) -> V {
        let x = self.fecha(x);
        match x.t.clone() {
            Opt(t) => {
                let c = self.dono(x);
                v(self.falha(format!("{c}.ok_or_else(nulo)")), *t)
            }
            _ => x,
        }
    }
    fn conv(&mut self, x: V, t: &Ty, vaga: Option<&str>) -> R<String> {
        let x = self.fecha(x);
        if x.t == *t {
            return Ok(self.dono(x));
        }
        match (&x.t, t) {
            (Nulo, Opt(_)) => Ok("None".into()),
            (Nulo, _) => match vaga {
                Some(g) if self.p.aceita_nulo(g, t) => {
                    self.p.anula(g);
                    Ok("None".into())
                }
                _ => Err("null onde o tradutor não esperava".into()),
            },
            (Opt(a), Opt(b)) if matches!((&**a, &**b), (Cls(_) | L("Campo", _), L(..)) | (Cls(_) | Dyn(_), Dyn(_) | Fun(_) | Func(..)) | (_, L("Objeto" | "Numero", _))) => {
                let c = self.conv(v("x", (**a).clone()), b, None)?;
                Ok(format!("{}.map(|x| {c})", self.dono(x)))
            }
            (Opt(a), Opt(b)) if matches!((&**a, &**b), (Ex(_), Ex(_))) => Ok(self.dono(x)),
            (Opt(a), Opt(b)) => Err(format!("não sei passar {} para {}", self.p.nome(a), self.p.nome(b))),
            (_, Opt(b)) => Ok(format!("Some({})", self.conv(x, b, None)?)),
            (Opt(_), _) => {
                if let Some(g) = vaga.filter(|g| self.p.aceita_nulo(g, t)) {
                    self.p.anula(g);
                }
                let x = self.cheio(x);
                self.conv(x, t, None)
            }
            (a, b) if a.num() && b.num() => {
                let c = self.dono(x.clone());
                if let (Ok(n), false) = (c.parse::<i64>(), matches!(b, F32 | F64)) {
                    // o número já sai cortado, como no Java
                    return Ok(match b {
                        I8 => (n as i8).to_string(),
                        I16 => (n as i16).to_string(),
                        U16 => (n as u16).to_string(),
                        I32 => (n as i32).to_string(),
                        _ => c,
                    });
                }
                // sem o tipo, o Rust leria o número como `i32`
                let c = if c.parse::<i64>().is_ok_and(|n| i32::try_from(n).is_err()) { format!("{c}_i64") } else { c };
                Ok(if matches!(a, F32 | F64) && matches!(b, I8 | I16 | U16) { format!("({c} as i32 as {})", self.p.rs(b)) } else { format!("({c} as {})", self.p.rs(b)) })
            }
            (Ex(_), Ex(_)) => Ok(self.dono(x)),
            (L("Lista", a), L("Colecao", b)) if a == b => Ok(format!("Colecao::L({})", self.dono(x))),
            (L("Conjunto", a), L("Colecao", b)) if a == b => Ok(format!("Colecao::C({})", self.dono(x))),
            (L("Campo", _), L("Peca", _)) => Ok(format!("({} as Peca)", self.dono(x))),
            (L("Lista", a), L("Colecao", b)) if matches!((&a[0], &b[0]), (Cls(_), L(..))) => {
                let c = self.conv(v("x", a[0].clone()), &b[0], None)?;
                Ok(format!("Colecao::L(Lista::fixa({}.itens().into_iter().map(|x| {c}).collect()))", x.c))
            }
            (L("Depois", a), Func(ps, _, "get")) if ps.is_empty() => {
                let Func(_, r, _) = t else { unreachable!() };
                let pega = self.conv(v("item", a[0].clone()), r, None)?;
                Ok(format!("{{ let d = {}; Rc::new(move || d.pega().map(|item| {pega})) as {} }}", self.dono(x.clone()), self.p.rs(t)))
            }
            (L("Depois", a), L("Depois", b)) if b[0] == L("Item", vec![]) && matches!(a[0], Cls(_)) => Err("guarda um item registrado com um tipo mais geral".into()),
            (Cls(i), L(r, _)) if self.p.cs[*i].raiz == Some(*r) || (*r == "Peca" && self.p.cs[*i].raiz == Some("Rolo")) => Ok(format!("({} as {r})", self.dono(x))),
            (Cls(a) | Dyn(a), Dyn(b)) if self.p.sub(*a, *b) => {
                self.usa.insert(*b);
                self.sobe(x, t)
            }
            (a, L("Real", b)) if *a == b[0] => Ok(format!("Real({})", self.dono(x))),
            (a, L("Numero", _)) if a.num() && *a != U16 => Ok(format!("Numero::from({}{})", x.c, if x.c.bytes().all(|c| c.is_ascii_digit()) { format!("_{}", self.p.rs(a)) } else { String::new() })),
            (_, L("Objeto", _)) if self.p.tem_hash(&x.t) || matches!(x.t, F32 | F64) => self.sobe(x, t),
            (Cls(a) | Dyn(a), Fun(_) | Func(..)) => {
                let a = *a;
                self.vira_funcao(x, a, t)
            }
            (a, b) => Err(format!("não sei passar {} para {}", self.p.nome(a), self.p.nome(b))),
        }
    }
    /// O mesmo objeto, por um tipo mais geral.
    fn sobe(&mut self, x: V, t: &Ty) -> R<String> {
        let x = self.fecha(x);
        let r = self.p.rs(t);
        Ok(match &x.t {
            Cls(_) | Dyn(_) if !self.eh_enum(&x.t) => format!("({} as {r})", self.dono(x)),
            L("Objeto", _) => self.dono(x),
            L("Numero", _) => format!("{}.objeto()", x.c),
            Cls(_) | Str | Bool => format!("(Rc::new({}) as {r})", self.dono(x)),
            y if y.num() => format!("(Rc::<{}>::new({}) as {r})", self.p.rs(y), x.c),
            y => return Err(format!("guarda {} como Object", self.p.nome(y))),
        })
    }
    /// Um objeto que faz o papel de uma função, como quem implementa `Runnable`.
    fn vira_funcao(&mut self, x: V, a: usize, t: &Ty) -> R<String> {
        let faz = self.p.todas_acima[a].iter().copied().chain([a]).any(|k| self.p.cs[k].c.interfaces.iter().any(|i| self.p.tipo(k, i).ok().as_ref() == Some(t)));
        if !faz {
            return Err(format!("não sei passar {} para {}", self.p.nome(&x.t), self.p.nome(t)));
        }
        let (ps, r, vaga) = self.assinatura(t)?;
        let n = match t {
            Fun(i) => self.p.funcional(*i).map(|m| self.p.cs[*i].c.metodos[m].nome.clone()).unwrap_or_default(),
            Func(_, _, n) => n.to_string(),
            _ => String::new(),
        };
        let (ty, c) = (x.t.clone(), self.dono(x));
        self.escopos.push(HashMap::new());
        self.tenta.push(None);
        self.fecho += 1;
        let mut a_ = vec![];
        for (k, p) in ps.iter().enumerate() {
            self.escopos.last_mut().unwrap().insert(format!("a{k}$"), Local { rust: format!("a{k}"), t: p.clone(), vaga: String::new(), java: None, achada: false });
            a_.push(E::Nome(format!("a{k}$")));
        }
        let y = self.do_mod(a, Some(V { lugar: true, ..v("eu", ty) }), &n, &a_).and_then(|y| if r == Nada { Ok(format!("{}; Ok(())", y.c)) } else { Ok(format!("Ok({})", self.conv(y, &r, vaga.as_deref())?)) });
        self.fecho -= 1;
        self.tenta.pop();
        self.escopos.pop();
        let p: Vec<String> = ps.iter().enumerate().map(|(k, t)| format!("a{k}: {}", self.p.rs(t))).collect();
        ps.iter().chain([&r, t]).for_each(|t| usa(t, &mut self.usa));
        Ok(format!("{{ let eu = {c}; Rc::new(move |{}| -> J<{}> {{ {} }}) as {} }}", p.join(", "), self.p.rs(&r), y?, self.p.rs(t)))
    }
    /// `instanceof` e cast: o objeto com o tipo `t`, ou `None`. `x` é o objeto, sem ser `null`.
    fn desce(&mut self, x: String, t: &Ty) -> R<String> {
        let c = format!("Objeto::qualquer_({x})");
        Ok(match t {
            Cls(i) => {
                self.usa.insert(*i);
                format!("{c}.downcast::<{}>().ok(){}", self.p.cs[*i].rust, if self.eh_enum(t) { ".map(|x| *x)" } else { "" })
            }
            Dyn(i) => {
                self.usa.insert(*i);
                self.p.mudou |= self.p.descem.insert(*i);
                format!("{}::de__({c})", self.p.cs[*i].rust)
            }
            L("Numero", _) => format!("Numero::de_objeto({c})"),
            Str | Bool => format!("{c}.downcast::<{}>().ok().map(|x| (*x).clone())", self.p.rs(t)),
            y if y.num() => format!("{c}.downcast::<{}>().ok().map(|x| *x)", self.p.rs(y)),
            y => return Err(format!("troca de tipo para {}", self.p.nome(y))),
        })
    }
    /// O que o Java procura numa coleção de `t`: `get` e `contains` aceitam qualquer objeto, e um número só é
    /// igual a outro do mesmo tipo.
    fn procurado(&mut self, e: &E, t: &Ty) -> R<String> {
        let solto = if let L("Real", a) = t { &a[0] } else { t };
        self.mesma_caixa(std::slice::from_ref(e), solto)?;
        self.como(e, t)
    }
    /// Confere se cada valor vira a mesma classe do Java que `t`, quando é número, letra ou booleano.
    fn mesma_caixa<'e>(&mut self, es: impl IntoIterator<Item = &'e E>, t: &Ty) -> R<()> {
        if t.copia() {
            for e in es {
                let x = self.expr(e, None)?.t;
                if x.sem_opt() != t && x != Nulo {
                    return Err(format!("mistura {} com {}, que no Java são objetos diferentes", self.p.nome(&x), self.p.nome(t)));
                }
            }
        }
        Ok(())
    }
    fn como(&mut self, e: &E, t: &Ty) -> R<String> {
        let x = self.expr(e, Some(t))?;
        self.conv(x, t, None)
    }
    /// Texto emprestado: `&str` do Rust.
    fn txt(&mut self, e: &E) -> R<String> {
        let x = self.expr(e, Some(&Str))?;
        let x = self.cheio(x);
        if x.t != Str {
            return Err(format!("esperava texto, veio {}", self.p.nome(&x.t)));
        }
        Ok(self.refe(x))
    }
    fn cond(&mut self, e: &E) -> R<String> {
        self.como(e, &Bool)
    }
    /// Pedaço de uma junção de textos.
    fn parte(&mut self, x: V) -> R<(String, Vec<String>)> {
        if let Some(f) = x.fmt {
            return Ok(f);
        }
        if let Some(s) = x.cru {
            return Ok((s.replace('{', "{{").replace('}', "}}"), vec![]));
        }
        Ok(("{}".into(), vec![match &x.t {
            Str | I8 | I16 | I32 | I64 | Bool => x.c,
            Nulo => return Ok(("null".into(), vec![])),
            _ => self.texto(x)?,
        }]))
    }
    /// `String.valueOf(x)`.
    fn texto(&mut self, x: V) -> R<String> {
        if let Cls(i) = x.t {
            if self.p.implementa(i, "toString", &[], false).is_some() {
                let r = self.do_mod(i, Some(x), "toString", &[])?;
                return Ok(self.dono(r));
            }
        }
        if let Dyn(_) | L("Objeto", _) = x.t {
            let c = self.sobe(x, &L("Objeto", vec![]))?;
            return Ok(self.falha(format!("Objeto::em_texto_({c})")));
        }
        if matches!(&x.t, Opt(t) if matches!(**t, Dyn(_) | Cls(_)) && !self.p.tem_texto(t)) {
            let g = L("Objeto", vec![]).com_opt();
            let c = self.conv(x, &g, None)?;
            return Ok(self.falha(format!("texto_de({c})")));
        }
        if let Opt(t) = &x.t {
            if let L("Objeto", _) = **t {
                let c = self.dono(x);
                return Ok(self.falha(format!("texto_de({c})")));
            }
        }
        if !self.p.tem_texto(&x.t) {
            return Err(format!("texto de {}, que no Java mostra o endereço do objeto", self.p.nome(&x.t)));
        }
        Ok(if x.t == Str { self.dono(x) } else { format!("{}.texto()", x.c) })
    }

    // ---- expressões ----

    fn local(&self, n: &str) -> Option<&Local> {
        self.escopos.iter().rev().find_map(|s| s.get(n))
    }
    fn campo(&mut self, i: usize, alvo: Option<(String, Ty)>, n: &str) -> R<Option<V>> {
        let Some(f) = self.p.campos(i).into_iter().find(|f| f.nome == n) else { return Ok(None) };
        let t = self.p.campo_ty(i, &f)?;
        let vaga = Some(format!("{i}.{n}"));
        let c = cobra(n);
        if let Some((a, Dyn(_))) = &alvo {
            let d = self.p.dono_de(i, n);
            self.usa.insert(d);
            let c = format!("{a}.c{d}_{}()", n.replace('$', "_"));
            return Ok(Some(V { vaga, ..v(if f.fim { c } else { format!("valor_de(&{c})") }, t) }));
        }
        let alvo = alvo.map(|a| a.0);
        if self.p.cs[i].c.especie == Especie::Enum && alvo.is_some() {
            return Ok(Some(V { lugar: true, ..v(format!("{}.dados().{c}", alvo.unwrap_or_default()), t) }));
        }
        Ok(Some(match alvo {
            None => {
                if !self.pre.as_ref().is_some_and(|p| p.contains(n)) {
                    return Err(format!("lê {n} antes de preencher"));
                }
                // a função guardada leria o valor de agora, e não o de quando rodar
                if self.fecho > 0 && !f.fim {
                    return Err(ANTES.into());
                }
                V { lugar: true, vaga, ..v(format!("f_{}", c.trim_start_matches("r#")), t) }
            }
            Some(a) if f.fim => V { lugar: true, vaga, ..v(format!("{a}.{c}"), t) },
            Some(a) => V { vaga, ..v(format!("valor_de(&{a}.{c})"), t) },
        }))
    }
    /// A constante de uma interface que a classe implementa.
    fn da_interface(&mut self, i: usize, n: &str) -> R<Option<V>> {
        let dona = self.p.todas_acima[i].iter().copied().find(|k| self.p.cs[*k].c.especie == Especie::Interface && self.p.cs[*k].c.campos.iter().any(|f| f.nome == n));
        dona.map_or(Ok(None), |k| self.estatico(k, n))
    }
    fn estatico(&mut self, i: usize, n: &str) -> R<Option<V>> {
        let r = self.p.lar(i);
        let info = &self.p.cs[i];
        if info.c.constantes.iter().any(|x| x.nome == n) {
            self.usa.insert(i);
            self.tem(i)?;
            let c = self.carregada(i, format!("{r}::{n}"));
            return Ok(Some(v(c, Cls(i))));
        }
        let Some(f) = info.c.campos.iter().find(|f| f.estatico && f.nome == n).cloned() else { return Ok(None) };
        self.tem(i)?;
        if !constante_do_java(&f) {
            self.chama.insert(format!("{i}.{n}"));
        }
        if self.p.sem_const.contains(&format!("{i}.{n}")) {
            return Err(format!("usa {}.{n}, que não foi convertido", self.p.cs[i].c.nome));
        }
        if self.p.sem_bloco.get(&format!("{i}.{n}")).is_some_and(|b| *b != self.chave) {
            return Err(format!("usa {}.{n}, que o bloco static não convertido preenche", self.p.cs[i].c.nome));
        }
        let n = &n.replace('$', "_");
        let t = self.p.tipo(i, &f.tipo)?;
        if !f.fim {
            // valor fixo do Java é calculado quando a classe carrega; aqui, na primeira vez que alguém usa
            if !self.chave.contains('#') {
                return Err(format!("valor inicial que depende de {n}, que muda"));
            }
            self.usa.insert(i);
            let vaga = format!("{i}.{}", f.nome);
            let c = if self.p.lancam.contains(&vaga) { self.falha(format!("{r}::{n}__(valor_de)")) } else { format!("{r}::{n}(valor_de)") };
            let c = self.carregada(i, c);
            return Ok(Some(V { vaga: Some(vaga.clone()), ..v(c, self.p.com_vaga(t, &vaga)) }));
        }
        if f.valor.is_none() {
            return Err(format!("usa o campo estático {n}, preenchido no bloco static"));
        }
        self.usa.insert(i);
        Ok(Some(match f.valor {
            Some(E::Txt(_)) => V { lit: true, ..v(format!("{r}::{n}"), Str) },
            Some(E::Int(_) | E::Long(_) | E::Bool(_) | E::Char(_) | E::Real(..)) if t.copia() => v(format!("{r}::{n}"), t),
            _ => {
                let c = if self.p.lancam.contains(&format!("{i}.{}", f.nome)) { self.falha(format!("{r}::{n}__()")) } else { format!("{r}::{n}()") };
                v(self.carregada(i, c), t)
            }
        }))
    }
    /// Quem carrega a classe roda o bloco `static` dela, e depende dele.
    fn chama_o_bloco(&mut self, i: usize) {
        for k in self.p.cs[i].herda.iter().copied().chain([i]) {
            if let Some(m) = self.p.cs[k].c.metodos.iter().position(|m| m.nome == BLOCO) {
                self.chama.insert(format!("{k}#{m}"));
            }
        }
    }
    /// O valor `c`, que é da classe `i`: usar de fora carrega a classe, e isso pode falhar.
    fn carregada(&mut self, i: usize, c: String) -> String {
        if i == self.i || self.p.cs[self.i].herda.contains(&i) || !self.p.carrega(i) {
            return c;
        }
        self.chama_o_bloco(i);
        let f = self.falha(format!("{}::carrega__()", self.p.lar(i)));
        format!("({{ {f}; {c} }})")
    }
    /// Campo que veio de `Screen` ou `AbstractButton`.
    fn da_mae(&self, i: usize, alvo: &str, n: &str) -> Option<V> {
        let r = self.p.cs[i].raiz?;
        let c = format!("{alvo}.mae_.{n}");
        Some(match (r, n) {
            ("Linha", _) => return None,
            ("Rolo", "minecraft") => v("Jogo", L("Jogo", vec![])),
            (_, "width" | "height") => v(format!("valor_de(&{c})"), I32),
            ("Peca" | "Rolo", "active" | "visible") => v(format!("valor_de(&{c})"), Bool),
            ("Tela", "title") => V { lugar: true, ..v(c, L("Componente", vec![])) },
            ("Tela", "font") => v("Fonte", L("Fonte", vec![])),
            ("Tela", "minecraft") => v("Jogo", L("Jogo", vec![])),
            _ => return None,
        })
    }
    fn tem(&self, i: usize) -> R<()> {
        match self.p.sem.get(&i) {
            Some(_) => Err(self.p.falta_classe(i)),
            None => Ok(()),
        }
    }
    /// Se a expressão é o nome de um tipo, e não um valor.
    fn nome_tipo(&self, e: &E) -> Option<String> {
        match e {
            E::Nome(n) => (self.local(n).is_none() && n.starts_with(|c: char| c.is_uppercase()) && !self.dono_do_campo(n)).then(|| n.clone()),
            E::Campo(a, n) if n.starts_with(|c: char| c.is_uppercase()) => {
                if let Some(p) = self.pacote(a) {
                    return Some(format!("{p}.{n}"));
                }
                let a = self.nome_tipo(a)?;
                let t = format!("{a}.{n}");
                let i = self.p.acha(self.i, &a);
                (self.p.acha(self.i, &t).is_some() || (i.is_none() && !n.chars().all(|c| c.is_uppercase() || c == '_' || c.is_ascii_digit()))).then_some(t)
            }
            _ => None,
        }
    }
    /// `java.util` numa classe escrita com o nome completo.
    fn pacote(&self, e: &E) -> Option<String> {
        match e {
            E::Nome(n) => (self.local(n).is_none() && n.chars().all(|c| c.is_ascii_lowercase()) && !self.dono_do_campo(n)).then(|| n.clone()),
            E::Campo(a, n) => if n.starts_with(|c: char| c.is_uppercase()) { None } else { Some(format!("{}.{n}", self.pacote(a)?)) },
            _ => None,
        }
    }
    fn dono_do_campo(&self, n: &str) -> bool {
        let mut k = Some(self.i);
        while let Some(i) = k {
            let c = &self.p.cs[i].c;
            if c.campos.iter().any(|f| f.nome == n) || c.constantes.iter().any(|x| x.nome == n) {
                return true;
            }
            k = self.p.cs[i].fora;
        }
        false
    }
    fn este(&self) -> R<String> {
        if self.estatico {
            return Err("this num método estático".into());
        }
        if self.pre.is_some() {
            return Err(ANTES.into());
        }
        Ok(self.este.clone())
    }

    /// A expressão, para quem só lê o resultado e não o guarda.
    fn expr_lida(&mut self, e: &E) -> R<V> {
        self.so_le = true;
        self.expr(e, None)
    }
    fn expr(&mut self, e: &E, esp: Option<&Ty>) -> R<V> {
        let so_le = std::mem::take(&mut self.so_le);
        self.lidas += 1;
        if self.lidas > EXPRESSOES {
            return Err("método com contas demais, uma dentro da outra".into());
        }
        let mut x = self.expr_(e, esp)?;
        x = match &x.t {
            L("Real", t) => v(format!("{}.0", x.c), t[0].clone()),
            Opt(o) if matches!(**o, L("Real", _)) => {
                let L(_, t) = &**o else { unreachable!() };
                v(format!("{}.map(|x| x.0)", x.c), t[0].clone().com_opt())
            }
            _ => x,
        };
        if let E::Chama(Some(_), n, _) = e {
            if !so_le && VISTAS.contains(&n.as_str()) && x.vaga.is_none() && (matches!(x.t, L("Lista" | "Conjunto", _)) || n == "valueMap") {
                return Err(format!("guarda o resultado de {n}, que no Java acompanha a coleção"));
            }
        }
        usa(&x.t, &mut self.usa);
        Ok(x)
    }
    fn expr_(&mut self, e: &E, esp: Option<&Ty>) -> R<V> {
        Ok(match e {
            E::Int(n) => v(n.to_string(), I32),
            E::Long(n) => v(if *n == i64::MIN { "i64::MIN".into() } else { n.to_string() }, I64),
            E::Real(x, f) => v(if x.is_infinite() || x.is_nan() { return Err("número real fora do limite".into()) } else { format!("{x:?}") }, if *f { F32 } else { F64 }),
            E::Char(c) => v(format!("{c}_u16"), U16),
            E::Txt(s) => V { lit: true, cru: Some(s.clone()), ..v(format!("{s:?}"), Str) },
            E::Bool(b) => v(b.to_string(), Bool),
            E::Nulo => v("None", Nulo),
            E::Este => V { lugar: true, ..v(self.este()?, self.este_t.clone()) },
            E::EsteDe(n) => {
                let (mut k, mut e) = (self.i, None);
                while self.p.cs[k].c.nome != *n {
                    let f = self.p.cs[k].fora.filter(|_| self.p.ligada(k)).ok_or_else(|| format!("não achei {n}.this"))?;
                    e = Some(e.map_or(E::Nome(FORA.into()), |e| E::Campo(Box::new(e), FORA.into())));
                    k = f;
                }
                return self.expr(&e.unwrap_or(E::Este), None);
            }
            E::Nome(n) => {
                if let Some(x) = self.local(n) {
                    if x.achada {
                        return Ok(v(format!("{}.clone().unwrap()", x.rust), x.t.sem_opt().clone()));
                    }
                    return Ok(V { lugar: true, vaga: Some(x.vaga.clone()), ..v(x.rust.clone(), x.t.clone()) });
                }
                let mut k = Some(self.i);
                while let Some(i) = k {
                    if let Some(x) = self.estatico(i, n)? {
                        return Ok(x);
                    }
                    if i == self.i && self.p.campos(i).iter().any(|f| f.nome == *n) {
                        let a = if self.pre.is_some() { None } else { Some((self.este()?, self.este_t.clone())) };
                        return Ok(self.campo(i, a, n)?.unwrap());
                    }
                    // a mãe mais próxima primeiro
                    for h in self.p.cs[i].herda.clone().into_iter().rev() {
                        if let Some(x) = self.estatico(h, n)? {
                            return Ok(x);
                        }
                    }
                    if i == self.i && !self.estatico && self.pre.is_none() {
                        if let Some(x) = self.da_mae(i, &self.este.clone(), n) {
                            return Ok(x);
                        }
                    }
                    if let Some(x) = self.da_interface(i, n)? {
                        return Ok(x);
                    }
                    k = self.p.cs[i].fora;
                }
                return Err(format!("não achei {n}"));
            }
            E::Campo(a, n) => {
                if **a == E::Este && self.pre.is_some() {
                    return self.campo(self.i, None, n)?.ok_or_else(|| format!("não achei o campo {n}"));
                }
                if let Some(t) = self.nome_tipo(a) {
                    if let Some(i) = self.p.acha(self.i, &t) {
                        let x = self.estatico(i, n)?;
                        return if x.is_some() { x } else { self.da_interface(i, n)? }.ok_or_else(|| format!("não achei {t}.{n}"));
                    }
                    if let Some(x) = self.constante_do_mundo(&t, n) {
                        return Ok(x);
                    }
                    return Ok(match (t.strip_prefix("java.lang.").unwrap_or(&t), n.as_str()) {
                        ("Integer", "MAX_VALUE") => v("i32::MAX", I32),
                        ("Integer", "MIN_VALUE") => v("i32::MIN", I32),
                        ("Long", "MAX_VALUE") => v("i64::MAX", I64),
                        ("Long", "MIN_VALUE") => v("i64::MIN", I64),
                        ("Float", "NaN" | "POSITIVE_INFINITY" | "NEGATIVE_INFINITY" | "MAX_VALUE" | "MIN_NORMAL" | "MIN_VALUE") | ("Double", "NaN" | "POSITIVE_INFINITY" | "NEGATIVE_INFINITY" | "MAX_VALUE" | "MIN_NORMAL" | "MIN_VALUE") => {
                            let (r, t) = if t.ends_with("Float") { ("f32", F32) } else { ("f64", F64) };
                            v(match n.as_str() {
                                "NaN" => format!("{r}::NAN"),
                                "POSITIVE_INFINITY" => format!("{r}::INFINITY"),
                                "NEGATIVE_INFINITY" => format!("{r}::NEG_INFINITY"),
                                "MAX_VALUE" => format!("{r}::MAX"),
                                "MIN_NORMAL" => format!("{r}::MIN_POSITIVE"),
                                _ => format!("{r}::from_bits(1)"),
                            }, t)
                        }
                        ("Boolean", "TRUE" | "FALSE") => v(n.to_lowercase(), Bool),
                        ("Math", "PI" | "E") => v(format!("std::f64::consts::{n}"), F64),
                        (_, "MOVEMENT" | "MISC" | "MULTIPLAYER" | "GAMEPLAY" | "INVENTORY" | "CREATIVE" | "SPECTATOR" | "DEBUG") if self.p.fqn_lib(self.i, &t) == "net.minecraft.client.KeyMapping.Category" => v(format!("Id(\"minecraft\".into(), {:?}.into())", n.to_lowercase()), L("Categoria", vec![])),
                        ("NeoForge", "EVENT_BUS") => v("Eventos", L("Eventos", vec![])),
                        ("FormattedCharSequence", "EMPTY") => v("Frase::default()", L("Frase", vec![])),
                        ("CommonComponents", _) => {
                            let k = match n.as_str() {
                                "EMPTY" => return Ok(v("Componente::letra(\"\")", L("Componente", vec![]))),
                                "GUI_DONE" | "GUI_CANCEL" | "GUI_YES" | "GUI_NO" | "GUI_BACK" | "GUI_OK" | "GUI_PROCEED" | "GUI_CONTINUE" => n.to_lowercase().replace('_', "."),
                                _ => return Err(format!("usa {t}.{n}{}", self.p.origem(self.i, &t))),
                            };
                            v(format!("Componente::chave({k:?}, vec![])"), L("Componente", vec![]))
                        }
                        ("FMLPaths", "GAMEDIR") => v("pasta_do_jogo()", L("PastaFml", vec![])),
                        ("FMLPaths", "CONFIGDIR") => v("pasta_do_jogo().junta_caminho(&Caminho::de(\"config\").unwrap())", L("PastaFml", vec![])),
                        ("File", "separatorChar") => v("(std::path::MAIN_SEPARATOR as u16)", U16),
                        _ => return Err(format!("usa {t}.{n}{}", self.p.origem(self.i, &t))),
                    });
                }
                let x = self.expr(a, None)?;
                let x = self.cheio(x);
                match &x.t {
                    Vet(_) if n == "length" => v(format!("{}.tam()", x.c), I32),
                    Cls(i) | Dyn(i) => {
                        let i = *i;
                        self.tem(i)?;
                        match self.campo(i, Some((x.c.clone(), x.t.clone())), n)? {
                            Some(x) => x,
                            None => self.da_mae(i, &x.c, n).ok_or_else(|| format!("não achei o campo {n}"))?,
                        }
                    }
                    L("Ponto", _) if matches!(n.as_str(), "x" | "y" | "z") => v(format!("{}.{}", x.c, n.as_bytes()[0] - b'x'), F64),
                    L("Conexao", _) if n == "player" => v(x.c, L("Ente", vec![])),
                    L("Jogo", _) if n == "font" => v("Fonte", L("Fonte", vec![])),
                    L("Jogo", _) if n == "gui" => v("Gui", L("Gui", vec![])),
                    L("Jogo", _) if n == "level" => v("Jogo.mundo()", L("Mundo", vec![]).com_opt()),
                    L("Gui" | "Hud" | "Tela", _) if n == "minecraft" => v("Jogo", L("Jogo", vec![])),
                    L("Tela", _) if n == "width" || n == "height" => v(format!("valor_de(&{}.base().{n})", x.c), I32),
                    L("Gui", _) if n == "hud" => v("()", L("Hud", vec![])),
                    t => return Err(format!("não sei ler {n} de {}", self.p.nome(t))),
                }
            }
            E::Indice(a, i) => {
                let a = self.expr(a, None)?;
                if matches!(a.t, Opt(_)) && !pura(i) {
                    // o índice é calculado antes de o Java ver que o vetor é `null`
                    return self.guardando(|g| {
                        let a = g.guarda(a, None);
                        let i = g.guarda_expr(i, Some(&I32))?;
                        g.expr(&E::Indice(Box::new(a), Box::new(i)), None)
                    });
                }
                let a = self.cheio(a);
                let Vet(t) = a.t.clone() else { return Err("índice fora de um vetor".into()) };
                let i = self.como(i, &I32)?;
                v(self.falha(format!("{}.em({i})", a.c)), *t)
            }
            E::Un(o, a) if o == "++" || o == "--" => return self.soma_um(a, o, false),
            E::Pos(o, a) => return self.soma_um(a, o, true),
            E::Un(o, a) => {
                let x = self.expr(a, None)?;
                let x = self.cheio(x);
                if o == "!" {
                    if x.t != Bool {
                        return Err("! fora de um booleano".into());
                    }
                    return Ok(v(format!("!{}", x.c), Bool));
                }
                let t = if matches!(x.t, I8 | I16 | U16) { I32 } else { x.t.clone() };
                let r = matches!(t, F32 | F64);
                if !t.num() || (o == "~" && r) {
                    return Err(format!("{o} em {}", self.p.nome(&t)));
                }
                let c = self.conv(x, &t, None)?;
                match o.as_str() {
                    "+" => v(c, t),
                    "~" => v(format!("(!{c})"), t),
                    _ if r => v(format!("(-{c})"), t),
                    _ => v(format!("({c} as {}).wrapping_neg()", self.p.rs(&t)), t),
                }
            }
            E::Bin(o, a, b) => return self.bin(o, a, b),
            E::Atrib(o, a, b) => {
                let (c, t) = self.atrib(o, a, b)?;
                if let E::Indice(..) = **a {
                    return Ok(v(c, t));
                }
                if !pura(a) || (efeito(b) && matches!(&**a, E::Campo(d, _) if **d != E::Este)) {
                    return Err("usa o valor guardado num campo de um objeto que acabou de ser calculado".into());
                }
                let x = self.expr(a, None)?;
                let x = self.dono(x);
                v(format!("{{ {c}; {x} }}"), t)
            }
            E::Cond(c, a, b) => {
                let c = self.cond(c)?;
                let (ey, ex) = (a, b);
                let cabe = |e: &E, t: &Ty| matches!((e, t), (E::Int(n), I8) if i8::try_from(*n).is_ok()) || matches!((e, t), (E::Int(n), I16) if i16::try_from(*n).is_ok()) || matches!((e, t), (E::Int(n), U16) if u16::try_from(*n).is_ok());
                let (a, b) = (self.expr(a, esp)?, self.expr(b, esp)?);
                let (a, b) = (self.fecha(a), self.fecha(b));
                let t = match (&a.t, &b.t) {
                    (x, y) if x == y => x.clone(),
                    (Nulo, x) | (x, Nulo) => x.clone().com_opt(),
                    (Opt(x), y) | (y, Opt(x)) if **x == *y => {
                        // `Integer` de um lado e `int` do outro dão um `int`: no Java, null aí é erro
                        let solto = if matches!(a.t, Opt(_)) { ex } else { ey };
                        match self.em_caixa(solto) {
                            Some(false) if y.num() || *y == Bool => y.clone(),
                            None if y.num() || *y == Bool => return Err("escolha entre um número que pode ser null e outro que não sei se pode".into()),
                            _ => y.clone().com_opt(),
                        }
                    }
                    // um número fixo que cabe no tipo menor fica no tipo menor
                    (x, I32) if cabe(ex, x) => x.clone(),
                    (I32, y) if cabe(ey, y) => y.clone(),
                    (I8, I16) | (I16, I8) => I16,
                    (x, y) if x.num() && y.num() => maior(x, y),
                    (_, _) if matches!(esp.map(Ty::sem_opt), Some(Dyn(_) | L("Objeto", _) | Fun(_) | Func(..))) => match (&a.t, &b.t, esp) {
                        (Opt(_), _, Some(t)) | (_, Opt(_), Some(t)) => t.clone().com_opt(),
                        (_, _, Some(t)) => t.sem_opt().clone(),
                        _ => unreachable!(),
                    },
                    (x, y) => return Err(format!("escolha entre {} e {}", self.p.nome(x), self.p.nome(y))),
                };
                let (a, b) = if matches!(t, Opt(_)) || !(t.num() || t == Bool) { (a, b) } else { (self.cheio(a), self.cheio(b)) };
                let (mut a, mut b) = (self.conv(a, &t, None)?, self.conv(b, &t, None)?);
                if t.num() {
                    // `(if x { 0 } else { 1 }).metodo()` não diz ao Rust que número é
                    let r = self.p.rs(&t);
                    for x in [&mut a, &mut b].into_iter().filter(|x| x.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit())) {
                        *x += &format!("_{r}");
                    }
                }
                v(format!("(if {c} {{ {a} }} else {{ {b} }})"), t)
            }
            E::Cast(t, a) => {
                if **a == E::Nulo {
                    return Ok(v("None", Nulo));
                }
                let t = self.p.tipo(self.i, t)?;
                if let E::Lambda(..) | E::Ref(..) = **a {
                    return self.expr(a, esp.filter(|e| matches!(e.sem_opt(), Fun(_) | Func(..))).or(Some(&t)));
                }
                let x = self.expr(a, Some(&t))?;
                let x = self.fecha(x);
                if x.t == t || x.t.sem_opt() == &t {
                    return Ok(x);
                }
                if x.t.sem_opt() == &L("Valor", vec![]) {
                    let m = match &t {
                        Str => "como_texto",
                        L("Config", _) => "como_config",
                        L("Lista" | "Colecao", a) => match &a[0] {
                            Str => "como_textos",
                            L("Config", _) => "como_configs",
                            L("Valor", _) => "como_lista",
                            _ => return Err(format!("troca de tipo para {}", self.p.nome(&t))),
                        },
                        _ => return Err(format!("troca de tipo para {}", self.p.nome(&t))),
                    };
                    let f = if matches!(t, L("Colecao", _)) { format!("|x: Valor| x.{m}().map(Colecao::L)") } else { format!("|x: Valor| x.{m}()") };
                    let c = self.conv(x, &L("Valor", vec![]).com_opt(), None)?;
                    return Ok(v(self.falha(format!("{c}.map({f}).transpose()")), t.com_opt()));
                }
                if let Cls(_) | Dyn(_) | L("Objeto", _) = x.t.sem_opt() {
                    let sobe = match (x.t.sem_opt(), &t) {
                        (Cls(a) | Dyn(a), Dyn(b)) => self.p.sub(*a, *b),
                        (_, L("Objeto", _)) => true,
                        _ => false,
                    };
                    if sobe {
                        let t = if matches!(x.t, Opt(_)) { t.com_opt() } else { t };
                        return Ok(v(self.conv(x, &t, None)?, t));
                    }
                    if self.eh_enum(x.t.sem_opt()) {
                        return Err(format!("troca de tipo para {}", self.p.nome(&t)));
                    }
                    let nome = self.p.nome(&t);
                    let talvez = matches!(x.t, Opt(_));
                    let c = self.dono(x);
                    let d = self.desce(if talvez { "x".into() } else { c.clone() }, &t)?;
                    let d = format!("{d}.ok_or_else(|| cast_ruim({nome:?}))");
                    return Ok(if talvez { v(self.falha(format!("{c}.map(|x| {d}).transpose()")), t.com_opt()) } else { v(self.falha(d), t) });
                }
                if matches!((x.t.sem_opt(), &t), (Ex(_), Ex(_)) | (L(..), _)) {
                    return Err(format!("troca de tipo para {}", self.p.nome(&t)));
                }
                v(self.conv(x, &t, None)?, t)
            }
            E::Eh(a, t, n) => {
                let x = self.expr(a, None)?;
                let f = self.p.fqn_lib(self.i, &t.nome);
                let tela = L("Tela", vec![]);
                if matches!(x.t.sem_opt(), L("Ente" | "Nivel", _)) {
                    return self.eh_do_mundo(x, &f, n);
                }
                match (x.t.sem_opt().clone(), tela_nativa(&f)) {
                    (y, Some(id)) if y == tela => {
                        if let Some(n) = n {
                            if x.t != tela || !x.lugar {
                                return Err(format!("instanceof {} com nome", t.nome));
                            }
                            // a tela do jogo é a mesma variável, com outro nome
                            self.escopos.last_mut().unwrap().insert(n.clone(), Local { rust: x.c.clone(), t: tela.clone(), vaga: String::new(), java: None, achada: false });
                        }
                        v(format!("eh_nativa(&{}, {id:?})", self.conv(x, &tela.com_opt(), None)?), Bool)
                    }
                    (Ex(_), _) => {
                        let u = self.p.tipo(self.i, t)?;
                        let Ex(f) = &u else { return Err(format!("instanceof {}", t.nome)) };
                        if n.is_none() && !matches!(x.t, Opt(_)) {
                            return Ok(v(format!("{}.eh({f:?})", x.c), Bool));
                        }
                        let c = format!("{}.filter(|x| x.eh({f:?}))", self.conv(x, &Ex(String::new()).com_opt(), None)?);
                        return self.achou(c, u, n);
                    }
                    (L("Valor", _), _) => {
                        let u = self.p.tipo(self.i, t)?;
                        let m = match &u {
                            Str => "eh_texto",
                            L("Config", _) => "eh_config",
                            L("Lista" | "Colecao", a) if a[0] == L("Valor", vec![]) => "eh_lista",
                            _ => return Err(format!("instanceof {}", t.nome)),
                        };
                        let c = self.conv(x, &L("Valor", vec![]).com_opt(), None)?;
                        let u = if m == "eh_lista" { L("Lista", vec![L("Valor", vec![])]) } else { u };
                        return self.achou(format!("{c}.and_then(|x| x.{m}())"), u, n);
                    }
                    (y, _) if y == tela => {
                        let u = self.p.tipo(self.i, t)?;
                        let Cls(i) = u else { return Err(format!("instanceof {}", t.nome)) };
                        self.tem(i)?;
                        // a filha é uma cópia, e não seria reconhecida como a mãe
                        if self.p.cs[i].raiz != Some("Tela") || self.p.cs.iter().any(|c| c.herda.contains(&i)) {
                            return Err(format!("instanceof {}", t.nome));
                        }
                        self.usa.insert(i);
                        let c = self.conv(x, &tela.com_opt(), None)?;
                        let c = format!("vira::<{}>({c})", self.p.cs[i].rust);
                        return self.achou(c, u, n);
                    }
                    (Cls(_) | Dyn(_) | L("Objeto", _), _) if !self.eh_enum(x.t.sem_opt()) => {
                        // `Classe<?>` só pergunta pela classe
                        let t = &TipoJ { args: t.args.iter().filter(|a| a.nome != "Object").cloned().collect(), ..t.clone() };
                        let u = self.p.tipo(self.i, t)?;
                        if !t.args.is_empty() {
                            return Err(format!("instanceof {}", t.nome));
                        }
                        let y = x.t.clone().com_opt();
                        let c = self.conv(x, &y, None)?;
                        let d = self.desce("x".into(), &u)?;
                        return self.achou(format!("{c}.and_then(|x| {d})"), u, n);
                    }
                    _ => return Err(format!("instanceof {}", t.nome)),
                }
            }
            E::Abre(a, t, ps) => {
                let i = self.p.acha(self.i, &t.nome).filter(|i| self.p.cs[*i].c.partes.len() == ps.len()).ok_or("abre um record que não é do mod")?;
                self.rot += 1;
                let aberto = format!("aberto${}", self.rot);
                let mut c = self.cond(&E::Eh(a.clone(), t.clone(), Some(aberto.clone())))?;
                for ((t, n), (dele, parte)) in ps.iter().zip(self.p.cs[i].c.partes.clone()) {
                    let x = E::Chama(Some(Box::new(E::Nome(aberto.clone()))), parte, vec![]);
                    let y = if t.nome == "var" || *t == dele {
                        let x = self.expr(&x, None)?;
                        if matches!(x.t, Opt(_)) {
                            return Err("abre um record com uma parte que pode ser null".into());
                        }
                        let ty = x.t.clone();
                        let x = self.dono(x);
                        self.achou(format!("Some({x})"), ty, &Some(n.clone()))?.c
                    } else {
                        self.cond(&E::Eh(Box::new(x), t.clone(), Some(n.clone())))?
                    };
                    c = format!("({c} && {y})");
                }
                v(c, Bool)
            }
            E::Novo(t, a, corpo) => {
                if *corpo {
                    return Err(format!("classe anônima de {}", t.nome));
                }
                return self.novo_obj(t, a, esp);
            }
            E::NovoVetor(nt, d, ini) => {
                let t = self.p.tipo(self.i, nt)?;
                usa(&t, &mut self.usa);
                if let Some(xs) = ini {
                    let mut c = vec![];
                    for x in xs {
                        c.push(self.como(x, &t)?);
                    }
                    return Ok(v(format!("Vetor::<{}>::de(vec![{}])", self.p.rs(&t), c.join(", ")), Vet(Box::new(t))));
                }
                if matches!(d[..], [E::Int(0)]) {
                    return Ok(v(format!("Vetor::<{}>::de(vec![])", self.p.rs(&t)), Vet(Box::new(t))));
                }
                if let [a, b] = &d[..] {
                    if nt.dims == 0 && PRIMS.contains(&nt.nome.as_str()) {
                        let (a, b) = (self.como(a, &I32)?, self.como(b, &I32)?);
                        let q = if t == Bool { "false".to_string() } else { format!("0 as {}", self.p.rs(&t)) };
                        return Ok(v(self.falha(format!("Vetor::tabela({a}, {b}, {q})")), Vet(Box::new(Vet(Box::new(t))))));
                    }
                }
                let caixa = em_caixa(nt);
                if d.len() != 1 || !t.copia() || caixa {
                    return Err("vetor criado vazio, cheio de null".into());
                }
                let n = self.como(&d[0], &I32)?;
                let z = if t == Bool { "false".to_string() } else { format!("0 as {}", self.p.rs(&t)) };
                v(self.falha(format!("Vetor::cheio({n}, {z})")), Vet(Box::new(t)))
            }
            E::Lambda(..) | E::Ref(..) => {
                let t = esp.map(|t| t.sem_opt().clone()).ok_or("função passada para algo que o tradutor não conhece")?;
                if let Fun(i) = t {
                    self.tem(i)?;
                    self.usa.insert(i);
                }
                return self.funcao(e, &t);
            }
            E::Switch(a, cs) => return self.escolhe(a, cs, Some(esp)).map(|x| x.unwrap()),
            E::Chama(a, n, args) => return self.chamada(a.as_deref(), n, args, esp),
            E::Ctor(..) => return Err("this(...) ou super(...) fora do começo do construtor".into()),
            E::ClasseDe(_) => return Err("usa uma classe como valor (reflexão)".into()),
        })
    }

    /// `instanceof`: `c` é o objeto já com o tipo novo, ou `None`. O nome que o Java dá a ele vira uma
    /// variável criada antes do comando.
    fn achou(&mut self, c: String, t: Ty, n: &Option<String>) -> R<V> {
        let Some(n) = n else { return Ok(v(format!("{c}.is_some()"), Bool)) };
        if self.dono_do_campo(n) {
            return Err(format!("instanceof com o nome {n}, que também é um campo"));
        }
        let t = t.com_opt();
        let r = self.declara(n, t.clone()).0;
        if !muda(&self.corpo, n) {
            if let Some(l) = self.escopos.last_mut().and_then(|e| e.get_mut(n)) {
                l.achada = true;
            }
        }
        self.l(format!("let mut {r}: {} = None;", self.p.rs(&t)));
        Ok(v(format!("{{ {r} = {c}; {r}.is_some() }}"), Bool))
    }
    fn soma_um(&mut self, a: &E, o: &str, depois: bool) -> R<V> {
        if let (E::Campo(d, n), false) = (a, pura(a)) {
            // o objeto é calculado uma vez só
            let x = self.expr(d, None)?;
            return self.guardando(|g| {
                let d = g.guarda(x, None);
                g.soma_um(&E::Campo(Box::new(d), n.clone()), o, depois)
            });
        }
        if let (E::Indice(d, i), false) = (a, pura(a) || matches!(a, E::Indice(d, i) if pura(d) && pura(i))) {
            let x = self.expr(d, None)?;
            return self.guardando(|g| {
                let d = g.guarda(x, None);
                let i = g.guarda_expr(i, Some(&I32))?;
                g.soma_um(&E::Indice(Box::new(d), Box::new(i)), o, depois)
            });
        }
        let antes = self.expr(a, None)?;
        let c = self.atrib(if o == "++" { "+=" } else { "-=" }, a, &E::Int(1))?;
        Ok(if depois { v(format!("{{ let antes = {}; {}; antes }}", antes.c, c.0), antes.t) } else { v(format!("{{ {}; {} }}", c.0, antes.c), antes.t) })
    }
    /// Comando que guarda o valor, e o tipo guardado.
    fn atrib(&mut self, o: &str, a: &E, b: &E) -> R<(String, Ty)> {
        if let E::Indice(v_, i) = a {
            let x = self.expr(v_, None)?;
            let Vet(t) = x.t.sem_opt().clone() else { return Err("índice fora de um vetor".into()) };
            if o != "=" && !(pura(v_) && pura(i)) {
                // o vetor e o índice são calculados uma vez só
                let c = self.guardando(|g| {
                    let x = g.guarda(x, None);
                    let i = g.guarda_expr(i, Some(&I32))?;
                    let (c, t) = g.atrib(o, &E::Indice(Box::new(x), Box::new(i)), b)?;
                    Ok(v(c, t))
                })?;
                return Ok((c.c, c.t));
            }
            if o != "=" {
                let x = self.cheio(x);
                let i = self.como(i, &I32)?;
                let y = self.bin(&o[..o.len() - 1], a, b)?;
                let y = self.conv(y, &t, None)?;
                return Ok((self.falha(format!("{}.muda({i}, {y})", x.c)), *t));
            }
            if matches!(x.t, Opt(_)) && !(pura(i) && pura(b)) {
                let c = self.guardando(|g| {
                    let x = g.guarda(x, None);
                    let i = g.guarda_expr(i, Some(&I32))?;
                    let b = g.guarda_expr(b, Some(&t))?;
                    let (c, t) = g.atrib(o, &E::Indice(Box::new(x), Box::new(i)), &b)?;
                    Ok(v(c, t))
                })?;
                return Ok((c.c, c.t));
            }
            let x = self.cheio(x);
            let i = self.como(i, &I32)?;
            let b = self.como(b, &t)?;
            return Ok((self.falha(format!("{}.muda({i}, {b})", x.c)), *t));
        }
        // o Java calcula o objeto uma vez só, antes do valor
        if let E::Campo(d, n) = a {
            let local = matches!(&**d, E::Nome(n) if self.local(n).is_some());
            let guardado = matches!(&**d, E::Nome(n) if n.starts_with(GUARDADO));
            let muda = if local { efeito(b) } else { !pura(b) || !pura(d) };
            if muda && !guardado && !matches!(**d, E::Este | E::EsteDe(_)) && self.nome_tipo(d).is_none() {
                let x = self.expr(d, None)?;
                let x = self.fecha(x);
                let mut t = Nada;
                let c = self.guardando(|g| {
                    let d = g.guarda(x, None);
                    let (c, r) = g.atrib(o, &E::Campo(Box::new(d), n.clone()), b)?;
                    t = r;
                    Ok(v(format!("{c};"), Nada))
                })?;
                return Ok((c.c, t));
            }
        }
        if !pura(a) && (o != "=" || !pura(b)) {
            return Err("muda um campo de um objeto que acabou de ser calculado".into());
        }
        let x = self.expr(a, None)?;
        let t = x.t.clone();
        let r = if o == "=" {
            let r = self.expr(b, Some(&t))?;
            self.conv(r, &t, x.vaga.as_deref())?
        } else {
            let op = &o[..o.len() - 1];
            let r = self.bin(op, a, b)?;
            // o Java encaixa o resultado de volta no tipo, sem avisar
            self.conv(r, &t, None)?
        };
        if x.lugar && matches!(a, E::Nome(n) if self.local(n).is_some()) {
            return Ok((format!("{} = {r}", x.c), t));
        }
        if x.c.contains("(valor_de)") {
            return Ok((format!("{{ let novo = {r}; {}; }}", x.c.replace("(valor_de)", "(|x| *x.borrow_mut() = novo)")), t));
        }
        if self.pre.is_some() && x.c.starts_with("f_") {
            return Err(ANTES.into());
        }
        let Some(p) = x.c.strip_prefix("valor_de(&").and_then(|p| p.strip_suffix(')')) else { return Err("guarda valor num lugar que não muda".into()) };
        Ok((format!("{{ let novo = {r}; *{p}.borrow_mut() = novo; }}"), t))
    }

    fn bin(&mut self, o: &str, a: &E, b: &E) -> R<V> {
        if o == "&&" || o == "||" {
            let (a, b) = (self.cond(a)?, self.cond(b)?);
            return Ok(v(format!("({a} {o} {b})"), Bool));
        }
        if let ("==" | "!=", E::Chama(x, n, xs), E::Chama(y, m, ys)) = (o, a, b) {
            if n == "getClass" && m == "getClass" && xs.is_empty() && ys.is_empty() {
                let mut c = vec![];
                for x in [x, y] {
                    let x = self.expr(x.as_deref().unwrap_or(&E::Este), None)?;
                    let x = self.cheio(x);
                    c.push(format!("Objeto::ident(&*{}).0", self.sobe(x, &L("Objeto", vec![]))?));
                }
                return Ok(v(format!("({} {o} {})", c[0], c[1]), Bool));
            }
        }
        let (x, y) = (self.expr_lida(a)?, self.expr_lida(b)?);
        if o == "+" && (x.t.sem_opt() == &Str || y.t.sem_opt() == &Str) {
            let (mut p, q) = (self.parte(x)?, self.parte(y)?);
            p.0 += &q.0;
            p.1.extend(q.1);
            return Ok(V { fmt: Some(p), ..v("", Str) });
        }
        if o == "==" || o == "!=" {
            let nega = if o == "!=" { "!" } else { "" };
            if x.t == Nulo || y.t == Nulo {
                let z = if x.t == Nulo { y } else { x };
                if !matches!(z.t, Opt(_)) {
                    if let Some(g) = z.vaga.as_ref().filter(|g| self.p.aceita_nulo(g, &z.t)) {
                        self.p.anula(g);
                    }
                    if z.t.copia() {
                        return Err("compara número com null".into());
                    }
                    return Ok(v(format!("{{ let _ = {}; {} }}", self.refe(z), o == "!="), Bool));
                }
                return Ok(v(format!("{}.{}()", z.c, if o == "==" { "is_none" } else { "is_some" }), Bool));
            }
            let (tx, ty) = (x.t.sem_opt().clone(), y.t.sem_opt().clone());
            if self.eh_enum(&tx) && tx == ty {
                let (a, b) = if matches!(x.t, Opt(_)) == matches!(y.t, Opt(_)) { (self.dono(x), self.dono(y)) } else { let t = tx.com_opt(); (self.conv(x, &t, None)?, self.conv(y, &t, None)?) };
                return Ok(v(format!("({a} {o} {b})"), Bool));
            }
            if let (Cls(i), Cls(j)) = (&tx, &ty) {
                if i == j && x.t == tx && y.t == ty {
                    return Ok(v(format!("{nega}Rc::ptr_eq(&{}, &{})", x.c, y.c), Bool));
                }
            }
            let obj = |t: &Ty| matches!(t, Cls(_) | Dyn(_) | L("Objeto", _));
            if obj(&tx) && obj(&ty) && (tx != ty || matches!(tx, Dyn(_))) {
                let g = L("Objeto", vec![]);
                let mut c = vec![];
                for x in [x, y] {
                    c.push(match &x.t {
                        Opt(t) => {
                            let t = (**t).clone();
                            let s = self.sobe(v("x", t), &g)?;
                            format!("{}.map(|x| {s})", self.dono(x))
                        }
                        _ => format!("Some({})", self.sobe(x, &g)?),
                    });
                }
                return Ok(v(format!("{nega}mesmo_objeto(&{}, &{})", c[0], c[1]), Bool));
            }
            // destes, o Java só tem um objeto para cada valor
            if let Some(t) = [&tx, &ty].into_iter().find(|t| matches!(t, L("Item" | "Resultado" | "Ente" | "Bloco" | "Nivel" | "ChaveDaAba" | "ChaveDoItem" | "Raridade", _))).cloned() {
                let t = t.com_opt();
                let (x, y) = (self.conv(x, &t, None)?, self.conv(y, &t, None)?);
                return Ok(v(format!("({nega}({x} == {y}))"), Bool));
            }
            // o mesmo objeto, visto pela classe dele ou pela do jogo
            let geral = [&tx, &ty].into_iter().find(|t| matches!(t, L("Tela" | "Peca", _))).cloned().or_else(|| (matches!(tx, Cls(_)) && tx == ty).then(|| tx.clone()));
            if let Some(t) = geral {
                let t = t.com_opt();
                let (x, y) = (self.conv(x, &t, None)?, self.conv(y, &t, None)?);
                return Ok(v(format!("{nega}mesmo(&{x}, &{y})"), Bool));
            }
            if !(tx.copia() && ty.copia()) {
                return Err("compara objetos com ==, que no Java olha o endereço".into());
            }
        }
        if (o == "==" || o == "!=") && self.em_caixa(a) != Some(false) && self.em_caixa(b) != Some(false) && [a, b].iter().any(|e| self.em_caixa(e) == Some(true)) {
            return Err("compara Integer com ==, que no Java olha o endereço".into());
        }
        if (o == "==" || o == "!=") && matches!((&x.t, &y.t), (Opt(_), Opt(_))) && self.em_caixa(a) != Some(false) && self.em_caixa(b) != Some(false) {
            return Err("compara dois números que podem ser null com ==, que no Java olha o endereço".into());
        }
        let (x, y) = (self.cheio(x), self.cheio(y));
        if x.t == Bool && y.t == Bool && ["==", "!=", "&", "|", "^"].contains(&o) {
            return Ok(v(format!("({} {o} {})", x.c, y.c), Bool));
        }
        if !x.t.num() || !y.t.num() {
            return Err(format!("{o} entre {} e {}", self.p.nome(&x.t), self.p.nome(&y.t)));
        }
        let desl = matches!(o, "<<" | ">>" | ">>>");
        let t = if desl { maior(&x.t, &I32) } else { maior(&x.t, &y.t) };
        let r = self.p.rs(&t);
        let real = matches!(t, F32 | F64);
        let tipo = |c: String| if c.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit()) { if c.starts_with('-') { format!("({c}_{r})") } else { format!("{c}_{r}") } } else { c };
        let a = tipo(self.conv(x, &t, None)?);
        if desl {
            let b = self.conv(y, &I64, None)?;
            let b = format!("({b}) as u32");
            return Ok(match o {
                "<<" => v(format!("{a}.wrapping_shl({b})"), t),
                ">>" => v(format!("{a}.wrapping_shr({b})"), t),
                _ => v(format!("(({a} as {}).wrapping_shr({b}) as {r})", if t == I64 { "u64" } else { "u32" }), t),
            });
        }
        let b = self.conv(y, &t, None)?;
        Ok(match o {
            "==" | "!=" | "<" | ">" | "<=" | ">=" => v(format!("({a} {o} {b})"), Bool),
            "+" | "-" | "*" | "/" | "%" if real => v(format!("({a} {o} {b})"), t),
            "+" => v(format!("{a}.wrapping_add({b})"), t),
            "-" => v(format!("{a}.wrapping_sub({b})"), t),
            "*" => v(format!("{a}.wrapping_mul({b})"), t),
            "/" => v(self.falha(format!("divide_{r}({a}, {b})")), t),
            "%" => v(self.falha(format!("resto_{r}({a}, {b})")), t),
            "&" | "|" | "^" if !real => v(format!("({a} {o} {b})"), t),
            _ => return Err(format!("operação {o}")),
        })
    }

    // ---- funções anônimas ----

    /// Troca `Tipo::metodo` pela função que ele representa.
    fn sem_ref(&self, e: &E, n: usize) -> R<(Vec<String>, S)> {
        let (a, m) = match e {
            E::Lambda(p, c) => return Ok((p.clone(), (**c).clone())),
            E::Ref(a, m) => (a, m),
            _ => return Err("esperava uma função".into()),
        };
        let ps: Vec<String> = (0..n).map(|k| format!("x{k}")).collect();
        let nomes: Vec<E> = ps.iter().map(|x| E::Nome(x.clone())).collect();
        let t = self.nome_tipo(a);
        let c = match &t {
            Some(t) if m == "new" => E::Novo(TipoJ { nome: t.clone(), args: vec![], dims: 0 }, nomes, false),
            Some(t) => {
                // sem parâmetros não há objeto: só pode ser um método estático
                let fixo = n == 0 || match self.p.acha(self.i, t) {
                    Some(i) => self.p.cs[i].c.metodos.iter().any(|x| x.nome == *m && x.estatico && x.params.len() == n),
                    None => matches!(t.as_str(), "Files" | "Integer" | "Long" | "Math" | "Objects" | "Boolean") || ["valueOf", "of"].contains(&m.as_str()),
                };
                if fixo { E::Chama(Some(a.clone()), m.clone(), nomes) } else { E::Chama(Some(Box::new(nomes[0].clone())), m.clone(), nomes[1..].to_vec()) }
            }
            None => E::Chama(Some(a.clone()), m.clone(), nomes),
        };
        Ok((ps, S::Rende(c)))
    }
    /// Corpo de uma função anônima: parâmetros, código e o tipo devolvido.
    fn anonima(&mut self, e: &E, ts: &[Ty], volta: Option<Ty>, vaga: Option<String>) -> R<(String, String, Ty)> {
        let (ps, c) = self.sem_ref(e, ts.len())?;
        if ps.len() != ts.len() {
            return Err("função com outro número de parâmetros".into());
        }
        self.escopos.push(HashMap::new());
        let mut talvez = vec![];
        let d = format!("{c:?}");
        let ps: Vec<String> = ps.iter().zip(ts).map(|(n, de)| {
            let m = if muda(&d, n) { "mut " } else { "" };
            let (n, t, _) = self.declara(n, de.clone());
            if t != *de {
                // o código compara com null algo que quem chama nunca manda null
                talvez.push(format!("let {m}{n}: {} = Some({n});", self.p.rs(&t)));
                return format!("{n}: {}", self.p.rs(de));
            }
            format!("{m}{n}: {}", self.p.rs(de))
        }).collect();
        self.tenta.push(None);
        self.fecho += 1;
        let ant = (std::mem::replace(&mut self.volta, volta), std::mem::replace(&mut self.vaga_volta, vaga), std::mem::take(&mut self.o), std::mem::take(&mut self.lacos));
        talvez.iter().for_each(|x| self.l(x));
        let c_e_expr = matches!(c, S::Rende(_));
        let r = match c {
            S::Rende(x) => (|| {
                let t = self.volta.clone();
                let y = self.expr(&x, t.as_ref())?;
                Ok(match t {
                    Some(Nada) => (format!("{{ {}; Ok(()) }}", y.c), Nada),
                    Some(t) => {
                        let g = self.vaga_volta.clone();
                        (format!("Ok({})", self.conv(y, &t, g.as_deref())?), t)
                    }
                    None => {
                        let y = self.fecha(y);
                        let t = y.t.clone();
                        (format!("Ok({})", self.dono(y)), t)
                    }
                })
            })(),
            S::Bloco(b) => self.dentro(|g| {
                g.lista(&b)?;
                if g.volta.is_none() {
                    g.volta = Some(Nada);
                }
                if g.volta == Some(Nada) { g.l("Ok(())") } else if !matches!(b.last(), Some(S::Volta(_) | S::Lanca(_))) { g.l("unreachable!()") }
                Ok(())
            })
            .map(|_| (format!("{{\n{}{}}}", self.o, "    ".repeat(self.ident)), self.volta.clone().unwrap_or(Nada))),
            _ => Err("função que não conheço".into()),
        };
        let antes = if c_e_expr { std::mem::take(&mut self.o) } else { String::new() };
        let r = r.map(|(c, t)| if antes.is_empty() { (c, t) } else { (format!("{{\n{antes}{}{c}\n{}}}", "    ".repeat(self.ident), "    ".repeat(self.ident)), t) });
        self.fecho -= 1;
        self.tenta.pop();
        self.escopos.pop();
        (self.volta, self.vaga_volta, self.o, self.lacos) = ant;
        let (c, t) = r?;
        Ok((ps.join(", "), if c.starts_with("{\n") { c } else { format!("{{ {c} }}") }, t))
    }
    /// Se o dono de um `dono::metodo` é um valor que pode mudar depois, e não um tipo, `this` ou uma variável.
    fn dono_calculado(&self, a: &E) -> bool {
        let saida = matches!(a, E::Campo(s, _) if **s == E::Nome("System".into()));
        let fixo = matches!(a, E::Este | E::EsteDe(_)) || matches!(a, E::Nome(n) if self.local(n).is_some() || n == "super");
        !saida && !fixo && self.nome_tipo(a).is_none()
    }
    /// Traduz algo que usa valores calculados antes, um para cada `guarda`, na ordem.
    fn guardando(&mut self, f: impl FnOnce(&mut Self) -> R<V>) -> R<V> {
        self.escopos.push(HashMap::new());
        let ant = std::mem::take(&mut self.guardados);
        let x = f(self);
        let o = std::mem::replace(&mut self.guardados, ant);
        self.escopos.pop();
        let x = x?;
        let vaga = x.vaga.clone();
        let x = self.fecha(x);
        let x = V { c: self.dono(x.clone()), ..x };
        Ok(V { vaga, ..v(format!("{{ {}{} }}", o.concat(), x.c), x.t) })
    }
    fn guarda(&mut self, x: V, java: Option<TipoJ>) -> E {
        self.rot += 1;
        let (n, rust, t) = (format!("{GUARDADO}{}", self.rot), format!("guardado_{}_", self.rot), x.t.clone());
        let c = self.dono(x);
        self.guardados.push(format!("let {rust}: {} = {c}; ", self.p.rs(&t)));
        self.escopos.last_mut().unwrap().insert(n.clone(), Local { rust, t, vaga: String::new(), java, achada: false });
        E::Nome(n)
    }
    /// O mesmo para uma expressão, que pode ficar onde está se não há o que calcular antes.
    fn guarda_expr(&mut self, e: &E, t: Option<&Ty>) -> R<E> {
        if matches!(e, E::Int(_) | E::Long(_) | E::Real(..) | E::Char(_) | E::Txt(_) | E::Bool(_) | E::Nulo | E::Lambda(..)) || matches!(e, E::Nome(n) if n.starts_with(GUARDADO)) {
            return Ok(e.clone());
        }
        let java = self.tipo_java(e);
        let x = self.expr(e, t)?;
        let x = match t {
            Some(t) => v(self.conv(x, t, None)?, t.clone()),
            None => self.fecha(x),
        };
        let x = if x.lit { v(self.dono(x), Str) } else { x };
        Ok(self.guarda(x, java))
    }
    /// Função usada na hora por uma chamada da biblioteca.
    fn fecho(&mut self, e: &E, ts: &[Ty], volta: Option<Ty>) -> R<(String, Ty)> {
        if matches!(e, E::Ref(a, _) if self.dono_calculado(a) && !pura(a)) {
            return Err("função de um objeto que acabou de ser calculado".into());
        }
        let (p, c, t) = self.anonima(e, ts, volta, None)?;
        Ok((format!("|{p}| -> J<{}> {c}", self.p.rs(&t)), t))
    }
    /// Parâmetros, volta e de onde ela vem, para uma interface de um método só.
    fn assinatura(&self, t: &Ty) -> R<(Vec<Ty>, Ty, Option<String>)> {
        Ok(match t {
            Fun(i) => {
                let m = self.p.funcional(*i).ok_or("interface sem método")?;
                (self.p.params(*i, m)?, self.p.volta(*i, m)?, Some(format!("{i}#{m}:r")))
            }
            Func(p, r, _) => (p.clone(), (**r).clone(), None),
            _ => return Err("função passada para algo que o tradutor não conhece".into()),
        })
    }
    /// Função guardada, que leva junto o que usa. Se ela não dá para converter, fica no lugar uma que
    /// só diz isso, e o método entra no relatório como convertido em parte.
    fn funcao(&mut self, e: &E, t: &Ty) -> R<V> {
        self.funcao_crua(e, t).or_else(|m| {
            if m == ANTES {
                return Err(m);
            }
            let (ts, r, _) = self.assinatura(t)?;
            let p: Vec<String> = ts.iter().map(|t| format!("_: {}", self.p.rs(t))).collect();
            let c = format!("(Rc::new(move |{}| -> J<{}> {{ Err(nao_convertido({m:?})) }}) as {})", p.join(", "), self.p.rs(&r), self.p.rs(t));
            self.falhou.get_or_insert(m);
            Ok(v(c, t.clone()))
        })
    }
    fn funcao_crua(&mut self, e: &E, t: &Ty) -> R<V> {
        if let E::Ref(a, m) = e {
            if self.dono_calculado(a) {
                // o Java calcula o dono uma vez, quando cria a função
                let x = self.expr(a, None)?;
                let x = self.cheio(x);
                return self.guardando(|g| {
                    let a = g.guarda(x, None);
                    g.funcao_crua(&E::Ref(Box::new(a), m.clone()), t)
                });
            }
        }
        if let (Fun(i), E::Lambda(ps, _)) = (t, e) {
            // uma classe anônima vê antes as constantes da interface; uma lambda, só as de fora
            let d = format!("{e:?}");
            if let Some(n) = self.p.todas_acima[*i].iter().chain([i]).flat_map(|k| &self.p.cs[*k].c.campos).map(|f| &f.nome).find(|n| !ps.contains(n) && d.contains(&format!("Nome({n:?})"))) {
                return Err(format!("função que fala de {n}, que também é uma constante da interface"));
            }
        }
        let (ts, r, vaga) = self.assinatura(t)?;
        let este = std::mem::replace(&mut self.este, "este".into());
        let x = self.anonima(e, &ts, Some(r.clone()), vaga);
        self.este = este;
        let (p, c, _) = x?;
        let d = format!("{e:?}");
        let mut leva: Vec<String> = self.escopos.iter().flat_map(|s| s.iter()).filter(|(n, _)| d.contains(&format!("Nome({n:?})")) || (*n == FORA && d.contains("EsteDe("))).map(|(_, l)| l.rust.clone()).collect();
        leva.sort();
        leva.dedup();
        let mut o: String = leva.iter().map(|n| format!("let {n} = {n}.clone(); ")).collect();
        if c.split(|x: char| !x.is_alphanumeric() && x != '_').any(|x| x == "este") {
            o += &format!("let este = {}.clone(); ", self.este()?);
        }
        let r = self.p.rs(&r);
        let c = format!("Rc::new(move |{p}| -> J<{r}> {c}) as {}", self.p.rs(t));
        Ok(v(if o.is_empty() { format!("({c})") } else { format!("{{ {o}{c} }}") }, t.clone()))
    }

    // ---- chamadas ----

    fn acha_metodo(&mut self, i: usize, n: &str, args: Args) -> R<Option<usize>> {
        let c: Vec<usize> = self.p.cs[i].c.metodos.iter().enumerate().filter(|(_, m)| m.nome == n && m.params.len() == args.len()).map(|x| x.0).collect();
        if c.len() <= 1 {
            return Ok(c.first().copied());
        }
        // mais de um com o mesmo número de parâmetros: vale o que casa com os tipos
        let mut ts = vec![];
        for a in args {
            // `(String)null` é o jeito do Java de dizer qual versão quer
            ts.push(match a {
                E::Lambda(..) | E::Ref(..) => None,
                E::Cast(t, x) if **x == E::Nulo => Some(self.p.tipo(self.i, t)?),
                _ => Some(self.expr(a, None)?.t),
            });
        }
        let bons: Vec<usize> = c.iter().copied().filter(|m| self.p.params(i, *m).is_ok_and(|p| p.iter().zip(&ts).all(|(p, t)| t.as_ref().is_none_or(|t| *t == Nulo || t.sem_opt() == p.sem_opt())))).collect();
        if bons.len() == 1 {
            return Ok(Some(bons[0]));
        }
        // nenhuma com os tipos exatos: serve a única em que cada um cabe
        let cabe = |p: &Ty, t: &Ty| *t == Nulo || t.sem_opt() == p.sem_opt() || match (t.sem_opt(), p.sem_opt()) {
            (Cls(a) | Dyn(a), Dyn(b)) => self.p.sub(*a, *b),
            (t, L("Numero", _)) => t.num() && *t != U16,
            (_, L("Objeto", _)) => true,
            // `int` cabe num `long`, e o Java pode preferir um a outro
            (t, p) => {
                let ordem = [I8, I16, I32, I64, F32, F64];
                let k = |x: &Ty| ordem.iter().position(|y| x == y);
                k(p).is_some_and(|p| if *t == U16 { p >= 2 } else { k(t).is_some_and(|t| t < p) })
            }
        };
        let bons: Vec<usize> = c.into_iter().filter(|m| self.p.params(i, *m).map_or(true, |p| p.iter().zip(&ts).all(|(p, t)| t.as_ref().is_none_or(|t| cabe(p, t))))).collect();
        if let [m] = bons[..] { Ok(Some(m)) } else { Err(format!("{n}: não sei qual das versões do método é")) }
    }
    /// `f(a, b, c)` de um método `f(A a, B... resto)`: os que sobram viram um vetor.
    fn junta_soltos(&mut self, i: usize, n: &str, args: Args) -> R<Option<Vec<E>>> {
        let ms = &self.p.cs[i].c.metodos;
        if ms.iter().any(|m| m.nome == n && !m.varia && m.params.len() == args.len()) {
            return Ok(None);
        }
        let v: Vec<usize> = (0..ms.len()).filter(|k| ms[*k].nome == n && ms[*k].varia && args.len() + 1 >= ms[*k].params.len()).collect();
        let [m] = v[..] else { return if v.is_empty() { Ok(None) } else { Err(format!("{n}: não sei qual das versões do método é")) } };
        let ps = self.p.cs[i].c.metodos[m].params.clone();
        if args.len() == ps.len() && matches!(self.expr(&args[args.len() - 1], None)?.t.sem_opt(), Vet(_) | Nulo) {
            return Ok(None);
        }
        let mut t = ps[ps.len() - 1].0.clone();
        t.dims -= 1;
        if self.p.tipo(i, &t)? != self.p.tipo(self.i, &t)? {
            return Err(format!("{n}: {} é outro tipo aqui", t.nome));
        }
        let (a, resto) = args.split_at(ps.len() - 1);
        Ok(Some(a.iter().cloned().chain([E::NovoVetor(t, vec![], Some(resto.to_vec()))]).collect()))
    }
    /// Se está dentro de um `hashCode`, onde o número só serve para o mapa.
    fn em_hash(&self) -> bool {
        self.chave.split_once('#').is_some_and(|(i, m)| m.parse::<usize>().is_ok_and(|m| i.parse::<usize>().is_ok_and(|i| self.p.cs[i].c.metodos.get(m).is_some_and(|m| m.nome == "hashCode" && m.params.is_empty()))))
    }
    /// O número de um valor, para o `hashCode` do mod. Valores iguais dão o mesmo.
    fn resumo(&mut self, a: &E) -> R<String> {
        let x = self.expr(a, None)?;
        let x = self.fecha(x);
        Ok(match &x.t {
            Nulo => "0".into(),
            F32 => format!("resumo(&bits32({}))", x.c),
            F64 => format!("resumo(&bits64({}))", x.c),
            t if self.p.tem_hash(t) => format!("resumo({})", self.refe(x)),
            t => return Err(format!("hashCode de {}", self.p.nome(t))),
        })
    }
    fn argumentos(&mut self, i: usize, m: usize, args: Args) -> R<String> {
        let ps = self.p.params(i, m)?;
        let mut c = vec![];
        for (k, (a, t)) in args.iter().zip(&ps).enumerate() {
            let me = &self.p.cs[i].c.metodos[m];
            self.so_le = matches!(a, E::Chama(_, n, _) if VISTAS.contains(&n.as_str())) && me.corpo.is_some() && so_lida(&format!("{:?}", me.corpo), &me.params[k].1);
            let x = self.expr(a, Some(t))?;
            c.push(self.conv(x, t, Some(&format!("{i}#{m}:p{k}")))?);
        }
        Ok(c.join(", "))
    }
    /// Chama um método do próprio mod. `alvo` vazio é método estático ou construtor.
    fn do_mod(&mut self, i: usize, alvo: Option<V>, n: &str, args: Args) -> R<V> {
        self.tem(i)?;
        self.usa.insert(i);
        if let Some(a) = self.junta_soltos(i, n, args)? {
            return self.do_mod(i, alvo, n, &a);
        }
        if n == "hashCode" && !self.em_hash() {
            return Err("usa o número do hashCode, que aqui é outro".into());
        }
        let Some(m) = self.acha_metodo(i, n, args)? else {
            if !n.is_empty() && !self.p.cs[i].c.partes.iter().any(|x| x.1 == n && args.is_empty()) {
                for a in self.p.todas_acima[i].clone() {
                    let interface = self.p.cs[a].c.especie == Especie::Interface;
                    if self.p.cs[a].c.metodos.iter().any(|m| m.nome == n && m.params.len() == args.len() && !(m.estatico && interface)) {
                        return self.do_mod(a, alvo, n, args);
                    }
                }
            }
            let info = &self.p.cs[i];
            let enu = info.c.especie == Especie::Enum;
            let r = info.rust.clone();
            let campo = info.c.partes.iter().any(|x| x.1 == n);
            return match (alvo, n, args.len()) {
                (Some(x), _, 0) if campo => Ok(self.campo(i, Some((x.c, x.t)), n)?.unwrap()),
                (Some(x), "name", 0) if enu => Ok(v(format!("{}.texto()", x.c), Str)),
                (Some(x), "ordinal", 0) if enu => Ok(v(format!("({} as i32)", x.c), I32)),
                (Some(x), "toString", 0) => Ok(v(self.texto(x)?, Str)),
                (Some(x), "equals", 1) => self.igual(x, &args[0]),
                (Some(x), _, _) if self.p.cs[i].raiz.is_some() => self.metodo_da_mae(i, x, n, args),
                (None, "values", 0) if enu => Ok(v(format!("Vetor::de({r}::TODOS.to_vec())"), Vet(Box::new(Cls(i))))),
                _ => Err(format!("não achei o método {}.{n}", self.p.cs[i].c.nome)),
            };
        };
        let me = self.p.cs[i].c.metodos[m].clone();
        if !n.is_empty() && !self.p.todas_acima[i].is_empty() {
            // a mãe pode ter outro método com o mesmo nome e outros parâmetros, e o Java escolheria entre os dois
            let ps = self.p.params(i, m)?;
            let outro = self.p.todas_acima[i].iter().any(|a| self.p.cs[*a].c.metodos.iter().any(|x| x.nome == n && x.params.len() == args.len()) && self.p.acha_igual(*a, n, &ps).is_none());
            if outro {
                for (a, p) in args.iter().zip(&ps) {
                    if !matches!(a, E::Lambda(..) | E::Ref(..)) && self.expr(a, None)?.t.sem_opt() != p.sem_opt() {
                        return Err(format!("{n}: não sei qual das versões do método é"));
                    }
                }
            }
        }
        if let (Some(x), false) = (&alvo, me.estatico || n.is_empty()) {
            if self.p.funcional(i) == Some(m) {
                let c = x.c.clone();
                return self.chama_funcao(i, m, c, args);
            }
            if self.p.cs[i].aberta && !me.privado {
                let (r, rm) = self.p.vaga_de(i, m)?;
                if me.generico {
                    return Err("método genérico".into());
                }
                self.usa.insert(r);
                let c = if self.eh_enum(&x.t) { format!("Rc::new({})", x.c) } else { self.dono(x.clone()) };
                let a = self.argumentos(r, rm, args)?;
                let k = format!("{r}#{rm}");
                self.chama.insert(k.clone());
                let c = format!("{}Dyn::v{r}_{}({c}{}{a})", self.p.cs[r].rust, self.p.metodo_rust(r, rm).trim_start_matches("r#"), if a.is_empty() { "" } else { ", " });
                return Ok(V { vaga: Some(format!("{k}:r")), ..v(self.falha(c), self.p.volta(r, rm)?) });
            }
            if self.p.cs[i].aberta || self.p.funcional(i).is_some() {
                return self.direto(i, m, x.clone(), args);
            }
        }
        let a = self.argumentos(i, m, args)?;
        let t = self.p.volta(i, m)?;
        let k = format!("{i}#{m}");
        let rn = self.p.metodo_rust(i, m);
        let c = match alvo {
            Some(x) if !me.estatico => format!("{}.{rn}({a})", x.c),
            None if !me.estatico && !n.is_empty() => return Err(format!("chama {n} sem o objeto")),
            _ => format!("{}::{rn}({a})", self.p.lar(i)),
        };
        self.chama.insert(k.clone());
        let c = if self.p.lancam.contains(&k) { self.falha(c) } else { c };
        // no `new`, a classe carrega antes de os argumentos serem calculados
        let c = if n.is_empty() && !args.iter().all(fixo) { self.carregada(i, c) } else { c };
        Ok(V { vaga: Some(format!("{k}:r")).filter(|_| !n.is_empty()), ..v(c, t) })
    }
    /// Chama o método que está escrito na própria classe `i`, sem olhar se o objeto tem outro.
    fn direto(&mut self, i: usize, m: usize, x: V, args: Args) -> R<V> {
        self.tem(i)?;
        self.usa.insert(i);
        let t = self.p.este_ty(i, false);
        let x = if x.t == t { x.c } else { self.conv(x, &t, None)? };
        let a = self.argumentos(i, m, args)?;
        let k = format!("{i}#{m}");
        self.chama.insert(k.clone());
        let c = format!("{}::{}(&{x}{}{a})", self.p.lar(i), self.p.metodo_rust(i, m), if a.is_empty() { "" } else { ", " });
        let c = if self.p.lancam.contains(&k) { self.falha(c) } else { c };
        Ok(V { vaga: Some(format!("{k}:r")), ..v(c, self.p.volta(i, m)?) })
    }
    fn chama_funcao(&mut self, i: usize, m: usize, c: String, args: Args) -> R<V> {
        let a = self.argumentos(i, m, args)?;
        let t = self.p.volta(i, m)?;
        Ok(v(self.falha(format!("({c})({a})")), t))
    }
    fn igual(&mut self, x: V, b: &E) -> R<V> {
        let y = self.expr(b, Some(&x.t.clone()))?;
        let (x, y) = (self.fecha(x), self.fecha(y));
        let solto = |t: &Ty| matches!(t, Dyn(_) | L("Objeto", _));
        if y.t != Nulo && (solto(&x.t) || solto(y.t.sem_opt())) {
            if !self.p.tem_hash(&x.t) || !self.p.tem_hash(y.t.sem_opt()) {
                return Err(format!("equals entre {} e {}", self.p.nome(&x.t), self.p.nome(&y.t)));
            }
            let g = L("Objeto", vec![]);
            let x = self.sobe(x, &g)?;
            let c = if let Opt(t) = y.t.clone() {
                let s = self.sobe(v("y", *t), &g)?;
                format!("{{ let eu = {x}; {}.is_some_and(|y| Objeto::igual(&*eu, Objeto::eu(&*{s}))) }}", self.dono(y))
            } else {
                format!("Objeto::igual(&*{x}, Objeto::eu(&*{}))", self.sobe(y, &g)?)
            };
            return Ok(v(c, Bool));
        }
        if y.t == Nulo {
            return Ok(v(format!("{{ let _ = {}; false }}", self.refe(x)), Bool));
        }
        if y.t.sem_opt() != &x.t {
            return Err(format!("equals entre {} e {}", self.p.nome(&x.t), self.p.nome(&y.t)));
        }
        // no Java, uma frase só é igual a ela mesma
        if !self.p.tem_hash(&x.t) || x.t == L("Frase", vec![]) {
            return Err(format!("equals de {}", self.p.nome(&x.t)));
        }
        if matches!(y.t, Opt(_)) {
            let x = self.dono(x);
            return Ok(v(format!("(Some({x}) == {})", y.c), Bool));
        }
        // String com &str: os dois lados precisam ser do mesmo jeito
        if x.t == Str {
            let l = |x: &V| if x.lit { x.c.clone() } else { format!("{}.as_str()", x.c) };
            return Ok(v(format!("({} == {})", l(&x), l(&y)), Bool));
        }
        Ok(v(format!("({} == {})", x.c, y.c), Bool))
    }

    fn chamada(&mut self, alvo: Option<&E>, n: &str, args: Args, esp: Option<&Ty>) -> R<V> {
        if let (Some(a), "hashCode", [], true) = (alvo, n, args, self.em_hash()) {
            return Ok(v(self.resumo(a)?, I32));
        }
        if n == TRANCA {
            return match self.expr(&args[0], None) {
                Ok(x) if matches!(x.t, Opt(_)) => {
                    let x = self.cheio(x);
                    Ok(v(format!("let _ = {}", x.c), Nada))
                }
                Ok(_) => Ok(v("()", Nada)),
                // um `new Object()` guardado num campo final só serve de tranca
                Err(m) => {
                    let (E::Nome(c) | E::Campo(_, c)) = &args[0] else { return Err(m) };
                    let mut k = Some(self.i);
                    while let Some(i) = k {
                        if let Some(f) = self.p.cs[i].c.campos.iter().find(|f| f.nome == *c) {
                            return if f.fim && matches!(f.valor, Some(E::Novo(..))) { Ok(v("()", Nada)) } else { Err(m) };
                        }
                        k = self.p.cs[i].fora;
                    }
                    Err(m)
                }
            };
        }
        if let (Some(E::ClasseDe(_)), "getResourceAsStream", [E::Txt(r)]) = (alvo, n, args) {
            let tem = r.strip_prefix('/').and_then(|r| self.p.recursos.get(r)).ok_or_else(|| format!("abre {r}, um arquivo do mod que não deu para levar"))?;
            let t = L("Entrada", vec![]);
            if !tem {
                return Ok(v("None::<Entrada>", t.com_opt()));
            }
            self.p.usa_recursos.set(true);
            return Ok(v(format!("crate::recursos::abre({:?})", &r[1..]), t.com_opt()));
        }
        if let Some(x) = self.servico(alvo, n, args) {
            return x;
        }
        if let Some(x) = self.evento_do_fabric(alvo, n, args) {
            return x;
        }
        let Some(a) = alvo else {
            let mut k = Some(self.i);
            while let Some(i) = k {
                if let Some(m) = self.p.cs[i].c.metodos.iter().find(|m| m.nome == n) {
                    let fixo = m.estatico;
                    if !fixo && i != self.i {
                        return Err(format!("chama {n}, do objeto de fora"));
                    }
                    let x = if fixo { None } else { Some(V { lugar: true, ..v(self.este()?, self.este_t.clone()) }) };
                    return self.do_mod(i, x, n, args);
                }
                if i == self.i && self.p.cs[i].c.partes.iter().any(|x| x.1 == n) {
                    let x = V { lugar: true, ..v(self.este()?, self.este_t.clone()) };
                    return self.do_mod(i, Some(x), n, args);
                }
                // a mãe mais próxima primeiro
                    for h in self.p.cs[i].herda.clone().into_iter().rev() {
                    if self.p.cs[h].c.metodos.iter().any(|m| m.nome == n && m.estatico) {
                        return self.do_mod(h, None, n, args);
                    }
                }
                if i == self.i && !self.estatico && self.p.todas_acima[i].iter().any(|a| self.p.cs[*a].c.metodos.iter().any(|m| m.nome == n && !m.estatico)) {
                    let x = V { lugar: true, ..v(self.este()?, self.este_t.clone()) };
                    return self.do_mod(i, Some(x), n, args);
                }
                if i == self.i && self.p.cs[i].raiz.is_some() && !self.estatico {
                    let x = V { lugar: true, ..v(self.este()?, self.este_t.clone()) };
                    return self.metodo_da_mae(i, x, n, args);
                }
                k = self.p.cs[i].fora;
            }
            return Err(format!("não achei o método {n}"));
        };
        if *a == E::Nome("super".into()) {
            let x = V { lugar: true, ..v(self.este()?, self.este_t.clone()) };
            if !self.p.todas_acima[self.i].is_empty() {
                // vale o código da mãe mais próxima que tem o método, mesmo que a filha tenha outro
                let mut ts = vec![];
                for a in args {
                    ts.push(self.expr(a, None)?.t);
                }
                if let Some((d, m)) = self.p.implementa(self.i, n, &ts, true) {
                    return self.direto(d, m, x, args);
                }
                // o parâmetro da mãe pode ser de um tipo mais geral; só vale se houver um método só com esse nome
                let mut ms: Vec<(usize, usize)> = vec![];
                for k in self.p.todas_acima[self.i].iter().copied().filter(|k| self.p.cs[*k].c.especie != Especie::Interface) {
                    for (m, x) in self.p.cs[k].c.metodos.iter().enumerate().filter(|(_, x)| x.nome == n && !x.estatico && x.params.len() == args.len()) {
                        if x.corpo.is_none() {
                            return Err(format!("super.{n} sem código na mãe"));
                        }
                        ms.push((k, m));
                    }
                }
                let tipos = |s: &Self, (k, m): (usize, usize)| s.p.cs[k].c.metodos[m].params.iter().map(|p| s.p.tipo(k, &p.0)).collect::<R<Vec<_>>>();
                if let Some(um) = ms.first().copied() {
                    let ps = tipos(self, um)?;
                    if ms.iter().all(|x| tipos(self, *x).as_ref() == Ok(&ps)) {
                        return self.direto(um.0, um.1, x, args);
                    }
                }
                return Err(format!("super.{n} com parâmetros de outro tipo"));
            }
            let s = format!("super${n}");
            return if self.p.cs[self.i].c.metodos.iter().any(|m| m.nome == s && m.params.len() == args.len()) { self.do_mod(self.i, Some(x), &s, args) } else { self.metodo_da_mae(self.i, x, n, args) };
        }
        if let E::Campo(s, f) = a {
            if **s == E::Nome("System".into()) && (f == "out" || f == "err") {
                if n != "println" && n != "print" {
                    return Err(format!("System.{f}.{n}"));
                }
                let m = format!("{}{n}", if f == "err" { "e" } else { "" });
                if args.is_empty() {
                    return Ok(v(format!("{m}!()"), Nada));
                }
                let x = self.expr(&args[0], None)?;
                let (f, a) = self.parte(x)?;
                return Ok(v(format!("{m}!({f:?}{})", a.iter().map(|x| format!(", {x}")).collect::<String>()), Nada));
            }
        }
        if let Some(t) = self.nome_tipo(a) {
            return match self.p.acha(self.i, &t) {
                Some(i) => self.do_mod(i, None, n, args),
                None => self.fixa(&t, n, args, esp),
            };
        }
        self.so_le = LEITURAS.contains(&n) || VISTAS.contains(&n);
        let x = self.expr(a, None)?;
        if matches!(x.t, Opt(_)) && args.iter().any(efeito) {
            // o Java calcula os argumentos antes de ver que o objeto é `null`
            return self.guardando(|g| {
                let java = g.tipo_java(a);
                let a = g.guarda(x, java);
                let mut novos = vec![];
                for e in args {
                    novos.push(g.guarda_expr(e, None)?);
                }
                g.chamada(Some(&a), n, &novos, esp)
            });
        }
        let x = self.cheio(x);
        match x.t.clone() {
            Cls(i) if !pura(a) && self.p.cs[i].c.metodos.iter().any(|m| m.nome == n && m.estatico) => Err(format!("chama {n}, estático, por um objeto que acabou de ser calculado")),
            Cls(i) if self.p.cs[i].modelo && self.p.cs[i].fqn == "com.google.gson.JsonObject" && matches!((n, args), ("entrySet" | "keySet", [])) => return self.chamada(Some(&E::Chama(alvo.cloned().map(Box::new), "asMap".into(), vec![])), n, args, esp),
            Cls(i) | Dyn(i) => self.do_mod(i, Some(x), n, args),
            Fun(i) if self.p.cs[i].c.metodos.iter().any(|m| m.nome == n && m.corpo.is_some()) => self.do_mod(i, Some(x), n, args),
            Fun(i) => {
                let m = self.p.funcional(i).ok_or("interface sem método")?;
                if self.p.cs[i].c.metodos[m].nome != n {
                    return Err(format!("não achei o método {n}"));
                }
                let a = self.argumentos(i, m, args)?;
                let t = self.p.volta(i, m)?;
                Ok(v(self.falha(format!("({})({a})", x.c)), t))
            }
            Func(ps, r, m) if m == n && ps.len() == args.len() => {
                let mut a = vec![];
                for (e, t) in args.iter().zip(&ps) {
                    a.push(self.como(e, t)?);
                }
                Ok(v(self.falha(format!("({})({})", x.c, a.join(", "))), *r))
            }
            t => {
                let c = x.c.clone();
                let r = if matches!(t, L("FilaDeItens", _)) { self.metodo_do_mundo(&x, n, args, esp)? } else { self.lib(x.clone(), &t, n, args)? };
                if pura(a) || !c.contains('(') || r.fmt.is_some() || r.c.matches(&c).count() < 2 {
                    return Ok(r);
                }
                // o código usa o objeto mais de uma vez, e o Java o calcula uma só
                self.guardando(|g| {
                    let E::Nome(a) = g.guarda(x, None) else { unreachable!() };
                    let l = g.local(&a).unwrap().rust.clone();
                    g.lib(V { lugar: true, ..v(l, t.clone()) }, &t, n, args)
                })
            }
        }
    }
    /// `ServiceLoader` com a classe à vista, direto ou por um `load(Classe.class)` do mod: cria a única
    /// classe do mod que faz o serviço.
    fn servico(&mut self, alvo: Option<&E>, n: &str, args: Args) -> Option<R<V>> {
        let direto = || {
            let E::Chama(Some(f), ff, _) = alvo? else { return None };
            let E::Chama(Some(s), l, a) = &**f else { return None };
            let [E::ClasseDe(t)] = a.as_slice() else { return None };
            (matches!(n, "orElseThrow" | "get") && ff == "findFirst" && l == "load" && **s == E::Nome("ServiceLoader".into())).then_some(t)
        };
        let t = direto().or_else(|| {
            let [E::ClasseDe(t)] = args else { return None };
            let i = match alvo {
                None => self.i,
                Some(a) => self.p.acha(self.i, &self.nome_tipo(a)?)?,
            };
            self.p.cs[i].c.metodos.iter().any(|m| m.nome == n && m.estatico && carrega_servico(m)).then_some(t)
        })?;
        let Some(q) = self.p.acha(self.i, &t.nome) else { return Some(Err(format!("ServiceLoader de {}, que é de fora do mod", t.nome))) };
        let faz = |i: usize| self.p.sub(i, q) || self.p.cs[i].herda.iter().copied().chain([i]).any(|k| self.p.cs[k].c.interfaces.iter().any(|x| self.p.acha(k, &x.nome) == Some(q)));
        let v: Vec<usize> = (0..self.p.cs.len()).filter(|i| self.p.cs[*i].c.especie != Especie::Interface && !self.p.cs[*i].c.abstrata && faz(*i)).collect();
        Some(match v[..] {
            [i] => self.do_mod(i, None, "", &[]),
            [] => Err(format!("nenhuma classe do mod faz {}", t.nome)),
            _ => Err(format!("mais de uma classe faz {}", t.nome)),
        })
    }
    /// `EVENTO.register(...)` do Fabric, e `Screens.getWidgets(tela).add(...)`.
    fn evento_do_fabric(&mut self, alvo: Option<&E>, n: &str, args: Args) -> Option<R<V>> {
        let [a] = args else { return None };
        let l = |n| L(n, vec![]);
        if let (Some(E::Chama(Some(s), g, t)), "add") = (alvo, n) {
            let t = t.first().filter(|_| g == "getWidgets")?;
            if self.p.fqn_lib(self.i, &self.nome_tipo(s)?) != "net.fabricmc.fabric.api.client.screen.v1.Screens" {
                return None;
            }
            return Some((|| Ok(v(format!("{{ let tela = {}; tela.base().poe({}); true }}", self.como(t, &l("Tela"))?, self.como(a, &l("Peca"))?), Bool)))());
        }
        if let Some(x) = self.evento_do_mundo(alvo, n, a) {
            return Some(x);
        }
        let (Some(E::Campo(t, e)), "register") = (alvo, n) else { return None };
        let t = self.nome_tipo(t)?;
        // o JRUST escreveu este evento em Java
        if self.p.acha(self.i, &t).is_some() {
            return None;
        }
        let f = self.p.fqn_lib(self.i, &t);
        let (tipos, metodo, liga): (Vec<Ty>, _, _) = match (f.strip_prefix("net.fabricmc.fabric.api.client.")?, e.as_str()) {
            ("event.lifecycle.v1.ClientTickEvents", "END_CLIENT_TICK") => (vec![l("Jogo")], "onEndTick", "Eventos.em_tique(Rc::new(move |_| f(Jogo)))"),
            ("event.lifecycle.v1.ClientLifecycleEvents", "CLIENT_STARTED") => (vec![l("Jogo")], "onClientStarted", "em_segundo_plano(Rc::new(move || f(Jogo)))"),
            ("screen.v1.ScreenEvents", "AFTER_INIT") => (vec![l("Jogo"), l("Tela"), I32, I32], "afterInit", "Eventos.em_tela(Rc::new(move |e| { let (l, a) = (valor_de(&e.0.base().width), valor_de(&e.0.base().height)); f(Jogo, e.0, l, a) }))"),
            _ => return Some(Err(format!("usa o evento {e}, do Fabric"))),
        };
        self.p.jogo.set(true);
        // o Vineflower às vezes escreve o tipo da função antes dela
        let a = match a {
            E::Cast(_, x) if matches!(**x, E::Lambda(..) | E::Ref(..)) => x,
            _ => a,
        };
        Some(self.como(a, &Func(tipos, Box::new(Nada), metodo)).map(|f| v(format!("{{ let f = {f}; {liga} }}"), Nada)))
    }
    /// Método que o mod herdou de `Screen` ou `AbstractButton`.
    fn metodo_da_mae(&mut self, i: usize, x: V, n: &str, args: Args) -> R<V> {
        let r = self.p.cs[i].raiz.ok_or_else(|| format!("não achei o método {n}"))?;
        let b = format!("{}.mae_", x.c);
        let g = || L("Pincel", vec![]);
        if let ("Peca" | "Rolo", "extractRenderState", [_] | [_, _, _, _]) = (r, n, args) {
            return Ok(v(self.pinta(&format!("({}.clone() as Peca).desenha", x.c), args)?, Nada));
        }
        match r {
            "Item" => return self.super_do_item(&x, n, args),
            "Peca" => return self.peca(&b, n, args),
            "Rolo" => return self.rolo(i, &x.c, n, args),
            "Linha" => {
                return Ok(match (n, args) {
                    ("getX" | "getY" | "getWidth" | "getHeight", []) => v(format!("valor_de(&{b}.{})", n[3..].to_lowercase()), I32),
                    ("mouseClicked", [a, d]) => {
                        let c = [self.como(a, &CLIQUE)?, self.como(d, &Bool)?].join(", ");
                        v(self.falha(format!("clica_filhos(&{}, {c})", x.c)), Bool)
                    }
                    _ => return Err(format!("usa ContainerObjectSelectionList.Entry.{n}, do Minecraft")),
                });
            }
            _ => {}
        }
        Ok(match (n, args) {
            ("init" | "removed" | "tick", []) => v("()", Nada),
            ("addRenderableWidget", [a]) => {
                let y = self.expr(a, None)?;
                let y = self.cheio(y);
                let t = y.t.clone();
                let y = self.dono(y);
                let c = self.conv(V { lugar: true, ..v("peca", t.clone()) }, &L("Peca", vec![]), None)?;
                v(format!("{{ let peca = {y}; {b}.poe({c}); peca }}"), t)
            }
            ("clearWidgets", []) => v(format!("{b}.limpa()"), Nada),
            ("rebuildWidgets", []) => v(self.falha(format!("{b}.refaz()")), Nada),
            ("setFocused", [a]) => v(format!("{b}.foca({})", self.como(a, &L("Peca", vec![]).com_opt())?), Nada),
            ("getTitle", []) => v(format!("{b}.title.clone()"), L("Componente", vec![])),
            ("onClose", []) => v(self.falha(format!("{b}.fecha()")), Nada),
            ("extractPanorama", [a]) => v(format!("{b}.panorama(&{}, 0.0)", self.como(a, &g())?), Nada),
            ("extractPanorama", [a, c]) => v(format!("{b}.panorama(&{}, {})", self.como(a, &g())?, self.como(c, &F32)?), Nada),
            ("extractBlurredBackground", [a]) => v(format!("{b}.borra(&{})", self.como(a, &g())?), Nada),
            ("extractRenderState" | "extractBackground", [_] | [_, _, _, _]) => v(self.pinta(&format!("{b}.{}", if n == "extractBackground" { "fundo" } else { "desenha" }), args)?, Nada),
            _ => return Err(format!("usa Screen.{n}, do Minecraft")),
        })
    }
    /// Chama `f(pincel, x, y, parte)`. Até a 26.3 o Java passa os quatro; depois, só o primeiro.
    fn pinta(&mut self, f: &str, args: Args) -> R<String> {
        let g = self.como(&args[0], &L("Pincel", vec![]))?;
        let [_, x, y, p] = args else {
            let c = self.falha(format!("{f}(q_.0, q_.1, q_.2, q_.3)"));
            return Ok(format!("{{ let q_ = {g}.quadro(); {c} }}"));
        };
        let c = [g, self.como(x, &I32)?, self.como(y, &I32)?, self.como(p, &F32)?].join(", ");
        Ok(self.falha(format!("{f}({c})")))
    }
    /// Métodos de `ContainerObjectSelectionList`; `x` é a lista do mod.
    fn rolo(&mut self, i: usize, x: &str, n: &str, args: Args) -> R<V> {
        let b = format!("{x}.mae_");
        let eu = format!("({x}.clone() as Rolo)");
        Ok(match (n, args) {
            ("replaceEntries", [a]) => {
                let (c, t) = self.itens(a)?;
                let Cls(k) = t else { return Err("replaceEntries com linhas de outro tipo".into()) };
                if self.p.cs[k].raiz != Some("Linha") {
                    return Err("replaceEntries com linhas de outro tipo".into());
                }
                v(format!("{b}.troca_linhas({c}.into_iter().map(|x| x as Linha).collect())"), Nada)
            }
            ("clearEntries", []) => v(format!("{b}.troca_linhas(vec![])"), Nada),
            ("refreshScrollAmount", []) => v(format!("{b}.rola_ate({b}.rolado())"), Nada),
            ("scrollAmount", []) => v(format!("{b}.rolado()"), F64),
            ("setScrollAmount", [a]) => v(format!("{b}.rola_ate({})", self.como(a, &F64)?), Nada),
            ("scrollable", []) => v(format!("({b}.maximo() > 0)"), Bool),
            ("maxScrollAmount", []) => v(format!("{b}.maximo()"), I32),
            ("scrollBarY", []) => v(format!("{b}.y_da_barra()"), I32),
            ("scrollerHeight", []) => v(format!("{b}.altura_da_barra()"), I32),
            ("isOverScrollbar", [a, c]) => {
                let c = [self.como(a, &F64)?, self.como(c, &F64)?].join(", ");
                v(self.falha(format!("na_barra(&{eu}, {c})")), Bool)
            }
            ("getRowWidth" | "getRowLeft" | "scrollBarX", []) => {
                let m = match n {
                    "getRowWidth" => "largura_da_linha",
                    "getRowLeft" => "esquerda_da_linha",
                    _ => "x_da_barra",
                };
                // `super.x()` de um método que o mod trocou
                if self.p.cs[i].c.metodos.iter().any(|m| m.nome == n) {
                    return Err(format!("usa super.{n}, do Minecraft"));
                }
                v(self.falha(format!("{eu}.{m}()")), I32)
            }
            _ => return self.peca(&b, n, args),
        })
    }
    /// Métodos de `EditBox`.
    fn escreve(&mut self, c: &str, n: &str, args: Args) -> R<V> {
        Ok(match (n, args) {
            ("getValue", []) => v(format!("{c}.valor()"), Str),
            ("setValue", [a]) => {
                let a = self.txt(a)?;
                v(self.falha(format!("{c}.troca({a})")), Nada)
            }
            ("setMaxLength", [a]) => {
                let a = self.como(a, &I32)?;
                v(self.falha(format!("{c}.limita({a})")), Nada)
            }
            ("setBordered", [a]) => v(format!("{c}.borda.set({})", self.como(a, &Bool)?), Nada),
            ("setTextColor", [a]) => v(format!("{c}.cor.set({})", self.como(a, &I32)?), Nada),
            ("setHint", [a]) => v(format!("{{ let novo = {}; *{c}.sugestao.borrow_mut() = Some(novo); }}", self.como(a, &L("Componente", vec![]))?), Nada),
            ("setResponder", [f]) => {
                let f = self.como(f, &Func(vec![Str], Box::new(Nada), "accept"))?;
                v(format!("{{ let novo = {f}; *{c}.avisa.borrow_mut() = Some(novo); }}"), Nada)
            }
            ("setFocused", _) => return Err("usa EditBox.setFocused, do Minecraft".into()),
            _ => return self.peca(&format!("{c}.base()"), n, args),
        })
    }
    /// Métodos de `AbstractWidget`; `b` é um `PecaBase`.
    fn peca(&mut self, b: &str, n: &str, args: Args) -> R<V> {
        let cp = || L("Componente", vec![]);
        Ok(match (n, args) {
            ("getX" | "getY" | "getWidth" | "getHeight", []) => v(format!("valor_de(&{b}.{})", n[3..].to_lowercase()), I32),
            ("getRight", []) => v(format!("{b}.caixa()[2]"), I32),
            ("getBottom", []) => v(format!("{b}.caixa()[3]"), I32),
            ("setX" | "setY" | "setWidth" | "setHeight", [a]) => v(format!("{{ let novo = {}; *{b}.{}.borrow_mut() = novo; }}", self.como(a, &I32)?, n[3..].to_lowercase()), Nada),
            ("setPosition", [x, y]) => v(format!("{{ let novo = ({}, {}); *{b}.x.borrow_mut() = novo.0; *{b}.y.borrow_mut() = novo.1; }}", self.como(x, &I32)?, self.como(y, &I32)?), Nada),
            ("getMessage", []) => v(format!("valor_de(&{b}.message)"), cp()),
            ("setMessage", [a]) => v(format!("{{ let novo = {}; *{b}.message.borrow_mut() = novo; }}", self.como(a, &cp())?), Nada),
            ("setTooltip", [a]) => v(format!("{{ let novo = {}; *{b}.dica.borrow_mut() = novo; }}", self.como(a, &L("Dica", vec![]).com_opt())?), Nada),
            ("isActive", []) => v(format!("{b}.ativa()"), Bool),
            ("isFocused", []) => v(format!("valor_de(&{b}.focused)"), Bool),
            ("isHovered", []) => v(format!("valor_de(&{b}.isHovered)"), Bool),
            ("isHoveredOrFocused", []) => v(format!("(valor_de(&{b}.isHovered) || valor_de(&{b}.focused))"), Bool),
            ("isHighlighted", []) => v(format!("{b}.destacada()"), Bool),
            ("defaultButtonNarrationText", [o]) => v(format!("{b}.fala_de_botao(&{})", self.como(o, &L("Narracao", vec![]))?), Nada),
            _ => return Err(format!("usa AbstractWidget.{n}, do Minecraft")),
        })
    }
    /// O texto que a fonte ou o desenho recebe.
    fn escrito(&mut self, e: &E) -> R<String> {
        let x = self.expr(e, None)?;
        let x = self.cheio(x);
        if !matches!(x.t, Str | L("Componente" | "Frase", _)) {
            return Err(format!("esperava um texto, veio {}", self.p.nome(&x.t)));
        }
        Ok(self.refe(x))
    }
    fn inteiros(&mut self, es: &[E]) -> R<String> {
        Ok(es.iter().map(|e| self.como(e, &I32)).collect::<R<Vec<_>>>()?.join(", "))
    }
    /// Métodos dos objetos do Minecraft e do NeoForge.
    fn do_jogo(&mut self, x: &V, t: &str, n: &str, args: Args) -> R<V> {
        let l = |n| L(n, vec![]);
        let c = &x.c;
        Ok(match (t, n, args) {
            ("Peca", "extractRenderState", [_] | [_, _, _, _]) => v(self.pinta(&format!("{c}.clone().desenha"), args)?, Nada),
            ("Peca", _, _) => return self.peca(&format!("{c}.base()"), n, args),
            ("Campo", _, _) => return self.escreve(c, n, args),
            ("Clique", "x" | "y", []) => v(format!("{c}.{n}"), F64),
            ("Narracao", "add", [E::Campo(tipo, k), a]) if self.nome_tipo(tipo).is_some_and(|t| self.p.fqn_lib(self.i, &t) == "net.minecraft.client.gui.narration.NarratedElementType") => {
                let k = ["TITLE", "POSITION", "HINT", "USAGE"].iter().position(|x| x == k).ok_or_else(|| format!("não achei {k}"))?;
                let a = self.expr(a, None)?;
                let a = self.cheio(a);
                let a = match a.t {
                    Str => self.dono(a),
                    L("Componente", _) => format!("{}.puro()", a.c),
                    _ => return Err("narra algo que não é texto".into()),
                };
                v(format!("{{ let dito = {a}; {c}.poe({k}, dito) }}"), Nada)
            }
            ("Clique", "button", []) if self.p.atual => v(format!("{c}.numero()"), I32),
            ("Clique", "modifiers", []) if self.p.atual => v(format!("{c}.teclas()"), I32),
            ("Clique", "button" | "modifiers", []) => v(format!("{c}.{}", if n == "button" { "botao" } else { "modos" }), I32),
            ("Gui", "toastManager", []) | ("Jogo", "getToastManager", []) => v("()", l("Avisos")),
            ("Jogo", "stop", []) => v("Jogo.fecha()", Nada),
            ("Jogo", "getTextureManager", []) => v("()", l("Texturas")),
            ("Texturas", "register", [a, b]) => v(format!("textura({}, {})", self.como(a, &l("Id"))?, self.como(b, &l("Textura"))?), Nada),
            ("Texturas", "registerProvider", [a, b]) => v(format!("textura({}, {})", self.como(a, &l("Id"))?, self.como(b, &l("Textura"))?), Nada),
            ("Pincel", "guiWidth", []) => v("tamanho_da_janela().0", I32),
            ("Pincel", "guiHeight", []) => v("tamanho_da_janela().1", I32),
            ("Pincel", "mouseX", []) => v(format!("{c}.quadro().1"), I32),
            ("Pincel", "mouseY", []) => v(format!("{c}.quadro().2"), I32),
            ("Pincel", "partialTicks", []) => v(format!("{c}.quadro().3"), F32),
            ("Pincel", "pose", []) => V { lugar: true, ..v(c.clone(), l("Pose")) },
            ("Pose", "pushMatrix", []) => v(format!("{c}.guarda_pose()"), Nada),
            ("Pose", "popMatrix", []) => v(self.falha(format!("{c}.volta_pose()")), Nada),
            ("Pose", "translate" | "scale", [a, b]) => {
                let (a, b) = (self.como(a, &F32)?, self.como(b, &F32)?);
                v(format!("{c}.{}({a}, {b})", if n == "scale" { "aumenta" } else { "anda" }), Nada)
            }
            ("Pincel", "blit", [id, x0, y0, x1, y1, u0, u1, v0, v1]) => {
                let id = self.como(id, &l("Id"))?;
                let p = [x0, y0, x1, y1].into_iter().map(|e| self.como(e, &I32)).collect::<R<Vec<_>>>()?.join(", ");
                let u = [u0, v0, u1, v1].into_iter().map(|e| self.como(e, &F32)).collect::<R<Vec<_>>>()?.join(", ");
                v(format!("{c}.imagem({id}, [{p}], [{u}])"), Nada)
            }
            ("Componente", "withColor", [a]) => v(format!("Componente::Cor({}, Rc::new({}))", self.como(a, &I32)?, self.dono(x.clone())), l("Componente")),
            // na tela de pausa do Horizon, o menu sempre aparece
            ("Tela", "showsPauseMenu", []) => v(format!("{c}.nativa().is_some()"), Bool),
            ("Tela", "getTitle", []) => v(format!("{c}.base().title.clone()"), l("Componente")),
            ("Gui", "setScreen", [a]) => {
                let a = self.como(a, &l("Tela").com_opt())?;
                v(self.falha(format!("Gui.abre({a})")), Nada)
            }
            ("Gui", "screen", []) => v("Gui.tela()", l("Tela").com_opt()),
            ("Gui", "overlay", []) => v("Gui.cobertura()", l("Cobertura").com_opt()),
            // o Horizon desenha as legendas sozinho
            ("Hud", "extractDeferredSubtitles", []) => v("()", Nada),
            ("Fonte", "width", [a]) => v(format!("Fonte.largura({})", self.escrito(a)?), I32),
            ("Fonte", "split", [a, b]) => v(format!("Fonte.quebra(&{}, {})", self.como(a, &l("Componente"))?, self.como(b, &I32)?), L("Lista", vec![l("Frase")])),
            ("Fonte", "plainSubstrByWidth", [a, b]) => v(format!("Fonte.cabe({}, {})", self.txt(a)?, self.como(b, &I32)?), Str),
            ("Pincel", "fill" | "outline", [_, _, _, _, _]) => v(format!("{c}.{}({})", if n == "fill" { "caixa" } else { "borda" }, self.inteiros(args)?), Nada),
            ("Pincel", "text", [_, a, r @ ..]) if r.len() == 3 || r.len() == 4 => {
                let (a, p) = (self.escrito(a)?, self.inteiros(&r[..3])?);
                let s = if let [_, _, _, s] = r { self.cond(s)? } else { "true".into() };
                v(format!("{c}.texto({a}, {p}, {s})"), Nada)
            }
            ("Pincel", "centeredText", [_, a, r @ ..]) if r.len() == 3 => v(format!("{c}.texto_no_meio({}, {})", self.escrito(a)?, self.inteiros(r)?), Nada),
            ("Pincel", "enableScissor", [_, _, _, _]) => v(format!("{c}.corta({})", self.inteiros(args)?), Nada),
            ("Pincel", "disableScissor", []) => v(self.falha(format!("{c}.solta()")), Nada),
            // o Java muda o próprio texto: só dá no mesmo quando ninguém mais o tem
            ("Componente", "append", [a]) if !x.lugar && x.vaga.is_none() => {
                let y = self.expr(a, None)?;
                let y = self.cheio(y);
                let y = if y.t == Str { format!("Componente::letra(&{})", y.c) } else { self.conv(y, &l("Componente"), None)? };
                v(format!("Componente::Junto(Rc::new([{}, {y}]))", self.dono(x.clone())), l("Componente"))
            }
            ("Componente", "withStyle", [E::Campo(e, n)]) if !x.lugar && x.vaga.is_none() && self.nome_tipo(e).is_some_and(|t| self.p.fqn_lib(self.i, &t) == "net.minecraft.ChatFormatting") => {
                let cores = [("BLACK", 0), ("DARK_BLUE", 0xAA), ("DARK_GREEN", 0xAA00), ("DARK_AQUA", 0xAAAA), ("DARK_RED", 0xAA0000), ("DARK_PURPLE", 0xAA00AA), ("GOLD", 0xFFAA00), ("GRAY", 0xAAAAAA), ("DARK_GRAY", 0x555555), ("BLUE", 0x5555FF), ("GREEN", 0x55FF55), ("AQUA", 0x55FFFF), ("RED", 0xFF5555), ("LIGHT_PURPLE", 0xFF55FF), ("YELLOW", 0xFFFF55), ("WHITE", 0xFFFFFF)];
                let c = cores.iter().find(|x| x.0 == n).ok_or_else(|| format!("usa o estilo {n} num texto"))?.1;
                v(format!("Componente::Cor({c}, Rc::new({}))", self.dono(x.clone())), l("Componente"))
            }
            ("Componente", "getString", []) => v(format!("{c}.puro()"), Str),
            ("Id", "getNamespace", []) => v(format!("{c}.0.clone()"), Str),
            ("Id", "getPath", []) => v(format!("{c}.1.clone()"), Str),
            ("Id", "toString", []) => v(format!("{{ let id = &{c}; format!(\"{{}}:{{}}\", id.0, id.1) }}"), Str),
            ("Atalho", "consumeClick", []) => v(format!("{c}.clicou()"), Bool),
            ("EvTela", "getScreen", []) => V { lugar: true, ..v(format!("{c}.0"), l("Tela")) },
            ("EvTela", "addListener", [a]) => v(format!("{c}.0.base().poe({})", self.como(a, &l("Peca"))?), Nada),
            // a categoria vai junto com cada tecla
            ("EvTeclas", "registerCategory", [_]) => v("()", Nada),
            ("EvTeclas", "register", [a]) => v(format!("{c}.registra({})", self.como(a, &l("Atalho"))?), Nada),
            ("Fila", "execute", [a]) => v(format!("em_segundo_plano({})", self.como(a, &Func(vec![], Box::new(Nada), "run"))?), Nada),
            ("Eventos", "addListener", [f]) => {
                // o Java descobre o evento pelo tipo do parâmetro
                let f_ = |e| Func(vec![L(e, vec![])], Box::new(Nada), "accept");
                let (f, dito) = match f {
                    E::Cast(t, f) if matches!(**f, E::Lambda(..)) && t.args.len() == 1 => (&**f, Some(self.p.tipo(self.i, &t.args[0])?)),
                    _ => (f, None),
                };
                let mut erro = None;
                for (e, m) in EVENTOS_DE_CAMADAS {
                    let Some(k) = self.p.cs.iter().position(|x| x.fqn == format!("{EV_CAMADAS}${e}")) else { continue };
                    if dito.as_ref().is_some_and(|t| *t != Cls(k)) {
                        continue;
                    }
                    if let Ok(x) = self.funcao_crua(f, &Func(vec![Cls(k)], Box::new(Nada), "accept")) {
                        self.usa.insert(k);
                        return Ok(v(format!("crate::desenhos::{m}({})", x.c), Nada));
                    }
                }
                let certo = match f {
                    E::Ref(a, m) if **a == E::Este => self.p.cs[self.i].c.metodos.iter().find(|x| x.nome == *m && x.params.len() == 1).map(|x| x.params[0].0.clone()).map(|t| self.p.tipo(self.i, &t)).transpose()?,
                    _ => dito,
                };
                for (e, m) in [("EvTela", "em_tela"), ("EvTique", "em_tique"), ("EvTeclas", "em_teclas"), ("EvEntrou", "em_entrou"), ("EvAba", "em_aba")] {
                    if certo.as_ref().is_some_and(|t| *t != l(e)) {
                        continue;
                    }
                    match self.funcao_crua(f, &f_(e)) {
                        Ok(x) => {
                            if itens::DO_MUNDO.contains(&e) {
                                self.p.usa_mundo();
                            }
                            return Ok(v(format!("{c}.{m}({})", x.c), Nada));
                        }
                        Err(x) => erro = erro.or(Some(x)),
                    }
                }
                return Err(format!("não sei a qual evento isto responde: {}", erro.unwrap_or_else(|| "o tradutor não conhece o evento".into())));
            }
            _ => return Err(format!("usa {n} de {t}, do Minecraft")),
        })
    }

    /// Itens de uma lista, conjunto ou coleção: o `Vec` e o tipo de cada um.
    fn itens(&mut self, e: &E) -> R<(String, Ty)> {
        self.itens_de(e, None)
    }
    fn itens_de(&mut self, e: &E, esp: Option<&Ty>) -> R<(String, Ty)> {
        self.so_le = true;
        let x = self.expr(e, esp)?;
        let x = self.cheio(x);
        let x = match x.t {
            Cls(i) if self.p.cs[i].modelo && self.p.cs[i].fqn == "com.google.gson.JsonArray" => self.do_mod(i, Some(x), "asList", &[])?,
            _ => x,
        };
        match &x.t {
            L(_, a) if matches!(a.first(), Some(L("Real", _))) && matches!(x.t, L("Conjunto" | "Colecao", _)) => {
                let L(_, a) = &a[0] else { unreachable!() };
                Ok((format!("{}.itens().into_iter().map(|x| x.0).collect::<Vec<_>>()", x.c), a[0].clone()))
            }
            L("Lista" | "Conjunto" | "Colecao" | "Fila_", a) => Ok((format!("{}.itens()", x.c), a[0].clone())),
            Vet(a) => Ok((format!("{}.do_vetor()", x.c), (**a).clone())),
            t => Err(format!("esperava uma coleção, veio {}", self.p.nome(t))),
        }
    }
    /// Os pares de um mapa: o `Vec`, o tipo da chave e o do valor.
    fn pares_de(&mut self, e: &E, esp: Option<&Ty>) -> R<(String, Ty, Ty)> {
        let x = self.expr(e, esp)?;
        let x = self.cheio(x);
        match &x.t {
            L("Mapa", a) => Ok((format!("{}.pares()", x.c), a[0].clone(), a[1].clone())),
            t => Err(format!("esperava um mapa, veio {}", self.p.nome(t))),
        }
    }
    /// Qual construtor de `Mapa` dá a ordem da classe `f` do Java.
    fn ordem_do_mapa(&self, f: &str, k: &Ty) -> R<&'static str> {
        Ok(match f.rsplit('.').next() {
            Some("TreeMap" | "EnumMap") if matches!(k, Str | Bool | F32 | F64) || k.num() || matches!(k, L("Real", _)) || (matches!(k, Cls(_)) && self.eh_enum(k)) => "ordenado",
            Some("TreeMap" | "EnumMap") => return Err(format!("mapa em ordem com chaves {}", self.p.nome(k))),
            _ => "novo",
        })
    }
    fn opcoes(&self, args: Args) -> R<Vec<String>> {
        args.iter().map(|a| match a {
            E::Campo(_, n) | E::Nome(n) => Ok(n.clone()),
            _ => Err("opção de arquivo que não é fixa".into()),
        }).collect()
    }
    fn caminho(&mut self, e: &E) -> R<String> {
        let t = L("Caminho", vec![]);
        let x = self.expr(e, Some(&t))?;
        let x = self.cheio(x);
        if x.t != t {
            return Err(format!("esperava um caminho, veio {}", self.p.nome(&x.t)));
        }
        Ok(self.refe(x))
    }
    fn utf8(&self, args: Args) -> R<()> {
        match args {
            [] => Ok(()),
            [E::Campo(_, n)] if n == "UTF_8" => Ok(()),
            _ => Err("texto em outra codificação que não UTF-8".into()),
        }
    }

    /// `String.format`, com os formatos que dão o mesmo texto em qualquer computador.
    fn formata(&mut self, lingua: &[E], f: &str, args: &[E]) -> R<V> {
        let fixa = matches!(lingua, [E::Campo(_, l)] if ["ROOT", "US", "ENGLISH"].contains(&l.as_str()));
        if !lingua.is_empty() && !fixa {
            return Err("String.format em outra língua".into());
        }
        let (mut o, mut a, mut i, mut resto) = (String::new(), vec![], args.iter(), f);
        while let Some((x, y)) = resto.split_once('%') {
            o += &x.replace('{', "{{").replace('}', "}}");
            if let Some(y) = y.strip_prefix('%') {
                o.push('%');
                resto = y;
                continue;
            }
            let k = y.find(|c: char| c.is_ascii_alphabetic()).ok_or("String.format incompleto")?;
            let nao = || format!("String.format com %{}", &y[..=k]);
            let x = self.expr(i.next().ok_or("String.format com valores de menos")?, None)?;
            let (largura, casas) = y[..k].split_once('.').map_or((&y[..k], None), |(a, b)| (a, Some(b)));
            let casas = match casas {
                None => 6,
                Some(c) if &y[k..=k] == "f" => c.parse::<u16>().ok().filter(|_| c.bytes().all(|c| c.is_ascii_digit())).ok_or_else(nao)?,
                Some(_) => return Err(nao()),
            };
            // o texto de um objeto que muda só é lido depois de todos os argumentos
            if !matches!(x.t.sem_opt(), Str | Bool | Nulo) && !x.t.sem_opt().num() && i.as_slice().iter().any(|e| !pura(e)) {
                return Err("String.format com um objeto que pode mudar antes de virar texto".into());
            }
            let (esquerda, l) = largura.strip_prefix('-').map_or((false, largura), |l| (true, l));
            let (zero, l) = l.strip_prefix('0').map_or((false, l), |l| (true, l));
            let largura = if l.is_empty() { 0 } else { l.parse::<i32>().ok().filter(|_| l.bytes().all(|c| c.is_ascii_digit())).ok_or_else(nao)? };
            let numero = matches!(x.t, I8 | I16 | I32 | I64);
            if (esquerda || zero) && largura == 0 || zero && (esquerda || matches!(&y[k..=k], "s" | "b" | "c")) {
                return Err(nao());
            }
            let p: (String, Vec<String>) = match (&y[k..=k], &x.t) {
                ("s", _) => self.parte(x)?,
                ("d", _) if numero => ("{}".into(), vec![x.c]),
                ("c", U16) => ("{}".into(), vec![format!("{}.texto()", x.c)]),
                ("b", Bool) => ("{}".into(), vec![x.c]),
                ("x", I32 | I64) => ("{:x}".into(), vec![format!("({} as {})", self.conv(x.clone(), &x.t, None)?, if x.t == I32 { "i32 as u32" } else { "i64 as u64" })]),
                ("f", F32 | F64) if fixa => ("{}".into(), vec![format!("decimal({} as f64, {casas})", x.c)]),
                _ => return Err(nao()),
            };
            if largura == 0 {
                o += &p.0;
                a.extend(p.1);
            } else {
                let t = self.fecha(V { fmt: Some(p), ..v("", Str) }).c;
                o += "{}";
                a.push(format!("completa({t}, {largura}, {esquerda}, {zero})"));
            }
            resto = &y[k + 1..];
        }
        o += &resto.replace('{', "{{").replace('}', "}}");
        // o que sobra não aparece no texto, mas o Java calcula
        let mut sobra = String::new();
        for e in i.filter(|e| !pura(e)) {
            let x = self.expr(e, None)?;
            sobra += &format!("let _ = {}; ", self.refe(x));
        }
        if !sobra.is_empty() {
            let x = self.fecha(V { fmt: Some((o, a)), ..v("", Str) });
            return Ok(v(format!("{{ let pronto = {}; {sobra}pronto }}", x.c), Str));
        }
        Ok(V { fmt: Some((o, a)), ..v("", Str) })
    }

    /// Métodos estáticos da biblioteca do Java.
    fn fixa(&mut self, t: &str, n: &str, args: Args, esp: Option<&Ty>) -> R<V> {
        let cam = L("Caminho", vec![]);
        let item = |k: usize| match esp.map(Ty::sem_opt) {
            Some(L(_, a)) => a.get(k).cloned(),
            _ => None,
        };
        let f = if t.starts_with("java.") { t.to_string() } else { self.p.fqn_lib(self.i, t) };
        if f.starts_with("net.minecraft.") {
            self.p.jogo.set(true);
        }
        if let Some(x) = self.fixa_do_mundo(&f, n, args) {
            return x;
        }
        Ok(match (f.strip_prefix("java.").unwrap_or(&f), n, args) {
            ("nio.file.Files", "exists", [p]) => v(format!("arquivos::existe({})", self.caminho(p)?), Bool),
            ("nio.file.Files", "isRegularFile", [p]) => v(format!("arquivos::eh_arquivo({})", self.caminho(p)?), Bool),
            ("nio.file.Files", "isDirectory", [p]) => v(format!("arquivos::eh_pasta({})", self.caminho(p)?), Bool),
            ("nio.file.Files", _, [p, r @ ..]) => {
                let c = self.caminho(p)?;
                let (c, t) = match (n, r) {
                    ("size", []) => (format!("arquivos::tamanho({c})"), I64),
                    ("getLastModifiedTime", []) => (format!("arquivos::mudou({c})"), L("Tempo", vec![])),
                    ("createDirectories", []) => (format!("arquivos::cria_pastas({c})"), cam),
                    ("delete", []) => (format!("arquivos::apaga({c})"), Nada),
                    ("deleteIfExists", []) => (format!("arquivos::apaga_se_existe({c})"), Bool),
                    ("readAllLines", r) => {
                        self.utf8(r)?;
                        (format!("arquivos::le_linhas({c})"), L("Lista", vec![Str]))
                    }
                    ("readString", [E::Campo(_, k)]) if k == "ISO_8859_1" => (format!("arquivos::le_bytes({c}).map(latin1)"), Str),
                    ("readString", r) => {
                        self.utf8(r)?;
                        (format!("arquivos::le_texto({c})"), Str)
                    }
                    ("readAllBytes", []) => (format!("arquivos::le_bytes({c}).map(i8s)"), Vet(Box::new(I8))),
                    ("newInputStream", []) => (format!("arquivos::entrada({c})"), L("Entrada", vec![])),
                    ("list", []) => (format!("arquivos::lista({c})"), L("Fluxo", vec![cam])),
                    ("writeString", [s, r @ ..]) => {
                        self.utf8(r)?;
                        (format!("arquivos::escreve({c}, {}.as_bytes())", self.txt(s)?.trim_start_matches('&')), cam)
                    }
                    ("write", [b]) => {
                        let b = self.como(b, &Vet(Box::new(I8)))?;
                        (format!("arquivos::escreve({c}, &u8s(&{b}))"), cam)
                    }
                    ("move" | "copy", [d, o @ ..]) => {
                        let (d, o) = (self.caminho(d)?, self.opcoes(o)?);
                        let tem = |x: &str| o.iter().any(|y| y == x);
                        if let Some(x) = o.iter().find(|x| !["ATOMIC_MOVE", "REPLACE_EXISTING"].contains(&x.as_str())) {
                            return Err(format!("opção {x} do Files.{n}"));
                        }
                        (if n == "move" { format!("arquivos::move_para({c}, {d}, {}, {})", tem("ATOMIC_MOVE"), tem("REPLACE_EXISTING")) } else { format!("arquivos::copia({c}, {d}, {})", tem("REPLACE_EXISTING")) }, cam)
                    }
                    _ => return Err(format!("usa Files.{n}")),
                };
                v(self.falha(c), t)
            }
            ("nio.channels.FileChannel", "open", [p, o @ ..]) => {
                let (c, o) = (self.caminho(p)?, self.opcoes(o)?);
                let tem = |x: &str| o.iter().any(|y| y == x);
                if let Some(x) = o.iter().find(|x| !["CREATE", "WRITE", "READ", "TRUNCATE_EXISTING"].contains(&x.as_str())) {
                    return Err(format!("opção {x} do FileChannel.open"));
                }
                if tem("READ") && tem("WRITE") {
                    return Err("canal de leitura e escrita juntas".into());
                }
                v(self.falha(format!("arquivos::abre({c}, {}, {}, {})", tem("CREATE"), tem("WRITE"), tem("TRUNCATE_EXISTING"))), L("Canal", vec![]))
            }
            ("nio.file.Path", "of", [p, resto @ ..]) | ("nio.file.Paths", "get", [p, resto @ ..]) => {
                let p = self.txt(p)?;
                let mut c = self.falha(format!("Caminho::de({p})"));
                for r in resto {
                    let r = self.txt(r)?;
                    c = self.falha(format!("{c}.junta({r})"));
                }
                v(c, cam)
            }
            ("util.List" | "util.Set", "copyOf", [c]) => {
                let (c, x) = self.itens(c)?;
                if f.ends_with("List") { v(format!("Lista::fixa({c})"), L("Lista", vec![x])) } else { v(format!("Conjunto::fixo({c})"), L("Conjunto", vec![x])) }
            }
            ("util.List" | "util.Set", "of", _) => {
                let x = match (item(0), args.first()) {
                    (_, Some(a)) => {
                        let t = match item(0) {
                            Some(t @ (L("Peca" | "Tela" | "Objeto", _) | Dyn(_) | Fun(_) | Func(..))) => t,
                            _ => self.expr(a, item(0).as_ref())?.t,
                        };
                        if t == Nulo { return Err("null numa lista fixa".into()) } else { t.sem_opt().clone() }
                    }
                    (Some(t), None) => t,
                    _ => return Err(format!("{t}.of() sem dizer o tipo")),
                };
                self.mesma_caixa(args, &x)?;
                let mut c = vec![];
                for a in args {
                    c.push(self.como(a, &x)?);
                }
                let c = format!("vec![{}]", c.join(", "));
                let r = self.p.rs(&x);
                if f.ends_with("Set") && !fixos_diferentes(args.iter()) {
                    if !self.p.tem_texto(&x) {
                        return Err(format!("Set.of de {}", self.p.nome(&x)));
                    }
                    return Ok(v(self.falha(format!("Conjunto::<{r}>::unico({c}, |x| x.texto())")), L("Conjunto", vec![x])));
                }
                if f.ends_with("List") { v(format!("Lista::<{r}>::fixa({c})"), L("Lista", vec![x])) } else { v(format!("Conjunto::<{r}>::fixo({c})"), L("Conjunto", vec![x])) }
            }
            ("util.Map", "of", _) if args.len() % 2 == 0 => {
                let (a, b) = match (item(0), item(1), args) {
                    (Some(a), Some(b), _) => (a, b),
                    (_, _, [a, b, ..]) => (self.expr(a, None)?.t, self.expr(b, None)?.t),
                    _ => return Err("Map.of() sem dizer o tipo".into()),
                };
                self.mesma_caixa(args.iter().step_by(2), &a)?;
                self.mesma_caixa(args.iter().skip(1).step_by(2), &b)?;
                let mut c = vec![];
                for x in args.chunks(2) {
                    c.push(format!("({}, {})", self.como(&x[0], &a)?, self.como(&x[1], &b)?));
                }
                let (r, c) = (format!("Mapa::<{}, {}>", self.p.rs(&a), self.p.rs(&b)), c.join(", "));
                let x = if fixos_diferentes(args.iter().step_by(2)) {
                    format!("{r}::fixo(vec![{c}])")
                } else if self.p.tem_texto(&a) {
                    self.falha(format!("{r}::unico(vec![{c}], |x| x.texto())"))
                } else {
                    return Err(format!("Map.of com chaves {}", self.p.nome(&a)));
                };
                v(x, L("Mapa", vec![a, b]))
            }
            ("util.Optional", "empty", []) => {
                let t = item(0).ok_or("Optional.empty() sem dizer o tipo")?;
                v(format!("None::<{}>", self.p.rs(&t)), L("Option", vec![t]))
            }
            ("util.Optional", "of", [a]) => {
                let x = self.expr(a, item(0).as_ref())?;
                let x = self.cheio(x);
                let t = x.t.clone();
                v(format!("Some({})", self.dono(x)), L("Option", vec![t]))
            }
            ("util.Optional", "ofNullable", [a]) => {
                let x = self.expr(a, item(0).as_ref())?;
                let t = x.t.sem_opt().clone();
                v(self.conv(x, &t.clone().com_opt(), None)?, L("Option", vec![t]))
            }
            ("lang.String", "valueOf", [a]) => {
                let x = self.expr(a, None)?;
                let p = self.parte(x)?;
                V { fmt: Some(p), ..v("", Str) }
            }
            ("lang.String", "format", [r @ .., E::Txt(f), a]) if r.len() < 2 && matches!(a, E::NovoVetor(..)) => {
                let E::NovoVetor(_, _, Some(a)) = a else { return Err("String.format sem os valores".into()) };
                self.formata(r, f, a)?
            }
            ("lang.String", "format", [E::Txt(f), a @ ..]) => self.formata(&[], f, a)?,
            ("lang.String", "format", [r @ .., f, a]) if r.len() < 2 && self.expr(a, None).is_ok_and(|x| x.t.sem_opt() == &Vet(Box::new(L("Objeto", vec![])))) => {
                if !matches!(r, [E::Campo(_, l)] if ["ROOT", "US", "ENGLISH"].contains(&l.as_str())) {
                    return Err("String.format em outra língua".into());
                }
                let (f, a) = (self.txt(f)?, self.expr(a, None)?);
                let a = self.cheio(a);
                v(self.falha(format!("formata({f}, &{}.itens())", a.c)), Str)
            }
            ("lang.String", "format", [r, E::Txt(f), a @ ..]) => self.formata(std::slice::from_ref(r), f, a)?,
            ("util.Arrays", "stream", [a]) => {
                let (c, x) = self.itens(a)?;
                v(format!("Fluxo::de({c})"), L("Fluxo", vec![x]))
            }
            ("jrust.JsonLido", "le", [a]) => {
                self.p.pacotes.set(true);
                let a = self.txt(a)?;
                v(self.falha(format!("JsonLido::le({a})")), L("JsonLido", vec![]))
            }
            ("com.google.gson.internal.LazilyParsedNumber", "iguais", [a, b]) => {
                let t = L("Numero", vec![]);
                v(format!("{}.iguais(&{})", self.como(a, &t)?, self.como(b, &t)?), Bool)
            }
            ("util.Objects", "hash", a) if self.em_hash() => {
                let a = if let [E::NovoVetor(_, _, Some(a))] = a { a } else { a };
                let mut c = vec![];
                for a in a {
                    c.push(self.resumo(a)?);
                }
                v(format!("resumo(&[{}] as &[i32])", c.join(", ")), I32)
            }
            ("util.Objects", "hashCode", [a]) | ("lang.System", "identityHashCode", [a]) | ("lang.Integer" | "lang.Long" | "lang.Boolean" | "lang.Float" | "lang.Double" | "lang.Character", "hashCode", [a]) if self.em_hash() => v(self.resumo(a)?, I32),
            ("util.Arrays", "hashCode", [a]) if self.em_hash() => {
                let x = self.expr(a, None)?;
                let x = self.cheio(x);
                match &x.t {
                    Vet(t) if self.p.tem_hash(t) => v(format!("resumo(&{}.itens())", x.c), I32),
                    Vet(t) => return Err(format!("hashCode de {}", self.p.nome(t))),
                    _ => return Err("Arrays.hashCode".into()),
                }
            }
            ("util.Arrays", "equals", [a, b]) => {
                let (x, y) = (self.expr(a, None)?, self.expr(b, None)?);
                let (x, y) = (self.cheio(x), self.cheio(y));
                match &x.t {
                    Vet(t) if x.t == y.t && (t.copia() && !matches!(**t, F32 | F64) || matches!(**t, Str | Cls(_) | Dyn(_) | L("Objeto", _)) && self.p.tem_hash(t)) => v(format!("({}.itens() == {}.itens())", x.c, y.c), Bool),
                    _ => return Err("Arrays.equals com esses vetores".into()),
                }
            }
            ("lang.String", "join", [s, c]) => {
                let s = self.txt(s)?;
                let (c, x) = self.itens(c)?;
                if x != Str {
                    return Err("String.join de algo que não é texto".into());
                }
                v(format!("{c}.join({s})"), Str)
            }
            ("lang.String", "join", [s, r @ ..]) if r.len() > 1 => {
                let s = self.txt(s)?;
                let r = r.iter().map(|a| self.como(a, &Str)).collect::<R<Vec<_>>>()?;
                v(format!("[{}].join({s})", r.join(", ")), Str)
            }
            ("lang.Integer" | "lang.Long", "parseInt" | "parseLong", [a]) => {
                let (a, t) = (self.txt(a)?, if f.ends_with("Integer") { I32 } else { I64 });
                v(self.falha(format!("le_numero::<{}>({a})", self.p.rs(&t))), t)
            }
            ("lang.Boolean", "parseBoolean", [a]) => {
                let t = Str.com_opt();
                let x = self.expr(a, Some(&t))?;
                v(format!("{}.is_some_and(|x| x.eq_ignore_ascii_case(\"true\"))", self.conv(x, &t, None)?), Bool)
            }
            ("lang.Integer" | "lang.Long", "toHexString" | "toBinaryString" | "toOctalString", [a]) => {
                // sem sinal, como o Java escreve
                let (t, u) = if f.ends_with("Long") { (I64, "u64") } else { (I32, "u32") };
                v(format!("format!(\"{{:{}}}\", {} as {u})", match n { "toHexString" => "x", "toBinaryString" => "b", _ => "o" }, self.como(a, &t)?), Str)
            }
            ("lang.Integer" | "lang.Long", "toString", [a]) => {
                let a = self.como(a, if f.ends_with("Integer") { &I32 } else { &I64 })?;
                v(format!("{a}.texto()"), Str)
            }
            ("lang.Math", "clamp", [a, b, c]) => {
                let x = self.expr(a, None)?;
                let (tb, tc) = (self.expr(b, None)?.t, self.expr(c, None)?.t);
                let t = maior(&maior(&x.t, &tb), &tc);
                if matches!(t, F32 | F64) && x.t.num() && tb.num() && tc.num() {
                    let (x, b, c) = (self.conv(x, &F64, None)?, self.como(b, &t)?, self.como(c, &t)?);
                    let c = self.falha(format!("limita_real({x}, {b}, {c})"));
                    return Ok(v(if t == F32 { format!("({c} as f32)") } else { c }, t));
                }
                if !matches!(x.t, I8 | I16 | U16 | I32 | I64) {
                    return Err("Math.clamp de número real".into());
                }
                if tb == I64 || tc == I64 {
                    let (a, b, c) = (self.conv(x, &I64, None)?, self.como(b, &I64)?, self.como(c, &I64)?);
                    return Ok(v(self.falha(format!("limita_longo({a}, {b}, {c})")), I64));
                }
                let (a, b, c) = (self.conv(x, &I64, None)?, self.como(b, &I32)?, self.como(c, &I32)?);
                v(self.falha(format!("limita({a}, {b}, {c})")), I32)
            }
            ("lang.Math", "round", [a]) => {
                let x = self.expr(a, None)?;
                match x.t {
                    F32 => v(format!("(arredonda({} as f64).clamp(i32::MIN as i64, i32::MAX as i64) as i32)", x.c), I32),
                    F64 => v(format!("arredonda({})", x.c), I64),
                    _ => return Err("Math.round de número inteiro".into()),
                }
            }
            ("lang.System", "getProperty", [E::Txt(k)]) if k == "java.home" => v("java_home()", Str),
            ("com.mojang.logging.LogUtils", "getLogger", []) => v("()", L("Registro", vec![])),
            ("org.slf4j.LoggerFactory", "getLogger", [E::Txt(_) | E::ClasseDe(_)]) => v("()", L("Registro", vec![])),
            ("util.concurrent.CompletableFuture", "supplyAsync", [f, r @ ..]) if r.len() < 2 => {
                self.p.jogo.set(true);
                let t = self.anonima(f, &[], None, None)?.2;
                let f = self.funcao(f, &Func(vec![], Box::new(t.clone()), "get"))?;
                v(format!("Futuro::novo({})", f.c), L("Futuro", vec![t]))
            }
            ("net.minecraft.client.renderer.texture.TextureResources", "from2dImage", [E::Lambda(..) | E::Ref(..), a]) => v(self.como(a, &L("Imagem", vec![]))?, L("Recursos", vec![])),
            ("com.mojang.blaze3d.platform.NativeImage", "read", [a]) => {
                self.p.pacotes.set(true);
                let a = self.como(a, &Vet(Box::new(I8)))?;
                v(self.falha(format!("Imagem::le(&u8s(&{a}))")), L("Imagem", vec![]))
            }
            ("net.neoforged.fml.ModList", "get", []) | ("net.fabricmc.loader.api.FabricLoader", "getInstance", []) => v("()", L("Mods", vec![])),
            // os mods do Horizon não têm tela de configuração que outro mod possa abrir
            ("net.neoforged.neoforge.client.gui.IConfigScreenFactory", "getForMod", [a]) => {
                let a = self.como(a, &L("Carregado", vec![]))?;
                v(format!("{{ let _ = {a}; None::<Fabrica> }}"), L("Option", vec![L("Fabrica", vec![])]))
            }
            ("net.minecraft.client.gui.components.toasts.SystemToast", "add", [a, i, t, m]) => {
                let c = L("Componente", vec![]);
                let (_, _) = (self.como(a, &L("Avisos", vec![]))?, self.como(i, &L("IdAviso", vec![]))?);
                v(format!("aviso(&{}, &{})", self.como(t, &c)?, self.como(m, &c.com_opt())?), Nada)
            }
            ("net.minecraft.client.KeyMapping.Category", "register", [a]) => v(self.como(a, &L("Id", vec![]))?, L("Categoria", vec![])),
            ("net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper", "registerKeyMapping", [a]) => {
                let a = self.como(a, &L("Atalho", vec![]))?;
                v(self.falha(format!("registra_tecla({a})")), L("Atalho", vec![]))
            }
            ("net.minecraft.client.Minecraft", "getInstance", []) => v("Jogo", L("Jogo", vec![])),
            ("net.minecraft.client.gui.components.Tooltip", "create", [a]) => v(self.como(a, &L("Componente", vec![]))?, L("Dica", vec![])),
            ("net.minecraft.resources.Identifier", "fromNamespaceAndPath", [a, b]) => {
                let t = L("Id", vec![]);
                v(format!("Id({}, {})", self.como(a, &Str)?, self.como(b, &Str)?), t)
            }
            ("net.minecraft.util.Util", "ioPool" | "backgroundExecutor", []) => v("()", L("Fila", vec![])),
            ("net.minecraft.util.Util", "getMillis", []) => v("milis()", I64),
            ("net.minecraft.network.chat.CommonComponents", "joinForNarration", [a]) => {
                let (c, x) = self.itens(a)?;
                if x != L("Componente", vec![]) {
                    return Err("joinForNarration de outra coisa".into());
                }
                v(format!("Componente::para_narrar({c})"), x)
            }
            ("net.minecraft.network.chat.Component", "empty", []) => v("Componente::letra(\"\")", L("Componente", vec![])),
            ("net.minecraft.network.chat.Component", "literal", [a]) => v(format!("Componente::letra({})", self.txt(a)?), L("Componente", vec![])),
            ("net.minecraft.network.chat.Component", "translatable", [k, r @ ..]) => {
                let r = match r {
                    [E::NovoVetor(_, _, Some(x))] => x,
                    _ => r,
                };
                let k = self.txt(k)?;
                let mut c = vec![];
                for a in r {
                    let x = self.expr(a, None)?;
                    let x = self.cheio(x);
                    c.push(if x.t == L("Componente", vec![]) { self.dono(x) } else { format!("Componente::letra(&{})", self.texto(x)?) });
                }
                v(format!("Componente::chave({k}, vec![{}])", c.join(", ")), L("Componente", vec![]))
            }
            ("lang.Math", "max" | "min", [a, b]) => {
                let (a, b) = (self.expr(a, None)?, self.expr(b, None)?);
                let (a, b) = (self.cheio(a), self.cheio(b));
                let t = maior(&a.t, &b.t);
                if !a.t.num() || !b.t.num() {
                    return Err(format!("Math.{n} de outra coisa"));
                }
                let r = self.p.rs(&t);
                if matches!(t, F32 | F64) {
                    let (a, b) = (self.conv(a, &F64, None)?, self.conv(b, &F64, None)?);
                    let c = format!("{}({a}, {b})", if n == "max" { "maior" } else { "menor" });
                    return Ok(v(if t == F32 { format!("({c} as f32)") } else { c }, t));
                }
                v(format!("({} as {r}).{n}({})", self.conv(a, &t, None)?, self.conv(b, &t, None)?), t)
            }
            ("lang.Math" | "lang.StrictMath", "abs" | "signum", [a]) => {
                let x = self.expr(a, None)?;
                let x = self.cheio(x);
                let t = if matches!(x.t, I8 | I16 | U16) { I32 } else { x.t.clone() };
                let r = self.p.rs(&t);
                let c = self.conv(x, &t, None)?;
                match (&t, n) {
                    (F32 | F64, "abs") => v(format!("{r}::abs({c})"), t),
                    (F32 | F64, _) => v(if t == F32 { format!("(sinal({c} as f64) as f32)") } else { format!("sinal({c})") }, t),
                    (I32 | I64, "abs") => v(format!("({c} as {r}).wrapping_abs()"), t),
                    _ => return Err(format!("Math.{n} com esse tipo")),
                }
            }
            ("lang.Math" | "lang.StrictMath", "sqrt" | "cbrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "sinh" | "cosh" | "tanh" | "exp" | "expm1" | "log" | "log10" | "log1p" | "floor" | "ceil" | "rint", [a]) => {
                let a = self.como(a, &F64)?;
                let m = match n {
                    "expm1" => "exp_m1",
                    "log" => "ln",
                    "log1p" => "ln_1p",
                    "rint" => "round_ties_even",
                    _ => n,
                };
                v(format!("f64::{m}({a})"), F64)
            }
            ("lang.Math" | "lang.StrictMath", "pow" | "atan2" | "hypot", [a, b]) => {
                let (a, b) = (self.como(a, &F64)?, self.como(b, &F64)?);
                // no Java, 1 elevado a NaN dá NaN
                v(if n == "pow" { format!("eleva({a}, {b})") } else { format!("f64::{n}({a}, {b})") }, F64)
            }
            ("lang.Math", "toRadians" | "toDegrees", [a]) => {
                let a = self.como(a, &F64)?;
                v(format!("({a} * {})", if n == "toRadians" { "0.017453292519943295" } else { "57.29577951308232" }), F64)
            }
            ("lang.Math", "floorMod" | "floorDiv", [a, b]) => {
                let (x, y) = (self.expr(a, None)?, self.expr(b, None)?);
                let (x, y) = (self.cheio(x), self.cheio(y));
                let cabe = |t: &Ty| matches!(t, I8 | I16 | U16 | I32 | I64);
                if !cabe(&x.t) || !cabe(&y.t) {
                    return Err(format!("Math.{n} de número real"));
                }
                let t = if n == "floorMod" && y.t != I64 { I32 } else { maior(&x.t, &y.t) };
                let (x, y) = (self.conv(x, &I64, None)?, self.conv(y, &I64, None)?);
                let c = self.falha(format!("{}({x}, {y})", if n == "floorMod" { "resto_piso" } else { "divide_piso" }));
                v(if t == I32 { format!("({c} as i32)") } else { c }, t)
            }
            ("lang.Float", "floatToIntBits" | "floatToRawIntBits", [a]) | ("lang.Double", "doubleToLongBits" | "doubleToRawLongBits", [a]) => {
                let (t, u, r) = if f.ends_with("Float") { (F32, "i32", I32) } else { (F64, "i64", I64) };
                let a = self.como(a, &t)?;
                // o Java junta todos os NaN em um só, menos nos métodos "Raw"
                v(if n.contains("Raw") { format!("({}::to_bits({a}) as {u})", self.p.rs(&t)) } else { format!("((|x: {0}| if x.is_nan() {{ {0}::NAN }} else {{ x }})({a}).to_bits() as {u})", self.p.rs(&t)) }, r)
            }
            ("lang.Float", "intBitsToFloat", [a]) => v(format!("f32::from_bits({} as u32)", self.como(a, &I32)?), F32),
            ("lang.Double", "longBitsToDouble", [a]) => v(format!("f64::from_bits({} as u64)", self.como(a, &I64)?), F64),
            ("lang.Float" | "lang.Double", "isNaN" | "isInfinite" | "isFinite", [a]) => {
                let t = if f.ends_with("Float") { F32 } else { F64 };
                let a = self.como(a, &t)?;
                v(format!("{}::{}({a})", self.p.rs(&t), match n { "isNaN" => "is_nan", "isFinite" => "is_finite", _ => "is_infinite" }), Bool)
            }
            ("lang.Float" | "lang.Double", "parseFloat" | "parseDouble", [a]) => {
                let (a, t) = (self.txt(a)?, if f.ends_with("Float") { F32 } else { F64 });
                v(self.falha(format!("le_real::<{}>({a})", self.p.rs(&t))), t)
            }
            ("lang.Float" | "lang.Double" | "lang.Integer" | "lang.Long" | "lang.Boolean", "compare", [a, b]) => {
                let t = self.p.tipo(self.i, &TipoJ { nome: f.clone(), args: vec![], dims: 0 })?;
                let (a, b) = (self.como(a, &t)?, self.como(b, &t)?);
                v(format!("(<{} as Ordenavel>::ordem(&{a}, &{b}) as i32)", self.p.rs(&t)), I32)
            }
            ("lang.Integer" | "lang.Long" | "lang.Float" | "lang.Double", "sum" | "max" | "min", [a, b]) => {
                let t = self.p.tipo(self.i, &TipoJ { nome: f.clone(), args: vec![], dims: 0 })?;
                let volta = |e: &E| E::Cast(TipoJ { nome: f.clone(), args: vec![], dims: 0 }, Box::new(e.clone()));
                if n == "sum" {
                    let (a, b) = (self.como(a, &t)?, self.como(b, &t)?);
                    return Ok(v(if matches!(t, F32 | F64) { format!("({a} + {b})") } else { format!("({a} as {}).wrapping_add({b})", self.p.rs(&t)) }, t));
                }
                return self.fixa("java.lang.Math", n, &[volta(a), volta(b)], esp);
            }
            ("lang.Character", "isDigit" | "isWhitespace", [a]) => {
                let a = self.como(a, &I32)?;
                v(format!("{}({a})", if n == "isDigit" { "eh_algarismo" } else { "eh_espaco" }), Bool)
            }
            ("lang.ThreadLocal", "withInitial", [g]) => {
                let t = match item(0) {
                    Some(t) => t,
                    None => self.anonima(g, &[], None, None)?.2,
                };
                let g = self.como(g, &Func(vec![], Box::new(t.clone()), "get"))?;
                v(format!("{{ let f = {g}; DaLinha::novo(move || f()) }}"), L("DaLinha", vec![t]))
            }
            ("util.Collections", "emptyList" | "emptySet", []) => return self.fixa(if n == "emptyList" { "java.util.List" } else { "java.util.Set" }, "of", &[], esp),
            ("util.Collections", "emptyMap", []) => return self.fixa("java.util.Map", "of", &[], esp),
            ("util.Collections", "unmodifiableList" | "unmodifiableSet" | "unmodifiableMap", [a]) => {
                let x = self.expr(a, esp)?;
                let x = self.cheio(x);
                if x.t.copia() || !matches!((&x.t, n), (L("Lista", _), "unmodifiableList") | (L("Conjunto", _), "unmodifiableSet") | (L("Mapa", _), "unmodifiableMap")) {
                    return Err(format!("Collections.{n} de {}", self.p.nome(&x.t)));
                }
                v(format!("{}.so_leitura()", x.c), x.t)
            }
            ("util.Collections", "reverse", [a]) => {
                let x = self.expr(a, None)?;
                let x = self.cheio(x);
                if !matches!(x.t, L("Lista", _)) {
                    return Err("Collections.reverse de outra coisa".into());
                }
                v(self.falha(format!("{}.vira()", x.c)), Nada)
            }
            ("util.Collections", "sort", [a, r @ ..]) if r.len() < 2 => return self.chamada(Some(a), "sort", &[r.first().cloned().unwrap_or(E::Nulo)], None),
            ("util.Arrays", "fill", [a, b]) => {
                let x = self.expr(a, None)?;
                let x = self.cheio(x);
                let Vet(t) = x.t.clone() else { return Err("Arrays.fill de outra coisa".into()) };
                v(format!("{}.enche({})", x.c, self.como(b, &t)?), Nada)
            }
            ("util.Map", "copyOf", [a]) => {
                let (c, k, w) = self.pares_de(a, esp)?;
                v(format!("Mapa::fixo({c})"), L("Mapa", vec![k, w]))
            }
            ("util.Objects", "equals", [a, b]) => {
                let (x, y) = (self.expr(a, None)?, self.expr(b, None)?);
                let t = if x.t == Nulo { y.t.sem_opt().clone() } else { x.t.sem_opt().clone() };
                if !self.p.tem_hash(&t) || t == L("Frase", vec![]) || (y.t != Nulo && y.t.sem_opt() != &t) {
                    return Err(format!("Objects.equals entre {} e {}", self.p.nome(&x.t), self.p.nome(&y.t)));
                }
                let t = t.com_opt();
                v(format!("({} == {})", self.conv(x, &t, None)?, self.conv(y, &t, None)?), Bool)
            }
            ("util.Objects", "requireNonNullElse", [a, b]) => {
                let x = self.expr(a, esp)?;
                let Opt(t) = x.t.clone() else {
                    // se nunca é null, o segundo valor só é calculado
                    if !pura(b) {
                        return Err("Objects.requireNonNullElse com um valor calculado".into());
                    }
                    return Ok(x);
                };
                let b = self.como(b, &t)?;
                v(format!("ou({}, {b})", self.dono(x)), *t)
            }
            ("util.Objects", "nonNull" | "isNull", [a]) => return self.bin(if n == "nonNull" { "!=" } else { "==" }, a, &E::Nulo),
            ("util.Objects", "requireNonNull", [a, m]) => {
                let x = self.expr(a, esp)?;
                match x.t.clone() {
                    Opt(t) => {
                        let m = self.expr(m, Some(&Str))?;
                        if m.t.sem_opt() != &Str {
                            return Err("Objects.requireNonNull com uma função".into());
                        }
                        let m = self.conv(m, &Str.com_opt(), None)?;
                        let c = self.dono(x);
                        v(self.falha(format!("{{ let aviso = {m}; {c}.ok_or_else(|| Ex::nova(\"java.lang.NullPointerException\", aviso)) }}")), *t)
                    }
                    _ => x,
                }
            }
            ("util.Objects", "requireNonNull", [a]) => {
                let x = self.expr(a, esp)?;
                self.cheio(x)
            }
            ("nio.ByteBuffer", "wrap", [a]) => v(format!("Bytes::de(&{})", self.como(a, &Vet(Box::new(I8)))?), L("Bytes", vec![])),
            ("security.MessageDigest", "getInstance", [a]) => {
                let a = self.txt(a)?;
                v(self.falha(format!("Soma::nova({a})")), L("Soma", vec![]))
            }
            ("util.HexFormat", "of", []) => v("()", L("Hexa", vec![])),
            ("lang.Thread", "sleep", [a]) => {
                let a = self.como(a, &I64)?;
                v(self.falha(format!("dorme({a})")), Nada)
            }
            ("lang.ProcessHandle", "current", []) => v("()", L("Alca", vec![])),
            ("lang.Thread", "currentThread", []) => v("()", L("Linha_", vec![])),
            ("lang.System", "nanoTime", []) => v("nanos()", I64),
            ("lang.System", "currentTimeMillis", []) => v("(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64))", I64),
            _ => return Err(format!("usa {t}.{n}{}", self.p.origem(self.i, t))),
        })
    }

    /// Métodos dos objetos da biblioteca do Java.
    fn lib(&mut self, x: V, t: &Ty, n: &str, args: Args) -> R<V> {
        let cam = || L("Caminho", vec![]);
        if n == "equals" && args.len() == 1 {
            return self.igual(x, &args[0]);
        }
        if n == "toString" && args.is_empty() && !t.copia() {
            return Ok(v(self.texto(x)?, Str));
        }
        let c = x.c.clone();
        let s = if x.lit { c.clone() } else { format!("&{c}") };
        let nao = |g: &Self| format!("usa {}.{n}", g.p.nome(t));
        if let L(j, _) = t {
            if itens::DO_MUNDO.contains(j) {
                return self.metodo_do_mundo(&x, n, args, None);
            }
            if ["Jogo", "Gui", "Hud", "Fonte", "Pincel", "Tela", "Peca", "Componente", "Frase", "Id", "Atalho", "Eventos", "EvTela", "EvTique", "EvTeclas", "Fila", "Campo", "Clique", "Avisos", "Texturas", "Pose", "Narracao"].contains(j) {
                return self.do_jogo(&x, j, n, args);
            }
        }
        Ok(match (t, n, args) {
            (L("Registro", _), "info" | "warn" | "error" | "debug" | "trace", [m, r @ ..]) => {
                let c = self.registro(m, r)?;
                v(if matches!(n, "debug" | "trace") { format!("drop({c})") } else { format!("eprintln!(\"[{}] {{}}\", {c})", n.to_uppercase()) }, Nada)
            }
            (L("Numero", _), "intValue", []) => v(format!("{c}.i32()"), I32),
            (L("Numero", _), "longValue", []) => v(format!("{c}.i64()"), I64),
            (L("Numero", _), "floatValue", []) => v(format!("{c}.f32()"), F32),
            (L("Numero", _), "doubleValue", []) => v(format!("{c}.f64()"), F64),
            (L("Numero", _), "shortValue", []) => v(format!("({c}.i32() as i16)"), I16),
            (L("Numero", _), "byteValue", []) => v(format!("({c}.i32() as i8)"), I8),
            (L("JsonLido", _), "tipo" | "tamanho", []) => v(format!("{c}.{n}()"), I32),
            (L("JsonLido", _), "texto", []) => v(format!("{c}.escrito()"), Str),
            (L("JsonLido", _), "nome", [i]) => v(format!("{c}.nome({})", self.como(i, &I32)?), Str),
            (L("JsonLido", _), "item", [i]) => v(format!("{c}.item({})", self.como(i, &I32)?), t.clone()),
            (L("PastaFml", _), "get", []) => v(c, cam()),
            (L("Caminho", _), "toFile", []) => V { lugar: x.lugar, ..v(c, L("Arquivo", vec![])) },
            (L("Zip" | "ZipFluxo" | "Imagem" | "Recursos", _), "close", []) => v("()", Nada),
            (L("Zip", _), "stream", []) => v(format!("{c}.itens()"), L("Fluxo", vec![L("ZipItem", vec![])])),
            (L("Zip", _), "getEntry", [a]) => v(format!("{c}.item({})", self.txt(a)?), L("ZipItem", vec![]).com_opt()),
            (L("Zip", _), "getInputStream", [a]) => {
                let a = self.como(a, &L("ZipItem", vec![]))?;
                v(self.falha(format!("{c}.le(&{a})")), L("Entrada", vec![]))
            }
            (L("ZipItem", _), "getName", []) => v(format!("{c}.nome.clone()"), Str),
            (L("ZipItem", _), "getSize", []) => v(format!("{c}.tam"), I64),
            (L("ZipItem", _), "isDirectory", []) => v(format!("{c}.eh_pasta()"), Bool),
            (L("ZipFluxo", _), "getNextEntry", []) => v(self.falha(format!("{c}.proximo()")), L("ZipItem", vec![]).com_opt()),
            (L("ZipFluxo", _), "readAllBytes", []) => v(self.falha(format!("{c}.tudo().map(i8s)")), Vet(Box::new(I8))),
            (L("Manifesto", _), "getMainAttributes", []) => x,
            (L("Manifesto", _), "getValue", [a]) => {
                let a = match a {
                    // Attributes.Name.IMPLEMENTATION_VERSION é "Implementation-Version"
                    E::Campo(k, n) if self.nome_tipo(k).is_some_and(|t| t.ends_with("Name")) => format!("{:?}", n.replace('_', "-")),
                    _ => self.txt(a)?,
                };
                v(format!("{c}.valor({a})"), Str.com_opt())
            }
            (L("LeitorToml", _), "parse", [a]) => {
                let y = self.expr(a, None)?;
                if !matches!(y.t, Str | L("Leitor", _)) {
                    return Err("TOML que não vem de um texto".into());
                }
                let y = self.refe(y);
                v(self.falha(format!("le_toml({y})")), L("Config", vec![]))
            }
            (L("Config", _), "valueMap", []) => v(format!("Mapa::fixo({c}.pares())"), L("Mapa", vec![Str, L("Valor", vec![])])),
            (L("Config", _), "get", [a]) => {
                let y = self.expr(a, Some(&L("Lista", vec![Str])))?;
                let y = self.cheio(y);
                match &y.t {
                    Str => v(format!("{c}.ponto({})", self.refe(y)), L("Valor", vec![]).com_opt()),
                    L("Lista", a) if a[0] == Str => v(format!("{c}.em(&{}.itens())", y.c), L("Valor", vec![]).com_opt()),
                    _ => return Err(nao(self)),
                }
            }
            (L("Gson", _), "setPrettyPrinting", []) => v("Gson { bonito: true }", t.clone()),
            (L("Gson", _), "create", []) => x,
            (L("Gson", _), "toJson", [a]) => {
                let y = self.expr(a, None)?;
                let y = self.cheio(y);
                let Cls(i) = y.t else { return Err("Gson de algo que não é uma classe do mod".into()) };
                let k = self.do_gson(i)?.iter().map(|(n, _)| format!("({n:?}.to_string(), valor_de(&eu.{}).para_json())", cobra(n))).collect::<Vec<_>>().join(", ");
                v(format!("{{ let eu = {}; {c}.escreve(&Json::Obj(vec![{k}])) }}", self.dono(y)), Str)
            }
            (L("Gson", _), "fromJson", [a, E::ClasseDe(k)]) => {
                let Ty::Cls(i) = self.p.tipo(self.i, k)? else { return Err("Gson de algo que não é uma classe do mod".into()) };
                let cs = self.do_gson(i)?;
                let a = self.txt(a)?;
                let novo = self.do_mod(i, None, "", &[])?.c;
                let mut o = String::new();
                for (n, t) in &cs {
                    // o JSON pode trazer null no lugar de qualquer texto ou lista
                    if !t.copia() {
                        self.p.anula(&format!("{i}.{n}"));
                    }
                    let l = self.falha(format!("campo_json::<{}>(&campos, {n:?})", self.p.rs(t)));
                    let n = cobra(n);
                    o += &format!(" if let Some(x) = {l} {{ *eu.{n}.borrow_mut() = x; }}");
                }
                let l = self.falha(format!("{c}.le({a})"));
                v(format!("match {l} {{ None => None, Some(campos) => {{ let eu = {novo};{o} Some(eu) }} }}"), Cls(i).com_opt())
            }
            (L("Futuro", a), "whenComplete" | "whenCompleteAsync", [f, r @ ..]) if r.len() < 2 => {
                let f = self.funcao(f, &Func(vec![a[0].clone().com_opt(), Ex("java.lang.Throwable".into()).com_opt()], Box::new(Nada), "accept"))?;
                v(format!("{c}.quando({})", f.c), Nada)
            }
            (L("Imagem", _), "getWidth" | "getHeight", []) => v(format!("{c}.{}()", if n == "getWidth" { "largura" } else { "altura" }), I32),
            (L("Mods", _), "getModContainerById" | "getModContainer", [a]) => v(format!("mod_carregado({})", self.txt(a)?), L("Option", vec![L("Carregado", vec![])])),
            (L("Mods", _), "isDevelopmentEnvironment", []) => v("false", Bool),
            (L("Mods", _), "getGameDir", []) => v("pasta_do_jogo()", cam()),
            (L("Mods", _), "getConfigDir", []) => v("pasta_do_jogo().junta_caminho(&Caminho::de(\"config\").unwrap())", cam()),
            (L("Versao", _), "getFriendlyString", []) => v(format!("{c}.clone()"), Str),
            (L("Mods", _), "isLoaded" | "isModLoaded", [a]) => v(format!("mod_carregado({}).is_some()", self.txt(a)?), Bool),
            (L("Carregado", _), "getModInfo" | "getMetadata", []) => x,
            (L("Carregado", _), "getVersion", []) => v(format!("{c}.versao.clone()"), L("Versao", vec![])),
            (L("Fabrica", _), "createScreen", [_, _]) => v(format!("{c}.cria()"), L("Tela", vec![])),
            (Str, "length", []) => v(format!("tamanho({s})"), I32),
            (Str, "isEmpty", []) => v(format!("{c}.is_empty()"), Bool),
            (Str, "isBlank", []) => v(format!("em_branco({s})"), Bool),
            (Str, "strip", []) => v(format!("apara({s})"), Str),
            (Str, "trim", []) => v(format!("apara_simples({s})"), Str),
            (Str, "toLowerCase" | "toUpperCase", [E::Campo(_, l)]) if l == "ROOT" => v(format!("{c}.{}()", if n == "toLowerCase" { "to_lowercase" } else { "to_uppercase" }), Str),
            (Str, "contains" | "startsWith" | "endsWith", [a]) => {
                let a = self.txt(a)?;
                v(format!("{c}.{}({}{a})", match n { "contains" => "contains", "startsWith" => "starts_with", _ => "ends_with" }, if a.starts_with('&') { "&*" } else { "" }).replace("&*&", "&*"), Bool)
            }
            (Str, "equalsIgnoreCase", [a]) => {
                let a = self.txt(a)?;
                v(format!("({c}.to_lowercase() == ({a}).to_lowercase())"), Bool)
            }
            (Str, "indexOf" | "lastIndexOf", [a]) => {
                let a = self.expr(a, Some(&Str))?;
                let a = self.cheio(a);
                let (f, a) = match (a.t.num(), n) {
                    (true, "indexOf") => ("acha_letra", self.conv(a, &I32, None)?),
                    (true, _) => ("acha_ultima_letra", self.conv(a, &I32, None)?),
                    (_, "indexOf") => ("acha", self.refe(a)),
                    _ => ("acha_ultimo", self.refe(a)),
                };
                v(format!("{f}({s}, {a})"), I32)
            }
            (Str, "charAt", [a]) => {
                let a = self.como(a, &I32)?;
                v(self.falha(format!("letra({s}, {a})")), U16)
            }
            (Str, "substring", [a]) => {
                let a = self.como(a, &I32)?;
                v(self.falha(format!("pedaco_de({s}, {a})")), Str)
            }
            (Str, "substring", [a, b]) => {
                let (a, b) = (self.como(a, &I32)?, self.como(b, &I32)?);
                v(self.falha(format!("pedaco({s}, {a}, {b})")), Str)
            }
            (Str, "repeat", [a]) => {
                let a = self.como(a, &I32)?;
                v(self.falha(format!("repete({s}, {a})")), Str)
            }
            (Str, "replace", [a, b]) => {
                let mut p = vec![];
                for e in [a, b] {
                    let y = self.expr(e, Some(&Str))?;
                    let y = self.cheio(y);
                    p.push(if y.lit { y.c } else { format!("({}){}.as_str()", y.c, if y.t == U16 { ".texto()" } else { "" }) });
                }
                v(format!("{c}.replace({}, {})", p[0], p[1]), Str)
            }
            (Str, "split", [E::Txt(e), r @ ..]) => {
                // o separador é uma expressão regular; só vai quando é texto comum
                let mut limpo = String::new();
                let mut cs = e.chars();
                while let Some(c) = cs.next() {
                    limpo.push(if c != '\\' { if "[](){}.*+?^$|".contains(c) { '\\' } else { c } } else { cs.next().filter(|c| c.is_ascii_punctuation()).unwrap_or('\\') });
                }
                let e = &if limpo.contains('\\') { e.clone() } else { limpo };
                if e.is_empty() || e.chars().any(|c| c == '\\') {
                    return Err(format!("split com a expressão regular {e:?}"));
                }
                let l = match r {
                    [] => "0".into(),
                    [l] => self.como(l, &I32)?,
                    _ => return Err(nao(self)),
                };
                v(format!("corta({s}, {e:?}, {l})"), Vet(Box::new(Str)))
            }
            (Str, "getBytes", a) if !a.is_empty() => {
                self.utf8(a)?;
                v(format!("bytes({s})"), Vet(Box::new(I8)))
            }
            (Str, "toCharArray", []) => v(format!("Vetor::de({c}.encode_utf16().collect::<Vec<u16>>())"), Vet(Box::new(U16))),
            (Vet(_), "clone", []) => v(format!("Vetor::de({c}.itens())"), t.clone()),
            (Str, "chars", []) => v(format!("letras({s})"), L("Fluxo", vec![I32])),
            (Ex(_), "getMessage", []) => v(format!("{c}.msg.clone()"), Str.com_opt()),
            // só o registro completo do Java mostra as exceções guardadas assim
            (Ex(_), "addSuppressed", [a]) => v(format!("drop({})", self.como(a, &Ex("java.lang.Throwable".into()))?), Nada),
            (Ex(_), "printStackTrace", []) => v(format!("eprintln!(\"{{}}\", {c}.texto())"), Nada),
            (L("Montador", _), "append", [a]) => {
                let y = self.expr_lida(a)?;
                if y.t == U16 {
                    return Ok(v(format!("{c}.poe_letra({})", y.c), t.clone()));
                }
                let p = self.parte(y)?;
                let y = self.dono(V { fmt: Some(p), ..v("", Str) });
                v(format!("{c}.poe({y})"), t.clone())
            }
            (L("Montador", _), "insert", [E::Int(0), a]) => {
                let y = self.expr_lida(a)?;
                let p = self.parte(y)?;
                let y = self.dono(V { fmt: Some(p), ..v("", Str) });
                v(format!("{c}.poe_no_comeco({y})"), t.clone())
            }
            (L("Montador", _), "reverse", []) => v(format!("{c}.vira()"), t.clone()),
            (L("Montador", _), "setLength", [a]) => {
                let a = self.como(a, &I32)?;
                v(self.falha(format!("{c}.corta({a})")), Nada)
            }
            (L("Sorte", _), "nextInt", []) => v(format!("{c}.bits(32)"), I32),
            (L("Sorte", _), "nextInt", [a]) => {
                let a = self.como(a, &I32)?;
                v(self.falha(format!("{c}.ate({a})")), I32)
            }
            (L("Sorte", _), "nextInt", [a, b]) => {
                let (a, b) = (self.como(a, &I32)?, self.como(b, &I32)?);
                v(self.falha(format!("{c}.entre({a}, {b})")), I32)
            }
            (L("Sorte", _), "nextLong", []) => v(format!("{c}.longo()"), I64),
            (L("Sorte", _), "nextBoolean", []) => v(format!("({c}.bits(1) != 0)"), Bool),
            (L("Sorte", _), "nextFloat", []) => v(format!("(({c}.bits(24) as f32) / 16777216.0)"), F32),
            (L("Sorte", _), "nextDouble", []) => v(format!("{c}.real()"), F64),
            (L("Sorte", _), "nextGaussian", []) => v(format!("{c}.sino()"), F64),
            (L("Sorte", _), "setSeed", [a]) => v(format!("{c}.semeia({})", self.como(a, &I64)?), Nada),
            (L("Montador", _), "length", []) => v(format!("tamanho(&{c}.texto())"), I32),
            (L("Tempo", _), "toMillis", []) => v(c, I64),
            (L("Alca", _), "pid", []) => v("(std::process::id() as i64)", I64),
            (L("Alca", _), "info", []) => v("()", L("DadosDoProcesso", vec![])),
            (L("DadosDoProcesso", _), "startInstant", []) => v("comeco_do_processo()", L("Option", vec![L("Instante", vec![])])),
            (L("Instante", _), "toEpochMilli", []) => v(c, I64),
            (L("Chamada", _), "directory" | "redirectOutput", [a]) => {
                let a = self.como(a, &L("Arquivo", vec![]))?;
                v(format!("{c}.{}({a})", if n == "directory" { "pasta" } else { "saida" }), t.clone())
            }
            (L("Chamada", _), "redirectErrorStream", [a]) => v(format!("{c}.junta({})", self.como(a, &Bool)?), t.clone()),
            (L("Chamada", _), "start", []) => v(self.falha(format!("{c}.comeca()")), L("Processo", vec![])),
            (L("Processo", _), "pid", []) => v(format!("{c}.pid()"), I64),
            (L("Processo", _), "isAlive", []) => v(self.falha(format!("{c}.vivo()")), Bool),
            (L("Processo", _), "exitValue", []) => v(self.falha(format!("{c}.codigo()")), I32),
            (L("Processo", _), "waitFor", []) => v(self.falha(format!("{c}.espera()")), I32),
            (L("Processo", _), "waitFor", [a, E::Campo(u, un)]) if self.nome_tipo(u).is_some_and(|u| self.p.fqn_lib(self.i, &u) == "java.util.concurrent.TimeUnit") => {
                let nanos = match un.as_str() {
                    "NANOSECONDS" => 1i64,
                    "MICROSECONDS" => 1_000,
                    "MILLISECONDS" => 1_000_000,
                    "SECONDS" => 1_000_000_000,
                    "MINUTES" => 60_000_000_000,
                    "HOURS" => 3_600_000_000_000,
                    "DAYS" => 86_400_000_000_000,
                    _ => return Err(format!("TimeUnit.{un}")),
                };
                let a = self.como(a, &I64)?;
                v(self.falha(format!("{c}.espera_ate(i64::saturating_mul({a}, {nanos}))")), Bool)
            }
            (L("Linha_", _), "interrupt", []) => v("()", Nada),
            (L("Hexa", _), "formatHex", [a]) => v(format!("hexa(&{})", self.como(a, &Vet(Box::new(I8)))?), Str),
            (L("Soma", _), "digest", []) => v(format!("{c}.fecha()"), Vet(Box::new(I8))),
            (L("Soma", _), "update", [a]) => v(format!("{c}.poe(&{})", self.como(a, &Vet(Box::new(I8)))?), Nada),
            (L("Entrada", _), "getMessageDigest", []) => v(self.falha(format!("{c}.soma().ok_or_else(nulo)")), L("Soma", vec![])),
            (L("Entrada", _), "readAllBytes", []) => v(self.falha(format!("{c}.tudo().map(i8s)")), Vet(Box::new(I8))),
            (L("Entrada", _), "transferTo", [E::Chama(Some(_), m, _)]) if m == "nullOutputStream" => v(self.falha(format!("{c}.tudo().map(|x| x.len() as i64)")), I64),
            (L("Bytes", _), "hasRemaining", []) => v(format!("{c}.resta()"), Bool),
            (L("Bytes", _), "getInt" | "getLong", [a]) => {
                let a = self.como(a, &I32)?;
                let (m, t) = if n == "getInt" { ("int", I32) } else { ("long", I64) };
                v(self.falha(format!("{c}.{m}({a})")), t)
            }
            (L("Canal", _), "write", [a]) => {
                let a = self.como(a, &L("Bytes", vec![]))?;
                v(self.falha(format!("{c}.escreve(&{a})")), I32)
            }
            (L("Canal", _), "force", [_]) => v(self.falha(format!("{c}.grava()")), Nada),
            (L("Canal", _), "tryLock", []) => v(self.falha(format!("{c}.tranca()")), L("Tranca", vec![]).com_opt()),
            (L("Caminho", _), "getFileName", []) => v(format!("{c}.nome()"), cam().com_opt()),
            (L("Caminho", _), "getParent", []) => v(format!("{c}.pai()"), cam().com_opt()),
            (L("Caminho", _), "toAbsolutePath", []) => v(format!("{c}.absoluto()"), cam()),
            (L("Caminho", _), "normalize", []) => v(format!("{c}.normal()"), cam()),
            (L("Caminho", _), "startsWith", [a]) => {
                let y = self.expr(a, None)?;
                let y = self.cheio(y);
                if y.t != cam() {
                    return Err("startsWith de caminho com texto".into());
                }
                v(format!("{c}.comeca({})", self.refe(y)), Bool)
            }
            (L("Caminho", _), "relativize", [a]) => {
                let a = self.caminho(a)?;
                v(self.falha(format!("{c}.relativo({a})")), cam())
            }
            (L("Caminho", _), "resolve" | "resolveSibling", [a]) => {
                let y = self.expr(a, None)?;
                let y = self.cheio(y);
                match &y.t {
                    Str => {
                        let y = self.refe(y);
                        v(self.falha(format!("{c}.{}({y})", if n == "resolve" { "junta" } else { "irmao" })), cam())
                    }
                    k if *k == cam() && n == "resolve" => v(format!("{c}.junta_caminho({})", self.refe(y)), cam()),
                    _ => return Err(nao(self)),
                }
            }
            (L("Lista" | "Conjunto" | "Colecao", a), _, _) => return self.colecao(&c, t, &a[0].clone(), n, args),
            (L("Mapa", a), _, _) => {
                let (k, w) = (a[0].clone(), a[1].clone());
                match (n, args) {
                    ("get", [a]) => v(format!("{c}.em(&{})", self.procurado(a, &k)?), w.com_opt()),
                    ("containsKey", [a]) => v(format!("{c}.tem(&{})", self.procurado(a, &k)?), Bool),
                    ("getOrDefault", [a, b]) => {
                        let (a, b) = (self.procurado(a, &k)?, self.como(b, &w)?);
                        v(format!("{c}.em_ou(&{a}, {b})"), w)
                    }
                    ("put", [a, b]) => {
                        let (a, b) = (self.como(a, &k)?, self.como(b, &w)?);
                        v(self.falha(format!("{c}.poe({a}, {b})")), w.com_opt())
                    }
                    ("remove", [a]) => {
                        let a = self.procurado(a, &k)?;
                        v(self.falha(format!("{c}.tira(&{a})")), w.com_opt())
                    }
                    ("size", []) => v(format!("{c}.tam()"), I32),
                    ("isEmpty", []) => v(format!("({c}.tam() == 0)"), Bool),
                    ("entrySet", []) => v(format!("Lista::fixa({c}.pares())"), L("Lista", vec![L("Par", vec![k, w])])),
                    ("clear", []) => v(self.falha(format!("{c}.limpa()")), Nada),
                    ("putIfAbsent", [a, b]) => {
                        let (a, b) = (self.como(a, &k)?, self.como(b, &w)?);
                        v(self.falha(format!("{c}.poe_se_falta({a}, {b})")), w.com_opt())
                    }
                    ("computeIfAbsent", [a, f]) => {
                        let a = self.como(a, &k)?;
                        let f = self.fecho(f, &[k], Some(w.clone()))?.0;
                        v(self.falha(format!("{c}.cria({a}, {f})")), w)
                    }
                    ("merge", [a, b, f]) => {
                        let (a, b) = (self.como(a, &k)?, self.como(b, &w)?);
                        let f = self.fecho(f, &[w.clone(), w.clone()], Some(w.clone()))?.0;
                        v(self.falha(format!("{c}.mistura({a}, {b}, {f})")), w)
                    }
                    ("putAll", [a]) => {
                        let (p, x, y) = self.pares_de(a, None)?;
                        if (&x, &y) != (&k, &w) {
                            return Err("putAll com itens de outro tipo".into());
                        }
                        v(self.falha(format!("{c}.poe_todos({p})")), Nada)
                    }
                    ("forEach", [f]) => {
                        let f = self.fecho(f, &[k, w], Some(Nada))?.0;
                        v(self.falha(format!("Fluxo::de({c}.pares()).cada(|(a, b)| ({f})(a, b))")), Nada)
                    }
                    ("values", []) => v(format!("Lista::fixa({c}.valores())"), L("Lista", vec![w])),
                    ("containsValue", [a]) if self.p.tem_hash(&w) => v(format!("{c}.valores().contains(&{})", self.procurado(a, &w)?), Bool),
                    ("firstKey" | "lastKey", []) => v(self.falha(format!("{c}.chave_da_ponta({})", n == "lastKey")), k),
                    ("keySet", []) => v(format!("{c}.chaves()"), L("Conjunto", vec![k])),
                    _ => return Err(nao(self)),
                }
            }
            (L("Atomo", a), _, _) => {
                let i = a[0].clone();
                let r = self.p.rs(&i);
                match (n, args) {
                    ("get" | "getPlain" | "getAcquire" | "intValue" | "longValue", []) => v(format!("{c}.le()"), i),
                    ("set" | "lazySet" | "setPlain" | "setRelease", [a]) => v(format!("{{ {c}.troca({}); }}", self.como(a, &i)?), Nada),
                    ("getAndSet", [a]) => v(format!("{c}.troca({})", self.como(a, &i)?), i),
                    ("incrementAndGet" | "decrementAndGet" | "getAndIncrement" | "getAndDecrement", []) if i.num() => {
                        let m = if n.contains("ncrement") && !n.contains("ecrement") { "wrapping_add" } else { "wrapping_sub" };
                        v(format!("{{ let antes = {c}.le(); let depois = {r}::{m}(antes, 1); {c}.troca(depois); {} }}", if n.starts_with("get") { "antes" } else { "depois" }), i)
                    }
                    ("addAndGet" | "getAndAdd", [a]) if i.num() => {
                        let a = self.como(a, &i)?;
                        v(format!("{{ let mais = {a}; let antes = {c}.le(); let depois = {r}::wrapping_add(antes, mais); {c}.troca(depois); {} }}", if n.starts_with("get") { "antes" } else { "depois" }), i)
                    }
                    ("compareAndSet", [a, b]) => {
                        let (a, b) = (self.como(a, &i)?, self.como(b, &i)?);
                        v(format!("{{ let (de, para) = ({a}, {b}); let deu = {c}.le() == de; if deu {{ {c}.troca(para); }} deu }}"), Bool)
                    }
                    _ => return Err(nao(self)),
                }
            }
            (L("DaLinha", _), "get", []) => v(self.falha(format!("{c}.le()")), { let L(_, a) = t else { unreachable!() }; a[0].clone() }),
            (L("DaLinha", a), "set", [x]) => v(format!("{c}.poe({})", self.como(x, &a[0])?), Nada),
            (L("DaLinha", _), "remove", []) => v(format!("{c}.limpa()"), Nada),
            (L("Fila_", a), _, _) => {
                let i = a[0].clone();
                let fim = matches!(n, "peekLast" | "pollLast");
                match (n, args) {
                    ("offer" | "offerLast" | "add", [a]) => {
                        let a = self.como(a, &i)?;
                        v(self.falha(format!("{c}.poe({a})")), Bool)
                    }
                    ("addLast", [a]) => {
                        let a = self.como(a, &i)?;
                        v(format!("{{ {}; }}", self.falha(format!("{c}.poe({a})"))), Nada)
                    }
                    ("offerFirst", [a]) => v(format!("{{ {c}.poe_na_frente({}); true }}", self.como(a, &i)?), Bool),
                    ("push" | "addFirst", [a]) => v(format!("{c}.poe_na_frente({})", self.como(a, &i)?), Nada),
                    ("peek" | "peekFirst" | "peekLast", []) => v(format!("{c}.ponta({fim})"), i.com_opt()),
                    ("poll" | "pollFirst" | "pollLast", []) => v(format!("{c}.tira_ponta({fim})"), i.com_opt()),
                    ("pop" | "remove" | "removeFirst", []) => v(self.falha(format!("{c}.tira_primeiro()")), i),
                    ("removeLast" | "getFirst" | "element" | "getLast", []) => {
                        let m = match n {
                            "removeLast" => "tira_ultimo",
                            "getLast" => "ultimo",
                            _ => "primeiro",
                        };
                        v(self.falha(format!("{c}.{m}()")), i)
                    }
                    ("size" | "isEmpty" | "clear" | "contains" | "forEach" | "stream" | "addAll" | "removeIf", _) => return self.colecao(&c, &L("Lista", vec![i.clone()]), &i, n, args),
                    _ => return Err(nao(self)),
                }
            }
            (L("Par", a), "getKey", []) => V { lugar: true, ..v(format!("{c}.0"), a[0].clone()) },
            (L("Par", a), "getValue", []) => V { lugar: true, ..v(format!("{c}.1"), a[1].clone()) },
            (L("Option", a), _, _) => {
                let i = a[0].clone();
                let d = self.dono(x);
                match (n, args) {
                    ("isPresent", []) => v(format!("{c}.is_some()"), Bool),
                    ("isEmpty", []) => v(format!("{c}.is_none()"), Bool),
                    ("get" | "orElseThrow", []) => v(self.falha(format!("{d}.ok_or_else(|| Ex::nova(\"java.util.NoSuchElementException\", Some(\"No value present\".into())))")), i),
                    ("orElseThrow", [f]) => {
                        let (f, r) = self.fecho(f, &[], None)?;
                        if !matches!(r, Ex(_)) {
                            return Err("Optional.orElseThrow que pode não criar uma exceção".into());
                        }
                        v(self.falha(format!("ou_lanca({d}, {f})")), i)
                    }
                    ("orElse", [E::Nulo]) => v(d, i.com_opt()),
                    ("orElse", [a]) => v(format!("ou({d}, {})", self.como(a, &i)?), i),
                    ("ifPresent", [f]) => {
                        let f = self.fecho(f, &[i], Some(Nada))?.0;
                        v(self.falha(format!("{d}.map({f}).transpose()")), Nada)
                    }
                    ("map", [f]) => {
                        let (f, r) = self.fecho(f, &[i], None)?;
                        if matches!(r, Opt(_) | Nulo) {
                            return Err("Optional.map que pode dar null".into());
                        }
                        v(self.falha(format!("{d}.map({f}).transpose()")), L("Option", vec![r]))
                    }
                    ("filter", [f]) => {
                        let f = self.fecho(f, &[i], Some(Bool))?.0;
                        v(self.falha(format!("Fluxo::de({d}.into_iter().collect()).filtra({f}).primeiro()")), t.clone())
                    }
                    _ => return Err(nao(self)),
                }
            }
            (L("Fluxo", a), _, _) => {
                let i = a[0].clone();
                match (n, args) {
                    ("filter", [f]) => v(format!("{c}.filtra({})", self.fecho(f, &[i], Some(Bool))?.0), t.clone()),
                    ("collect", [E::Chama(Some(k), m, junta)]) if self.nome_tipo(k).is_some_and(|k| self.p.fqn_lib(self.i, &k) == "java.util.stream.Collectors") => match (m.as_str(), &junta[..]) {
                        ("joining", [] | [_] | [_, _, _]) if i == Str => {
                            if !junta.iter().all(fixo) {
                                // o Java calcula os textos na ordem, e só depois anda pela lista
                                let mut p = vec![];
                                for x in junta {
                                    p.push(self.como(x, &Str)?);
                                }
                                p.resize(3, "String::new()".into());
                                let itens = self.falha("fluxo.itens()".into());
                                return Ok(v(format!("{{ let (fluxo, meio, antes, depois) = ({c}, {}); format!(\"{{antes}}{{}}{{depois}}\", {itens}.join(&meio)) }}", p.join(", ")), Str));
                            }
                            let mut p = vec![];
                            for x in junta {
                                p.push(self.txt(x)?);
                            }
                            let meio = p.first().cloned().unwrap_or("\"\"".into());
                            let c = format!("{}.join({meio})", self.falha(format!("{c}.itens()")));
                            v(if let [_, a, b] = &p[..] { format!("format!(\"{{}}{{}}{{}}\", {a}, {c}, {b})") } else { c }, Str)
                        }
                        ("toList", []) => v(format!("Lista::nova({})", self.falha(format!("{c}.itens()"))), L("Lista", vec![i])),
                        _ => return Err(format!("usa Collectors.{m}")),
                    },
                    ("sum", []) if matches!(i, I32 | I64) => v(self.falha(format!("{c}.soma()")), i),
                    ("mapToInt" | "mapToLong", [f]) => {
                        let r = if n == "mapToInt" { I32 } else { I64 };
                        let f = self.fecho(f, &[i], Some(r.clone()))?.0;
                        v(format!("{c}.troca({f})"), L("Fluxo", vec![r]))
                    }
                    ("map" | "mapToObj", [f]) => {
                        let (f, r) = self.fecho(f, &[i], None)?;
                        v(format!("{c}.troca({f})"), L("Fluxo", vec![r]))
                    }
                    ("anyMatch" | "allMatch" | "noneMatch", [f]) => {
                        let f = self.fecho(f, &[i], Some(Bool))?.0;
                        let r = self.falha(format!("{c}.{}({f})", if n == "allMatch" { "todos" } else { "algum" }));
                        v(if n == "noneMatch" { format!("!{r}") } else { r }, Bool)
                    }
                    ("forEach" | "forEachOrdered", [f]) => {
                        let f = self.fecho(f, &[i], Some(Nada))?.0;
                        v(self.falha(format!("{c}.cada({f})")), Nada)
                    }
                    ("toList", []) => v(format!("Lista::fixa({})", self.falha(format!("{c}.itens()"))), L("Lista", vec![i])),
                    ("findFirst", []) => v(self.falha(format!("{c}.primeiro()")), L("Option", vec![i])),
                    // as coleções de java.util.concurrent não dizem o tamanho ao fluxo, e o tipo não mostra qual é
                    ("count", []) if c.contains(".troca(") && self.p.cs.iter().any(|x| x.imports.iter().any(|i| i.starts_with("java.util.concurrent.Concurrent"))) => return Err("count depois de map, que o Java às vezes pula".into()),
                    ("count", []) => v(self.falha(format!("{c}.conta()")), I64),
                    ("sorted", [f]) => {
                        let (f, r) = (self.compara(f, &i)?, self.p.rs(&i));
                        v(self.falha(format!("{c}.ordena_por(|a: &{r}, b: &{r}| -> J<std::cmp::Ordering> {{ Ok({f}) }})")), t.clone())
                    }
                    ("sorted", []) => v(self.falha(format!("{c}.ordena()")), t.clone()),
                    ("distinct", []) => v(format!("{c}.unicos()"), t.clone()),
                    ("limit" | "skip", [a]) => {
                        let q = self.como(a, &I64)?;
                        let q = if q.bytes().all(|b| b.is_ascii_digit()) { q } else { self.falha(format!("quantos({q})")) };
                        v(format!("{c}.{}({q})", if n == "limit" { "ate" } else { "pula" }), t.clone())
                    }
                    _ => return Err(format!("usa Stream.{n}")),
                }
            }
            _ => return Err(nao(self)),
        })
    }

    /// Os campos que o Gson lê e escreve numa classe do mod.
    fn do_gson(&mut self, i: usize) -> R<Vec<(String, Ty)>> {
        self.tem(i)?;
        self.p.pacotes.set(true);
        self.usa.insert(i);
        let c = &self.p.cs[i].c;
        if c.especie != Especie::Classe || c.mae.is_some() || self.p.ligada(i) || !c.metodos.iter().filter(|m| m.nome.is_empty()).any(|m| m.params.is_empty()) {
            return Err(format!("Gson da classe {}", c.nome));
        }
        let cabe = |t: &Ty| matches!(t.sem_opt(), Str | Bool | I32 | I64) || matches!(t.sem_opt(), L("Lista" | "Conjunto", a) if matches!(a[0], Str | Bool | I32 | I64));
        self.p.campos(i).into_iter().map(|f| {
            let t = self.p.campo_ty(i, &f)?;
            // o Gson decide pela classe escrita no campo, e um número pode estar na caixa e ser null
            if f.fim || f.fora_do_json || !cabe(&t) || ["TreeSet", "HashSet", "LinkedHashSet", "ArrayList", "Integer", "Long", "Boolean"].contains(&f.tipo.nome.as_str()) {
                return Err(format!("Gson do campo {}", f.nome));
            }
            Ok((f.nome, t))
        }).collect()
    }
    /// Uma linha do registro do SLF4J: cada `{}` recebe um valor, e a exceção que sobra vem inteira.
    fn registro(&mut self, m: &E, r: Args) -> R<String> {
        let r = match r {
            [E::NovoVetor(_, _, Some(x))] => x,
            _ => r,
        };
        let mut r = r.iter();
        let (mut o, mut a) = (String::new(), vec![]);
        if let E::Txt(m) = m {
            let mut ps = m.split("{}").peekable();
            while let Some(p) = ps.next() {
                o += &p.replace('{', "{{").replace('}', "}}");
                if ps.peek().is_none() {
                    break;
                }
                match r.next() {
                    Some(e) => {
                        let x = self.expr(e, None)?;
                        let p = self.parte(x)?;
                        o += &p.0;
                        a.extend(p.1);
                    }
                    None => o += "{{}}",
                }
            }
        } else {
            let x = self.expr(m, None)?;
            let p = self.parte(x)?;
            o += &p.0;
            a.extend(p.1);
        }
        if let Some(e) = r.next() {
            let x = self.expr(e, None)?;
            if matches!(x.t.sem_opt(), Ex(_)) {
                o += "{}";
                a.push(format!("pilha(&{})", self.conv(x, &Ex(String::new()).com_opt(), None)?));
            }
        }
        Ok(self.dono(V { fmt: Some((o, a)), ..v("", Str) }))
    }
    /// Um `Comparator`, como a conta que compara `a` e `b`.
    fn compara(&mut self, f: &E, t: &Ty) -> R<String> {
        let nao = || Err("Comparator que o tradutor não conhece".to_string());
        // o que era `new Comparator() { ... }`
        let f = if let E::Cast(_, x) = f { x } else { f };
        if let E::Lambda(..) | E::Ref(..) = f {
            let f = self.fecho(f, &[t.clone(), t.clone()], Some(I32))?.0;
            return Ok(format!("{{ let f = {f}; f(a.clone(), b.clone())?.cmp(&0) }}"));
        }
        let E::Chama(Some(a), n, args) = f else { return nao() };
        let base = self.nome_tipo(a).as_deref() == Some("Comparator");
        let ordem = |g: &Self, t: &Ty, p: &str, q: &str| match t {
            Str | Bool | I8 | I16 | U16 | I32 | I64 | F32 | F64 | L("Real", _) => Ok(format!("<{} as Ordenavel>::ordem({p}, {q})", g.p.rs(t))),
            t if matches!(t, Cls(_)) && g.eh_enum(t) => Ok(format!("Ordenavel::ordem({p}, {q})")),
            _ => Err(format!("ordena por {}", g.p.nome(t))),
        };
        if base && args.is_empty() && (n == "naturalOrder" || n == "reverseOrder") {
            return Ok(ordem(self, t, "a", "b")? + if n == "reverseOrder" { ".reverse()" } else { "" });
        }
        if !base && n == "reversed" && args.is_empty() {
            return Ok(format!("{}.reverse()", self.compara(a, t)?));
        }
        let Some(k) = n.strip_prefix(if base { "comparing" } else { "thenComparing" }) else { return nao() };
        let c = match args.as_slice() {
            [f @ E::Chama(..)] if !base => self.compara(f, t)?,
            [f @ (E::Lambda(..) | E::Ref(..)), r @ ..] if matches!(k, "" | "Int" | "Long" | "Double") => {
                let volta = match k {
                    "Int" => Some(I32),
                    "Long" => Some(I64),
                    "Double" => Some(F64),
                    _ => None,
                };
                let (f, k) = self.fecho(f, std::slice::from_ref(t), volta)?;
                let o = match r {
                    [] => ordem(self, &k, "&p", "&q")?,
                    [E::Campo(a, x)] if k == Str && x == "CASE_INSENSITIVE_ORDER" && **a == E::Nome("String".into()) => "sem_caixa(&p, &q)".into(),
                    [E::Chama(Some(a), x, y)] if y.is_empty() && x == "reverseOrder" && **a == E::Nome("Comparator".into()) => ordem(self, &k, "&q", "&p")?,
                    _ => return nao(),
                };
                format!("{{ let f = {f}; let (p, q) = (f(a.clone())?, f(b.clone())?); {o} }}")
            }
            _ => return nao(),
        };
        Ok(if base { c } else { format!("(match {} {{ std::cmp::Ordering::Equal => {c}, o => o }})", self.compara(a, t)?) })
    }

    fn colecao(&mut self, c: &str, t: &Ty, i: &Ty, n: &str, args: Args) -> R<V> {
        let (lista, colecao) = (matches!(t, L("Lista", _)), matches!(t, L("Colecao", _)));
        if matches!(n, "contains" | "indexOf" | "remove") && matches!(i, Dyn(_)) && !self.p.tem_hash(i) {
            return Err(format!("procura {} numa coleção", self.p.nome(i)));
        }
        Ok(match (n, args) {
            ("size", []) => v(format!("{c}.tam()"), I32),
            ("isEmpty", []) => v(format!("{c}.{}()", if matches!(t, L("Conjunto", _)) { "vazio" } else { "vazia" }), Bool),
            ("contains", [a]) => v(format!("{c}.tem(&{})", self.procurado(a, i)?), Bool),
            // a ordem do resultado é a mesma, e aqui não há o que ganhar em paralelo
            ("stream" | "parallelStream", []) => v(format!("Fluxo::de({c}.itens())"), L("Fluxo", vec![i.clone()])),
            ("forEach", [f]) => {
                let f = self.fecho(f, &[i.clone()], Some(Nada))?.0;
                v(self.falha(format!("Fluxo::de({c}.itens()).cada({f})")), Nada)
            }
            ("toArray", [E::Ref(a, m)]) if m == "new" => match &**a {
                E::Nome(x) if x.strip_suffix("[]").is_some_and(|x| self.p.tipo(self.i, &TipoJ { nome: x.into(), args: vec![], dims: 0 }).ok().as_ref() == Some(i)) => v(format!("Vetor::de({c}.itens())"), Vet(Box::new(i.clone()))),
                _ => return Err("toArray para outro tipo".into()),
            },
            _ if colecao => return Err(format!("usa Collection.{n}")),
            ("add", [a]) => {
                let a = self.como(a, i)?;
                v(self.falha(format!("{c}.poe({a})")), Bool)
            }
            ("addAll" | "removeAll", [a]) if n == "addAll" || !lista => {
                let (a, k) = self.itens(a)?;
                if k != *i {
                    return Err(format!("{n} com itens de outro tipo"));
                }
                v(self.falha(format!("{c}.{}({a})", if n == "addAll" { "poe_todos" } else { "tira_todos" })), Bool)
            }
            ("clear", []) => v(self.falha(format!("{c}.limpa()")), Nada),
            ("removeIf", [f]) => {
                let f = self.fecho(f, &[i.clone()], Some(Bool))?.0;
                v(self.falha(format!("{c}.tira_se({f})")), Bool)
            }
            ("sort", [f]) if lista => {
                let natural = E::Chama(Some(Box::new(E::Nome("Comparator".into()))), "naturalOrder".into(), vec![]);
                let (f, r) = (self.compara(if *f == E::Nulo { &natural } else { f }, i)?, self.p.rs(i));
                v(self.falha(format!("{c}.ordena(|a: &{r}, b: &{r}| -> J<std::cmp::Ordering> {{ Ok({f}) }})")), Nada)
            }
            // solto é a posição; na caixa, ou long, é o item
            ("remove", [a]) if lista && matches!(self.expr(a, None)?.t.sem_opt(), I8 | I16 | U16 | I32) && self.em_caixa(a) != Some(true) => {
                if i.num() && self.em_caixa(a).is_none() {
                    return Err("remove numa lista de números, sem saber se é a posição ou o item".into());
                }
                let a = self.como(a, &I32)?;
                v(self.falha(format!("{c}.tira_em({a})")), i.clone())
            }
            ("remove", [a]) if self.expr(a, None)?.t.sem_opt() != i => return Err("remove um item de outro tipo".into()),
            ("remove", [a]) => {
                let a = self.como(a, i)?;
                v(self.falha(format!("{c}.tira(&{a})")), Bool)
            }
            ("get", [a]) if lista => {
                let a = self.como(a, &I32)?;
                v(self.falha(format!("{c}.em({a})")), i.clone())
            }
            ("add" | "set", [a, b]) if lista => {
                let (a, b) = (self.como(a, &I32)?, self.como(b, i)?);
                let (m, t) = if n == "add" { ("poe_em", Nada) } else { ("muda", i.clone()) };
                v(self.falha(format!("{c}.{m}({a}, {b})")), t)
            }
            ("getFirst" | "getLast" | "removeFirst" | "removeLast", []) if lista => {
                let m = match n {
                    "getFirst" => "primeiro",
                    "getLast" => "ultimo",
                    "removeFirst" => "tira_primeiro",
                    _ => "tira_ultimo",
                };
                v(self.falha(format!("{c}.{m}()")), i.clone())
            }
            ("indexOf", [a]) if lista => v(format!("{c}.onde(&{})", self.procurado(a, i)?), I32),
            // só vai quando o resultado é lido na hora; guardado, ele acompanharia a lista
            ("reversed", []) if lista => v(format!("{c}.virada()"), t.clone()),
            ("subList", [a, b]) if lista => {
                let (a, b) = (self.como(a, &I32)?, self.como(b, &I32)?);
                v(self.falha(format!("{c}.pedaco({a}, {b})")), t.clone())
            }
            _ => return Err(format!("usa {}.{n}", self.p.nome(t))),
        })
    }

    fn novo_obj(&mut self, t: &TipoJ, args: Args, esp: Option<&Ty>) -> R<V> {
        if let Some(i) = self.p.acha(self.i, &t.nome) {
            if self.p.ligada(i) {
                let f = self.p.cs[i].fora.map(|f| self.p.cs[f].c.nome.clone()).unwrap_or_default();
                let a: Vec<E> = std::iter::once(E::EsteDe(f)).chain(args.iter().cloned()).collect();
                return self.do_mod(i, None, "", &a);
            }
            return self.do_mod(i, None, "", args);
        }
        let f = self.p.fqn_lib(self.i, &t.nome);
        if excecao(&f) {
            let n = format!("{f:?}");
            return Ok(v(
                match args {
                    [] => format!("Ex::nova({n}, None)"),
                    [a, r @ ..] if r.len() < 2 => {
                        let x = self.expr(a, None)?;
                        let c = if matches!(x.t, Ex(_)) {
                            format!("Ex::por({n}, {})", self.dono(x))
                        } else if x.t == Nulo {
                            format!("Ex::nova({n}, None)")
                        } else {
                            format!("Ex::nova({n}, {})", self.conv(x, &Str.com_opt(), None)?)
                        };
                        match r {
                            [b] => {
                                let y = self.expr(b, None)?;
                                if !matches!(y.t, Ex(_)) {
                                    return Err(format!("new {} com esses argumentos", t.nome));
                                }
                                format!("{c}.com_causa({})", self.dono(y))
                            }
                            _ => c,
                        }
                    }
                    _ => return Err(format!("new {} com esses argumentos", t.nome)),
                },
                Ex(f),
            ));
        }
        if let Some(x) = self.novo_do_mundo(&f, args) {
            return x;
        }
        let item = |g: &Self, k: usize| -> Option<Ty> {
            match (t.args.get(k), esp.map(Ty::sem_opt)) {
                (Some(x), _) => g.p.tipo(g.i, x).ok(),
                (_, Some(L(_, a))) => a.get(k).cloned(),
                _ => None,
            }
        };
        Ok(match (f.strip_prefix("java.").unwrap_or(&f), args) {
            ("net.minecraft.client.KeyMapping.Category", [a]) => v(self.como(a, &L("Id", vec![]))?, L("Categoria", vec![])),
            ("net.minecraft.client.KeyMapping", [a, r @ .., E::Int(k), b]) if r.len() < 2 => {
                let mouse = match r {
                    [] => false,
                    [E::Campo(t, n)] if self.nome_tipo(t).is_some_and(|t| self.p.fqn_lib(self.i, &t) == "com.mojang.blaze3d.platform.InputConstants.Type") && ["KEYBOARD", "MOUSE"].contains(&n.as_str()) => n == "MOUSE",
                    _ => return Err("new KeyMapping com esses argumentos".into()),
                };
                if !self.p.atual {
                    return Err("número de tecla de antes do Minecraft 26.3".into());
                }
                self.p.jogo.set(true);
                let k = if mouse { Some(botao(*k)) } else { tecla(*k) }.ok_or_else(|| format!("tecla de número {k}"))?;
                v(format!("Atalho::novo({}, {k:?}, {})", self.txt(a)?, self.como(b, &L("Categoria", vec![]))?), L("Atalho", vec![]))
            }
            ("util.ArrayList" | "util.HashSet" | "util.LinkedHashSet" | "util.TreeSet", a) if a.len() < 2 => {
                let x = item(self, 0).map(|x| if let L("Real", a) = x { a[0].clone() } else { x });
                let e = x.clone().map(|x| L("Lista", vec![x]));
                let (c, x) = match a {
                    [a] if { self.so_le = true; !self.expr(a, e.as_ref())?.t.num() } => self.itens_de(a, e.as_ref())?,
                    _ => {
                        let c = match a {
                            [a] if !matches!(a, E::Int(0..)) => {
                                let a = self.como(a, &I32)?;
                                self.falha(format!("capacidade({a}, {:?})", if f.ends_with("ArrayList") { "Illegal Capacity" } else { "Illegal initial capacity" }))
                            }
                            _ => "vec![]".into(),
                        };
                        (c, x.ok_or_else(|| format!("new {} sem dizer o tipo", t.nome))?)
                    }
                };
                let (c, x) = match x {
                    F32 | F64 if !f.ends_with("ArrayList") => (if c == "vec![]" { c } else { format!("{c}.into_iter().map(Real).collect::<Vec<_>>()") }, chave(vec![x]).remove(0)),
                    x => (c, x),
                };
                let r = self.p.rs(&x);
                match f.as_str() {
                    "java.util.ArrayList" => v(format!("Lista::<{r}>::nova({c})"), L("Lista", vec![x])),
                    "java.util.TreeSet" => v(format!("Conjunto::<{r}>::ordenado({c})"), L("Conjunto", vec![x])),
                    _ => v(format!("Conjunto::<{r}>::novo({c})"), L("Conjunto", vec![x])),
                }
            }
            ("util.HashMap" | "util.LinkedHashMap" | "util.concurrent.ConcurrentHashMap" | "util.TreeMap" | "util.EnumMap", [a]) if !matches!(a, E::Int(0..) | E::ClasseDe(_)) => {
                let alvo = item(self, 0).zip(item(self, 1)).map(|(a, b)| L("Mapa", vec![a, b]));
                let (c, k, w) = self.pares_de(a, alvo.as_ref())?;
                v(format!("Mapa::{}({c})", self.ordem_do_mapa(&f, &k)?), L("Mapa", vec![k, w]))
            }
            ("util.HashMap" | "util.LinkedHashMap" | "util.concurrent.ConcurrentHashMap" | "util.TreeMap" | "util.EnumMap", a) if a.is_empty() || !f.ends_with("TreeMap") => {
                if a.len() > 1 {
                    return Err(format!("new {} com esses argumentos", t.nome));
                }
                let (a, b) = (item(self, 0), item(self, 1));
                let (a, b) = a.zip(b).ok_or_else(|| format!("new {} sem dizer o tipo", t.nome))?;
                let a = chave(vec![a]).remove(0);
                v(format!("Mapa::<{}, {}>::{}(vec![])", self.p.rs(&a), self.p.rs(&b), self.ordem_do_mapa(&f, &a)?), L("Mapa", vec![a, b]))
            }
            ("util.ArrayDeque" | "util.concurrent.ConcurrentLinkedQueue" | "util.concurrent.ConcurrentLinkedDeque" | "util.concurrent.CopyOnWriteArrayList", [] | [E::Int(0..)]) => {
                let x = item(self, 0).ok_or_else(|| format!("new {} sem dizer o tipo", t.nome))?;
                v(format!("Lista::<{}>::nova(vec![])", self.p.rs(&x)), L(if f.ends_with("CopyOnWriteArrayList") { "Lista" } else { "Fila_" }, vec![x]))
            }
            ("util.concurrent.atomic.AtomicInteger" | "util.concurrent.atomic.AtomicLong" | "util.concurrent.atomic.AtomicBoolean", a) if a.len() < 2 => {
                let x = if f.ends_with("Integer") { I32 } else if f.ends_with("Long") { I64 } else { Bool };
                let a = match a {
                    [a] => self.como(a, &x)?,
                    _ if x == Bool => "false".into(),
                    _ => "0".into(),
                };
                v(format!("Atomo::<{}>::novo({a})", self.p.rs(&x)), L("Atomo", vec![x]))
            }
            ("util.zip.ZipFile", [a]) => {
                self.p.pacotes.set(true);
                let y = self.expr(a, None)?;
                let y = self.cheio(y);
                if !matches!(y.t, L("Arquivo", _)) {
                    return Err("new ZipFile com esses argumentos".into());
                }
                let y = self.refe(y);
                v(self.falha(format!("Zip::abre({y})")), L("Zip", vec![]))
            }
            ("lang.ProcessBuilder", a) if !a.is_empty() => {
                let c = if a.len() == 1 && { self.so_le = true; self.expr(&a[0], None)?.t != Str } {
                    let (c, x) = self.itens_de(&a[0], None)?;
                    if x != Str {
                        return Err("new ProcessBuilder com esses argumentos".into());
                    }
                    c
                } else {
                    format!("vec![{}]", a.iter().map(|a| self.como(a, &Str)).collect::<R<Vec<_>>>()?.join(", "))
                };
                v(format!("Chamada::nova({c})"), L("Chamada", vec![]))
            }
            ("io.ByteArrayInputStream", [a]) => v(format!("Entrada::de(u8s(&{}))", self.como(a, &Vet(Box::new(I8)))?), L("Entrada", vec![])),
            ("util.zip.ZipInputStream" | "util.jar.Manifest", [a]) => {
                self.p.pacotes.set(true);
                let a = self.como(a, &L("Entrada", vec![]))?;
                let (m, t) = if f.ends_with("Manifest") { ("Manifesto::le", "Manifesto") } else { ("ZipFluxo::novo", "ZipFluxo") };
                v(self.falha(format!("{m}(&{a})")), L(t, vec![]))
            }
            ("com.electronwill.nightconfig.toml.TomlParser", []) => {
                self.p.pacotes.set(true);
                v("()", L("LeitorToml", vec![]))
            }
            ("lang.Object", []) => v("(Rc::new(Solto(0)) as Rc<dyn Objeto>)", self.p.tipo(self.i, t)?),
            ("io.StringReader", [a]) => v(self.como(a, &Str)?, L("Leitor", vec![])),
            ("com.google.gson.internal.LazilyParsedNumber", [a]) => v(format!("Numero::Lido({})", self.como(a, &Str)?), L("Numero", vec![])),
            ("com.google.gson.Gson" | "com.google.gson.GsonBuilder", []) => {
                self.p.pacotes.set(true);
                v("Gson { bonito: false }", L("Gson", vec![]))
            }
            // o nome da textura só aparece no registro do jogo
            ("net.minecraft.client.renderer.texture.ExternalTextureProvider", [a]) => v(self.como(a, &L("Recursos", vec![]))?, L("Textura", vec![])),
            ("net.minecraft.client.renderer.texture.DynamicTexture", [E::Lambda(..) | E::Ref(..), a]) => v(self.como(a, &L("Imagem", vec![]))?, L("Textura", vec![])),
            ("net.minecraft.client.gui.components.toasts.SystemToast.SystemToastId", []) => v("()", L("IdAviso", vec![])),
            ("net.minecraft.client.gui.components.EditBox", [_, r @ .., m]) if r.len() == 4 => {
                self.p.jogo.set(true);
                let (r, m) = (self.inteiros(r)?, self.como(m, &L("Componente", vec![]))?);
                v(format!("Campo::novo({r}, {m})"), L("Campo", vec![]))
            }
            ("util.Random", []) => v("Sorte::nova(agora_em_nanos())", L("Sorte", vec![])),
            ("util.Random", [a]) => v(format!("Sorte::nova({})", self.como(a, &I64)?), L("Sorte", vec![])),
            ("lang.StringBuilder", []) => v("Montador::default()", L("Montador", vec![])),
            ("lang.StringBuilder", [a]) if !matches!(a, E::Int(_)) => v(format!("Montador::novo({})", self.txt(a)?), L("Montador", vec![])),
            ("lang.String", [a, c]) => {
                self.utf8(std::slice::from_ref(c))?;
                v(format!("de_utf8(&{})", self.como(a, &Vet(Box::new(I8)))?), Str)
            }
            ("security.DigestInputStream", [a, b]) => {
                let (a, b) = (self.como(a, &L("Entrada", vec![]))?, self.como(b, &L("Soma", vec![]))?);
                v(format!("{a}.com_soma({b})"), L("Entrada", vec![]))
            }
            _ => return Err(format!("usa new {}{}", t.nome, self.p.origem(self.i, &t.nome))),
        })
    }

    // ---- comandos ----

    fn corpo(&mut self, m: usize, me: &Metodo, ps: &[Ty], r: &Ty) -> R<()> {
        let c = me.corpo.clone().ok_or("método sem corpo")?;
        self.corpo = format!("{c:?}");
        for (k, (((j, n), t), rust)) in me.params.iter().zip(ps).zip(nomes_dos_params(me)).enumerate() {
            let vaga = format!("{}#{m}:p{k}", self.i);
            self.escopos[0].insert(n.clone(), Local { rust, t: t.clone(), vaga, java: Some(j.clone()), achada: false });
        }
        self.escopos.push(HashMap::new());
        self.volta = Some(r.clone());
        self.vaga_volta = Some(format!("{}:r", self.chave));
        if me.nome.is_empty() {
            self.este_t = Cls(self.i);
            return self.construtor(&c);
        }
        self.lista(&c)?;
        if *r == Nada {
            if self.p.lancam.contains(&self.chave) {
                self.l("Ok(())");
            }
        } else if !matches!(c.last(), Some(S::Volta(_) | S::Lanca(_))) {
            self.l("unreachable!()");
        }
        Ok(())
    }
    fn fim(&mut self, x: &str) {
        let s = if self.p.lancam.contains(&self.chave) { format!("Ok({x})") } else { x.into() };
        self.l(s);
    }
    fn construtor(&mut self, c: &[S]) -> R<()> {
        let i = self.i;
        if let Some(S::Expr(E::Ctor(false, a))) = c.first() {
            let x = self.do_mod(i, None, "", a)?;
            if c.len() > 1 {
                return Err("construtor que chama outro e continua".into());
            }
            self.fim(&x.c);
            return Ok(());
        }
        self.pre = Some(HashSet::new());
        // os valores que vão para o construtor da mãe são calculados antes de tudo
        let antes = c.iter().position(|s| matches!(s, S::Expr(E::Ctor(true, _)))).filter(|k| c[..*k].iter().all(|s| matches!(s, S::Local(..)))).unwrap_or(0);
        self.lista(&c[..antes])?;
        let c = &c[antes..];
        let sup = match c.first() {
            Some(S::Expr(E::Ctor(true, a))) => Some(a.clone()),
            _ => None,
        };
        if self.p.cs[i].excecao {
            let m = self.p.cs[i].c.mae.clone().ok_or("exceção sem mãe")?;
            let x = self.novo_obj(&m, &sup.clone().unwrap_or_default(), None)?;
            if c.len() > sup.is_some() as usize {
                return Err("exceção com código no construtor".into());
            }
            let f = self.p.cs[i].fqn.clone();
            self.fim(&format!("{}.filha({f:?})", x.c));
            return Ok(());
        }
        let raiz = self.p.cs[i].raiz;
        match (raiz, sup.as_deref().unwrap_or_default()) {
            (Some("Tela"), [t]) => {
                let t = self.como(t, &L("Componente", vec![]))?;
                self.l(format!("let mae_ = TelaBase::nova({t});"));
            }
            (Some("Peca"), [r @ .., t]) if r.len() == 4 => {
                let (r, t) = (self.inteiros(r)?, self.como(t, &L("Componente", vec![]))?);
                self.l(format!("let mae_ = PecaBase::nova({r}, {t});"));
            }
            (Some("Item"), [p]) => {
                let p = self.como(p, &L("Props", vec![]))?;
                self.l(format!("let mae_ = ItemBase::nova({p});"));
            }
            (Some("Linha"), []) => self.l("let mae_ = LinhaBase::default();"),
            (Some("Rolo"), [_, r @ ..]) if r.len() == 4 => {
                let r = self.inteiros(r)?;
                self.l(format!("let mae_ = RoloBase::nova({r});"));
            }
            (None, []) => {}
            _ => return Err("super com argumentos".into()),
        }
        let c = &c[sup.is_some() as usize..];
        let campos = self.p.campos(i);
        // o valor inicial de cada campo vem antes do código do construtor
        let mut c: Vec<S> = c.to_vec();
        let iniciais: Vec<S> = campos.iter().filter_map(|f| Some(S::Expr(E::Atrib("=".into(), Box::new(E::Campo(Box::new(E::Este), f.nome.clone())), Box::new(f.valor.clone()?))))).collect();
        let quantos = iniciais.len();
        c.splice(0..0, iniciais);
        let alvo = |s: &S| match s {
            S::Expr(E::Atrib(o, a, b)) if o == "=" => match &**a {
                E::Campo(t, n) if **t == E::Este => Some((n.clone(), (**b).clone())),
                E::Nome(n) if campos.iter().any(|f| f.nome == *n) => Some((n.clone(), (**b).clone())),
                _ => None,
            },
            _ => None,
        };
        // um parâmetro ou variável com o nome do campo fica na frente dele
        let mut locais: HashSet<&str> = self.escopos[0].keys().map(String::as_str).collect();
        let alvos: Vec<_> = c.iter().map(|s| {
            if let S::Local(_, n, _) = s {
                locais.insert(n);
            }
            alvo(s).filter(|_| !matches!(s, S::Expr(E::Atrib(_, a, _)) if matches!(&**a, E::Nome(n) if locais.contains(n.as_str()))))
        }).collect();
        let mut corte = alvos.iter().rposition(|a| a.is_some()).map_or(0, |x| x + 1);
        for (k, (s, a)) in c.iter().zip(alvos).take(corte).enumerate() {
            let (o, ident, tenta, lacos, escopos) = (self.o.len(), self.ident, self.tenta.len(), self.lacos.len(), self.escopos.len());
            let r = self.sem_params(k < quantos, |g| match a {
                Some((n, e)) => {
                    let f = campos.iter().find(|f| f.nome == n).ok_or_else(|| format!("não achei o campo {n}"))?;
                    g.preenche(f, &e)
                }
                None => g.comando(s),
            });
            match r {
                Err(m) if m == ANTES => {
                    // daqui em diante o objeto já existe, e os campos que faltam começam vazios
                    self.o.truncate(o);
                    self.ident = ident;
                    self.tenta.truncate(tenta);
                    self.lacos.truncate(lacos);
                    self.escopos.truncate(escopos);
                    for f in campos.iter().filter(|f| f.fim && !self.pre.as_ref().is_some_and(|p| p.contains(&f.nome))) {
                        self.p.mudou |= self.p.tardios.insert(format!("{i}.{}", f.nome));
                    }
                    corte = k;
                    break;
                }
                r => r?,
            }
        }
        let campos = self.p.campos(i);
        let feitos = self.pre.take().unwrap_or_default();
        let mut o: Vec<String> = raiz.map(|_| "mae_".to_string()).into_iter().collect();
        for f in &campos {
            let n = cobra(&f.nome);
            let l = format!("f_{}", n.trim_start_matches("r#"));
            let t = self.p.campo_ty(i, f)?;
            let x = if feitos.contains(&f.nome) {
                l
            } else if f.fim {
                return Err(format!("não sei onde {} é preenchido", f.nome));
            } else if t.num() {
                format!("0 as {}", self.p.rs(&t))
            } else if t == Bool {
                "false".into()
            } else {
                self.p.anula(&format!("{i}.{}", f.nome));
                "None".into()
            };
            o.push(if f.fim { format!("{n}: {x}") } else { format!("{n}: RefCell::new({x})") });
        }
        let eu = if self.p.cs[i].c.especie == Especie::Enum { format!("{}Dados", self.p.cs[i].rust) } else { "Self".into() };
        let x = if self.p.metodo_igual(i).is_some() { format!("Rc::new_cyclic(|eu_| {eu} {{ eu_: eu_.clone(), {} }})", o.join(", ")) } else { format!("Rc::new({eu} {{ {} }})", o.join(", ")) };
        if corte == c.len() {
            self.fim(&x);
            return Ok(());
        }
        self.l(format!("let este = {x};"));
        self.este = "este".into();
        self.volta = Some(Nada);
        if self.corpo.contains("Volta(None)") {
            return Err("construtor que volta no meio".into());
        }
        for (k, s) in c.iter().enumerate().skip(corte) {
            self.sem_params(k < quantos, |g| g.comando(s))?;
        }
        self.fim("este");
        Ok(())
    }
    /// O valor inicial de um campo não vê os parâmetros do construtor.
    fn sem_params(&mut self, sem: bool, f: impl FnOnce(&mut Self) -> R<()>) -> R<()> {
        let e = sem.then(|| std::mem::replace(&mut self.escopos, vec![HashMap::new()]));
        let r = f(self);
        if let Some(e) = e {
            self.escopos = e;
        }
        r
    }
    fn preenche(&mut self, f: &Campo, e: &E) -> R<()> {
        let t = self.p.campo_ty(self.i, f)?;
        let x = self.expr(e, Some(&t))?;
        let x = self.conv(x, &t, Some(&format!("{}.{}", self.i, f.nome)))?;
        let n = cobra(&f.nome);
        self.l(format!("let f_{}: {} = {x};", n.trim_start_matches("r#"), self.p.rs(&t)));
        self.pre.as_mut().ok_or("campo depois do objeto pronto")?.insert(f.nome.clone());
        Ok(())
    }

    fn lista(&mut self, c: &[S]) -> R<()> {
        c.iter().try_for_each(|s| self.comando(s))
    }
    /// O corpo de um `if` ou laço, sem as chaves.
    fn miolo(&mut self, s: &S) -> R<()> {
        self.dentro(|g| if let S::Bloco(b) = s { g.lista(b) } else { g.comando(s) })
    }
    fn laco(&mut self, s: &S, cab: &str, passo: Option<&[E]>) -> R<()> {
        let d = format!("{s:?}");
        let java = self.rotulo.take();
        let q = self.novo_rot("laco");
        let sai = d.contains("Quebra(") || d.contains("Segue(");
        let volta = passo.filter(|_| d.contains("Segue(")).map(|_| self.novo_rot("passo"));
        self.l(format!("{}{cab} {{", if sai { format!("{q}: ") } else { String::new() }));
        self.lacos.push(Laco { java, segue: volta.as_ref().map_or(format!("continue {q}"), |p| format!("break {p}")), quebra: q });
        if let Some(p) = &volta {
            self.ident += 1;
            self.l(format!("{p}: {{"));
        }
        let r = self.miolo(s);
        if volta.is_some() {
            self.l("}");
            self.ident -= 1;
        }
        self.lacos.pop();
        r?;
        for e in passo.unwrap_or_default() {
            self.ident += 1;
            let r = self.comando(&S::Expr(e.clone()));
            self.ident -= 1;
            r?;
        }
        self.l("}");
        Ok(())
    }

    fn comando(&mut self, s: &S) -> R<()> {
        match s {
            S::Bloco(_) => {
                self.l("{");
                self.miolo(s)?;
                self.l("}");
            }
            S::Fora(m) => return Err(m.clone()),
            S::Local(t, n, None) if t.nome == "Object" && um_so_cast(&self.corpo, n).is_some_and(|x| x.nome != "Object") => {
                return self.comando(&S::Local(um_so_cast(&self.corpo, n).unwrap(), n.clone(), None));
            }
            S::Local(t, n, e) => {
                let base = if t.nome == "var" {
                    let e = e.as_ref().ok_or("var sem valor")?;
                    self.expr(e, None)?.t
                } else {
                    self.p.tipo(self.i, t)?
                };
                // o valor é lido antes de o nome novo existir
                let k = self.vistos.get(n).copied().unwrap_or(0) + 1;
                let vaga = format!("{}:{n}{k}", self.chave);
                if em_caixa(t) {
                    self.p.caixas.insert(vaga.clone());
                }
                let ty = self.p.com_vaga(base.clone(), &vaga);
                let x = match e {
                    Some(e) => {
                        let x = self.expr(e, Some(&ty))?;
                        let x = self.fecha(x);
                        if matches!(x.t, Opt(_)) && !matches!(ty, Opt(_)) && self.p.aceita_nulo(&vaga, &ty) {
                            self.p.anula(&vaga);
                        }
                        Some(self.conv(x, &ty, Some(&vaga))?)
                    }
                    None => None,
                };
                let m = if muda(&self.corpo, n) { "mut " } else { "" };
                if self.vistos.get(n).copied().unwrap_or(0) + 1 != k {
                    return Err(format!("nome {n} repetido"));
                }
                let (r, ty, _) = self.declara(n, base);
                self.anota(n, t);
                let tipo = ty.clone();
                let ty = self.p.rs(&ty);
                self.l(match x {
                    Some(x) => format!("let {m}{r}: {ty} = {x};"),
                    // o Rust não segue o valor dado dentro de um `try`
                    None if (tipo.num() || tipo == Bool) && self.corpo.contains("Tenta(") => format!("let mut {r}: {ty} = {};", if tipo == Bool { "false".into() } else { format!("0 as {ty}") }),
                    None => format!("let {m}{r}: {ty};"),
                });
            }
            S::Expr(e) => {
                let c = match e {
                    E::Atrib(o, a, b) => self.atrib(o, a, b)?.0,
                    E::Un(o, a) | E::Pos(o, a) if o == "++" || o == "--" => self.atrib(if o == "++" { "+=" } else { "-=" }, a, &E::Int(1))?.0,
                    E::Chama(..) | E::Novo(..) => {
                        let x = self.expr(e, None)?;
                        // o valor de uma variável, sozinho, sairia dela
                        if x.lugar { format!("let _ = &{}", x.c) } else { self.fecha(x).c }
                    }
                    _ => return Err("comando que não conheço".into()),
                };
                self.l(format!("{c};"));
            }
            S::Se(c, a, b) => {
                let c = self.cond(c)?;
                self.l(format!("if {c} {{"));
                self.miolo(a)?;
                if let Some(b) = b {
                    self.l("} else {");
                    self.miolo(b)?;
                }
                self.l("}");
            }
            S::Enquanto(c, s) => {
                let c = self.cond(c)?;
                self.laco(s, &if c == "true" { "loop".into() } else { format!("while {c}") }, None)?;
            }
            S::Faz(..) => return Err("do ... while".into()),
            S::Para(a, c, u, s) => {
                self.l("{");
                self.dentro(|g| {
                    let r = g.rotulo.take();
                    g.lista(a)?;
                    g.rotulo = r;
                    let c = c.as_ref().map(|c| g.cond(c)).transpose()?;
                    g.laco(s, &c.map_or("loop".into(), |c| format!("while {c}")), Some(u))
                })?;
                self.l("}");
            }
            S::Cada(t, n, e, s) => {
                let (c, i) = self.itens(e)?;
                // o laço lê cada lugar do vetor na hora, e vê o que mudou no caminho
                let c = c.strip_suffix(".do_vetor()").map_or(c.clone(), |x| format!("{x}.vivos()"));
                let j = t;
                let t = if t.nome == "var" { i.clone() } else { self.p.tipo(self.i, t)? };
                if t != i {
                    return Err(format!("laço de {} sobre itens {}", self.p.nome(&t), self.p.nome(&i)));
                }
                self.escopos.push(HashMap::new());
                let m = if muda(&self.corpo, n) { "mut " } else { "" };
                let (r, t, _) = self.declara(n, t);
                self.anota(n, j);
                let c = if matches!(t, Opt(_)) { format!("{c}.into_iter().map(Some)") } else { c };
                let x = self.laco(s, &format!("for {m}{r} in {c}"), None);
                self.escopos.pop();
                x?;
            }
            S::Rotulo(n, s) => {
                if !matches!(**s, S::Enquanto(..) | S::Para(..) | S::Cada(..)) {
                    return Err("rótulo fora de um laço".into());
                }
                self.rotulo = Some(n.clone());
                self.comando(s)?;
            }
            S::Quebra(r) | S::Segue(r) => {
                let quebra = matches!(s, S::Quebra(_));
                let l = match r {
                    Some(r) => self.lacos.iter().rev().find(|l| l.java.as_ref() == Some(r)),
                    None if quebra => self.lacos.last(),
                    None => self.lacos.iter().rev().find(|l| !l.segue.is_empty()),
                };
                let l = l.ok_or("break ou continue sem laço")?;
                let c = if quebra { format!("break {};", l.quebra) } else { format!("{};", l.segue) };
                self.l(c);
            }
            S::Volta(e) => {
                let metodo = self.fecho == 0;
                let c = match e {
                    None => {
                        if self.volta.is_none() {
                            self.volta = Some(Nada);
                        }
                        "()".to_string()
                    }
                    Some(e) => {
                        let t = self.volta.clone();
                        self.volta_super = matches!(e, E::Chama(Some(a), ..) if **a == E::Nome("super".into()));
                        let x = self.expr(e, t.as_ref());
                        self.volta_super = false;
                        let x = x?;
                        let x = self.fecha(x);
                        let g = self.vaga_volta.clone();
                        match t {
                            Some(t) => self.conv(x, &t, g.as_deref())?,
                            None => {
                                self.volta = Some(x.t.clone());
                                self.dono(x)
                            }
                        }
                    }
                };
                self.l(if !metodo || self.p.lancam.contains(&self.chave) { format!("return Ok({c});") } else { format!("return {c};") });
            }
            S::Rende(e) => return self.comando(&S::Expr(e.clone())),
            S::Lanca(e) => {
                let x = self.expr(e, None)?;
                let x = self.cheio(x);
                if !matches!(x.t, Ex(_)) {
                    return Err("lança algo que não é exceção conhecida".into());
                }
                let x = self.dono(x);
                let c = self.lanca(&x);
                self.l(c);
            }
            S::Escolhe(e, cs) => {
                self.escolhe(e, cs, None)?;
            }
            S::Tenta(rec, c, pegas, fim) => {
                if let Some(f) = fim {
                    let d = format!("{c:?}{pegas:?}");
                    if ["Volta(", "Quebra(", "Segue("].iter().any(|x| d.contains(x)) {
                        return Err("finally com return, break ou continue no meio".into());
                    }
                    let l = self.novo_rot("tenta");
                    self.l("{");
                    self.ident += 1;
                    self.l(format!("let feito: J<()> = {l}: {{"));
                    self.tenta.push(Some(l));
                    let r = self.dentro(|g| g.comando(&S::Tenta(rec.clone(), c.clone(), pegas.clone(), None)));
                    self.tenta.pop();
                    r?;
                    self.l("    Ok(())");
                    self.l("};");
                    self.comando(&S::Bloco(f.clone()))?;
                    self.l("if let Err(erro) = feito {");
                    let x = self.lanca("erro");
                    self.l(format!("    {x}"));
                    self.l("}");
                    self.ident -= 1;
                    self.l("}");
                    return Ok(());
                }
                for s in rec {
                    let S::Expr(E::Nome(n)) = s else { continue };
                    let x = self.expr(&E::Nome(n.clone()), None)?;
                    if !matches!(x.t.sem_opt(), L("Imagem" | "Zip" | "ZipFluxo" | "Recursos", _)) {
                        return Err(format!("try com {n}, que já existia e precisa ser fechado no fim"));
                    }
                }
                let rec: &Vec<S> = &rec.iter().filter(|s| !matches!(s, S::Expr(_))).cloned().collect();
                let do_mod = |g: &Self, s: &S| matches!(s, S::Local(t, _, _) if g.p.acha(g.i, &t.nome).is_some());
                if rec.iter().any(|s| do_mod(self, s)) {
                    return Err("try com um recurso do mod, que precisa do close() dele no fim".into());
                }
                if pegas.is_empty() {
                    self.l("{");
                    self.dentro(|g| {
                        g.lista(rec)?;
                        g.lista(c)
                    })?;
                    self.l("}");
                    return Ok(());
                }
                // quem chega ao fim do try pula os catch: assim o Rust vê que uma variável recebeu valor
                let (l, fim) = (self.novo_rot("tenta"), self.novo_rot("fim"));
                self.l(format!("{fim}: {{"));
                self.ident += 1;
                self.l(format!("let feito: J<()> = {l}: {{"));
                self.tenta.push(Some(l));
                let r = self.dentro(|g| {
                    g.lista(rec)?;
                    g.lista(c)
                });
                self.tenta.pop();
                r?;
                self.l(format!("    break {fim};"));
                self.l("};");
                self.l("let Err(erro) = feito else { unreachable!() };");
                for (k, p) in pegas.iter().enumerate() {
                    let mut q = vec![];
                    let mut t = Nada;
                    for x in &p.tipos {
                        t = self.p.tipo(self.i, x)?;
                        let Ex(f) = &t else { return Err(format!("catch de {}", x.nome)) };
                        q.push(format!("erro.eh({f:?})"));
                    }
                    self.l(format!("    {}if {} {{", if k > 0 { "} else " } else { "" }, q.join(" || ")));
                    self.ident += 1;
                    let r = self.dentro(|g| {
                        let (n, _, _) = g.declara(&p.nome, t);
                        g.l(format!("let {n} = erro.clone();"));
                        g.lista(&p.corpo)
                    });
                    self.ident -= 1;
                    r?;
                }
                self.l("    } else {");
                self.ident += 2;
                let x = self.lanca("erro");
                self.l(x);
                self.ident -= 2;
                self.l("    }");
                self.ident -= 1;
                self.l("}");
            }
        }
        Ok(())
    }

    /// `switch`. Com `valor`, é uma expressão e devolve o valor dela.
    /// `switch` que testa o tipo do valor: vira uma fila de `if`, na ordem dos casos.
    fn padroes(&mut self, cs: &[&Caso], r: &mut Option<Ty>, valor: bool) -> R<()> {
        let Some((c, resto)) = cs.split_first() else {
            if valor {
                self.l("unreachable!()");
            }
            return Ok(());
        };
        let corpo = |g: &mut Self| -> R<()> {
            if !valor {
                return match &c.corpo[..] {
                    [S::Rende(e)] => g.comando(&S::Expr(e.clone())),
                    c => g.lista(c),
                };
            }
            let Some((S::Rende(e), antes)) = c.corpo.split_last() else {
                return if matches!(c.corpo.last(), Some(S::Lanca(_))) { g.lista(&c.corpo) } else { Err("switch com valor no meio do código".into()) };
            };
            g.lista(antes)?;
            let x = g.expr(e, r.as_ref())?;
            let x = g.fecha(x);
            if x.t == Nulo && r.is_none() {
                return Err("switch que começa por null".into());
            }
            let t = r.get_or_insert_with(|| x.t.clone()).clone();
            let x = g.conv(x, &t, None)?;
            g.l(x);
            Ok(())
        };
        if c.padrao {
            return self.dentro(corpo);
        }
        let [rotulo] = &c.rotulos[..] else { return Err("case com mais de um tipo".into()) };
        self.dentro(|g| {
            let cond = g.cond(rotulo)?;
            g.l(format!("if {cond} {{"));
            g.dentro(corpo)?;
            g.l("} else {");
            Ok(())
        })?;
        // todos na mesma margem: descer a cada caso faria um arquivo enorme
        self.padroes(resto, r, valor)?;
        self.ident += 1;
        self.l("}");
        self.ident -= 1;
        Ok(())
    }
    fn escolhe(&mut self, e: &E, cs: &[Caso], valor: Option<Option<&Ty>>) -> R<Option<V>> {
        if cs.iter().flat_map(|c| &c.rotulos).any(|x| matches!(x, E::Eh(..) | E::Abre(..)) || matches!(x, E::Bin(_, a, _) if matches!(**a, E::Eh(..) | E::Abre(..)))) {
            if cs.iter().any(|c| c.rotulos.contains(&E::Nulo)) {
                return Err("switch pelo tipo com case null".into());
            }
            if cs.iter().any(|c| !c.seta || format!("{:?}", c.corpo).contains("Quebra(None)")) {
                return Err("switch pelo tipo com break".into());
            }
            let x = self.expr(e, None)?;
            let x = self.cheio(x);
            let (t, c) = (x.t.clone(), self.dono(x));
            let fora = std::mem::take(&mut self.o);
            let mut r = valor.flatten().cloned();
            self.rot += 1;
            let n = format!("escolhido_{}_", self.rot);
            self.escopos.push(HashMap::from([(DO_SWITCH.to_string(), Local { rust: n.clone(), t: t.clone(), vaga: String::new(), java: None, achada: false })]));
            let ordem: Vec<&Caso> = cs.iter().filter(|c| !c.padrao).chain(cs.iter().filter(|c| c.padrao)).collect();
            let res = self.padroes(&ordem, &mut r, valor.is_some());
            self.escopos.pop();
            let o = std::mem::replace(&mut self.o, fora);
            res?;
            let m = format!("{{\n{}let {n}: {} = {c};\n{o}{}}}", "    ".repeat(self.ident + 1), self.p.rs(&t), "    ".repeat(self.ident));
            return if valor.is_some() { Ok(Some(v(m, r.ok_or("switch sem valor")?))) } else { self.l(m); Ok(None) };
        }
        let x = self.expr(e, None)?;
        let x = self.cheio(x);
        let t = x.t.clone();
        let enu = if let Cls(i) = t { Some(i).filter(|_| self.eh_enum(&t)) } else { None };
        if enu.is_none() && !matches!(t, Str | I8 | I16 | U16 | I32) {
            return Err(format!("switch sobre {}", self.p.nome(&t)));
        }
        let alvo = if t == Str { format!("{}{}", x.c, if x.lit { "" } else { ".as_str()" }) } else { x.c };
        let mut bracos: Vec<(String, String)> = vec![];
        let mut r: Option<Ty> = valor.flatten().cloned();
        // um caso que dá null deixa o valor inteiro poder ser null
        let vazio = valor.is_some() && cs.iter().any(|c| matches!(c.corpo.last(), Some(S::Rende(E::Nulo))));
        r = r.map(|t| if vazio { t.com_opt() } else { t });
        let mut quebra = None;
        if valor.is_none() {
            let l = self.novo_rot("caso");
            quebra = Some(l.clone());
            // continue dentro do switch vale para o laço de fora
            self.lacos.push(Laco { java: self.rotulo.take(), quebra: l, segue: String::new() });
        }
        // default por último: no Rust, ele taparia os casos de baixo
        let ordem: Vec<&Caso> = cs.iter().filter(|c| !c.padrao).chain(cs.iter().filter(|c| c.padrao)).collect();
        for c in ordem {
            let mut ps = vec![];
            for p in &c.rotulos {
                ps.push(match (p, enu) {
                    (E::Nome(n), Some(i)) if self.p.cs[i].c.constantes.iter().any(|x| x.nome == *n) => format!("{}::{n}", self.p.cs[i].rust),
                    (E::Txt(s), _) if t == Str => format!("{s:?}"),
                    (E::Int(n), _) if t != Str && enu.is_none() => n.to_string(),
                    (E::Char(n), _) if t != Str && enu.is_none() => n.to_string(),
                    _ => return Err("case que não conheço".into()),
                });
            }
            let p = if c.padrao { "_".into() } else { ps.join(" | ") };
            let mut corpo = c.corpo.clone();
            if !c.seta && std::ptr::eq(c, &cs[cs.len() - 1]) == false && !matches!(corpo.last(), Some(S::Quebra(_) | S::Volta(_) | S::Lanca(_) | S::Segue(_) | S::Rende(_))) {
                return Err("case que continua no próximo".into());
            }
            if !c.seta && corpo.last() == Some(&S::Quebra(None)) {
                corpo.pop();
            }
            let fora = std::mem::take(&mut self.o);
            let res = self.dentro(|g| {
                g.ident += 1;
                let res = (|| {
                    if valor.is_none() {
                        return g.lista(&corpo);
                    }
                    let Some((S::Rende(e), antes)) = corpo.split_last() else {
                        return if matches!(corpo.last(), Some(S::Lanca(_))) { g.lista(&corpo) } else { Err("switch com valor no meio do código".into()) };
                    };
                    g.lista(antes)?;
                    let x = g.expr(e, r.as_ref())?;
                    let x = g.fecha(x);
                    if r.is_none() && vazio && x.t == Nulo {
                        r = cs.iter().filter_map(|c| match c.corpo.as_slice() {
                            [S::Rende(e)] if *e != E::Nulo => Some(g.expr(e, None).map(|x| x.t.com_opt())),
                            _ => None,
                        }).next().transpose()?;
                    }
                    let t = r.get_or_insert_with(|| if vazio { x.t.clone().com_opt() } else { x.t.clone() }).clone();
                    if t == Nulo {
                        return Err("switch que começa por null".into());
                    }
                    let x = g.conv(x, &t, None)?;
                    g.l(x);
                    Ok(())
                })();
                g.ident -= 1;
                res
            });
            let o = std::mem::replace(&mut self.o, fora);
            res?;
            bracos.push((p, o));
        }
        if quebra.is_some() {
            self.lacos.pop();
        }
        if !cs.iter().any(|c| c.padrao) {
            let todos = enu.is_some_and(|i| self.p.cs[i].c.constantes.iter().all(|k| cs.iter().any(|c| c.rotulos.contains(&E::Nome(k.nome.clone())))));
            if !todos {
                bracos.push(("_".into(), if valor.is_some() { return Err("switch sem todos os casos".into()) } else { String::new() }));
            }
        }
        let pad = "    ".repeat(self.ident + 1);
        let m = format!("match {alvo} {{\n{}{}}}", bracos.iter().map(|(p, o)| format!("{pad}{p} => {{\n{o}{pad}}}\n")).collect::<String>(), "    ".repeat(self.ident));
        if let Some(l) = quebra {
            if m.contains(&format!("break {l};")) {
                self.l(format!("{l}: {{ {m} }}"));
            } else {
                self.l(m);
            }
            return Ok(None);
        }
        let t = r.ok_or("switch sem valor")?;
        Ok(Some(v(m, t)))
    }
}

/// Nome da tecla pelo número que o Minecraft usa da 26.3 em diante, o do SDL.
/// O nome que o Minecraft 26.3 em diante dá à tecla de número `k`. As que ele chama por um nome que não
/// está aqui (multimídia, teclados especiais) devolvem `None`.
fn tecla(k: i64) -> Option<String> {
    const OUTRAS: &[&str] = &["enter", "escape", "backspace", "tab", "space", "minus", "equal", "left.bracket", "right.bracket", "backslash", "world.2", "semicolon", "apostrophe", "grave.accent", "comma", "period", "slash", "caps.lock"];
    const MEIO: &[&str] = &["print.screen", "scroll.lock", "pause", "insert", "home", "page.up", "delete", "end", "page.down", "right", "left", "down", "up", "num.lock", "keypad.divide", "keypad.multiply", "keypad.subtract", "keypad.add", "keypad.enter"];
    const FIM: &[&str] = &["keypad.period", "world.1", "application", "power", "keypad.equal"];
    const DOS_LADOS: &[&str] = &["left.control", "left.shift", "left.alt", "left.win", "right.control", "right.shift", "right.alt", "right.win"];
    let n = match k {
        0 => "unknown".into(),
        4..=29 => ((b'a' + (k - 4) as u8) as char).to_string(),
        30..=39 => ((k - 29) % 10).to_string(),
        40..=57 => OUTRAS[(k - 40) as usize].into(),
        58..=69 => format!("f{}", k - 57),
        70..=88 => MEIO[(k - 70) as usize].into(),
        89..=98 => format!("keypad.{}", (k - 88) % 10),
        99..=103 => FIM[(k - 99) as usize].into(),
        104..=115 => format!("f{}", k - 91),
        224..=231 => DOS_LADOS[(k - 224) as usize].into(),
        116..=129 | 133..=164 | 176..=221 | 257..=290 => return None,
        // o Minecraft também aceita um número sem tecla, e o nome fica assim
        _ => k.to_string(),
    };
    Some(format!("key.keyboard.{n}"))
}
fn botao(k: i64) -> String {
    let n = match k {
        1 => "left".into(),
        2 => "middle".into(),
        3 => "right".into(),
        _ => k.to_string(),
    };
    format!("key.mouse.{n}")
}
/// `<T> T load(Class<T> c)` que só devolve o primeiro serviço que o Java achar, com ou sem um registro no meio.
fn carrega_servico(m: &Metodo) -> bool {
    let ([(t, p)], Some(c)) = (m.params.as_slice(), &m.corpo) else { return false };
    let busca = |e: &E| {
        let E::Chama(Some(f), n, _) = e else { return false };
        let E::Chama(Some(l), ff, _) = &**f else { return false };
        matches!(n.as_str(), "orElseThrow" | "get") && ff == "findFirst" && **l == E::Chama(Some(Box::new(E::Nome("ServiceLoader".into()))), "load".into(), vec![E::Nome(p.clone())])
    };
    let registro = |s: &S| matches!(s, S::Expr(E::Chama(Some(_), n, _)) if ["trace", "debug", "info"].contains(&n.as_str()));
    t.nome == "Class"
        && match c.as_slice() {
            [S::Volta(Some(e))] => busca(e),
            [S::Local(_, x, Some(e)), r @ .., S::Volta(Some(E::Nome(y)))] => x == y && busca(e) && r.iter().all(registro),
            _ => false,
        }
}
fn maior(a: &Ty, b: &Ty) -> Ty {
    for t in [F64, F32, I64] {
        if *a == t || *b == t {
            return t;
        }
    }
    I32
}
