//! Itens, jogador e mundo do Minecraft: o que cada chamada do Java vira em `mundo.rs`.
use super::*;

const SONS: &str = include_str!("../sons.txt");
/// `SoundEvents.NOME`: o nome sai do som, com ou sem a primeira parte dele. Os que fogem disso estão escritos.
fn som(n: &str) -> Option<&'static str> {
    let igual = |x: &str| x.len() == n.len() && x.bytes().zip(n.bytes()).all(|(a, b)| if a == b'.' || a == b'/' { b == b'_' } else { a.to_ascii_uppercase() == b });
    let certos = || SONS.lines().filter(|l| !l.contains('='));
    SONS.lines().find_map(|l| l.split_once('=').filter(|x| x.0 == n).map(|x| x.1)).or_else(|| certos().find(|l| igual(l))).or_else(|| certos().find(|l| l.split_once('.').is_some_and(|x| igual(x.1))))
}
/// Nome em `mundo.rs` de um tipo do Minecraft ou de quem carrega o mod.
pub fn do_mundo(f: &str) -> Option<&'static str> {
    Some(match f.strip_prefix("net.minecraft.").or(f.strip_prefix("net.neoforged.neoforge."))? {
        "world.item.Item" | "world.level.ItemLike" => "Item",
        "world.item.Item.Properties" => "Props",
        "world.item.ItemStack" => "Pilha",
        "world.item.ItemCooldowns" => "Esperas",
        "world.item.Rarity" => "Raridade",
        "world.item.Item.TooltipContext" | "world.item.component.TooltipDisplay" | "world.item.TooltipFlag" => "ParteDaDica",
        "world.food.FoodProperties" => "Comida",
        "world.food.FoodProperties.Builder" => "Receita",
        "world.item.context.UseOnContext" => "Uso",
        "world.InteractionResult" | "world.InteractionResult.Success" => "Resultado",
        "world.entity.Entity" | "world.entity.LivingEntity" | "world.entity.player.Player" | "server.level.ServerPlayer" => "Ente",
        "world.level.Level" | "server.level.ServerLevel" => "Nivel",
        "world.level.block.Block" => "Bloco",
        "world.level.block.state.BlockState" => "Estado_",
        "core.BlockPos" => "Lugar",
        "world.phys.Vec3" => "Ponto",
        "sounds.SoundEvent" => "Som",
        "sounds.SoundSource" => "Canal_",
        "world.effect.MobEffectInstance" => "EfeitoAtivo",
        "registries.DeferredRegister.Items" => "FilaDeItens",
        "event.entity.player.PlayerEvent.PlayerLoggedInEvent" => "EvEntrou",
        "event.BuildCreativeModeTabContentsEvent" => "EvAba",
        _ => return None,
    })
}
/// Como escrever em Rust os tipos que não têm um só deles.
pub fn em_rust(n: &str) -> Option<&'static str> {
    Some(match n {
        "Som" | "Efeito" => "String",
        "Bloco" | "ChaveDoItem" | "ChaveDaAba" => "Id",
        "ParteDaDica" => "()",
        "LinhasDaDica" => "Rc<dyn Fn(Componente) -> J<()>>",
        "Mao" => "bool",
        "Fome" | "Conexao" => "Ente",
        _ => return None,
    })
}
pub const DO_MUNDO: &[&str] = &["Item", "Props", "Pilha", "Esperas", "Raridade", "ParteDaDica", "Comida", "Receita", "Uso", "Resultado", "Ente", "Nivel", "Bloco", "Estado_", "Lugar", "Ponto", "Som", "Canal_", "EfeitoAtivo", "Efeito", "FilaDeItens", "Depois", "EvEntrou", "EvAba", "ChaveDoItem", "ChaveDaAba", "Fome", "Conexao"];
/// Métodos de `Item` que o mod pode trocar e que ainda não são chamados.
pub const ITEM_SEM_CHAMADA: &[&str] = &["getName", "isFoil", "finishUsingItem", "releaseUsing", "onUseTick", "getUseDuration", "getUseAnimation", "inventoryTick", "hurtEnemy", "postHurtEnemy", "mineBlock", "isBarVisible", "getBarWidth", "getBarColor", "onCraftedBy", "onCraftedPostProcess", "getDestroySpeed", "isCorrectToolForDrops", "canDestroyBlock", "getDefaultInstance", "onDestroyed", "overrideStackedOnOther", "overrideOtherStackedOnMe", "getTooltipImage", "getAttackDamageBonus", "useOnRelease", "canFitInsideContainerItems"];

/// `EquipmentSlot` e o nome de cada lugar nos arquivos do jogo.
const LUGARES: &[(&str, &str)] = &[("HEAD", "head"), ("CHEST", "chest"), ("LEGS", "legs"), ("FEET", "feet"), ("OFFHAND", "offhand"), ("MAINHAND", "mainhand")];
const fn l(n: &'static str) -> Ty {
    L(n, vec![])
}
fn depois(t: &Ty) -> Ty {
    L("Depois", vec![t.clone()])
}
const MAO: &str = "net.minecraft.world.InteractionHand";

impl Projeto {
    pub fn tipo_do_mundo(&self, de: usize, t: &TipoJ, f: &str) -> Option<R<Ty>> {
        let n = match f {
            "net.neoforged.neoforge.registries.DeferredItem" if t.args.len() == 1 => return Some(self.tipo(de, &t.args[0]).map(|x| depois(&x))),
            "net.neoforged.neoforge.registries.DeferredHolder" if t.args.len() == 2 && self.fqn_lib(de, &t.args[0].nome) == "net.minecraft.world.item.Item" => return Some(self.tipo(de, &t.args[1]).map(|x| depois(&x))),
            "net.neoforged.neoforge.registries.DeferredRegister" if t.args.len() == 1 && self.fqn_lib(de, &t.args[0].nome) == "net.minecraft.world.item.Item" => "FilaDeItens",
            "net.minecraft.resources.ResourceKey" if t.args.len() == 1 => match self.fqn_lib(de, &t.args[0].nome).as_str() {
                "net.minecraft.world.item.Item" => "ChaveDoItem",
                "net.minecraft.world.item.CreativeModeTab" => "ChaveDaAba",
                _ => return None,
            },
            "net.minecraft.core.Holder" if t.args.len() == 1 => match self.fqn_lib(de, &t.args[0].nome).as_str() {
                "net.minecraft.world.effect.MobEffect" => "Efeito",
                "net.minecraft.sounds.SoundEvent" => "Som",
                _ => return None,
            },
            _ => do_mundo(f)?,
        };
        self.usa_mundo();
        Some(Ok(l(n)))
    }
    pub fn usa_mundo(&self) {
        self.jogo.set(true);
        self.mundo.set(true);
    }
    /// A classe Java que faz a mão, quando `t` é ela.
    pub fn eh_mao(&self, t: &Ty) -> bool {
        matches!(t, Cls(i) if self.cs[*i].fqn == MAO)
    }
    /// O tipo de um parâmetro que o jogo passa, como `TROCAS` o escreve.
    pub fn como_troca(&self, t: Ty) -> Ty {
        match &t {
            Cls(_) if self.eh_mao(&t) => l("Mao"),
            Func(p, r, "accept") if p[..] == [l("Componente")] && **r == Nada => l("LinhasDaDica"),
            _ => t,
        }
    }
    /// O argumento `c`, que chega do jogo com o tipo `t` de `TROCAS`.
    pub fn da_troca(&self, c: String, t: &Ty) -> String {
        if *t != l("Mao") {
            return c;
        }
        let Some(m) = self.cs.iter().find(|x| x.fqn == MAO) else { return c };
        let m = format!("crate::{}::{}", m.modulo, m.rust);
        format!("if {c} {{ {m}::OFF_HAND }} else {{ {m}::MAIN_HAND }}")
    }
    /// O servidor e a janela rodam cada um a sua cópia do mod, e no Java os dois dividem os campos.
    pub fn valores_divididos(&self, i: usize) -> Option<String> {
        let muda = |c: &Classe, estatico: bool| c.campos.iter().filter(|f| !f.fim && f.estatico == estatico).map(|f| f.nome.clone()).collect::<Vec<_>>();
        let mut v = muda(&self.cs[i].c, false);
        v.extend(self.cs.iter().filter(|x| !x.modelo).flat_map(|x| muda(&x.c, true)));
        (!v.is_empty()).then(|| format!("no jogo, o servidor e a janela guardam cada um o seu valor de {}", v.join(", ")))
    }
}

impl Gera<'_> {
    fn fqn(&self, e: &E) -> Option<String> {
        self.nome_tipo(e).map(|t| self.p.fqn_lib(self.i, &t))
    }
    /// Se `e` é o registro de itens do jogo, em `Registry.register` ou `ResourceKey.create`.
    fn registro_de_itens(&self, e: &E) -> bool {
        matches!(e, E::Campo(a, n) if n == "ITEM" && self.fqn(a).is_some_and(|f| matches!(f.as_str(), "net.minecraft.core.registries.BuiltInRegistries" | "net.minecraft.core.registries.Registries")))
    }
    pub fn constante_do_mundo(&mut self, t: &str, n: &str) -> Option<V> {
        let f = self.p.fqn_lib(self.i, t);
        let baixo = n.to_lowercase();
        let nome = |certos: &[&str]| certos.contains(&n).then(|| n[..1].to_string() + &baixo[1..]);
        if f == "net.minecraft.world.entity.EntityTypes" {
            let i = self.p.cs.iter().position(|c| c.fqn == "net.minecraft.world.entity.EntityType")?;
            return self.do_mod(i, None, "de", &[E::Txt(format!("minecraft:{baixo}"))]).ok();
        }
        let r = match f.strip_prefix("net.minecraft.")? {
            "world.InteractionResult" => v(
                format!("Resultado::{}", match n {
                    "SUCCESS" => "Sucesso",
                    "SUCCESS_SERVER" => "SucessoDoServidor",
                    "CONSUME" => "Consome",
                    "FAIL" => "Falha",
                    "PASS" => "Passa",
                    "TRY_WITH_EMPTY_HAND" => "MaoVazia",
                    _ => return None,
                }),
                l("Resultado"),
            ),
            "sounds.SoundEvents" => v(format!("{:?}.to_string()", format!("minecraft:{}", som(n)?)), l("Som")),
            "sounds.SoundSource" => v(format!("Canal_::{}", nome(&["MASTER", "MUSIC", "RECORDS", "WEATHER", "BLOCKS", "HOSTILE", "NEUTRAL", "PLAYERS", "AMBIENT", "VOICE", "UI"])?), l("Canal_")),
            "world.effect.MobEffects" => v(format!("{:?}.to_string()", format!("minecraft:{baixo}")), l("Efeito")),
            "world.item.Rarity" => v(format!("Raridade::{}", nome(&["COMMON", "UNCOMMON", "RARE", "EPIC"])?), l("Raridade")),
            "world.item.Items" => v(format!("item_do_jogo({baixo:?})"), l("Item")),
            "world.item.ItemStack" if n == "EMPTY" => v("Pilha::vazia_()", l("Pilha")),
            "world.level.block.Blocks" => v(format!("Id(\"minecraft\".into(), {baixo:?}.into())"), l("Bloco")),
            "world.item.CreativeModeTabs" => v(format!("Id(\"minecraft\".into(), {baixo:?}.into())"), l("ChaveDaAba")),
            "core.BlockPos" if n == "ZERO" => v("Lugar(0, 0, 0)", l("Lugar")),
            "world.phys.Vec3" if n == "ZERO" => v("Ponto(0.0, 0.0, 0.0)", l("Ponto")),
            _ => return None,
        };
        self.p.usa_mundo();
        Some(r)
    }
    /// Se a mão é a secundária.
    fn mao(&mut self, e: &E) -> R<String> {
        let i = self.p.cs.iter().position(|x| x.fqn == MAO).ok_or("não achei InteractionHand")?;
        let x = self.como(e, &Cls(i))?;
        self.usa.insert(i);
        Ok(format!("({x} == {}::OFF_HAND)", self.p.cs[i].rust))
    }
    /// O argumento que o Java só usa para avisar a janela, e que aqui não é preciso calcular.
    fn encaixe(&self, e: &E) -> R<()> {
        match e {
            E::Campo(a, _) if self.fqn(a).as_deref() == Some("net.minecraft.world.entity.EquipmentSlot") => Ok(()),
            E::Chama(Some(a), n, v) if (n == "asEquipmentSlot" || n == "getEquipmentSlotForItem") && pura(a) && v.iter().all(pura) => Ok(()),
            _ => Err("gasta um item num lugar que o tradutor não entende".into()),
        }
    }
    fn itemlike(&mut self, e: &E) -> R<String> {
        let x = self.expr(e, None)?;
        let x = self.cheio(x);
        self.item_de_v(x)
    }
    fn item_de_v(&mut self, x: V) -> R<String> {
        match x.t.clone() {
            L("Depois", a) => {
                let p = self.falha(format!("{}.pega()", x.c));
                self.conv(v(p, a[0].clone()), &l("Item"), None)
            }
            _ => self.conv(x, &l("Item"), None),
        }
    }
    fn pilha(&mut self, e: &E) -> R<String> {
        let x = self.expr(e, None)?;
        let x = self.cheio(x);
        if x.t == l("Pilha") {
            return Ok(self.dono(x));
        }
        let i = self.item_de_v(x)?;
        Ok(self.falha(format!("Pilha::nova(&{i}, 1)")))
    }
    fn numeros(&mut self, es: &[E], t: Ty) -> R<String> {
        Ok(es.iter().map(|e| self.como(e, &t)).collect::<R<Vec<_>>>()?.join(", "))
    }
    fn ponto(&mut self, e: &E) -> R<String> {
        let x = self.expr(e, None)?;
        let x = self.cheio(x);
        Ok(if x.t == l("Lugar") { format!("{}.meio()", x.c) } else { self.conv(x, &l("Ponto"), None)? })
    }
    /// O tipo do item que uma função como `Varinha::new` ou `p -> new Varinha(p)` cria.
    fn cria(&self, e: &E, esp: Option<&Ty>) -> Ty {
        let t = match e {
            E::Ref(a, n) if n == "new" => self.nome_tipo(a),
            E::Lambda(_, c) => match &**c {
                S::Expr(E::Novo(t, ..)) | S::Volta(Some(E::Novo(t, ..))) => Some(t.nome.clone()),
                _ => None,
            },
            _ => None,
        };
        match (esp.map(Ty::sem_opt), t) {
            (Some(L("Depois", a)), _) => a[0].clone(),
            (_, Some(t)) => self.p.tipo(self.i, &TipoJ { nome: t, args: vec![], dims: 0 }).unwrap_or(l("Item")),
            _ => l("Item"),
        }
    }
    fn geral(&mut self, t: &Ty) -> R<String> {
        Ok(format!("|x: {}| {}", self.p.rs(t), self.conv(v("x", t.clone()), &l("Item"), None)?))
    }
    fn registra_em(&mut self, c: &str, n: &str, args: Args, esp: Option<&Ty>) -> R<V> {
        let props = |g: &mut Self, r: &[E]| -> R<String> {
            Ok(match r {
                [] => "Rc::new(|p: Props| -> J<Props> { Ok(p) })".into(),
                [E::Lambda(p, _)] if p.len() == 1 => g.como(&r[0], &Func(vec![l("Props")], Box::new(l("Props")), "apply"))?,
                [f @ (E::Lambda(..) | E::Ref(..))] => {
                    let f = g.como(f, &Func(vec![], Box::new(l("Props")), "get"))?;
                    format!("{{ let f = {f}; Rc::new(move |_: Props| f()) }}")
                }
                // antes, a NeoForge recebia as propriedades prontas
                [p] => {
                    let p = g.como(p, &l("Props"))?;
                    format!("{{ let p = {p}; Rc::new(move |_: Props| -> J<Props> {{ Ok(p.clone()) }}) }}")
                }
                _ => return Err(format!("usa DeferredRegister.{n} com esses argumentos")),
            })
        };
        let (nome, t, faz, props) = match (n, args) {
            ("registerSimpleItem", [a, r @ ..]) => (a, l("Item"), "Rc::new(|p: Props| -> J<Item> { Ok(item_comum(p)) })".to_string(), props(self, r)?),
            ("registerItem", [a, f, r @ ..]) => {
                let t = self.cria(f, esp);
                (a, t.clone(), self.como(f, &Func(vec![l("Props")], Box::new(t), "apply"))?, props(self, r)?)
            }
            ("register", [a, f]) => {
                let t = self.cria(f, esp);
                let f = if matches!(f, E::Lambda(p, _) if p.len() == 1) {
                    let f = self.como(f, &Func(vec![l("Id")], Box::new(t.clone()), "apply"))?;
                    format!("{{ let f = {f}; Rc::new(move |p: Props| f(p.dados().id.unwrap())) }}")
                } else {
                    let f = self.como(f, &Func(vec![], Box::new(t.clone()), "get"))?;
                    format!("{{ let f = {f}; Rc::new(move |_: Props| f()) }}")
                };
                (a, t, f, props(self, &[])?)
            }
            _ => return Err(format!("usa DeferredRegister.{n}")),
        };
        let (nome, g) = (self.txt(nome)?, self.geral(&t)?);
        Ok(v(self.falha(format!("{c}.poe({nome}, {faz}, {props}, {g})")), depois(&t)))
    }
    /// `Classe.metodo(...)`.
    pub fn fixa_do_mundo(&mut self, f: &str, n: &str, args: Args) -> Option<R<V>> {
        let r = match (f.strip_prefix("net.minecraft.").or(f.strip_prefix("net.neoforged.neoforge."))?, n, args) {
            ("registries.DeferredRegister", "createItems", [a]) => self.txt(a).map(|a| v(format!("FilaDeItens::nova({a}.to_string())"), l("FilaDeItens"))),
            ("registries.DeferredRegister", "create", [r, a]) if self.registro_de_itens(r) => self.txt(a).map(|a| v(format!("FilaDeItens::nova({a}.to_string())"), l("FilaDeItens"))),
            ("resources.ResourceKey", "create", [r, a]) if self.registro_de_itens(r) => self.como(a, &l("Id")).map(|a| v(a, l("ChaveDoItem"))),
            ("core.Registry", "register", [r, k, i]) if self.registro_de_itens(r) => (|| {
                let k = self.expr(k, None)?;
                let k = self.cheio(k);
                let k = match k.t {
                    L("Id" | "ChaveDoItem", _) => self.dono(k),
                    _ => return Err("registra um item com um nome que o tradutor não entende".into()),
                };
                let i = self.expr(i, None)?;
                let i = self.cheio(i);
                let t = i.t.clone();
                let i = self.dono(i);
                let g = self.conv(V { lugar: true, ..v("item", t.clone()) }, &l("Item"), None)?;
                Ok(v(self.falha(format!("{{ let (id, item) = ({k}, {i}); registra_item(&id, item.clone(), {g}) }}")), t))
            })(),
            ("world.item.Items", "registerItem", [k, f, r @ ..]) if r.len() < 2 => (|| {
                let t = self.cria(f, None);
                let k = self.como(k, &l("ChaveDoItem"))?;
                let f = self.como(f, &Func(vec![l("Props")], Box::new(t.clone()), "apply"))?;
                let p = match r {
                    [p] => self.como(p, &l("Props"))?,
                    _ => "Props::default()".into(),
                };
                let g = self.conv(V { lugar: true, ..v("item", t.clone()) }, &l("Item"), None)?;
                Ok(v(self.falha(format!("(|| {{ let (id, f, p) = ({k}, {f}, {p}); let item = f(p.com(|d| d.id = Some(id.clone())))?; registra_item(&id, item.clone(), {g}) }})()")), l("Item")))
                    .and_then(|x| Ok(v(self.conv(v(x.c, t), &l("Item"), None)?, l("Item"))))
            })(),
            ("core.BlockPos", "containing", [a, b, c]) => self.numeros(&[a.clone(), b.clone(), c.clone()], F64).map(|x| v(format!("Lugar::em(Ponto({x}))"), l("Lugar"))),
            ("core.BlockPos", "containing", [a]) => self.como(a, &l("Ponto")).map(|x| v(format!("Lugar::em({x})"), l("Lugar"))),
            ("world.phys.Vec3", "atCenterOf", [a]) => self.como(a, &l("Lugar")).map(|x| v(format!("{x}.meio()"), l("Ponto"))),
            ("core.registries.BuiltInRegistries", ..) => return None,
            _ => return None,
        };
        self.p.usa_mundo();
        Some(r)
    }
    /// `ServerPlayConnectionEvents.JOIN.register(...)` e `CreativeModeTabEvents.modifyOutputEvent(...).register(...)`.
    pub fn evento_do_mundo(&mut self, alvo: Option<&E>, n: &str, a: &E) -> Option<R<V>> {
        if n != "register" {
            return None;
        }
        let a = match a {
            E::Cast(_, x) if matches!(**x, E::Lambda(..) | E::Ref(..)) => x,
            _ => a,
        };
        let r = match alvo? {
            E::Campo(t, e) if e == "JOIN" && self.fqn(t)? == "net.fabricmc.fabric.api.networking.v1.ServerPlayConnectionEvents" => {
                self.como(a, &Func(vec![l("Conexao"), l("ParteDaDica"), l("ParteDaDica")], Box::new(Nada), "onPlayReady")).map(|f| format!("{{ let f = {f}; Eventos.em_entrou(Rc::new(move |e| f(e.0, (), ()))) }}"))
            }
            E::Chama(Some(t), e, k) if k.len() == 1 && matches!((self.fqn(t)?.as_str(), e.as_str()), ("net.fabricmc.fabric.api.creativetab.v1.CreativeModeTabEvents", "modifyOutputEvent") | ("net.fabricmc.fabric.api.itemgroup.v1.ItemGroupEvents", "modifyEntriesEvent")) => (|| {
                let k = self.como(&k[0], &l("ChaveDaAba"))?;
                let f = self.como(a, &Func(vec![l("EvAba")], Box::new(Nada), "modifyOutput"))?;
                Ok(format!("{{ let (k, f) = ({k}, {f}); Eventos.em_aba(Rc::new(move |e| if e.0 == k {{ f(e) }} else {{ Ok(()) }})) }}"))
            })(),
            _ => return None,
        };
        self.p.usa_mundo();
        Some(r.map(|c| v(c, Nada)))
    }
    /// `new Classe(...)`.
    pub fn novo_do_mundo(&mut self, f: &str, args: Args) -> Option<R<V>> {
        let r = match (f.strip_prefix("net.minecraft.")?, args) {
            ("world.item.Item", [p]) => self.como(p, &l("Props")).map(|p| v(format!("item_comum({p})"), l("Item"))),
            ("world.item.Item.Properties", []) => Ok(v("Props::default()", l("Props"))),
            ("world.food.FoodProperties.Builder", []) => Ok(v("Receita::default()", l("Receita"))),
            ("world.item.ItemStack", [i, r @ ..]) if r.len() < 2 => (|| {
                let i = self.itemlike(i)?;
                let n = if let [n] = r { self.como(n, &I32)? } else { "1".into() };
                Ok(v(self.falha(format!("Pilha::nova(&{i}, {n})")), l("Pilha")))
            })(),
            ("world.effect.MobEffectInstance", [e, r @ ..]) if r.len() < 6 && r.len() != 3 => (|| {
                let e = self.como(e, &l("Efeito"))?;
                let mut x = ["0", "0", "false", "true", ""].map(String::from);
                for (k, a) in r.iter().enumerate() {
                    x[k] = self.como(a, if k < 2 { &I32 } else { &Bool })?;
                }
                // sem dizer, o ícone aparece quando as partículas aparecem
                let icone = if x[4].is_empty() { "None".into() } else { format!("Some({})", x[4]) };
                Ok(v(format!("{{ let (efeito, tiques, forca, ambiente, visivel, icone) = ({e}, {}, {}, {}, {}, {icone}); EfeitoAtivo {{ efeito, tiques, forca: forca.clamp(0, 255), ambiente, visivel, icone: icone.unwrap_or(visivel) }} }}", x[0], x[1], x[2], x[3]), l("EfeitoAtivo")))
            })(),
            ("core.BlockPos", a) if a.len() == 3 => self.numeros(a, I32).map(|x| v(format!("Lugar({x})"), l("Lugar"))),
            ("world.phys.Vec3", a) if a.len() == 3 => self.numeros(a, F64).map(|x| v(format!("Ponto({x})"), l("Ponto"))),
            _ => return None,
        };
        self.p.usa_mundo();
        Some(r)
    }
    /// `x instanceof ServerPlayer` e os outros tipos que aqui são um só.
    pub fn eh_do_mundo(&mut self, x: V, f: &str, n: &Option<String>) -> R<V> {
        let t = x.t.sem_opt().clone();
        let c = match (&t, f.strip_prefix("net.minecraft.").unwrap_or(f)) {
            (L("Ente", _), "server.level.ServerPlayer") => self.falha("x.jogador_do_servidor()".into()),
            (L("Ente", _), "world.entity.player.Player") => "x.jogador()".into(),
            // o jogo só entrega ao mod quem tem vida
            (L("Ente", _), "world.entity.LivingEntity") => "true".into(),
            (L("Nivel", _), "server.level.ServerLevel") => format!("!{}", self.falha("x.cliente()".into())),
            _ => return Err(format!("instanceof {f}")),
        };
        let x = self.conv(x, &t.clone().com_opt(), None)?;
        self.achou(format!("match {x} {{ Some(x) if {c} => Some(x), _ => None }}"), t, n)
    }
    /// O que o item herdou de `Item`.
    pub fn super_do_item(&mut self, x: &V, n: &str, args: Args) -> R<V> {
        // o jogo só faz o dele com o que passou ao método
        let meus = self.chave.split_once('#').and_then(|(i, m)| Some(&self.p.cs[i.parse::<usize>().ok()?].c.metodos[m.parse::<usize>().ok()?]));
        let iguais = meus.is_some_and(|m| {
            let d = format!("{:?}", m.corpo);
            m.nome == n && m.params.len() == args.len() && m.params.iter().zip(args).all(|(p, a)| *a == E::Nome(p.1.clone()) && !muda(&d, &p.1))
        });
        if ["use", "useOn", "interactLivingEntity", "appendHoverText"].contains(&n) && !iguais {
            return Err(format!("chama super.{n} com outros valores"));
        }
        Ok(match (n, args) {
            ("use", [_, _, _]) | ("useOn", [_]) | ("interactLivingEntity", [_, _, _, _]) => {
                if !std::mem::take(&mut self.volta_super) {
                    return Err(format!("usa o resultado de super.{n}, que só o jogo sabe"));
                }
                v("Resultado::DoJogo", l("Resultado"))
            }
            // `Item` não escreve nada na dica
            ("appendHoverText", [_, _, _, _, _]) => v("()", Nada),
            ("getDefaultInstance", []) => v(self.falha(format!("Pilha::nova(&({}.clone() as Item), 1)", x.c)), l("Pilha")),
            _ => return Err(format!("usa Item.{n}, do Minecraft")),
        })
    }
    pub fn metodo_do_mundo(&mut self, x: &V, n: &str, args: Args, esp: Option<&Ty>) -> R<V> {
        let c = x.c.clone();
        let nao = || Err(format!("usa {n} de {}, do Minecraft", if let L(t, _) = &x.t { t } else { "" }));
        let L(t, a) = &x.t else { return nao() };
        // o que lê ou muda o jogo pode falhar, quando o jogo não está chamando o mod
        macro_rules! j {
            ($t:expr, $($f:tt)*) => {{ let c = format!($($f)*); v(self.falha(c), $t) }};
        }
        Ok(match (*t, n, args) {
            ("FilaDeItens", "register", [e]) if matches!(self.tipo_java(e), Some(t) if self.p.fqn_lib(self.i, &t.nome) == "net.neoforged.bus.api.IEventBus") || matches!(e, E::Chama(_, m, _) if m == "getModEventBus" || m == "getEventBus") => v(format!("Eventos.em_itens(&{c})"), Nada),
            ("FilaDeItens", ..) => return self.registra_em(&c, n, args, esp),
            ("Depois", "get" | "value", []) => j!(a[0].clone(), "{c}.pega()"),
            ("Depois", "asItem", []) => v(self.item_de_v(x.clone())?, l("Item")),
            ("Depois", "getId", []) => v(format!("{c}.1.clone()"), l("Id")),
            ("Depois", "isBound", []) => v(format!("{c}.pronto()"), Bool),
            ("Depois", "toStack", r) if r.len() < 2 => {
                let i = self.item_de_v(x.clone())?;
                let n = if let [n] = r { self.como(n, &I32)? } else { "1".into() };
                j!(l("Pilha"), "Pilha::nova(&{i}, {n})")
            }

            ("Props", "stacksTo", [a]) => v(format!("{c}.clone().com_valor({}, |d, n| d.pilha = Some(n))", self.como(a, &I32)?), l("Props")),
            ("Props", "durability", [a]) => v(format!("{c}.clone().com_valor({}, |d, n| (d.uso, d.pilha) = (Some(n), Some(1)))", self.como(a, &I32)?), l("Props")),
            ("Props", "rarity", [a]) => v(format!("{c}.clone().com_valor({}, |d, r| d.raridade = Some(r))", self.como(a, &l("Raridade"))?), l("Props")),
            ("Props", "food", [a]) => v(format!("{c}.clone().com_valor({}, |d, r| d.comida = Some(r))", self.como(a, &l("Comida"))?), l("Props")),
            ("Props", "fireResistant", []) => v(format!("{c}.clone().com(|d| d.sem_fogo = true)"), l("Props")),
            ("Props", "useCooldown", [a]) => v(format!("{c}.clone().com_valor({}, |d, n| d.espera = Some(n))", self.como(a, &F32)?), l("Props")),
            ("Props", "equippable" | "equippableUnswappable", [E::Campo(_, onde)]) if LUGARES.iter().any(|l| l.0 == onde) => {
                let onde = LUGARES.iter().find(|l| l.0 == onde).unwrap().1;
                v(format!("{c}.clone().com(|d| d.veste = Some(({onde:?}, {})))", n == "equippable"), l("Props"))
            }
            ("Props", "setId", [a]) => v(format!("{c}.clone().com_valor({}, |d, k| d.id = Some(k))", self.como(a, &l("ChaveDoItem"))?), l("Props")),
            ("Receita", "nutrition", [a]) => v(format!("{c}.clone().com({}, |d, n| d.fome = n)", self.como(a, &I32)?), l("Receita")),
            ("Receita", "saturationModifier", [a]) => v(format!("{c}.clone().com({}, |d, n| d.modificador = n)", self.como(a, &F32)?), l("Receita")),
            ("Receita", "alwaysEdible", []) => v(format!("{c}.clone().com((), |d, _| d.sempre = true)"), l("Receita")),
            ("Receita", "build", []) => v(format!("{c}.pronta()"), l("Comida")),

            ("Resultado", "consumesAction", []) => v(format!("{c}.usou()"), Bool),
            ("Uso", "getPlayer", []) => v(format!("Some({c}.quem)"), l("Ente").com_opt()),
            ("Uso", "getLevel", []) | ("Ente", "level", []) => v(if c.chars().all(|x| x.is_alphanumeric() || "_.#".contains(x)) { "Nivel".into() } else { format!("{{ let _ = {c}; Nivel }}") }, l("Nivel")),
            ("Uso", "getClickedPos", []) => v(format!("{c}.lugar"), l("Lugar")),
            ("Uso", "getClickLocation", []) => v(format!("{c}.ponto"), l("Ponto")),
            ("Uso", "getItemInHand", []) => j!(l("Pilha"), "{c}.quem.na_mao({c}.outra)"),
            ("Uso", "getHand", []) => {
                let i = self.p.cs.iter().position(|x| x.fqn == MAO).ok_or("não achei InteractionHand")?;
                self.usa.insert(i);
                v(self.p.da_troca(format!("{c}.outra"), &l("Mao")), Cls(i))
            }
            ("Uso", "isSecondaryUseActive", []) => j!(Bool, "{c}.quem.agachado()"),

            ("Pilha", "isEmpty", []) => v(format!("{c}.vazia()"), Bool),
            ("Pilha", "getCount" | "count", []) => v(format!("{c}.conta()"), I32),
            ("Pilha", "getItem", []) => v(format!("{c}.tipo()"), l("Item")),
            ("Pilha", "is", [a]) => v(format!("{c}.eh(&{})", self.itemlike(a)?), Bool),
            ("Pilha", "setCount", [a]) => j!(Nada, "{c}.poe_conta({})", self.como(a, &I32)?),
            ("Pilha", "grow", [a]) => j!(Nada, "{c}.soma({})", self.como(a, &I32)?),
            ("Pilha", "shrink", [a]) => j!(Nada, "{c}.soma(0_i32.wrapping_sub({}))", self.como(a, &I32)?),
            ("Pilha", "consume", [a, e]) => j!(Nada, "{c}.consome({}, {})", self.como(a, &I32)?, self.como(e, &l("Ente").com_opt())?),
            ("Pilha", "hurtAndBreak", [a, e, m]) => {
                let (a, e) = (self.como(a, &I32)?, self.como(e, &l("Ente"))?);
                let onde = match self.expr(m, None) {
                    Ok(x) if self.p.eh_mao(&x.t) => {
                        let x = self.cheio(x);
                        self.dono(x)
                    }
                    _ => {
                        self.encaixe(m)?;
                        "()".into()
                    }
                };
                j!(Nada, "{c}.gasta_de({a}, {e}, {onde})")
            }

            ("Esperas", "addCooldown", [p, a]) => j!(Nada, "{c}.poe(&{}, {})", self.pilha(p)?, self.como(a, &I32)?),
            ("Esperas", "isOnCooldown", [p]) => j!(Bool, "{c}.tem(&{})", self.pilha(p)?),

            ("EvEntrou", "getEntity", []) => v(format!("{c}.0"), l("Ente")),
            ("EvAba", "getTabKey", []) => v(format!("{c}.0.clone()"), l("ChaveDaAba")),
            ("EvAba", "accept", [a]) => j!(Nada, "{c}.poe(&{})", self.pilha(a)?),

            ("Conexao", "getPlayer", []) => v(c, l("Ente")),
            ("Fome", ..) => return self.fome(x, n, args),
            ("Ente", "getCooldowns", []) => v(format!("Esperas({c})"), l("Esperas")),
            ("Ente", "getName" | "getDisplayName", []) => j!(l("Componente"), "{c}.nome()"),
            ("Ente", "getStringUUID", []) => j!(Str, "{c}.uuid_texto()"),
            ("Ente", "getId", []) => v(format!("({c}.id as i32)"), I32),
            ("Ente", "position", []) => j!(l("Ponto"), "{c}.posicao()"),
            ("Ente", "getEyePosition", []) => j!(l("Ponto"), "{c}.olhos()"),
            ("Ente", "getLookAngle", []) => j!(l("Ponto"), "{c}.olhar()"),
            ("Ente", "getDeltaMovement", []) => j!(l("Ponto"), "{c}.velocidade()"),
            ("Ente", "blockPosition", []) => j!(l("Lugar"), "{c}.lugar()"),
            ("Ente", "getX" | "getY" | "getZ", []) => v(format!("{}.{}", self.falha(format!("{c}.posicao()")), n.as_bytes()[3] - b'X'), F64),
            ("Ente", "getYRot" | "getXRot", []) => v(format!("{}.{}", self.falha(format!("{c}.giro()")), (n == "getXRot") as u8), F32),
            ("Ente", "isShiftKeyDown" | "isCrouching" | "isSecondaryUseActive", []) => j!(Bool, "{c}.agachado()"),
            ("Ente", "isSprinting", []) => j!(Bool, "{c}.correndo()"),
            ("Ente", "onGround", []) => j!(Bool, "{c}.no_chao()"),
            ("Ente", "isInWater", []) => j!(Bool, "{c}.na_agua()"),
            ("Ente", "isOnFire", []) => j!(Bool, "{c}.em_chamas()"),
            ("Ente", "getHealth", []) => j!(F32, "{c}.vida()"),
            ("Ente", "getMaxHealth", []) => j!(F32, "{c}.vida_maxima()"),
            ("Ente", "isCreative", []) => j!(Bool, "{c}.criativo()"),
            ("Ente", "hasInfiniteMaterials", []) => j!(Bool, "{c}.sem_gasto()"),
            ("Ente", "getItemInHand", [m]) => j!(l("Pilha"), "{c}.na_mao({})", self.mao(m)?),
            ("Ente", "getMainHandItem" | "getOffhandItem", []) => j!(l("Pilha"), "{c}.na_mao({})", n == "getOffhandItem"),
            ("Ente", "sendSystemMessage" | "sendOverlayMessage", [m]) => j!(Nada, "{c}.diz(&{}, {})", self.como(m, &l("Componente"))?, n == "sendOverlayMessage"),
            ("Ente", "heal", [a]) => j!(Nada, "{c}.cura({})", self.como(a, &F32)?),
            ("Ente", "setHealth", [a]) => j!(Nada, "{c}.poe_vida({})", self.como(a, &F32)?),
            ("Ente", "addEffect", [a]) => j!(Bool, "{c}.poe_efeito(&{})", self.como(a, &l("EfeitoAtivo"))?),
            ("Ente", "removeEffect", [a]) => j!(Bool, "{c}.tira_efeito(&{})", self.como(a, &l("Efeito"))?),
            ("Ente", "igniteForSeconds", [a]) => j!(Nada, "{c}.queima((({}) as f32 * 20.0_f32).floor() as i32)", self.como(a, &F32)?),
            ("Ente", "igniteForTicks", [a]) => j!(Nada, "{c}.queima({})", self.como(a, &I32)?),
            ("Ente", "clearFire", []) => j!(Nada, "{c}.apaga()"),
            ("Ente", "teleportTo", a) if a.len() == 3 => j!(Nada, "{c}.leva({})", self.numeros(a, F64)?),
            ("Ente", "push", a) if a.len() == 3 => j!(Nada, "{c}.empurra({})", self.numeros(a, F64)?),
            ("Ente", "setDeltaMovement", [a]) => j!(Nada, "{c}.poe_velocidade({})", self.como(a, &l("Ponto"))?),
            ("Ente", "setDeltaMovement", a) if a.len() == 3 => j!(Nada, "{c}.poe_velocidade(Ponto({}))", self.numeros(a, F64)?),
            ("Ente", "getFoodData", []) => v(c, l("Fome")),
            ("Ente", "giveExperiencePoints", [e]) if matches!(e, E::Un(o, n) if o == "-" && matches!(**n, E::Int(n) if n > 0)) || matches!(e, E::Int(n) if *n < 0) => return Err("tira pontos de experiência".into()),
            ("Ente", "giveExperiencePoints", [a]) => j!(Nada, "{c}.experiencia({})", self.como(a, &I32)?),
            ("Ente", "giveExperienceLevels", [a]) => j!(Nada, "{c}.niveis({})", self.como(a, &I32)?),
            ("Ente", "setItemInHand", [m, p]) => {
                let m = self.mao(m)?;
                j!(Nada, "{c}.poe_na_mao({m}, &{})", self.como(p, &l("Pilha"))?)
            }
            ("Ente", "addItem", [p]) => j!(Bool, "{c}.recebe(&{})", self.como(p, &l("Pilha"))?),
            ("Ente", "playSound", [s, a, b]) => {
                let s = self.como(s, &l("Som"))?;
                j!(Nada, "{c}.toca(&{s}, {}, {})", self.como(a, &F32)?, self.como(b, &F32)?)
            }

            ("Nivel", "isClientSide", []) => j!(Bool, "{c}.cliente()"),
            ("Nivel", "playSound", [q, r @ .., s, k, a, b]) if r.len() == 1 || r.len() == 3 => {
                let q = self.como(q, &l("Ente").com_opt())?;
                let p = if let [p] = r { self.ponto(p)? } else { format!("Ponto({})", self.numeros(r, F64)?) };
                let (s, k) = (self.como(s, &l("Som"))?, self.como(k, &l("Canal_"))?);
                j!(Nada, "{c}.toca({q}, {p}, &{s}, {k}, {}, {})", self.como(a, &F32)?, self.como(b, &F32)?)
            }
            ("Nivel", "getBlockState", [p]) => j!(l("Estado_"), "{c}.estado({})", self.como(p, &l("Lugar"))?),
            ("Nivel", "isEmptyBlock", [p]) => {
                let c = format!("{c}.estado({})", self.como(p, &l("Lugar"))?);
                v(format!("{}.vazio()", self.falha(c)), Bool)
            }
            ("Nivel", "setBlockAndUpdate" | "setBlock", [_, E::Chama(Some(_), n, a), ..]) if n == "getBlockState" && a.len() == 1 => return Err("copia um bloco com o estado dele".into()),
            ("Nivel", "setBlockAndUpdate", [p, e]) => j!(Bool, "{c}.poe({}, &{}, 3)", self.como(p, &l("Lugar"))?, self.como(e, &l("Estado_"))?),
            ("Nivel", "setBlock", [p, e, a]) => j!(Bool, "{c}.poe({}, &{}, {})", self.como(p, &l("Lugar"))?, self.como(e, &l("Estado_"))?, self.como(a, &I32)?),
            ("Nivel", "destroyBlock", [p, a]) => j!(Bool, "{c}.quebra({}, {})", self.como(p, &l("Lugar"))?, self.como(a, &Bool)?),
            ("Nivel", "isRaining", []) => j!(Bool, "{c}.chove()"),
            ("Nivel", "getGameTime", []) => j!(I64, "{c}.hora()"),
            ("Bloco", "defaultBlockState", []) => v(format!("Estado_({}, true)", self.dono(x.clone())), l("Estado_")),
            ("Estado_", "is", [b]) => v(format!("({c}.0 == {})", self.como(b, &l("Bloco"))?), Bool),
            ("Estado_", "getBlock", []) => v(format!("{c}.0.clone()"), l("Bloco")),
            ("Estado_", "isAir", []) => v(format!("{c}.vazio()"), Bool),

            ("Lugar", "getX" | "getY" | "getZ", []) => v(format!("{c}.{}", n.as_bytes()[3] - b'X'), I32),
            ("Lugar", "offset", a) if a.len() == 3 => v(format!("{c}.soma({})", self.numeros(a, I32)?), l("Lugar")),
            ("Lugar", "immutable", []) => v(c, l("Lugar")),
            ("Lugar", "getCenter", []) => v(format!("{c}.meio()"), l("Ponto")),
            ("Lugar", "above" | "below" | "north" | "south" | "west" | "east", r) if r.len() < 2 => {
                let (i, s) = match n { "above" => (1, 1), "below" => (1, -1), "north" => (2, -1), "south" => (2, 1), "west" => (0, -1), _ => (0, 1) };
                let k = if let [k] = r { self.como(k, &I32)? } else { "1_i32".into() };
                let k = if s < 0 { format!("0_i32.wrapping_sub({k})") } else { k };
                let p = ["0", "0", "0"].iter().enumerate().map(|(j, z)| if j == i { k.clone() } else { z.to_string() }).collect::<Vec<_>>().join(", ");
                v(format!("{c}.soma({p})"), l("Lugar"))
            }
            ("Ponto", "x" | "y" | "z", []) => v(format!("{c}.{}", n.as_bytes()[0] - b'x'), F64),
            ("Ponto", "add", a) if a.len() == 3 => v(format!("{c}.soma({})", self.numeros(a, F64)?), l("Ponto")),
            ("Ponto", "add", [a]) => v(format!("{c}.mais({})", self.como(a, &l("Ponto"))?), l("Ponto")),
            ("Ponto", "scale", [a]) => v(format!("{c}.vezes({})", self.como(a, &F64)?), l("Ponto")),
            ("Ponto", "length", []) => v(format!("{c}.tamanho()"), F64),
            _ => return nao(),
        })
    }
    /// O mundo da comida, que é uma parte do jogador.
    pub fn fome(&mut self, x: &V, n: &str, args: Args) -> R<V> {
        Ok(match (n, args) {
            ("getFoodLevel", []) => v(self.falha(format!("{}.fome()", x.c)), I32),
            ("needsFood", []) => v(format!("({} < 20)", self.falha(format!("{}.fome()", x.c))), Bool),
            ("eat", [a, b]) => {
                let c = format!("{}.alimenta({}, {})", x.c, self.como(a, &I32)?, self.como(b, &F32)?);
                v(self.falha(c), Nada)
            }
            _ => return Err(format!("usa FoodData.{n}, do Minecraft")),
        })
    }
}
