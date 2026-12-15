//! Material, proportions and animation are authored here in model texels.
use super::catalog::{FAUNA, IDS, SKINS, SPRITES};
use mod_api::{
    BlockEntityDrawContext as Draw, CubeFace, EntityRenderState, EntityRenderer,
    RegisterEntityRenderersEvent,
};
use std::sync::Arc;
pub fn register(e: &mut RegisterEntityRenderersEvent<'_>) {
    for (i, key) in FAUNA.iter().enumerate() {
        e.renderers.register((*key).into(), Arc::new(Critter(i)));
    }
    for (i, key) in IDS.iter().enumerate() {
        e.renderers.register((*key).into(), Arc::new(Warden(i)));
    }
}
struct Warden(usize);
const EDGE: &str = "minecraft:block/polished_blackstone";
const GOLD: &str = "minecraft:block/gold_block";
const LIGHT: &str = "minecraft:block/sea_lantern";
fn piece(d: &mut dyn Draw, s: &str, c: [f32; 3], w: [f32; 3], t: u32) -> bool {
    let key = s.strip_prefix("minecraft:").unwrap_or(s);
    let faces = |sprite| [Some(CubeFace::new(sprite).with_uv([0., 0., 16., 16.])); 6];
    let from = std::array::from_fn(|i| c[i] - w[i] * 0.5);
    let to = std::array::from_fn(|i| c[i] + w[i] * 0.5);
    // Keep the entire custom model even if a resource pack lacks this sprite.
    d.cube(from, to, faces(key), t) || d.cube(from, to, faces("horizon/white"), t)
}
impl EntityRenderer for Warden {
    fn submit(&self, e: &EntityRenderState, d: &mut dyn Draw) -> Result<(), String> {
        let m = e.living.ok_or("Missing living state")?;
        let n = self.0;
        let tex = SPRITES[n];
        let tint = if m.has_red_overlay {
            0xff8888
        } else {
            0xffffff
        };
        let a = e.age * 0.095;
        let walk = (m.walk_animation_pos * 0.74).sin() * m.walk_animation_speed * 32.;
        let mut ok = true;
        d.push();
        d.rotate_about([0., 1., 0.], -m.body_rot, [0.; 3]);
        if m.death_time > 0. {
            d.rotate_about([0., 0., 1.], 90. * (m.death_time / 20.).min(1.), [0.; 3]);
        }
        let floating = matches!(n, 1 | 5 | 7 | 10);
        if floating {
            mod_api::BlockEntityDrawContext::translate(d, [0., 0.11 + a.sin() * 0.09, 0.]);
        }
        if n == 0 {
            for j in 0..10 {
                let t = j as f32;
                let x = (a * 1.6 - t * 0.6).sin() * t;
                let y = if j < 3 { 17. - t * 5. } else { 4. };
                let z = if j < 3 { 0. } else { -(t - 2.) * 5. };
                let size = 10. - 0.66 * t;
                ok &= piece(d, tex, [x, y, z], [size, size, size], tint);
                ok &= piece(d, GOLD, [x, y + size * 0.6, z], [2., 4., 2.], tint);
            }
        } else {
            let girth = if matches!(n, 2 | 3 | 6 | 8 | 9) {
                17.
            } else {
                12.
            };
            ok &= piece(d, tex, [0., 16., 0.], [girth, 13., 10.], tint);
            ok &= piece(d, EDGE, [0., 12., 0.], [girth + 1., 2., 11.], tint);
            ok &= piece(d, LIGHT, [0., 17., 5.3], [4., 5., 1.], 0x9feafa);
            for side in [-1., 1.] {
                let x = side * 3.5;
                if !floating {
                    d.push();
                    d.rotate_about([1., 0., 0.], side * walk, [x / 16., 0.625, 0.]);
                    ok &= piece(d, EDGE, [x, 5., 0.], [5.5, 10., 7.], tint);
                    ok &= piece(d, tex, [x, 2., 1.], [6., 4., 8.], tint);
                    d.pop();
                } else {
                    for j in 0..3 {
                        let f = j as f32;
                        ok &= piece(
                            d,
                            tex,
                            [side * (4. + f), 8. - 2. * f, 0.],
                            [5., 3., 9. + f],
                            tint,
                        );
                    }
                }
                let shoulder = side * (girth / 2. + 2.);
                d.push();
                d.rotate_about(
                    [1., 0., 0.],
                    -walk * side + 5. * a.sin(),
                    [shoulder / 16., 1.25, 0.],
                );
                ok &= piece(d, tex, [shoulder, 15., 0.], [5., 13., 6.], tint);
                ok &= piece(
                    d,
                    if n == 4 { GOLD } else { EDGE },
                    [shoulder, 20., 0.],
                    [7., 5., 8.],
                    tint,
                );
                d.pop();
            }
        }
        let count = if n == 3 { 3 } else { 1 };
        for j in 0..count {
            let x = [0., -11., 11.][j];
            let y = if n == 0 {
                23.
            } else {
                27. + if j > 0 { 2. * (a + j as f32).sin() } else { 0. }
            };
            ok &= piece(d, tex, [x, y, 1.], [10., 10., 10.], tint);
            ok &= piece(d, EDGE, [x, y, 6.], [9., 3., 1.], tint);
            for side in [-1., 1.] {
                ok &= piece(
                    d,
                    LIGHT,
                    [x + side * 2.5, y, 6.7],
                    [2., 1.5, 1.],
                    if n == 3 { 0xff6622 } else { 0x90ffff },
                );
                if matches!(n, 0 | 3 | 4 | 6 | 8 | 9 | 10) {
                    ok &= piece(
                        d,
                        if n == 8 { tex } else { GOLD },
                        [x + side * 4., y + 6., 1.],
                        [2., 6., 2.],
                        tint,
                    );
                }
            }
        }
        if n == 2 {
            ok &= piece(d, tex, [0., 32., 0.], [23., 5., 18.], tint);
            ok &= piece(d, tex, [0., 36., 0.], [15., 4., 13.], tint);
        }
        if floating {
            let count = match n {
                1 => 4,
                5 => 6,
                7 => 8,
                _ => 10,
            };
            for j in 0..count {
                let t = a + std::f32::consts::TAU * j as f32 / count as f32;
                let height = match n {
                    1 => 20.,
                    5 => 8.,
                    7 => 29.,
                    _ => 19. + t.sin() * 12.,
                };
                ok &= piece(
                    d,
                    if n == 10 { GOLD } else { tex },
                    [t.sin() * 14., height + 2. * (t * 3.).sin(), t.cos() * 14.],
                    [3., if n == 5 { 13. } else { 6. }, 3.],
                    tint,
                );
            }
        }
        d.pop();
        if ok {
            Ok(())
        } else {
            Err("Missing guardian material".into())
        }
    }
}

struct Critter(usize);
impl EntityRenderer for Critter {
    fn submit(&self, e: &EntityRenderState, d: &mut dyn Draw) -> Result<(), String> {
        let m = e.living.ok_or("Missing living state")?;
        let i = self.0;
        let tex = SKINS[i];
        let tint = if m.has_red_overlay {
            0xff8888
        } else {
            0xffffff
        };
        let gait = (m.walk_animation_pos * 0.9).sin() * m.walk_animation_speed * 28.;
        let t = e.age * 0.48;
        let mut ok = true;
        d.push();
        d.rotate_about([0., 1., 0.], -m.body_rot, [0.; 3]);
        if m.death_time > 0. {
            d.rotate_about([0., 0., 1.], 90. * (m.death_time / 20.).min(1.), [0.; 3]);
        }
        let (w, height, len, y, head, neck) = match i {
            0 => (9., 9., 17., 13., 7., 20.),
            1 | 10 => (10., 10., 15., 10., 8., 12.),
            2 | 3 => (5., 5., 8., 5., 5., 8.),
            4 | 5 | 7 => (5., 6., 6., 6., 5., 9.),
            6 => (8., 11., 7., 8., 7., 15.),
            8 | 13 => (12., 8., 14., 7., 7., 8.),
            9 => (9., 12., 6., 15., 8., 24.),
            11 => (8., 14., 7., 16., 9., 26.),
            _ => (15., 17., 11., 17., 12., 30.),
        };
        let face = if matches!(i, 6 | 9 | 11 | 12) {
            1.
        } else {
            len / 2.
        };
        if i == 11 || i == 7 {
            mod_api::BlockEntityDrawContext::translate(d, [0., 0.1 * t.sin(), 0.]);
        }
        ok &= piece(d, tex, [0., y, 0.], [w, height, len], tint);
        ok &= piece(d, tex, [0., neck, face], [head; 3], tint);
        if matches!(i, 4..=6) {
            ok &= piece(
                d,
                GOLD,
                [0., neck - 1., face + head / 2. + 1.],
                [3., 1.6, 3.],
                tint,
            );
            ok &= piece(
                d,
                "minecraft:block/white_wool",
                [0., y - 1., len / 2.],
                [w - 2., height - 2., 1.],
                tint,
            );
        }
        if i == 2 {
            ok &= piece(d, tex, [0., 9., -5.], [4., 11., 4.], tint);
        }
        if i == 7 {
            ok &= piece(d, LIGHT, [0., y, -3.], [6., 5., 4.], 0xffff77);
        }
        for side in [-1., 1.] {
            ok &= piece(
                d,
                if i >= 8 { LIGHT } else { EDGE },
                [side * head * 0.26, neck + 0.3, face + head / 2.],
                [1.35, 1.35, 1.],
                if i >= 8 { 0xff8811 } else { tint },
            );
            if matches!(i, 0..=3 | 8 | 10 | 12) {
                let ear = match i {
                    0 => 8.,
                    3 | 8 => 5.,
                    _ => 2.,
                };
                ok &= piece(
                    d,
                    if matches!(i, 0 | 8) { GOLD } else { tex },
                    [side * head * 0.37, neck + head * 0.45 + ear / 2., face],
                    [2., ear, 2.],
                    tint,
                );
                if i == 0 {
                    ok &= piece(d, GOLD, [side * 4., 28., face], [4., 1.6, 1.6], tint);
                }
            }
            if matches!(i, 4..=7 | 9 | 11 | 12) {
                let wing = i <= 7;
                let x = side * (w / 2. + 1.);
                let top = y + height / 2.;
                d.push();
                d.rotate_about(
                    [0., 0., 1.],
                    side * if wing && i != 6 {
                        55. + 47. * t.sin()
                    } else {
                        10.
                    },
                    [x / 16., top / 16., 0.],
                );
                d.rotate_about([1., 0., 0.], -side * gait, [x / 16., top / 16., 0.]);
                ok &= piece(
                    d,
                    if i == 7 { LIGHT } else { tex },
                    [x, y, 0.],
                    [if wing { 2. } else { 4. }, height, len * 0.75],
                    tint,
                );
                d.pop();
            }
            if i == 11 {
                continue;
            }
            let pairs = match i {
                8 => 3,
                13 => 4,
                0..=3 | 10 => 2,
                _ => 1,
            };
            let leg = y - height / 2.;
            for j in 0..pairs {
                let x = side * w * if pairs > 2 { 0.6 } else { 0.31 };
                let z = (j as f32 - (pairs - 1) as f32 * 0.5) * len / pairs as f32;
                d.push();
                d.rotate_about(
                    [1., 0., 0.],
                    side * if j % 2 == 0 { gait } else { -gait },
                    [x / 16., leg / 16., z / 16.],
                );
                ok &= piece(
                    d,
                    if i == 6 { GOLD } else { tex },
                    [x, leg / 2., z],
                    [(w / 3.).max(1.5), leg, 2.5],
                    tint,
                );
                d.pop();
            }
        }
        d.pop();
        if ok {
            Ok(())
        } else {
            Err("Missing creature material".into())
        }
    }
}

#[cfg(test)]
mod atlas_tests {
    use super::*;
    #[derive(Default)]
    struct Atlas(Vec<String>);
    impl Draw for Atlas {
        fn cube(
            &mut self,
            _: [f32; 3],
            _: [f32; 3],
            faces: [Option<CubeFace<'_>>; 6],
            _: u32,
        ) -> bool {
            let key = faces[0].unwrap().sprite;
            self.0.push(key.to_owned());
            key == "horizon/white" || key == "block/gold_block"
        }
    }
    #[test]
    fn vanilla_keys_and_fallback_keep_the_model() {
        let mut atlas = Atlas::default();
        for s in [GOLD, "minecraft:block/missing"] {
            assert!(piece(&mut atlas, s, [0.; 3], [1.; 3], 0xffffff));
        }
        assert_eq!(
            atlas.0,
            ["block/gold_block", "block/missing", "horizon/white"]
        );
    }
}
