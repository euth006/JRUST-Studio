//! Lê o Java que o Vineflower escreve e devolve a árvore dele. O que não conhece vira erro com a linha.

use super::R;

#[derive(Clone, Debug, PartialEq)]
pub struct TipoJ {
    pub nome: String,
    pub args: Vec<TipoJ>,
    pub dims: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum E {
    Int(i64),
    Long(i64),
    Real(f64, bool),
    Char(u16),
    Txt(String),
    Bool(bool),
    Nulo,
    Este,
    /// `Fora.this`, numa classe interna.
    EsteDe(String),
    Nome(String),
    Campo(Box<E>, String),
    Chama(Option<Box<E>>, String, Vec<E>),
    /// `this(...)` ou `super(...)`
    Ctor(bool, Vec<E>),
    Novo(TipoJ, Vec<E>, bool),
    NovoVetor(TipoJ, Vec<E>, Option<Vec<E>>),
    Indice(Box<E>, Box<E>),
    Un(String, Box<E>),
    Pos(String, Box<E>),
    Bin(String, Box<E>, Box<E>),
    Atrib(String, Box<E>, Box<E>),
    Cond(Box<E>, Box<E>, Box<E>),
    Cast(TipoJ, Box<E>),
    Eh(Box<E>, TipoJ, Option<String>),
    /// `x instanceof Ponto(double a, var b)`
    Abre(Box<E>, TipoJ, Vec<(TipoJ, String)>),
    Lambda(Vec<String>, Box<S>),
    Ref(Box<E>, String),
    Switch(Box<E>, Vec<Caso>),
    ClasseDe(TipoJ),
}

/// `rotulos` vazio é o `default`. `seta` diz se é `case X ->`.
#[derive(Clone, Debug, PartialEq)]
pub struct Caso {
    pub rotulos: Vec<E>,
    pub padrao: bool,
    pub seta: bool,
    pub corpo: Vec<S>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pega {
    pub tipos: Vec<TipoJ>,
    pub nome: String,
    pub corpo: Vec<S>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum S {
    Bloco(Vec<S>),
    Local(TipoJ, String, Option<E>),
    Expr(E),
    Se(E, Box<S>, Option<Box<S>>),
    Enquanto(E, Box<S>),
    Faz(Box<S>, E),
    Para(Vec<S>, Option<E>, Vec<E>, Box<S>),
    Cada(TipoJ, String, E, Box<S>),
    Volta(Option<E>),
    Rende(E),
    Lanca(E),
    Quebra(Option<String>),
    Segue(Option<String>),
    Tenta(Vec<S>, Vec<S>, Vec<Pega>, Option<Vec<S>>),
    Escolhe(E, Vec<Caso>),
    Rotulo(String, Box<S>),
    /// Existe no Java, mas o tradutor não sabe levar.
    Fora(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Especie {
    Classe,
    Record,
    Enum,
    Interface,
}

#[derive(Clone, Debug)]
pub struct Campo {
    pub nome: String,
    pub tipo: TipoJ,
    pub valor: Option<E>,
    pub estatico: bool,
    pub fim: bool,
    /// O Gson não o guarda com o próprio nome: é `transient` ou tem anotação.
    pub fora_do_json: bool,
}

#[derive(Clone, Debug)]
pub struct Metodo {
    /// Vazio no construtor.
    pub nome: String,
    pub generico: bool,
    pub volta: TipoJ,
    pub params: Vec<(TipoJ, String)>,
    pub estatico: bool,
    pub privado: bool,
    /// O último parâmetro é `T...`.
    pub varia: bool,
    pub corpo: Option<Vec<S>>,
}
impl Metodo {
    /// O nome e os tipos dos parâmetros, que é o que separa um método dos outros da classe.
    pub fn quem(&self) -> String {
        format!("{}{:?}", self.nome, self.params.iter().map(|p| &p.0).collect::<Vec<_>>())
    }
}

#[derive(Clone, Debug)]
pub struct Classe {
    pub nome: String,
    pub especie: Especie,
    pub generica: bool,
    /// Os nomes entre `<` e `>`.
    pub parametros: Vec<String>,
    /// O `X` de `T extends X`, na ordem de `parametros`.
    pub limites: Vec<Option<TipoJ>>,
    pub mae: Option<TipoJ>,
    pub interfaces: Vec<TipoJ>,
    pub partes: Vec<(TipoJ, String)>,
    pub constantes: Vec<Constante>,
    pub campos: Vec<Campo>,
    pub metodos: Vec<Metodo>,
    pub internas: Vec<Classe>,
    pub bloco_estatico: bool,
    /// Quantos campos vêm antes do bloco `static`.
    pub campos_antes: usize,
    pub abstrata: bool,
    /// Classe de dentro sem `static`: guarda o objeto de fora.
    pub interna: bool,
    /// Tem a anotação `@Mod`: é por ela que o jogo começa o mod.
    pub entrada: bool,
    /// Os métodos com `@SubscribeEvent` de uma classe `@EventBusSubscriber`: o NeoForge os chama sozinho.
    pub ouvem: Vec<String>,
    /// O que as anotações do Mixin dizem, quando a classe é um `@Mixin`.
    pub mixin: Option<Box<Mixin>>,
}

/// `Mod.EventBusSubscriber` e `EventBusSubscriber` são a mesma anotação.
fn curta(n: &str) -> &str {
    n.rsplit('.').next().unwrap_or(n)
}
/// Anotação do Java, com os valores que o tradutor usa.
#[derive(Clone, Debug, PartialEq)]
pub struct Nota {
    pub nome: String,
    pub args: Vec<(String, Vec<Valor>)>,
}
impl Nota {
    /// Os valores de `n`; `@At("TAIL")` é o mesmo que `@At(value = "TAIL")`.
    pub fn valores(&self, n: &str) -> &[Valor] {
        self.args.iter().find(|a| a.0 == n).map_or(&[], |a| &a.1)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Valor {
    Txt(String),
    Classe(String),
    Num(i64),
    Nota(Nota),
    Outro,
}
#[derive(Clone, Debug, Default)]
pub struct Mixin {
    /// O que está escrito em `@Mixin(...)`.
    pub alvos: Vec<Valor>,
    /// As anotações de cada método, na ordem de `metodos`.
    pub metodos: Vec<Vec<Nota>>,
    /// Os campos com `@Shadow`, que são os do jogo.
    pub sombras: Vec<String>,
    /// `priority`: o de número menor entra primeiro. Sem ela, 1000.
    pub prioridade: Option<Valor>,
}

/// Constante de um enum.
#[derive(Clone, Debug)]
pub struct Constante {
    pub nome: String,
    pub args: Vec<E>,
    pub corpo: bool,
}

#[derive(Debug)]
pub struct Arquivo {
    pub pacote: String,
    pub imports: Vec<String>,
    /// As classes de fora, na ordem do arquivo.
    pub classes: Vec<Classe>,
}

#[derive(Clone, Debug, PartialEq)]
enum T {
    Id(String),
    Num(String),
    Char(u16),
    Txt(String),
    Op(&'static str),
    Fim,
}

const OPS: &[&str] = &[
    ">>>=", "<<=", ">>=", "...", "->", "::", "++", "--", "&&", "||", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "&=", "|=", "^=", "%=", "<<", "(", ")", "{", "}", "[", "]", ";", ",", ".", "@", "=", ">", "<", "!", "~", "?", ":", "+", "-", "*", "/", "&", "|", "^", "%",
];

/// O Java troca `\uXXXX` antes de ler qualquer coisa, até dentro de um comentário. Metade de um par fica
/// como está, para quem lê o texto juntar as duas.
fn troca_escapes(t: &str) -> Vec<char> {
    let c: Vec<char> = t.chars().collect();
    let (mut v, mut i) = (Vec::with_capacity(c.len()), 0);
    while i < c.len() {
        if c[i] != '\\' {
            v.push(c[i]);
            i += 1;
            continue;
        }
        let u = c[i + 1..].iter().take_while(|x| **x == 'u').count();
        let n = c.get(i + 1 + u..i + 5 + u).filter(|h| u > 0 && h.iter().all(char::is_ascii_hexdigit)).and_then(|h| u32::from_str_radix(&h.iter().collect::<String>(), 16).ok());
        if let Some(x) = n.and_then(char::from_u32) {
            v.push(x);
            i += 5 + u;
        } else {
            // a segunda barra de `\\` não começa um escape
            v.push('\\');
            v.extend(c.get(i + 1));
            i += 2;
        }
    }
    v
}

fn fichas(t: &str) -> R<Vec<(T, usize)>> {
    let c = troca_escapes(t);
    let (mut i, mut lin, mut v) = (0, 1, vec![]);
    while i < c.len() {
        let x = c[i];
        if x == '\n' {
            lin += 1;
        }
        if x.is_whitespace() {
            i += 1;
        } else if x == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if x == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') {
                lin += (c[i] == '\n') as usize;
                i += 1;
            }
            i += 2;
        } else if x.is_alphabetic() || x == '_' || x == '$' {
            let a = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '$') {
                i += 1;
            }
            v.push((T::Id(c[a..i].iter().collect()), lin));
        } else if x.is_ascii_digit() || (x == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let a = i;
            let hexa = x == '0' && matches!(c.get(i + 1), Some('x' | 'X'));
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_' || c[i] == '.' || (!hexa && matches!(c[i], '+' | '-') && matches!(c[i - 1], 'e' | 'E'))) {
                i += 1;
            }
            v.push((T::Num(c[a..i].iter().filter(|x| **x != '_').collect()), lin));
        } else if x == '"' && c.get(i + 1) == Some(&'"') && c.get(i + 2) == Some(&'"') {
            return Err(format!("linha {lin}: bloco de texto com três aspas"));
        } else if x == '"' || x == '\'' {
            i += 1;
            let mut u: Vec<u16> = vec![];
            while c.get(i).is_some_and(|y| *y != x) {
                if c[i] != '\\' {
                    u.extend(c[i].encode_utf16(&mut [0; 2]).iter());
                    i += 1;
                    continue;
                }
                i += 1;
                let y = *c.get(i).ok_or("texto sem fim")?;
                i += 1;
                u.push(match y {
                    'n' => 10,
                    't' => 9,
                    'r' => 13,
                    'b' => 8,
                    'f' => 12,
                    's' => 32,
                    'u' => {
                        while c.get(i) == Some(&'u') {
                            i += 1;
                        }
                        let h: String = c.iter().skip(i).take(4).collect();
                        i += 4;
                        u16::from_str_radix(&h, 16).map_err(|_| format!("linha {lin}: \\u inválido"))?
                    }
                    '0'..='7' => {
                        let mut n = y as u16 - 48;
                        let fim = i + 2;
                        while i < fim && n < 32 && c.get(i).is_some_and(|d| ('0'..='7').contains(d)) {
                            n = n * 8 + c[i] as u16 - 48;
                            i += 1;
                        }
                        n
                    }
                    o => o as u16,
                });
            }
            i += 1;
            v.push((if x == '"' { T::Txt(String::from_utf16(&u).map_err(|_| format!("linha {lin}: texto com meio caractere"))?) } else { T::Char(*u.first().ok_or("caractere vazio")?) }, lin));
        } else {
            let o = OPS.iter().find(|o| o.chars().enumerate().all(|(k, y)| c.get(i + k) == Some(&y))).ok_or_else(|| format!("linha {lin}: não conheço “{x}”"))?;
            i += o.len();
            v.push((T::Op(o), lin));
        }
    }
    v.push((T::Fim, lin));
    Ok(v)
}

/// Chamada que não existe no Java: confere que o objeto de um `synchronized` não é `null`.
pub const TRANCA: &str = "synchronized$";
/// O nome do bloco `static { }`, que o tradutor trata como um método que a classe chama ao carregar.
pub const BLOCO: &str = "static$";
/// Junta os métodos próprios das constantes num só, que escolhe pela constante. `false` se não dá no mesmo.
fn junta_proprios(c: &mut Classe, proprios: Vec<(String, Metodo)>) -> bool {
    for (k, m) in proprios {
        let tipos = |m: &Metodo| m.params.iter().map(|p| p.0.clone()).collect::<Vec<_>>();
        let Some(base) = c.metodos.iter_mut().find(|b| b.nome == m.nome && tipos(b) == tipos(&m) && !b.estatico && !b.privado) else { return false };
        if base.params != m.params || base.volta != m.volta {
            return false;
        }
        let feito = matches!(base.corpo.as_deref(), Some([S::Escolhe(E::Este, _)]));
        if !feito {
            let comum = base.corpo.take().map(|b| Caso { rotulos: vec![], padrao: true, seta: true, corpo: b });
            base.corpo = Some(vec![S::Escolhe(E::Este, comum.into_iter().collect())]);
        }
        let Some([S::Escolhe(_, cs)]) = base.corpo.as_deref_mut() else { return false };
        cs.insert(0, Caso { rotulos: vec![E::Nome(k)], padrao: false, seta: true, corpo: m.corpo.unwrap_or_default() });
    }
    true
}
/// O que todo objeto tem.
const OBJECT: &[&str] = &["toString", "equals", "hashCode"];
/// O valor do `switch`, no `case` que testa o tipo.
pub const DO_SWITCH: &str = "switch$";
const MODS: &[&str] = &["public", "protected", "private", "static", "final", "abstract", "native", "synchronized", "transient", "volatile", "strictfp", "default", "sealed", "non"];
pub const PRIMS: &[&str] = &["int", "long", "boolean", "byte", "char", "short", "float", "double", "void"];

/// Um dentro do outro. Cada nível gasta pilha, aqui e em `rust.rs`.
const NIVEIS: usize = 1000;
/// `a.b().c()` e `a + b + c` também fazem uma árvore funda. Vale para a expressão inteira.
const ELOS: usize = 10_000;

struct P {
    t: Vec<(T, usize)>,
    i: usize,
    nivel: usize,
    /// Expressões abertas agora, uma dentro da outra.
    abertas: usize,
    /// O tipo escrito no único parâmetro da última lambda lida, e onde ela acabou.
    tipo_da_lambda: Option<(usize, TipoJ)>,
    elos: usize,
    /// A linha onde passou do limite.
    demais: Option<usize>,
    /// As anotações que `mods` pulou por último.
    notas: Vec<Nota>,
}

pub fn le(t: &str) -> R<Arquivo> {
    let mut p = P { t: fichas(t)?, i: 0, nivel: 0, abertas: 0, tipo_da_lambda: None, elos: 0, demais: None, notas: vec![] };
    let a = arquivo(&mut p);
    match p.demais {
        Some(l) => Err(format!("linha {l}: código com níveis demais, um dentro do outro")),
        None => a,
    }
}

fn arquivo(p: &mut P) -> R<Arquivo> {
    let mut a = (String::new(), vec![]);
    if p.id("package") {
        a.0 = p.pontos()?;
        p.quer(";")?;
    }
    while p.id("import") {
        let fixo = p.id("static");
        let n = p.pontos()?;
        p.quer(";")?;
        a.1.push(if fixo { format!("static {n}") } else { n });
    }
    let mut classes = vec![];
    while classes.is_empty() || *p.ve() != T::Fim {
        if p.op(";") {
            continue;
        }
        let m = p.mods()?;
        match p.classe(&m)? {
            Some(c) => classes.push(c),
            None => return p.erro("esperava uma classe"),
        }
    }
    Ok(Arquivo { pacote: a.0, imports: a.1, classes })
}

impl P {
    fn ve(&self) -> &T {
        &self.t[self.i.min(self.t.len() - 1)].0
    }
    fn ve_em(&self, n: usize) -> &T {
        &self.t[(self.i + n).min(self.t.len() - 1)].0
    }
    fn erro<X>(&self, m: &str) -> R<X> {
        let (t, l) = &self.t[self.i.min(self.t.len() - 1)];
        Err(format!("linha {l}: {m} (veio {t:?})"))
    }
    fn limite<X>(&mut self) -> R<X> {
        let l = self.t[self.i.min(self.t.len() - 1)].1;
        self.demais.get_or_insert(l);
        Err("níveis demais".into())
    }
    fn desce<X>(&mut self, f: impl FnOnce(&mut Self) -> R<X>) -> R<X> {
        if self.nivel >= NIVEIS || self.demais.is_some() {
            return self.limite();
        }
        self.nivel += 1;
        let r = f(self);
        self.nivel -= 1;
        r
    }
    fn elo(&mut self) -> R<()> {
        self.elos += 1;
        if self.elos > ELOS { self.limite() } else { Ok(()) }
    }
    fn op(&mut self, o: &str) -> bool {
        let s = *self.ve() == T::Op(OPS.iter().find(|x| **x == o).copied().unwrap_or(""));
        self.i += s as usize;
        s
    }
    fn eh_op(&self, n: usize, o: &str) -> bool {
        matches!(self.ve_em(n), T::Op(x) if *x == o)
    }
    fn id(&mut self, o: &str) -> bool {
        let s = self.eh_id(0, o);
        self.i += s as usize;
        s
    }
    fn eh_id(&self, n: usize, o: &str) -> bool {
        matches!(self.ve_em(n), T::Id(x) if x == o)
    }
    fn quer(&mut self, o: &str) -> R<()> {
        if self.op(o) { Ok(()) } else { self.erro(&format!("esperava “{o}”")) }
    }
    fn nome(&mut self) -> R<String> {
        match self.ve().clone() {
            T::Id(x) => {
                self.i += 1;
                Ok(x)
            }
            _ => self.erro("esperava um nome"),
        }
    }
    fn pontos(&mut self) -> R<String> {
        let mut n = self.nome()?;
        while self.op(".") {
            n = format!("{n}.{}", if self.op("*") { "*".into() } else { self.nome()? });
        }
        Ok(n)
    }

    /// Pula anotações e devolve os modificadores. Das anotações, só `@Mod` interessa.
    fn mods(&mut self) -> R<Vec<String>> {
        let mut v = vec![];
        self.notas.clear();
        loop {
            if self.eh_op(0, "@") && !self.eh_id(1, "interface") {
                self.i += 1;
                let n = self.pontos()?;
                // `@net.neoforged.fml.common.Mod` é a mesma `@Mod`
                let n = if n.starts_with(|c: char| c.is_lowercase()) { n.rsplit('.').next().unwrap_or("").to_string() } else { n };
                let onde = self.i;
                let args = self.args_da_nota().unwrap_or_default();
                self.i = onde;
                self.notas.push(Nota { nome: n.clone(), args });
                if ["Mod", "SerializedName", "Expose", "JsonAdapter", "Since", "Until"].contains(&n.as_str()) {
                    v.push(format!("@{n}"));
                }
                if self.eh_op(0, "(") {
                    self.pula("(", ")")?;
                }
                continue;
            }
            match self.ve() {
                T::Id(x) if MODS.contains(&x.as_str()) && !(x == "default" && (self.eh_op(1, ":") || self.eh_op(1, "->"))) => {
                    let x = x.clone();
                    self.i += 1;
                    if x == "non" {
                        self.quer("-")?;
                        self.nome()?;
                    }
                    v.push(x);
                }
                _ => return Ok(v),
            }
        }
    }
    /// `(a = 1, b = {"x", @C})`, ou `("x")`. O que não interessa ao tradutor vira `Outro`.
    fn args_da_nota(&mut self) -> R<Vec<(String, Vec<Valor>)>> {
        let mut v = vec![];
        if !self.op("(") {
            return Ok(v);
        }
        while !self.op(")") {
            let n = if self.eh_op(1, "=") { self.nome()? } else { "value".into() };
            self.op("=");
            let mut l = vec![];
            if self.op("{") {
                while !self.op("}") {
                    l.push(self.valor_da_nota()?);
                    self.op(",");
                }
            } else {
                l.push(self.valor_da_nota()?);
            }
            v.push((n, l));
            self.op(",");
        }
        Ok(v)
    }
    fn valor_da_nota(&mut self) -> R<Valor> {
        if self.op("@") {
            let nome = self.pontos()?;
            let nome = nome.rsplit('.').next().unwrap_or("").to_string();
            return self.desce(|p| Ok(Valor::Nota(Nota { nome, args: p.args_da_nota()? })));
        }
        Ok(match self.expr()? {
            E::Txt(t) => Valor::Txt(t),
            E::ClasseDe(t) => Valor::Classe(t.nome),
            E::Int(n) => Valor::Num(n.into()),
            E::Un(o, n) if o == "-" && matches!(*n, E::Int(_)) => Valor::Num(if let E::Int(n) = *n { -i64::from(n) } else { 0 }),
            _ => Valor::Outro,
        })
    }
    fn pula(&mut self, a: &str, b: &str) -> R<()> {
        let mut n = 0;
        loop {
            if self.eh_op(0, a) {
                n += 1;
            } else if self.eh_op(0, b) {
                n -= 1;
            } else if *self.ve() == T::Fim {
                return self.erro(&format!("faltou “{b}”"));
            }
            self.i += 1;
            if n == 0 {
                return Ok(());
            }
        }
    }

    fn tipo(&mut self) -> R<TipoJ> {
        self.desce(Self::tipo_)
    }
    fn tipo_(&mut self) -> R<TipoJ> {
        self.mods()?;
        if self.op("?") {
            if self.id("extends") || self.id("super") {
                return self.tipo();
            }
            return Ok(TipoJ { nome: "Object".into(), args: vec![], dims: 0 });
        }
        let mut nome = self.nome()?;
        let mut args = self.args_tipo()?;
        while self.eh_op(0, ".") && !self.eh_id(1, "class") && (matches!(self.ve_em(1), T::Id(_)) || self.eh_op(1, "@")) {
            self.i += 1;
            // A.@Nullable B
            self.mods()?;
            nome = format!("{nome}.{}", self.nome()?);
            args = self.args_tipo()?;
        }
        if self.eh_op(0, "@") {
            self.mods()?;
        }
        Ok(TipoJ { nome, args, dims: self.dims()? })
    }
    fn dims(&mut self) -> R<usize> {
        let mut n = 0;
        while self.eh_op(0, "[") && self.eh_op(1, "]") {
            self.i += 2;
            n += 1;
        }
        // o limite do Java
        if n > 255 { self.erro("vetor com mais de 255 dimensões") } else { Ok(n) }
    }
    fn args_tipo(&mut self) -> R<Vec<TipoJ>> {
        let mut v = vec![];
        if self.op("<") && !self.op(">") {
            loop {
                v.push(self.tipo()?);
                while self.op("&") {
                    self.tipo()?;
                }
                if !self.op(",") {
                    break;
                }
            }
            self.quer(">")?;
        }
        Ok(v)
    }
    /// Tenta ler; se não der, volta para onde estava.
    fn prova<X>(&mut self, f: impl FnOnce(&mut Self) -> R<Option<X>>) -> Option<X> {
        let i = self.i;
        match f(self) {
            Ok(Some(x)) => Some(x),
            _ => {
                self.i = i;
                None
            }
        }
    }

    fn classe(&mut self, m: &[String]) -> R<Option<Classe>> {
        let assina = self.notas.iter().any(|n| curta(&n.nome) == "EventBusSubscriber");
        let mut c = self.desce(|p| p.classe_(m))?;
        if let Some(c) = c.as_mut().filter(|_| !assina) {
            c.ouvem.clear();
        }
        Ok(c)
    }
    fn classe_(&mut self, m: &[String]) -> R<Option<Classe>> {
        let mixin = self.notas.iter().find(|n| n.nome == "Mixin").map(|n| Box::new(Mixin { alvos: [n.valores("value"), n.valores("targets")].concat(), prioridade: n.valores("priority").first().cloned(), ..Default::default() }));
        let especie = if self.eh_id(0, "class") {
            Especie::Classe
        } else if self.eh_id(0, "interface") {
            Especie::Interface
        } else if self.eh_id(0, "enum") {
            Especie::Enum
        } else if self.eh_id(0, "record") && matches!(self.ve_em(1), T::Id(_)) && (self.eh_op(2, "(") || self.eh_op(2, "<")) {
            Especie::Record
        } else if self.eh_op(0, "@") {
            return self.erro("anotação declarada no mod");
        } else {
            return Ok(None);
        };
        self.i += 1;
        let nome = self.nome()?;
        let generica = self.eh_op(0, "<");
        let (mut parametros, mut limites) = (vec![], vec![]);
        if self.op("<") {
            loop {
                while self.eh_op(0, "@") {
                    self.mods()?;
                }
                parametros.push(self.nome()?);
                limites.push(None);
                if self.id("extends") {
                    *limites.last_mut().unwrap() = Some(self.tipo()?);
                    while self.op("&") {
                        self.tipo()?;
                    }
                }
                if !self.op(",") {
                    break;
                }
            }
            self.quer(">")?;
        }
        let mut c = Classe { nome, especie, generica, parametros, limites, mae: None, interfaces: vec![], partes: vec![], constantes: vec![], campos: vec![], metodos: vec![], internas: vec![], bloco_estatico: false, campos_antes: 0, abstrata: m.iter().any(|x| x == "abstract"), interna: especie == Especie::Classe && !m.iter().any(|x| x == "static"), entrada: m.iter().any(|x| x == "@Mod"), ouvem: vec![], mixin };
        if especie == Especie::Record {
            c.partes = self.params()?.0;
        }
        if self.id("extends") {
            if especie == Especie::Interface { c.interfaces = self.tipos()? } else { c.mae = Some(self.tipo()?) }
        }
        if self.id("implements") {
            c.interfaces = self.tipos()?;
        }
        if self.id("permits") {
            self.tipos()?;
        }
        self.quer("{")?;
        let mut proprios: Vec<(String, Metodo)> = vec![];
        if especie == Especie::Enum {
            while matches!(self.ve(), T::Id(_)) || self.eh_op(0, "@") {
                self.mods()?;
                let n = self.nome()?;
                let args = if self.eh_op(0, "(") { self.args()? } else { vec![] };
                let onde = self.i;
                let mut corpo = self.eh_op(0, "{");
                if corpo {
                    let ms = self.metodos_da_constante();
                    if let Some(ms) = ms {
                        corpo = false;
                        proprios.extend(ms.into_iter().map(|m| (n.clone(), m)));
                    } else {
                        self.i = onde;
                        self.pula("{", "}")?;
                    }
                }
                c.constantes.push(Constante { nome: n, args, corpo });
                if !self.op(",") {
                    break;
                }
            }
            if !self.op(";") && !self.eh_op(0, "}") {
                return self.erro("esperava o fim das constantes");
            }
        }
        while !self.op("}") {
            if self.op(";") {
                continue;
            }
            self.membro(&mut c)?;
        }
        if !junta_proprios(&mut c, proprios) {
            c.constantes.iter_mut().for_each(|k| k.corpo = true);
        }
        if let Some(k) = c.metodos.iter().position(|m| m.nome == BLOCO) {
            let d = format!("{:?}", c.metodos[k].corpo);
            let usa = |n: &str| d.contains(&format!("{n:?})")) || d.contains(&format!("{n:?}, "));
            // o campo que só o bloco preenche começa vazio, como no Java
            c.campos.iter_mut().filter(|f| f.estatico && f.fim && f.valor.is_none()).for_each(|f| f.fim = false);
            if c.campos.iter().skip(c.campos_antes).any(|f| f.estatico && usa(&f.nome)) {
                c.metodos[k].corpo = Some(vec![S::Fora("bloco static que usa um campo escrito depois dele".into())]);
            }
        }
        Ok(Some(c))
    }
    fn tipos(&mut self) -> R<Vec<TipoJ>> {
        let mut v = vec![self.tipo()?];
        while self.op(",") {
            v.push(self.tipo()?);
        }
        Ok(v)
    }
    fn params(&mut self) -> R<(Vec<(TipoJ, String)>, bool)> {
        self.quer("(")?;
        let (mut v, mut varia) = (vec![], false);
        while !self.op(")") {
            let mut t = self.tipo()?;
            if self.op("...") {
                varia = true;
                t.dims += 1;
            }
            let n = self.nome()?;
            t.dims += self.dims()?;
            v.push((t, n));
            if !self.eh_op(0, ")") {
                self.quer(",")?;
            }
        }
        Ok((v, varia))
    }
    fn membro(&mut self, c: &mut Classe) -> R<()> {
        let m = self.mods()?;
        let notas = if c.mixin.is_some() { self.notas.clone() } else { vec![] };
        let ouve = m.iter().any(|x| x == "static") && self.notas.iter().any(|n| curta(&n.nome) == "SubscribeEvent");
        let antes = (c.metodos.len(), c.campos.len());
        self.membro_(c, m)?;
        if ouve {
            c.ouvem.extend(c.metodos[antes.0..].iter().map(Metodo::quem));
        }
        if let Some(x) = &mut c.mixin {
            x.metodos.resize(c.metodos.len(), vec![]);
            if c.metodos.len() > antes.0 {
                x.metodos[antes.0] = notas;
            } else if notas.iter().any(|n| n.nome == "Shadow") {
                x.sombras.extend(c.campos[antes.1..].iter().map(|f| f.nome.clone()));
            }
        }
        Ok(())
    }
    fn membro_(&mut self, c: &mut Classe, m: Vec<String>) -> R<()> {
        let tem = |x: &str| m.iter().any(|y| y == x);
        if self.eh_op(0, "{") {
            if !tem("static") {
                return self.erro("bloco de inicialização da instância");
            }
            let b = self.bloco()?;
            let antes = c.campos.len();
            match c.metodos.iter_mut().find(|x| x.nome == BLOCO) {
                None => {
                    c.bloco_estatico = true;
                    c.campos_antes = antes;
                    let volta = TipoJ { nome: "void".into(), args: vec![], dims: 0 };
                    c.metodos.push(Metodo { nome: BLOCO.into(), generico: false, volta, params: vec![], estatico: true, privado: true, varia: false, corpo: Some(b) });
                }
                Some(m) if c.campos_antes == antes => m.corpo.get_or_insert_default().extend(b),
                Some(m) => m.corpo = Some(vec![S::Fora("mais de um bloco static, com campos no meio".into())]),
            }
            return Ok(());
        }
        if let Some(mut i) = self.classe(&m)? {
            i.interna &= c.especie != Especie::Interface;
            c.internas.push(i);
            return Ok(());
        }
        let generico = self.eh_op(0, "<");
        if generico {
            self.pula("<", ">")?;
        }
        let vazio = TipoJ { nome: "void".into(), args: vec![], dims: 0 };
        if matches!(self.ve(), T::Id(x) if *x == c.nome) && (self.eh_op(1, "(") || self.eh_op(1, "{")) {
            self.i += 1;
            // construtor compacto do record: os campos recebem os parâmetros no fim
            let compacto = self.eh_op(0, "{");
            let (params, varia) = if compacto { (c.partes.clone(), false) } else { self.params()? };
            if self.id("throws") {
                self.tipos()?;
            }
            let mut corpo = self.bloco()?;
            if compacto {
                corpo.extend(params.iter().map(|(_, n)| S::Expr(E::Atrib("=".into(), Box::new(E::Campo(Box::new(E::Este), n.clone())), Box::new(E::Nome(n.clone()))))));
            }
            c.metodos.push(Metodo { nome: String::new(), generico, volta: vazio, params, estatico: false, privado: tem("private"), varia, corpo: Some(corpo) });
            return Ok(());
        }
        let tipo = self.tipo()?;
        let nome = self.nome()?;
        if self.eh_op(0, "(") {
            let (params, varia) = self.params()?;
            if self.id("throws") {
                self.tipos()?;
            }
            let corpo = if self.op(";") { None } else { Some(self.bloco()?) };
            c.metodos.push(Metodo { nome, generico, volta: tipo, params, estatico: tem("static"), privado: tem("private"), varia, corpo });
            return Ok(());
        }
        let (mut nome, i) = (nome, c.especie == Especie::Interface);
        loop {
            let mut t = tipo.clone();
            t.dims += self.dims()?;
            let valor = if self.op("=") { Some(self.valor(&t)?) } else { None };
            c.campos.push(Campo { nome, tipo: t, valor, estatico: tem("static") || i, fim: tem("final") || i, fora_do_json: tem("transient") || m.iter().any(|x| x.starts_with('@')) });
            if !self.op(",") {
                break;
            }
            nome = self.nome()?;
        }
        self.quer(";")
    }
    /// Valor inicial, que pode ser `{a, b}` num vetor.
    fn valor(&mut self, t: &TipoJ) -> R<E> {
        if !self.eh_op(0, "{") {
            return self.expr();
        }
        let Some(dims) = t.dims.checked_sub(1) else { return self.erro("valores entre chaves fora de um vetor") };
        let v = self.chaves(dims, t)?;
        Ok(E::NovoVetor(TipoJ { dims, ..t.clone() }, vec![], Some(v)))
    }
    /// `dims` é quantas dimensões tem cada item.
    fn chaves(&mut self, dims: usize, t: &TipoJ) -> R<Vec<E>> {
        self.quer("{")?;
        let mut v = vec![];
        while !self.op("}") {
            v.push(self.valor(&TipoJ { dims, ..t.clone() })?);
            if !self.eh_op(0, "}") {
                self.quer(",")?;
            }
        }
        Ok(v)
    }

    fn bloco(&mut self) -> R<Vec<S>> {
        self.quer("{")?;
        let mut v = vec![];
        while !self.op("}") {
            self.comando(&mut v)?;
        }
        Ok(v)
    }
    fn um(&mut self) -> R<S> {
        let mut v = vec![];
        self.comando(&mut v)?;
        Ok(if v.len() == 1 { v.remove(0) } else { S::Bloco(v) })
    }
    fn local(&mut self, v: &mut Vec<S>) -> R<bool> {
        let Some(t) = self.prova(|p| {
            let t = p.tipo()?;
            Ok((matches!(p.ve(), T::Id(x) if x != "instanceof") && ["=", ";", ":", ",", "["].iter().any(|o| p.eh_op(1, o))).then_some(t))
        }) else {
            return Ok(false);
        };
        loop {
            let n = self.nome()?;
            let mut u = t.clone();
            u.dims += self.dims()?;
            let e = if self.op("=") { Some(self.valor(&u)?) } else { None };
            v.push(S::Local(u, n, e));
            if !self.op(",") {
                return Ok(true);
            }
        }
    }
    fn comando(&mut self, v: &mut Vec<S>) -> R<()> {
        self.desce(|p| p.comando_(v))
    }
    fn comando_(&mut self, v: &mut Vec<S>) -> R<()> {
        if self.eh_op(0, "{") {
            v.push(S::Bloco(self.bloco()?));
            return Ok(());
        }
        if self.op(";") {
            return Ok(());
        }
        if matches!(self.ve(), T::Id(_)) && self.eh_op(1, ":") && !self.eh_id(0, "default") {
            let n = self.nome()?;
            self.i += 1;
            let s = self.um()?;
            v.push(S::Rotulo(n, Box::new(s)));
            return Ok(());
        }
        let chave = if let T::Id(x) = self.ve() { x.clone() } else { String::new() };
        let ini = self.i;
        self.i += 1;
        let s = match chave.as_str() {
            "if" => {
                let c = self.entre()?;
                let a = Box::new(self.um()?);
                S::Se(c, a, if self.id("else") { Some(Box::new(self.um()?)) } else { None })
            }
            "while" => {
                let c = self.entre()?;
                S::Enquanto(c, Box::new(self.um()?))
            }
            "do" => {
                let b = Box::new(self.um()?);
                if !self.id("while") {
                    return self.erro("esperava while");
                }
                let c = self.entre()?;
                self.quer(";")?;
                S::Faz(b, c)
            }
            "for" => {
                self.quer("(")?;
                if let Some((t, n)) = self.prova(|p| {
                    let t = p.tipo()?;
                    let n = p.nome()?;
                    Ok(p.op(":").then_some((t, n)))
                }) {
                    let e = self.expr()?;
                    self.quer(")")?;
                    S::Cada(t, n, e, Box::new(self.um()?))
                } else {
                    let mut a = vec![];
                    if !self.eh_op(0, ";") && !self.local(&mut a)? {
                        a = self.lista_ate(";")?.into_iter().map(S::Expr).collect();
                    }
                    self.quer(";")?;
                    let c = if self.eh_op(0, ";") { None } else { Some(self.expr()?) };
                    self.quer(";")?;
                    let u = self.lista_ate(")")?;
                    self.quer(")")?;
                    S::Para(a, c, u, Box::new(self.um()?))
                }
            }
            "return" => {
                let e = if self.eh_op(0, ";") { None } else { Some(self.expr()?) };
                self.quer(";")?;
                S::Volta(e)
            }
            "throw" => {
                let e = self.expr()?;
                self.quer(";")?;
                S::Lanca(e)
            }
            "break" | "continue" => {
                let r = if self.eh_op(0, ";") { None } else { Some(self.nome()?) };
                self.quer(";")?;
                if chave == "break" { S::Quebra(r) } else { S::Segue(r) }
            }
            "yield" if !self.eh_op(0, "=") && !self.eh_op(0, ".") => {
                let e = self.expr()?;
                self.quer(";")?;
                S::Rende(e)
            }
            "try" => {
                let mut rec = vec![];
                if self.op("(") {
                    while !self.op(")") {
                        // `try (x)`, com uma variável que já existe
                        if matches!(self.ve(), T::Id(_)) && (self.eh_op(1, ")") || self.eh_op(1, ";")) {
                            rec.push(S::Expr(E::Nome(self.nome()?)));
                        } else if !self.local(&mut rec)? {
                            return self.erro("recurso do try sem declaração");
                        }
                        if !self.eh_op(0, ")") {
                            self.quer(";")?;
                        }
                    }
                }
                let corpo = self.bloco()?;
                let mut pegas = vec![];
                while self.id("catch") {
                    self.quer("(")?;
                    let mut tipos = vec![self.tipo()?];
                    while self.op("|") {
                        tipos.push(self.tipo()?);
                    }
                    let nome = self.nome()?;
                    self.quer(")")?;
                    pegas.push(Pega { tipos, nome, corpo: self.bloco()? });
                }
                let fim = if self.id("finally") { Some(self.bloco()?) } else { None };
                S::Tenta(rec, corpo, pegas, fim)
            }
            "switch" => {
                let e = self.entre()?;
                S::Escolhe(e, self.casos()?)
            }
            "synchronized" if self.eh_op(0, "(") => {
                // o mod convertido roda numa linha só: a tranca nunca está ocupada
                match self.entre()? {
                    E::Este | E::ClasseDe(_) => S::Bloco(self.bloco()?),
                    // mas `null` não serve de tranca
                    e @ (E::Nome(_) | E::Campo(..)) => {
                        let o = TipoJ { nome: "Object".into(), args: vec![], dims: 0 };
                        let mut b = vec![S::Expr(E::Chama(Some(Box::new(E::ClasseDe(o))), TRANCA.into(), vec![e]))];
                        b.extend(self.bloco()?);
                        S::Bloco(b)
                    }
                    _ => {
                        self.bloco()?;
                        S::Fora("synchronized num objeto que acabou de ser calculado".into())
                    }
                }
            }
            "assert" => {
                // o jogo roda com as conferências desligadas: a condição nem é calculada
                self.expr()?;
                if self.op(":") {
                    self.expr()?;
                }
                return self.quer(";");
            }
            _ => {
                self.i = ini;
                self.mods()?;
                if self.classe(&[])?.is_some() {
                    v.push(S::Fora("classe declarada dentro de um método".into()));
                    return Ok(());
                }
                if self.local(v)? {
                    return self.quer(";");
                }
                let e = self.expr()?;
                self.quer(";")?;
                S::Expr(e)
            }
        };
        v.push(s);
        Ok(())
    }
    fn entre(&mut self) -> R<E> {
        self.quer("(")?;
        let e = self.expr()?;
        self.quer(")")?;
        Ok(e)
    }
    fn lista_ate(&mut self, f: &str) -> R<Vec<E>> {
        let mut v = vec![];
        while !self.eh_op(0, f) {
            v.push(self.expr()?);
            if !self.op(",") {
                break;
            }
        }
        Ok(v)
    }
    fn args(&mut self) -> R<Vec<E>> {
        self.quer("(")?;
        let v = self.lista_ate(")")?;
        self.quer(")")?;
        Ok(v)
    }
    /// Os métodos que uma constante de enum tem só para ela: `AZUL { int v() { return 2; } }`.
    fn metodos_da_constante(&mut self) -> Option<Vec<Metodo>> {
        self.i += 1;
        let mut c = Classe { nome: String::new(), especie: Especie::Classe, generica: false, parametros: vec![], limites: vec![], mae: None, interfaces: vec![], partes: vec![], constantes: vec![], campos: vec![], metodos: vec![], internas: vec![], bloco_estatico: false, campos_antes: 0, abstrata: false, interna: false, entrada: false, ouvem: vec![], mixin: None };
        while !self.op("}") {
            if !self.op(";") {
                self.membro(&mut c).ok()?;
            }
        }
        let serve = c.campos.is_empty() && c.internas.is_empty() && !c.bloco_estatico && !format!("{:?}", c.metodos).contains("Nome(\"super\")");
        serve.then_some(c.metodos)
    }
    /// `new X() { ... }` com um método só, sem campos e sem falar dele mesmo, é o mesmo que uma função. Quem
    /// recebe a função é que confere se `X` é uma interface de um método só.
    fn vira_lambda(&mut self) -> Option<E> {
        let mut c = Classe { nome: String::new(), especie: Especie::Classe, generica: false, parametros: vec![], limites: vec![], mae: None, interfaces: vec![], partes: vec![], constantes: vec![], campos: vec![], metodos: vec![], internas: vec![], bloco_estatico: false, campos_antes: 0, abstrata: false, interna: false, entrada: false, ouvem: vec![], mixin: None };
        while !self.eh_op(0, "}") {
            if !self.op(";") {
                self.membro(&mut c).ok()?;
            }
        }
        let m = c.metodos.pop()?;
        if !c.metodos.is_empty() || !c.campos.is_empty() || !c.internas.is_empty() || c.bloco_estatico || m.estatico || m.generico || m.varia {
            return None;
        }
        let corpo = m.corpo?;
        let d = format!("{corpo:?}");
        // `this` ali é o próprio objeto; e uma chamada solta pode ser a dele mesmo, ou uma que veio da interface
        if d.contains("Este") || d.contains("Nome(\"super\")") || d.contains(&format!("Chama(None, {:?}", m.nome)) || OBJECT.contains(&m.nome.as_str()) {
            return None;
        }
        Some(E::Lambda(m.params.into_iter().map(|p| p.1).collect(), Box::new(S::Bloco(corpo))))
    }
    /// `Tipo nome` ou `Tipo(Tipo a, Tipo b)` depois de um `case`, ou o segundo depois de um `instanceof`.
    fn padrao(&mut self, alvo: E) -> R<E> {
        self.mods()?;
        let t = self.tipo()?;
        if !self.op("(") {
            return Ok(E::Eh(Box::new(alvo), t, Some(self.nome()?)));
        }
        let mut v = vec![];
        while !self.op(")") {
            self.mods()?;
            let t = self.tipo()?;
            if self.eh_op(0, "(") {
                return self.erro("record aberto dentro de outro");
            }
            v.push((t, self.nome()?));
            if !self.eh_op(0, ")") {
                self.quer(",")?;
            }
        }
        // o Vineflower pode dar um nome ao record inteiro
        if matches!(self.ve(), T::Id(x) if x != "when") {
            return self.erro("record aberto com nome");
        }
        Ok(E::Abre(Box::new(alvo), t, v))
    }
    fn casos(&mut self) -> R<Vec<Caso>> {
        self.quer("{")?;
        let mut v: Vec<Caso> = vec![];
        while !self.op("}") {
            let mut c = Caso { rotulos: vec![], padrao: false, seta: false, corpo: vec![] };
            loop {
                if self.id("default") {
                    c.padrao = true;
                } else if self.id("case") {
                    loop {
                        if self.id("default") { c.padrao = true } else {
                            let i = self.i;
                            let tipo = self.prova(|p| {
                                p.mods()?;
                                p.tipo()?;
                                Ok((matches!(p.ve(), T::Id(_)) || p.eh_op(0, "(")).then_some(()))
                            }).is_some();
                            self.i = i;
                            if tipo {
                                let e = self.padrao(E::Nome(DO_SWITCH.into()))?;
                                c.rotulos.push(if self.id("when") { E::Bin("&&".into(), Box::new(e), Box::new(self.binaria(0)?)) } else { e });
                            } else {
                                c.rotulos.push(self.binaria(0)?);
                            }
                        }
                        if !self.op(",") {
                            break;
                        }
                    }
                } else {
                    return self.erro("esperava case (ou é um case com padrão)");
                }
                c.seta = self.op("->");
                if c.seta {
                    break;
                }
                self.quer(":")?;
                if !self.eh_id(0, "case") && !(self.eh_id(0, "default") && self.eh_op(1, ":")) {
                    break;
                }
            }
            if c.seta {
                if self.eh_op(0, "{") {
                    c.corpo = self.bloco()?;
                } else if self.eh_id(0, "throw") {
                    self.comando(&mut c.corpo)?;
                } else {
                    let e = self.expr()?;
                    self.quer(";")?;
                    c.corpo.push(S::Rende(e));
                }
            } else {
                while !self.eh_id(0, "case") && !(self.eh_id(0, "default") && self.eh_op(1, ":")) && !self.eh_op(0, "}") {
                    self.comando(&mut c.corpo)?;
                }
            }
            v.push(c);
        }
        Ok(v)
    }

    fn expr(&mut self) -> R<E> {
        if self.abertas == 0 {
            self.elos = 0;
        }
        self.abertas += 1;
        let r = self.desce(Self::expr_);
        self.abertas -= 1;
        r
    }
    fn lambda(&mut self) -> R<Option<E>> {
        if let Some(ps) = self.prova(|p| {
            let (mut v, mut tipos) = (vec![], vec![]);
            if p.op("(") {
                while !p.op(")") {
                    if matches!(p.ve(), T::Id(_)) && (p.eh_op(1, ",") || p.eh_op(1, ")")) {
                        v.push(p.nome()?);
                    } else {
                        p.mods()?;
                        tipos.push(p.tipo()?);
                        v.push(p.nome()?);
                    }
                    if !p.eh_op(0, ")") {
                        p.quer(",")?;
                    }
                }
            } else {
                v.push(p.nome()?);
            }
            Ok(p.op("->").then_some((v, tipos)))
        }) {
            let (ps, mut tipos) = ps;
            let c = if self.eh_op(0, "{") { S::Bloco(self.bloco()?) } else { S::Rende(self.expr()?) };
            self.tipo_da_lambda = tipos.pop().filter(|t| ps.len() == 1 && t.nome != "var").map(|t| (self.i, t));
            return Ok(Some(E::Lambda(ps, Box::new(c))));
        }
        Ok(None)
    }
    fn expr_(&mut self) -> R<E> {
        if let Some(l) = self.lambda()? {
            return Ok(l);
        }
        let a = self.binaria(0)?;
        if self.op("?") {
            let b = self.expr()?;
            self.quer(":")?;
            let c = self.expr()?;
            return Ok(E::Cond(Box::new(a), Box::new(b), Box::new(c)));
        }
        for o in ["=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>=", ">>>="] {
            if self.op(o) {
                let b = self.expr()?;
                return Ok(E::Atrib(o.into(), Box::new(a), Box::new(b)));
            }
        }
        Ok(a)
    }
    fn operador(&self) -> Option<(&'static str, u8, usize)> {
        // ">" sai sozinho da leitura, para fechar List<List<X>>
        if self.eh_op(0, ">") && self.eh_op(1, ">") {
            return Some(if self.eh_op(2, ">") { (">>>", 8, 3) } else { (">>", 8, 2) });
        }
        let T::Op(o) = self.ve() else { return self.eh_id(0, "instanceof").then_some(("instanceof", 7, 1)) };
        let p = match *o {
            "||" => 1,
            "&&" => 2,
            "|" => 3,
            "^" => 4,
            "&" => 5,
            "==" | "!=" => 6,
            "<" | ">" | "<=" | ">=" => 7,
            "<<" => 8,
            "+" | "-" => 9,
            "*" | "/" | "%" => 10,
            _ => return None,
        };
        Some((o, p, 1))
    }
    fn binaria(&mut self, min: u8) -> R<E> {
        let mut a = self.unaria()?;
        while let Some((o, p, n)) = self.operador() {
            if p <= min {
                break;
            }
            self.elo()?;
            self.i += n;
            if o == "instanceof" {
                self.mods()?;
                let onde = self.i;
                let t = self.tipo()?;
                if self.eh_op(0, "(") {
                    self.i = onde;
                    a = self.padrao(a)?;
                    continue;
                }
                let n = if matches!(self.ve(), T::Id(_)) { Some(self.nome()?) } else { None };
                a = E::Eh(Box::new(a), t, n);
                continue;
            }
            let b = self.binaria(p)?;
            a = E::Bin(o.into(), Box::new(a), Box::new(b));
        }
        Ok(a)
    }
    fn unaria(&mut self) -> R<E> {
        self.desce(Self::unaria_)
    }
    fn unaria_(&mut self) -> R<E> {
        for o in ["++", "--", "!", "~", "+", "-"] {
            if self.op(o) {
                if o == "-" {
                    if let T::Num(n) = self.ve().clone() {
                        self.i += 1;
                        return self.numero(&n, true);
                    }
                }
                return Ok(E::Un(o.into(), Box::new(self.unaria()?)));
            }
        }
        if self.eh_op(0, "(") {
            if let Some(t) = self.prova(|p| {
                p.i += 1;
                let t = p.tipo()?;
                while p.op("&") {
                    p.tipo()?;
                }
                let prim = PRIMS.contains(&t.nome.as_str());
                let segue = p.op(")") && (prim || matches!(p.ve(), T::Id(x) if x != "instanceof") || matches!(p.ve(), T::Txt(_) | T::Char(_) | T::Num(_)) || p.eh_op(0, "(") || p.eh_op(0, "!") || p.eh_op(0, "~"));
                Ok(segue.then_some(t))
            }) {
                let e = if let Some(l) = self.lambda()? { l } else { self.unaria()? };
                return Ok(E::Cast(t, Box::new(e)));
            }
        }
        let mut e = self.primaria()?;
        loop {
            self.elo()?;
            if self.op(".") {
                if self.eh_op(0, "<") {
                    self.pula("<", ">")?;
                }
                if self.eh_id(0, "new") {
                    return self.erro("criação de classe interna ligada ao objeto");
                }
                let n = self.nome()?;
                e = if self.eh_op(0, "(") {
                    let mut a = self.args()?;
                    // quem ouve um evento diz qual é pelo tipo do parâmetro
                    if let (Some(E::Lambda(..)), "addListener", Some((_, t))) = (a.last(), &*n, self.tipo_da_lambda.take().filter(|t| t.0 + 1 == self.i)) {
                        let f = a.pop().unwrap();
                        a.push(E::Cast(TipoJ { nome: "java.util.function.Consumer".into(), args: vec![t], dims: 0 }, Box::new(f)));
                    }
                    E::Chama(Some(Box::new(e)), n, a)
                } else if n == "this" {
                    let (E::Nome(f) | E::Campo(_, f)) = e else { return self.erro("this de algo que não é uma classe") };
                    E::EsteDe(f)
                } else {
                    E::Campo(Box::new(e), n)
                };
            } else if self.eh_op(0, "[") {
                self.i += 1;
                let i = self.expr()?;
                self.quer("]")?;
                e = E::Indice(Box::new(e), Box::new(i));
            } else if self.op("++") {
                e = E::Pos("++".into(), Box::new(e));
            } else if self.op("--") {
                e = E::Pos("--".into(), Box::new(e));
            } else if self.op("::") {
                e = E::Ref(Box::new(e), self.nome()?);
            } else {
                return Ok(e);
            }
        }
    }
    fn numero(&self, n: &str, menos: bool) -> R<E> {
        let b = n.to_ascii_lowercase();
        let ruim = |_| format!("número {n} inválido");
        let hexa = b.starts_with("0x");
        if !hexa && (b.contains('.') || b.contains('e') || b.ends_with('f') || b.ends_with('d')) {
            let v: f64 = b.trim_end_matches(['f', 'd']).parse().map_err(|_| format!("número {n} inválido"))?;
            return Ok(E::Real(if menos { -v } else { v }, b.ends_with('f')));
        }
        let (d, longo) = (b.trim_end_matches('l'), b.ends_with('l'));
        let v = if let Some(h) = d.strip_prefix("0x") {
            u64::from_str_radix(h, 16).map_err(ruim)?
        } else if let Some(h) = d.strip_prefix("0b") {
            u64::from_str_radix(h, 2).map_err(ruim)?
        } else if d.len() > 1 && d.starts_with('0') {
            u64::from_str_radix(d, 8).map_err(ruim)?
        } else {
            d.parse().map_err(ruim)?
        };
        Ok(if longo {
            E::Long(if menos { (v as i64).wrapping_neg() } else { v as i64 })
        } else {
            let x = v as u32 as i32;
            E::Int(if menos { x.wrapping_neg() } else { x } as i64)
        })
    }
    fn primaria(&mut self) -> R<E> {
        let t = self.ve().clone();
        self.i += 1;
        match t {
            T::Num(n) => self.numero(&n, false),
            T::Char(c) => Ok(E::Char(c)),
            T::Txt(s) => Ok(E::Txt(s)),
            T::Op("(") => {
                let e = self.expr()?;
                self.quer(")")?;
                Ok(e)
            }
            T::Id(x) => match x.as_str() {
                "true" => Ok(E::Bool(true)),
                "false" => Ok(E::Bool(false)),
                "null" => Ok(E::Nulo),
                "this" if self.eh_op(0, "(") => Ok(E::Ctor(false, self.args()?)),
                "super" if self.eh_op(0, "(") => Ok(E::Ctor(true, self.args()?)),
                "this" => Ok(E::Este),
                "switch" => {
                    let e = self.entre()?;
                    Ok(E::Switch(Box::new(e), self.casos()?))
                }
                "new" => {
                    self.mods()?;
                    let mut nome = self.nome()?;
                    let mut args = self.args_tipo()?;
                    while self.op(".") {
                        nome = format!("{nome}.{}", self.nome()?);
                        args = self.args_tipo()?;
                    }
                    let mut t = TipoJ { nome, args, dims: 0 };
                    if self.eh_op(0, "[") {
                        let mut d = vec![];
                        while self.eh_op(0, "[") && !self.eh_op(1, "]") {
                            self.i += 1;
                            d.push(self.expr()?);
                            self.quer("]")?;
                        }
                        t.dims = self.dims()?;
                        if d.is_empty() {
                            t.dims -= 1;
                            let v = self.chaves(t.dims, &t)?;
                            return Ok(E::NovoVetor(t, d, Some(v)));
                        }
                        return Ok(E::NovoVetor(t, d, None));
                    }
                    let a = self.args()?;
                    if !self.eh_op(0, "{") {
                        return Ok(E::Novo(t, a, false));
                    }
                    let onde = self.i;
                    self.pula("{", "}")?;
                    let fim = self.i;
                    self.i = onde + 1;
                    let f = if a.is_empty() { self.vira_lambda() } else { None };
                    self.i = fim;
                    Ok(f.map_or_else(|| E::Novo(t.clone(), a, true), |f| E::Cast(t.clone(), Box::new(f))))
                }
                _ => {
                    // tipo antes de "::" ou ".class": int[]::new, List<X>::new
                    self.i -= 1;
                    if let Some(t) = self.prova(|p| {
                        let t = p.tipo()?;
                        Ok((p.eh_op(0, "::") || (p.eh_op(0, ".") && p.eh_id(1, "class"))).then_some(t))
                    }) {
                        if self.op(".") {
                            self.i += 1;
                            return Ok(E::ClasseDe(t));
                        }
                        // o tradutor não acha esse nome, e só o método fica de fora
                        if t.dims > 0 || PRIMS.contains(&t.nome.as_str()) {
                            return Ok(E::Nome(format!("{}{}", t.nome, "[]".repeat(t.dims))));
                        }
                        return Ok(t.nome.split('.').skip(1).fold(E::Nome(t.nome.split('.').next().unwrap_or("").into()), |e, n| E::Campo(Box::new(e), n.into())));
                    }
                    self.i += 1;
                    if self.eh_op(0, "(") { Ok(E::Chama(None, x, self.args()?)) } else { Ok(E::Nome(x)) }
                }
            },
            _ => {
                self.i -= 1;
                self.erro("expressão que não conheço")
            }
        }
    }
}
