//! A server-authoritative forest expedition for Horizon.
mod atlas;
mod battle;
mod catalog;
mod chart;
mod forest;
mod models;
mod portal;
mod relics;
mod ruins;
mod story;
mod wildlife;
mod workshop;
use forest::{HUB, LEVEL, PRIZE};
use mod_api::{
    AttachmentCodec, AttachmentType, Command, CommandSource, Compound, Flow, Hand, Holder, Hooks,
    HostBlockStates, HostSide, HostTransaction, Identifier, InteractionResult, ItemPlace,
    ItemResource, ItemStack, PlayerRef, RegisterCommandsEvent, Registrar, RegistrationContext,
    RightClickBlockEvent, RunModCommandEvent, ServerHost, Tag, Text,
};
const ID: &str = "twilight_horizon";
const WORLD: &str = "minecraft:overworld";
static TRIP: AttachmentType<Compound> = AttachmentType {
    namespace: ID,
    name: "trip",
    copy_on_death: true,
    sync: false,
    default: Compound::new,
    codec: Some(AttachmentCodec {
        encode: |v| Ok(v.clone()),
        decode: |v| Ok(v.clone()),
    }),
};
#[derive(Default)]
struct Mod;
type Pos = [i32; 3];
fn flower(s: &str) -> bool {
    matches!(
        s,
        "minecraft:poppy"
            | "minecraft:dandelion"
            | "minecraft:blue_orchid"
            | "minecraft:allium"
            | "minecraft:azure_bluet"
            | "minecraft:cornflower"
            | "minecraft:oxeye_daisy"
            | "minecraft:lily_of_the_valley"
            | "minecraft:orange_tulip"
            | "minecraft:pink_tulip"
            | "minecraft:white_tulip"
            | "minecraft:red_tulip"
    )
}
fn rim(s: &str) -> bool {
    matches!(
        s,
        "minecraft:grass_block" | "minecraft:dirt" | "minecraft:podzol" | "minecraft:moss_block"
    )
}
fn pool([x, y, z]: Pos, mut at: impl FnMut(Pos) -> String) -> bool {
    for i in -1..=2 {
        for j in -1..=2 {
            if (0..=1).contains(&i) && (0..=1).contains(&j) {
                continue;
            }
            let (u, v) = (x - i, z - j);
            if (0..2).all(|a| (0..2).all(|b| at([u + a, y - 1, v + b]) == "minecraft:water"))
                && (-1..=2).all(|a| {
                    (-1..=2).all(|b| {
                        ((0..=1).contains(&a) && (0..=1).contains(&b))
                            || (rim(&at([u + a, y - 1, v + b])) && flower(&at([u + a, y, v + b])))
                    })
                })
            {
                return true;
            }
        }
    }
    false
}
fn home(data: &Compound) -> Option<Pos> {
    let Tag::IntArray(p) = data.get(&"home".into())? else {
        return None;
    };
    let [x, y, z]: Pos = p.as_slice().try_into().ok()?;
    (x.unsigned_abs() < 30_000_000 && z.unsigned_abs() < 30_000_000 && (-2032..2032).contains(&y))
        .then_some([x, y, z])
}
fn travel(h: &mut dyn ServerHost, p: PlayerRef, dim: &str, [x, y, z]: Pos) -> bool {
    p.entity()
        .teleport_to_level(h, dim, [x as f64 + 0.5, y as f64, z as f64 + 0.5], None)
}
// Chunks can be unloaded when the trip starts. Check the actual terrain after landing.
fn landing([x, y, z]: Pos, mut clear: impl FnMut(Pos) -> bool) -> Option<Pos> {
    for r in 0_i32..=4 {
        for dy in [0, 1, -1, 2, -2] {
            for a in -r..=r {
                for b in -r..=r {
                    if a.abs().max(b.abs()) != r {
                        continue;
                    }
                    let p = [x + a, y + dy, z + b];
                    if clear(p) {
                        return Some(p);
                    }
                }
            }
        }
    }
    None
}
fn adjust(h: &mut dyn ServerHost, p: PlayerRef, at: Pos) {
    let Some(level) = p.entity().level(h) else {
        return;
    };
    if p.entity().block_position(h) != Some(at) || !level.is_loaded(h, at) {
        return;
    }
    let free = landing(at, |[x, y, z]| {
        if !level.is_loaded(h, [x, y, z]) {
            return false;
        }
        let air = |height| {
            level.block(h, [x, height, z]).is_some_and(|b| {
                let id = b.id(h);
                matches!(
                    id.as_str(),
                    "minecraft:air"
                        | "minecraft:cave_air"
                        | "minecraft:fern"
                        | "minecraft:short_grass"
                ) || flower(&id)
            })
        };
        if !air(y) || !air(y + 1) {
            return false;
        }
        let Some(base) = level.block(h, [x, y - 1, z]) else {
            return false;
        };
        if matches!(
            base.id(h).as_str(),
            "minecraft:magma_block"
                | "minecraft:campfire"
                | "minecraft:soul_campfire"
                | "minecraft:cactus"
                | "minecraft:powder_snow"
        ) {
            return false;
        }
        let (u, v, w) = (x as f64 + 0.5, y as f64, z as f64 + 0.5);
        level.has_collisions(h, [u - 0.1, v - 0.05, w - 0.1, u + 0.1, v, w + 0.1]) == Some(true)
            && level.has_collisions(h, [u - 0.31, v, w - 0.31, u + 0.31, v + 1.9, w + 0.31])
                == Some(false)
    });
    if let Some([x, y, z]) = free.filter(|q| *q != at) {
        p.entity()
            .teleport_to(h, [x as f64 + 0.5, y as f64, z as f64 + 0.5], None);
    }
}
fn back(h: &mut dyn ServerHost, p: PlayerRef) -> &'static str {
    if h.dimension() != LEVEL {
        return "Возврат доступен только в Сумеречном лесу.";
    }
    let Ok(data) = TRIP.get(h, Holder::Player(p.uuid())) else {
        return "Не удалось прочитать координаты.";
    };
    let Some(pos) = home(&data) else {
        return "Нет точки возврата. Входи через цветочный пруд.";
    };
    if travel(h, p, WORLD, pos) {
        "Возвращаемся к пруду."
    } else {
        "Переход не удался. Повтори /twilight home."
    }
}
fn interact(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    pos: Pos,
    stack: Option<&ItemStack>,
) -> Option<&'static str> {
    let level = p.entity().level(h)?;
    let key = level.block(h, pos)?.id(h);
    if let Some(msg) = workshop::interact(h, p, level, pos, &key, stack) {
        return Some(msg);
    }
    let holder = Holder::Player(p.uuid());
    let err = "Не удалось сохранить переход. Попробуй ещё раз.";
    if h.dimension() == LEVEL {
        if let Some(msg) = story::altar(h, p, level, pos, &key, stack) {
            return Some(msg);
        }
        if pos == [8, 64, 8] && key == "minecraft:amethyst_block" {
            return Some(back(h, p));
        }
        if pos != PRIZE || key != "minecraft:chiseled_stone_bricks" {
            return None;
        }
        let mut data = TRIP.get(h, holder).ok()?;
        if data.contains_key(&"reward".into()) {
            return Some("Награда за лабиринт уже получена.");
        }
        let prize = h.item_key(&Identifier::parse("minecraft:enchanted_golden_apple").ok()?)?;
        data.insert("reward".into(), Tag::Byte(1));
        return Some(
            if h.transaction(|h, _| {
                p.give_stack(h, ItemStack::of(prize)).map_err(|_| ())?;
                TRIP.set(h, holder, data).map_err(|_| ())
            })
            .is_ok()
            {
                "Лабиринт пройден! Ты получил зачарованное золотое яблоко."
            } else {
                err
            },
        );
    }
    if h.dimension() != WORLD || !flower(&key) {
        return None;
    }
    if stack.is_some_and(|s| s.item().id(h) != "minecraft:diamond") {
        return None;
    }
    if stack.is_none() && TRIP.has(h, holder) != Ok(true) {
        return None;
    }
    if !pool(pos, |v| {
        let Some(state) = level.block_state(h, v) else {
            return String::new();
        };
        let s = state.block().id(h);
        if s == "minecraft:water"
            && state.property(&h.block_states(), "level").ok().flatten() != Some("0")
        {
            return String::new();
        }
        s
    }) {
        return None;
    }
    if level.block(h, [pos[0], pos[1] + 1, pos[2]])?.id(h) != "minecraft:air" {
        return Some("Освободи место над цветком для возврата.");
    }
    let mut data = TRIP.get(h, holder).ok()?;
    let paid = home(&data).is_some();
    if !paid && stack.is_none() {
        return None;
    }
    let creative = p.is_creative(h)?;
    data.insert("home".into(), Tag::IntArray(pos.to_vec()));
    let ok = h
        .transaction(|h, tx| {
            if !paid && !creative {
                let item = stack.ok_or(())?;
                let place = ItemPlace::PlayerHand {
                    player: p.uuid(),
                    hand: Hand::Main,
                };
                if place.extract(h, tx, &ItemResource::of(item), 1) != 1 {
                    return Err(());
                }
            }
            TRIP.set(h, holder, data).map_err(|_| ())?;
            travel(h, p, LEVEL, HUB).then_some(()).ok_or(())
        })
        .is_ok();
    Some(if ok {
        "Иди на восток по светлой тропе. Награда в центре лабиринта. Домой — /twilight home."
    } else {
        err
    })
}
#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        forest::install(r);
        portal::install(r);
        chart::register(r);
        relics::install(r);
    }
    fn screen_render_post(
        &self,
        h: &dyn mod_api::ClientHost,
        e: &mut mod_api::ScreenRenderPostEvent<'_>,
    ) {
        chart::draw(h, e);
    }
    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        e: &mut mod_api::RegisterEntityRenderersEvent<'_>,
    ) {
        models::register(e);
    }
    fn entity_join_level(
        &self,
        h: &mut dyn ServerHost,
        e: &mut mod_api::EntityJoinLevelEvent<'_>,
    ) -> Flow {
        if catalog::IDS.contains(&e.kind)
            && let Some(entity) = h.entity(e.entity)
        {
            battle::setup(h, entity);
        }
        Flow::Continue
    }
    fn modify_custom_spawners(
        &self,
        _: &dyn mod_api::Host,
        e: &mut mod_api::ModifyCustomSpawnersEvent<'_>,
    ) {
        if e.dimension == LEVEL
            && let Some(key) = mod_api::SpawnerKey::new(wildlife::KEY)
        {
            e.spawners.add(key);
        }
    }
    fn custom_spawner_tick(
        &self,
        h: &mut dyn ServerHost,
        e: &mut mod_api::CustomSpawnerTickEvent<'_>,
    ) {
        if e.dimension == LEVEL && e.key.as_str() == wildlife::KEY {
            wildlife::spawn(h, e.spawn_enemies);
        }
    }
    fn level_tick_post(&self, host: HostSide, e: &mut mod_api::LevelTickPostEvent) {
        if let HostSide::Server(h) = host
            && h.dimension() == LEVEL
            && let Some(t) = e.level.game_time(h)
        {
            battle::tick(h, e.level, t);
        }
    }
    fn living_death(&self, h: &mut dyn ServerHost, e: &mut mod_api::LivingDeathEvent<'_>) -> Flow {
        if h.dimension() == LEVEL && battle::wave(h, e) {
            return Flow::Cancel;
        }
        relics::revive(h, e)
    }
    fn living_drops(&self, h: &mut dyn ServerHost, e: &mut mod_api::LivingDropsEvent<'_>) -> Flow {
        if h.dimension() == LEVEL {
            wildlife::loot(h, e);
            battle::drops(h, e);
        }
        Flow::Continue
    }
    fn living_entity_use_item_finish(
        &self,
        host: HostSide,
        e: &mut mod_api::LivingEntityUseItemFinishEvent<'_>,
    ) {
        if let HostSide::Server(h) = host {
            story::eaten(h, e);
        }
    }
    fn player_tick_post(&self, host: HostSide, e: &mut mod_api::PlayerTickPostEvent) {
        if let HostSide::Server(h) = host
            && let Some(l) = e.player.entity().level(h)
            && let Some(t) = l.game_time(h)
        {
            if t % 40 == 0 {
                relics::armor(h, e.player);
                if h.dimension() == LEVEL {
                    story::weather(h, e.player, l, t);
                }
            }
            if h.dimension() == WORLD {
                portal::tick(h, e.player, l, t);
            }
        }
    }
    fn player_logged_out(&self, h: &mut dyn ServerHost, e: &mut mod_api::PlayerLoggedOutEvent<'_>) {
        if let Some(p) = h.player(e.player) {
            battle::depart(h, p);
        }
    }
    fn player_changed_dimension(
        &self,
        h: &mut dyn ServerHost,
        e: &mut mod_api::PlayerChangedDimensionEvent<'_>,
    ) {
        if let Some(p) = h.player(e.player) {
            if e.from == LEVEL {
                battle::depart(h, p);
            }
            if e.to == LEVEL && e.from == WORLD {
                adjust(h, p, HUB);
            } else if e.to == WORLD
                && e.from == LEVEL
                && let Ok(Some(data)) = TRIP.get_existing(h, Holder::Player(e.player))
                && let Some(pos) = home(&data)
            {
                adjust(h, p, pos);
            }
        }
    }
    fn break_block(&self, h: &mut dyn ServerHost, e: &mut mod_api::BreakBlockEvent<'_>) -> Flow {
        if h.dimension() == LEVEL
            && atlas::at(e.pos).is_some()
            && e.state.block().id(h) == "minecraft:lodestone"
        {
            return Flow::Cancel;
        }
        if h.dimension() == LEVEL
            && ((e.state.block().id(h) == "minecraft:lime_concrete" && {
                let s = atlas::closest(9, e.pos[0], e.pos[2]);
                e.pos == [s.x, s.surface() + 1, s.z]
            }) || (e.pos == PRIZE
                && e.state.block().id(h) == "minecraft:chiseled_stone_bricks")
                || (e.pos == [8, 64, 8] && e.state.block().id(h) == "minecraft:amethyst_block"))
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn right_click_block(&self, host: HostSide, e: &mut RightClickBlockEvent<'_>) -> Flow {
        if e.click.hand == Hand::Main
            && let HostSide::Server(h) = host
            && let Some(p) = h.player(e.click.player)
            && p.is_spectator(h) == Some(false)
            && let Some(msg) = interact(h, p, e.click.pos, e.click.stack)
        {
            *e.cancellation_result = InteractionResult::SuccessServer;
            let _ = p.tell(h, Text::literal(msg));
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn register_commands(&self, _: &mut dyn ServerHost, e: &mut RegisterCommandsEvent<'_>) {
        e.commands.push(Command::new("twilight"));
        e.commands.push(Command::new("twilight home"));
        e.commands.push(Command::new("twilight map"));
        e.commands.push(Command::new("twilight list"));
        e.commands.push(Command::new("twilight claim"));
        e.commands.push(Command::new("twilight progress"));
    }
    fn run_mod_command(&self, h: &mut dyn ServerHost, e: &mut RunModCommandEvent<'_>) -> Flow {
        let path = &e.command.literals;
        if path.first().is_none_or(|s| s != "twilight") {
            return Flow::Continue;
        }
        if let CommandSource::Player { player, .. } = e.source {
            if path.get(1).is_some_and(|s| s == "claim") {
                let message = story::claim(h, *player);
                let _ = player.tell(h, Text::literal(message));
                return Flow::Cancel;
            }
            if path.get(1).is_some_and(|s| s == "progress")
                || path.len() == 1 && h.dimension() == LEVEL
            {
                let message = story::journal(h, *player);
                let _ = player.tell(h, Text::literal(message));
                return Flow::Cancel;
            }
            if path
                .get(1)
                .is_some_and(|s| matches!(s.as_str(), "map" | "list"))
            {
                if path[1] == "map" && chart::show(h, *player).is_some() {
                    return Flow::Cancel;
                }
                if h.dimension() == LEVEL
                    && let Some([x, y, z]) = player.entity().block_position(h)
                    && let Some(seed) = player.entity().level(h).and_then(|l| l.seed(h))
                {
                    let mut lines = vec![format!(
                        "{} • X {x} Z {z}",
                        atlas::ZONES[atlas::zone(seed, x, y, z) as usize]
                    )];
                    for i in 0..21 {
                        lines.push(format!("{} · {}", i + 1, atlas::closest(i, x, z).info()));
                    }
                    let _ = player.tell(h, Text::literal(lines.join("\n")));
                } else {
                    let _ = player.tell(h, Text::literal("Карта доступна в Сумеречном лесу."));
                }
                return Flow::Cancel;
            }
            let msg = if path.len() == 2 {
                back(h, *player)
            } else if h.dimension() == LEVEL {
                "Вход в лабиринт 62 65 7. Коснись резного камня в центре. Возврат — /twilight home."
            } else {
                "Пруд 2×2, 12 цветов по краю. Брось алмаз в воду и войди в пруд. Или нажми ПКМ алмазом по цветку."
            };
            let _ = player.tell(h, Text::literal(msg));
        }
        Flow::Cancel
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn pond([x, y, z]: Pos) -> String {
        if !(-1..=2).contains(&x) || !(-1..=2).contains(&z) {
            return String::new();
        }
        let middle = (0..=1).contains(&x) && (0..=1).contains(&z);
        match (middle, y) {
            (true, 0) => "minecraft:water",
            (false, 0) => "minecraft:dirt",
            (false, 1) => "minecraft:poppy",
            _ => "minecraft:air",
        }
        .into()
    }
    #[test]
    fn every_flower_works() {
        for i in -1..=2 {
            for j in -1..=2 {
                assert_eq!(
                    pool([i, 1, j], pond),
                    i == -1 || i == 2 || j == -1 || j == 2
                );
            }
        }
    }
    #[test]
    fn missing_ring_or_water() {
        for p in [[0, 0, 1], [2, 1, -1], [-1, 0, 2]] {
            assert!(!pool([-1, 1, 1], |q| if q == p {
                String::new()
            } else {
                pond(q)
            }));
        }
    }
    #[test]
    fn bound_return() {
        for (pos, ok) in [
            (vec![-33, -60, 2], true),
            (vec![0, 12], false),
            (vec![i32::MIN, 0, 2], false),
        ] {
            let mut d = Compound::new();
            d.insert("home".into(), Tag::IntArray(pos));
            let codec = TRIP.codec.as_ref().unwrap();
            assert_eq!(
                home(&(codec.decode)(&(codec.encode)(&d).unwrap()).unwrap()).is_some(),
                ok
            );
        }
    }
}

#[test]
fn blocked_landing_keeps_the_nearest_safe_column() {
    let target = [-7, 65, 21];
    assert_eq!(landing(target, |_| true), Some(target));
    assert_eq!(
        landing(target, |p| p[0] == -6 && p[2] == 21),
        Some([-6, 65, 21])
    );
    assert_eq!(landing(target, |_| false), None);
}
