//! The world is sampled in world coordinates, including the edges of crowns and ruins.
use super::{atlas, ruins::*};
use mod_api::{BiomeSource, BlockKey, ChunkAccess, ChunkGenerator, DimensionSettings, Registrar};

pub const LEVEL: &str = "twilight_horizon:forest";
pub const HUB: [i32; 3] = [8, 65, 8];
pub const PRIZE: [i32; 3] = [72, 65, 8];
const WIDTH: i32 = 21;
const MID: i32 = WIDTH / 2;
const CELLS: usize = (WIDTH * WIDTH) as usize;
const NAMES: [&str; 56] = [
    "bedrock",
    "stone",
    "dirt",
    "grass_block",
    "water",
    "dark_oak_log",
    "dark_oak_leaves",
    "azalea_leaves",
    "moss_block",
    "mossy_stone_bricks",
    "sea_lantern",
    "amethyst_block",
    "polished_deepslate",
    "chiseled_stone_bricks",
    "flowering_azalea_leaves",
    "fern",
    "lily_of_the_valley",
    "brown_mushroom",
    "podzol",
    "shroomlight",
    "mossy_cobblestone",
    "stone_bricks",
    "lodestone",
    "packed_ice",
    "snow_block",
    "basalt",
    "magma_block",
    "red_mushroom_block",
    "mushroom_stem",
    "quartz_block",
    "tinted_glass",
    "iron_bars",
    "brown_mushroom_block",
    "nether_bricks",
    "spruce_planks",
    "blackstone",
    "purple_terracotta",
    "prismarine",
    "dark_prismarine",
    "blue_ice",
    "green_terracotta",
    "cut_copper",
    "stripped_dark_oak_log",
    "amethyst_block",
    "iron_ore",
    "lime_concrete",
    "mossy_cobblestone",
    "air",
    "twilight_horizon:time_log",
    "twilight_horizon:mine_log",
    "twilight_horizon:change_log",
    "twilight_horizon:order_log",
    "twilight_horizon:time_heart",
    "twilight_horizon:mine_heart",
    "twilight_horizon:change_heart",
    "twilight_horizon:order_heart",
];
struct Woods([BlockKey; NAMES.len()]);
struct Regions;
pub fn install(r: &mut dyn Registrar) {
    let keys = NAMES.map(|n| {
        if n.contains(':') {
            r.block_key(n)
        } else {
            r.block_key(&format!("minecraft:{n}"))
        }
    });
    r.register_chunk_generator("canopy", Woods(keys));
    r.register_biome_source("groves", Regions);
    r.register_dimension(
        "forest",
        DimensionSettings {
            generator: "twilight_horizon:canopy".into(),
            mod_biome_source: Some("twilight_horizon:groves".into()),
            biome: "minecraft:dark_forest".into(),
            min_y: 0,
            height: 160,
            logical_height: 160,
            has_fixed_time: true,
            day_cycle: "none".into(),
            ambient_light: 0.14,
            sky_light_level: 6.,
            sky_color: Some("#453769".into()),
            fog_color: Some("#8179a5".into()),
            cloud_height: Some(110.),
            bed_can_sleep: "never".into(),
            bed_can_set_spawn: "never".into(),
            straw_bed_can_sleep: "never".into(),
            straw_bed_can_set_spawn: "never".into(),
            ..Default::default()
        },
    );
}
pub(super) fn hash(seed: i64, x: i32, z: i32) -> u64 {
    let mut v = (seed as u64)
        ^ (x as u64).wrapping_mul(0x9e3779b97f4a7c15)
        ^ (z as u64).wrapping_mul(0xd1b54a32d192ed03);
    v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
    v ^ (v >> 31)
}
fn region(seed: i64, x: i32, z: i32) -> u16 {
    atlas::zone(seed, x, 64, z)
}
impl BiomeSource for Regions {
    fn possible_biomes(&self) -> Vec<String> {
        [
            "forest",
            "dark_forest",
            "birch_forest",
            "plains",
            "savanna",
            "river",
            "ocean",
            "mushroom_fields",
            "old_growth_birch_forest",
            "flower_forest",
            "pale_garden",
            "swamp",
            "mangrove_swamp",
            "old_growth_spruce_taiga",
            "old_growth_pine_taiga",
            "snowy_taiga",
            "ice_spikes",
            "windswept_hills",
            "dripstone_caves",
            "badlands",
            "stony_peaks",
            "lush_caves",
        ]
        .map(|s| format!("minecraft:{s}"))
        .to_vec()
    }
    fn noise_biome(&self, [x, y, z]: [i32; 3], seed: i64) -> u16 {
        atlas::zone(seed, x * 4, y * 4, z * 4)
    }
}
pub(super) fn idx(x: i32, z: i32) -> usize {
    (x + WIDTH * z) as usize
}
pub(super) fn maze(seed: i64) -> [bool; CELLS] {
    // A randomized depth-first walk connects every odd cell. Only the west gate opens.
    let mut passages = [false; CELLS];
    let mut stack = vec![(1, 9)];
    passages[idx(0, 9)] = true;
    passages[idx(1, 9)] = true;
    while let Some(&(x, z)) = stack.last() {
        let start = (hash(seed, x, z) % 4) as usize;
        let next = (0..4)
            .map(|d| [(1, 0), (-1, 0), (0, 1), (0, -1)][(d + start) % 4])
            .find(|(dx, dz)| {
                let (a, b) = (x + dx * 2, z + dz * 2);
                (1..WIDTH - 1).contains(&a) && (1..WIDTH - 1).contains(&b) && !passages[idx(a, b)]
            });
        if let Some((dx, dz)) = next {
            passages[idx(x + dx, z + dz)] = true;
            passages[idx(x + dx * 2, z + dz * 2)] = true;
            stack.push((x + dx * 2, z + dz * 2));
        } else {
            stack.pop();
        }
    }
    for x in 9..=11 {
        for z in 9..=11 {
            passages[idx(x, z)] = true;
        }
    }
    passages
}
pub(super) fn ground(seed: i64, x: i32, z: i32) -> i32 {
    let d = (x - 8)
        .abs()
        .max((z - 8).abs())
        .min((x - 72).abs().max((z - 8).abs()) - 5);
    let weight = ((d - 7).min(if (8..=72).contains(&x) {
        (z - 8).abs() - 2
    } else {
        20
    }))
    .clamp(0, 14) as f64
        / 14.;
    let phase = (seed & 1023) as f64;
    let normal = 64
        + (weight
            * ((x as f64 * 0.08 + phase).sin() * 3.5
                + (z as f64 * 0.105 - phase).cos() * 3.2
                + ((x - z) as f64 * 0.036).sin() * 3.))
            .round() as i32;
    let site = atlas::nearest(x, z);
    let dist = site.distance(x, z);
    if dist <= 26 {
        return base(site, x, z);
    }
    let kind = region(seed, x, z);
    let wild = match kind {
        5 => 58,
        6 => 55 + normal.rem_euclid(5),
        11 => normal.min(62),
        16 => normal + 6,
        17 => normal + 12,
        19 | 20 => normal + 18,
        _ => normal,
    };
    let reach = (dist - 26).min(20);
    site.surface() + (wild - site.surface()) * reach / 20
}
fn reserved(x: i32, z: i32) -> bool {
    atlas::nearest(x, z).distance(x, z) <= 26
        || ((0..=80).contains(&x) && (z - 8).abs() <= 3)
        || ((x - 8).abs().max((z - 8).abs()) <= 7)
        || ((x - 72).abs().max((z - 8).abs()) <= 12)
}
fn build(seed: i64, x0: i32, z0: i32, mut put: impl FnMut([i32; 3], usize)) {
    let map = if x0 <= 82 && x0 + 15 >= 62 && z0 <= 18 && z0 + 15 >= -2 {
        Some(maze(seed))
    } else {
        None
    };
    for x in x0..x0 + 16 {
        for z in z0..z0 + 16 {
            let y = ground(seed, x, z);
            let r = hash(seed, x, z);
            let mut set = |h, i| put([x, h, z], i);
            set(0, 0);
            let site = atlas::nearest(x, z);
            let near = site.distance(x, z) <= 26;
            let tunnel = !near
                && (((x as f64 * 0.13).sin() * 7. + (z as f64 * 0.08).sin() * 6.).abs() < 2.4
                    || ((x + z).rem_euclid(157) < 4));
            let depth = 29 + ((x as f64 * 0.07).cos() * 3.) as i32;
            for h in 1..y - 3 {
                if tunnel && (depth..depth + 5).contains(&h) {
                    continue;
                }
                set(
                    h,
                    if tunnel && h == depth - 1 && r % 8 == 1 {
                        ORE
                    } else if tunnel && h == depth + 5 && r % 13 == 2 {
                        19
                    } else {
                        1
                    },
                );
            }
            for h in y - 3..y {
                set(h, 2);
            }
            let kind = region(seed, x, z);
            let surface = match kind {
                15 => SNOW,
                16 => {
                    if r % 7 == 1 {
                        BLUE
                    } else {
                        ICE
                    }
                }
                7 | 8 => 18,
                12 => BASALT,
                13 | 14 => 18,
                17 => STONE,
                19 => THORN,
                20 => WHITE,
                _ if y < 60 => 2,
                _ => 3,
            };
            set(y, surface);
            if near {
                column(site, x, z, seed, r, set);
                continue;
            }
            for h in y + 1..=60 {
                set(h, if kind == 16 { ICE } else { 4 });
            }
            if kind == 19 && r.is_multiple_of(3) {
                for j in 1..=(r % 5 + 1) as i32 {
                    set(y + j, THORN);
                }
            }
            if kind == 12 && r.is_multiple_of(11) {
                set(y, HOT);
            }
            if kind == 2 && r.is_multiple_of(23) {
                set(y + 1, 19);
            }
            if kind == 9 && r.is_multiple_of(17) {
                set(y + 1, CRYSTAL);
            }
            let (a, b) = (x - 72 + MID, z - 8 + MID);
            if let Some(m) = &map
                && (0..WIDTH).contains(&a)
                && (0..WIDTH).contains(&b)
            {
                set(64, if (a + b) % 2 == 0 { 9 } else { 20 });
                if !m[idx(a, b)] {
                    let pillar = a % 5 == 0 && b % 5 == 0;
                    for h in 65..=68 {
                        set(
                            h,
                            if pillar {
                                9
                            } else if h == 68 {
                                14
                            } else {
                                8
                            },
                        );
                    }
                    if pillar {
                        set(69, 10);
                    }
                } else if [a, b] == [MID, MID] {
                    set(65, 13);
                    set(66, 19);
                }
            } else if x == 8 && (z - 8).abs() <= 2 {
                set(64, 12);
                if (z - 8).abs() == 2 {
                    for h in 65..69 {
                        set(h, if h == 67 { 10 } else { 12 });
                    }
                }
                set(69, 11);
                if z == 8 {
                    set(64, 11);
                }
            } else if (8..62).contains(&x) && (z - 8).abs() <= 1 {
                set(
                    64,
                    if x % 6 == 0 && z == 8 {
                        10
                    } else if r.is_multiple_of(3) {
                        20
                    } else {
                        9
                    },
                );
            } else if !reserved(x, z) && y >= 61 && matches!(kind,0..=4|7..=11|13..=14) {
                match r % 31 {
                    0 => set(y + 1, 17),
                    1..=4 => set(y + 1, 15),
                    5..=7 if kind == 1 => set(y + 1, 16),
                    _ => (),
                }
            }
        }
    }
    // Sample adjacent cells too. Every chunk writes only its own slice.
    for cx in (x0 - 9).div_euclid(13)..=(x0 + 24).div_euclid(13) {
        for cz in (z0 - 9).div_euclid(13)..=(z0 + 24).div_euclid(13) {
            let r = hash(seed ^ 37, cx, cz);
            let x = cx * 13 + 3 + (r % 7) as i32;
            let z = cz * 13 + 3 + ((r >> 4) % 7) as i32;
            let y = ground(seed, x, z);
            if reserved(x, z) || y <= 60 {
                continue;
            }
            let kind = region(seed, x, z);
            if matches!(kind, 3 | 5 | 6 | 16 | 19 | 20)
                || matches!(kind, 4 | 17) && !r.is_multiple_of(4)
            {
                continue;
            }
            let fungus = matches!(kind, 7 | 8);
            let tall = !fungus && (r.is_multiple_of(4) || matches!(kind, 1 | 13 | 14));
            let top = y + if tall { 22 } else { 9 } + ((r >> 8) % 7) as i32;
            let magic =
                (!tall && !fungus && (r >> 12).is_multiple_of(if kind == 9 { 3 } else { 11 }))
                    .then_some(((r >> 24) % 4) as usize);
            let radius = if tall {
                8
            } else if fungus {
                4
            } else {
                5
            };
            for a in (x - radius).max(x0)..=(x + radius).min(x0 + 15) {
                for b in (z - radius).max(z0)..=(z + radius).min(z0 + 15) {
                    let (dx, dz) = ((a - x).abs(), (b - z).abs());
                    let dist = dx * dx + dz * dz;
                    if dist > radius * radius || reserved(a, b) {
                        continue;
                    }
                    let base = ground(seed, a, b);
                    if fungus {
                        if dist == 0 {
                            for h in base + 1..top {
                                put([a, h, b], STEM);
                            }
                        }
                        put(
                            [a, top - i32::from(dist > 9), b],
                            if kind == 8 { RED } else { BROWN },
                        );
                        continue;
                    }
                    if dx.max(dz) <= i32::from(tall) && base >= 60 {
                        for h in base + 1..=top {
                            let wood = if let Some(i) = magic {
                                if h == base + 2 { 52 + i } else { 48 + i }
                            } else if kind == 10 {
                                ROOT
                            } else {
                                5
                            };
                            put([a, h, b], wood);
                        }
                    } else if dist < 10 && (dx == 0 || dz == 0) {
                        put([a, top - 3, b], if dist == 9 { 19 } else { 5 });
                    }
                    for h in top - 2..=top + 4 {
                        if h > base
                            && dist + (h - top).pow(2) * 3 <= radius * radius + 2
                            && !(dx.max(dz) <= i32::from(tall) && h <= top)
                        {
                            put(
                                [a, h, b],
                                match kind {
                                    9 if hash(seed ^ 72, a, b).is_multiple_of(5) => 14,
                                    9 => 7,
                                    15 if h >= top + 2 => SNOW,
                                    10 => ROOT,
                                    _ => 6,
                                },
                            );
                        }
                    }
                }
            }
        }
    }
}
impl ChunkGenerator for Woods {
    fn build_terrain(&self, c: &mut dyn ChunkAccess) {
        let palette = std::array::from_fn::<_, { NAMES.len() }, _>(|i| {
            if matches!(i, 6 | 7 | 14) {
                c.state_with(self.0[i], &[("persistent", "true")])
            } else {
                c.state(self.0[i])
            }
        });
        build(c.seed(), c.pos().x * 16, c.pos().z * 16, |p, i| {
            c.set_block(p, palette[i]);
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connected() {
        for seed in -128..128 {
            let m = maze(seed);
            let mut seen = [false; CELLS];
            let mut queue = vec![(0, 9)];
            while let Some((x, z)) = queue.pop() {
                if !(0..WIDTH).contains(&x) || !(0..WIDTH).contains(&z) {
                    continue;
                }
                let i = idx(x, z);
                if !m[i] || seen[i] {
                    continue;
                }
                seen[i] = true;
                queue.extend([(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)]);
            }
            assert_eq!(seen, m);
            assert!(seen[idx(9, 10)]);
        }
        assert_ne!(maze(9), maze(91));
    }
    #[test]
    fn terrain_bounds_and_path() {
        for seed in [i64::MAX, i64::MIN, 0, 981] {
            for x0 in [-29999984, -16, 0, 16, 32, 48, 64, 80, 29999968] {
                let mut stone = 0;
                build(seed, x0, 0, |[x, y, z], i| {
                    assert!(
                        (x0..x0 + 16).contains(&x) && (0..16).contains(&z) && (0..160).contains(&y)
                    );
                    assert!(i < NAMES.len());
                    if (8..=62).contains(&x) && z == 7 && y > 64 && y <= 66 {
                        panic!("blocked corridor");
                    }
                    if [x, y, z] == PRIZE {
                        assert_eq!(NAMES[i], "chiseled_stone_bricks");
                        stone += 1;
                    }
                    if [x, y, z] == HUB || [x, y, z] == [8, 66, 8] {
                        panic!("blocked arrival");
                    }
                });
                assert_eq!(stone, i32::from(x0 == 64));
            }
        }
    }
    #[test]
    fn stable_generation() {
        let sample = |s| {
            let mut b = Vec::new();
            build(s, -48, -32, |p, k| b.push((p, k)));
            b
        };
        assert_eq!(sample(-12), sample(-12));
        assert_ne!(sample(-12), sample(52));
    }
}
#[cfg(test)]
mod terrain_integration {
    use super::*;
    #[test]
    fn actual_chunks_keep_every_altar_and_platform() {
        for seed in [42, i64::MIN] {
            for i in 0..21 {
                let s = atlas::closest(i, 0, 0);
                let mut mark = None;
                let mut pad = None;
                let mut stand = None;
                let mut gap = [47; 2];
                build(seed, s.x - 8, s.z - 8, |p, k| {
                    if p == s.altar() {
                        mark = Some(k);
                    }
                    if p == [s.x, s.surface() + 1, s.z] {
                        pad = Some(k);
                    }
                    if p == [s.x + 2, s.floor(), s.z] {
                        stand = Some(k);
                    }
                    for j in [1, 2] {
                        if p == [s.x + 2, s.floor() + j, s.z] {
                            gap[j as usize - 1] = k;
                        }
                    }
                });
                assert_eq!(mark, Some(MARK), "{}", s.title());
                if i == 9 {
                    assert_eq!(pad, Some(BEAN));
                    assert_eq!(stand, Some(PLANK));
                    assert_eq!(gap, [47; 2]);
                }
            }
        }
    }
}
