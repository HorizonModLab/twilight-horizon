//! Machines use the player's slots directly. No temporary container or client supplied result.
use super::*;
use mod_api::LevelRef;
const REFUSED: &str = "Не удалось переместить предметы. Проверь свободное место.";
fn plan(key: &str, held: &str) -> Option<(&'static str, u32)> {
    match key {
        "twilight_horizon:unweaver" => catalog::RECOVERY
            .iter()
            .find(|&&(gear, ..)| gear == held)
            .map(|&(_, item, n)| (item, n)),
        "twilight_horizon:change_heart" => Some((
            match held {
                "minecraft:dirt" => "minecraft:moss_block",
                "minecraft:stone" => "minecraft:mossy_cobblestone",
                "minecraft:oak_sapling" => "minecraft:azalea",
                "minecraft:red_mushroom" => "minecraft:brown_mushroom",
                "minecraft:brown_mushroom" => "minecraft:red_mushroom",
                _ => return None,
            },
            1,
        )),
        _ => None,
    }
}
fn exchange(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    stack: &ItemStack,
    output: (&str, u32),
) -> Result<(), &'static str> {
    if stack.components().is_some() || stack.damage() > 0 {
        return Err("Нужен целый предмет без чар и других изменений.");
    }
    let place = ItemPlace::PlayerHand {
        player: p.uuid(),
        hand: Hand::Main,
    };
    h.transaction(|h, tx| {
        if place.extract(h, tx, &ItemResource::of(stack), 1) != 1 {
            return Err(REFUSED);
        }
        story::give(tx, h, p, output.0, output.1).map_err(|_| REFUSED)
    })
}
fn sort(h: &mut dyn ServerHost, p: PlayerRef) -> Result<(), &'static str> {
    let slot = |i| ItemPlace::PlayerSlot {
        player: p.uuid(),
        slot: i,
    };
    let mut list = Vec::new();
    for i in 9..36 {
        if let Some(s) = slot(i).stack(h) {
            list.push((s.item().id(h), i, ItemResource::of(&s), s.count()));
        }
    }
    list.sort_by(|a, b| a.0.cmp(&b.0));
    h.transaction(|h, tx| {
        for &(_, i, ref r, n) in &list {
            if slot(i).extract(h, tx, r, n) != n {
                return Err(REFUSED);
            }
        }
        for (i, (_, _, r, n)) in list.iter().enumerate() {
            if slot(i as i32 + 9).insert(h, tx, r, *n) != *n {
                return Err(REFUSED);
            }
        }
        Ok(())
    })
}
fn scan(h: &mut dyn ServerHost, p: PlayerRef, l: LevelRef, [x, y, z]: Pos) -> &'static str {
    for d in 1..=16 {
        for [u, v, w] in [
            [x + d, y, z],
            [x - d, y, z],
            [x, y, z + d],
            [x, y, z - d],
            [x, y - d, z],
            [x, y + d, z],
        ] {
            let at = [u, v, w];
            if l.is_loaded(h, at)
                && let Some(k) = l.block(h, at)
                && k.id(h).ends_with("_ore")
            {
                let _ = p.tell(h, Text::literal(format!("Руда • {u} {v} {w}")));
                portal::spark(h, l, 1, at.map(|q| q as f64 + 0.5), 0.7, 25);
                return "Сердце нашло жилу.";
            }
        }
    }
    "На шести лучах длиной 16 блоков руды нет."
}
pub fn interact(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    l: LevelRef,
    pos: Pos,
    key: &str,
    stack: Option<&ItemStack>,
) -> Option<&'static str> {
    let message = match key {
        "twilight_horizon:time_heart" => {
            battle::effect(h, p, "minecraft:haste", 600, 1);
            battle::effect(h, p, "minecraft:speed", 600, 0);
            "Ускорение на 30 секунд."
        }
        "twilight_horizon:mine_heart" => scan(h, p, l, pos),
        "twilight_horizon:order_heart" => {
            if stack.is_some() {
                return Some("Для сортировки освободи основную руку.");
            }
            sort(h, p)
                .err()
                .unwrap_or("Рюкзак отсортирован. Панель быстрого доступа сохранена.")
        }
        "twilight_horizon:unweaver" | "twilight_horizon:change_heart" => {
            let preview = if key.ends_with("unweaver") {
                "Возьми целую броню или инструмент из одного из шести лесных комплектов."
            } else {
                "Подойдут земля, камень, саженец дуба или обычный гриб."
            };
            let Some(s) = stack else { return Some(preview) };
            let Some(output) = plan(key, &s.item().id(h)) else {
                return Some(preview);
            };
            if p.entity().is_shift_key_down(h) != Some(true) {
                let _ = p.tell(
                    h,
                    Text::literal(format!("Получишь {} × {}.", output.1, output.0)),
                );
                return Some("Для обмена нажми Shift + ПКМ.");
            }
            exchange(h, p, s, output).err().unwrap_or("Обмен завершён.")
        }
        _ => return None,
    };
    portal::spark(h, l, 4, pos.map(|a| a as f64 + 0.5), 0.4, 8);
    Some(message)
}
#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{
        prelude::{ItemsHost, PlayersHost},
        testing::FakeHost,
    };
    #[test]
    fn exact_inputs() {
        let bench = "twilight_horizon:unweaver";
        assert_eq!(
            plan(bench, "twilight_horizon:fire_chestplate"),
            Some(("twilight_horizon:cinder_shard", 8))
        );
        assert_eq!(plan(bench, "minecraft:diamond_chestplate"), None);
        assert_eq!(
            plan(bench, "twilight_horizon:polar_axe"),
            Some(("twilight_horizon:aurora_shard", 3))
        );
    }
    #[test]
    fn sort_preserves_components_and_hotbar() {
        let mut h = FakeHost::new();
        let first = Identifier::parse("minecraft:diamond").unwrap();
        let last = Identifier::parse("minecraft:shears").unwrap();
        h.registries
            .resolve_items([first.clone(), last.clone()])
            .unwrap();
        let gem = ItemStack::new(h.item_key(&first).unwrap(), 5).unwrap();
        let mut tool = ItemStack::of(h.item_key(&last).unwrap());
        tool.set_damage(3);
        let a = h.join(7, 42);
        a.slots.insert(2, tool.clone());
        a.slots.insert(13, tool.clone());
        a.slots.insert(31, gem.clone());
        let p = h.player(7).unwrap();
        sort(&mut h, p).unwrap();
        let a = &h.players.get(7).unwrap().slots;
        assert_eq!(a.len(), 3);
        assert_eq!(a.get(&2), Some(&tool));
        assert_eq!(a.get(&9), Some(&gem));
        assert_eq!(a.get(&10), Some(&tool));
    }
}
