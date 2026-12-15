//! An altar owns one encounter. Persist the anchor on the creature; network
//! ids are only used while the creature is loaded. Pulses use the game's
//! damage pipeline, which also handles armour, immunity and other listeners.
use super::{
    atlas::Site,
    catalog::{IDS, TITLES},
    portal::spark,
    *,
};
use mod_api::{
    ActiveEffect, AttachmentHolder, AttachmentQueries, EntityRef, LevelRef, SpawnReason,
};
static FIGHT: AttachmentType<Compound> = AttachmentType {
    namespace: ID,
    name: "altar",
    default: Compound::new,
    copy_on_death: false,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |v| Ok(v.clone()),
        decode: |v| Ok(v.clone()),
    }),
};
fn site(d: &Compound) -> Option<Site> {
    let Tag::IntArray(p) = d.get(&"anchor".into())? else {
        return None;
    };
    let pos: Pos = p.as_slice().try_into().ok()?;
    if pos.iter().any(|v| v.unsigned_abs() > 30_000_000) {
        return None;
    }
    atlas::at(pos).filter(|s| s.n < 11)
}
fn bar(s: Site) -> String {
    format!("twilight_horizon:arena/{}/{}", s.x, s.z)
}
fn centre(s: Site) -> [f64; 3] {
    [s.x as f64 + 0.5, s.floor() as f64 + 1., s.z as f64 + 0.5]
}
fn nearby(h: &dyn ServerHost, l: LevelRef, s: Site) -> Vec<PlayerRef> {
    let mut list = l.online_players(h).unwrap_or_default();
    list.retain(|p| {
        p.is_spectator(h) == Some(false)
            && p.entity().position(h).is_some_and(|[x, y, z]| {
                (y - centre(s)[1]).abs() < 8.
                    && (x - s.x as f64).abs() < 21.
                    && (z - s.z as f64).abs() < 21.
            })
            && h.living(p.entity()).and_then(|v| v.alive(h)) == Some(true)
    });
    list
}
fn pad(h: &dyn ServerHost, l: LevelRef, s: Site, dx: i32, dz: i32) -> Option<[f64; 3]> {
    let [x, y, z] = centre(s);
    let (x, z) = (x + dx as f64, z + dz as f64);
    if l.has_collisions(h, [x - 0.45, y, z - 0.45, x + 0.45, y + 2.6, z + 0.45]) != Some(false)
        || l.has_collisions(h, [x - 0.15, y - 0.1, z - 0.15, x + 0.15, y, z + 0.15]) != Some(true)
    {
        return None;
    }
    Some([x, y, z])
}
pub fn start(h: &mut dyn ServerHost, l: LevelRef, s: Site) -> &'static str {
    let Ok(batch) = h.query(&FIGHT) else {
        return story::SAVE;
    };
    for row in batch.iter().flatten() {
        if site(row.value) == Some(s) {
            return "Испытание уже идёт.";
        }
    }
    let Some(pos) = [(5, 0), (-5, 0), (0, 5), (0, -5)]
        .into_iter()
        .find_map(|(x, z)| pad(h, l, s, x, z))
    else {
        return "Освободи центр арены.";
    };
    let Some(e) = l.spawn_mob(h, IDS[s.n], pos, SpawnReason::Command) else {
        return "Хранитель не появился. Проверь загрузку чанков.";
    };
    let d = Compound::from([("anchor".into(), Tag::IntArray(s.altar().to_vec()))]);
    if FIGHT.set(h, Holder::Entity(e.id()), d).is_err() {
        e.discard(h);
        return story::SAVE;
    }
    setup(h, e);
    let _ = e.set_custom_name(h, Some(Text::literal(TITLES[s.n])));
    e.play_sound(h, "minecraft:block.beacon.activate", 1., 0.6);
    spark(h, l, 1, pos, 0.65, 32);
    TITLES[s.n]
}
pub fn setup(h: &mut dyn ServerHost, e: EntityRef) {
    if let Some(mob) = h.mob(e) {
        for goal in mob.goals(h).unwrap_or_default() {
            if goal.id != "float" {
                let _ = mob.remove_goal(h, goal.id);
            }
        }
        mob.set_persistence_required(h);
        mob.set_can_float(h, true);
    }
}
fn hurt(h: &mut dyn ServerHost, e: EntityRef, p: PlayerRef, power: f32) {
    if p.is_creative(h) == Some(false) {
        p.entity()
            .hurt(h, "minecraft:mob_attack", power, Some(e), Some(e));
    }
}
pub fn effect(h: &mut dyn ServerHost, p: PlayerRef, name: &str, ticks: i32, amp: i32) {
    if let (Some(v), Some(k)) = (h.living(p.entity()), h.effect_key(name)) {
        v.add_effect(h, &ActiveEffect::new(k, ticks, amp, true, false, false));
    }
}
fn sync(h: &mut dyn ServerHost, s: Site, people: &[PlayerRef], health: f32, max: f32) {
    let name = bar(s);
    let Some(b) = h.boss_bar(&name).or_else(|| {
        h.create_boss_bar(&name, Text::literal(TITLES[s.n]))
            .ok()
            .flatten()
    }) else {
        return;
    };
    if b.max(h) != Some(max as i32) {
        b.set_max(h, max as i32);
    }
    if b.value(h) != Some(health.ceil() as i32) {
        b.set_value(h, health.ceil() as i32);
    }
    let viewers = b.players(h).unwrap_or_default();
    for p in &viewers {
        if !people.contains(p) {
            b.remove_player(h, *p);
        }
    }
    for p in people {
        if !viewers.contains(p) {
            b.add_player(h, *p);
        }
    }
}
fn outside([x, y, z]: [f64; 3], s: Site) -> bool {
    (y - centre(s)[1]).abs() > 6. || (x - s.x as f64).abs() > 12. || (z - s.z as f64).abs() > 12.
}
fn strike(h: &mut dyn ServerHost, e: EntityRef, s: Site, players: &[PlayerRef], time: i64) {
    let (Some(m), Some(v), Some(l), Some(pos)) = (h.mob(e), h.living(e), e.level(h), e.position(h))
    else {
        return;
    };
    let Some(hp) = v.health(h).filter(|x| *x > 0.) else {
        return;
    };
    let Some(max) = v.max_health(h) else { return };
    sync(h, s, players, hp, max);
    if outside(pos, s)
        && let Some(at) = pad(h, l, s, 5, 0)
    {
        e.teleport_to(h, at, None);
        m.stop(h);
        return;
    }
    let Some((p, to, dist)) = players
        .iter()
        .filter_map(|&p| {
            let to = p.entity().position(h)?;
            Some((p, to, e.distance_to_sqr(h, to)?))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
    else {
        m.stop(h);
        return;
    };
    let n = s.n;
    let tick = e.tick_count(h).map(i64::from).unwrap_or(time);
    let rage = hp * 2. <= max;
    let period = if rage { 60 } else { 100 };
    let phase = tick.rem_euclid(period);
    let style = if n == 10 {
        [1, 3, 7, 5][(tick / period).rem_euclid(4) as usize]
    } else {
        n
    };
    let vision = v.has_line_of_sight(h, p.entity()) == Some(true);
    m.look_at(h, to);
    if dist > 3. {
        m.move_to(h, to, if rage { 1.25 } else { 0.95 });
    } else {
        m.stop(h);
    }
    let shield = matches!(style, 1 | 4 | 7) && phase < 15;
    e.set_invulnerable(h, shield);
    e.set_glowing(h, shield);
    if shield {
        spark(h, l, 0, pos, 1., 7);
    }
    if tick % 25 < 5 && dist < 6.25 && vision {
        hurt(h, e, p, if rage { 6. } else { 4. });
    }
    if phase >= period - 20 {
        let fx = match style {
            3 => 2,
            6 | 7 => 3,
            2 | 8 => 4,
            _ => 1,
        };
        spark(h, l, fx, to, 0.6, 6);
        if phase < period - 15 {
            e.play_sound(h, "minecraft:block.note_block.bell", 1., 0.7);
        }
    }
    if phase >= 5 || tick < period {
        return;
    }
    let power = if rage { 8. } else { 6. };
    let push = |h: &mut dyn ServerHost, p: PlayerRef, target: [f64; 3], lift: f64| {
        let dx = target[0] - pos[0];
        let dz = target[2] - pos[2];
        let len = dx.hypot(dz).max(0.1);
        p.entity()
            .set_velocity(h, [dx / len * 0.68, lift, dz / len * 0.68]);
    };
    match style {
        0 | 4 | 9 => {
            if vision {
                let dx = to[0] - pos[0];
                let dz = to[2] - pos[2];
                let len = dx.hypot(dz).max(0.1);
                e.set_velocity(h, [dx / len * 1.25, 0.26, dz / len * 1.25]);
                if dist <= 16. {
                    hurt(h, e, p, power);
                    push(h, p, to, 0.42);
                }
            }
        }
        1 | 7 => {
            let (a, b) =
                [(6, 5), (-6, 5), (-6, -5), (6, -5)][(tick / period).rem_euclid(4) as usize];
            if let Some(at) = pad(h, l, s, a, b) {
                e.teleport_to(h, at, None);
                spark(h, l, 0, at, 1., 24);
            }
            if vision && dist < 196. {
                hurt(h, e, p, power - 2.);
                if style == 7 {
                    effect(h, p, "minecraft:slowness", 55, 1);
                }
            }
        }
        _ => {
            for &other in players {
                if other.is_creative(h) != Some(false)
                    || v.has_line_of_sight(h, other.entity()) != Some(true)
                {
                    continue;
                }
                let Some(point) = other.entity().position(h) else {
                    continue;
                };
                let Some(d) = e.distance_to_sqr(h, point) else {
                    continue;
                };
                if d > match style {
                    3 | 5 => 144.,
                    6 => 49.,
                    _ => 25.,
                } {
                    continue;
                }
                match style {
                    2 => effect(h, other, "minecraft:poison", 55, 0),
                    3 => {
                        other.entity().set_remaining_fire_ticks(h, 65);
                        spark(h, l, 2, point, 0.6, 18);
                    }
                    5 => push(h, other, point, 0.64),
                    6 => {
                        effect(h, other, "minecraft:slowness", 60, 1);
                        push(h, other, point, 0.57);
                    }
                    8 => effect(h, other, "minecraft:weakness", 85, 0),
                    _ => (),
                }
                hurt(h, e, other, power);
            }
        }
    }
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef, t: i64) {
    if t % 5 != 0 {
        return;
    }
    let Ok(batch) = h.query(&FIGHT) else { return };
    for row in batch.iter().flatten() {
        if let AttachmentHolder::Entity(e) = row.holder
            && e.level(h) == Some(l)
            && let Some(s) = site(row.value)
        {
            let players = nearby(h, l, s);
            strike(h, e, s, &players, t);
        }
    }
}
pub fn drops(h: &mut dyn ServerHost, e: &mut mod_api::LivingDropsEvent<'_>) {
    let Some(n) = IDS.iter().position(|k| *k == e.kind) else {
        return;
    };
    e.drops.clear();
    let Ok(Some(d)) = FIGHT.get_existing(h, Holder::Entity(e.entity)) else {
        return;
    };
    let Some(s) = site(&d).filter(|s| s.n == n) else {
        return;
    };
    if let Some(b) = h.boss_bar(&bar(s)) {
        b.remove(h);
    }
    let Some(l) = h.level(LEVEL) else { return };
    let people = nearby(h, l, s);
    if !e.recently_hit
        && !people
            .iter()
            .any(|p| p.entity().id() == e.source.causing as u32)
    {
        return;
    }
    for p in people {
        let message = match story::win(h, p, n) {
            Ok(()) => format!("Победа • {}. /twilight progress", TITLES[n]),
            Err(msg) => msg.to_string(),
        };
        let _ = p.tell(h, Text::literal(message));
    }
}

pub fn depart(h: &mut dyn ServerHost, p: PlayerRef) {
    for b in h.boss_bars() {
        if b.id(h)
            .is_some_and(|v| v.starts_with("twilight_horizon:arena/"))
        {
            b.remove_player(h, p);
        }
    }
}
fn next_wave(d: &Compound) -> Option<i32> {
    match d.get(&"wave".into()) {
        None => Some(2),
        Some(Tag::Int(2)) => Some(3),
        _ => None,
    }
}
pub fn wave(h: &mut dyn ServerHost, event: &mod_api::LivingDeathEvent<'_>) -> bool {
    if event.kind != IDS[4]
        || matches!(
            event.source.damage_type,
            "minecraft:generic_kill" | "minecraft:out_of_world"
        )
    {
        return false;
    }
    let holder = Holder::Entity(event.entity);
    let Ok(Some(mut d)) = FIGHT.get_existing(h, holder) else {
        return false;
    };
    let (Some(s), Some(i), Some(e)) = (
        site(&d).filter(|v| v.n == 4),
        next_wave(&d),
        h.entity(event.entity),
    ) else {
        return false;
    };
    let (Some(l), Some(v)) = (e.level(h), h.living(e)) else {
        return false;
    };
    let Some(max) = v.max_health(h) else {
        return false;
    };
    d.insert("wave".into(), Tag::Int(i));
    if h.transaction(|h, _| {
        FIGHT.set(h, holder, d).map_err(|_| ())?;
        v.set_health(h, max).then_some(()).ok_or(())
    })
    .is_err()
    {
        return false;
    }
    e.clear_fire(h);
    if let Some(pos) = pad(h, l, s, if i == 2 { -5 } else { 5 }, 0) {
        e.teleport_to(h, pos, None);
        spark(h, l, 0, pos, 1., 35);
    }
    e.play_sound(h, "minecraft:block.bell.use", 1., 0.6);
    for p in nearby(h, l, s) {
        let _ = p.tell(h, Text::literal(format!("Смена караула • {i}/3")));
    }
    true
}
#[test]
fn third_guard_is_last() {
    let mut d = Compound::new();
    for i in [2, 3] {
        assert_eq!(next_wave(&d), Some(i));
        d.insert("wave".into(), Tag::Int(i));
    }
    assert!(next_wave(&d).is_none());
}
