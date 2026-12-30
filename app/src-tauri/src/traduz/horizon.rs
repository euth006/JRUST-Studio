//! Liga o mod convertido pelo JRUST Studio ao Horizon: leva os eventos do jogo para `jogo.rs` e
//! desenha no jogo o que as telas do mod anotaram lá. Licença MIT.
#![allow(clippy::all)]

use crate::apoio::Texto;
use crate::jogo::{self, Id, Motor, Traco};
use mod_api::{ClientHost, CursorShape, DrawContext, Flow, Identifier, InstanceDirectory, KeyRegistration, LoadedMods, ModToast, Narration, Registrar, RegistrationContext, ScreenView, SoundPlay, Text};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Quantos tiques esperar o jogo aceitar uma tela, como quando outra ainda está fechando.
const ESPERA: u32 = 20;
/// O jogo não disse a pasta dele ao carregar, e o jogador ainda não foi avisado.
static SEM_PASTA: AtomicBool = AtomicBool::new(false);
thread_local! {
    static TENTOU: Cell<u32> = const { Cell::new(0) };
    static AVISADOS: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

/// O jogo de verdade, enquanto ele chama o mod.
struct Aberto(*const (dyn ClientHost + 'static));
impl Aberto {
    fn host(&self) -> &dyn ClientHost {
        // SAFETY: só `com` cria um `Aberto`, e ele deixa de ser usado antes de o empréstimo acabar.
        unsafe { &*self.0 }
    }
}
impl Motor for Aberto {
    fn largura(&self, t: &str) -> i32 {
        self.host().text_width(&Text::literal(t)).unwrap_or(0)
    }
    fn quebra(&self, t: &str, l: i32) -> Vec<String> {
        let h = self.host();
        h.text_split(&Text::literal(t), l.max(1)).map_or_else(|_| vec![t.into()], |v| v.iter().map(|x| h.text_string(x).unwrap_or_default()).collect())
    }
    fn traduz(&self, chave: &str, args: &[String]) -> String {
        self.host().text_string(&Text::translate(chave, args.iter().map(Text::literal).collect())).unwrap_or_else(|_| chave.into())
    }
    fn no_mundo(&self) -> bool {
        self.host().playing()
    }
    fn coberto(&self) -> bool {
        self.host().reload_overlay_visible()
    }
    fn pasta(&self) -> String {
        self.host().instance_dir().to_string_lossy().into()
    }
    fn versao_do_mod(&self, id: &str) -> Option<String> {
        self.host().mods().get(id).map(|m| m.version().into())
    }
    fn fecha(&self) -> bool {
        self.host().request_client_quit()
    }
    fn copia(&self, t: &str) {
        self.host().set_clipboard_text(t);
    }
    fn cola(&self) -> String {
        self.host().clipboard_text().unwrap_or_default()
    }
}

/// O nome de uma textura do mod no Horizon, que só aceita texturas com o nome do próprio mod.
fn textura(id: &Id) -> String {
    format!("{}:jrust/{}/{}", crate::ID, id.0, id.1)
}
/// Manda para a placa de vídeo as imagens que o mod registrou.
fn texturas(host: &mut dyn ClientHost) {
    for (id, l, a, pontos) in jogo::texturas() {
        let nome = textura(&id);
        let Some(n) = Identifier::parse_namespaced(&nome) else {
            eprintln!("[{}] nome de textura que o Horizon não aceita: {nome}", crate::ID);
            continue;
        };
        // registrar de novo troca a imagem, como no Minecraft
        let _ = host.free_dynamic_texture(&n);
        if let Err(e) = host.create_dynamic_texture(&n, l as u32, a as u32, &pontos) {
            eprintln!("[{}] o Horizon recusou a textura {nome}: {e:?}", crate::ID);
        }
    }
}

/// Roda `f` com o jogo à mão. Um erro grave do mod vira aviso; ele não derruba o jogo.
fn com<X>(host: &dyn ClientHost, se_falhar: X, f: impl FnOnce() -> X) -> X {
    // SAFETY: muda só o tempo de vida; `com_motor` tira o motor antes de voltar, também num pânico.
    let p: *const (dyn ClientHost + 'static) = unsafe { std::mem::transmute::<*const (dyn ClientHost + '_), _>(host as *const _) };
    catch_unwind(AssertUnwindSafe(|| {
        jogo::com_motor(Rc::new(Aberto(p)), || {
            jogo::liga(crate::comeca);
            f()
        })
    }))
    .unwrap_or_else(|_| {
        jogo::roda(Err(crate::apoio::Ex::nova("java.lang.Error", Some("erro interno do código convertido, veja o registro do jogo".into()))));
        se_falhar
    })
}

/// O pouco que se sabe do jogo enquanto ele ainda carrega os mods.
struct Carregando {
    pasta: Option<String>,
    mods: LoadedMods,
}
impl Motor for Carregando {
    fn largura(&self, t: &str) -> i32 {
        jogo::SemJogo.largura(t)
    }
    fn quebra(&self, t: &str, l: i32) -> Vec<String> {
        jogo::SemJogo.quebra(t, l)
    }
    fn traduz(&self, chave: &str, args: &[String]) -> String {
        jogo::SemJogo.traduz(chave, args)
    }
    fn no_mundo(&self) -> bool {
        false
    }
    fn coberto(&self) -> bool {
        true
    }
    fn pasta(&self) -> String {
        self.pasta.clone().unwrap_or_else(|| jogo::SemJogo.pasta())
    }
    fn versao_do_mod(&self, id: &str) -> Option<String> {
        self.mods.get(id).map(|m| m.version().into())
    }
}
/// O que o Horizon disse ao carregar, para todas as linhas de execução.
static CARREGA: OnceLock<(Option<String>, LoadedMods)> = OnceLock::new();
/// Guarda a pasta do jogo e a lista de mods. Vem antes de o mod começar.
pub fn prepara(c: &RegistrationContext) {
    CARREGA.get_or_init(|| {
        let pasta = match c.instance_dir() {
            Ok(InstanceDirectory::Unix(b)) => String::from_utf8(b.clone()).ok(),
            Ok(InstanceDirectory::Windows(b)) => String::from_utf16(b).ok(),
            _ => None,
        };
        if pasta.is_none() {
            eprintln!("[{}] o Horizon não informou a pasta do jogo ({:?}). Ao carregar, o mod usou {}", crate::ID, c.instance_dir(), jogo::SemJogo.pasta());
            SEM_PASTA.store(true, Ordering::Relaxed);
        }
        (pasta, c.mods().clone())
    });
}
/// Começa o mod nesta linha de execução, se ele ainda não começou nela.
pub fn liga() -> Vec<Rc<jogo::Atalho>> {
    let Some((pasta, mods)) = CARREGA.get().cloned() else { return jogo::liga(crate::comeca) };
    jogo::com_motor(Rc::new(Carregando { pasta, mods }), || jogo::liga(crate::comeca))
}
/// As teclas do mod entram em Opções, Controles.
pub fn registra(r: &mut dyn Registrar, c: &RegistrationContext) {
    prepara(c);
    for a in catch_unwind(AssertUnwindSafe(liga)).unwrap_or_default() {
        r.register_key_mapping(KeyRegistration::new(&a.nome, &a.tecla).label(&a.nome).category(&format!("key.category.{}.{}", a.categoria.0, a.categoria.1)));
    }
}

/// O motivo inteiro fica no registro do jogo, uma vez só.
pub fn anota(e: &crate::apoio::Ex) {
    if AVISADOS.with(|a| a.borrow_mut().insert(e.texto())) {
        eprintln!("[{}] {}", crate::ID, e.texto());
    }
}
fn na_nossa(host: &dyn ClientHost) -> bool {
    host.mod_screen() == Some(crate::ID)
}
/// A tela aberta no jogo é a que `jogo` tem, e não uma que ainda vai abrir.
fn nossa_vez(host: &dyn ClientHost, s: &ScreenView<'_>) -> bool {
    let Some(t) = jogo::Gui.tela() else { return false };
    match t.nativa() {
        Some(id) => id == s.id,
        None => s.id == "mod" && na_nossa(host),
    }
}
/// O jogador ou o jogo trocou de tela por conta própria.
fn acompanha(host: &dyn ClientHost) {
    if !jogo::troca_pedida() && !na_nossa(host) {
        jogo::tela_do_jogo(host.current_screen().as_ref().map(|s| s.id.as_str()));
    }
}

/// O tamanho da janela, para quem pergunta antes do primeiro desenho.
fn mede(host: &dyn ClientHost) {
    if let (Some([l, a]), Some(e @ 1..)) = (host.window_size(), host.gui_scale()) {
        if l > 0 && a > 0 {
            jogo::janela(l.div_ceil(e) as i32, a.div_ceil(e) as i32);
        }
    }
}

pub fn tique(host: &mut dyn ClientHost) {
    if jogo::sem_tamanho() {
        com(host, (), || mede(host));
    }
    let atalhos = com(host, vec![], || jogo::liga(crate::comeca));
    for a in atalhos {
        while host.consume_click(crate::ID, &a.nome) {
            a.clica();
        }
    }
    com(host, (), || {
        acompanha(host);
        jogo::tique();
    });
    texturas(host);
    for (t, m) in jogo::avisos() {
        let _ = host.add_toast(ModToast::new(Text::literal(t)).description(Text::literal(m)));
    }
    // com o narrador desligado, o jogo recusa e nada é dito
    for t in jogo::falas() {
        let _ = host.narrate(&Text::literal(t), Narration::Now);
    }
    if jogo::troca_pedida() && !troca(host) {
        eprintln!("[{}] o jogo não deixou a tela do mod abrir depois de {ESPERA} tentativas; está aberta: {:?}", crate::ID, host.current_screen().map(|s| s.id));
        avisa(host, "O jogo não deixou a tela do mod abrir. Tente de novo", "The game didn't let the mod's screen open. Try again");
    }
    if SEM_PASTA.swap(false, Ordering::Relaxed) {
        avisa(host, "O jogo não informou a pasta dele. O mod pode ter lido outra", "The game didn't report its folder. The mod may have read another one");
    }
    let clicou = jogo::cliques() > 0;
    if clicou {
        let _ = host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
    }
    let (falta, erros): (Vec<_>, Vec<_>) = jogo::erros().into_iter().partition(|e| e.eh(crate::apoio::NAO_CONVERTIDO));
    for e in falta.iter().chain(&erros) {
        anota(e);
    }
    // quem clicou precisa de resposta todas as vezes; o resto, um aviso por sessão
    if !falta.is_empty() && (clicou || AVISADOS.with(|a| a.borrow_mut().insert("falta".into()))) {
        match clicou {
            true => avisa(host, "Esta parte ainda não foi convertida para Rust", "This part isn't converted to Rust yet"),
            false => avisa(host, "Convertido em parte. Veja o relatório no JRUST Studio", "Partly converted. See the report in JRUST Studio"),
        }
    }
    if !erros.is_empty() && (clicou || AVISADOS.with(|a| a.borrow_mut().insert("erro".into()))) {
        avisa(host, "O mod teve um erro. Veja o registro do jogo", "The mod hit an error. See the game log");
    }
}
/// Abre no jogo a tela que o mod pediu. `false` quando desiste.
fn troca(host: &mut dyn ClientHost) -> bool {
    let quer = jogo::Gui.tela();
    let feito = match quer.as_ref().map(|t| t.nativa()) {
        Some(None) if na_nossa(host) => true,
        Some(None) => {
            if host.playing() && host.current_screen().is_some() {
                host.close_screen();
            }
            host.mod_screen_open(crate::ID)
        }
        x => {
            host.mod_screen_close(crate::ID);
            if x == Some(Some("paused")) && host.playing() {
                host.open_pause_screen();
            }
            // `setScreen(null)` também fecha uma tela do jogo, como a pausa
            if x.is_none() && host.playing() && host.current_screen().is_some() {
                host.close_screen();
            }
            true
        }
    };
    let n = TENTOU.with(|t| t.replace(if feito { 0 } else { t.get() + 1 }));
    if feito || n >= ESPERA {
        TENTOU.with(|t| t.set(0));
        jogo::troca_feita();
    }
    feito || n < ESPERA
}
fn avisa(host: &dyn ClientHost, pt: &str, en: &str) {
    let lingua = host.text_string(&Text::translate("language.code", vec![])).unwrap_or_default();
    let _ = host.add_toast(ModToast::new(Text::literal(crate::NOME)).description(Text::literal(if lingua.starts_with("pt") { pt } else { en })));
}

/// Uma tela abriu ou mudou de tamanho.
pub fn tela_abriu(host: &dyn ClientHost, s: &ScreenView<'_>) {
    com(host, (), || {
        acompanha(host);
        mede(host);
        if nossa_vez(host, s) {
            jogo::tela_pronta();
        }
    });
}
pub fn desenha(host: &dyn ClientHost, d: &mut dyn DrawContext, s: &ScreenView<'_>) {
    let [l, a] = d.size();
    let mouse = s.mouse.map(|x| x.floor() as i32);
    let tracos = com(host, vec![], || {
        jogo::janela(l as i32, a as i32);
        match jogo::Gui.tela().filter(|_| nossa_vez(host, s)) {
            Some(t) => jogo::desenha(&t, mouse[0], mouse[1], s.partial_tick),
            None => vec![],
        }
    });
    pinta(d, tracos, s.mouse);
}
/// O que os mixins do mod desenham por cima do HUD.
pub fn hud(host: &dyn ClientHost, d: &mut dyn DrawContext) {
    let [l, a] = d.size();
    let tracos = com(host, vec![], || {
        jogo::liga(crate::comeca);
        jogo::janela(l as i32, a as i32);
        jogo::desenha_hud(1.0)
    });
    pinta(d, tracos, [0.0; 2]);
}
fn pinta(d: &mut dyn DrawContext, tracos: Vec<Traco>, mouse: [f32; 2]) {
    let r = |c: [i32; 4]| [c[0] as f32, c[1] as f32, (c[2] - c[0]) as f32, (c[3] - c[1]) as f32];
    // cada corte aceito, para fechar todos mesmo se o mod parar no meio
    let mut cortes = vec![];
    for t in tracos {
        match t {
            Traco::Caixa(c, cor) => d.fill(r(c), cor as u32),
            Traco::Texto(t, [x, y], cor, sombra) => d.text(&t, [x as f32, y as f32], cor as u32, sombra),
            Traco::Corta(c) => cortes.push(d.push_clip(r(c)).is_ok()),
            Traco::Solta => {
                if cortes.pop() == Some(true) {
                    let _ = d.pop_clip();
                }
            }
            Traco::Borra => d.blur_behind(),
            Traco::Panorama => {}
            Traco::Mao => d.request_cursor(CursorShape::PointingHand),
            Traco::Escreve => d.request_cursor(CursorShape::Ibeam),
            Traco::CaixaF([x0, y0, x1, y1], cor) => d.fill([x0, y0, x1 - x0, y1 - y0], cor as u32),
            Traco::TextoF(t, em, tam, cor, sombra) => d.text_scaled(&t, em, cor as u32, sombra, tam),
            Traco::Imagem(id, [x0, y0, x1, y1], [u0, v0, u1, v1]) => {
                d.sprite_quad(&textura(&id), [[x0, y0], [x1, y0], [x1, y1], [x0, y1]], [[u0, v0], [u1, v0], [u1, v1], [u0, v1]], None);
            }
            Traco::Dica(t) => {
                let _ = d.gui_tooltip(&[Text::literal(t)], mouse);
            }
        }
    }
    for _ in cortes.into_iter().filter(|c| *c) {
        let _ = d.pop_clip();
    }
}

fn fluxo(usou: bool) -> Flow {
    if usou { Flow::Cancel } else { Flow::Continue }
}
pub fn clica(host: &dyn ClientHost, s: &ScreenView<'_>, botao: i32, modos: u32) -> Flow {
    fluxo(com(host, false, || nossa_vez(host, s) && jogo::clica(s.mouse[0] as f64, s.mouse[1] as f64, botao, modos as i32)))
}
pub fn rola(host: &dyn ClientHost, s: &ScreenView<'_>, [x, y]: [f64; 2]) -> Flow {
    fluxo(com(host, false, || nossa_vez(host, s) && jogo::rola(s.mouse[0] as f64, s.mouse[1] as f64, x, y)))
}
pub fn tecla(host: &dyn ClientHost, s: &ScreenView<'_>, nome: &str, modos: u32) -> Flow {
    fluxo(com(host, false, || nossa_vez(host, s) && jogo::tecla(nome, modos as i32)))
}
pub fn arrasta(host: &dyn ClientHost, s: &ScreenView<'_>, [dx, dy]: [f32; 2], botao: i32, modos: u32) -> Flow {
    fluxo(com(host, false, || nossa_vez(host, s) && jogo::arrasta(s.mouse[0] as f64, s.mouse[1] as f64, dx as f64, dy as f64, botao, modos as i32)))
}
pub fn solta(host: &dyn ClientHost, s: &ScreenView<'_>, botao: i32) -> Flow {
    fluxo(com(host, false, || nossa_vez(host, s) && jogo::solta(botao)))
}
pub fn digita(host: &dyn ClientHost, s: &ScreenView<'_>, c: char) -> Flow {
    fluxo(com(host, false, || nossa_vez(host, s) && jogo::digita(c)))
}
