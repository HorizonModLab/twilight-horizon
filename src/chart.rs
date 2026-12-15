//! Send a sampled survey, never the seed. Drawing is local and read-only.
use super::{atlas::Site, *};
use mod_api::{
    ClientHost, IPayloadContext, PayloadBytes, PayloadCodec, PayloadId, ScreenRenderPostEvent,
    encode_payload,
};
use std::sync::Mutex;
const NET: &str = "twilight_horizon:survey";
const SIZE: usize = 64;
#[derive(PayloadCodec)]
struct Survey {
    x: i32,
    z: i32,
    bits: i32,
    land: Vec<u8>,
}
static MAP: Mutex<Option<Survey>> = Mutex::new(None);
fn receive(map: Survey, cx: &mut dyn IPayloadContext) -> Result<(), String> {
    if map.land.len() != SIZE * SIZE
        || map.land.iter().any(|&v| v >= 22)
        || map.x.unsigned_abs() > 30_000_000
        || map.z.unsigned_abs() > 30_000_000
    {
        return Err("Invalid survey".into());
    }
    let h = cx.client_host().map_err(|e| format!("{e:?}"))?;
    if h.mod_screen() == Some(ID) || h.mod_screen_open(ID) {
        *MAP.lock().unwrap_or_else(|e| e.into_inner()) = Some(map);
    }
    Ok(())
}
pub fn register(r: &mut dyn Registrar) {
    r.payload_handlers()
        .registrar("1")
        .play_to_client_typed::<Survey>(PayloadId(NET.into()), receive);
}
fn sample(x: i32, z: i32, seed: i64, bits: i32) -> Survey {
    let land = (0..SIZE * SIZE)
        .map(|i| {
            let a = (i % SIZE) as i32 * 16 - 504;
            let b = (i / SIZE) as i32 * 16 - 504;
            atlas::zone(seed, x + a, 64, z + b) as u8
        })
        .collect();
    Survey { x, z, bits, land }
}
pub fn show(h: &mut dyn ServerHost, p: PlayerRef) -> Option<()> {
    if h.dimension() != LEVEL {
        return None;
    }
    let [x, _, z] = p.entity().block_position(h)?;
    let seed = p.entity().level(h)?.seed(h)?;
    let bits = story::mask(&story::load(h, p).ok()?);
    let data = encode_payload(&sample(x, z, seed, bits), 16384).ok()?;
    p.send_payload(h, &PayloadId(NET.into()), PayloadBytes(data))
        .ok()?;
    Some(())
}
const COLORS: [u32; 22] = [
    0x395d52, 0x214740, 0x6a975e, 0x7c9a74, 0x9c975a, 0x79b9ce, 0x4b799c, 0x775765, 0x984e62,
    0x6471a0, 0x5c535c, 0x5c7046, 0xa84e39, 0x263345, 0x161d31, 0xb4d0d5, 0x78a6ce, 0x817c79,
    0x51566d, 0x684d58, 0xba9aa6, 0x413b44,
];
fn dots(m: &Survey) -> impl Iterator<Item = (Site, f32, f32)> + '_ {
    (0..21).map(|i| {
        let s = atlas::closest(i, m.x, m.z);
        (
            s,
            (s.x - m.x) as f32 / 1024. + 0.5,
            (s.z - m.z) as f32 / 1024. + 0.5,
        )
    })
}
fn color(s: Site, b: i32) -> u32 {
    if b & (1 << s.n) != 0 {
        0xff83edb1
    } else if s.n >= 11 {
        0xffffecd3
    } else if story::ready(b, s.n) {
        0xffffc654
    } else {
        0xffac99c2
    }
}
pub fn draw(h: &dyn ClientHost, e: &mut ScreenRenderPostEvent<'_>) {
    if h.mod_screen() != Some(ID) {
        return;
    }
    let Ok(lock) = MAP.lock() else { return };
    let Some(m) = lock.as_ref() else { return };
    let [left, top, w, height] = e.screen.rect;
    let [mx, my] = e.screen.mouse;
    let size = (height - 36.).min(w - 16.).min(320.).floor();
    if size < 80. {
        return;
    }
    let side = w >= size + 162.;
    let x = left + ((w - size - if side { 146. } else { 0. }) * 0.5).floor();
    let y = top + ((height - size) * 0.5).floor();
    let d = &mut *e.draw;
    d.fill(e.screen.rect, 0xb9101023);
    d.fill(
        [
            x - 5.,
            y - 15.,
            size + if side { 156. } else { 10. },
            size + 30.,
        ],
        0xff1a1b30,
    );
    d.text("СУМЕРКИ    /    СЕВЕР ↑", [x, y - 12.], 0xfff4daac, false);
    let k = size / SIZE as f32;
    for (j, line) in m.land.as_chunks::<SIZE>().0.iter().enumerate() {
        let mut i = 0;
        while i < SIZE {
            let v = line[i];
            let mut end = i + 1;
            while end < SIZE && line[end] == v {
                end += 1;
            }
            let a = (k * i as f32).floor();
            d.fill(
                [
                    x + a,
                    y + (k * j as f32).floor(),
                    (k * end as f32).ceil() - a,
                    k.ceil(),
                ],
                0xff000000 | COLORS[v as usize],
            );
            i = end;
        }
    }
    let mut focus = None;
    let mut best = 50.;
    for (s, dx, dz) in dots(m) {
        let (u, v) = ((x + dx * size).round(), (y + dz * size).round());
        let delta = (mx - u).powi(2) + (my - v).powi(2);
        if delta < best {
            best = delta;
            focus = Some(s);
        }
        let a = if s.n < 11 { 3. } else { 2. };
        d.fill(
            [u - a - 1., v - a - 1., 2. * a + 2., 2. * a + 2.],
            0xff171724,
        );
        d.fill([u - a, v - a, 2. * a, 2. * a], color(s, m.bits));
    }
    let (cx, cy) = (x + size / 2., y + size / 2.);
    d.fill([cx - 4., cy - 1., 9., 3.], 0xfff45f5b);
    d.fill([cx - 1., cy - 4., 3., 9.], 0xfff45f5b);
    let spot = focus.or_else(|| {
        dots(m)
            .map(|(s, _, _)| s)
            .find(|s| s.n < 11 && story::ready(m.bits, s.n) && m.bits & (1 << s.n) == 0)
    });
    if side {
        let r = x + size + 10.;
        let lines = [
            ("АТЛАС • 1024 × 1024", 0xfff4daac),
            ("Золото   Доступно", 0xffffc654),
            ("Сирень   Закрыто", 0xffac99c2),
            ("Зелень   Пройдено", 0xff83edb1),
            ("Светлое  Находка", 0xffffecd3),
            ("Крест     Вы здесь", 0xfff45f5b),
        ];
        for (i, (s, c)) in lines.iter().enumerate() {
            d.text(s, [r, y + i as f32 * 12.], *c, false);
        }
        if let Some(s) = spot {
            let [u, v, w] = s.altar();
            d.text(s.title(), [r, y + 80.], color(s, m.bits), false);
            d.text(&format!("{u}  {v}  {w}"), [r, y + 92.], 0xffffffff, false);
            if size > 122. {
                d.text(
                    &format!("Победы   {} / 11", (m.bits & 2047).count_ones()),
                    [r, y + 110.],
                    0xfff4daac,
                    false,
                );
            }
        }
    }
    let line = spot.map_or_else(|| format!("X {}   Z {}   •   Esc", m.x, m.z), Site::info);
    d.text(&line, [x, y + size + 4.], 0xfff8ebd3, false);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_is_bounded() {
        let m = sample(-21042, 4231, 64, 5);
        assert!(encode_payload(&m, 16384).is_ok());
        assert!(dots(&m).all(|(_, x, z)| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&z)));
        assert!(m.land.iter().all(|i| (*i as usize) < COLORS.len()));
    }
}
