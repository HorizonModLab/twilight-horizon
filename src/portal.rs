//! An opened flower pool is a level property. The destination back is per traveller.
use super::*;
use mod_api::{LevelRef, ParticleKey, ParticleOptions};
use std::sync::OnceLock;
pub static FX: OnceLock<[ParticleKey; 5]> = OnceLock::new();
pub fn install(r: &mut dyn Registrar) {
    let _ = FX.set(
        [
            "minecraft:portal",
            "minecraft:enchanted_hit",
            "minecraft:flame",
            "minecraft:snowflake",
            "minecraft:happy_villager",
        ]
        .map(|s| r.particle_key(s)),
    );
}
pub fn spark(h: &mut dyn ServerHost, l: LevelRef, i: usize, at: [f64; 3], width: f64, n: i32) {
    if let Some(keys) = FX.get() {
        l.send_particles(
            h,
            &ParticleOptions::simple(keys[i]),
            None,
            at,
            [width, 0.28, width],
            0.035,
            n,
        );
    }
}
static GATES: AttachmentType<Compound> = AttachmentType {
    namespace: ID,
    name: "pools",
    copy_on_death: false,
    sync: false,
    default: Compound::new,
    codec: Some(AttachmentCodec {
        encode: |v| Ok(v.clone()),
        decode: |v| Ok(v.clone()),
    }),
};
fn key([x, y, z]: Pos) -> String {
    format!("{x}_{y}_{z}")
}
pub(super) fn read(h: &dyn ServerHost, l: LevelRef, v: Pos) -> String {
    let Some(state) = l.block_state(h, v) else {
        return String::new();
    };
    let s = state.block().id(h);
    if s == "minecraft:water"
        && state.property(&h.block_states(), "level").ok().flatten() != Some("0")
    {
        return String::new();
    }
    s
}
fn candidates([x, y, z]: Pos) -> [Pos; 4] {
    [[x, y, z], [x - 1, y, z], [x, y, z - 1], [x - 1, y, z - 1]]
}
pub(super) fn check([x, y, z]: Pos, mut at: impl FnMut(Pos) -> String) -> bool {
    (-1..=2).all(|dx| {
        (-1..=2).all(|dz| {
            let pos = [x + dx, y, z + dz];
            if (0..=1).contains(&dx) && (0..=1).contains(&dz) {
                at(pos) == "minecraft:water"
            } else {
                rim(&at(pos)) && flower(&at([x + dx, y + 1, z + dz]))
            }
        })
    })
}
fn locate(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos) -> Option<Pos> {
    for dy in [0, -1] {
        let point = [x, y + dy, z];
        if read(h, l, point) != "minecraft:water" {
            continue;
        }
        for base in candidates(point) {
            if check(base, |q| read(h, l, q)) {
                return Some(base);
            }
        }
    }
    None
}
fn centre([x, y, z]: Pos) -> [f64; 3] {
    [x as f64 + 1., y as f64 + 1., z as f64 + 1.]
}
pub(super) const BLOCKED: &str = "Освободи место над одним из цветов для возврата.";
pub(super) fn edges([x, y, z]: Pos) -> impl Iterator<Item = Pos> {
    (-1..=2).flat_map(move |dx| {
        (-1..=2).filter_map(move |dz| {
            (!(0..=1).contains(&dx) || !(0..=1).contains(&dz)).then_some([x + dx, y + 1, z + dz])
        })
    })
}
pub(super) fn return_spot(
    base: Pos,
    preferred: Pos,
    mut clear: impl FnMut(Pos) -> bool,
) -> Option<Pos> {
    if clear(preferred) {
        return Some(preferred);
    }
    edges(base).filter(|q| *q != preferred).find(|&q| clear(q))
}
fn step_in(h: &mut dyn ServerHost, l: LevelRef, p: PlayerRef, base @ [x, y, z]: Pos) {
    let Some(spot) = return_spot(base, [x - 1, y + 1, z], |q| safe(h, l, q)) else {
        let _ = p.action_bar(h, Text::literal(BLOCKED));
        return;
    };
    let holder = Holder::Player(p.uuid());
    let Ok(mut d) = TRIP.get(h, holder) else {
        return;
    };
    d.insert("home".into(), Tag::IntArray(spot.to_vec()));
    if h.transaction(|h, _| {
        TRIP.set(h, holder, d).map_err(|_| ())?;
        travel(h, p, LEVEL, HUB).then_some(()).ok_or(())
    })
    .is_ok()
    {
        let _ = p.tell(
            h,
            Text::literal("Сумеречный лес • /twilight • /twilight home"),
        );
    }
}
pub fn tick(h: &mut dyn ServerHost, p: PlayerRef, l: LevelRef, t: i64) {
    if t % 5 != 0 || p.is_spectator(h) != Some(false) {
        return;
    }
    let Some(pos) = p.entity().position(h) else {
        return;
    };
    let mut gates = match GATES.get_existing(h, Holder::Level) {
        Ok(g) => g.unwrap_or_default(),
        Err(_) => return,
    };
    if !gates.is_empty()
        && p.entity().is_in_water(h) == Some(true)
        && let Some(at) = p.entity().block_position(h)
        && let Some(origin) = locate(h, l, at)
        && gates.contains_key(&key(origin).as_str().into())
    {
        step_in(h, l, p, origin);
        return;
    }
    if t % 15 == 0 {
        for gate in gates.values() {
            if let Tag::IntArray(v) = gate
                && let Ok(base) = <[i32; 3]>::try_from(v.as_slice())
            {
                let c = centre(base);
                if (c[0] - pos[0]).abs() < 14.
                    && (c[2] - pos[2]).abs() < 14.
                    && (c[1] - pos[1]).abs() < 12.
                    && check(base, |q| read(h, l, q))
                {
                    spark(h, l, 0, c, 0.52, 12);
                }
            }
        }
    }
    if p.may_build(h) != Some(true) {
        return;
    }
    let Some(items) = l.entities_in(h, pos.map(|a| a - 7.), pos.map(|a| a + 7.)) else {
        return;
    };
    for id in items {
        let Some(it) = h.item_entity(id) else {
            continue;
        };
        if it.owner(h) != Some(p.entity()) || it.target(h).is_some() {
            continue;
        }
        let Some(s) = it.stack(h) else { continue };
        if s.item().id(h) != "minecraft:diamond" {
            continue;
        }
        let Some(base) = id
            .position(h)
            .map(|p| p.map(|v| v.floor() as i32))
            .and_then(|at| {
                // A floating item may straddle the water surface.
                matches!(
                    read(h, l, at).as_str(),
                    "minecraft:water" | "minecraft:air" | "minecraft:cave_air"
                )
                .then(|| locate(h, l, at))
                .flatten()
            })
        else {
            continue;
        };
        let k = key(base).as_str().into();
        if gates.contains_key(&k) || !edges(base).any(|q| safe(h, l, q)) {
            continue;
        }
        gates.insert(k, Tag::IntArray(base.to_vec()));
        let place = ItemPlace::ItemEntity { id: id.id() };
        if h.transaction(|h, tx| {
            if place.extract(h, tx, &ItemResource::of(&s), 1) != 1 {
                return Err(());
            }
            GATES.set(h, Holder::Level, gates).map_err(|_| ())
        })
        .is_ok()
        {
            spark(h, l, 0, centre(base), 0.7, 64);
            l.strike_lightning(h, centre(base), true);
            p.entity()
                .play_sound(h, "minecraft:block.end_portal.spawn", 0.5, 1.3);
            let _ = p.tell(h, Text::literal("Проход открыт для всех. Войди в воду."));
        }
        break;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn water_cells_resolve_one_origin() {
        let a = [-3, 60, 8];
        for dx in 0..=1 {
            for dz in 0..=1 {
                let matches: Vec<_> = candidates([a[0] + dx, 60, a[2] + dz])
                    .into_iter()
                    .filter(|q| {
                        check(*q, |[x, y, z]| {
                            if (-3..=-2).contains(&x) && (8..=9).contains(&z) {
                                "minecraft:water"
                            } else if y == 60 {
                                "minecraft:dirt"
                            } else {
                                "minecraft:dandelion"
                            }
                            .into()
                        })
                    })
                    .collect();
                assert_eq!(matches, [a]);
            }
        }
    }
    #[test]
    fn key_separates_height_and_sign() {
        assert_ne!(key([-1, 64, 3]), key([1, 64, 3]));
        assert_ne!(key([1, 64, 3]), key([1, 63, 3]));
    }
}

#[test]
fn obstructed_rim_uses_only_a_safe_flower() {
    let base = [-14, 67, -6];
    let west = [-15, 68, -6];
    let far = [-12, 68, -4];
    assert_eq!(return_spot(base, west, |_| true), Some(west));
    assert_eq!(return_spot(base, west, |q| q == far), Some(far));
    let mut visited = std::collections::BTreeSet::new();
    assert_eq!(
        return_spot(base, west, |q| {
            assert!(visited.insert(q));
            false
        }),
        None
    );
    assert_eq!(visited.len(), 12);
    assert!(!visited.contains(&[-14, 68, -6]));
}
