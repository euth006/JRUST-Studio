//! Apoio do código convertido pelo JRUST Studio: o pedaço da biblioteca do Java que o mod usa,
//! com o mesmo comportamento. Licença MIT.
#![allow(dead_code, clippy::all)]

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

/// Volta de um método do Java que pode lançar exceção.
pub type J<T> = Result<T, Ex>;

/// Uma exceção do Java.
#[derive(Clone, Debug)]
pub struct Ex {
    /// Da classe da exceção até `java.lang.Throwable`.
    pub classes: Vec<String>,
    pub msg: Option<String>,
    pub causa: Option<Box<Ex>>,
}

const MAES: &[(&str, &str)] = &[
    ("java.lang.Exception", "java.lang.Throwable"),
    ("java.lang.RuntimeException", "java.lang.Exception"),
    ("java.lang.InterruptedException", "java.lang.Exception"),
    ("java.lang.IllegalArgumentException", "java.lang.RuntimeException"),
    ("java.lang.NumberFormatException", "java.lang.IllegalArgumentException"),
    ("java.nio.file.InvalidPathException", "java.lang.IllegalArgumentException"),
    ("java.lang.IllegalStateException", "java.lang.RuntimeException"),
    ("java.nio.channels.OverlappingFileLockException", "java.lang.IllegalStateException"),
    ("java.lang.NullPointerException", "java.lang.RuntimeException"),
    ("java.lang.ArithmeticException", "java.lang.RuntimeException"),
    ("java.lang.UnsupportedOperationException", "java.lang.RuntimeException"),
    ("java.lang.IndexOutOfBoundsException", "java.lang.RuntimeException"),
    ("java.lang.ArrayIndexOutOfBoundsException", "java.lang.IndexOutOfBoundsException"),
    ("java.lang.StringIndexOutOfBoundsException", "java.lang.IndexOutOfBoundsException"),
    ("java.lang.NegativeArraySizeException", "java.lang.RuntimeException"),
    ("java.util.NoSuchElementException", "java.lang.RuntimeException"),
    ("java.io.UncheckedIOException", "java.lang.RuntimeException"),
    ("java.io.IOException", "java.lang.Exception"),
    ("java.io.FileNotFoundException", "java.io.IOException"),
    ("java.io.EOFException", "java.io.IOException"),
    ("java.util.zip.ZipException", "java.io.IOException"),
    ("java.lang.ClassCastException", "java.lang.RuntimeException"),
    ("java.util.concurrent.CompletionException", "java.lang.RuntimeException"),
    ("java.lang.Error", "java.lang.Throwable"),
    ("java.lang.StackOverflowError", "java.lang.Error"),
    ("java.lang.OutOfMemoryError", "java.lang.Error"),
    ("com.google.gson.JsonParseException", "java.lang.RuntimeException"),
    ("com.google.gson.JsonSyntaxException", "com.google.gson.JsonParseException"),
    ("com.electronwill.nightconfig.core.io.ParsingException", "java.lang.RuntimeException"),
    ("java.nio.charset.CharacterCodingException", "java.io.IOException"),
    ("java.nio.charset.MalformedInputException", "java.nio.charset.CharacterCodingException"),
    ("java.nio.file.FileSystemException", "java.io.IOException"),
    ("java.nio.file.NoSuchFileException", "java.nio.file.FileSystemException"),
    ("java.nio.file.FileAlreadyExistsException", "java.nio.file.FileSystemException"),
    ("java.nio.file.DirectoryNotEmptyException", "java.nio.file.FileSystemException"),
    ("java.nio.file.AccessDeniedException", "java.nio.file.FileSystemException"),
    ("java.security.GeneralSecurityException", "java.lang.Exception"),
    ("java.security.NoSuchAlgorithmException", "java.security.GeneralSecurityException"),
];

impl Ex {
    pub fn nova(classe: &str, msg: Option<String>) -> Ex {
        let mut classes = vec![classe.to_string()];
        while let Some((_, m)) = MAES.iter().find(|x| x.0 == classes[classes.len() - 1]) {
            classes.push(m.to_string());
        }
        Ex { classes, msg, causa: None }
    }
    /// `new X(causa)`: a mensagem é o texto da causa.
    pub fn por(classe: &str, causa: Ex) -> Ex {
        Ex { causa: Some(Box::new(causa.clone())), ..Ex::nova(classe, Some(causa.texto())) }
    }
    pub fn com_causa(mut self, causa: Ex) -> Ex {
        self.causa = Some(Box::new(causa));
        self
    }
    /// Exceção criada pelo mod, que estende outra.
    pub fn filha(mut self, classe: &str) -> Ex {
        self.classes.insert(0, classe.into());
        self
    }
    pub fn eh(&self, classe: &str) -> bool {
        self.classes.iter().any(|c| c == classe)
    }
}

pub fn nulo() -> Ex {
    Ex::nova("java.lang.NullPointerException", None)
}
/// Trecho do mod que o tradutor não soube levar. Nenhum `catch` do Java segura.
pub const NAO_CONVERTIDO: &str = "jrust.NaoConvertido";
pub fn nao_convertido(motivo: &str) -> Ex {
    Ex::nova(NAO_CONVERTIDO, Some(motivo.into()))
}
fn indice(i: i32, n: usize) -> Ex {
    Ex::nova("java.lang.ArrayIndexOutOfBoundsException", Some(format!("Index {i} out of bounds for length {n}")))
}
fn sem_mudar<T>() -> J<T> {
    Err(Ex::nova("java.lang.UnsupportedOperationException", None))
}
fn sem_item() -> Ex {
    Ex::nova("java.util.NoSuchElementException", None)
}

fn ruim<T>(m: String) -> J<T> {
    Err(Ex::nova("java.lang.IllegalArgumentException", Some(m)))
}
/// Lê um campo sem o deixar preso: o resto da conta pode mudar o mesmo campo.
pub fn valor_de<T: Clone>(c: &RefCell<T>) -> T {
    c.borrow().clone()
}
/// `orElse`: o outro valor é calculado sempre, e depois do primeiro.
pub fn ou<T>(x: Option<T>, outro: T) -> T {
    x.unwrap_or(outro)
}
/// A pasta do Java do computador, ou texto vazio quando não há uma.
pub fn java_home() -> String {
    std::env::var("JAVA_HOME").unwrap_or_default()
}
pub fn latin1(b: Vec<u8>) -> String {
    b.into_iter().map(char::from).collect()
}
/// Uma exceção e as causas dela, uma por linha, para o registro.
pub fn pilha(e: &Option<Ex>) -> String {
    let (mut o, mut e) = (String::new(), e.as_ref());
    let mut antes = "\n";
    while let Some(x) = e {
        o += &format!("{antes}{}", x.texto());
        (antes, e) = ("\nCaused by: ", x.causa.as_deref());
    }
    o
}
/// `==` entre objetos: olha se é o mesmo, e não se é igual.
pub fn mesmo<T: ?Sized>(a: &Option<Rc<T>>, b: &Option<Rc<T>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b)),
        (a, b) => a.is_none() && b.is_none(),
    }
}
/// `Thread.sleep`.
pub fn dorme(ms: i64) -> J<()> {
    match u64::try_from(ms) {
        Ok(n) => Ok(std::thread::sleep(std::time::Duration::from_millis(n))),
        Err(_) => ruim("timeout value is negative".into()),
    }
}
/// A quantidade de `limit` e `skip`.
pub fn quantos(n: i64) -> J<i64> {
    if n < 0 { ruim(n.to_string()) } else { Ok(n) }
}
/// O tamanho inicial de uma coleção: só importa quando é negativo.
pub fn capacidade<T>(n: i32, aviso: &str) -> J<Vec<T>> {
    if n < 0 { ruim(format!("{aviso}: {n}")) } else { Ok(vec![]) }
}

/// Dentro de um `try`: no erro, sai do bloco marcado em vez de sair do método.
#[macro_export]
macro_rules! tenta {
    ($l:lifetime, $e:expr) => {
        match $e {
            Ok(v) => v,
            Err(e) => break $l Err(e),
        }
    };
}

/// `String.valueOf(x)`.
pub trait Texto {
    fn texto(&self) -> String;
}
macro_rules! texto_igual {
    ($($t:ty),*) => { $(impl Texto for $t { fn texto(&self) -> String { self.to_string() } })* };
}
texto_igual!(i8, i16, i32, i64, bool, String);
impl Texto for u16 {
    fn texto(&self) -> String {
        String::from_utf16_lossy(&[*self])
    }
}
/// `String.CASE_INSENSITIVE_ORDER`.
pub fn sem_caixa(a: &str, b: &str) -> Ordering {
    let um = |c: char| {
        // troca de letra só quando dá uma letra só, como no Java
        let c = Some(c.to_uppercase()).filter(|x| x.len() == 1).and_then(|mut x| x.next()).unwrap_or(c);
        Some(c.to_lowercase()).filter(|x| x.len() == 1).and_then(|mut x| x.next()).unwrap_or(c)
    };
    a.chars().map(um).cmp(b.chars().map(um))
}
/// `%.nf` do `String.format`: arredonda os algarismos que o Java mostra, com 5 para cima.
pub fn decimal(v: f64, n: usize) -> String {
    if !v.is_finite() {
        return v.texto();
    }
    let t = format!("{:e}", v.abs());
    let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
    let mut d: Vec<u8> = m.bytes().filter(|c| *c != b'.').collect();
    let k = e.parse::<i64>().unwrap_or(0) + 1 + n as i64;
    let sobe = k >= 0 && d.get(k as usize).is_some_and(|c| *c >= b'5');
    d.resize(k.max(0) as usize, b'0');
    if sobe {
        match d.iter().rposition(|c| *c != b'9') {
            Some(i) => {
                d[i] += 1;
                d[i + 1..].fill(b'0');
            }
            None => {
                d.fill(b'0');
                d.insert(0, b'1');
            }
        }
    }
    let s = format!("{:0>1$}", String::from_utf8_lossy(&d), n + 1);
    let (a, b) = s.split_at(s.len() - n);
    format!("{}{a}{}{b}", if v.is_sign_negative() { "-" } else { "" }, if n > 0 { "." } else { "" })
}
fn real(t: String, v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    // t vem como "1.234e5", com o menor número de dígitos que volta ao mesmo valor
    let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
    let e: i32 = e.parse().unwrap_or(0);
    let (s, m) = m.strip_prefix('-').map_or(("", m), |m| ("-", m));
    let d = m.replace('.', "");
    if v == 0.0 {
        return format!("{s}0.0");
    }
    if (-3..7).contains(&e) {
        if e < 0 {
            return format!("{s}0.{}{d}", "0".repeat((-e - 1) as usize));
        }
        let (a, b) = if d.len() > e as usize + 1 { d.split_at(e as usize + 1) } else { (d.as_str(), "") };
        return format!("{s}{a}{}.{}", "0".repeat((e as usize + 1).saturating_sub(a.len())), if b.is_empty() { "0" } else { b });
    }
    format!("{s}{}.{}E{e}", &d[..1], if d.len() > 1 { &d[1..] } else { "0" })
}
impl Texto for f64 {
    fn texto(&self) -> String {
        real(format!("{self:e}"), *self)
    }
}
impl Texto for f32 {
    fn texto(&self) -> String {
        real(format!("{self:e}"), *self as f64)
    }
}
impl<T: Texto> Texto for Option<T> {
    fn texto(&self) -> String {
        self.as_ref().map_or("null".into(), |x| x.texto())
    }
}
impl<T: Texto + ?Sized> Texto for Rc<T> {
    fn texto(&self) -> String {
        (**self).texto()
    }
}
impl Texto for Ex {
    fn texto(&self) -> String {
        match &self.msg {
            Some(m) => format!("{}: {m}", self.classes[0]),
            None => self.classes[0].clone(),
        }
    }
}

pub fn divide_i32(a: i32, b: i32) -> J<i32> {
    if b == 0 { Err(Ex::nova("java.lang.ArithmeticException", Some("/ by zero".into()))) } else { Ok(a.wrapping_div(b)) }
}
pub fn resto_i32(a: i32, b: i32) -> J<i32> {
    if b == 0 { Err(Ex::nova("java.lang.ArithmeticException", Some("/ by zero".into()))) } else { Ok(a.wrapping_rem(b)) }
}
pub fn divide_i64(a: i64, b: i64) -> J<i64> {
    if b == 0 { Err(Ex::nova("java.lang.ArithmeticException", Some("/ by zero".into()))) } else { Ok(a.wrapping_div(b)) }
}
pub fn resto_i64(a: i64, b: i64) -> J<i64> {
    if b == 0 { Err(Ex::nova("java.lang.ArithmeticException", Some("/ by zero".into()))) } else { Ok(a.wrapping_rem(b)) }
}
/// `Math.clamp` de números inteiros.
pub fn limita(v: i64, a: i32, b: i32) -> J<i32> {
    if a > b {
        return Err(Ex::nova("java.lang.IllegalArgumentException", Some(format!("{a} > {b}"))));
    }
    Ok(v.clamp(a as i64, b as i64) as i32)
}
/// `Math.round`: o meio sempre sobe.
pub fn arredonda(x: f64) -> i64 {
    let f = x.floor();
    (if x - f >= 0.5 { f + 1.0 } else { f }) as i64
}
pub fn le_numero<T: std::str::FromStr>(s: &str) -> J<T> {
    // o Java aceita "+5", e o Rust também; os dois recusam espaços
    s.parse().map_err(|_| Ex::nova("java.lang.NumberFormatException", Some(format!("For input string: \"{s}\""))))
}

// ---- texto: o Java conta em unidades UTF-16 ----

pub fn tamanho(s: &str) -> i32 {
    s.encode_utf16().count() as i32
}
pub fn letra(s: &str, i: i32) -> J<u16> {
    s.encode_utf16().nth(i as usize).filter(|_| i >= 0).ok_or_else(|| Ex::nova("java.lang.StringIndexOutOfBoundsException", Some(format!("Index {i} out of bounds for length {}", tamanho(s)))))
}
pub fn pedaco(s: &str, a: i32, b: i32) -> J<String> {
    let u: Vec<u16> = s.encode_utf16().collect();
    if a < 0 || b < a || b as usize > u.len() {
        return Err(Ex::nova("java.lang.StringIndexOutOfBoundsException", Some(format!("begin {a}, end {b}, length {}", u.len()))));
    }
    Ok(String::from_utf16_lossy(&u[a as usize..b as usize]))
}
/// `substring` até o fim do texto.
pub fn pedaco_de(s: &str, a: i32) -> J<String> {
    pedaco(s, a, tamanho(s))
}
pub fn acha(s: &str, x: &str) -> i32 {
    s.find(x).map_or(-1, |i| tamanho(&s[..i]))
}
pub fn acha_ultimo(s: &str, x: &str) -> i32 {
    s.rfind(x).map_or(-1, |i| tamanho(&s[..i]))
}
/// `indexOf` de um caractere, pelo número dele. Os que passam de 65535 ocupam dois lugares.
pub fn acha_letra(s: &str, c: i32) -> i32 {
    match u16::try_from(c) {
        Ok(c) => s.encode_utf16().position(|x| x == c).map_or(-1, |i| i as i32),
        Err(_) => char::from_u32(c as u32).map_or(-1, |c| acha(s, c.encode_utf8(&mut [0; 4]))),
    }
}
pub fn acha_ultima_letra(s: &str, c: i32) -> i32 {
    match u16::try_from(c) {
        Ok(c) => s.encode_utf16().collect::<Vec<_>>().iter().rposition(|x| *x == c).map_or(-1, |i| i as i32),
        Err(_) => char::from_u32(c as u32).map_or(-1, |c| acha_ultimo(s, c.encode_utf8(&mut [0; 4]))),
    }
}
/// `split` com um separador simples. Com `limite` 0, os vazios do fim somem.
pub fn corta(s: &str, sep: &str, limite: i32) -> Vetor<String> {
    let mut v: Vec<String> = if limite > 0 { s.splitn(limite as usize, sep).map(String::from).collect() } else { s.split(sep).map(String::from).collect() };
    if limite == 0 && v.len() > 1 {
        while v.last().is_some_and(|x| x.is_empty()) {
            v.pop();
        }
    }
    Vetor::de(v)
}
/// `strip`: tira os espaços que o Java considera espaço.
pub fn apara(s: &str) -> String {
    s.trim_matches(espaco).into()
}
/// `trim`: tira das pontas tudo até o espaço comum (U+0020). Espaços fora do ASCII ficam.
pub fn apara_simples(s: &str) -> String {
    s.trim_matches(|c| c <= ' ').into()
}
fn espaco(c: char) -> bool {
    matches!(c, '\t'..='\r' | '\u{1c}'..='\u{1f}') || (c.is_whitespace() && !matches!(c, '\u{85}' | '\u{a0}' | '\u{2007}' | '\u{202f}'))
}
pub fn em_branco(s: &str) -> bool {
    s.chars().all(espaco)
}
pub fn letras<'a>(s: &str) -> Fluxo<'a, i32> {
    Fluxo::de(s.encode_utf16().map(|c| c as i32).collect())
}
pub fn compara(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}
/// `StringBuilder`. Guarda em UTF-16: um emoji pode chegar em duas metades.
#[derive(Clone, Debug, Default)]
pub struct Montador(Rc<RefCell<Vec<u16>>>);
impl Montador {
    pub fn novo(s: &str) -> Montador {
        Montador(Rc::new(RefCell::new(s.encode_utf16().collect())))
    }
    pub fn poe(&self, s: String) -> Montador {
        self.0.borrow_mut().extend(s.encode_utf16());
        self.clone()
    }
    pub fn poe_letra(&self, c: u16) -> Montador {
        self.0.borrow_mut().push(c);
        self.clone()
    }
}
impl Texto for Montador {
    fn texto(&self) -> String {
        String::from_utf16_lossy(&self.0.borrow())
    }
}

// ---- vetores e coleções: copiar a variável não copia o conteúdo, como no Java ----

/// Um vetor do Java (`T[]`). Dois vetores só são iguais se forem o mesmo.
#[derive(Debug)]
pub struct Vetor<T>(pub Rc<RefCell<Vec<T>>>);
impl<T> Clone for Vetor<T> {
    fn clone(&self) -> Self {
        Vetor(self.0.clone())
    }
}
impl<T> PartialEq for Vetor<T> {
    fn eq(&self, o: &Self) -> bool {
        Rc::ptr_eq(&self.0, &o.0)
    }
}
impl<T> Eq for Vetor<T> {}
impl<T> Hash for Vetor<T> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        (Rc::as_ptr(&self.0) as *const u8 as usize).hash(h)
    }
}
impl<T> Texto for Vetor<T> {
    fn texto(&self) -> String {
        format!("[vetor de {}", self.0.borrow().len())
    }
}
impl<T: Clone> Vetor<T> {
    pub fn de(v: Vec<T>) -> Self {
        Vetor(Rc::new(RefCell::new(v)))
    }
    pub fn cheio(n: i32, x: T) -> J<Self> {
        if n < 0 {
            return Err(Ex::nova("java.lang.NegativeArraySizeException", Some(n.to_string())));
        }
        Ok(Self::de(vec![x; n as usize]))
    }
    pub fn tam(&self) -> i32 {
        self.0.borrow().len() as i32
    }
    pub fn em(&self, i: i32) -> J<T> {
        let v = self.0.borrow();
        v.get(i as usize).filter(|_| i >= 0).cloned().ok_or_else(|| indice(i, v.len()))
    }
    pub fn muda(&self, i: i32, x: T) -> J<T> {
        let mut v = self.0.borrow_mut();
        let n = v.len();
        *v.get_mut(i as usize).filter(|_| i >= 0).ok_or_else(|| indice(i, n))? = x.clone();
        Ok(x)
    }
    pub fn itens(&self) -> Vec<T> {
        self.0.borrow().clone()
    }
}
pub fn bytes(s: &str) -> Vetor<i8> {
    Vetor::de(s.bytes().map(|b| b as i8).collect())
}
pub fn u8s(v: &Vetor<i8>) -> Vec<u8> {
    v.0.borrow().iter().map(|b| *b as u8).collect()
}
pub fn i8s(v: Vec<u8>) -> Vetor<i8> {
    Vetor::de(v.into_iter().map(|b| b as i8).collect())
}
pub fn de_utf8(v: &Vetor<i8>) -> String {
    String::from_utf8_lossy(&u8s(v)).into()
}

/// `List`. `fixa` é a lista que o Java não deixa mudar.
#[derive(Debug)]
pub struct Lista<T> {
    v: Rc<RefCell<Vec<T>>>,
    fixa: bool,
}
impl<T> Clone for Lista<T> {
    fn clone(&self) -> Self {
        Lista { v: self.v.clone(), fixa: self.fixa }
    }
}
impl<T: PartialEq> PartialEq for Lista<T> {
    fn eq(&self, o: &Self) -> bool {
        Rc::ptr_eq(&self.v, &o.v) || *self.v.borrow() == *o.v.borrow()
    }
}
impl<T: Eq> Eq for Lista<T> {}
impl<T: Hash> Hash for Lista<T> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.v.borrow().hash(h)
    }
}
impl<T: Texto> Texto for Lista<T> {
    fn texto(&self) -> String {
        format!("[{}]", self.v.borrow().iter().map(Texto::texto).collect::<Vec<_>>().join(", "))
    }
}
impl<T: Clone + PartialEq> Lista<T> {
    pub fn nova(v: Vec<T>) -> Self {
        Lista { v: Rc::new(RefCell::new(v)), fixa: false }
    }
    pub fn fixa(v: Vec<T>) -> Self {
        Lista { fixa: true, ..Self::nova(v) }
    }
    pub fn itens(&self) -> Vec<T> {
        self.v.borrow().clone()
    }
    pub fn tam(&self) -> i32 {
        self.v.borrow().len() as i32
    }
    pub fn vazia(&self) -> bool {
        self.v.borrow().is_empty()
    }
    fn solta(&self) -> J<()> {
        if self.fixa { sem_mudar() } else { Ok(()) }
    }
    pub fn poe(&self, x: T) -> J<bool> {
        self.solta()?;
        self.v.borrow_mut().push(x);
        Ok(true)
    }
    pub fn poe_em(&self, i: i32, x: T) -> J<()> {
        self.solta()?;
        if i < 0 || i > self.tam() {
            return Err(Ex::nova("java.lang.IndexOutOfBoundsException", Some(format!("Index: {i}, Size: {}", self.tam()))));
        }
        self.v.borrow_mut().insert(i as usize, x);
        Ok(())
    }
    pub fn poe_todos(&self, x: Vec<T>) -> J<bool> {
        self.solta()?;
        let m = !x.is_empty();
        self.v.borrow_mut().extend(x);
        Ok(m)
    }
    fn lugar(&self, i: i32) -> J<usize> {
        if i < 0 || i >= self.tam() {
            return Err(Ex::nova("java.lang.IndexOutOfBoundsException", Some(format!("Index {i} out of bounds for length {}", self.tam()))));
        }
        Ok(i as usize)
    }
    pub fn em(&self, i: i32) -> J<T> {
        let i = self.lugar(i)?;
        Ok(self.v.borrow()[i].clone())
    }
    pub fn muda(&self, i: i32, x: T) -> J<T> {
        self.solta()?;
        let i = self.lugar(i)?;
        Ok(std::mem::replace(&mut self.v.borrow_mut()[i], x))
    }
    pub fn tira_em(&self, i: i32) -> J<T> {
        self.solta()?;
        let i = self.lugar(i)?;
        Ok(self.v.borrow_mut().remove(i))
    }
    pub fn tira(&self, x: &T) -> J<bool> {
        self.solta()?;
        let i = self.v.borrow().iter().position(|y| y == x);
        if let Some(i) = i {
            self.v.borrow_mut().remove(i);
        }
        Ok(i.is_some())
    }
    pub fn primeiro(&self) -> J<T> {
        self.v.borrow().first().cloned().ok_or_else(sem_item)
    }
    pub fn ultimo(&self) -> J<T> {
        self.v.borrow().last().cloned().ok_or_else(sem_item)
    }
    pub fn tira_primeiro(&self) -> J<T> {
        self.solta()?;
        self.primeiro()?;
        Ok(self.v.borrow_mut().remove(0))
    }
    pub fn tira_ultimo(&self) -> J<T> {
        self.solta()?;
        self.v.borrow_mut().pop().ok_or_else(sem_item)
    }
    pub fn tem(&self, x: &T) -> bool {
        self.v.borrow().contains(x)
    }
    pub fn onde(&self, x: &T) -> i32 {
        self.v.borrow().iter().position(|y| y == x).map_or(-1, |i| i as i32)
    }
    pub fn limpa(&self) -> J<()> {
        self.solta()?;
        self.v.borrow_mut().clear();
        Ok(())
    }
    pub fn virada(&self) -> Self {
        Lista { fixa: self.fixa, ..Self::nova(self.v.borrow().iter().rev().cloned().collect()) }
    }
    /// `subList`, só para leitura: mudar o pedaço não muda a lista.
    pub fn pedaco(&self, a: i32, b: i32) -> J<Self> {
        if a < 0 || b > self.tam() || a > b {
            return Err(Ex::nova("java.lang.IndexOutOfBoundsException", Some(format!("fromIndex: {a}, toIndex: {b}, size: {}", self.tam()))));
        }
        Ok(Self::fixa(self.v.borrow()[a as usize..b as usize].to_vec()))
    }
}

/// Como o conjunto guarda a ordem. A do `HashSet` o Java não garante; aqui é a de entrada.
type Ordem<T> = Option<fn(&T, &T) -> Ordering>;

/// `Set`: `HashSet`, `LinkedHashSet` e `TreeSet`.
#[derive(Debug)]
pub struct Conjunto<T> {
    v: Rc<RefCell<(Vec<T>, HashSet<T>)>>,
    ordem: Ordem<T>,
    fixo: bool,
}
impl<T> Clone for Conjunto<T> {
    fn clone(&self) -> Self {
        Conjunto { v: self.v.clone(), ordem: self.ordem, fixo: self.fixo }
    }
}
impl<T: Eq + Hash> PartialEq for Conjunto<T> {
    fn eq(&self, o: &Self) -> bool {
        Rc::ptr_eq(&self.v, &o.v) || self.v.borrow().1 == o.v.borrow().1
    }
}
impl<T: Eq + Hash> Eq for Conjunto<T> {}
impl<T: Hash> Hash for Conjunto<T> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.v.borrow().0.len().hash(h)
    }
}
impl<T: Texto> Texto for Conjunto<T> {
    fn texto(&self) -> String {
        format!("[{}]", self.v.borrow().0.iter().map(Texto::texto).collect::<Vec<_>>().join(", "))
    }
}
impl<T: Clone + Eq + Hash> Conjunto<T> {
    pub fn novo(v: Vec<T>) -> Self {
        let c = Conjunto { v: Rc::new(RefCell::new((vec![], HashSet::new()))), ordem: None, fixo: false };
        c.junta(v);
        c
    }
    pub fn fixo(v: Vec<T>) -> Self {
        Conjunto { fixo: true, ..Self::novo(v) }
    }
    /// `Set.of`, que não aceita repetidos.
    pub fn unico(v: Vec<T>, nome: fn(&T) -> String) -> J<Self> {
        let mut s = HashSet::new();
        match v.iter().find(|x| !s.insert(*x)) {
            Some(x) => ruim(format!("duplicate element: {}", nome(x))),
            None => Ok(Self::fixo(v)),
        }
    }
    pub fn ordenado(v: Vec<T>) -> Self
    where
        T: Ordenavel,
    {
        let c = Conjunto { ordem: Some(T::ordem), ..Self::novo(vec![]) };
        c.junta(v);
        c
    }
    fn junta(&self, v: Vec<T>) -> bool {
        let mut m = false;
        let mut s = self.v.borrow_mut();
        for x in v {
            if s.1.insert(x.clone()) {
                m = true;
                let i = self.ordem.map_or(s.0.len(), |f| s.0.partition_point(|y| f(y, &x) == Ordering::Less));
                s.0.insert(i, x);
            }
        }
        m
    }
    fn solto(&self) -> J<()> {
        if self.fixo { sem_mudar() } else { Ok(()) }
    }
    pub fn itens(&self) -> Vec<T> {
        self.v.borrow().0.clone()
    }
    pub fn tam(&self) -> i32 {
        self.v.borrow().0.len() as i32
    }
    pub fn vazio(&self) -> bool {
        self.v.borrow().0.is_empty()
    }
    pub fn tem(&self, x: &T) -> bool {
        self.v.borrow().1.contains(x)
    }
    pub fn poe(&self, x: T) -> J<bool> {
        self.solto()?;
        Ok(self.junta(vec![x]))
    }
    pub fn poe_todos(&self, x: Vec<T>) -> J<bool> {
        self.solto()?;
        Ok(self.junta(x))
    }
    pub fn tira(&self, x: &T) -> J<bool> {
        self.solto()?;
        let mut s = self.v.borrow_mut();
        let m = s.1.remove(x);
        if m {
            s.0.retain(|y| y != x);
        }
        Ok(m)
    }
    pub fn tira_todos(&self, x: Vec<T>) -> J<bool> {
        self.solto()?;
        let mut m = false;
        for y in x {
            m |= self.tira(&y)?;
        }
        Ok(m)
    }
    pub fn limpa(&self) -> J<()> {
        self.solto()?;
        *self.v.borrow_mut() = (vec![], HashSet::new());
        Ok(())
    }
}

/// Tipos com ordem natural no Java.
pub trait Ordenavel {
    fn ordem(a: &Self, b: &Self) -> Ordering;
}
impl Ordenavel for String {
    fn ordem(a: &Self, b: &Self) -> Ordering {
        compara(a, b)
    }
}
macro_rules! ordem_igual {
    ($($t:ty),*) => { $(impl Ordenavel for $t { fn ordem(a: &Self, b: &Self) -> Ordering { a.cmp(b) } })* };
}
ordem_igual!(i8, i16, u16, i32, i64, bool);

/// `Collection`: uma lista ou um conjunto.
#[derive(Clone, Debug)]
pub enum Colecao<T> {
    L(Lista<T>),
    C(Conjunto<T>),
}
impl<T: Clone + Eq + Hash> Colecao<T> {
    pub fn itens(&self) -> Vec<T> {
        match self {
            Colecao::L(x) => x.itens(),
            Colecao::C(x) => x.itens(),
        }
    }
    pub fn tam(&self) -> i32 {
        self.itens().len() as i32
    }
    pub fn vazia(&self) -> bool {
        self.tam() == 0
    }
    pub fn tem(&self, x: &T) -> bool {
        match self {
            Colecao::L(y) => y.tem(x),
            Colecao::C(y) => y.tem(x),
        }
    }
}

/// `Map`: `HashMap` e `LinkedHashMap`, na ordem de entrada.
#[derive(Debug)]
pub struct Mapa<K, V> {
    v: Rc<RefCell<(Vec<K>, HashMap<K, V>)>>,
    fixo: bool,
}
impl<K, V> Clone for Mapa<K, V> {
    fn clone(&self) -> Self {
        Mapa { v: self.v.clone(), fixo: self.fixo }
    }
}
impl<K: Clone + Eq + Hash, V: Clone> Mapa<K, V> {
    pub fn novo(v: Vec<(K, V)>) -> Self {
        let m = Mapa { v: Rc::new(RefCell::new((vec![], HashMap::new()))), fixo: false };
        for (a, b) in v {
            m.junta(a, b);
        }
        m
    }
    pub fn fixo(v: Vec<(K, V)>) -> Self {
        Mapa { fixo: true, ..Self::novo(v) }
    }
    /// `Map.of`, que não aceita chaves repetidas.
    pub fn unico(v: Vec<(K, V)>, nome: fn(&K) -> String) -> J<Self> {
        let mut s = HashSet::new();
        match v.iter().find(|x| !s.insert(&x.0)) {
            Some(x) => ruim(format!("duplicate key: {}", nome(&x.0))),
            None => Ok(Self::fixo(v)),
        }
    }
    fn junta(&self, a: K, b: V) -> Option<V> {
        let mut s = self.v.borrow_mut();
        let o = s.1.insert(a.clone(), b);
        if o.is_none() {
            s.0.push(a);
        }
        o
    }
    fn solto(&self) -> J<()> {
        if self.fixo { sem_mudar() } else { Ok(()) }
    }
    pub fn em(&self, k: &K) -> Option<V> {
        self.v.borrow().1.get(k).cloned()
    }
    pub fn em_ou(&self, k: &K, outro: V) -> V {
        self.em(k).unwrap_or(outro)
    }
    pub fn poe(&self, k: K, v: V) -> J<Option<V>> {
        self.solto()?;
        Ok(self.junta(k, v))
    }
    pub fn tira(&self, k: &K) -> J<Option<V>> {
        self.solto()?;
        let mut s = self.v.borrow_mut();
        s.0.retain(|x| x != k);
        Ok(s.1.remove(k))
    }
    pub fn tem(&self, k: &K) -> bool {
        self.v.borrow().1.contains_key(k)
    }
    pub fn tam(&self) -> i32 {
        self.v.borrow().0.len() as i32
    }
    pub fn pares(&self) -> Vec<(K, V)> {
        let s = self.v.borrow();
        s.0.iter().filter_map(|k| Some((k.clone(), s.1.get(k)?.clone()))).collect()
    }
    pub fn limpa(&self) -> J<()> {
        self.solto()?;
        *self.v.borrow_mut() = (vec![], HashMap::new());
        Ok(())
    }
    pub fn chaves(&self) -> Conjunto<K> {
        Conjunto::fixo(self.v.borrow().0.clone())
    }
}

/// Números que `sum` soma, dando a volta como no Java.
pub trait Somavel: Sized {
    const ZERO: Self;
    fn mais(self, o: Self) -> Self;
}
impl Somavel for i32 {
    const ZERO: i32 = 0;
    fn mais(self, o: i32) -> i32 {
        self.wrapping_add(o)
    }
}
impl Somavel for i64 {
    const ZERO: i64 = 0;
    fn mais(self, o: i64) -> i64 {
        self.wrapping_add(o)
    }
}

/// `Stream`: cada item passa por todos os passos antes do próximo, como no Java.
pub struct Fluxo<'a, T>(Box<dyn Iterator<Item = J<T>> + 'a>);
impl<'a, T: Clone + 'a> Fluxo<'a, T> {
    pub fn de(v: Vec<T>) -> Self {
        Fluxo(Box::new(v.into_iter().map(Ok)))
    }
    pub fn filtra(self, mut f: impl FnMut(T) -> J<bool> + 'a) -> Self {
        Fluxo(Box::new(self.0.filter_map(move |x| match x.and_then(|x| Ok((f(x.clone())?, x))) {
            Ok((true, x)) => Some(Ok(x)),
            Ok(_) => None,
            Err(e) => Some(Err(e)),
        })))
    }
    pub fn troca<U: Clone + 'a>(self, mut f: impl FnMut(T) -> J<U> + 'a) -> Fluxo<'a, U> {
        Fluxo(Box::new(self.0.map(move |x| f(x?))))
    }
    pub fn itens(self) -> J<Vec<T>> {
        self.0.collect()
    }
    pub fn algum(self, mut f: impl FnMut(T) -> J<bool>) -> J<bool> {
        for x in self.0 {
            if f(x?)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    pub fn todos(self, mut f: impl FnMut(T) -> J<bool>) -> J<bool> {
        self.algum(|x| Ok(!f(x)?)).map(|x| !x)
    }
    pub fn cada(self, mut f: impl FnMut(T) -> J<()>) -> J<()> {
        for x in self.0 {
            f(x?)?;
        }
        Ok(())
    }
    pub fn primeiro(mut self) -> J<Option<T>> {
        self.0.next().transpose()
    }
    pub fn soma(self) -> J<T>
    where
        T: Somavel,
    {
        Ok(self.itens()?.into_iter().fold(T::ZERO, T::mais))
    }
    pub fn conta(self) -> J<i64> {
        self.itens().map(|v| v.len() as i64)
    }
    pub fn pula(self, n: i64) -> Self {
        Fluxo(Box::new(self.0.skip(n as usize)))
    }
    pub fn ate(self, n: i64) -> Self {
        Fluxo(Box::new(self.0.take(n as usize)))
    }
    pub fn ordena(self) -> J<Self>
    where
        T: Ordenavel,
    {
        let mut v = self.itens()?;
        v.sort_by(T::ordem);
        Ok(Self::de(v))
    }
    pub fn ordena_por(self, mut f: impl FnMut(&T, &T) -> J<Ordering>) -> J<Self> {
        let (mut v, mut erro) = (self.itens()?, None);
        v.sort_by(|a, b| f(a, b).unwrap_or_else(|e| {
            erro.get_or_insert(e);
            Ordering::Equal
        }));
        erro.map_or(Ok(Self::de(v)), Err)
    }
    pub fn unicos(self) -> Self
    where
        T: Eq + Hash,
    {
        let mut s = HashSet::new();
        self.filtra(move |x| Ok(s.insert(x)))
    }
}

// ---- caminhos e arquivos ----

/// `Path`.
#[derive(Clone, Debug)]
pub struct Caminho(pub PathBuf);
impl Caminho {
    /// No Windows, maiúscula e minúscula são o mesmo caminho.
    fn chave(&self) -> String {
        let s = self.0.to_string_lossy().into_owned();
        if cfg!(windows) { s.to_lowercase() } else { s }
    }
    pub fn de(s: &str) -> J<Caminho> {
        let resto = if cfg!(windows) && s.as_bytes().get(1) == Some(&b':') { &s[2..] } else { s };
        if let Some(c) = resto.chars().find(|c| *c == '\0' || (cfg!(windows) && ((*c as u32) < 32 || "<>:\"|?*".contains(*c)))) {
            return Err(Ex::nova("java.nio.file.InvalidPathException", Some(format!("Illegal char <{c}>: {s}"))));
        }
        if cfg!(windows) && resto.split(['/', '\\']).any(|p| p.ends_with(' ')) {
            return Err(Ex::nova("java.nio.file.InvalidPathException", Some(format!("Trailing char < >: {s}"))));
        }
        // o Java tira barras repetidas e a do fim, e usa a do sistema
        Ok(Caminho(limpa(&PathBuf::from(s), false)))
    }
    pub fn junta(&self, s: &str) -> J<Caminho> {
        Ok(self.junta_caminho(&Caminho::de(s)?))
    }
    pub fn junta_caminho(&self, o: &Caminho) -> Caminho {
        if o.0.as_os_str().is_empty() { self.clone() } else { Caminho(self.0.join(&o.0)) }
    }
    pub fn pai(&self) -> Option<Caminho> {
        self.0.parent().filter(|p| !p.as_os_str().is_empty()).map(|p| Caminho(p.into()))
    }
    pub fn irmao(&self, s: &str) -> J<Caminho> {
        match self.pai() {
            Some(p) => p.junta(s),
            None => Caminho::de(s),
        }
    }
    pub fn nome(&self) -> Option<Caminho> {
        match self.0.components().next_back() {
            None => Some(self.clone()),
            Some(Component::RootDir | Component::Prefix(_)) => None,
            Some(c) => Some(Caminho(PathBuf::from(c.as_os_str()))),
        }
    }
    pub fn absoluto(&self) -> Caminho {
        if self.0.is_absolute() { self.clone() } else { Caminho(limpa(&std::env::current_dir().unwrap_or_default().join(&self.0), false)) }
    }
    pub fn normal(&self) -> Caminho {
        Caminho(limpa(&self.0, true))
    }
    pub fn comeca(&self, o: &Caminho) -> bool {
        Path::new(&self.chave()).starts_with(o.chave())
    }
    pub fn relativo(&self, o: &Caminho) -> J<Caminho> {
        if self.0.is_absolute() != o.0.is_absolute() {
            return Err(Ex::nova("java.lang.IllegalArgumentException", Some("'other' is different type of Path".into())));
        }
        let (a, b): (Vec<_>, Vec<_>) = (self.0.components().collect(), o.0.components().collect());
        let igual = |x: &Component, y: &Component| Caminho(PathBuf::from(x.as_os_str())) == Caminho(PathBuf::from(y.as_os_str()));
        let n = a.iter().zip(&b).take_while(|(x, y)| igual(x, y)).count();
        if self.0.is_absolute() && n == 0 {
            return Err(Ex::nova("java.lang.IllegalArgumentException", Some("'other' has different root".into())));
        }
        Ok(Caminho(a[n..].iter().map(|_| Component::ParentDir).chain(b[n..].iter().copied()).collect()))
    }
}
fn limpa(p: &Path, pontos: bool) -> PathBuf {
    let mut v: Vec<Component> = vec![];
    // components() já tira barras repetidas e "."; o "." do começo só sai em normalize()
    for c in p.components() {
        match c {
            Component::CurDir if pontos => {}
            Component::ParentDir if pontos => match v.last() {
                Some(Component::Normal(_)) => {
                    v.pop();
                }
                Some(Component::RootDir) => {}
                _ => v.push(c),
            },
            _ => v.push(c),
        }
    }
    v.into_iter().collect()
}
impl PartialEq for Caminho {
    fn eq(&self, o: &Self) -> bool {
        self.chave() == o.chave()
    }
}
impl Eq for Caminho {}
impl Hash for Caminho {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.chave().hash(h)
    }
}
impl Ordenavel for Caminho {
    fn ordem(a: &Self, b: &Self) -> Ordering {
        compara(&a.chave(), &b.chave())
    }
}
impl Texto for Caminho {
    fn texto(&self) -> String {
        self.0.to_string_lossy().into()
    }
}

pub fn io(e: std::io::Error, p: &Caminho) -> Ex {
    let c = match e.kind() {
        ErrorKind::NotFound => "java.nio.file.NoSuchFileException",
        ErrorKind::AlreadyExists => "java.nio.file.FileAlreadyExistsException",
        ErrorKind::DirectoryNotEmpty => "java.nio.file.DirectoryNotEmptyException",
        ErrorKind::PermissionDenied => "java.nio.file.AccessDeniedException",
        _ => return Ex::nova("java.nio.file.FileSystemException", Some(format!("{}: {e}", p.texto()))),
    };
    Ex::nova(c, Some(p.texto()))
}
pub mod arquivos {
    use super::*;
    pub fn existe(p: &Caminho) -> bool {
        p.0.exists()
    }
    pub fn eh_arquivo(p: &Caminho) -> bool {
        p.0.is_file()
    }
    pub fn eh_pasta(p: &Caminho) -> bool {
        p.0.is_dir()
    }
    pub fn tamanho(p: &Caminho) -> J<i64> {
        fs::metadata(&p.0).map(|m| m.len() as i64).map_err(|e| io(e, p))
    }
    /// `getLastModifiedTime(p).toMillis()`
    pub fn mudou(p: &Caminho) -> J<i64> {
        let t = fs::metadata(&p.0).and_then(|m| m.modified()).map_err(|e| io(e, p))?;
        Ok(match t.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_millis() as i64,
            Err(e) => -(e.duration().as_nanos().div_ceil(1_000_000) as i64),
        })
    }
    pub fn cria_pastas(p: &Caminho) -> J<Caminho> {
        fs::create_dir_all(&p.0).map_err(|e| io(e, p))?;
        Ok(p.clone())
    }
    pub fn apaga(p: &Caminho) -> J<()> {
        let m = fs::symlink_metadata(&p.0).map_err(|e| io(e, p))?;
        if m.is_dir() { fs::remove_dir(&p.0) } else { fs::remove_file(&p.0) }.map_err(|e| io(e, p))
    }
    pub fn apaga_se_existe(p: &Caminho) -> J<bool> {
        match apaga(p) {
            Err(e) if e.eh("java.nio.file.NoSuchFileException") => Ok(false),
            r => r.map(|_| true),
        }
    }
    pub fn le_bytes(p: &Caminho) -> J<Vec<u8>> {
        fs::read(&p.0).map_err(|e| io(e, p))
    }
    pub fn le_texto(p: &Caminho) -> J<String> {
        String::from_utf8(le_bytes(p)?).map_err(|_| Ex::nova("java.nio.charset.MalformedInputException", Some("Input length = 1".into())))
    }
    pub fn le_linhas(p: &Caminho) -> J<Lista<String>> {
        let t = le_texto(p)?.replace("\r\n", "\n").replace('\r', "\n");
        let mut v: Vec<String> = t.split('\n').map(String::from).collect();
        if v.last().is_some_and(|x| x.is_empty()) {
            v.pop();
        }
        Ok(Lista::nova(v))
    }
    pub fn escreve(p: &Caminho, b: &[u8]) -> J<Caminho> {
        fs::write(&p.0, b).map_err(|e| io(e, p))?;
        Ok(p.clone())
    }
    fn livre(b: &Caminho, troca: bool) -> J<()> {
        if !troca && fs::symlink_metadata(&b.0).is_ok() {
            return Err(Ex::nova("java.nio.file.FileAlreadyExistsException", Some(b.texto())));
        }
        Ok(())
    }
    /// `atomico` troca o destino que já existe, como no Windows e no Linux.
    pub fn move_para(a: &Caminho, b: &Caminho, atomico: bool, troca: bool) -> J<Caminho> {
        livre(b, atomico || troca)?;
        fs::rename(&a.0, &b.0).map_err(|e| {
            let m = Ex::nova("", Some(format!("{} -> {}", a.texto(), b.texto()))).msg;
            Ex { msg: m, ..io(e, a) }
        })?;
        Ok(b.clone())
    }
    pub fn copia(a: &Caminho, b: &Caminho, troca: bool) -> J<Caminho> {
        livre(b, troca)?;
        fs::copy(&a.0, &b.0).map_err(|e| io(e, a))?;
        Ok(b.clone())
    }
    pub fn lista<'a>(p: &Caminho) -> J<Fluxo<'a, Caminho>> {
        let mut v = vec![];
        for e in fs::read_dir(&p.0).map_err(|e| io(e, p))? {
            v.push(Caminho(e.map_err(|e| io(e, p))?.path()));
        }
        Ok(Fluxo::de(v))
    }
    pub fn abre(p: &Caminho, cria: bool, escreve: bool, zera: bool) -> J<Canal> {
        let f = fs::OpenOptions::new().read(!escreve).write(escreve).create(cria && escreve).truncate(zera).open(&p.0).map_err(|e| io(e, p))?;
        Ok(Canal(Rc::new(f), p.clone()))
    }
    pub fn entrada(p: &Caminho) -> J<Entrada> {
        let f = fs::File::open(&p.0).map_err(|e| io(e, p))?;
        Ok(Entrada(Rc::new(RefCell::new(Dentro { de: Box::new(f), soma: None }))))
    }
}

/// `FileChannel`. Fecha quando a última variável some.
#[derive(Clone, Debug)]
pub struct Canal(Rc<fs::File>, Caminho);
impl Canal {
    pub fn escreve(&self, b: &Bytes) -> J<i32> {
        let mut s = b.0.borrow_mut();
        let n = (&*self.0).write(&s.0[s.1..]).map_err(|e| io(e, &self.1))?;
        s.1 += n;
        Ok(n as i32)
    }
    pub fn grava(&self) -> J<()> {
        self.0.sync_all().map_err(|e| io(e, &self.1))
    }
    /// Devolve `None` se outro programa está com o arquivo.
    pub fn tranca(&self) -> J<Option<Tranca>> {
        match self.0.try_lock() {
            Ok(()) => Ok(Some(Tranca(Rc::new(Solta(self.clone()))))),
            Err(fs::TryLockError::WouldBlock) => Ok(None),
            Err(fs::TryLockError::Error(e)) => Err(io(e, &self.1)),
        }
    }
}
/// `FileLock`.
#[derive(Clone, Debug)]
pub struct Tranca(Rc<Solta>);
#[derive(Debug)]
struct Solta(Canal);
impl Drop for Solta {
    fn drop(&mut self) {
        let _ = self.0 .0.unlock();
    }
}

/// `ByteBuffer`, só o que os mods usam para escrever.
#[derive(Clone, Debug)]
pub struct Bytes(Rc<RefCell<(Vec<u8>, usize)>>);
impl Bytes {
    pub fn de(v: &Vetor<i8>) -> Bytes {
        Bytes(Rc::new(RefCell::new((u8s(v), 0))))
    }
    pub fn resta(&self) -> bool {
        let s = self.0.borrow();
        s.1 < s.0.len()
    }
    fn n<const N: usize>(&self, i: i32) -> J<[u8; N]> {
        let s = self.0.borrow();
        s.0.get(i as usize..(i as usize).wrapping_add(N)).filter(|_| i >= 0).map(|x| x.try_into().unwrap()).ok_or_else(|| Ex::nova("java.lang.IndexOutOfBoundsException", None))
    }
    pub fn int(&self, i: i32) -> J<i32> {
        self.n(i).map(i32::from_be_bytes)
    }
    pub fn long(&self, i: i32) -> J<i64> {
        self.n(i).map(i64::from_be_bytes)
    }
}

struct Dentro {
    de: Box<dyn Read>,
    soma: Option<Soma>,
}
/// `InputStream`, com a soma do `DigestInputStream` quando ela existe.
#[derive(Clone)]
pub struct Entrada(Rc<RefCell<Dentro>>);
impl Entrada {
    /// `ByteArrayInputStream`.
    pub fn de(v: Vec<u8>) -> Entrada {
        Entrada(Rc::new(RefCell::new(Dentro { de: Box::new(std::io::Cursor::new(v)), soma: None })))
    }
    pub fn com_soma(self, s: Soma) -> Entrada {
        Entrada(Rc::new(RefCell::new(Dentro { de: Box::new(self), soma: Some(s) })))
    }
    pub fn soma(&self) -> Option<Soma> {
        self.0.borrow().soma.clone()
    }
    pub fn tudo(&self) -> J<Vec<u8>> {
        let mut v = vec![];
        self.clone().read_to_end(&mut v).map_err(|e| Ex::nova("java.io.IOException", Some(e.to_string())))?;
        Ok(v)
    }
}
impl Read for Entrada {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let mut s = self.0.borrow_mut();
        let n = s.de.read(b)?;
        if let Some(x) = &s.soma {
            x.0.borrow_mut().poe(&b[..n]);
        }
        Ok(n)
    }
}

/// `MessageDigest` de SHA-256.
#[derive(Clone)]
pub struct Soma(Rc<RefCell<Sha256>>);
impl Soma {
    pub fn nova(nome: &str) -> J<Soma> {
        if nome != "SHA-256" {
            return Err(Ex::nova("java.security.NoSuchAlgorithmException", Some(format!("{nome} MessageDigest not available"))));
        }
        Ok(Soma(Rc::new(RefCell::new(Sha256::novo()))))
    }
    pub fn poe(&self, b: &Vetor<i8>) {
        self.0.borrow_mut().poe(&u8s(b));
    }
    pub fn fecha(&self) -> Vetor<i8> {
        let s = self.0.replace(Sha256::novo());
        i8s(s.fecha())
    }
}
pub fn hexa(v: &Vetor<i8>) -> String {
    u8s(v).iter().map(|b| format!("{b:02x}")).collect()
}

struct Sha256 {
    h: [u32; 8],
    resto: Vec<u8>,
    n: u64,
}
impl Sha256 {
    fn novo() -> Self {
        Sha256 { h: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19], resto: vec![], n: 0 }
    }
    fn poe(&mut self, b: &[u8]) {
        self.n += b.len() as u64;
        self.resto.extend_from_slice(b);
        let cheios = self.resto.len() / 64 * 64;
        let v: Vec<u8> = self.resto.drain(..cheios).collect();
        v.chunks_exact(64).for_each(|c| self.bloco(c));
    }
    fn bloco(&mut self, b: &[u8]) {
        const K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
        ];
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([b[i * 4], b[i * 4 + 1], b[i * 4 + 2], b[i * 4 + 3]]);
        }
        for i in 16..64 {
            let a = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let c = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(a).wrapping_add(w[i - 7]).wrapping_add(c);
        }
        let mut s = self.h;
        for i in 0..64 {
            let e1 = s[4].rotate_right(6) ^ s[4].rotate_right(11) ^ s[4].rotate_right(25);
            let ch = (s[4] & s[5]) ^ (!s[4] & s[6]);
            let t1 = s[7].wrapping_add(e1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let e0 = s[0].rotate_right(2) ^ s[0].rotate_right(13) ^ s[0].rotate_right(22);
            let mj = (s[0] & s[1]) ^ (s[0] & s[2]) ^ (s[1] & s[2]);
            s = [t1.wrapping_add(e0.wrapping_add(mj)), s[0], s[1], s[2], s[3].wrapping_add(t1), s[4], s[5], s[6]];
        }
        for i in 0..8 {
            self.h[i] = self.h[i].wrapping_add(s[i]);
        }
    }
    fn fecha(mut self) -> Vec<u8> {
        let bits = self.n * 8;
        let mut f = vec![0x80u8];
        while (self.resto.len() + f.len()) % 64 != 56 {
            f.push(0);
        }
        f.extend(bits.to_be_bytes());
        self.poe(&f);
        self.h.iter().flat_map(|x| x.to_be_bytes()).collect()
    }
}
