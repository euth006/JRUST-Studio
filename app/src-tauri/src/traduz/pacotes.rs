//! Apoio do código convertido pelo JRUST Studio: os arquivos que um mod lê (.jar, TOML, JSON e PNG),
//! com o mesmo comportamento das bibliotecas que o Minecraft traz. Licença MIT.
#![allow(dead_code, clippy::all)]

use crate::apoio::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::rc::Rc;

fn erro<T>(classe: &str, m: impl Into<String>) -> J<T> {
    Err(Ex::nova(classe, Some(m.into())))
}
fn zip_ruim<T>(m: impl Into<String>) -> J<T> {
    erro("java.util.zip.ZipException", m)
}
fn acabou<T>(m: &str) -> J<T> {
    erro("java.io.EOFException", m)
}
fn troca_errada<T>(de: &str, para: &str) -> J<T> {
    erro("java.lang.ClassCastException", format!("class {de} cannot be cast to class {para}"))
}

// ---- deflate ----

struct Bits<'a> {
    d: &'a [u8],
    i: usize,
    a: u64,
    n: u32,
}
impl Bits<'_> {
    fn enche(&mut self) -> J<()> {
        while self.n <= 48 {
            // depois do fim entram zeros; quem os usa recebe o erro em `usados`
            self.a |= (self.d.get(self.i).copied().unwrap_or(0) as u64) << self.n;
            self.i += 1;
            self.n += 8;
        }
        self.usados().map(|_| ())
    }
    fn usados(&self) -> J<usize> {
        let k = self.i - (self.n / 8) as usize;
        if k > self.d.len() { acabou("Unexpected end of ZLIB input stream") } else { Ok(k) }
    }
    fn tira(&mut self, q: u32) -> u32 {
        let r = (self.a & ((1 << q) - 1)) as u32;
        self.a >>= q;
        self.n -= q;
        r
    }
    fn simbolo(&mut self, t: &Tabela) -> J<u16> {
        self.enche()?;
        let x = t.curtos[(self.a & 511) as usize];
        if x != 0 {
            self.tira((x & 15) as u32);
            return Ok(x >> 4);
        }
        // códigos com mais de 9 bits, um bit por vez
        let (mut codigo, mut primeiro, mut antes) = (0, 0, 0);
        for k in 1..16 {
            codigo |= (self.a >> (k - 1) & 1) as u32;
            let q = t.quantos[k as usize];
            if codigo < primeiro + q {
                self.tira(k);
                return Ok(t.simbolos[(antes + codigo - primeiro) as usize]);
            }
            antes += q;
            primeiro = (primeiro + q) << 1;
            codigo <<= 1;
        }
        zip_ruim("invalid code")
    }
}
/// Os códigos de um bloco. Montar custa pouco, porque um arquivo pode ter muitos blocos pequenos.
struct Tabela {
    /// Símbolo e tamanho do código de até 9 bits que começa ali; 0 quando é mais comprido.
    curtos: [u16; 512],
    /// Quantos códigos há de cada tamanho, e os símbolos na ordem deles.
    quantos: [u32; 16],
    simbolos: Vec<u16>,
}
fn tabela(t: &[u8], um_so: bool) -> J<Tabela> {
    let mut q = [0u32; 16];
    t.iter().for_each(|x| q[*x as usize] += 1);
    q[0] = 0;
    let usado: u32 = (1..16).map(|k| q[k] << (15 - k)).sum();
    let codigos: u32 = q.iter().sum();
    if usado > 1 << 15 || (usado < 1 << 15 && !(codigos == 0 || um_so && codigos == 1 && q[1] == 1)) {
        return zip_ruim("invalid code lengths set");
    }
    let (mut prox, mut lugar) = ([0u32; 16], [0u32; 16]);
    for k in 1..15 {
        prox[k + 1] = (prox[k] + q[k]) << 1;
        lugar[k + 1] = lugar[k] + q[k];
    }
    let mut v = Tabela { curtos: [0; 512], quantos: q, simbolos: vec![0; codigos as usize] };
    for (s, k) in t.iter().enumerate().filter(|x| *x.1 > 0) {
        let k = *k as usize;
        v.simbolos[lugar[k] as usize] = s as u16;
        lugar[k] += 1;
        if k <= 9 {
            let c = prox[k].reverse_bits() >> (32 - k);
            (c..512).step_by(1 << k).for_each(|i| v.curtos[i as usize] = (s as u16) << 4 | k as u16);
        }
        prox[k] += 1;
    }
    Ok(v)
}
/// Abre dados em deflate. Devolve o conteúdo e quantos bytes de `d` foram usados.
pub fn infla(d: &[u8]) -> J<(Vec<u8>, usize)> {
    infla_ate(d, usize::MAX)
}
/// O mesmo, mas para logo depois de `max` bytes: quem chama não usa o resto.
pub fn infla_ate(d: &[u8], max: usize) -> J<(Vec<u8>, usize)> {
    const TAM: [(u16, u8); 29] = [(3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0)];
    let mut b = Bits { d, i: 0, a: 0, n: 0 };
    let mut o: Vec<u8> = vec![];
    let mut fixas = None;
    while o.len() <= max {
        b.enche()?;
        let fim = b.tira(1) == 1;
        let t = match b.tira(2) {
            0 => {
                b.tira(b.n % 8);
                b.enche()?;
                let (a, c) = (b.tira(16), b.tira(16));
                if a != !c & 0xffff {
                    return zip_ruim("invalid stored block lengths");
                }
                let i = b.usados()?;
                let Some(x) = d.get(i..i + a as usize) else { return acabou("Unexpected end of ZLIB input stream") };
                o.extend_from_slice(x);
                b = Bits { d, i: i + a as usize, a: 0, n: 0 };
                if fim {
                    break;
                }
                continue;
            }
            1 if fixas.is_some() => fixas.clone().unwrap(),
            1 => {
                let t: Vec<u8> = (0..288).map(|i| match i { 0..=143 => 8, 144..=255 => 9, 256..=279 => 7, _ => 8 }).collect();
                fixas = Some(Rc::new((tabela(&t, false)?, tabela(&[5; 32], false)?)));
                fixas.clone().unwrap()
            }
            2 => {
                let (l, q, c) = (b.tira(5) as usize + 257, b.tira(5) as usize + 1, b.tira(4) as usize + 4);
                if l > 286 || q > 30 {
                    return zip_ruim("too many length or distance symbols");
                }
                let mut t = [0u8; 19];
                for k in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].into_iter().take(c) {
                    b.enche()?;
                    t[k] = b.tira(3) as u8;
                }
                let t = tabela(&t, false)?;
                let mut v: Vec<u8> = vec![];
                while v.len() < l + q {
                    let s = b.simbolo(&t)?;
                    let (x, n) = match s {
                        0..=15 => (s as u8, 1),
                        16 => match v.last() {
                            Some(x) => (*x, 3 + b.tira(2)),
                            None => return zip_ruim("invalid bit length repeat"),
                        },
                        17 => (0, 3 + b.tira(3)),
                        _ => (0, 11 + b.tira(7)),
                    };
                    v.extend(std::iter::repeat_n(x, n as usize));
                }
                if v.len() > l + q {
                    return zip_ruim("invalid bit length repeat");
                }
                if v[256] == 0 {
                    return zip_ruim("invalid code -- missing end-of-block");
                }
                Rc::new((tabela(&v[..l], true)?, tabela(&v[l..], true)?))
            }
            _ => return zip_ruim("invalid block type"),
        };
        let (lit, dist) = &*t;
        while o.len() <= max {
            let s = b.simbolo(lit)?;
            if s < 256 {
                o.push(s as u8);
                continue;
            }
            if s == 256 {
                break;
            }
            let Some((t, e)) = TAM.get(s as usize - 257) else { return zip_ruim("invalid literal/length code") };
            let t = *t as usize + b.tira(*e as u32) as usize;
            let s = b.simbolo(dist)? as u32;
            if s > 29 {
                return zip_ruim("invalid distance code");
            }
            let e = (s / 2).saturating_sub(1);
            let q = if s < 4 { s + 1 } else { ((2 + s % 2) << e) + 1 + b.tira(e) } as usize;
            if q > o.len() {
                return zip_ruim("invalid distance too far back");
            }
            if o.len() + t > i32::MAX as usize {
                return erro("java.lang.OutOfMemoryError", "Required array size too large");
            }
            for _ in 0..t {
                o.push(o[o.len() - q]);
            }
        }
        if fim {
            break;
        }
    }
    let k = b.usados()?;
    Ok((o, k))
}

// ---- zip ----

fn n16(d: &[u8], i: usize) -> usize {
    u16::from_le_bytes([d[i], d[i + 1]]) as usize
}
fn n32(d: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]])
}

/// `ZipEntry`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ZipItem {
    pub nome: String,
    /// -1 quando o arquivo só diz depois do conteúdo.
    pub tam: i64,
    feito: usize,
    metodo: usize,
    onde: u64,
}
impl ZipItem {
    pub fn eh_pasta(&self) -> bool {
        self.nome.ends_with('/')
    }
}
/// `ZipFile`: lê só o índice, e cada arquivo quando alguém pede. ponytail: sem zip64, que só faz
/// falta acima de 4 GB ou de 65 mil arquivos.
#[derive(Clone, Debug)]
pub struct Zip(Rc<(RefCell<File>, Vec<ZipItem>)>);
impl Zip {
    pub fn abre(p: &Caminho) -> J<Zip> {
        let mut f = File::open(&p.0).map_err(|e| io(e, p))?;
        let total = f.metadata().map_err(|e| io(e, p))?.len();
        if total == 0 {
            return zip_ruim("zip file is empty");
        }
        let mut le = |de: u64, n: usize| -> J<Vec<u8>> {
            let mut v = vec![0; n];
            f.seek(SeekFrom::Start(de)).and_then(|_| f.read_exact(&mut v)).map_err(|e| io(e, p))?;
            Ok(v)
        };
        let n = total.min(22 + 65535) as usize;
        let d = le(total - n as u64, n)?;
        let Some(k) = (0..n.saturating_sub(21)).rev().find(|k| {
            n32(&d, *k) == 0x0605_4b50 && (k + 22 + n16(&d, k + 20) == n || (total - n as u64 + *k as u64).checked_sub(n32(&d, k + 12) as u64).is_some_and(|c| le(c, 4).is_ok_and(|x| n32(&x, 0) == 0x0201_4b50)))
        }) else {
            return zip_ruim("zip END header not found");
        };
        let (tam, onde) = (n32(&d, k + 12) as u64, n32(&d, k + 16) as u64);
        if tam == u32::MAX as u64 || onde == u32::MAX as u64 {
            return zip_ruim("zip64");
        }
        if total - n as u64 + k as u64 == 0 {
            return Ok(Zip(Rc::new((RefCell::new(f), vec![]))));
        }
        let Some(cen) = (total - n as u64 + k as u64).checked_sub(tam) else { return zip_ruim("invalid END header (bad central directory size)") };
        // pode haver outra coisa antes do zip
        let Some(antes) = cen.checked_sub(onde) else { return zip_ruim("invalid END header (bad central directory offset)") };
        let (c, mut i, mut v) = (le(cen, tam as usize)?, 0, vec![]);
        while i + 46 <= c.len() {
            if n32(&c, i) != 0x0201_4b50 {
                return zip_ruim("invalid CEN header (bad signature)");
            }
            if n16(&c, i + 8) & 1 != 0 {
                return zip_ruim("invalid CEN header (encrypted entry)");
            }
            let metodo = n16(&c, i + 10);
            if metodo != 0 && metodo != 8 {
                return zip_ruim(format!("invalid CEN header (bad compression method: {metodo})"));
            }
            let (a, b) = (i + 46 + n16(&c, i + 28), n16(&c, i + 30) + n16(&c, i + 32));
            if a + b > c.len() {
                return zip_ruim("invalid CEN header (bad header size)");
            }
            let Ok(nome) = String::from_utf8(c[i + 46..a].to_vec()) else { return zip_ruim("invalid CEN header (bad entry name)") };
            v.push(ZipItem { nome, tam: n32(&c, i + 24) as i64, feito: n32(&c, i + 20) as usize, metodo, onde: antes + n32(&c, i + 42) as u64 });
            i = a + b;
        }
        if i != c.len() {
            return zip_ruim("invalid CEN header (bad header size)");
        }
        Ok(Zip(Rc::new((RefCell::new(f), v))))
    }
    pub fn itens<'a>(&self) -> Fluxo<'a, ZipItem> {
        Fluxo::de(self.0 .1.clone()).sem_tamanho()
    }
    pub fn item(&self, nome: &str) -> Option<ZipItem> {
        let v = &self.0 .1;
        v.iter().rfind(|x| x.nome == nome).or_else(|| v.iter().rfind(|x| x.nome.strip_suffix('/') == Some(nome))).cloned()
    }
    pub fn le(&self, x: &ZipItem) -> J<Entrada> {
        let mut f = self.0 .0.borrow_mut();
        let mut c = [0; 30];
        let e = |e: std::io::Error| Ex::nova("java.io.IOException", Some(e.to_string()));
        f.seek(SeekFrom::Start(x.onde)).and_then(|_| f.read_exact(&mut c)).map_err(e)?;
        if n32(&c, 0) != 0x0403_4b50 {
            return zip_ruim("ZipFile invalid LOC header (bad signature)");
        }
        let mut v = vec![];
        f.seek(SeekFrom::Current((n16(&c, 26) + n16(&c, 28)) as i64)).and_then(|_| (&mut *f).take(x.feito as u64).read_to_end(&mut v)).map_err(e)?;
        Ok(Entrada::de(if x.metodo == 8 { infla(&v)?.0 } else { v }))
    }
}

struct Lendo {
    d: Vec<u8>,
    i: usize,
    atual: J<Vec<u8>>,
}
/// `ZipInputStream`: vai de arquivo em arquivo, sem olhar o índice.
#[derive(Clone)]
pub struct ZipFluxo(Rc<RefCell<Lendo>>);
impl ZipFluxo {
    pub fn novo(e: &Entrada) -> J<ZipFluxo> {
        Ok(ZipFluxo(Rc::new(RefCell::new(Lendo { d: e.tudo()?, i: 0, atual: Ok(vec![]) }))))
    }
    /// O conteúdo do arquivo atual; na segunda vez, vazio.
    pub fn tudo(&self) -> J<Vec<u8>> {
        std::mem::replace(&mut self.0.borrow_mut().atual, Ok(vec![]))
    }
    pub fn proximo(&self) -> J<Option<ZipItem>> {
        // no Java, passar adiante lê o resto do arquivo atual, e o erro dele aparece aqui
        self.tudo()?;
        let mut s = self.0.borrow_mut();
        let Some(c) = s.d.get(s.i..s.i + 30).filter(|c| n32(c, 0) == 0x0403_4b50).map(<[u8]>::to_vec) else { return Ok(None) };
        let (marcas, metodo, soma) = (n16(&c, 6), n16(&c, 8), n32(&c, 14));
        let (feito, tam) = (n32(&c, 18) as usize, n32(&c, 22) as i64);
        let a = s.i + 30 + n16(&c, 26);
        let b = a + n16(&c, 28);
        if b > s.d.len() {
            return acabou("Unexpected end of ZIP input stream");
        }
        let Ok(nome) = String::from_utf8(s.d[s.i + 30..a].to_vec()) else { return erro("java.lang.IllegalArgumentException", "malformed input") };
        let depois = marcas & 8 != 0;
        if marcas & 1 != 0 {
            return zip_ruim("encrypted ZIP entry not supported");
        }
        if depois && metodo != 8 {
            return zip_ruim("only DEFLATED entries can have EXT descriptor");
        }
        let item = ZipItem { nome, tam: if depois { -1 } else { tam }, metodo, ..Default::default() };
        let dados = &s.d[b..];
        let r = match metodo {
            0 => dados.get(..feito).map(|x| (x.to_vec(), feito)).map_or_else(|| acabou("Unexpected end of ZLIB input stream"), Ok),
            8 => infla(dados),
            m => return zip_ruim(format!("unsupported compression method: {m}")),
        };
        let mut fim = s.d.len();
        s.atual = r.and_then(|(v, n)| {
            let (mut n, mut soma, mut tam) = (n, soma, tam);
            if depois {
                let x = &s.d[b + n..];
                let k = if x.len() >= 16 && n32(x, 0) == 0x0807_4b50 { 4 } else { 0 };
                if x.len() < k + 12 {
                    return acabou("Unexpected end of ZLIB input stream");
                }
                (soma, tam, n) = (n32(x, k), n32(x, k + 8) as i64, n + k + 12);
            }
            if tam != v.len() as i64 {
                return zip_ruim(format!("invalid entry size (expected {tam} but got {} bytes)", v.len()));
            }
            if soma != crc(&v) {
                return zip_ruim(format!("invalid entry CRC (expected 0x{soma:x} but got 0x{:x})", crc(&v)));
            }
            fim = b + n;
            Ok(v)
        });
        s.i = fim;
        Ok(Some(item))
    }
}
pub fn crc(d: &[u8]) -> u32 {
    const T: [u32; 256] = {
        let (mut t, mut i) = ([0; 256], 0);
        while i < 256 {
            let (mut c, mut k) = (i as u32, 0);
            while k < 8 {
                c = if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
                k += 1;
            }
            t[i] = c;
            i += 1;
        }
        t
    };
    !d.iter().fold(!0, |c, b| T[((c ^ *b as u32) & 255) as usize] ^ (c >> 8))
}

/// Os atributos principais de um `Manifest`.
#[derive(Clone, Debug)]
pub struct Manifesto(Rc<Vec<(String, String)>>);
impl Manifesto {
    pub fn le(e: &Entrada) -> J<Manifesto> {
        let ruim = |m: &str| erro("java.io.IOException", m);
        // sem quebra no fim, o Java não vê a última linha
        let (d, mut l, mut i) = (e.tudo()?, vec![], 0);
        while let Some(n) = d[i..].iter().position(|c| *c == b'\n' || *c == b'\r') {
            let fim = i + n + 1 + d[i + n..].starts_with(b"\r\n") as usize;
            if fim - i > 512 {
                return ruim("line too long");
            }
            l.push(&d[i..i + n]);
            i = fim;
        }
        let espaco = |i: usize, l: &[&[u8]], resto: &[u8]| l.get(i).copied().unwrap_or(resto).first() == Some(&b' ');
        let (mut v, mut nome, mut valor) = (vec![], None::<String>, vec![]);
        let (mut principal, mut dentro) = (true, true);
        for (k, x) in l.iter().enumerate() {
            let mais = espaco(k + 1, &l, &d[i..]);
            if x.is_empty() {
                (nome, principal, dentro) = (None, false, false);
                continue;
            }
            if x[0] == b' ' && dentro {
                if nome.is_none() {
                    return ruim("misplaced continuation line");
                }
                valor.extend_from_slice(&x[1..]);
            } else {
                let Some(q) = x.iter().position(|c| *c == b':').filter(|q| x.get(q + 1) == Some(&b' ')) else { return ruim("invalid header field") };
                if q == 0 || q > 70 || !x[..q].iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_' || *c == b'-') {
                    return ruim("invalid header field name");
                }
                let n = String::from_utf8_lossy(&x[..q]).into_owned();
                if !dentro && !n.eq_ignore_ascii_case("name") {
                    return ruim("invalid manifest format");
                }
                dentro = true;
                nome = Some(n);
                valor = x[q + 2..].to_vec();
            }
            if !mais && principal {
                v.push((nome.clone().unwrap(), String::from_utf8_lossy(&valor).into_owned()));
            }
        }
        Ok(Manifesto(Rc::new(v)))
    }
    pub fn valor(&self, n: &str) -> Option<String> {
        self.0.iter().rfind(|x| x.0.eq_ignore_ascii_case(n)).map(|x| x.1.clone())
    }
}

// ---- TOML ----

/// Um valor de uma configuração, que no Java chega como `Object`.
#[derive(Clone, Debug)]
pub enum Valor {
    Texto(String),
    Int(i32),
    Long(i64),
    Real(f64),
    Bool(bool),
    /// Datas e horas, como estão no arquivo.
    Data(String),
    Lista(Rc<Vec<Valor>>),
    Config(Config),
}
impl PartialEq for Valor {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Valor::Lista(a), Valor::Lista(b)) => Rc::ptr_eq(a, b),
            (Valor::Config(a), Valor::Config(b)) => a == b,
            (Valor::Lista(_) | Valor::Config(_), _) | (_, Valor::Lista(_) | Valor::Config(_)) => false,
            _ => self.classe() == o.classe() && self.texto() == o.texto(),
        }
    }
}
impl Valor {
    fn classe(&self) -> &'static str {
        match self {
            Valor::Texto(_) => "java.lang.String",
            Valor::Int(_) => "java.lang.Integer",
            Valor::Long(_) => "java.lang.Long",
            Valor::Real(_) => "java.lang.Double",
            Valor::Bool(_) => "java.lang.Boolean",
            Valor::Data(_) => "java.time.temporal.Temporal",
            Valor::Lista(_) => "java.util.ArrayList",
            Valor::Config(_) => "com.electronwill.nightconfig.core.Config",
        }
    }
    pub fn eh_texto(&self) -> Option<String> {
        if let Valor::Texto(t) = self { Some(t.clone()) } else { None }
    }
    pub fn eh_lista(&self) -> Option<Lista<Valor>> {
        if let Valor::Lista(v) = self { Some(Lista::fixa(v.to_vec())) } else { None }
    }
    pub fn eh_config(&self) -> Option<Config> {
        if let Valor::Config(c) = self { Some(c.clone()) } else { None }
    }
    pub fn como_texto(self) -> J<String> {
        self.eh_texto().map_or_else(|| troca_errada(self.classe(), "java.lang.String"), Ok)
    }
    pub fn como_lista(self) -> J<Lista<Valor>> {
        self.eh_lista().map_or_else(|| troca_errada(self.classe(), "java.util.List"), Ok)
    }
    pub fn como_config(self) -> J<Config> {
        self.eh_config().map_or_else(|| troca_errada(self.classe(), "com.electronwill.nightconfig.core.Config"), Ok)
    }
    /// `(List<Config>)`. O Java só reclama do item errado quando alguém o usa; aqui, já na troca.
    pub fn como_configs(self) -> J<Lista<Config>> {
        self.como_lista()?.itens().into_iter().map(Valor::como_config).collect::<J<Vec<_>>>().map(Lista::fixa)
    }
    pub fn como_textos(self) -> J<Lista<String>> {
        self.como_lista()?.itens().into_iter().map(Valor::como_texto).collect::<J<Vec<_>>>().map(Lista::fixa)
    }
}
impl Texto for Valor {
    fn texto(&self) -> String {
        match self {
            Valor::Texto(t) | Valor::Data(t) => t.clone(),
            Valor::Int(n) => n.to_string(),
            Valor::Long(n) => n.to_string(),
            Valor::Real(n) => n.texto(),
            Valor::Bool(b) => b.to_string(),
            Valor::Lista(v) => format!("[{}]", v.iter().map(|x| x.texto()).collect::<Vec<_>>().join(", ")),
            Valor::Config(c) => format!("SimpleCommentedConfig:{{{}}}", c.0.borrow().v.iter().map(|(k, v)| format!("{k}={}", v.texto())).collect::<Vec<_>>().join(", ")),
        }
    }
}
/// `Config` e `UnmodifiableConfig`, do night-config.
#[derive(Clone, Debug, Default)]
pub struct Config(Rc<RefCell<Pares>>);
/// Os pares na ordem do arquivo, e onde está cada nome.
#[derive(Debug, Default)]
struct Pares {
    v: Vec<(String, Valor)>,
    onde: HashMap<String, usize>,
}
impl PartialEq for Config {
    fn eq(&self, o: &Self) -> bool {
        Rc::ptr_eq(&self.0, &o.0)
    }
}
impl Config {
    fn um(&self, k: &str) -> Option<Valor> {
        let p = self.0.borrow();
        p.onde.get(k).map(|i| p.v[*i].1.clone())
    }
    /// `get(List)`: cada parte do caminho é um nome inteiro.
    pub fn em(&self, k: &[String]) -> Option<Valor> {
        let (u, r) = k.split_last()?;
        r.iter().try_fold(self.clone(), |c, k| c.um(k)?.eh_config())?.um(u)
    }
    /// `get(String)`: os pontos separam as partes.
    pub fn ponto(&self, k: &str) -> Option<Valor> {
        self.em(&k.split('.').map(String::from).collect::<Vec<_>>())
    }
    pub fn pares(&self) -> Vec<(String, Valor)> {
        self.0.borrow().v.clone()
    }
    /// Quem chama já viu que o nome é novo.
    fn poe(&self, k: String, v: Valor) {
        let mut p = self.0.borrow_mut();
        let n = p.v.len();
        p.onde.insert(k.clone(), n);
        p.v.push((k, v));
    }
    /// Mais uma tabela na lista `k`. Devolve se `k` é mesmo uma lista de tabelas.
    fn junta(&self, k: &str, c: &Config) -> bool {
        let mut p = self.0.borrow_mut();
        let Some(i) = p.onde.get(k).copied() else { return false };
        match &mut p.v[i].1 {
            Valor::Lista(v) if matches!(v.last(), Some(Valor::Config(_))) => {
                Rc::make_mut(v).push(Valor::Config(c.clone()));
                true
            }
            _ => false,
        }
    }
}

const LEITURA: &str = "com.electronwill.nightconfig.core.io.ParsingException";
/// `new TomlParser().parse(...)`.
pub fn le_toml(t: &str) -> J<Config> {
    let mut p = Toml { c: t.chars().collect(), i: 0, nivel: 0 };
    let raiz = Config::default();
    let mut aqui = raiz.clone();
    // as tabelas que já apareceram entre colchetes: repetir é erro
    let mut vistas = HashSet::new();
    loop {
        p.pula(true);
        match p.ve() {
            None => return Ok(raiz),
            Some('[') => {
                p.i += 1;
                let varias = p.se('[');
                p.nivel = 0;
                let k = p.chaves()?;
                p.quer(']')?;
                if varias {
                    p.quer(']')?;
                }
                p.fim_da_linha()?;
                let (u, r) = k.split_last().unwrap();
                let mut c = raiz.clone();
                for x in r {
                    c = match c.um(x) {
                        None => {
                            let n = Config::default();
                            c.poe(x.clone(), Valor::Config(n.clone()));
                            n
                        }
                        Some(Valor::Config(n)) => n,
                        Some(Valor::Lista(v)) if matches!(v.last(), Some(Valor::Config(_))) => v.last().unwrap().eh_config().unwrap(),
                        _ => return p.erro(format!("Cannot use key {x} as a table")),
                    };
                }
                aqui = Config::default();
                if varias && c.junta(u, &aqui) {
                    continue;
                }
                match (varias, c.um(u)) {
                    (false, None) => c.poe(u.clone(), Valor::Config(aqui.clone())),
                    (false, Some(Valor::Config(x))) if !vistas.contains(&Rc::as_ptr(&x.0)) => aqui = x,
                    (true, None) => c.poe(u.clone(), Valor::Lista(Rc::new(vec![Valor::Config(aqui.clone())]))),
                    _ => return p.erro(format!("Entry {u} already defined")),
                }
                vistas.insert(Rc::as_ptr(&aqui.0));
            }
            Some(_) => {
                let n = p.nivel;
                p.par(&aqui)?;
                p.nivel = n;
                p.fim_da_linha()?;
            }
        }
    }
}
/// Data, hora ou as duas, com ou sem fuso.
fn data_boa(t: &str) -> bool {
    let n = |t: &str, k: usize, max: u32| t.len() == k && t.bytes().all(|c| c.is_ascii_digit()) && t.parse::<u32>().is_ok_and(|x| x <= max);
    let data = |t: &str| {
        let v: Vec<&str> = t.split('-').collect();
        v.len() == 3 && n(v[0], 4, 9999) && n(v[1], 2, 12) && n(v[2], 2, 31) && {
            let (a, m, d): (u32, u32, u32) = (v[0].parse().unwrap(), v[1].parse().unwrap(), v[2].parse().unwrap());
            let fev = if a % 4 == 0 && (a % 100 != 0 || a % 400 == 0) { 29 } else { 28 };
            m > 0 && d > 0 && d <= [31, fev, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1]
        }
    };
    let hora = |t: &str| {
        let (t, f) = t.split_once('.').unwrap_or((t, "0"));
        let v: Vec<&str> = t.split(':').collect();
        v.len() == 3 && n(v[0], 2, 23) && n(v[1], 2, 59) && n(v[2], 2, 59) && (1..10).contains(&f.len()) && f.bytes().all(|c| c.is_ascii_digit())
    };
    let Some((d, h)) = t.split_once(['T', 't', ' ']) else { return data(t) || hora(t) };
    let h = h.strip_suffix(['Z', 'z']).or_else(|| {
        let (h, f) = h.split_at_checked(h.len().checked_sub(6)?)?;
        let f = f.strip_prefix(['+', '-'])?.split_once(':')?;
        (n(f.0, 2, 18) && n(f.1, 2, 59)).then_some(h)
    }).unwrap_or(h);
    data(d) && hora(h)
}
struct Toml {
    c: Vec<char>,
    i: usize,
    /// Quantas tabelas e listas há em volta, contando as partes dos nomes com ponto.
    nivel: usize,
}
impl Toml {
    fn erro<T>(&self, m: impl Into<String>) -> J<T> {
        erro(LEITURA, m)
    }
    fn ve(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }
    fn se(&mut self, x: char) -> bool {
        let s = self.ve() == Some(x);
        self.i += s as usize;
        s
    }
    fn quer(&mut self, x: char) -> J<()> {
        self.pula(false);
        if self.se(x) { Ok(()) } else { self.erro(format!("Invalid character, expected '{x}'")) }
    }
    /// Espaços; com `linhas`, também quebras e comentários.
    fn pula(&mut self, linhas: bool) {
        while let Some(c) = self.ve() {
            match c {
                ' ' | '\t' => self.i += 1,
                '\n' | '\r' if linhas => self.i += 1,
                '#' if linhas => {
                    while self.ve().is_some_and(|c| c != '\n') {
                        self.i += 1;
                    }
                }
                _ => break,
            }
        }
    }
    fn fim_da_linha(&mut self) -> J<()> {
        self.pula(false);
        match self.ve() {
            None | Some('\n' | '\r' | '#') => Ok(()),
            Some(c) => self.erro(format!("Invalid character '{c}' after the value")),
        }
    }
    fn desce(&mut self) -> J<()> {
        self.nivel += 1;
        if self.nivel > 500 { erro("java.lang.StackOverflowError", "TOML") } else { Ok(()) }
    }
    /// As partes de um nome. Cada uma fica um nível abaixo da outra.
    fn chaves(&mut self) -> J<Vec<String>> {
        let mut v = vec![];
        loop {
            self.desce()?;
            self.pula(false);
            v.push(match self.ve() {
                Some(a @ ('"' | '\'')) => {
                    self.i += 1;
                    self.frase(a)?
                }
                _ => {
                    let a = self.i;
                    while self.ve().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                        self.i += 1;
                    }
                    if a == self.i {
                        return self.erro("Invalid bare key");
                    }
                    self.c[a..self.i].iter().collect()
                }
            });
            self.pula(false);
            if !self.se('.') {
                return Ok(v);
            }
        }
    }
    fn par(&mut self, em: &Config) -> J<()> {
        let k = self.chaves()?;
        self.quer('=')?;
        let v = self.valor()?;
        let (u, r) = k.split_last().unwrap();
        let mut c = em.clone();
        for x in r {
            c = match c.um(x) {
                None => {
                    let n = Config::default();
                    c.poe(x.clone(), Valor::Config(n.clone()));
                    n
                }
                Some(Valor::Config(n)) => n,
                _ => return self.erro(format!("Entry {x} already defined")),
            };
        }
        if c.um(u).is_some() {
            return self.erro(format!("Entry {u} already defined"));
        }
        c.poe(u.clone(), v);
        Ok(())
    }
    fn valor(&mut self) -> J<Valor> {
        self.pula(false);
        let Some(a) = self.ve() else { return erro(LEITURA, "Not enough data available") };
        match a {
            '"' | '\'' => {
                self.i += 1;
                if self.c.get(self.i..self.i + 2) == Some(&[a, a]) {
                    self.i += 2;
                    return self.frase_longa(a).map(Valor::Texto);
                }
                self.frase(a).map(Valor::Texto)
            }
            '[' | '{' => {
                let n = self.nivel;
                self.desce()?;
                self.i += 1;
                let r = if a == '[' { self.vetor() } else { self.tabela() };
                self.nivel = n;
                r
            }
            _ => {
                let b = self.i;
                while self.ve().is_some_and(|c| !",]}#\n\r\t ".contains(c)) {
                    self.i += 1;
                }
                // data e hora podem vir separadas por um espaço
                if self.i - b == 10 && self.c[b + 4] == '-' && self.ve() == Some(' ') && self.c.get(self.i + 1).is_some_and(|c| c.is_ascii_digit()) {
                    self.i += 1;
                    while self.ve().is_some_and(|c| !",]}#\n\r\t ".contains(c)) {
                        self.i += 1;
                    }
                }
                let t: String = self.c[b..self.i].iter().collect();
                self.solto(&t)
            }
        }
    }
    fn solto(&self, t: &str) -> J<Valor> {
        match t {
            "true" => return Ok(Valor::Bool(true)),
            "false" => return Ok(Valor::Bool(false)),
            _ => {}
        }
        let d: Vec<char> = t.chars().collect();
        let num = |c: Option<&char>| c.is_some_and(|c| c.is_ascii_digit());
        if num(d.first()) && (d.get(4) == Some(&'-') || d.get(2) == Some(&':')) {
            return if data_boa(t) { Ok(Valor::Data(t.replacen(' ', "T", 1))) } else { self.erro(format!("Invalid date: {t}")) };
        }
        let ruim = || self.erro(format!("Invalid value: {t}"));
        // o traço baixo só separa algarismos
        if d.iter().enumerate().any(|(i, c)| *c == '_' && !(i > 0 && d[i - 1].is_ascii_hexdigit() && d.get(i + 1).is_some_and(|c| c.is_ascii_hexdigit()))) {
            return ruim();
        }
        let n = t.replace('_', "");
        let inteiro = |v: i64| i32::try_from(v).map_or(Valor::Long(v), Valor::Int);
        for (p, b) in [("0x", 16), ("0o", 8), ("0b", 2)] {
            if let Some(x) = n.strip_prefix(p) {
                return i64::from_str_radix(x, b).ok().filter(|_| !x.starts_with(['+', '-'])).map(inteiro).map_or_else(ruim, Ok);
            }
        }
        let s = n.strip_prefix(['+', '-']).unwrap_or(&n);
        match s {
            "inf" => return Ok(Valor::Real(if n.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY })),
            "nan" => return Ok(Valor::Real(f64::NAN)),
            _ => {}
        }
        let int = s.split(['.', 'e', 'E']).next().unwrap_or("");
        if int.is_empty() || !s.ends_with(|c: char| c.is_ascii_digit()) || s.contains(".e") || s.contains(".E") || (int.len() > 1 && int.starts_with('0')) || !s.bytes().all(|c| c.is_ascii_digit() || b".eE+-".contains(&c)) {
            return ruim();
        }
        if int.len() == s.len() {
            return n.parse().map(inteiro).or_else(|_| ruim());
        }
        n.parse().map(Valor::Real).or_else(|_| ruim())
    }
    fn vetor(&mut self) -> J<Valor> {
        let mut v = vec![];
        loop {
            self.pula(true);
            if self.se(']') {
                return Ok(Valor::Lista(Rc::new(v)));
            }
            v.push(self.valor()?);
            self.pula(true);
            if !self.se(',') {
                if self.se(']') {
                    return Ok(Valor::Lista(Rc::new(v)));
                }
                return self.erro("Invalid character in the array");
            }
        }
    }
    fn tabela(&mut self) -> J<Valor> {
        let c = Config::default();
        self.pula(false);
        if self.se('}') {
            return Ok(Valor::Config(c));
        }
        loop {
            let n = self.nivel;
            self.par(&c)?;
            self.nivel = n;
            self.pula(false);
            if self.se('}') {
                return Ok(Valor::Config(c));
            }
            if !self.se(',') {
                return self.erro("Invalid character in the inline table");
            }
        }
    }
    fn escape(&mut self) -> J<char> {
        let c = self.ve();
        self.i += 1;
        let n = match c {
            Some('b') => return Ok('\u{8}'),
            Some('t') => return Ok('\t'),
            Some('n') => return Ok('\n'),
            Some('f') => return Ok('\u{c}'),
            Some('r') => return Ok('\r'),
            Some(c @ ('"' | '\\')) => return Ok(c),
            Some('u') => 4,
            Some('U') => 8,
            _ => return self.erro("Invalid escape sequence"),
        };
        let h: String = self.c.iter().skip(self.i).take(n).collect();
        self.i += n;
        match u32::from_str_radix(&h, 16).ok().filter(|_| h.len() == n).and_then(char::from_u32) {
            Some(c) => Ok(c),
            None => self.erro("Invalid unicode escape"),
        }
    }
    fn frase(&mut self, a: char) -> J<String> {
        let mut s = String::new();
        loop {
            match self.ve() {
                None | Some('\n') => return self.erro("Invalid string: missing end quote"),
                Some(c) => {
                    self.i += 1;
                    match c {
                        _ if c == a => return Ok(s),
                        '\\' if a == '"' => s.push(self.escape()?),
                        _ => s.push(c),
                    }
                }
            }
        }
    }
    fn frase_longa(&mut self, a: char) -> J<String> {
        if self.ve() == Some('\r') && self.c.get(self.i + 1) == Some(&'\n') {
            self.i += 1;
        }
        self.se('\n');
        let mut s = String::new();
        loop {
            let Some(c) = self.ve() else { return self.erro("Invalid multiline string: missing end quotes") };
            if self.c.get(self.i..self.i + 3) == Some(&[a, a, a]) {
                self.i += 3;
                // aspas coladas no fim ainda são do texto
                while s.len() < usize::MAX && self.ve() == Some(a) && self.i < self.c.len() {
                    self.i += 1;
                    s.push(a);
                }
                return Ok(s);
            }
            self.i += 1;
            if c == '\\' && a == '"' {
                let k = self.i;
                self.pula(false);
                if matches!(self.ve(), Some('\n' | '\r')) {
                    while self.ve().is_some_and(char::is_whitespace) {
                        self.i += 1;
                    }
                } else {
                    self.i = k;
                    s.push(self.escape()?);
                }
            } else {
                s.push(c);
            }
        }
    }
}

// ---- JSON ----

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Num(String),
    Texto(String),
    Lista(Vec<Json>),
    Obj(Vec<(String, Json)>),
}
/// `Gson`, para classes com campos de texto, número e coleções disso.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gson {
    pub bonito: bool,
}
fn sintaxe<T>(m: impl Into<String>) -> J<T> {
    erro("com.google.gson.JsonSyntaxException", m)
}
/// O que o `Gson` sabe ler e escrever.
pub trait ComJson: Sized {
    fn para_json(&self) -> Json;
    fn de_json(j: &Json) -> J<Self>;
}
impl ComJson for String {
    fn para_json(&self) -> Json {
        Json::Texto(self.clone())
    }
    fn de_json(j: &Json) -> J<Self> {
        match j {
            Json::Texto(t) | Json::Num(t) => Ok(t.clone()),
            Json::Bool(b) => Ok(b.to_string()),
            _ => sintaxe("Expected a string"),
        }
    }
}
impl ComJson for bool {
    fn para_json(&self) -> Json {
        Json::Bool(*self)
    }
    fn de_json(j: &Json) -> J<Self> {
        match j {
            Json::Bool(b) => Ok(*b),
            // Boolean.parseBoolean
            Json::Texto(t) => Ok(t.eq_ignore_ascii_case("true")),
            _ => sintaxe("Expected a boolean"),
        }
    }
}
macro_rules! json_inteiro {
    ($($t:ty),*) => { $(impl ComJson for $t {
        fn para_json(&self) -> Json {
            Json::Num(self.to_string())
        }
        fn de_json(j: &Json) -> J<Self> {
            let (Json::Num(t) | Json::Texto(t)) = j else { return sintaxe("Expected a number") };
            // 5.0 também é inteiro
            t.parse().ok().or_else(|| t.parse::<f64>().ok().filter(|x| *x == (*x as $t) as f64).map(|x| x as $t)).map_or_else(|| sintaxe(format!("Expected an int but was {t}")), Ok)
        }
    })* };
}
json_inteiro!(i32, i64);
impl<T: ComJson> ComJson for Option<T> {
    fn para_json(&self) -> Json {
        self.as_ref().map_or(Json::Nulo, T::para_json)
    }
    fn de_json(j: &Json) -> J<Self> {
        if *j == Json::Nulo { Ok(None) } else { T::de_json(j).map(Some) }
    }
}
fn itens_json<T: ComJson>(j: &Json) -> J<Vec<T>> {
    match j {
        // null dentro da coleção também cai aqui: o código convertido não o guarda
        Json::Lista(v) => v.iter().map(T::de_json).collect(),
        _ => sintaxe("Expected BEGIN_ARRAY"),
    }
}
impl<T: ComJson + Clone + PartialEq> ComJson for Lista<T> {
    fn para_json(&self) -> Json {
        Json::Lista(self.itens().iter().map(T::para_json).collect())
    }
    fn de_json(j: &Json) -> J<Self> {
        itens_json(j).map(Lista::nova)
    }
}
impl<T: ComJson + Clone + Eq + std::hash::Hash> ComJson for Conjunto<T> {
    fn para_json(&self) -> Json {
        Json::Lista(self.itens().iter().map(T::para_json).collect())
    }
    fn de_json(j: &Json) -> J<Self> {
        itens_json(j).map(Conjunto::novo)
    }
}
impl Gson {
    pub fn escreve(&self, j: &Json) -> String {
        let mut o = String::new();
        self.poe(&mut o, j, 0);
        o
    }
    fn poe(&self, o: &mut String, j: &Json, n: usize) {
        let linha = |o: &mut String, n: usize| {
            if self.bonito {
                *o += "\n";
                *o += &"  ".repeat(n);
            }
        };
        match j {
            Json::Nulo => *o += "null",
            Json::Bool(b) => *o += &b.to_string(),
            Json::Num(t) => *o += t,
            Json::Texto(t) => aspas(o, t),
            Json::Lista(v) => {
                *o += "[";
                for (i, x) in v.iter().enumerate() {
                    *o += if i > 0 { "," } else { "" };
                    linha(o, n + 1);
                    self.poe(o, x, n + 1);
                }
                if !v.is_empty() {
                    linha(o, n);
                }
                *o += "]";
            }
            Json::Obj(v) => {
                *o += "{";
                let mut v = v.iter().filter(|x| x.1 != Json::Nulo).peekable();
                let vazio = v.peek().is_none();
                for (i, (k, x)) in v.enumerate() {
                    *o += if i > 0 { "," } else { "" };
                    linha(o, n + 1);
                    aspas(o, k);
                    *o += if self.bonito { ": " } else { ":" };
                    self.poe(o, x, n + 1);
                }
                if !vazio {
                    linha(o, n);
                }
                *o += "}";
            }
        }
    }
    /// Os campos do objeto, ou `None` para um texto vazio ou `null`.
    pub fn le(&self, t: &str) -> J<Option<Vec<(String, Json)>>> {
        match le_json(t)? {
            Json::Obj(v) => Ok(Some(v)),
            Json::Nulo => Ok(None),
            _ => sintaxe("Expected BEGIN_OBJECT"),
        }
    }
}
/// Um texto vazio vale `null`.
fn le_json(t: &str) -> J<Json> {
    let mut p = LeJson { c: t.chars().collect(), i: 0, nivel: 0 };
    if p.ve(true).is_none() {
        return Ok(Json::Nulo);
    }
    let j = p.valor()?;
    if p.c[p.i..].iter().any(|c| !" \t\r\n".contains(*c)) {
        return sintaxe("Use JsonReader.setStrictness(Strictness.LENIENT) to accept malformed JSON");
    }
    Ok(j)
}
/// Se é um número pela regra do JSON; `01` e `1.` o Gson lê como texto.
fn numero_json(t: &str) -> bool {
    let so = |t: &str| !t.is_empty() && t.bytes().all(|c| c.is_ascii_digit());
    let t = t.strip_prefix('-').unwrap_or(t);
    let (n, e) = t.split_once(['e', 'E']).map_or((t, None), |(a, b)| (a, Some(b)));
    let (a, b) = n.split_once('.').map_or((n, None), |(a, b)| (a, Some(b)));
    so(a) && (a == "0" || !a.starts_with('0')) && b.is_none_or(so) && e.is_none_or(|e| so(e.strip_prefix(['+', '-']).unwrap_or(e)))
}
/// Um JSON já lido, para o `JsonParser` de `bibliotecas/gson.rs` montar os objetos dele.
#[derive(Clone, Debug, PartialEq)]
pub struct JsonLido(Json);
impl JsonLido {
    pub fn le(t: &str) -> J<JsonLido> {
        le_json(t).map(JsonLido)
    }
    pub fn tipo(&self) -> i32 {
        match self.0 {
            Json::Nulo => 0,
            Json::Bool(_) => 1,
            Json::Num(_) => 2,
            Json::Texto(_) => 3,
            Json::Lista(_) => 4,
            Json::Obj(_) => 5,
        }
    }
    pub fn escrito(&self) -> String {
        match &self.0 {
            Json::Bool(b) => b.to_string(),
            Json::Num(t) | Json::Texto(t) => t.clone(),
            _ => String::new(),
        }
    }
    pub fn tamanho(&self) -> i32 {
        match &self.0 {
            Json::Lista(v) => v.len() as i32,
            Json::Obj(v) => v.len() as i32,
            _ => 0,
        }
    }
    pub fn nome(&self, i: i32) -> String {
        if let Json::Obj(v) = &self.0 { v[i as usize].0.clone() } else { String::new() }
    }
    pub fn item(&self, i: i32) -> JsonLido {
        JsonLido(match &self.0 {
            Json::Lista(v) => v[i as usize].clone(),
            Json::Obj(v) => v[i as usize].1.clone(),
            x => x.clone(),
        })
    }
}
/// O campo `k` de um objeto lido; o último, se vier repetido.
pub fn campo_json<T: ComJson>(v: &[(String, Json)], k: &str) -> J<Option<T>> {
    v.iter().rfind(|x| x.0 == k).map(|x| T::de_json(&x.1)).transpose()
}
fn aspas(o: &mut String, t: &str) {
    o.push('"');
    for c in t.chars() {
        match c {
            '"' => *o += "\\\"",
            '\\' => *o += "\\\\",
            '\t' => *o += "\\t",
            '\u{8}' => *o += "\\b",
            '\n' => *o += "\\n",
            '\r' => *o += "\\r",
            '\u{c}' => *o += "\\f",
            '<' | '>' | '&' | '=' | '\'' | '\u{2028}' | '\u{2029}' | '\0'..='\u{1f}' => *o += &format!("\\u{:04x}", c as u32),
            _ => o.push(c),
        }
    }
    o.push('"');
}
/// Tolerante como o `Gson.fromJson`: aceita comentários, aspas simples e texto sem aspas.
struct LeJson {
    c: Vec<char>,
    i: usize,
    nivel: usize,
}
impl LeJson {
    /// A próxima letra que importa. Um comentário aberto conta como fim.
    fn ve(&mut self, inicio: bool) -> Option<char> {
        if inicio && self.i == 0 && self.c.first() == Some(&'\u{feff}') {
            self.i = 1;
        }
        loop {
            match (self.c.get(self.i)?, self.c.get(self.i + 1)) {
                (' ' | '\t' | '\n' | '\r', _) => self.i += 1,
                ('#', _) | ('/', Some('/')) => {
                    while self.c.get(self.i).is_some_and(|c| *c != '\n' && *c != '\r') {
                        self.i += 1;
                    }
                }
                ('/', Some('*')) => {
                    self.i += 2;
                    while self.c.get(self.i..self.i + 2)? != ['*', '/'] {
                        self.i += 1;
                    }
                    self.i += 2;
                }
                (c, _) => return Some(*c),
            }
        }
    }
    fn valor(&mut self) -> J<Json> {
        self.nivel += 1;
        // o mesmo limite do Gson
        if self.nivel > 255 {
            return sintaxe("Nesting limit 255 reached");
        }
        let r = match self.ve(false) {
            None => sintaxe("End of input"),
            Some('{') => {
                self.i += 1;
                self.objeto()
            }
            Some('[') => {
                self.i += 1;
                self.lista()
            }
            Some('"' | '\'') => self.nome().map(Json::Texto),
            Some(_) => {
                let t = self.nome()?;
                Ok(match t.to_ascii_lowercase().as_str() {
                    "null" => Json::Nulo,
                    "true" => Json::Bool(true),
                    "false" => Json::Bool(false),
                    _ if numero_json(&t) => Json::Num(t),
                    _ => Json::Texto(t),
                })
            }
        };
        self.nivel -= 1;
        r
    }
    fn lista(&mut self) -> J<Json> {
        let mut v = vec![];
        loop {
            match self.ve(false) {
                Some(']') if v.is_empty() => break,
                // entre vírgulas, sem nada, é null
                Some(']' | ',' | ';') => v.push(Json::Nulo),
                _ => v.push(self.valor()?),
            }
            match self.ve(false) {
                Some(',' | ';') => self.i += 1,
                Some(']') => break,
                _ => return sintaxe("Unterminated array"),
            }
        }
        self.i += 1;
        Ok(Json::Lista(v))
    }
    fn objeto(&mut self) -> J<Json> {
        let mut v = vec![];
        loop {
            match self.ve(false) {
                Some('}') if v.is_empty() => break,
                Some('}') | None => return sintaxe("Expected name"),
                _ => {}
            }
            let k = self.nome()?;
            match self.ve(false) {
                Some(':') => self.i += 1,
                Some('=') => {
                    self.i += 1;
                    if self.c.get(self.i) == Some(&'>') {
                        self.i += 1;
                    }
                }
                _ => return sintaxe("Expected ':'"),
            }
            let x = self.valor()?;
            v.push((k, x));
            match self.ve(false) {
                Some(',' | ';') => self.i += 1,
                Some('}') => break,
                _ => return sintaxe("Unterminated object"),
            }
        }
        self.i += 1;
        Ok(Json::Obj(v))
    }
    fn nome(&mut self) -> J<String> {
        let mut s: Vec<u16> = vec![];
        let mut b = [0; 2];
        let Some(a @ ('"' | '\'')) = self.ve(false) else {
            let k = self.i;
            while self.c.get(self.i).is_some_and(|c| !"/\\;#=, {}[]:\t\u{c}\r\n".contains(*c)) {
                self.i += 1;
            }
            return if k == self.i { sintaxe("Expected value") } else { Ok(self.c[k..self.i].iter().collect()) };
        };
        self.i += 1;
        loop {
            let Some(c) = self.c.get(self.i).copied() else { return sintaxe("Unterminated string") };
            self.i += 1;
            if c == a {
                return Ok(String::from_utf16_lossy(&s));
            }
            if c != '\\' {
                s.extend_from_slice(c.encode_utf16(&mut b));
                continue;
            }
            let c = self.c.get(self.i).copied();
            self.i += 1;
            s.push(match c {
                Some('u') => {
                    let h: String = self.c.iter().skip(self.i).take(4).collect();
                    self.i += 4;
                    match u16::from_str_radix(&h, 16) {
                        Ok(n) if h.len() == 4 => n,
                        _ => return sintaxe(format!("Malformed Unicode escape \\u{h}")),
                    }
                }
                Some('t') => 9,
                Some('b') => 8,
                Some('n') => 10,
                Some('r') => 13,
                Some('f') => 12,
                Some(c @ ('\n' | '\'' | '"' | '\\' | '/')) => c as u16,
                _ => return sintaxe("Invalid escape sequence"),
            });
        }
    }
}

// ---- imagens ----

/// `NativeImage`: pixels em RGBA, de cima para baixo.
#[derive(Clone, Debug)]
pub struct Imagem(Rc<(i32, i32, Vec<u8>)>);
impl PartialEq for Imagem {
    fn eq(&self, o: &Self) -> bool {
        Rc::ptr_eq(&self.0, &o.0)
    }
}
impl Imagem {
    pub fn largura(&self) -> i32 {
        self.0 .0
    }
    pub fn altura(&self) -> i32 {
        self.0 .1
    }
    pub fn rgba(&self) -> &[u8] {
        &self.0 .2
    }
    /// `NativeImage.read`, só de PNG.
    pub fn le(d: &[u8]) -> J<Imagem> {
        Self::png(d).ok_or_else(|| Ex::nova("java.io.IOException", Some("Could not load image: bad PNG".into())))
    }
    fn png(d: &[u8]) -> Option<Imagem> {
        let n = |i: usize| Some(u32::from_be_bytes(d.get(i..i + 4)?.try_into().ok()?));
        if !d.starts_with(b"\x89PNG\r\n\x1a\n") || d.get(12..16)? != b"IHDR" {
            return None;
        }
        let (l, a) = (n(16)? as usize, n(20)? as usize);
        let [bits, tipo, 0, 0, tranca] = *d.get(24..29)? else { return None };
        let canais = match (tipo, bits) {
            (0, 1 | 2 | 4 | 8 | 16) | (3, 1 | 2 | 4 | 8) => 1,
            (2, 8 | 16) => 3,
            (4, 8 | 16) => 2,
            (6, 8 | 16) => 4,
            _ => return None,
        };
        if l == 0 || a == 0 || l.checked_mul(a)? > 1 << 28 || tranca > 1 {
            return None;
        }
        let (mut i, mut dados, mut cores, mut some) = (8, vec![], vec![], vec![]);
        loop {
            let t = n(i)? as usize;
            let c = d.get(i + 8..(i + 8).checked_add(t)?);
            match d.get(i + 4..i + 8)? {
                b"IDAT" => dados.extend_from_slice(c?),
                b"PLTE" => cores = c?.to_vec(),
                b"tRNS" => some = c?.to_vec(),
                b"IEND" => break,
                _ => {}
            }
            i += 12 + t;
        }
        if tipo == 3 && cores.len() < 3 {
            return None;
        }
        let passo = (canais * bits as usize).div_ceil(8);
        let partes: &[[usize; 4]] = if tranca == 1 { &[[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4], [0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]] } else { &[[0, 0, 1, 1]] };
        let lado = |[x0, y0, dx, dy]: &[usize; 4]| (l.saturating_sub(*x0).div_ceil(*dx), a.saturating_sub(*y0).div_ceil(*dy));
        // o tamanho certo dos dados, antes de abrir e de guardar lugar para os pontos
        let certo: usize = partes.iter().map(lado).filter(|(pl, _)| *pl > 0).map(|(pl, pa)| pa * (1 + (pl * canais * bits as usize).div_ceil(8))).sum();
        let d = infla_ate(dados.get(2..)?, certo).ok()?.0;
        if d.len() < certo {
            return None;
        }
        let mut o = vec![0u8; l * a * 4];
        let mut p = 0;
        for q in partes {
            let ([x0, y0, dx, dy], (pl, pa)) = (q, lado(q));
            if pl == 0 || pa == 0 {
                continue;
            }
            let t = (pl * canais * bits as usize).div_ceil(8);
            let mut cima = vec![0u8; t];
            for y in 0..pa {
                let filtro = *d.get(p)?;
                let mut r = d.get(p + 1..p + 1 + t)?.to_vec();
                p += 1 + t;
                for k in 0..t {
                    let (e, c, ec) = (if k >= passo { r[k - passo] } else { 0 }, cima[k], if k >= passo { cima[k - passo] } else { 0 });
                    r[k] = r[k].wrapping_add(match filtro {
                        0 => 0,
                        1 => e,
                        2 => c,
                        3 => ((e as u16 + c as u16) / 2) as u8,
                        4 => {
                            let q = e as i32 + c as i32 - ec as i32;
                            let (de, dc, dq) = ((q - e as i32).abs(), (q - c as i32).abs(), (q - ec as i32).abs());
                            if de <= dc && de <= dq { e } else if dc <= dq { c } else { ec }
                        }
                        _ => return None,
                    });
                }
                for x in 0..pl {
                    // o canal k, com todos os bits e em 8 bits
                    let v = |k: usize| -> (u16, u8) {
                        let q = x * canais + k;
                        match bits {
                            16 => (u16::from_be_bytes([r[q * 2], r[q * 2 + 1]]), r[q * 2]),
                            8 => (r[q] as u16, r[q]),
                            b => {
                                let b = b as usize;
                                let m = (1u16 << b) - 1;
                                let z = r[q * b / 8] as u16 >> (8 - b - q * b % 8) & m;
                                (z, (z * (255 / m)) as u8)
                            }
                        }
                    };
                    // a cor que o tRNS manda sumir
                    let sumiu = |k: usize| some.get(k * 2..k * 2 + 2).is_some_and(|s| u16::from_be_bytes([s[0], s[1]]) == v(k).0);
                    let px = match tipo {
                        0 => [v(0).1, v(0).1, v(0).1, if sumiu(0) { 0 } else { 255 }],
                        2 => [v(0).1, v(1).1, v(2).1, if sumiu(0) && sumiu(1) && sumiu(2) { 0 } else { 255 }],
                        3 => {
                            let k = v(0).0 as usize;
                            let c = cores.get(k * 3..k * 3 + 3)?;
                            [c[0], c[1], c[2], some.get(k).copied().unwrap_or(255)]
                        }
                        4 => [v(0).1, v(0).1, v(0).1, v(1).1],
                        _ => [v(0).1, v(1).1, v(2).1, v(3).1],
                    };
                    let q = ((y * dy + y0) * l + x * dx + x0) * 4;
                    o[q..q + 4].copy_from_slice(&px);
                }
                cima = r;
            }
        }
        Some(Imagem(Rc::new((l as i32, a as i32, o))))
    }
}
