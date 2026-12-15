//! Chunk-local pieces. The base terrain stops at the foundation, so voids below
//! ground need no excavation pass and never overwrite player blocks.
use super::atlas::Site;
use super::forest::{hash, idx, maze};
pub const STONE: usize = 21;
pub const MARK: usize = 22;
pub const ICE: usize = 23;
pub const SNOW: usize = 24;
pub const BASALT: usize = 25;
pub const HOT: usize = 26;
pub const RED: usize = 27;
pub const STEM: usize = 28;
pub const WHITE: usize = 29;
pub const GLASS: usize = 30;
pub const IRON: usize = 31;
pub const BROWN: usize = 32;
pub const BRICK: usize = 33;
pub const PLANK: usize = 34;
pub const DARK: usize = 35;
pub const VIOLET: usize = 36;
pub const TEAL: usize = 37;
pub const THORN: usize = 38;
pub const BLUE: usize = 39;
pub const GREEN: usize = 40;
pub const COPPER: usize = 41;
pub const ROOT: usize = 42;
pub const CRYSTAL: usize = 43;
pub const ORE: usize = 44;
pub const BEAN: usize = 45;
pub const MOSS: usize = 46;
pub fn palette(n: usize) -> (usize, usize) {
    match n {
        0 => (TEAL, GREEN),
        1 => (STONE, VIOLET),
        2 => (9, RED),
        3 => (BASALT, HOT),
        4 => (12, COPPER),
        5 => (DARK, BRICK),
        6 => (SNOW, ICE),
        7 => (ICE, BLUE),
        8 => (STONE, CRYSTAL),
        9 => (5, PLANK),
        10 => (WHITE, VIOLET),
        15 => (STEM, RED),
        _ => (20, 9),
    }
}
pub fn base(s: Site, x: i32, z: i32) -> i32 {
    let (dx, dz) = (x - s.x, z - s.z);
    if s.floor() >= s.surface() {
        return s.surface();
    }
    if dx.abs() <= 14 && dz.abs() <= 14 {
        return s.floor();
    }
    if dz.abs() <= 1 && (-26..-14).contains(&dx) {
        return s.floor() - dx - 14;
    }
    s.surface()
}
pub fn column(s: Site, x: i32, z: i32, seed: i64, r: u64, mut put: impl FnMut(i32, usize)) {
    let (a, b) = (x - s.x, z - s.z);
    let d = a.abs().max(b.abs());
    let radius = a * a + b * b;
    let (stone, trim) = palette(s.n);
    let y = s.surface();
    let f = s.floor();
    let gate = a < 0 && b.abs() <= 1;
    let tower = matches!(s.n, 1 | 5 | 7 | 15);
    let inside = d <= 14;
    if d == 0 {
        put(f, trim);
        put(f + 1, MARK);
    }
    if inside && (s.n <= 10 || tower) {
        put(
            f,
            if d == 0 {
                trim
            } else if d == 10 || d == 14 {
                stone
            } else if a % 5 == 0 && b % 5 == 0 {
                10
            } else if (a + b).rem_euclid(3) == 0 {
                20
            } else {
                9
            },
        );
    }
    if y > f && inside {
        for h in f + 7..=y {
            put(
                h,
                if h == y {
                    8
                } else if h == f + 7 && a % 4 == 0 && b % 4 == 0 {
                    19
                } else {
                    stone
                },
            );
        }
        if d == 14 && !gate {
            for h in f + 1..=f + 6 {
                put(h, stone);
            }
        }
        if s.n == 2 && matches!(d, 6 | 9 | 12) {
            // The ring openings alternate between opposite quadrants. Each
            // corridor is a complete loop with a two-block-wide clear path.
            let roll = hash(seed, s.x, s.z);
            let ring = (12 - d) / 3;
            let turn = ((roll >> ring) & 1) as i32;
            let exit = match ring {
                0 => 1 + turn,
                1 => 3 + turn,
                _ => 1 + turn,
            };
            let offset = ((roll >> (8 + ring * 4)) % 7) as i32 - 3;
            let (normal, tangent) = match exit % 4 {
                0 => (-a, b),
                1 => (b, a),
                2 => (a, b),
                _ => (-b, a),
            };
            if normal != d || !(offset..offset + 2).contains(&tangent) {
                for h in 1..=6 {
                    let block = if h == 4 && (a + b).rem_euclid(5) == 0 {
                        19
                    } else if h == 1 || h == 6 {
                        9
                    } else if ring == 1 {
                        BROWN
                    } else {
                        RED
                    };
                    put(f + h, block);
                }
            } else {
                put(f + 5, STEM);
                put(f + 6, 19);
            }
        }
        if s.n == 4 && a.abs() % 6 == 0 && b.abs() % 6 == 0 && a != 0 && b != 0 {
            for h in f + 1..=f + 6 {
                put(h, if h == 3 + f { 10 } else { IRON });
            }
        }
        if s.n == 8 && a.abs() > 5 && b.abs() > 5 && r.is_multiple_of(9) {
            for i in 1..=3 {
                put(f + i, CRYSTAL);
            }
        }
    }
    if tower && inside {
        // A broad stair against the south wall. Step up to the open roof.
        let height = f - y;
        if d == 14 {
            for h in y + 1..=f + 2 {
                if (gate && h <= y + 4) || (h > f && h == f + 2 && (a + b) % 2 == 0) {
                    continue;
                }
                let window = h < f && (h - y) % 5 == 3 && (a + b).rem_euclid(4) == 1;
                put(
                    h,
                    if window {
                        GLASS
                    } else if (h - y) % 5 == 0 {
                        trim
                    } else {
                        stone
                    },
                );
            }
        } else {
            put(y, stone);
            if (10..=12).contains(&b) && a >= -12 && a <= height - 12 {
                let top = y + a + 12;
                for h in y + 1..=top {
                    put(h, if h == top { trim } else { stone });
                }
                // The floor must not block the upper steps.
                if top < f && top >= f - 3 {
                    put(f, 47);
                }
            }
            if (-10..=6).contains(&b) && (a.abs() == 9 || b == -10) && a % 3 != 0 {
                for h in y + 1..f {
                    put(h, if h % 6 == 0 { 19 } else { stone });
                }
            }
        }
        if a.abs() == 14 && b.abs() == 14 {
            for h in f + 1..=f + 6 {
                put(h, if h == f + 6 { 10 } else { trim });
            }
        }
        if s.n == 15 && radius <= 170 {
            put(
                f + 8 - radius / 45,
                if r.is_multiple_of(7) { WHITE } else { RED },
            );
        }
    } else if matches!(s.n, 0 | 10) && d <= 18 {
        let wall = if s.n == 10 { 17 } else { 14 };
        if d == wall && !gate {
            for h in 1..=if s.n == 10 { 10 } else { 4 } {
                put(y + h, if h % 4 == 0 { trim } else { stone });
            }
            if (a + b) % 2 == 0 {
                put(y + if s.n == 10 { 11 } else { 5 }, stone);
            }
        }
        if (a.abs() - wall).abs() <= 1 && (b.abs() - wall).abs() <= 1 {
            let h = if s.n == 10 { 17 } else { 7 };
            for j in 1..=h {
                put(y + j, if j == h { 10 } else { trim });
            }
        }
        if s.n == 0 && a.abs() == 9 && b.abs() == 9 {
            for h in 1..=4 {
                put(y + h, if h == 4 { 10 } else { 9 });
            }
        }
        if s.n == 10 && a.abs() == 12 && b.abs() <= 10 && b % 5 == 0 {
            for h in 1..=12 {
                put(y + h, WHITE);
            }
        }
    } else if matches!(s.n, 3 | 6) && radius < 256 {
        let high = if s.n == 6 { 12 } else { 9 };
        let height = (high - (radius / 24)).max(4);
        if radius > 185 && !gate {
            for h in 1..=height {
                put(y + h, if h % 4 == 0 { trim } else { stone });
            }
        }
        if s.n == 6 || radius > 92 {
            for h in height..=height + 2 {
                put(y + h, if h == height { trim } else { stone });
            }
        }
        if s.n == 3 && radius > 135 && radius < 161 && !gate {
            put(y, HOT);
        }
    } else if s.n == 9 && d <= 12 {
        put(f, PLANK);
        if d == 12 && !gate {
            for h in 1..=9 {
                put(f + h, if h % 4 == 0 { GLASS } else { 5 });
            }
        }
        put(f + 10 + (12 - a.abs()) / 2, ROOT);
        if d == 0 {
            put(y + 1, BEAN);
        }
    } else if matches!(s.n, 11..=13) {
        let size = 7 + (s.n as i32 - 11) * 4;
        if radius <= size * size {
            let cap = ((size * size - radius) as f64).sqrt().ceil() as i32;
            if !(gate && cap <= 6) {
                for h in cap..=cap + 2 {
                    put(
                        y + h,
                        if h == cap + 2 {
                            3
                        } else if r % 11 == 1 {
                            ORE
                        } else {
                            1
                        },
                    );
                }
            }
            if r.is_multiple_of(8) && cap >= 7 {
                for h in cap - 3..cap {
                    put(y + h, if h == cap - 3 { CRYSTAL } else { STONE });
                }
            }
        }
    } else if s.n == 14 {
        if (47..=60).contains(&radius) {
            put(y, 4);
        }
        if a.abs() == 6 && b.abs() == 6 {
            for h in 1..=5 {
                put(y + h, if h == 5 { 19 } else { MOSS });
            }
        }
    } else if matches!(s.n, 16 | 17) {
        let h = if s.n == 16 { 23 } else { 14 };
        if (14..=24).contains(&radius) {
            for j in 1..=h {
                if !(gate && j <= 4) {
                    put(y + j, 5);
                }
            }
        }
        if (9..=84).contains(&radius) {
            for j in h..h + 4 {
                put(y + j, if s.n == 16 { 6 } else { 7 });
            }
        }
    } else if s.n == 18 && a.abs() < 11 && b.abs() <= 3 {
        if b.abs() == 3 {
            for j in 1..=6 {
                put(y + j, 5);
            }
        }
        put(y + 6, 5);
        put(y + 7, 8);
    } else if s.n == 19 {
        if b.abs() <= 4 && (a.abs() - 6).abs() <= 3 {
            put(y + 4 - (a.abs() - 6).abs(), if a < 0 { RED } else { WHITE });
        }
        if d == 2 && a.abs() == 2 && b.abs() == 2 {
            put(y + 1, 5);
            put(y + 2, 19);
        }
    } else if s.n == 20 && d <= 10 && !maze(seed ^ i64::from(s.x))[idx(a + 10, b + 10)] {
        for j in 1..=3 {
            put(y + j, if j == 3 { 14 } else { 8 });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};
    #[test]
    fn routes_reach_all_altars() {
        for (n, seed) in (0..21)
            .map(|n| (n, 12))
            .chain((-32..32).map(|seed| (2, seed)))
        {
            let s = super::super::atlas::closest(n, 0, 0);
            let mut vox = vec![[false; 160]; 53 * 53];
            let index = |x: i32, z: i32| ((x + 26) * 53 + z + 26) as usize;
            for a in -26..=26 {
                for b in -26..=26 {
                    let line = &mut vox[index(a, b)];
                    let (x, z) = (s.x + a, s.z + b);
                    line[..=base(s, x, z) as usize].fill(true);
                    column(s, x, z, seed, hash(seed, x, z), |h, i| {
                        line[h as usize] = i != 47
                    });
                }
            }
            let mut q = VecDeque::from([if n == 9 {
                [2, s.floor() + 1, 0]
            } else {
                [-26, s.surface() + 1, 0]
            }]);
            let mut visited = HashSet::new();
            let mut reached = false;
            while let Some([a, y, b]) = q.pop_front() {
                if !visited.insert([a, y, b]) {
                    continue;
                }
                if a.abs() + b.abs() <= 1 && y == s.floor() + 1 {
                    reached = true;
                    break;
                }
                for (dx, dz) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                    let (x, z) = (a + dx, b + dz);
                    if x.abs() > 26 || z.abs() > 26 {
                        continue;
                    }
                    for t in (y - 1)..=y + 1 {
                        let line = &vox[index(x, z)];
                        if line[(t - 1) as usize]
                            && !line[t as usize]
                            && !line[(t + 1) as usize]
                            && (t <= y || !vox[index(a, b)][(y + 2) as usize])
                        {
                            q.push_back([x, t, z]);
                        }
                    }
                }
            }
            assert!(reached, "{}", s.title());
        }
    }
}
