use super::*;
use mod_api::{EquipmentSlot, ItemPart, UseItemEvent};
const RELICS: [&str; 6] = ["atlas", "ward", "drain", "blink", "winter", "sun"];
struct Relic(usize);
pub fn install(r: &mut dyn Registrar) {
    for (i, key) in RELICS.iter().enumerate() {
        let item = r.item_key(&format!("{ID}:{key}"));
        r.item_part(item, Relic(i));
    }
}
fn blink(h: &mut dyn ServerHost, p: PlayerRef) -> Option<()> {
    let e = p.entity();
    let l = e.level(h)?;
    let [x, y, z] = e.position(h)?;
    let [vx, _, vz] = e.view_vector(h)?;
    let len = vx.hypot(vz);
    if len < 0.1 {
        return None;
    }
    let [west, north, east, south] = l.world_border(h)?;
    for range in (2..=8).rev() {
        let u = (x + vx / len * range as f64).floor() + 0.5;
        let w = (z + vz / len * range as f64).floor() + 0.5;
        if u < west + 0.4 || u > east - 0.4 || w < north + 0.4 || w > south - 0.4 {
            continue;
        }
        for dy in [0., 1., -1.] {
            let v = y.floor() + dy;
            let col = [u.floor() as i32, v as i32, w.floor() as i32];
            if !l.is_loaded(h, col)
                || !l
                    .line_of_sight(h, [x, y + 1.4, z], [u, v + 1.4, w])
                    .unwrap_or(false)
            {
                continue;
            }
            if ![0, 1].into_iter().all(|off| {
                l.block(h, [col[0], col[1] + off, col[2]]).is_some_and(|b| {
                    matches!(b.id(h).as_str(), "minecraft:air" | "minecraft:cave_air")
                })
            }) {
                continue;
            }
            let Some(base) = l.block(h, [col[0], col[1] - 1, col[2]]) else {
                continue;
            };
            if matches!(
                base.id(h).as_str(),
                "minecraft:magma_block"
                    | "minecraft:campfire"
                    | "minecraft:soul_campfire"
                    | "minecraft:cactus"
                    | "minecraft:powder_snow"
            ) {
                continue;
            }
            if l.has_collisions(h, [u - 0.3, v - 0.03, w - 0.3, u + 0.3, v, w + 0.3]) == Some(true)
                && e.teleport_to(h, [u, v, w], None)
            {
                portal::spark(h, l, 0, [u, v, w], 0.4, 18);
                return Some(());
            }
        }
    }
    None
}
#[mod_api::horizon_part]
impl ItemPart for Relic {
    fn use_item(&self, host: HostSide, e: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(h) = host else {
            return Some(InteractionResult::SuccessServer);
        };
        let p = h.player(e.player)?;
        if p.is_spectator(h) != Some(false) {
            return Some(InteractionResult::Fail);
        }
        let l = p.entity().level(h)?;
        let at = p.entity().position(h)?;
        let group = e.stack.item().id(h);
        if p.has_item_cooldown(h, &group) == Some(true) {
            return Some(InteractionResult::Fail);
        }
        let duration = match self.0 {
            0 => {
                if chart::show(h, p).is_none() {
                    let _ = p.tell(h, Text::literal("Открой карту в Сумеречном лесу."));
                }
                10
            }
            1 => {
                battle::effect(h, p, "minecraft:resistance", 140, 1);
                180 * 2
            }
            2 | 4 => {
                let mut hit = 0;
                for v in l.entities_in(h, at.map(|c| c - 8.), at.map(|c| c + 8.))? {
                    if !v.kind(h).is_some_and(|k| {
                        let id = k.id(h);
                        catalog::IDS.contains(&id.as_str())
                            || catalog::FAUNA[8..].contains(&id.as_str())
                    }) || !h
                        .living(p.entity())?
                        .has_line_of_sight(h, v)
                        .unwrap_or(false)
                    {
                        continue;
                    }
                    if self.0 == 2 {
                        if v.hurt(h, "minecraft:magic", 5., Some(p.entity()), Some(p.entity()))
                            == Some(true)
                        {
                            h.living(p.entity())?.heal(h, 3.);
                            hit += 1;
                            break;
                        }
                    } else if let (Some(target), Some(key)) =
                        (h.living(v), h.effect_key("minecraft:slowness"))
                    {
                        target.add_effect(
                            h,
                            &mod_api::ActiveEffect::new(key, 90, 2, true, false, false),
                        );
                        hit += 1;
                    }
                }
                if hit == 0 {
                    let _ =
                        p.action_bar(h, Text::literal("Рядом нет видимого противника из леса."));
                    return Some(InteractionResult::Fail);
                }
                160
            }
            3 => {
                if blink(h, p).is_none() {
                    return Some(InteractionResult::Fail);
                }
                100
            }
            _ => {
                for other in l.online_players(h).unwrap_or_default() {
                    if other
                        .entity()
                        .distance_to_sqr(h, at)
                        .is_some_and(|d| d <= 144.)
                    {
                        battle::effect(h, other, "minecraft:regeneration", 120, 1);
                    }
                }
                400
            }
        };
        p.set_item_cooldown(h, &group, duration);
        if self.0 != 0 {
            portal::spark(h, l, if self.0 == 4 { 3 } else { 1 }, at, 0.65, 20);
            p.entity()
                .play_sound(h, "minecraft:block.amethyst_block.chime", 0.9, 1.3);
        }
        Some(InteractionResult::SuccessServer)
    }
}
pub fn armor(h: &mut dyn ServerHost, p: PlayerRef) {
    let Some(living) = h.living(p.entity()) else {
        return;
    };
    let ids = [
        EquipmentSlot::Head,
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
        EquipmentSlot::Feet,
    ]
    .map(|slot| {
        living
            .equipment(h, slot)
            .map(|s| s.item().id(h))
            .unwrap_or_default()
    });
    for (prefix, name) in [
        ("leaf", "speed"),
        ("ironwood", "haste"),
        ("fire", "fire_resistance"),
        ("knight", "resistance"),
        ("snow", "jump_boost"),
        ("polar", "night_vision"),
    ] {
        if ids
            .iter()
            .all(|s| s.starts_with(&format!("{ID}:{prefix}_")))
        {
            battle::effect(
                h,
                p,
                &format!("minecraft:{name}"),
                if prefix == "polar" { 320 } else { 60 },
                0,
            );
            break;
        }
    }
}
pub fn revive(h: &mut dyn ServerHost, e: &mod_api::LivingDeathEvent<'_>) -> Flow {
    if e.kind != "minecraft:player"
        || matches!(
            e.source.damage_type,
            "minecraft:out_of_world" | "minecraft:generic_kill"
        )
    {
        return Flow::Continue;
    }
    let Some(p) = h
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity().id() == e.entity)
    else {
        return Flow::Continue;
    };
    let Some(v) = h.living(p.entity()) else {
        return Flow::Continue;
    };
    let Some(slots) = p.inventory_slots(h) else {
        return Flow::Continue;
    };
    for (kind, hp) in [
        ("twilight_horizon:life_charm_2", 16.),
        ("twilight_horizon:life_charm", 6.),
    ] {
        if let Some((i, stack)) = slots
            .iter()
            .find(|(i, s)| *i < 36 && s.item().id(h) == kind)
        {
            let place = ItemPlace::PlayerSlot {
                player: p.uuid(),
                slot: *i as i32,
            };
            if h.transaction(|h, t| {
                if place.extract(h, t, &ItemResource::of(stack), 1) == 1 && v.set_health(h, hp) {
                    Ok(())
                } else {
                    Err(())
                }
            })
            .is_ok()
            {
                p.entity().clear_fire(h);
                battle::effect(h, p, "minecraft:regeneration", 160, 1);
                let _ = p.tell(h, Text::literal("Амулет жизни рассыпался."));
                return Flow::Cancel;
            }
        }
    }
    Flow::Continue
}
