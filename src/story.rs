//! Server-side advancement requirements. The legacy home and hedge reward remain intact.
use super::{catalog::IDS, *};
use mod_api::LevelRef;
const MEAL: i32 = 1 << 21;
const PEDESTAL: i32 = 1 << 22;
const TRAP: i32 = 1 << 23;
const VINE: i32 = 1 << 24;
const LAMP: i32 = 1 << 25;
const FULL: &str = "Освободи место в инвентаре и повтори попытку.";
pub const SAVE: &str = "Не удалось записать прогресс. Повтори попытку.";
pub fn mask(d: &Compound) -> i32 {
    match d.get(&"journey".into()) {
        Some(Tag::Int(v)) => *v,
        _ => 0,
    }
}
pub fn load(h: &mut dyn ServerHost, p: PlayerRef) -> Result<Compound, &'static str> {
    TRIP.get(h, Holder::Player(p.uuid())).map_err(|_| SAVE)
}
fn requirements(n: usize) -> i32 {
    match n {
        0 => 0,
        1 => 1,
        2 | 6 => 2,
        3 => 4 | MEAL,
        4 => 2 | PEDESTAL,
        5 => 16 | TRAP,
        7 => 64,
        8 => 8 | 32 | 128,
        9 => 256 | VINE,
        10 => 512 | LAMP,
        _ => 0,
    }
}
fn pending(bits: i32, n: usize) -> i32 {
    requirements(n) & !bits
}
pub fn ready(bits: i32, n: usize) -> bool {
    pending(bits, n) == 0
}
fn need(bits: i32, n: usize) -> &'static str {
    let missing = pending(bits, n);
    if missing & 2047 != 0 {
        return atlas::NAMES[missing.trailing_zeros() as usize];
    }
    match missing {
        MEAL => "съешь грибное рагу или отдай его алтарю",
        PEDESTAL => "коснись алтаря с любым трофеем",
        TRAP => "активируй ловушку грозы на алтаре",
        VINE => "примени бобы у основания Облачного дома",
        LAMP => "освети алтарь лампой углей",
        _ => "открыто",
    }
}
pub fn journal(h: &mut dyn ServerHost, p: PlayerRef) -> String {
    let Ok(d) = load(h, p) else {
        return SAVE.into();
    };
    let b = mask(&d);
    let [x, _, z] = p.entity().block_position(h).unwrap_or(HUB);
    let mut rows = vec![format!(
        "Победы {}/11 • Находки {}/10",
        (b & 2047).count_ones(),
        ((b >> 11) & 1023).count_ones()
    )];
    for n in 0..11 {
        if b & (1 << n) == 0 && pending(b, n) & 2047 == 0 {
            let site = atlas::closest(n, x, z);
            let destination = if n == 9 && b & VINE == 0 {
                format!(
                    "Зелёная плита  {} {} {}",
                    site.x,
                    site.surface() + 1,
                    site.z
                )
            } else {
                site.info()
            };
            rows.push(format!("{} • {}", destination, need(b, n)));
        }
    }
    if b & 1024 != 0 {
        rows.push("Последнее плато пройдено.".into());
    }
    if (0..11).any(|n| owed(&d, n) > 0) {
        rows.push("Ждут награды • /twilight claim".into());
    }
    rows.push("/twilight map • /twilight home".into());
    rows.join("\n")
}
pub(super) fn give(
    tx: &mod_api::Transaction,
    h: &mut dyn ServerHost,
    p: PlayerRef,
    key: &str,
    count: u32,
) -> Result<(), &'static str> {
    let id = h
        .item_key(&Identifier::parse(key).map_err(|_| SAVE)?)
        .ok_or(SAVE)?;
    let resource = ItemResource::of(&ItemStack::of(id));
    let mut left = count;
    for empty in [false, true] {
        for slot in 0..36 {
            let place = ItemPlace::PlayerSlot {
                player: p.uuid(),
                slot,
            };
            match place.stack(h) {
                Some(s) if !empty && resource.matches(&s) => (),
                None if empty => (),
                _ => continue,
            }
            left -= place.insert(h, tx, &resource, left);
            if left == 0 {
                return Ok(());
            }
        }
    }
    Err(FULL)
}
fn update(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    mut d: Compound,
    flag: i32,
) -> Result<(), &'static str> {
    d.insert("journey".into(), Tag::Int(mask(&d) | flag));
    TRIP.set(h, Holder::Player(p.uuid()), d).map_err(|_| SAVE)
}
fn owed(d: &Compound, n: usize) -> i32 {
    match d.get(&format!("due_{n}").as_str().into()) {
        Some(Tag::Int(q)) => (*q).max(0),
        _ => 0,
    }
}
pub fn claim(h: &mut dyn ServerHost, p: PlayerRef) -> &'static str {
    let Ok(d) = load(h, p) else { return SAVE };
    let Some(n) = (0..11).find(|&n| owed(&d, n) > 0) else {
        return "Нет отложенных наград.";
    };
    grant(h, p, n, true)
        .err()
        .unwrap_or("Награда получена. Смотри /twilight progress.")
}
pub fn win(h: &mut dyn ServerHost, p: PlayerRef, n: usize) -> Result<(), &'static str> {
    match grant(h, p, n, false) {
        Err(FULL) if n < 11 => {
            let mut d = load(h, p)?;
            let due = owed(&d, n).checked_add(1).ok_or(SAVE)?;
            d.insert(format!("due_{n}").as_str().into(), Tag::Int(due));
            TRIP.set(h, Holder::Player(p.uuid()), d).map_err(|_| SAVE)?;
            Err("Награда отложена. Освободи три слота и введи /twilight claim.")
        }
        other => other,
    }
}
fn grant(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    n: usize,
    claiming: bool,
) -> Result<(), &'static str> {
    let mut d = load(h, p)?;
    if claiming {
        let q = owed(&d, n);
        if q == 0 {
            return Err(SAVE);
        }
        d.insert(format!("due_{n}").as_str().into(), Tag::Int(q - 1));
    }
    let b = mask(&d);
    if !ready(b, n) {
        return Err("Победа закрыта. Проверь /twilight progress.");
    }
    let first = b & (1 << n) == 0;
    h.transaction(|h, tx| {
        if n < 11 {
            if first {
                give(tx, h, p, &format!("{}_trophy", IDS[n]), 1)?;
            }
            give(
                tx,
                h,
                p,
                &format!("{}_shard", IDS[n]),
                if first { 8 } else { 3 },
            )?;
            match n {
                0 if first => give(tx, h, p, "twilight_horizon:atlas", 1)?,
                2 => give(tx, h, p, "twilight_horizon:stew", 1)?,
                4 => give(tx, h, p, "twilight_horizon:trap", 1)?,
                8 => give(tx, h, p, "twilight_horizon:beans", 1)?,
                9 => give(tx, h, p, "twilight_horizon:lamp", 1)?,
                10 if first => give(tx, h, p, "minecraft:nether_star", 1)?,
                _ => (),
            }
        } else {
            if !first {
                return Err("Эта находка уже записана.");
            }
            let (key, count) = [
                ("minecraft:iron_ingot", 6),
                ("minecraft:gold_ingot", 8),
                ("minecraft:diamond", 3),
                ("twilight_horizon:atlas", 1),
                ("minecraft:golden_carrot", 8),
                ("minecraft:emerald", 5),
                ("minecraft:slime_ball", 8),
                ("minecraft:glow_berries", 12),
                ("minecraft:bread", 8),
                ("minecraft:golden_apple", 2),
            ][n - 11];
            give(tx, h, p, key, count)?;
        }
        update(h, p, d, 1 << n)
    })
}
pub fn eaten(h: &mut dyn ServerHost, e: &mod_api::LivingEntityUseItemFinishEvent<'_>) {
    if e.stack.item().id(h) != "twilight_horizon:stew" {
        return;
    }
    if let Some(p) = h.players().acting_player().or_else(|| {
        h.players()
            .server_players()
            .into_iter()
            .find(|p| Some(p.entity().id() as i32) == e.entity)
    }) && let Ok(d) = load(h, p)
        && mask(&d) & 4 != 0
        && update(h, p, d, MEAL).is_ok()
    {
        let _ = p.tell(h, Text::literal("Огненное логово открыто."));
    }
}
pub fn altar(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    l: LevelRef,
    pos: Pos,
    key: &str,
    item: Option<&ItemStack>,
) -> Option<&'static str> {
    let held = item.map(|s| s.item().id(h)).unwrap_or_default();
    let lift = key == "minecraft:lime_concrete";
    let site = if lift {
        let s = atlas::closest(9, pos[0], pos[2]);
        if pos != [s.x, s.surface() + 1, s.z] {
            return None;
        }
        s
    } else if key == "minecraft:lodestone" {
        atlas::at(pos)?
    } else {
        return None;
    };
    let n = site.n;
    if n >= 11 {
        return Some(
            win(h, p, n)
                .err()
                .unwrap_or("Находка записана. Проверь инвентарь."),
        );
    }
    let Ok(d) = load(h, p) else { return Some(SAVE) };
    let b = mask(&d);
    let missing = pending(b, n);
    if missing & 2047 != 0 {
        let _ = p.tell(
            h,
            Text::literal(format!("Сначала пройди «{}».", need(b, n))),
        );
        return Some("Подробности в /twilight progress");
    }
    if missing != 0 {
        let ok = match missing {
            MEAL => held == "twilight_horizon:stew",
            PEDESTAL => IDS.iter().any(|id| held == format!("{id}_trophy")),
            TRAP => held == "twilight_horizon:trap",
            VINE => lift && held == "twilight_horizon:beans",
            LAMP => held == "twilight_horizon:lamp",
            _ => false,
        };
        if !ok {
            return Some(need(b, n));
        }
        if h.transaction(|h, tx| {
            if missing == MEAL && p.is_creative(h) != Some(true) {
                let hand = ItemPlace::PlayerHand {
                    player: p.uuid(),
                    hand: Hand::Main,
                };
                if hand.extract(h, tx, &ItemResource::of(item.ok_or(SAVE)?), 1) != 1 {
                    return Err(SAVE);
                }
            }
            update(h, p, d, missing)
        })
        .is_err()
        {
            return Some(SAVE);
        }
        portal::spark(h, l, 1, pos.map(|v| v as f64 + 0.5), 0.7, 30);
        if !lift {
            return Some("Печать снята. Коснись алтаря ещё раз.");
        }
    }
    if lift || n == 9 && p.entity().is_shift_key_down(h) == Some(true) {
        let y = if lift { site.floor() } else { site.surface() };
        let dest = [site.x + 2, y + 1, site.z];
        if ![y + 1, y + 2].into_iter().all(|v| {
            l.block(h, [dest[0], v, dest[2]])
                .is_some_and(|k| k.id(h) == "minecraft:air")
        }) || !l
            .block(h, [dest[0], y, dest[2]])
            .is_some_and(|k| k.id(h) != "minecraft:air")
        {
            return Some("Площадка занята.");
        }
        return Some(if travel(h, p, LEVEL, dest) {
            "Переход по стеблю."
        } else {
            SAVE
        });
    }
    Some(super::battle::start(h, l, site))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn branch_order() {
        for path in [[2, 3, 4, 5, 6, 7], [6, 7, 2, 3, 4, 5], [4, 5, 6, 7, 2, 3]] {
            let mut b = 0;
            for n in [0, 1].into_iter().chain(path).chain([8, 9, 10]) {
                let keys = match n {
                    3 => MEAL,
                    4 => PEDESTAL,
                    5 => TRAP,
                    9 => VINE,
                    10 => LAMP,
                    _ => 0,
                };
                if keys != 0 {
                    assert!(!ready(b, n));
                }
                b |= keys;
                assert!(ready(b, n));
                if n < 8 {
                    assert!(!ready(b, 8));
                }
                b |= 1 << n;
            }
            assert_eq!(b & 2047, 2047);
        }
    }
    #[test]
    fn no_unlock_with_two_branches() {
        for end in [8, 32, 128] {
            assert!(!ready(2047 ^ end, 8));
        }
        assert!(!ready(0, 1));
        assert!(!ready(0, 7));
        assert!(!ready(0, 9));
    }
}
#[cfg(test)]
mod rewards {
    use super::*;
    use mod_api::{prelude::PlayersHost, testing::FakeHost};
    fn world(items: &[&str]) -> FakeHost {
        let mut h = FakeHost::new();
        h.registries
            .resolve_items(items.iter().map(|id| Identifier::parse(id).unwrap()))
            .unwrap();
        h.join(7, 42);
        h
    }
    #[test]
    fn failed_reward_preserves_legacy_save() {
        let mut h = world(&["twilight_horizon:briar_trophy"]);
        let p = h.player(7).unwrap();
        let d = Compound::from([
            ("home".into(), Tag::IntArray(vec![1, 63, -7])),
            ("reward".into(), Tag::Byte(1)),
        ]);
        TRIP.set(&mut h as &mut dyn ServerHost, Holder::Player(7), d.clone())
            .unwrap();
        assert!(win(&mut h, p, 0).is_err());
        assert_eq!(load(&mut h, p), Ok(d));
        assert!(h.players.get(7).unwrap().slots.is_empty());
    }
    #[test]
    fn inventory_overflow_is_redeemable_exactly_once() {
        use mod_api::prelude::ItemsHost;
        let mut h = world(&[
            "twilight_horizon:briar_trophy",
            "twilight_horizon:briar_shard",
            "twilight_horizon:atlas",
            "minecraft:dirt",
        ]);
        let p = h.player(7).unwrap();
        let dirt = h
            .item_key(&Identifier::parse("minecraft:dirt").unwrap())
            .unwrap();
        for i in 0..35 {
            h.players
                .get_mut(7)
                .unwrap()
                .slots
                .insert(i, ItemStack::of(dirt));
        }
        assert!(win(&mut h, p, 0).unwrap_err().contains("claim"));
        assert_eq!(h.players.get(7).unwrap().slots.len(), 35);
        assert_eq!(mask(&load(&mut h, p).unwrap()), 0);
        assert_eq!(claim(&mut h, p), FULL);
        assert_eq!(owed(&load(&mut h, p).unwrap(), 0), 1);
        h.players.get_mut(7).unwrap().slots.clear();
        assert!(claim(&mut h, p).contains("получена"));
        assert_eq!(mask(&load(&mut h, p).unwrap()), 1);
        assert_eq!(owed(&load(&mut h, p).unwrap(), 0), 0);
        assert!(claim(&mut h, p).starts_with("Нет"));
        assert_eq!(h.players.get(7).unwrap().slots.len(), 3);
    }
    #[test]
    fn campaign_pays_each_unlock() {
        let mut items = vec![
            "twilight_horizon:stew",
            "twilight_horizon:atlas",
            "twilight_horizon:trap",
            "twilight_horizon:beans",
            "twilight_horizon:lamp",
            "minecraft:nether_star",
        ];
        let gear: Vec<_> = IDS
            .iter()
            .flat_map(|id| [format!("{id}_shard"), format!("{id}_trophy")])
            .collect();
        items.extend(gear.iter().map(String::as_str));
        let mut h = world(&items);
        let p = h.player(7).unwrap();
        for n in 0..11 {
            let flag = match n {
                3 => MEAL,
                4 => PEDESTAL,
                5 => TRAP,
                9 => VINE,
                10 => LAMP,
                _ => 0,
            };
            if flag != 0 {
                assert!(win(&mut h, p, n).is_err());
                let d = load(&mut h, p).unwrap();
                update(&mut h, p, d, flag).unwrap();
            }
            win(&mut h, p, n).unwrap();
        }
        assert_eq!(mask(&load(&mut h, p).unwrap()) & 2047, 2047);
        for id in items {
            assert!(
                h.players
                    .get(7)
                    .unwrap()
                    .slots
                    .values()
                    .any(|s| s.item().id(&h) == id),
                "{id}"
            );
        }
    }
    #[test]
    fn repeated_fight_limits_trophies() {
        let mut h = world(&[
            "twilight_horizon:briar_trophy",
            "twilight_horizon:briar_shard",
            "twilight_horizon:atlas",
            "minecraft:iron_ingot",
        ]);
        let p = h.player(7).unwrap();
        win(&mut h, p, 0).unwrap();
        win(&mut h, p, 0).unwrap();
        assert_eq!(mask(&load(&mut h, p).unwrap()), 1);
        win(&mut h, p, 11).unwrap();
        assert!(win(&mut h, p, 11).is_err());
        let stacks = &h.players.get(7).unwrap().slots;
        for (name, count) in [
            ("twilight_horizon:briar_trophy", 1),
            ("twilight_horizon:briar_shard", 11),
            ("twilight_horizon:atlas", 1),
            ("minecraft:iron_ingot", 6),
        ] {
            assert_eq!(
                stacks
                    .iter()
                    .filter(|(_, s)| s.item().id(&h) == name)
                    .map(|(_, s)| s.count())
                    .sum::<u32>(),
                count
            );
        }
    }
}

// The effects are brief, stop outside the site and cannot stack up while offline.
fn curse(zone: u16, bits: i32) -> Option<(usize, &'static str, usize)> {
    let (trial, status, fx) = match zone {
        11 => (2, "hunger", 4),
        12 => (3, "weakness", 2),
        13 => (4, "darkness", 0),
        14 => (5, "darkness", 0),
        15 => (6, "slowness", 3),
        16 => (7, "slowness", 3),
        17 | 18 => (8, "mining_fatigue", 4),
        19 | 20 => (10, "weakness", 1),
        _ => return None,
    };
    (!ready(bits, trial)).then_some((trial, status, fx))
}
pub fn weather(h: &mut dyn ServerHost, p: PlayerRef, l: LevelRef, t: i64) {
    if p.is_creative(h) != Some(false)
        || p.is_spectator(h) != Some(false)
        || l.difficulty(h) == Some("peaceful")
    {
        return;
    }
    let Some([x, y, z]) = p.entity().block_position(h) else {
        return;
    };
    let site = atlas::nearest(x, z);
    if site.distance(x, z) > 62 || site.n > 10 {
        return;
    }
    let (Ok(d), Some(seed)) = (load(h, p), l.seed(h)) else {
        return;
    };
    let bits = mask(&d);
    let Some((trial, status, fx)) = curse(atlas::zone(seed, x, y, z), bits) else {
        return;
    };
    battle::effect(h, p, &format!("minecraft:{status}"), 60, 0);
    portal::spark(
        h,
        l,
        fx,
        [x as f64 + 0.5, y as f64 + 1., z as f64 + 0.5],
        1.3,
        12,
    );
    if t % 120 == 0 {
        let _ = p.action_bar(h, Text::literal(format!("Печать • {}", need(bits, trial))));
    }
}
#[test]
fn seal_expires_after_key() {
    for z in [11, 12, 13, 14, 15, 16, 17, 18, 19, 20] {
        let (n, ..) = curse(z, 0).unwrap();
        assert!(curse(z, requirements(n)).is_none());
    }
    assert!(curse(0, 0).is_none());
}
