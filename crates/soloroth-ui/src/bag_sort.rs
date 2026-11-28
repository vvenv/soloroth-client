//! Bag / bank 「整理」 order: importance first, then rarity.
//!
//! Stock class order dumps misc (炉石) and white profession tools at the end.
//! Solo play wants essentials up front even when quality is low.

use std::cmp::Ordering;

use crate::snapshot::BagSlot;

/// Entries that should lead the pack regardless of class / quality.
/// Keep short: only items players always dig for mid-session.
pub const PINNED: &[u32] = &[
    6948,  // Hearthstone / 炉石
    7005,  // Skinning Knife / 剥皮刀
    2901,  // Mining Pick / 矿工锄
    5956,  // Blacksmith Hammer / 铁匠之锤
    6219,  // Arclight Spanner / 奥金扳手
    10498, // Gyromatic Micro-Adjuster / 侏儒微调器
    // Enchanting rods (misc / trade tools; pin so「整理」keeps them with other profession kit).
    6218,  // Runed Copper Rod / 符文铜棒
    6339,  // Runed Silver Rod / 符文银棒
    11130, // Runed Golden Rod / 符文金棒
    11145, // Runed Truesilver Rod / 符文真银棒
    16207, // Runed Arcanite Rod / 符文奥金棒
    // Fishing poles (weapon class; still pinned so「整理」puts them up front).
    6256,  // Fishing Pole / 钓鱼竿
    6365,  // Strong Fishing Pole
    6366,  // Darkwood Fishing Pole
    6367,  // Big Iron Fishing Pole
    12225, // Blump Family Fishing Pole
    19022, // Nat Pagle's Extreme Angler FC-5000
    19970, // Arcanite Fishing Pole
];

/// Essentials the「装备」filter also keeps (炉石 / 专业工具 / 鱼竿), even when class is Misc.
pub fn is_essential(entry: u32) -> bool {
    PINNED.contains(&entry)
}

/// One whole-stack move the host sends as SwapInvItem (both 255) or SwapItem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotSwap {
    pub src_bag: u8,
    pub src_slot: u8,
    pub dst_bag: u8,
    pub dst_slot: u8,
}

/// Lower = earlier in the merged grid.
fn importance(slot: &BagSlot) -> u8 {
    if PINNED.contains(&slot.entry) {
        return 0;
    }
    // Grey junk last (bag filter「垃圾」), but keep keys / quest with their class.
    if slot.quality == 0 && !matches!(slot.class, 12 | 13) {
        return 10;
    }
    match slot.class {
        13 => 1,            // Key
        12 => 2,            // Quest
        2 | 3 | 4 => 3,     // Weapon / Jewelry / Armor
        0 => 4,             // Consumable
        6 => 5,             // Projectile
        9 => 6,             // Recipe
        5 | 7 => 7,         // Reagent / Trade Goods
        1 | 11 => 8,        // Container / Quiver
        _ => 9,             // Misc and leftovers
    }
}

/// Shared comparator for backpack merge-sort and bank sort.
pub fn cmp_slots(a: &BagSlot, b: &BagSlot) -> Ordering {
    importance(a)
        .cmp(&importance(b))
        .then(b.quality.cmp(&a.quality))
        .then(a.class.cmp(&b.class))
        .then(a.name.cmp(&b.name))
        .then(a.entry.cmp(&b.entry))
        .then(a.guid.cmp(&b.guid))
}

/// Selection-sort pack: non-empty items into the front of `slots` by [`cmp_slots`].
///
/// Returns the wire swaps to send (empty → already sorted). Local position tracking must
/// update bag/slot on each item, never swap whole `(pos, guid)` records — that inverts
/// the simulation and makes every click reshuffle.
pub fn plan_pack_swaps(slots: &[BagSlot]) -> Vec<SlotSwap> {
    let mut indexed: Vec<&BagSlot> = slots.iter().filter(|s| !s.empty).collect();
    if indexed.is_empty() {
        return Vec::new();
    }
    indexed.sort_by(|a, b| cmp_slots(a, b));
    let dests: Vec<(u8, u8)> = slots
        .iter()
        .take(indexed.len())
        .map(|s| (s.wire_bag, s.wire_slot))
        .collect();
    let already = indexed.iter().enumerate().all(|(i, s)| {
        dests
            .get(i)
            .is_some_and(|&(b, slot)| s.wire_bag == b && s.wire_slot == slot)
    });
    if already {
        return Vec::new();
    }

    // Live (bag, slot) per guid — only positions move when two occupied slots swap.
    let mut desired: Vec<(u8, u8, u64)> = indexed
        .iter()
        .map(|s| (s.wire_bag, s.wire_slot, s.guid))
        .collect();
    let mut out = Vec::new();
    for (i, &(dst_bag, dst_slot)) in dests.iter().enumerate() {
        let want_guid = indexed[i].guid;
        let Some(cur_i) = desired.iter().position(|&(_, _, g)| g == want_guid) else {
            continue;
        };
        let (src_bag, src_slot, _) = desired[cur_i];
        if src_bag == dst_bag && src_slot == dst_slot {
            continue;
        }
        out.push(SlotSwap {
            src_bag,
            src_slot,
            dst_bag,
            dst_slot,
        });
        if let Some(other) = desired
            .iter()
            .position(|&(b, s, _)| b == dst_bag && s == dst_slot)
        {
            // Swap positions only; guids stay with their entries.
            let (sb, ss, _) = desired[cur_i];
            desired[cur_i].0 = dst_bag;
            desired[cur_i].1 = dst_slot;
            desired[other].0 = sb;
            desired[other].1 = ss;
        } else {
            desired[cur_i].0 = dst_bag;
            desired[cur_i].1 = dst_slot;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(entry: u32, class: u8, quality: u8, name: &str) -> BagSlot {
        BagSlot {
            entry,
            class,
            quality,
            name: name.into(),
            ..Default::default()
        }
    }

    fn at(mut s: BagSlot, guid: u64, bag: u8, slot: u8) -> BagSlot {
        s.guid = guid;
        s.wire_bag = bag;
        s.wire_slot = slot;
        s.empty = false;
        s
    }

    fn empty(bag: u8, slot: u8) -> BagSlot {
        BagSlot {
            empty: true,
            wire_bag: bag,
            wire_slot: slot,
            ..Default::default()
        }
    }

    #[test]
    fn hearthstone_beats_epic_misc() {
        let hs = slot(6948, 15, 1, "Hearthstone");
        let epic = slot(9999, 15, 4, "Epic Trinket");
        assert_eq!(cmp_slots(&hs, &epic), Ordering::Less);
    }

    #[test]
    fn hearthstone_beats_white_consumable() {
        let hs = slot(6948, 15, 1, "Hearthstone");
        let food = slot(8952, 0, 1, "Roasted Quail");
        assert_eq!(cmp_slots(&hs, &food), Ordering::Less);
    }

    #[test]
    fn higher_quality_within_same_tier() {
        let rare = slot(100, 4, 3, "Rare Helm");
        let green = slot(101, 4, 2, "Green Helm");
        assert_eq!(cmp_slots(&rare, &green), Ordering::Less);
    }

    #[test]
    fn grey_junk_after_white_consumable() {
        let food = slot(8952, 0, 1, "Roasted Quail");
        let junk = slot(200, 15, 0, "Vendor Trash");
        assert_eq!(cmp_slots(&food, &junk), Ordering::Less);
    }

    #[test]
    fn keys_before_quest_before_gear() {
        let key = slot(300, 13, 1, "Skeleton Key");
        let quest = slot(301, 12, 1, "Quest Token");
        let sword = slot(302, 2, 2, "Green Sword");
        assert_eq!(cmp_slots(&key, &quest), Ordering::Less);
        assert_eq!(cmp_slots(&quest, &sword), Ordering::Less);
    }

    #[test]
    fn skinning_knife_is_pinned() {
        let knife = slot(7005, 15, 1, "Skinning Knife");
        let epic_armor = slot(400, 4, 4, "Epic Chest");
        assert_eq!(cmp_slots(&knife, &epic_armor), Ordering::Less);
    }

    #[test]
    fn plan_packs_hearthstone_first_and_is_idempotent() {
        let rare = at(slot(100, 4, 3, "Rare Helm"), 1, 255, 23);
        let food = at(slot(8952, 0, 1, "Food"), 2, 255, 24);
        let hs = at(slot(6948, 15, 1, "Hearthstone"), 3, 255, 25);
        let grid = vec![rare.clone(), food.clone(), hs.clone()];
        let swaps = plan_pack_swaps(&grid);
        assert!(!swaps.is_empty());

        // Apply swaps on a mutable occupancy map.
        let mut by_pos: std::collections::HashMap<(u8, u8), BagSlot> = [
            ((255, 23), rare),
            ((255, 24), food),
            ((255, 25), hs),
        ]
        .into_iter()
        .collect();
        for sw in &swaps {
            let src = (sw.src_bag, sw.src_slot);
            let dst = (sw.dst_bag, sw.dst_slot);
            let a = by_pos.remove(&src);
            let b = by_pos.remove(&dst);
            if let Some(mut item) = a {
                item.wire_bag = dst.0;
                item.wire_slot = dst.1;
                by_pos.insert(dst, item);
            }
            if let Some(mut item) = b {
                item.wire_bag = src.0;
                item.wire_slot = src.1;
                by_pos.insert(src, item);
            }
        }
        let packed: Vec<BagSlot> = [23u8, 24, 25]
            .into_iter()
            .map(|sl| {
                by_pos
                    .remove(&(255, sl))
                    .unwrap_or_else(|| empty(255, sl))
            })
            .collect();
        assert_eq!(packed[0].entry, 6948);
        assert_eq!(packed[1].entry, 100);
        assert_eq!(packed[2].entry, 8952);
        assert!(plan_pack_swaps(&packed).is_empty());
    }

    #[test]
    fn plan_is_stable_across_repeated_clicks_from_scrambled() {
        // Same three items in different physical orders → one pack each, then idle.
        let mk = |order: [u32; 3]| {
            order
                .into_iter()
                .enumerate()
                .map(|(i, entry)| {
                    let (class, quality, name) = match entry {
                        6948 => (15, 1, "Hearthstone"),
                        100 => (4, 3, "Rare Helm"),
                        _ => (0, 1, "Food"),
                    };
                    at(slot(entry, class, quality, name), entry as u64, 255, 23 + i as u8)
                })
                .collect::<Vec<_>>()
        };
        for order in [[100, 8952, 6948], [8952, 6948, 100], [6948, 8952, 100]] {
            let mut grid = mk(order);
            let mut guard = 0;
            while !plan_pack_swaps(&grid).is_empty() {
                let swaps = plan_pack_swaps(&grid);
                let mut by_pos: std::collections::HashMap<(u8, u8), BagSlot> = grid
                    .iter()
                    .map(|s| ((s.wire_bag, s.wire_slot), s.clone()))
                    .collect();
                for sw in swaps {
                    let src = (sw.src_bag, sw.src_slot);
                    let dst = (sw.dst_bag, sw.dst_slot);
                    let a = by_pos.remove(&src);
                    let b = by_pos.remove(&dst);
                    if let Some(mut item) = a {
                        item.wire_bag = dst.0;
                        item.wire_slot = dst.1;
                        by_pos.insert(dst, item);
                    }
                    if let Some(mut item) = b {
                        item.wire_bag = src.0;
                        item.wire_slot = src.1;
                        by_pos.insert(src, item);
                    }
                }
                grid = [23u8, 24, 25]
                    .into_iter()
                    .map(|sl| by_pos.remove(&(255, sl)).unwrap())
                    .collect();
                guard += 1;
                assert!(guard < 4, "sort did not converge");
            }
            assert_eq!(grid[0].entry, 6948);
        }
    }
}
