//! Itens, jogador e mundo, como o Minecraft os mostra para um mod em Java. Licença MIT.
//! Quem fala com o jogo de verdade é um `Lado`: o servidor ou o cliente, enquanto ele chama o mod.
#![allow(dead_code, clippy::all)]

use crate::apoio::*;
use crate::jogo::{Componente, Eventos, Id};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// O que o jogo sabe fazer pelo mod. No cliente, o que muda o mundo não faz nada: o servidor é quem manda,
/// e o resultado dele chega logo depois.
pub trait Lado {
    fn cliente(&self) -> bool;
    fn nome(&self, e: Ente) -> String;
    fn posicao(&self, e: Ente) -> Ponto;
    /// Para os lados e para cima, em graus.
    fn giro(&self, e: Ente) -> (f32, f32);
    fn olhar(&self, e: Ente) -> Ponto;
    fn olhos(&self, e: Ente) -> Ponto;
    fn agachado(&self, e: Ente) -> bool;
    fn correndo(&self, e: Ente) -> bool;
    fn no_chao(&self, e: Ente) -> bool;
    fn na_agua(&self, e: Ente) -> bool;
    fn em_chamas(&self, e: Ente) -> bool;
    fn vida(&self, e: Ente) -> f32;
    fn vida_maxima(&self, e: Ente) -> f32;
    fn criativo(&self, e: Ente) -> bool;
    fn sem_gasto(&self, e: Ente) -> bool;
    fn fome(&self, e: Ente) -> i32;
    /// Item e quantidade. `outra` é a mão secundária.
    fn na_mao(&self, e: Ente, outra: bool) -> Option<(Id, i32)>;
    fn em_espera(&self, e: Ente, item: &Id) -> bool;
    fn diz(&self, e: Ente, t: &Componente, acima: bool);
    fn cura(&self, e: Ente, n: f32);
    fn poe_vida(&self, e: Ente, n: f32);
    fn poe_efeito(&self, e: Ente, x: &EfeitoAtivo) -> bool;
    fn tira_efeito(&self, e: Ente, x: &str) -> bool;
    fn queima(&self, e: Ente, tiques: i32);
    fn apaga(&self, e: Ente);
    fn leva(&self, e: Ente, p: Ponto);
    fn velocidade(&self, e: Ente) -> Ponto;
    fn empurra(&self, e: Ente, p: Ponto);
    fn poe_velocidade(&self, e: Ente, p: Ponto);
    fn alimenta(&self, e: Ente, fome: i32, saturacao: f32);
    fn experiencia(&self, e: Ente, pontos: i32);
    fn niveis(&self, e: Ente, n: i32);
    fn espera(&self, e: Ente, item: &Id, tiques: i32);
    fn poe_na_mao(&self, e: Ente, outra: bool, item: Option<(&Id, i32)>) -> J<()>;
    /// Muda a quantidade do que está na mão, sem mexer no resto dele.
    fn conta_na_mao(&self, e: Ente, outra: bool, n: i32) -> J<()>;
    /// Gasta o item da mão. Volta a quantidade que sobrou.
    fn gasta(&self, e: Ente, outra: bool, n: i32) -> J<i32>;
    fn da(&self, e: Ente, item: &Id, n: i32) -> J<()>;
    /// `menos` é o jogador que não ouve, porque o cliente dele já tocou o som.
    fn som(&self, menos: Option<Ente>, p: Ponto, som: &str, canal: Canal_, volume: f32, tom: f32);
    fn bloco(&self, p: Lugar) -> Option<Id>;
    fn poe_bloco(&self, p: Lugar, b: &Id, avisos: i32) -> J<bool>;
    fn quebra(&self, p: Lugar, solta: bool) -> J<bool>;
    fn chove(&self) -> bool;
    fn hora(&self) -> i64;
}
thread_local! {
    static LADO: RefCell<Option<Rc<dyn Lado>>> = const { RefCell::new(None) };
    static ITENS: RefCell<Vec<Item>> = const { RefCell::new(vec![]) };
    /// As pilhas que o mod já pegou de cada mão neste momento do jogo: pegar de novo é pegar a mesma.
    static MAOS: RefCell<Vec<((Ente, bool), Pilha)>> = const { RefCell::new(vec![]) };
    static ENTROU: RefCell<Vec<Rc<dyn Fn(EvEntrou) -> J<()>>>> = const { RefCell::new(vec![]) };
}
/// Usa `l` como jogo enquanto `f` roda.
pub fn com_lado<X>(l: Rc<dyn Lado>, f: impl FnOnce() -> X) -> X {
    struct Volta(Option<Rc<dyn Lado>>, Vec<((Ente, bool), Pilha)>);
    impl Drop for Volta {
        fn drop(&mut self) {
            LADO.with(|x| *x.borrow_mut() = self.0.take());
            MAOS.with(|x| *x.borrow_mut() = std::mem::take(&mut self.1));
        }
    }
    let _volta = Volta(LADO.with(|x| x.borrow_mut().replace(l)), MAOS.take());
    f()
}
fn lado() -> J<Rc<dyn Lado>> {
    LADO.with(|x| x.borrow().clone()).ok_or_else(|| nao_convertido("mexe no mundo fora de um momento em que o jogo chama o mod"))
}

/// `Entity`, `LivingEntity`, `Player` e `ServerPlayer`: quem é, pelo número que o jogo deu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ente {
    pub id: u32,
    /// Só os jogadores têm.
    pub uuid: Option<u128>,
}
impl Ente {
    pub fn jogador(&self) -> bool {
        self.uuid.is_some()
    }
    pub fn jogador_do_servidor(&self) -> J<bool> {
        Ok(self.jogador() && !lado()?.cliente())
    }
    pub fn uuid_texto(&self) -> J<String> {
        let u = format!("{:032x}", self.uuid.ok_or_else(|| nao_convertido("o UUID de uma criatura"))?);
        Ok([&u[..8], &u[8..12], &u[12..16], &u[16..20], &u[20..]].join("-"))
    }
    pub fn nome(&self) -> J<Componente> {
        Ok(Componente::letra(&lado()?.nome(*self)))
    }
    pub fn posicao(&self) -> J<Ponto> {
        Ok(lado()?.posicao(*self))
    }
    pub fn lugar(&self) -> J<Lugar> {
        Ok(Lugar::em(self.posicao()?))
    }
    pub fn giro(&self) -> J<(f32, f32)> {
        Ok(lado()?.giro(*self))
    }
    pub fn olhar(&self) -> J<Ponto> {
        Ok(lado()?.olhar(*self))
    }
    pub fn olhos(&self) -> J<Ponto> {
        Ok(lado()?.olhos(*self))
    }
    pub fn agachado(&self) -> J<bool> {
        Ok(lado()?.agachado(*self))
    }
    pub fn correndo(&self) -> J<bool> {
        Ok(lado()?.correndo(*self))
    }
    pub fn no_chao(&self) -> J<bool> {
        Ok(lado()?.no_chao(*self))
    }
    pub fn na_agua(&self) -> J<bool> {
        Ok(lado()?.na_agua(*self))
    }
    pub fn em_chamas(&self) -> J<bool> {
        Ok(lado()?.em_chamas(*self))
    }
    pub fn vida(&self) -> J<f32> {
        Ok(lado()?.vida(*self))
    }
    pub fn vida_maxima(&self) -> J<f32> {
        Ok(lado()?.vida_maxima(*self))
    }
    pub fn criativo(&self) -> J<bool> {
        Ok(lado()?.criativo(*self))
    }
    pub fn sem_gasto(&self) -> J<bool> {
        Ok(lado()?.sem_gasto(*self))
    }
    pub fn fome(&self) -> J<i32> {
        Ok(lado()?.fome(*self))
    }
    pub fn velocidade(&self) -> J<Ponto> {
        Ok(lado()?.velocidade(*self))
    }
    pub fn na_mao(&self, outra: bool) -> J<Pilha> {
        let l = lado()?;
        let (onde, agora) = ((*self, outra), l.na_mao(*self, outra));
        if let Some(p) = MAOS.with(|m| m.borrow().iter().find(|x| x.0 == onde).map(|x| x.1.clone())) {
            // no cliente, o que o mod mudou só existe na pilha dele
            if l.cliente() {
                return Ok(p);
            }
            let n = agora.as_ref().map_or(0, |x| x.1);
            if n == 0 && p.vazia() {
                return Ok(p);
            }
            if agora.as_ref().map(|x| &x.0) == p.item().as_ref() {
                p.0.borrow_mut().n = n;
                return Ok(p);
            }
        }
        let p = Pilha::na_mao(*self, outra, agora);
        p.segura(onde);
        Ok(p)
    }
    pub fn diz(&self, t: &Componente, acima: bool) -> J<()> {
        Ok(lado()?.diz(*self, t, acima))
    }
    pub fn cura(&self, n: f32) -> J<()> {
        Ok(lado()?.cura(*self, n))
    }
    pub fn poe_vida(&self, n: f32) -> J<()> {
        Ok(lado()?.poe_vida(*self, n))
    }
    pub fn poe_efeito(&self, x: &EfeitoAtivo) -> J<bool> {
        Ok(lado()?.poe_efeito(*self, x))
    }
    pub fn tira_efeito(&self, x: &str) -> J<bool> {
        Ok(lado()?.tira_efeito(*self, x))
    }
    /// `igniteForTicks` não encurta o fogo que já dura mais; o jogo cuida disso no `Lado`.
    pub fn queima(&self, tiques: i32) -> J<()> {
        Ok(lado()?.queima(*self, tiques))
    }
    pub fn apaga(&self) -> J<()> {
        Ok(lado()?.apaga(*self))
    }
    pub fn leva(&self, x: f64, y: f64, z: f64) -> J<()> {
        Ok(lado()?.leva(*self, Ponto(x, y, z)))
    }
    pub fn empurra(&self, x: f64, y: f64, z: f64) -> J<()> {
        Ok(lado()?.empurra(*self, Ponto(x, y, z)))
    }
    pub fn poe_velocidade(&self, p: Ponto) -> J<()> {
        Ok(lado()?.poe_velocidade(*self, p))
    }
    pub fn alimenta(&self, fome: i32, saturacao: f32) -> J<()> {
        Ok(lado()?.alimenta(*self, fome, saturacao))
    }
    pub fn experiencia(&self, n: i32) -> J<()> {
        if n < 0 {
            return Err(nao_convertido("tira pontos de experiência"));
        }
        Ok(lado()?.experiencia(*self, n))
    }
    pub fn niveis(&self, n: i32) -> J<()> {
        Ok(lado()?.niveis(*self, n))
    }
    pub fn poe_na_mao(&self, outra: bool, p: &Pilha) -> J<()> {
        let l = lado()?;
        if p.0.borrow().lugar == Some((*self, outra)) {
            return Ok(());
        }
        p.so_nova("guarda na mão um item que já estava em outro lugar")?;
        l.poe_na_mao(*self, outra, p.item().map(|i| (i, p.conta())).as_ref().map(|(i, n)| (i, *n)))?;
        // daqui em diante, mexer nela é mexer na mão
        p.0.borrow_mut().lugar = Some((*self, outra));
        p.segura((*self, outra));
        Ok(())
    }
    /// `addItem`: o que não cabe cai no chão, como no comando `/give`.
    pub fn recebe(&self, p: &Pilha) -> J<bool> {
        let l = lado()?;
        p.so_nova("dá ao jogador um item que já estava em outro lugar")?;
        let Some(i) = p.item() else { return Ok(false) };
        l.da(*self, &i, p.conta())?;
        p.0.borrow_mut().n = 0;
        Ok(true)
    }
    /// `Player.playSound`: quem usa ouve pelo cliente dele, e os outros pelo servidor.
    pub fn toca(&self, som: &str, volume: f32, tom: f32) -> J<()> {
        let l = lado()?;
        Ok(l.som(self.jogador().then_some(*self), l.posicao(*self), som, if self.jogador() { Canal_::Players } else { Canal_::Neutral }, volume, tom))
    }
}

/// `ItemCooldowns` de um jogador.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Esperas(pub Ente);
impl Esperas {
    pub fn poe(&self, p: &Pilha, tiques: i32) -> J<()> {
        if let Some(i) = p.item() {
            lado()?.espera(self.0, &i, tiques);
        }
        Ok(())
    }
    pub fn tem(&self, p: &Pilha) -> J<bool> {
        Ok(match p.item() {
            Some(i) => lado()?.em_espera(self.0, &i),
            None => false,
        })
    }
}

/// `Vec3`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Ponto(pub f64, pub f64, pub f64);
impl Ponto {
    pub fn mais(&self, p: Ponto) -> Ponto {
        self.soma(p.0, p.1, p.2)
    }
    pub fn soma(&self, x: f64, y: f64, z: f64) -> Ponto {
        Ponto(self.0 + x, self.1 + y, self.2 + z)
    }
    pub fn vezes(&self, n: f64) -> Ponto {
        Ponto(self.0 * n, self.1 * n, self.2 * n)
    }
    pub fn tamanho(&self) -> f64 {
        (self.0 * self.0 + self.1 * self.1 + self.2 * self.2).sqrt()
    }
}
/// `BlockPos`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Lugar(pub i32, pub i32, pub i32);
impl Lugar {
    pub fn em(p: Ponto) -> Lugar {
        Lugar(p.0.floor() as i32, p.1.floor() as i32, p.2.floor() as i32)
    }
    pub fn soma(&self, x: i32, y: i32, z: i32) -> Lugar {
        Lugar(self.0.wrapping_add(x), self.1.wrapping_add(y), self.2.wrapping_add(z))
    }
    pub fn meio(&self) -> Ponto {
        Ponto(self.0 as f64 + 0.5, self.1 as f64 + 0.5, self.2 as f64 + 0.5)
    }
    pub fn texto(&self) -> String {
        format!("BlockPos{{x={}, y={}, z={}}}", self.0, self.1, self.2)
    }
}

/// `SoundSource`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Canal_ {
    Master,
    Music,
    Records,
    Weather,
    Blocks,
    Hostile,
    Neutral,
    Players,
    Ambient,
    Voice,
    Ui,
}

/// `Level` e `ServerLevel`: o mundo em que o mod foi chamado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nivel;
impl Nivel {
    pub fn cliente(&self) -> J<bool> {
        Ok(lado()?.cliente())
    }
    pub fn toca(&self, menos: Option<Ente>, p: Ponto, som: &str, canal: Canal_, volume: f32, tom: f32) -> J<()> {
        Ok(lado()?.som(menos, p, som, canal, volume, tom))
    }
    pub fn estado(&self, p: Lugar) -> J<Estado_> {
        // fora do mundo o Java também responde com um bloco vazio
        Ok(Estado_(lado()?.bloco(p).unwrap_or_else(|| Id("minecraft".into(), "void_air".into())), false))
    }
    pub fn poe(&self, p: Lugar, e: &Estado_, avisos: i32) -> J<bool> {
        if !e.1 {
            return Err(nao_convertido("copia um bloco com o estado dele"));
        }
        lado()?.poe_bloco(p, &e.0, avisos)
    }
    pub fn quebra(&self, p: Lugar, solta: bool) -> J<bool> {
        lado()?.quebra(p, solta)
    }
    pub fn chove(&self) -> J<bool> {
        Ok(lado()?.chove())
    }
    pub fn hora(&self) -> J<i64> {
        Ok(lado()?.hora())
    }
}
/// `BlockState`: o bloco, e se está como sai de `defaultBlockState`.
#[derive(Clone, Debug, PartialEq)]
pub struct Estado_(pub Id, pub bool);
impl Estado_ {
    pub fn vazio(&self) -> bool {
        self.0.0 == "minecraft" && matches!(self.0.1.as_str(), "air" | "cave_air" | "void_air")
    }
}

/// `MobEffectInstance`.
#[derive(Clone, Debug, PartialEq)]
pub struct EfeitoAtivo {
    pub efeito: String,
    pub tiques: i32,
    pub forca: i32,
    pub ambiente: bool,
    pub visivel: bool,
    pub icone: bool,
}

/// `Rarity`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Raridade {
    Common,
    Uncommon,
    Rare,
    Epic,
}
/// `FoodProperties`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Comida {
    pub fome: i32,
    pub modificador: f32,
    pub sempre: bool,
}
/// `FoodProperties.Builder`: cada método muda e devolve o mesmo objeto.
#[derive(Clone, Debug, Default)]
pub struct Receita(Rc<RefCell<Comida>>);
impl Receita {
    pub fn com<T>(self, x: T, f: impl FnOnce(&mut Comida, T)) -> Receita {
        f(&mut self.0.borrow_mut(), x);
        self
    }
    pub fn pronta(&self) -> Comida {
        *self.0.borrow()
    }
}
impl Comida {
    pub fn saturacao(&self) -> f32 {
        self.fome as f32 * self.modificador * 2.0
    }
}
/// `Item.Properties`. No Java, cada método muda e devolve o mesmo objeto.
#[derive(Clone, Debug, Default)]
pub struct Props(Rc<RefCell<DadosDoItem>>);
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DadosDoItem {
    pub id: Option<Id>,
    pub pilha: Option<i32>,
    pub uso: Option<i32>,
    pub raridade: Option<Raridade>,
    pub comida: Option<Comida>,
    pub sem_fogo: bool,
    pub espera: Option<f32>,
    /// `equippable`: onde se veste, e se o clique troca com o que já está lá.
    pub veste: Option<(&'static str, bool)>,
}
impl Props {
    /// `x` é calculado depois do objeto, como no Java.
    pub fn com_valor<T>(self, x: T, f: impl FnOnce(&mut DadosDoItem, T)) -> Props {
        f(&mut self.0.borrow_mut(), x);
        self
    }
    pub fn com(self, f: impl FnOnce(&mut DadosDoItem)) -> Props {
        f(&mut self.0.borrow_mut());
        self
    }
    pub fn dados(&self) -> DadosDoItem {
        self.0.borrow().clone()
    }
}

/// `InteractionResult`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resultado {
    Sucesso,
    SucessoDoServidor,
    Consome,
    Falha,
    Passa,
    MaoVazia,
    /// `super.use(...)`: o jogo segue como se o mod não tivesse trocado o método.
    DoJogo,
}
impl Resultado {
    pub fn usou(&self) -> bool {
        matches!(self, Resultado::Sucesso | Resultado::SucessoDoServidor | Resultado::Consome)
    }
}
/// `UseOnContext`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Uso {
    pub quem: Ente,
    pub outra: bool,
    pub lugar: Lugar,
    /// Para onde aponta o lado clicado.
    pub face: Lugar,
    pub ponto: Ponto,
}

/// `Item`.
pub type Item = Rc<dyn ItemV>;
pub trait ItemV {
    fn base(&self) -> &ItemBase;
    fn usa(self: Rc<Self>, _n: Nivel, _quem: Ente, _outra: bool) -> J<Resultado> {
        Ok(Resultado::DoJogo)
    }
    fn usa_em(self: Rc<Self>, _u: Uso) -> J<Resultado> {
        Ok(Resultado::DoJogo)
    }
    fn usa_em_criatura(self: Rc<Self>, _p: Pilha, _quem: Ente, _alvo: Ente, _outra: bool) -> J<Resultado> {
        Ok(Resultado::DoJogo)
    }
    fn dica(self: Rc<Self>, _p: Pilha, _onde: (), _quais: (), _linhas: Rc<dyn Fn(Componente) -> J<()>>, _modo: ()) -> J<()> {
        Ok(())
    }
}
impl PartialEq for dyn ItemV {
    fn eq(&self, o: &dyn ItemV) -> bool {
        std::ptr::addr_eq(self, o) || matches!((self.base().id(), o.base().id()), (Some(a), Some(b)) if a == b)
    }
}
#[derive(Debug, Default)]
pub struct ItemBase(pub DadosDoItem, RefCell<Option<Id>>);
impl ItemBase {
    pub fn nova(p: Props) -> ItemBase {
        ItemBase(p.dados(), RefCell::new(None))
    }
    pub fn id(&self) -> Option<Id> {
        self.1.borrow().clone()
    }
}
/// `new Item(props)`, ou um item do jogo.
pub struct ItemComum(ItemBase);
impl ItemV for ItemComum {
    fn base(&self) -> &ItemBase {
        &self.0
    }
}
pub fn item_comum(p: Props) -> Item {
    Rc::new(ItemComum(ItemBase::nova(p)))
}
/// O item com esse nome: o do mod, ou um do jogo.
pub fn item_de(id: &Id) -> Item {
    ITENS.with(|v| v.borrow().iter().find(|i| i.base().id().as_ref() == Some(id)).cloned()).unwrap_or_else(|| Rc::new(ItemComum(ItemBase(DadosDoItem::default(), RefCell::new(Some(id.clone()))))))
}
pub fn item_do_jogo(nome: &str) -> Item {
    item_de(&Id("minecraft".into(), nome.into()))
}
/// Os itens que o mod registrou, na ordem.
pub fn itens() -> Vec<Item> {
    ITENS.with(|v| v.borrow().clone())
}
/// `Registry.register(BuiltInRegistries.ITEM, id, item)`.
pub fn registra_item<T: ItemV + ?Sized>(id: &Id, i: Rc<T>, geral: Item) -> J<Rc<T>> {
    let erro = |m: String| Err(Ex::nova("java.lang.IllegalStateException", Some(m)));
    if geral.base().0.id.as_ref().is_some_and(|x| x != id) {
        return erro(format!("o item {}:{} foi criado com outro nome", id.0, id.1));
    }
    if geral.base().1.borrow().is_some() || itens().iter().any(|x| x.base().id().as_ref() == Some(id)) {
        return erro(format!("Adding duplicate key '{}:{}' to registry", id.0, id.1));
    }
    *geral.base().1.borrow_mut() = Some(id.clone());
    ITENS.with(|v| v.borrow_mut().push(geral));
    Ok(i)
}

/// `DeferredRegister<Item>`: os itens nascem depois do construtor do mod.
#[derive(Clone)]
pub struct FilaDeItens(pub String, Rc<RefCell<Vec<Rc<dyn Fn() -> J<()>>>>>, Rc<Cell<bool>>);
impl FilaDeItens {
    pub fn nova(mod_: String) -> FilaDeItens {
        FilaDeItens(mod_, Rc::default(), Rc::default())
    }
    pub fn poe<T: Clone + 'static>(&self, nome: &str, faz: Rc<dyn Fn(Props) -> J<T>>, props: Rc<dyn Fn(Props) -> J<Props>>, geral: fn(T) -> Item) -> J<Depois<T>> {
        let (id, d) = (Id(self.0.clone(), nome.into()), Depois(Rc::new(RefCell::new(None)), Id(self.0.clone(), nome.into())));
        if self.2.get() {
            return Err(Ex::nova("java.lang.IllegalStateException", Some("Cannot register new entries to DeferredRegister after RegisterEvent has been fired.".into())));
        }
        let r = d.clone();
        self.1.borrow_mut().push(Rc::new(move || {
            let t = faz(props(Props::default())?.com(|d| d.id = Some(id.clone())))?;
            let g = geral(t.clone());
            registra_item(&id, g.clone(), g)?;
            *r.0.borrow_mut() = Some(t);
            Ok(())
        }));
        Ok(d)
    }
}
/// `DeferredItem` e `DeferredHolder`.
#[derive(Clone)]
pub struct Depois<T>(Rc<RefCell<Option<T>>>, pub Id);
impl<T: Clone> Depois<T> {
    pub fn pega(&self) -> J<T> {
        self.0.borrow().clone().ok_or_else(|| Ex::nova("java.lang.NullPointerException", Some(format!("Trying to access unbound value: ResourceKey[minecraft:item / {}:{}]", self.1.0, self.1.1))))
    }
    pub fn pronto(&self) -> bool {
        self.0.borrow().is_some()
    }
}
impl<T> PartialEq for Depois<T> {
    fn eq(&self, o: &Self) -> bool {
        self.1 == o.1
    }
}
thread_local!(static FILAS: RefCell<Vec<FilaDeItens>> = const { RefCell::new(vec![]) });
/// Depois do construtor do mod, os itens que esperavam nascem.
pub fn faz_itens() {
    for f in FILAS.with(|v| std::mem::take(&mut *v.borrow_mut())) {
        f.2.set(true);
        for g in std::mem::take(&mut *f.1.borrow_mut()) {
            crate::jogo::roda(g());
        }
    }
}

/// `PlayerLoggedInEvent`, e o evento de entrada do Fabric.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EvEntrou(pub Ente);
/// `BuildCreativeModeTabContentsEvent`: uma aba do inventário criativo, e o que o mod pôs nela.
#[derive(Clone, Debug)]
pub struct EvAba(pub Id, Rc<RefCell<Vec<(Id, i32)>>>);
impl EvAba {
    pub fn poe(&self, p: &Pilha) -> J<()> {
        if p.conta() != 1 {
            return Err(Ex::nova("java.lang.IllegalArgumentException", Some("Stack size must be exactly 1".into())));
        }
        self.1.borrow_mut().extend(p.item().map(|i| (i, 1)));
        Ok(())
    }
}
thread_local!(static ABAS: RefCell<Vec<Rc<dyn Fn(EvAba) -> J<()>>>> = const { RefCell::new(vec![]) });
/// O que o mod põe na aba.
pub fn aba(id: Id) -> Vec<Id> {
    let e = EvAba(id, Rc::default());
    for f in ABAS.with(|v| v.borrow().clone()) {
        crate::jogo::roda(f(e.clone()));
    }
    let v = e.1.borrow().iter().map(|x| x.0.clone()).collect();
    v
}
impl Eventos {
    pub fn em_aba(&self, f: Rc<dyn Fn(EvAba) -> J<()>>) {
        ABAS.with(|v| v.borrow_mut().push(f));
    }
    pub fn em_itens(&self, f: &FilaDeItens) {
        FILAS.with(|v| v.borrow_mut().push(f.clone()));
    }
    pub fn em_entrou(&self, f: Rc<dyn Fn(EvEntrou) -> J<()>>) {
        ENTROU.with(|v| v.borrow_mut().push(f));
    }
}
pub fn entrou(e: Ente) {
    for f in ENTROU.with(|v| v.borrow().clone()) {
        crate::jogo::roda(f(EvEntrou(e)));
    }
}

/// `ItemStack`. Quem pega a pilha da mão e mexe nela mexe na mão, como no Java.
#[derive(Clone)]
pub struct Pilha(Rc<RefCell<DaPilha>>);
struct DaPilha {
    item: Option<Id>,
    n: i32,
    lugar: Option<(Ente, bool)>,
    /// Veio do jogo e só pode ser lida.
    lida: bool,
    /// Estava na mão, e outra tomou o lugar dela.
    solta: bool,
}
impl Pilha {
    fn de(item: Option<Id>, n: i32, lugar: Option<(Ente, bool)>, lida: bool) -> Pilha {
        Pilha(Rc::new(RefCell::new(DaPilha { item, n, lugar, lida, solta: false })))
    }
    pub fn nova(i: &Item, n: i32) -> J<Pilha> {
        let id = i.base().id().ok_or_else(|| Ex::nova("java.lang.NullPointerException", Some("Item not registered".into())))?;
        Ok(Pilha::de(Some(id), n, None, false))
    }
    pub fn vazia_() -> Pilha {
        Pilha::de(None, 0, None, false)
    }
    pub fn na_mao(e: Ente, outra: bool, x: Option<(Id, i32)>) -> Pilha {
        let (i, n) = x.map_or((None, 0), |(i, n)| (Some(i), n));
        Pilha::de(i, n, Some((e, outra)), false)
    }
    /// A pilha de um evento, que o jogo só deixa ler.
    pub fn lida(i: Id, n: i32) -> Pilha {
        Pilha::de(Some(i), n, None, true)
    }
    /// Passa a ser a pilha daquela mão. Mexer na que estava lá não mexe mais na mão.
    fn segura(&self, onde: (Ente, bool)) {
        let antiga = MAOS.with(|m| {
            let mut m = m.borrow_mut();
            let k = m.iter().position(|x| x.0 == onde).map(|k| m.swap_remove(k).1);
            m.push((onde, self.clone()));
            k
        });
        if let Some(p) = antiga.filter(|p| !Rc::ptr_eq(&p.0, &self.0)) {
            let mut d = p.0.borrow_mut();
            (d.lugar, d.solta) = (None, true);
        }
    }
    fn so_nova(&self, porque: &str) -> J<()> {
        let d = self.0.borrow();
        if d.lugar.is_some() || d.lida || d.solta { Err(nao_convertido(porque)) } else { Ok(()) }
    }
    pub fn vazia(&self) -> bool {
        self.item().is_none()
    }
    /// `None` quando não sobrou nenhum: para o Java, a pilha passa a ser de ar.
    pub fn item(&self) -> Option<Id> {
        let d = self.0.borrow();
        d.item.clone().filter(|i| d.n > 0 && !(i.0 == "minecraft" && i.1 == "air"))
    }
    pub fn tipo(&self) -> Item {
        self.item().map_or_else(|| item_do_jogo("air"), |i| item_de(&i))
    }
    pub fn eh(&self, i: &Item) -> bool {
        self.tipo().base().id() == i.base().id()
    }
    pub fn conta(&self) -> i32 {
        if self.vazia() { 0 } else { self.0.borrow().n }
    }
    /// Uma pilha guardada de outro momento pode já não ser a que está na mão.
    fn confere(&self, l: &Rc<dyn Lado>, e: Ente, m: bool) -> J<()> {
        if !l.cliente() && l.na_mao(e, m).map(|x| x.0) != self.item() {
            return Err(nao_convertido("muda uma pilha que saiu da mão"));
        }
        Ok(())
    }
    pub fn poe_conta(&self, n: i32) -> J<()> {
        let lugar = self.0.borrow().lugar;
        if self.0.borrow().lida {
            return Err(nao_convertido("muda uma pilha que o jogo só deixou ler"));
        }
        if let Some((e, m)) = lugar.filter(|_| !self.vazia()) {
            let l = lado()?;
            self.confere(&l, e, m)?;
            l.conta_na_mao(e, m, n)?;
        }
        self.0.borrow_mut().n = n;
        Ok(())
    }
    pub fn soma(&self, n: i32) -> J<()> {
        let a = self.conta();
        self.poe_conta(a.wrapping_add(n))
    }
    /// `consume`: quem está no criativo não gasta.
    pub fn consome(&self, n: i32, e: Option<Ente>) -> J<()> {
        if match e {
            Some(e) => e.sem_gasto()?,
            None => false,
        } {
            return Ok(());
        }
        self.soma(n.wrapping_neg())
    }
    /// `hurtAndBreak` com quem segura e onde.
    pub fn gasta_de<M>(&self, n: i32, e: Ente, _: M) -> J<()> {
        if self.0.borrow().lugar.is_some_and(|x| x.0 != e) {
            return Err(nao_convertido("gasta o item de um em nome de outro"));
        }
        self.gasta(n)
    }
    /// `hurtAndBreak`: só o servidor gasta o item.
    pub fn gasta(&self, n: i32) -> J<()> {
        let l = lado()?;
        if l.cliente() || self.vazia() {
            return Ok(());
        }
        let Some((e, m)) = self.0.borrow().lugar else { return Err(nao_convertido("gasta um item que não está na mão")) };
        self.confere(&l, e, m)?;
        let n = l.gasta(e, m, n)?;
        self.0.borrow_mut().n = n;
        Ok(())
    }
}
