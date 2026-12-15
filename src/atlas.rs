//! Shared by terrain, the expedition map, progression and server-side altar validation.
use super::Pos;
pub const PERIOD: i32 = 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    pub n: usize,
    pub x: i32,
    pub z: i32,
}
pub const NAMES: [&str; 21] = [
    "Змеиный двор",
    "Башня зеркал",
    "Грибной лабиринт",
    "Огненное логово",
    "Крепость рыцарей",
    "Тёмная башня",
    "Снежная пещера",
    "Ледяной дворец",
    "Пещера троллей",
    "Облачный дом",
    "Замок плато",
    "Малый полый холм",
    "Средний полый холм",
    "Большой полый холм",
    "Роща желаний",
    "Грибная башня",
    "Полое дерево",
    "Болотное дерево",
    "Упавший ствол",
    "Лагерь",
    "Живая изгородь",
];
// Grid coordinates in multiples of 64, surface, altar floor, regional palette.
const PLAN: [(i32, i32, i32, i32, u16); 21] = [
    (4, 0, 64, 64, 3),
    (6, -3, 66, 82, 9),
    (3, 4, 62, 50, 11),
    (6, 6, 64, 64, 12),
    (-3, 3, 65, 53, 13),
    (-6, 5, 66, 90, 14),
    (-3, -3, 69, 69, 15),
    (-6, -5, 72, 88, 16),
    (0, -6, 82, 70, 17),
    (2, -6, 81, 113, 17),
    (5, -6, 89, 89, 20),
    (0, 3, 66, 66, 0),
    (-5, 0, 65, 65, 1),
    (6, 2, 64, 64, 10),
    (0, -3, 66, 66, 2),
    (-2, 6, 66, 78, 8),
    (3, -2, 64, 64, 1),
    (1, 5, 62, 62, 11),
    (-6, -2, 65, 65, 4),
    (2, 2, 64, 64, 3),
    (-2, 0, 64, 64, 7),
];
pub const ZONES: [&str; 22] = [
    "Сумеречный лес",
    "Чаща",
    "Лес светлячков",
    "Поляна",
    "Дубовая саванна",
    "Ручей",
    "Озеро",
    "Грибной лес",
    "Грибная чаща",
    "Зачарованный лес",
    "Призрачный лес",
    "Болото",
    "Огненное болото",
    "Тёмный лес",
    "Сердце тёмного леса",
    "Снежный лес",
    "Ледник",
    "Нагорье",
    "Недра нагорья",
    "Колючие заросли",
    "Последнее плато",
    "Подземелье",
];
pub fn closest(n: usize, x: i32, z: i32) -> Site {
    let (a, b, ..) = PLAN[n];
    let axis = |v: i32, u: i32| {
        let c = 8 + u * 64;
        c + (v - c + PERIOD / 2).div_euclid(PERIOD) * PERIOD
    };
    Site {
        n,
        x: axis(x, a),
        z: axis(z, b),
    }
}
impl Site {
    pub fn floor(self) -> i32 {
        PLAN[self.n].3
    }
    pub fn surface(self) -> i32 {
        PLAN[self.n].2
    }
    pub fn altar(self) -> Pos {
        [self.x, self.floor() + 1, self.z]
    }
    pub fn distance(self, x: i32, z: i32) -> i32 {
        (self.x - x).abs().max((self.z - z).abs())
    }
    pub fn zone(self) -> u16 {
        PLAN[self.n].4
    }
    pub fn title(self) -> &'static str {
        NAMES[self.n]
    }
    pub fn info(self) -> String {
        let [x, y, z] = self.altar();
        format!("{}  {x} {y} {z}", self.title())
    }
}
pub fn nearest(x: i32, z: i32) -> Site {
    (0..PLAN.len())
        .map(|i| closest(i, x, z))
        .min_by_key(|s| s.distance(x, z))
        .unwrap()
}
pub fn at([x, y, z]: Pos) -> Option<Site> {
    let site = nearest(x, z);
    (site.altar() == [x, y, z]).then_some(site)
}
pub fn zone(seed: i64, x: i32, y: i32, z: i32) -> u16 {
    let site = nearest(x, z);
    let d = site.distance(x, z);
    if y < 43 {
        return if site.zone() == 17 { 18 } else { 21 };
    }
    if site.n == 10 && (32..=61).contains(&d) {
        return 19;
    }
    if d <= 48 {
        return site.zone();
    }
    if x.abs().max(z.abs()) < 90 {
        return 0;
    }
    let h = super::forest::hash(seed ^ 871, x.div_euclid(80), z.div_euclid(80));
    let bend = (z as f64 * 0.033 + (seed & 63) as f64).sin() * 16.;
    if (x + bend as i32).rem_euclid(192) < 9 {
        return 5;
    }
    [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 13, 15, 17][(h % 14) as usize]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_replicas() {
        for i in 0..21 {
            for x in [-5000, 0, 5010] {
                let a = closest(i, x, -x);
                assert_eq!(at(a.altar()), Some(a));
                assert!(a.distance(x, -x) <= 512);
                assert_eq!(zone(0, a.x, 64, a.z), a.zone());
                for j in 0..21 {
                    if j != i {
                        assert!(closest(j, a.x, a.z).distance(a.x, a.z) >= 128);
                    }
                }
            }
        }
    }
    #[test]
    fn all_regions() {
        let mut mask = 0;
        for x in (-1024..1024).step_by(7) {
            for z in (-1024..1024).step_by(13) {
                for y in [30, 64] {
                    mask |= 1 << zone(172, x, y, z);
                }
            }
        }
        assert_eq!(mask, (1 << ZONES.len()) - 1);
    }
}
