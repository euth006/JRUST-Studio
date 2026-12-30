//! Liga os itens, o jogador e o mundo do mod convertido ao Horizon. Licença MIT.
#![allow(clippy::all)]

use crate::apoio::{J, nao_convertido};
use crate::jogo::{self, Componente, Id};
use crate::mundo::{self, Canal_, EfeitoAtivo, Ente, Estado_, Item as ItemDoMod, Lado, Lugar, Nivel, Pilha, Ponto, Raridade, Resultado, Uso};
use mod_api::{ActiveEffect, BlockKey, BlockUpdateFlags, ClientHost, EntityRef, EquipmentSlot, Hand, Host, HostSide, Identifier, InteractionResult, Item, ItemPart, ItemStack, LevelRef, LivingRef, PlayerRef, Rarity, Registrar, RegistrationContext, ServerHost, SoundPlay, SoundSource, Tag, Text, TooltipEvent, UseItemEvent, UseOnEvent};
use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

/// O jogo de verdade, só enquanto ele chama o mod.
enum Quem {
    Servidor(*mut (dyn ServerHost + 'static)),
    Cliente(*mut (dyn ClientHost + 'static)),
}
struct Aberto {
    quem: Quem,
    /// Uma chamada ao jogo por vez: a de dentro acontece quando ele chama o mod de volta.
    usando: RefCell<()>,
    /// Onde o mundo é lido: o do jogador que fez a ação.
    centro: Option<Ente>,
}
impl Aberto {
    fn le<X>(&self, f: impl FnOnce(&dyn Host) -> X) -> X {
        let _um = self.usando.borrow_mut();
        // SAFETY: só `com` cria um `Aberto`, com um empréstimo que dura mais que ele, e `usando` não deixa haver dois.
        match self.quem {
            Quem::Servidor(h) => f(unsafe { &*h }),
            Quem::Cliente(h) => f(unsafe { &*h }),
        }
    }
    /// Nada, no cliente.
    fn muda<X>(&self, no_cliente: X, f: impl FnOnce(&mut dyn ServerHost) -> X) -> X {
        let _um = self.usando.borrow_mut();
        match self.quem {
            // SAFETY: como em `le`.
            Quem::Servidor(h) => f(unsafe { &mut *h }),
            Quem::Cliente(_) => no_cliente,
        }
    }
}
fn ente(h: &dyn Host, e: Ente) -> Option<EntityRef> {
    match e.uuid {
        Some(u) => h.player(u).map(|p| p.entity()),
        None => h.entity(e.id),
    }
}
fn vivo(h: &dyn Host, e: Ente) -> Option<LivingRef> {
    h.living(ente(h, e)?)
}
fn jogador(h: &dyn Host, e: Ente) -> Option<PlayerRef> {
    h.player(e.uuid?)
}
fn nivel(h: &dyn Host, e: Option<Ente>) -> Option<LevelRef> {
    ente(h, e?)?.level(h)
}
fn mao(outra: bool) -> Hand {
    if outra { Hand::Off } else { Hand::Main }
}
fn nome(id: &Id) -> String {
    format!("{}:{}", id.0, id.1)
}
fn id(n: &str) -> Id {
    let (a, b) = n.split_once(':').unwrap_or(("minecraft", n));
    Id(a.into(), b.into())
}
fn recusou(o_que: &str, e: impl std::fmt::Debug) -> crate::apoio::Ex {
    nao_convertido(&format!("o Horizon recusou {o_que}: {e:?}"))
}
fn pilha(h: &dyn Host, i: &Id, n: i32) -> J<ItemStack> {
    let chave = Identifier::parse_namespaced(&nome(i)).and_then(|x| h.item_key(&x)).ok_or_else(|| nao_convertido(&format!("não existe o item {}", nome(i))))?;
    ItemStack::new(chave, n.max(0) as u32).ok_or_else(|| nao_convertido("uma pilha vazia"))
}
/// O que a criatura veste, da cabeça aos pés.
#[allow(dead_code)]
pub fn veste(h: &dyn ClientHost, e: EntityRef) -> [Pilha; 4] {
    let v = h.living(e);
    [EquipmentSlot::Head, EquipmentSlot::Chest, EquipmentSlot::Legs, EquipmentSlot::Feet].map(|l| match v.and_then(|v| v.equipment(h, l)) {
        Some(p) => Pilha::lida(nome_do_item(h, &p), p.count() as i32),
        None => Pilha::vazia_(),
    })
}
fn nome_do_item(h: &dyn Host, p: &ItemStack) -> Id {
    match p.to_nbt(h).as_ref().and_then(|c| c.get(&"id".into())) {
        Some(Tag::String(n)) => id(&n.to_string_lossy()),
        _ => id("air"),
    }
}
/// O Horizon só vai do nome para o bloco; a volta é uma lista feita uma vez.
fn nome_do_bloco(h: &dyn Host, b: BlockKey) -> Option<Id> {
    thread_local!(static NOMES: RefCell<HashMap<BlockKey, Id>> = RefCell::default());
    NOMES.with(|n| {
        let mut n = n.borrow_mut();
        if !n.contains_key(&b) {
            let todos = h.registry_entries("minecraft:block").unwrap_or_default();
            n.extend(todos.iter().filter_map(|i| Some((h.block_key(&i.to_string())?, id(&i.to_string())))));
        }
        n.get(&b).cloned()
    })
}
fn canal(c: Canal_) -> SoundSource {
    match c {
        Canal_::Master => SoundSource::Master,
        Canal_::Music => SoundSource::Music,
        Canal_::Records => SoundSource::Records,
        Canal_::Weather => SoundSource::Weather,
        Canal_::Blocks => SoundSource::Blocks,
        Canal_::Hostile => SoundSource::Hostile,
        Canal_::Neutral => SoundSource::Neutral,
        Canal_::Players => SoundSource::Players,
        Canal_::Ambient => SoundSource::Ambient,
        Canal_::Voice => SoundSource::Voice,
        Canal_::Ui => SoundSource::Ui,
    }
}
fn texto(t: &Componente) -> Text {
    match t {
        Componente::Letra(t) => Text::literal(t.to_string()),
        Componente::Chave(k, a) => Text::translate(k.to_string(), a.iter().map(texto).collect()),
        Componente::Junto(v) => {
            // no Java o estilo do primeiro vale para os outros, que são filhos dele
            let mut v = v.iter().map(texto);
            let p = v.next().unwrap_or_else(|| Text::literal(""));
            v.fold(p, |a, b| a.append(b))
        }
        Componente::Cor(c, x) => {
            let mut t = texto(x);
            t.style.color = Some(format!("#{:06X}", c & 0xFF_FFFF));
            t
        }
    }
}
fn ponto(p: Option<[f64; 3]>) -> Ponto {
    p.map_or(Ponto::default(), |[x, y, z]| Ponto(x, y, z))
}

impl Lado for Aberto {
    fn cliente(&self) -> bool {
        matches!(self.quem, Quem::Cliente(_))
    }
    fn nome(&self, e: Ente) -> String {
        self.le(|h| ente(h, e).and_then(|x| x.name(h))).unwrap_or_default()
    }
    fn posicao(&self, e: Ente) -> Ponto {
        ponto(self.le(|h| ente(h, e)?.position(h)))
    }
    fn giro(&self, e: Ente) -> (f32, f32) {
        self.le(|h| ente(h, e)?.rotation(h)).map_or((0.0, 0.0), |[a, b]| (a, b))
    }
    fn olhar(&self, e: Ente) -> Ponto {
        ponto(self.le(|h| ente(h, e)?.view_vector(h)))
    }
    fn olhos(&self, e: Ente) -> Ponto {
        ponto(self.le(|h| ente(h, e)?.eye_position(h)))
    }
    fn agachado(&self, e: Ente) -> bool {
        self.le(|h| ente(h, e)?.is_shift_key_down(h)).unwrap_or(false)
    }
    fn correndo(&self, e: Ente) -> bool {
        self.le(|h| ente(h, e)?.is_sprinting(h)).unwrap_or(false)
    }
    fn no_chao(&self, e: Ente) -> bool {
        self.le(|h| ente(h, e)?.on_ground(h)).unwrap_or(false)
    }
    fn na_agua(&self, e: Ente) -> bool {
        self.le(|h| ente(h, e)?.is_in_water(h)).unwrap_or(false)
    }
    fn em_chamas(&self, e: Ente) -> bool {
        self.le(|h| ente(h, e)?.is_on_fire(h)).unwrap_or(false)
    }
    fn vida(&self, e: Ente) -> f32 {
        self.le(|h| vivo(h, e)?.health(h)).unwrap_or(0.0)
    }
    fn vida_maxima(&self, e: Ente) -> f32 {
        self.le(|h| vivo(h, e)?.max_health(h)).unwrap_or(0.0)
    }
    fn criativo(&self, e: Ente) -> bool {
        self.le(|h| jogador(h, e)?.is_creative(h)).unwrap_or(false)
    }
    fn sem_gasto(&self, e: Ente) -> bool {
        self.le(|h| jogador(h, e)?.has_infinite_materials(h)).unwrap_or(false)
    }
    fn fome(&self, e: Ente) -> i32 {
        self.le(|h| jogador(h, e)?.food(h)).map_or(0, |f| f.level)
    }
    fn na_mao(&self, e: Ente, outra: bool) -> Option<(Id, i32)> {
        self.le(|h| vivo(h, e)?.hand_item(h, mao(outra)).map(|p| (nome_do_item(h, &p), p.count() as i32)))
    }
    fn em_espera(&self, e: Ente, i: &Id) -> bool {
        self.le(|h| jogador(h, e)?.has_item_cooldown(h, &nome(i))).unwrap_or(false)
    }
    fn diz(&self, e: Ente, t: &Componente, acima: bool) {
        self.muda((), |h| {
            if let Some(p) = jogador(h, e) {
                let _ = if acima { p.action_bar(h, texto(t)) } else { p.tell(h, texto(t)) };
            }
        })
    }
    fn cura(&self, e: Ente, n: f32) {
        self.muda((), |h| {
            let _ = vivo(h, e).map(|x| x.heal(h, n));
        })
    }
    fn poe_vida(&self, e: Ente, n: f32) {
        self.muda((), |h| {
            let _ = vivo(h, e).map(|x| x.set_health(h, n));
        })
    }
    fn poe_efeito(&self, e: Ente, x: &EfeitoAtivo) -> bool {
        self.muda(false, |h| {
            let (Some(v), Some(k)) = (vivo(h, e), h.effect_key(&x.efeito)) else { return false };
            v.add_effect(h, &ActiveEffect::new(k, x.tiques, x.forca, x.ambiente, x.visivel, x.icone))
        })
    }
    fn tira_efeito(&self, e: Ente, x: &str) -> bool {
        self.muda(false, |h| {
            let (Some(v), Some(k)) = (vivo(h, e), h.effect_key(x)) else { return false };
            v.remove_effect(h, k)
        })
    }
    fn queima(&self, e: Ente, tiques: i32) {
        self.muda((), |h| {
            if let Some(x) = ente(h, e).filter(|x| x.fire_ticks(h).is_none_or(|a| a < tiques)) {
                x.set_remaining_fire_ticks(h, tiques);
            }
        })
    }
    fn apaga(&self, e: Ente) {
        self.muda((), |h| {
            let _ = ente(h, e).map(|x| x.extinguish_fire(h));
        })
    }
    fn leva(&self, e: Ente, p: Ponto) {
        self.muda((), |h| {
            let _ = ente(h, e).map(|x| x.teleport_to(h, [p.0, p.1, p.2], None));
        })
    }
    fn velocidade(&self, e: Ente) -> Ponto {
        ponto(self.le(|h| ente(h, e)?.velocity(h)))
    }
    fn empurra(&self, e: Ente, p: Ponto) {
        self.muda((), |h| {
            let _ = ente(h, e).map(|x| x.push(h, [p.0, p.1, p.2]));
        })
    }
    fn poe_velocidade(&self, e: Ente, p: Ponto) {
        self.muda((), |h| {
            let _ = ente(h, e).map(|x| x.set_velocity(h, [p.0, p.1, p.2]));
        })
    }
    fn alimenta(&self, e: Ente, fome: i32, saturacao: f32) {
        self.muda((), |h| {
            let _ = jogador(h, e).map(|x| x.feed(h, fome, saturacao));
        })
    }
    fn experiencia(&self, e: Ente, n: i32) {
        self.muda((), |h| {
            let _ = jogador(h, e).map(|x| x.give_experience_points(h, n.max(0) as u32));
        })
    }
    fn niveis(&self, e: Ente, n: i32) {
        self.muda((), |h| {
            let _ = jogador(h, e).map(|x| x.give_levels(h, n));
        })
    }
    fn espera(&self, e: Ente, i: &Id, tiques: i32) {
        self.muda((), |h| {
            let _ = jogador(h, e).map(|x| x.set_item_cooldown(h, &nome(i), tiques));
        })
    }
    fn poe_na_mao(&self, e: Ente, outra: bool, i: Option<(&Id, i32)>) -> J<()> {
        self.muda(Ok(()), |h| {
            let p = i.map(|(i, n)| pilha(h, i, n)).transpose()?;
            let v = vivo(h, e).ok_or_else(|| nao_convertido("quem segurava o item sumiu"))?;
            v.set_hand_item(h, mao(outra), p).map(|_| ()).map_err(|e| recusou("o item na mão", e))
        })
    }
    fn conta_na_mao(&self, e: Ente, outra: bool, n: i32) -> J<()> {
        self.muda(Ok(()), |h| {
            let v = vivo(h, e).ok_or_else(|| nao_convertido("quem segurava o item sumiu"))?;
            let Some(mut p) = v.hand_item(h, mao(outra)) else { return Ok(()) };
            let p = if n > 0 {
                p.set_count(n as u32).map_err(|e| recusou("a quantidade", e))?;
                Some(p)
            } else {
                None
            };
            v.set_hand_item(h, mao(outra), p).map(|_| ()).map_err(|e| recusou("o item na mão", e))
        })
    }
    fn gasta(&self, e: Ente, outra: bool, n: i32) -> J<i32> {
        self.muda(Ok(0), |h| {
            let v = vivo(h, e).ok_or_else(|| nao_convertido("quem segurava o item sumiu"))?;
            v.hurt_and_break(h, if outra { EquipmentSlot::OffHand } else { EquipmentSlot::MainHand }, n);
            Ok(v.hand_item(h, mao(outra)).map_or(0, |p| p.count() as i32))
        })
    }
    fn da(&self, e: Ente, i: &Id, n: i32) -> J<()> {
        self.muda(Ok(()), |h| {
            let p = pilha(h, i, n)?;
            jogador(h, e).ok_or_else(|| nao_convertido("o jogador saiu"))?.give_stack(h, p).map_err(|e| recusou("dar o item", e))
        })
    }
    fn som(&self, menos: Option<Ente>, p: Ponto, som: &str, c: Canal_, volume: f32, tom: f32) {
        let p = [p.0, p.1, p.2];
        let _um = self.usando.borrow_mut();
        match self.quem {
            // SAFETY: como em `le`.
            Quem::Servidor(h) => {
                let h = unsafe { &mut *h };
                let Some(n) = nivel(h, self.centro) else { return };
                let menos = menos.and_then(|e| jogador(h, e));
                let sorte = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as i64);
                n.play_seeded_sound(h, som, p, canal(c), volume, tom, menos, sorte);
            }
            // no cliente, só ouve quem o servidor vai pular
            Quem::Cliente(h) => {
                let h = unsafe { &mut *h };
                if menos.is_some_and(|e| e.uuid.is_some() && h.local_player().map(|p| p.uuid()) == e.uuid) {
                    let mut s = SoundPlay::ui(som);
                    (s.source, s.volume, s.pitch, s.position, s.relative) = (canal(c), volume, tom, p, false);
                    s.attenuation = mod_api::SoundAttenuation::Linear;
                    let _ = h.play_local_sound(&s, 0);
                }
            }
        }
    }
    fn bloco(&self, p: Lugar) -> Option<Id> {
        self.le(|h| nivel(h, self.centro)?.block(h, [p.0, p.1, p.2]).and_then(|b| nome_do_bloco(h, b)))
    }
    fn poe_bloco(&self, p: Lugar, b: &Id, avisos: i32) -> J<bool> {
        self.muda(Ok(false), |h| {
            let e = h.block_key(&nome(b)).and_then(|k| h.block_state_default(k)).ok_or_else(|| nao_convertido(&format!("não existe o bloco {}", nome(b))))?;
            let n = nivel(h, self.centro).ok_or_else(|| nao_convertido("o mundo fechou"))?;
            let mut a = BlockUpdateFlags::NONE;
            for (k, f) in [(1, BlockUpdateFlags::NEIGHBORS), (2, BlockUpdateFlags::CLIENTS), (4, BlockUpdateFlags::INVISIBLE), (16, BlockUpdateFlags::KNOWN_SHAPE)] {
                if avisos & k != 0 {
                    a = a | f;
                }
            }
            n.set_block(h, [p.0, p.1, p.2], e, a).map_err(|e| recusou("o bloco", e))
        })
    }
    fn quebra(&self, p: Lugar, solta: bool) -> J<bool> {
        self.muda(Ok(false), |h| {
            let n = nivel(h, self.centro).ok_or_else(|| nao_convertido("o mundo fechou"))?;
            n.destroy_block(h, [p.0, p.1, p.2], solta, None, false).map(|x| x.is_some()).map_err(|e| recusou("quebrar o bloco", e))
        })
    }
    fn chove(&self) -> bool {
        self.le(|h| nivel(h, self.centro)?.is_raining(h)).unwrap_or(false)
    }
    fn hora(&self) -> i64 {
        self.le(|h| nivel(h, self.centro)?.game_time(h)).unwrap_or(0)
    }
}

/// Roda `f` com o jogo à mão. Um erro do mod vai para o registro do jogo; ele não derruba o jogo.
fn com<X>(quem: Quem, centro: Option<Ente>, f: impl FnOnce() -> J<X>) -> Option<X> {
    let servidor = matches!(quem, Quem::Servidor(_));
    let r = catch_unwind(AssertUnwindSafe(|| {
        // o servidor roda noutra linha de execução, com a cópia dele do mod
        crate::horizon::liga();
        mundo::faz_itens();
        mundo::com_lado(Rc::new(Aberto { quem, usando: RefCell::new(()), centro }), f)
    }));
    let r = r.unwrap_or_else(|_| Err(crate::apoio::Ex::nova("java.lang.Error", Some("erro interno do código convertido, veja o registro do jogo".into()))));
    let r = r.map_err(|e| jogo::roda(Err(e))).ok();
    // na janela, quem avisa é o próximo tique
    if servidor {
        jogo::erros().iter().for_each(crate::horizon::anota);
    }
    r
}
fn servidor(h: &mut dyn ServerHost) -> Quem {
    // SAFETY: muda só o tempo de vida; `com` termina antes de o empréstimo acabar.
    Quem::Servidor(unsafe { std::mem::transmute::<*mut (dyn ServerHost + '_), *mut (dyn ServerHost + 'static)>(h) })
}
fn cliente(h: &mut dyn ClientHost) -> Quem {
    // SAFETY: como em `servidor`.
    Quem::Cliente(unsafe { std::mem::transmute::<*mut (dyn ClientHost + '_), *mut (dyn ClientHost + 'static)>(h) })
}
fn lado(h: HostSide<'_>) -> Quem {
    match h {
        HostSide::Server(h) => servidor(h),
        HostSide::Client(h) => cliente(h),
    }
}

fn volta(r: Resultado) -> Option<InteractionResult> {
    Some(match r {
        Resultado::Sucesso => InteractionResult::Success,
        Resultado::SucessoDoServidor => InteractionResult::SuccessServer,
        Resultado::Consome => InteractionResult::Consume,
        Resultado::Falha => InteractionResult::Fail,
        Resultado::Passa => InteractionResult::Pass,
        Resultado::MaoVazia => InteractionResult::TryWithEmptyHand,
        Resultado::DoJogo => return None,
    })
}
/// Um item do mod, pelo nome: cada linha de execução tem o objeto dela.
struct Parte(Id);
impl Parte {
    fn item(&self) -> ItemDoMod {
        mundo::item_de(&self.0)
    }
    fn lida(&self, p: &ItemStack) -> Pilha {
        Pilha::lida(self.0.clone(), p.count() as i32)
    }
}
#[mod_api::horizon_part]
impl ItemPart for Parte {
    fn use_item(&self, host: HostSide, e: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let q = Ente { id: e.player_entity_id as u32, uuid: Some(e.player) };
        // com erro, o clique acaba aqui, como se o jogo não tivesse o que fazer
        com(lado(host), Some(q), || self.item().usa(Nivel, q, e.hand == Hand::Off)).map_or(Some(InteractionResult::Fail), volta)
    }
    fn use_on(&self, host: HostSide, e: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let q = Ente { id: e.player_entity_id as u32, uuid: Some(e.player) };
        let (p, f, c) = (e.pos, e.face, e.hit.point);
        let u = Uso { quem: q, outra: e.hand == Hand::Off, lugar: Lugar(p[0], p[1], p[2]), face: Lugar(f[0], f[1], f[2]), ponto: Ponto(c[0], c[1], c[2]) };
        com(lado(host), Some(q), || self.item().usa_em(u)).map_or(Some(InteractionResult::Fail), volta)
    }
    fn item_interact_mob(&self, host: HostSide, e: &mut mod_api::ItemInteractMobEvent<'_>) -> Option<InteractionResult> {
        let h = lado(host);
        let p = match h {
            // SAFETY: o empréstimo de `host` ainda vale.
            Quem::Servidor(h) => unsafe { &*h }.players().acting_player(),
            Quem::Cliente(h) => unsafe { &*h }.local_player(),
        }?;
        let outra = e.hand == Hand::Off;
        let q = Ente { id: p.entity().id(), uuid: Some(p.uuid()) };
        let alvo = Ente { id: e.entity as u32, uuid: None };
        com(h, Some(q), || self.item().usa_em_criatura(q.na_mao(outra)?, q, alvo, outra)).map_or(Some(InteractionResult::Fail), volta)
    }
    fn tooltip(&self, host: &dyn ClientHost, e: &mut TooltipEvent<'_>) {
        let linhas: Rc<RefCell<Vec<Componente>>> = Rc::default();
        let l = linhas.clone();
        let _ = host;
        crate::horizon::liga();
        mundo::faz_itens();
        jogo::roda(self.item().dica(self.lida(e.stack), (), (), Rc::new(move |t| Ok(l.borrow_mut().push(t))), ()));
        e.lines.extend(linhas.borrow().iter().map(|t| (texto(t), 0xFFFFFF)));
    }
}

pub fn registra(r: &mut dyn Registrar) {
    mundo::faz_itens();
    for i in mundo::itens() {
        let Some(id) = i.base().id() else { continue };
        let k = r.item_key(&nome(&id));
        r.item_part(k, Parte(id));
    }
}
/// Os itens que o código registrou, e os que só têm desenho e nome.
pub fn declara(v: &mut Vec<Item>, c: &RegistrationContext) {
    crate::horizon::prepara(c);
    let _ = catch_unwind(AssertUnwindSafe(|| {
        crate::horizon::liga();
        mundo::faz_itens();
    }));
    let meus = mundo::itens();
    for i in &meus {
        let (Some(id), d) = (i.base().id(), &i.base().0) else { continue };
        let mut x = Item::new(nome(&id), "minecraft:stick");
        x.max_stack_size = d.pilha.map(|n| n.clamp(1, 99) as u8);
        x.rarity = d.raridade.map(|r| match r {
            Raridade::Common => Rarity::Common,
            Raridade::Uncommon => Rarity::Uncommon,
            Raridade::Rare => Rarity::Rare,
            Raridade::Epic => Rarity::Epic,
        });
        let mut poe = |n: &str, t: Tag| x.components.push((format!("minecraft:{n}"), Some(t)));
        if let Some(n) = d.uso {
            poe("max_damage", Tag::Int(n));
            poe("damage", Tag::Int(0));
        }
        if let Some(c) = d.comida {
            poe("food", grupo(vec![("nutrition", Tag::Int(c.fome)), ("saturation", Tag::Float(c.saturacao().to_bits())), ("can_always_eat", Tag::Byte(c.sempre as i8))]));
            poe("consumable", grupo(vec![]));
        }
        if d.sem_fogo {
            poe("damage_resistant", grupo(vec![("types", Tag::String("#minecraft:is_fire".into()))]));
        }
        if let Some((onde, troca)) = d.veste {
            poe("equippable", grupo(vec![("slot", Tag::String(onde.into())), ("swappable", Tag::Byte(troca as i8))]));
        }
        if let Some(s) = d.espera {
            poe("use_cooldown", grupo(vec![("seconds", Tag::Float(s.to_bits()))]));
        }
        v.push(x);
    }
    let tem: Vec<String> = meus.iter().filter_map(|i| i.base().id()).map(|i| nome(&i)).collect();
    v.extend(crate::SIMPLES.iter().filter(|n| !tem.iter().any(|x| x == *n)).map(|n| Item::new(*n, "minecraft:stick")));
}
fn grupo(v: Vec<(&str, Tag)>) -> Tag {
    let mut c = mod_api::Compound::default();
    for (k, t) in v {
        c.insert(k.into(), t);
    }
    Tag::Compound(c)
}
pub fn entrou(h: &mut dyn ServerHost, uuid: u128) {
    let q = Ente { id: h.player(uuid).map_or(0, |p| p.entity().id()), uuid: Some(uuid) };
    com(servidor(h), Some(q), || Ok(mundo::entrou(q)));
}
pub fn aba(h: &mut dyn ClientHost, tab: &str, v: &mut Vec<ItemStack>) {
    let novos = com(cliente(h), None, || Ok(mundo::aba(id(tab)))).unwrap_or_default();
    for i in novos {
        match pilha(h, &i, 1) {
            Ok(p) => v.push(p),
            Err(e) => jogo::roda(Err(e)),
        }
    }
}
