//! Only the forest registers this spawner. Horizon skips the hook when spawn_mobs is off.
use super::{
    catalog::{FAUNA, LOOT},
    *,
};
use mod_api::{ItemDrop, LevelRef, SpawnReason};
pub const KEY: &str = "twilight_horizon:woodland";
const HOSTILE: usize = 8;
fn pool(zone: u16) -> &'static [usize] {
    match zone {
        2 | 9 => &[7, 7, 5, 4, 0],
        5 | 6 | 11 => &[1, 5, 7, 8, 13],
        7 | 8 => &[2, 3, 7, 8],
        10 | 13 | 14 => &[4, 11, 13, 8],
        12 => &[8, 11, 13],
        15 | 16 => &[6, 6, 3, 10],
        17 | 19 | 20 => &[4, 12, 10],
        18 | 21 => &[9, 9, 8, 13, 12],
        _ => &[0, 1, 2, 3, 4, 5, 7, 13],
    }
}
fn eligible(id: usize, friendly: bool, enemies: bool, d: i32) -> bool {
    if id >= HOSTILE {
        enemies && d > 64
    } else {
        friendly && d > 16
    }
}
fn foot(h: &dyn ServerHost, l: LevelRef, seed: i64, x: i32, y: i32, z: i32) -> Option<i32> {
    if !l.is_loaded(h, [x, y, z]) {
        return None;
    }
    let floor = if y < 43 {
        28 + ((x as f64 * 0.07).cos() * 3.) as i32
    } else {
        forest::ground(seed, x, z)
    };
    if (floor - y).abs() > 12
        || !matches!(
            l.block(h, [x, floor, z])?.id(h).as_str(),
            "minecraft:grass_block"
                | "minecraft:podzol"
                | "minecraft:snow_block"
                | "minecraft:stone"
                | "minecraft:packed_ice"
                | "minecraft:blue_ice"
                | "minecraft:basalt"
                | "minecraft:stone_bricks"
                | "minecraft:quartz_block"
                | "minecraft:dark_prismarine"
                | "minecraft:mossy_cobblestone"
        )
    {
        return None;
    }
    for j in 1..=2 {
        if l.block(h, [x, floor + j, z])?.id(h) != "minecraft:air" {
            return None;
        }
    }
    Some(floor + 1)
}
pub fn spawn(h: &mut dyn ServerHost, enemies: bool) {
    let Some(l) = h.level(LEVEL) else { return };
    let Some(t) = l.game_time(h).filter(|v| v % 120 == 0) else {
        return;
    };
    let (Some(seed), Some(flags), Some(players)) =
        (l.seed(h), l.spawn_flags(h), l.online_players(h))
    else {
        return;
    };
    let people: Vec<_> = players
        .into_iter()
        .filter(|p| p.is_spectator(h) == Some(false))
        .filter_map(|p| p.entity().block_position(h))
        .collect();
    for &[a, b, c] in &people {
        let Some(near) = l.entities_in(
            h,
            [(a - 42) as f64, (b - 18) as f64, (c - 42) as f64],
            [(a + 42) as f64, (b + 18) as f64, (c + 42) as f64],
        ) else {
            continue;
        };
        if near.len() > 54
            || near
                .iter()
                .filter(|e| e.kind(h).is_some_and(|k| FAUNA.contains(&k.id(h).as_str())))
                .take(9)
                .count()
                >= 9
        {
            continue;
        }
        for step in 0..10 {
            let r = forest::hash(seed ^ t, a + step, c - step);
            let x = a + (r % 61) as i32 - 30;
            let z = c + ((r >> 12) % 61) as i32 - 30;
            let d = (x - 8).abs().max((z - 8).abs());
            if (x - a).abs().max((z - c).abs()) < 18
                || atlas::nearest(x, z).distance(x, z) <= 26
                || people
                    .iter()
                    .any(|&[u, _, v]| (u - x).abs().max((v - z).abs()) < 16)
            {
                continue;
            }
            let kinds = pool(atlas::zone(seed, x, b, z));
            let id = kinds[(r >> 32) as usize % kinds.len()];
            if !eligible(id, flags.friendlies, enemies && flags.monsters, d) {
                continue;
            }
            let Some(y) = foot(h, l, seed, x, b, z) else {
                continue;
            };
            let pos = [x as f64 + 0.5, y as f64, z as f64 + 0.5];
            if l.spawn_mob(h, FAUNA[id], pos, SpawnReason::Natural)
                .is_some()
            {
                break;
            }
        }
    }
}
pub fn loot(h: &dyn ServerHost, e: &mut mod_api::LivingDropsEvent<'_>) {
    let Some(i) = FAUNA.iter().position(|k| *k == e.kind) else {
        return;
    };
    e.drops.clear();
    let Some(position) = h.entity(e.entity).and_then(|v| v.position(h)) else {
        return;
    };
    if let Some(key) = Identifier::parse(LOOT[i])
        .ok()
        .and_then(|id| h.item_key(&id))
    {
        e.drops.push(ItemDrop::new(
            ItemStack::of(key),
            position,
            [0., 0.12, 0.],
            10,
        ));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regional_spawns() {
        for n in 0..FAUNA.len() {
            assert!((0..22).any(|zone| pool(zone).contains(&n)));
            assert!(!eligible(n, false, false, 200));
            assert!(!eligible(n, true, true, 10));
            assert_eq!(eligible(n, true, false, 200), n < HOSTILE);
            assert_eq!(eligible(n, false, true, 200), n >= HOSTILE);
        }
        assert!(pool(16).contains(&6) && !pool(12).contains(&6));
        assert!(pool(21).iter().all(|i| *i >= HOSTILE));
    }
}
