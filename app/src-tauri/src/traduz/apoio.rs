//! Apoio do código convertido pelo JRUST Studio: o pedaço da biblioteca do Java que o mod usa,
//! com o mesmo comportamento. Licença MIT.
#![allow(dead_code, clippy::all)]

use std::any::{Any, TypeId};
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
    ("java.lang.IllegalThreadStateException", "java.lang.IllegalArgumentException"),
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
    ("java.util.ConcurrentModificationException", "java.lang.RuntimeException"),
    ("java.io.UncheckedIOException", "java.lang.RuntimeException"),
    ("java.io.IOException", "java.lang.Exception"),
    ("java.io.FileNotFoundException", "java.io.IOException"),
    ("java.io.EOFException", "java.io.IOException"),
    ("java.util.zip.ZipException", "java.io.IOException"),
    ("java.lang.ClassCastException", "java.lang.RuntimeException"),
    ("java.util.concurrent.CompletionException", "java.lang.RuntimeException"),
    ("java.util.IllegalFormatException", "java.lang.IllegalArgumentException"),
    ("java.util.UnknownFormatConversionException", "java.util.IllegalFormatException"),
    ("java.util.MissingFormatArgumentException", "java.util.IllegalFormatException"),
    ("java.util.IllegalFormatConversionException", "java.util.IllegalFormatException"),
    ("java.lang.Error", "java.lang.Throwable"),
    ("java.lang.LinkageError", "java.lang.Error"),
    ("java.lang.ExceptionInInitializerError", "java.lang.LinkageError"),
    ("java.lang.NoClassDefFoundError", "java.lang.LinkageError"),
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
/// Se os campos estáticos de uma classe já receberam o valor.
#[derive(Default)]
pub struct Carga(std::cell::RefCell<Option<bool>>);
impl Carga {
    /// Calcula, na ordem, os que podem falhar. O Java faz isso no primeiro uso da classe, uma vez só. Um que o
    /// tradutor não fez não impede a classe: quem o lê é que recebe o motivo.
    pub fn carrega(&self, classe: &str, campos: &[fn() -> J<()>]) -> J<()> {
        match *self.0.borrow() {
            Some(true) => return Ok(()),
            Some(false) => return Err(Ex::nova("java.lang.NoClassDefFoundError", Some(format!("Could not initialize class {classe}")))),
            None => {}
        }
        self.0.replace(Some(true));
        for f in campos {
            if let Err(e) = f() {
                if e.eh(NAO_CONVERTIDO) {
                    continue;
                }
                self.0.replace(Some(false));
                return Err(if e.eh("java.lang.Exception") { Ex::nova("java.lang.ExceptionInInitializerError", None).com_causa(e) } else { e });
            }
        }
        Ok(())
    }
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
/// `Optional.orElseThrow` com uma exceção escolhida pelo mod.
pub fn ou_lanca<T>(x: Option<T>, erro: impl FnOnce() -> J<Ex>) -> J<T> {
    x.map_or_else(|| Err(erro()?), Ok)
}
/// `java.home`. O jogo convertido não roda dentro de um Java: vale o mais novo do computador, contando os que
/// o Minecraft baixa. Vazia quando não há Java.
pub fn java_home() -> String {
    use std::path::PathBuf;
    let nome = format!("java{}", std::env::consts::EXE_SUFFIX);
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut v: Vec<PathBuf> = var("JAVA_HOME").into_iter().collect();
    // o `java` do PATH pode ser um atalho; o de verdade fica em `bin`, na pasta do Java
    v.extend(std::env::var_os("PATH").iter().flat_map(|p| std::env::split_paths(p).collect::<Vec<_>>()).filter_map(|p| {
        let j = p.join(&nome).canonicalize().ok()?;
        Some(j.parent().filter(|b| b.ends_with("bin"))?.parent()?.to_path_buf())
    }));
    let dentro = |d: PathBuf| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let launcher = [
        var("APPDATA").map(|p| p.join(".minecraft")),
        var("ProgramFiles(x86)").map(|p| p.join("Minecraft Launcher")),
        var("LOCALAPPDATA").map(|p| p.join(r"Packages\Microsoft.4297127D64EC6_8wekyb3d8bbwe\LocalCache\Local")),
        var("HOME").map(|p| p.join(".minecraft")),
    ];
    // runtime/java-runtime-x/windows-x64/java-runtime-x
    let baixados = launcher.into_iter().flatten().flat_map(|p| dentro(p.join("runtime"))).flat_map(dentro).flat_map(dentro);
    v.extend(baixados.filter(|p| p.join("bin").join(&nome).is_file()));
    java_mais_novo(v)
}
/// Das pastas de Java, a da versão mais nova; na mesma versão, a primeira.
pub fn java_mais_novo(v: Vec<std::path::PathBuf>) -> String {
    // o arquivo `release` traz JAVA_VERSION="25.0.1", e "1.8.0_202" nos antigos
    let versao = |p: &std::path::PathBuf| -> u32 {
        let t = std::fs::read_to_string(p.join("release")).unwrap_or_default();
        let n = t.lines().find_map(|l| l.strip_prefix("JAVA_VERSION=")).unwrap_or("").trim_matches('"');
        n.strip_prefix("1.").unwrap_or(n).split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse().ok()).unwrap_or(0)
    };
    let p = v.into_iter().rev().max_by_key(versao);
    p.map_or(String::new(), |p| p.to_string_lossy().trim_start_matches(r"\\?\").to_string())
}
/// `ProcessHandle.current().info().startInstant()`, em milésimos e com a mesma conta que o Java faz:
/// quem recebe o número pode comparar com o que outro Java lê.
#[cfg(windows)]
pub fn comeco_do_processo() -> Option<i64> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn GetProcessTimes(p: isize, criou: *mut [u32; 2], saiu: *mut [u32; 2], nucleo: *mut [u32; 2], usuario: *mut [u32; 2]) -> i32;
    }
    let mut t = [[0u32; 2]; 4];
    let [a, b, c, d] = &mut t;
    // SAFETY: os quatro ponteiros são de `FILETIME`, dois u32 cada, e vivem até a volta.
    let deu = unsafe { GetProcessTimes(GetCurrentProcess(), a, b, c, d) };
    let n = (t[0][1] as i64) << 32 | t[0][0] as i64;
    (deu != 0).then_some((n - 116_444_736_000_000_000) / 10_000)
}
#[cfg(target_os = "linux")]
pub fn comeco_do_processo() -> Option<i64> {
    let eu = std::fs::read_to_string("/proc/self/stat").ok()?;
    // o nome do programa vem entre parênteses e pode ter espaços; o começo é o 20º número depois dele, a 100 por segundo
    let n: i64 = eu.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()?;
    let ligou: i64 = std::fs::read_to_string("/proc/stat").ok()?.lines().find_map(|l| l.strip_prefix("btime ")?.trim().parse().ok())?;
    Some(ligou * 1000 + n * 10)
}
#[cfg(not(any(windows, target_os = "linux")))]
pub fn comeco_do_processo() -> Option<i64> {
    None
}
#[derive(Debug, Default)]
struct Pedido {
    linha: Vec<String>,
    pasta: Option<Caminho>,
    saida: Option<Caminho>,
    junta: bool,
}
/// `ProcessBuilder`.
#[derive(Clone, Debug)]
pub struct Chamada(Rc<RefCell<Pedido>>);
impl Chamada {
    pub fn nova(linha: Vec<String>) -> Self {
        Chamada(Rc::new(RefCell::new(Pedido { linha, ..Default::default() })))
    }
    pub fn pasta(&self, p: Caminho) -> Self {
        self.0.borrow_mut().pasta = Some(p);
        self.clone()
    }
    pub fn saida(&self, p: Caminho) -> Self {
        self.0.borrow_mut().saida = Some(p);
        self.clone()
    }
    pub fn junta(&self, sim: bool) -> Self {
        self.0.borrow_mut().junta = sim;
        self.clone()
    }
    pub fn comeca(&self) -> J<Processo> {
        use std::process::{Command, Stdio};
        let p = self.0.borrow();
        let Some(programa) = p.linha.first() else { return Err(Ex::nova("java.lang.IndexOutOfBoundsException", Some("Index 0 out of bounds for length 0".into()))) };
        let onde = p.pasta.as_ref().map_or(String::new(), |d| format!(" (in directory \"{}\")", d.texto()));
        let ruim = |e: std::io::Error| Ex::nova("java.io.IOException", Some(format!("Cannot run program \"{programa}\"{onde}: {e}")));
        let mut c = Command::new(programa);
        c.args(&p.linha[1..]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        // como o Java, não abre um terminal quando quem chama não tem um
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetConsoleWindow() -> isize;
            }
            // SAFETY: não recebe nada e só devolve um número.
            if unsafe { GetConsoleWindow() } == 0 {
                std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // CREATE_NO_WINDOW
            }
        }
        if let Some(d) = &p.pasta {
            c.current_dir(&d.0);
        }
        if let Some(s) = &p.saida {
            let f = std::fs::File::create(&s.0).map_err(|e| Ex::nova("java.io.IOException", Some(format!("{} ({e})", s.texto()))))?;
            if p.junta {
                c.stderr(f.try_clone().map_err(ruim)?);
            }
            c.stdout(f);
        }
        Ok(Processo(Rc::new(RefCell::new(c.spawn().map_err(ruim)?))))
    }
}
/// `Process`. Continua rodando quando o mod o esquece, como no Java.
#[derive(Clone, Debug)]
pub struct Processo(Rc<RefCell<std::process::Child>>);
impl Processo {
    fn olha(&self) -> J<Option<i32>> {
        let s = self.0.borrow_mut().try_wait().map_err(|e| Ex::nova("java.io.IOException", Some(e.to_string())))?;
        #[cfg(unix)]
        let morto = |s: &std::process::ExitStatus| std::os::unix::process::ExitStatusExt::signal(s).map_or(-1, |n| 128 + n);
        #[cfg(not(unix))]
        let morto = |_: &std::process::ExitStatus| -1;
        Ok(s.map(|s| s.code().unwrap_or_else(|| morto(&s))))
    }
    pub fn pid(&self) -> i64 {
        self.0.borrow().id() as i64
    }
    pub fn vivo(&self) -> J<bool> {
        Ok(self.olha()?.is_none())
    }
    pub fn codigo(&self) -> J<i32> {
        self.olha()?.ok_or_else(|| Ex::nova("java.lang.IllegalThreadStateException", Some("process hasn't exited".into())))
    }
    pub fn espera(&self) -> J<i32> {
        loop {
            if let Some(n) = self.olha()? {
                return Ok(n);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    /// Espera até `nanos`. Diz se o programa terminou.
    pub fn espera_ate(&self, nanos: i64) -> J<bool> {
        let (ini, max) = (std::time::Instant::now(), std::time::Duration::from_nanos(nanos.max(0) as u64));
        loop {
            if self.olha()?.is_some() {
                return Ok(true);
            }
            let Some(falta) = max.checked_sub(ini.elapsed()).filter(|f| !f.is_zero()) else { return Ok(false) };
            std::thread::sleep(falta.min(std::time::Duration::from_millis(10)));
        }
    }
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
/// `Object`: qualquer objeto do mod, um texto ou um número na caixa.
pub trait Objeto: 'static {
    fn eu(&self) -> &dyn Any;
    fn qualquer_(self: Rc<Self>) -> Rc<dyn Any>;
    /// Diz se dois objetos são o mesmo, e não só iguais.
    fn ident(&self) -> (TypeId, usize);
    /// `equals`.
    fn igual(&self, o: &dyn Any) -> bool;
    /// `hashCode`, só para guardar em mapas: o número não é o do Java.
    fn espalha(&self) -> u64;
    /// `toString`.
    fn em_texto_(self: Rc<Self>) -> J<String>;
}
impl PartialEq for dyn Objeto {
    fn eq(&self, o: &Self) -> bool {
        self.igual(o.eu())
    }
}
impl Eq for dyn Objeto {}
impl Hash for dyn Objeto {
    fn hash<H: Hasher>(&self, h: &mut H) {
        h.write_u64(self.espalha())
    }
}
/// `new Object()`, que só serve para ser diferente dos outros.
#[derive(PartialEq, Eq, Hash)]
pub struct Solto(pub u8);
macro_rules! objeto {
    ($($t:ty, $x:ident => $igual:expr, $espalha:expr, $texto:expr;)*) => { $(impl Objeto for $t {
        fn eu(&self) -> &dyn Any { self }
        fn qualquer_(self: Rc<Self>) -> Rc<dyn Any> { self }
        fn ident(&self) -> (TypeId, usize) { (TypeId::of::<$t>(), self as *const Self as usize) }
        fn igual(&self, o: &dyn Any) -> bool { let $x = self; o.downcast_ref::<$t>().is_some_and($igual) }
        fn espalha(&self) -> u64 { let $x = self; espalha(&$espalha) }
        fn em_texto_(self: Rc<Self>) -> J<String> { let $x = self; $texto }
    })* };
}
objeto! {
    String, x => |o| x == o, x, Ok(x.texto());
    bool, x => |o| x == o, x, Ok(x.texto());
    i8, x => |o| x == o, x, Ok(x.texto());
    i16, x => |o| x == o, x, Ok(x.texto());
    u16, x => |o| x == o, x, Ok(x.texto());
    i32, x => |o| x == o, x, Ok(x.texto());
    i64, x => |o| x == o, x, Ok(x.texto());
    f32, x => |o| bits32(*x) == bits32(*o), bits32(*x), Ok(x.texto());
    f64, x => |o| bits64(*x) == bits64(*o), bits64(*x), Ok(x.texto());
    Numero, x => |o| x == o, x, Ok(x.texto());
    Solto, x => |o| std::ptr::eq(x, o), x as *const Solto as usize, { drop(x); Err(nao_convertido("texto de Object")) };
}
pub fn espalha(x: &impl Hash) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}
/// O número de um valor para o `hashCode` do mod: iguais dão o mesmo, mas não é o número do Java.
pub fn resumo(x: &(impl Hash + ?Sized)) -> i32 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    x.hash(&mut h);
    h.finish() as i32
}
/// `String.format` com o molde só conhecido na hora.
pub fn formata(molde: &str, v: &[Rc<dyn Objeto>]) -> J<String> {
    let ruim = |c: &str, m: String| Err(Ex::nova(&format!("java.util.{c}"), Some(m)));
    let (mut o, mut resto, mut k) = (String::new(), molde, 0);
    while let Some((x, y)) = resto.split_once('%') {
        o += x;
        let Some(fim) = y.find(|c: char| !c.is_ascii_digit() && !"$.-+ 0,(#<".contains(c)) else { return ruim("UnknownFormatConversionException", "Conversion = '%'".into()) };
        let (opcoes, letra) = (&y[..fim], y[fim..].chars().next().unwrap_or('%'));
        resto = &y[fim + letra.len_utf8()..];
        let (qual, opcoes) = match opcoes.split_once('$') {
            Some((n, r)) => (n.parse::<usize>().ok(), r),
            None => (None, opcoes),
        };
        let largura = opcoes.trim_start_matches(['-', '0']);
        let (esquerda, zeros) = (opcoes.starts_with('-'), opcoes.starts_with('0'));
        let (largura, casas) = largura.split_once('.').map_or((largura, None), |(a, b)| (a, Some(b)));
        let numero = |t: &str| t.is_empty() || t.bytes().all(|c| c.is_ascii_digit());
        if !numero(largura) || !casas.is_none_or(|c| !c.is_empty() && numero(c)) || opcoes.starts_with("-0") || opcoes.starts_with("0-") {
            return Err(nao_convertido(&format!("String.format com %{opcoes}{letra}")));
        }
        let (largura, casas) = (largura.parse::<usize>().unwrap_or(0), casas.and_then(|c| c.parse::<usize>().ok()));
        let t = match letra {
            '%' if opcoes.is_empty() && qual.is_none() => {
                o.push('%');
                continue;
            }
            'n' if opcoes.is_empty() && qual.is_none() => {
                o += if cfg!(windows) { "\r\n" } else { "\n" };
                continue;
            }
            's' | 'd' | 'f' => {
                let i = qual.unwrap_or(k + 1);
                if qual.is_none() {
                    k += 1;
                }
                let Some(x) = i.checked_sub(1).and_then(|i| v.get(i)) else { return ruim("MissingFormatArgumentException", format!("Format specifier '%{opcoes}{letra}'")) };
                let a = x.eu();
                let inteiro = a.is::<i8>() || a.is::<i16>() || a.is::<i32>() || a.is::<i64>();
                let real = a.downcast_ref::<f64>().copied().or(a.downcast_ref::<f32>().map(|x| x.texto().parse().unwrap_or(f64::NAN)));
                match (letra, real) {
                    ('s', _) if casas.is_none() && !zeros => x.clone().em_texto_()?,
                    ('d', _) if inteiro && casas.is_none() => x.clone().em_texto_()?,
                    ('f', Some(r)) if r.is_finite() => decimal(r, casas.unwrap_or(6)),
                    ('d' | 'f', _) if !a.is::<u16>() && !a.is::<f32>() && !a.is::<f64>() || (letra == 'd' && real.is_some()) || (letra == 'f' && inteiro) => return ruim("IllegalFormatConversionException", format!("{letra} != tipo do valor")),
                    _ => return Err(nao_convertido(&format!("String.format com %{opcoes}{letra}"))),
                }
            }
            _ if letra.is_ascii_alphabetic() && !"bBhHScCoxXeEgGaAtT".contains(letra) || !letra.is_ascii_alphabetic() => return ruim("UnknownFormatConversionException", format!("Conversion = '{letra}'")),
            _ => return Err(nao_convertido(&format!("String.format com %{opcoes}{letra}"))),
        };
        let falta = largura.saturating_sub(t.encode_utf16().count());
        if esquerda {
            o += &t;
            o.extend(std::iter::repeat_n(' ', falta));
        } else if zeros {
            let (sinal, n) = t.strip_prefix('-').map_or(("", &t[..]), |n| ("-", n));
            o += sinal;
            o.extend(std::iter::repeat_n('0', falta));
            o += n;
        } else {
            o.extend(std::iter::repeat_n(' ', falta));
            o += &t;
        }
    }
    Ok(o + resto)
}
/// `Number`: um número sem dizer qual.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Numero {
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    /// Os reais ficam em bits, como o `equals` do Java compara.
    F32(u32),
    F64(u64),
    /// Lido de um JSON, ainda como texto.
    Lido(String),
}
macro_rules! numero {
    ($($t:ident $v:ident $x:ident => $e:expr;)*) => { $(impl From<$t> for Numero {
        fn from($x: $t) -> Numero { Numero::$v($e) }
    })* };
}
numero! {
    i8 I8 x => x;
    i16 I16 x => x;
    i32 I32 x => x;
    i64 I64 x => x;
    f32 F32 x => x.to_bits();
    f64 F64 x => x.to_bits();
}
impl Numero {
    pub fn i64(&self) -> i64 {
        match self {
            Numero::I8(x) => *x as i64,
            Numero::I16(x) => *x as i64,
            Numero::I32(x) => *x as i64,
            Numero::I64(x) => *x,
            Numero::F32(x) => f32::from_bits(*x) as i64,
            Numero::F64(x) => f64::from_bits(*x) as i64,
            Numero::Lido(t) => t.parse().unwrap_or_else(|_| inteiro_de(t)),
        }
    }
    pub fn i32(&self) -> i32 {
        match self {
            Numero::F32(x) => f32::from_bits(*x) as i32,
            Numero::F64(x) => f64::from_bits(*x) as i32,
            _ => self.i64() as i32,
        }
    }
    pub fn f64(&self) -> f64 {
        match self {
            Numero::F32(x) => f32::from_bits(*x) as f64,
            Numero::F64(x) => f64::from_bits(*x),
            Numero::Lido(t) => t.parse().unwrap_or(f64::NAN),
            _ => self.i64() as f64,
        }
    }
    pub fn f32(&self) -> f32 {
        match self {
            Numero::F32(x) => f32::from_bits(*x),
            Numero::F64(x) => f64::from_bits(*x) as f32,
            Numero::Lido(t) => t.parse().unwrap_or(f32::NAN),
            _ => self.i64() as f32,
        }
    }
    /// `equals` do `JsonPrimitive`: dois inteiros pelo valor, o resto como `double`.
    pub fn iguais(&self, o: &Numero) -> bool {
        let inteiro = |x: &Numero| !matches!(x, Numero::F32(_) | Numero::F64(_) | Numero::Lido(_));
        if inteiro(self) && inteiro(o) { self.i64() == o.i64() } else { self.f64() == o.f64() || (self.f64().is_nan() && o.f64().is_nan()) }
    }
    pub fn objeto(&self) -> Rc<dyn Objeto> {
        match self {
            Numero::I8(x) => Rc::new(*x),
            Numero::I16(x) => Rc::new(*x),
            Numero::I32(x) => Rc::new(*x),
            Numero::I64(x) => Rc::new(*x),
            Numero::F32(x) => Rc::new(f32::from_bits(*x)),
            Numero::F64(x) => Rc::new(f64::from_bits(*x)),
            Numero::Lido(_) => Rc::new(self.clone()),
        }
    }
    pub fn de_objeto(o: Rc<dyn Any>) -> Option<Numero> {
        macro_rules! um { ($($t:ty),*) => { $(if let Some(x) = o.downcast_ref::<$t>() { return Some(Numero::from(*x)); })* }; }
        um!(i32, f32, f64, i64, i16, i8);
        o.downcast_ref::<Numero>().cloned()
    }
}
impl Texto for Numero {
    fn texto(&self) -> String {
        match self {
            Numero::F32(x) => f32::from_bits(*x).texto(),
            Numero::F64(x) => f64::from_bits(*x).texto(),
            Numero::Lido(t) => t.clone(),
            _ => self.i64().to_string(),
        }
    }
}
/// `new BigDecimal(t).longValue()`: sem a parte quebrada, e com o que não cabe cortado.
fn inteiro_de(t: &str) -> i64 {
    let (n, e) = t.split_once(['e', 'E']).unwrap_or((t, "0"));
    let e = e.trim_start_matches('+').parse::<i64>().unwrap_or(if e.starts_with('-') { -9999 } else { 9999 });
    let (sinal, n) = n.strip_prefix('-').map_or((1i64, n), |n| (-1, n));
    let (a, b) = n.split_once('.').unwrap_or((n, ""));
    let fica = a.len() as i64 + e;
    let mut r = 0i64;
    // depois de 64 zeros não sobra nada nos 64 bits
    for c in a.bytes().chain(b.bytes()).chain(std::iter::repeat_n(b'0', 64)).take(fica.max(0) as usize) {
        r = r.wrapping_mul(10).wrapping_add(c.wrapping_sub(b'0') as i64);
    }
    if fica > (a.len() + b.len() + 64) as i64 { 0 } else { r.wrapping_mul(sinal) }
}
pub fn mesmo_objeto(a: &Option<Rc<dyn Objeto>>, b: &Option<Rc<dyn Objeto>>) -> bool {
    a.as_ref().map(|x| x.ident()) == b.as_ref().map(|x| x.ident())
}
/// `String.valueOf` de um objeto que pode ser `null`.
pub fn texto_de(x: Option<Rc<dyn Objeto>>) -> J<String> {
    x.map_or(Ok("null".into()), |x| x.em_texto_())
}
pub fn cast_ruim(para: &str) -> Ex {
    Ex::nova("java.lang.ClassCastException", Some(format!("o objeto não é {para}")))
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
/// A largura de `%5d`, `%-5s` ou `%05d`.
pub fn completa(t: String, largura: i32, esquerda: bool, zero: bool) -> String {
    let falta = largura.saturating_sub(tamanho(&t)).max(0) as usize;
    if esquerda {
        return t + &" ".repeat(falta);
    }
    let (sinal, n) = if zero && t.starts_with('-') { t.split_at(1) } else { ("", t.as_str()) };
    format!("{sinal}{}{n}", if zero && n.starts_with(|c: char| c.is_ascii_hexdigit()) { "0" } else { " " }.repeat(falta))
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
    limita_longo(v, a as i64, b as i64).map(|x| x as i32)
}
pub fn limita_longo(v: i64, a: i64, b: i64) -> J<i64> {
    if a > b {
        return Err(Ex::nova("java.lang.IllegalArgumentException", Some(format!("{a} > {b}"))));
    }
    Ok(v.clamp(a, b))
}
/// `Math.round`: o meio sempre sobe.
pub fn arredonda(x: f64) -> i64 {
    let f = x.floor();
    (if x - f >= 0.5 { f + 1.0 } else { f }) as i64
}
/// `Math.min` e `Math.max`: o NaN ganha, e o -0.0 é menor que o 0.0.
pub fn menor(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else if ordem_real(a, b).is_le() { a } else { b }
}
pub fn maior(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else if ordem_real(a, b).is_ge() { a } else { b }
}
pub fn limita_real<T: Into<f64> + Texto + Copy>(x: f64, a: T, b: T) -> J<f64> {
    let (p, q) = (a.into(), b.into());
    let e = if p.is_nan() {
        "min is NaN".into()
    } else if q.is_nan() {
        "max is NaN".into()
    } else if ordem_real(p, q).is_gt() {
        format!("{} > {}", a.texto(), b.texto())
    } else {
        return Ok(menor(q, maior(x, p)));
    };
    Err(Ex::nova("java.lang.IllegalArgumentException", Some(e)))
}
/// `Math.pow`: só difere do Rust quando a base é 1 ou -1 e o expoente não é um número comum.
pub fn eleva(a: f64, b: f64) -> f64 {
    if b.is_nan() || (a.abs() == 1.0 && b.is_infinite()) { f64::NAN } else { a.powf(b) }
}
/// `Math.signum`: zero e NaN voltam como vieram.
pub fn sinal(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() { x } else { x.signum() }
}
/// `Math.floorDiv` e `Math.floorMod`.
pub fn divide_piso(a: i64, b: i64) -> J<i64> {
    let q = divide_i64(a, b)?;
    Ok(if a.wrapping_rem(b) != 0 && (a < 0) != (b < 0) { q - 1 } else { q })
}
pub fn resto_piso(a: i64, b: i64) -> J<i64> {
    Ok(a.wrapping_sub(divide_piso(a, b)?.wrapping_mul(b)))
}
/// Os bits de um número real, com um NaN só: é assim que o Java compara dentro de um `record`.
pub fn bits32(x: f32) -> u32 {
    if x.is_nan() { 0x7fc0_0000 } else { x.to_bits() }
}
pub fn bits64(x: f64) -> u64 {
    if x.is_nan() { 0x7ff8_0000_0000_0000 } else { x.to_bits() }
}
/// `Float.parseFloat` e `Double.parseDouble`.
pub fn le_real<T: std::str::FromStr>(s: &str) -> J<T> {
    let s = s.trim_matches(|c| c <= ' ');
    let erro = |m: String| Ex::nova("java.lang.NumberFormatException", Some(m));
    if s.is_empty() {
        return Err(erro("empty String".into()));
    }
    let n = s.strip_prefix(['+', '-']).unwrap_or(s);
    // o Rust aceita "inf" e "nan", e o Java aceita um "f" ou "d" no fim
    let c = if n == "NaN" || n == "Infinity" { s } else if n.starts_with(|c: char| c.is_ascii_digit() || c == '.') { s.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(s) } else { "" };
    if n.starts_with("0x") || n.starts_with("0X") {
        return Err(nao_convertido("número real escrito em hexadecimal"));
    }
    c.parse().map_err(|_| erro(format!("For input string: \"{s}\"")))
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
    // o texto do Rust não guarda metade de um par, como a de um emoji
    String::from_utf16(&u[a as usize..b as usize]).map_err(|_| nao_convertido("texto cortado no meio de um emoji"))
}
pub fn repete(s: &str, n: i32) -> J<String> {
    usize::try_from(n).map(|n| s.repeat(n)).map_err(|_| Ex::nova("java.lang.IllegalArgumentException", Some(format!("count is negative: {n}"))))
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
/// `Character.isWhitespace`.
pub fn eh_espaco(c: i32) -> bool {
    char::from_u32(c as u32).is_some_and(espaco)
}
/// `Character.isDigit`, para tudo o que cabe num `char`: o começo de cada grupo de dez.
pub fn eh_algarismo(c: i32) -> bool {
    const ZEROS: &[i32] = &[0x30, 0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66, 0xde6, 0xe50, 0xed0, 0xf20, 0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x19d0, 0x1a80, 0x1a90, 0x1b50, 0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0, 0xa900, 0xa9d0, 0xa9f0, 0xaa50, 0xabf0, 0xff10];
    ZEROS.iter().any(|z| (*z..z + 10).contains(&c))
}
/// `System.nanoTime`: só a diferença entre duas leituras quer dizer algo.
pub fn nanos() -> i64 {
    thread_local!(static INICIO: std::time::Instant = std::time::Instant::now());
    INICIO.with(|i| i.elapsed().as_nanos() as i64)
}
/// `AtomicInteger`, `AtomicReference` e os outros. O mod inteiro roda numa linha só.
#[derive(Clone, Debug)]
pub struct Atomo<T>(Rc<RefCell<T>>);
impl<T: Clone> Atomo<T> {
    pub fn novo(x: T) -> Self {
        Atomo(Rc::new(RefCell::new(x)))
    }
    pub fn le(&self) -> T {
        self.0.borrow().clone()
    }
    /// Troca o valor e devolve o antigo.
    pub fn troca(&self, x: T) -> T {
        self.0.replace(x)
    }
}
/// `ThreadLocal`: aqui só existe uma linha.
pub struct DaLinha<T>(Rc<(RefCell<Option<T>>, Box<dyn Fn() -> J<T>>)>);
impl<T> Clone for DaLinha<T> {
    fn clone(&self) -> Self {
        DaLinha(self.0.clone())
    }
}
impl<T: Clone> DaLinha<T> {
    pub fn novo(f: impl Fn() -> J<T> + 'static) -> Self {
        DaLinha(Rc::new((RefCell::new(None), Box::new(f))))
    }
    pub fn le(&self) -> J<T> {
        if let Some(x) = self.0.0.borrow().clone() {
            return Ok(x);
        }
        let x = self.0.1()?;
        self.poe(x.clone());
        Ok(x)
    }
    pub fn poe(&self, x: T) {
        *self.0.0.borrow_mut() = Some(x);
    }
    pub fn limpa(&self) {
        *self.0.0.borrow_mut() = None;
    }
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
    pub fn poe_no_comeco(&self, s: String) -> Montador {
        self.0.borrow_mut().splice(0..0, s.encode_utf16());
        self.clone()
    }
    /// `reverse`: os pares, como os de um emoji, continuam na ordem.
    pub fn vira(&self) -> Montador {
        let mut v = self.0.borrow_mut();
        v.reverse();
        for i in 1..v.len() {
            if (0xDC00..0xE000).contains(&v[i - 1]) && (0xD800..0xDC00).contains(&v[i]) {
                v.swap(i - 1, i);
            }
        }
        drop(v);
        self.clone()
    }
    pub fn corta(&self, n: i32) -> J<()> {
        let n = usize::try_from(n).map_err(|_| Ex::nova("java.lang.IndexOutOfBoundsException", None))?;
        self.0.borrow_mut().resize(n, 0);
        Ok(())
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
    /// `new int[a][b]`.
    pub fn tabela(a: i32, b: i32, x: T) -> J<Vetor<Vetor<T>>> {
        if let Some(n) = [a, b].into_iter().find(|n| *n < 0) {
            return Err(Ex::nova("java.lang.NegativeArraySizeException", Some(n.to_string())));
        }
        Ok(Vetor::de((0..a).map(|_| Vetor::cheio(b, x.clone())).collect::<J<_>>()?))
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
    /// `itens`, para quem sabe que vem de um vetor.
    pub fn do_vetor(&self) -> Vec<T> {
        self.itens()
    }
    /// Os valores, cada um lido quando chega a vez dele.
    pub fn vivos(&self) -> impl Iterator<Item = T> + use<T> {
        let v = self.0.clone();
        let n = v.borrow().len();
        (0..n).map(move |i| v.borrow()[i].clone())
    }
    /// `Arrays.fill`.
    pub fn enche(&self, x: T) {
        self.0.borrow_mut().fill(x)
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
impl<T: Clone> Lista<T> {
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
    /// `Collections.unmodifiableList`: a mesma lista, que por aqui não muda.
    pub fn so_leitura(&self) -> Self {
        Lista { v: self.v.clone(), fixa: true }
    }
    pub fn ordena(&self, f: impl FnMut(&T, &T) -> J<Ordering>) -> J<()> {
        self.solta()?;
        let v = Fluxo::de(self.itens()).ordena_por(f)?.itens()?;
        *self.v.borrow_mut() = v;
        Ok(())
    }
    pub fn vira(&self) -> J<()> {
        self.solta()?;
        self.v.borrow_mut().reverse();
        Ok(())
    }
    pub fn tira_se(&self, mut f: impl FnMut(T) -> J<bool>) -> J<bool> {
        self.solta()?;
        // a função pode trocar um item que ainda não chegou, ou um que já passou
        let n = self.v.borrow().len();
        let mut sai = vec![];
        for i in 0..n {
            let x = self.v.borrow().get(i).cloned();
            sai.push(match x {
                Some(x) => f(x)?,
                None => false,
            });
        }
        if self.v.borrow().len() != n {
            return Err(Ex::nova("java.util.ConcurrentModificationException", None));
        }
        let mut i = 0;
        self.v.borrow_mut().retain(|_| {
            i += 1;
            !sai[i - 1]
        });
        Ok(sai.contains(&true))
    }
    /// As duas pontas de uma fila; `None` é o `null` do Java.
    pub fn ponta(&self, fim: bool) -> Option<T> {
        let v = self.v.borrow();
        if fim { v.last().cloned() } else { v.first().cloned() }
    }
    pub fn tira_ponta(&self, fim: bool) -> Option<T> {
        let mut v = self.v.borrow_mut();
        if v.is_empty() {
            None
        } else if fim {
            v.pop()
        } else {
            Some(v.remove(0))
        }
    }
    pub fn poe_na_frente(&self, x: T) {
        self.v.borrow_mut().insert(0, x);
    }
}

impl<T: Clone + PartialEq> Lista<T> {
    pub fn tira(&self, x: &T) -> J<bool> {
        self.solta()?;
        let i = self.v.borrow().iter().position(|y| y == x);
        if let Some(i) = i {
            self.v.borrow_mut().remove(i);
        }
        Ok(i.is_some())
    }
    pub fn tem(&self, x: &T) -> bool {
        self.v.borrow().contains(x)
    }
    pub fn onde(&self, x: &T) -> i32 {
        self.v.borrow().iter().position(|y| y == x).map_or(-1, |i| i as i32)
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
impl<T: Clone> Conjunto<T> {
    pub fn itens(&self) -> Vec<T> {
        self.v.borrow().0.clone()
    }
    pub fn tam(&self) -> i32 {
        self.v.borrow().0.len() as i32
    }
    pub fn vazio(&self) -> bool {
        self.v.borrow().0.is_empty()
    }
    pub fn so_leitura(&self) -> Self {
        Conjunto { fixo: true, ..self.clone() }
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
    pub fn tira_se(&self, mut f: impl FnMut(T) -> J<bool>) -> J<bool> {
        self.solto()?;
        let mut m = false;
        for x in self.itens() {
            m |= f(x.clone())? && self.tira(&x)?;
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
/// `Double.compare`: o -0.0 vem antes do 0.0, e o NaN depois de tudo.
pub fn ordem_real(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).filter(|o| o.is_ne() || a != 0.0).unwrap_or_else(|| if a.is_nan() || b.is_nan() { a.is_nan().cmp(&b.is_nan()) } else { b.is_sign_negative().cmp(&a.is_sign_negative()) })
}
impl Ordenavel for f32 {
    fn ordem(a: &Self, b: &Self) -> Ordering {
        ordem_real(*a as f64, *b as f64)
    }
}
impl Ordenavel for f64 {
    fn ordem(a: &Self, b: &Self) -> Ordering {
        ordem_real(*a, *b)
    }
}
/// `Float` ou `Double` como chave: iguais quando os bits são iguais, com um NaN só.
#[derive(Clone, Copy, Debug)]
pub struct Real<T>(pub T);
impl<T: Ordenavel> PartialEq for Real<T> {
    fn eq(&self, o: &Self) -> bool {
        T::ordem(&self.0, &o.0).is_eq()
    }
}
impl<T: Ordenavel> Eq for Real<T> {}
impl<T: Ordenavel> Ordenavel for Real<T> {
    fn ordem(a: &Self, b: &Self) -> Ordering {
        T::ordem(&a.0, &b.0)
    }
}
impl<T: Copy + Into<f64>> Hash for Real<T> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let x: f64 = self.0.into();
        if x.is_nan() { f64::NAN } else { x }.to_bits().hash(h)
    }
}
impl<T: Texto> Texto for Real<T> {
    fn texto(&self) -> String {
        self.0.texto()
    }
}

/// `Collection`: uma lista ou um conjunto.
#[derive(Clone, Debug)]
pub enum Colecao<T> {
    L(Lista<T>),
    C(Conjunto<T>),
}
impl<T: Clone> Colecao<T> {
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
}
impl<T: Clone + Eq + Hash> Colecao<T> {
    pub fn tem(&self, x: &T) -> bool {
        match self {
            Colecao::L(y) => y.tem(x),
            Colecao::C(y) => y.tem(x),
        }
    }
}

/// `Map`: `HashMap` e `LinkedHashMap`, na ordem de entrada; `TreeMap` e `EnumMap`, na ordem das chaves.
#[derive(Debug)]
pub struct Mapa<K, V> {
    v: Rc<RefCell<(Vec<K>, HashMap<K, V>)>>,
    ordem: Ordem<K>,
    fixo: bool,
}
impl<K: Eq + Hash, V: PartialEq> PartialEq for Mapa<K, V> {
    fn eq(&self, o: &Self) -> bool {
        Rc::ptr_eq(&self.v, &o.v) || self.v.borrow().1 == o.v.borrow().1
    }
}
impl<K: Eq + Hash, V: Eq> Eq for Mapa<K, V> {}
impl<K, V> Hash for Mapa<K, V> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.v.borrow().0.len().hash(h)
    }
}
impl<K: Texto + Eq + Hash, V: Texto> Texto for Mapa<K, V> {
    fn texto(&self) -> String {
        let s = self.v.borrow();
        format!("{{{}}}", s.0.iter().map(|k| format!("{}={}", k.texto(), s.1[k].texto())).collect::<Vec<_>>().join(", "))
    }
}
impl<K, V> Clone for Mapa<K, V> {
    fn clone(&self) -> Self {
        Mapa { v: self.v.clone(), ordem: self.ordem, fixo: self.fixo }
    }
}
impl<K: Clone + Eq + Hash, V: Clone> Mapa<K, V> {
    pub fn novo(v: Vec<(K, V)>) -> Self {
        let m = Mapa { v: Rc::new(RefCell::new((vec![], HashMap::new()))), ordem: None, fixo: false };
        for (a, b) in v {
            m.junta(a, b);
        }
        m
    }
    pub fn fixo(v: Vec<(K, V)>) -> Self {
        Mapa { fixo: true, ..Self::novo(v) }
    }
    pub fn ordenado(v: Vec<(K, V)>) -> Self
    where
        K: Ordenavel,
    {
        let m = Mapa { ordem: Some(K::ordem), ..Self::novo(vec![]) };
        for (a, b) in v {
            m.junta(a, b);
        }
        m
    }
    pub fn so_leitura(&self) -> Self {
        Mapa { fixo: true, ..self.clone() }
    }
    pub fn valores(&self) -> Vec<V> {
        self.pares().into_iter().map(|x| x.1).collect()
    }
    pub fn poe_todos(&self, v: Vec<(K, V)>) -> J<()> {
        self.solto()?;
        for (a, b) in v {
            self.junta(a, b);
        }
        Ok(())
    }
    pub fn poe_se_falta(&self, k: K, v: V) -> J<Option<V>> {
        self.solto()?;
        let o = self.em(&k);
        if o.is_none() {
            self.junta(k, v);
        }
        Ok(o)
    }
    /// `computeIfAbsent`.
    pub fn cria(&self, k: K, f: impl FnOnce(K) -> J<V>) -> J<V> {
        self.solto()?;
        if let Some(v) = self.em(&k) {
            return Ok(v);
        }
        let v = f(k.clone())?;
        self.junta(k, v.clone());
        Ok(v)
    }
    pub fn mistura(&self, k: K, v: V, f: impl FnOnce(V, V) -> J<V>) -> J<V> {
        self.solto()?;
        let v = match self.em(&k) {
            Some(o) => f(o, v)?,
            None => v,
        };
        self.junta(k, v.clone());
        Ok(v)
    }
    /// A primeira ou a última chave de um `TreeMap`.
    pub fn chave_da_ponta(&self, fim: bool) -> J<K> {
        let s = self.v.borrow();
        if fim { s.0.last() } else { s.0.first() }.cloned().ok_or_else(sem_item)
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
            let i = self.ordem.map_or(s.0.len(), |f| s.0.partition_point(|y| f(y, &a) == Ordering::Less));
            s.0.insert(i, a);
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
///
/// O número é quantos itens vão sair, quando dá para saber sem passar por eles: nesse caso `count` não
/// roda os passos, também como no Java.
pub struct Fluxo<'a, T>(Box<dyn Iterator<Item = J<T>> + 'a>, Option<i64>);
impl<'a, T: Clone + 'a> Fluxo<'a, T> {
    pub fn de(v: Vec<T>) -> Self {
        let n = v.len() as i64;
        Fluxo(Box::new(v.into_iter().map(Ok)), Some(n))
    }
    /// Um fluxo que no Java não sabe o próprio tamanho.
    pub fn sem_tamanho(self) -> Self {
        Fluxo(self.0, None)
    }
    pub fn filtra(self, mut f: impl FnMut(T) -> J<bool> + 'a) -> Self {
        Fluxo(Box::new(self.0.filter_map(move |x| match x.and_then(|x| Ok((f(x.clone())?, x))) {
            Ok((true, x)) => Some(Ok(x)),
            Ok(_) => None,
            Err(e) => Some(Err(e)),
        })), None)
    }
    pub fn troca<U: Clone + 'a>(self, mut f: impl FnMut(T) -> J<U> + 'a) -> Fluxo<'a, U> {
        Fluxo(Box::new(self.0.map(move |x| f(x?))), self.1)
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
        self.1.map_or_else(|| self.0.map(|x| x.map(|_| 1)).sum(), Ok)
    }
    /// Os itens pulados passam pelos passos anteriores, e um erro neles aparece.
    pub fn pula(self, n: i64) -> Self {
        let mut falta = n;
        let fica = self.0.filter(move |x| {
            let pula = falta > 0 && x.is_ok();
            falta -= pula as i64;
            !pula
        });
        Fluxo(Box::new(fica), self.1.map(|t| (t - n).max(0)))
    }
    pub fn ate(self, n: i64) -> Self {
        Fluxo(Box::new(self.0.take(n as usize)), self.1.map(|t| t.min(n)))
    }
    pub fn ordena(self) -> J<Self>
    where
        T: Ordenavel,
    {
        self.ordena_por(|a, b| Ok(T::ordem(a, b)))
    }
    /// Só ordena quando alguém pede o primeiro item.
    pub fn ordena_por(self, mut f: impl FnMut(&T, &T) -> J<Ordering> + 'a) -> J<Self> {
        let (tudo, tam) = (self.0, self.1);
        let em_ordem = move || -> J<Vec<T>> {
            let (mut v, mut erro) = (tudo.collect::<J<Vec<T>>>()?, None);
            v.sort_by(|a, b| f(a, b).unwrap_or_else(|e| {
                erro.get_or_insert(e);
                Ordering::Equal
            }));
            erro.map_or(Ok(v), Err)
        };
        let itens = std::iter::once_with(em_ordem).flat_map(|v| match v {
            Ok(v) => v.into_iter().map(Ok).collect::<Vec<_>>(),
            Err(e) => vec![Err(e)],
        });
        Ok(Fluxo(Box::new(itens), tam))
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
        Ok(Fluxo::de(v).sem_tamanho())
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
        let n = (&*self.0).write(&u8s(&s.0)[s.1..]).map_err(|e| io(e, &self.1))?;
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
pub struct Bytes(Rc<RefCell<(Vetor<i8>, usize)>>);
impl Bytes {
    pub fn de(v: &Vetor<i8>) -> Bytes {
        // o `wrap` do Java usa o mesmo vetor, sem copiar
        Bytes(Rc::new(RefCell::new((v.clone(), 0))))
    }
    pub fn resta(&self) -> bool {
        let s = self.0.borrow();
        s.1 < s.0.0.borrow().len()
    }
    fn n<const N: usize>(&self, i: i32) -> J<[u8; N]> {
        let s = self.0.borrow();
        u8s(&s.0).get(i as usize..(i as usize).wrapping_add(N)).filter(|_| i >= 0).map(|x| x.try_into().unwrap()).ok_or_else(|| Ex::nova("java.lang.IndexOutOfBoundsException", None))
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

pub fn agora_em_nanos() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as i64)
}
/// `java.util.Random`: a mesma semente dá a mesma sequência do Java.
#[derive(Clone, Debug)]
pub struct Sorte(Rc<RefCell<(i64, Option<f64>)>>);
impl Sorte {
    pub fn nova(semente: i64) -> Sorte {
        let s = Sorte(Rc::new(RefCell::new((0, None))));
        s.semeia(semente);
        s
    }
    pub fn semeia(&self, x: i64) {
        self.0.replace(((x ^ 0x5DEECE66D) & ((1 << 48) - 1), None));
    }
    pub fn bits(&self, n: u32) -> i32 {
        let mut s = self.0.borrow_mut();
        s.0 = s.0.wrapping_mul(0x5DEECE66D).wrapping_add(0xB) & ((1 << 48) - 1);
        (s.0 >> (48 - n)) as i32
    }
    pub fn ate(&self, n: i32) -> J<i32> {
        if n <= 0 {
            return Err(Ex::nova("java.lang.IllegalArgumentException", Some("bound must be positive".into())));
        }
        let mut r = self.bits(31);
        if n & (n - 1) == 0 {
            return Ok(((n as i64 * r as i64) >> 31) as i32);
        }
        let mut u = r;
        loop {
            r = u % n;
            if u.wrapping_sub(r).wrapping_add(n - 1) >= 0 {
                return Ok(r);
            }
            u = self.bits(31);
        }
    }
    pub fn entre(&self, a: i32, b: i32) -> J<i32> {
        if a >= b {
            return Err(Ex::nova("java.lang.IllegalArgumentException", Some("bound must be greater than origin".into())));
        }
        let (mut r, n) = (self.bits(32), b.wrapping_sub(a));
        let m = n.wrapping_sub(1);
        if n & m == 0 {
            return Ok((r & m).wrapping_add(a));
        }
        if n > 0 {
            let mut u = (r as u32 >> 1) as i32;
            loop {
                r = u % n;
                if u.wrapping_add(m).wrapping_sub(r) >= 0 {
                    return Ok(r + a);
                }
                u = (self.bits(32) as u32 >> 1) as i32;
            }
        }
        while r < a || r >= b {
            r = self.bits(32);
        }
        Ok(r)
    }
    pub fn longo(&self) -> i64 {
        let a = self.bits(32) as i64;
        (a << 32).wrapping_add(self.bits(32) as i64)
    }
    pub fn real(&self) -> f64 {
        let a = self.bits(26) as i64;
        ((a << 27) + self.bits(27) as i64) as f64 * (1.0 / (1u64 << 53) as f64)
    }
    pub fn sino(&self) -> f64 {
        if let Some(x) = self.0.borrow_mut().1.take() {
            return x;
        }
        loop {
            let (a, b) = (2.0 * self.real() - 1.0, 2.0 * self.real() - 1.0);
            let s = a * a + b * b;
            if s < 1.0 && s != 0.0 {
                let m = (-2.0 * s.ln() / s).sqrt();
                self.0.borrow_mut().1 = Some(b * m);
                return a * m;
            }
        }
    }
}
