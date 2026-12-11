//! Soloroth native UI — no Lua. Host paints [`Frame`] quads and routes input via [`input`].

pub mod bag_sort;
pub mod chrome;
pub mod features;
pub mod glue;
pub mod hitmap;
pub mod hud;
pub mod input;
pub mod modal;
pub mod money;
pub mod panels;
pub mod product;
pub mod quad;
pub mod snapshot;
pub mod state;
pub mod tokens;

pub use state::action_ui_to_wire;

use crate::quad::Frame;
use crate::snapshot::Snapshot;
use crate::state::UiState;

/// Which shell to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Character select / create.
    Glue,
    /// In-world HUD + panels.
    World,
}

/// Build one frame of native UI.
pub fn paint(mode: Mode, state: &mut UiState, snap: &Snapshot) -> Frame {
    let mut frame = Frame::default();
    // Fresh each frame; focused fields re-stamp while painting.
    state.ime_anchor = None;
    state.minimap_rect = None;
    match mode {
        Mode::Glue => {
            glue::paint(&mut frame, state, snap);
            // Status / confirm dialogs (CHAR_LIST_RETRIEVING, …) — same Adapta modal as world.
            modal::paint(&mut frame, state, snap);
        }
        Mode::World => {
            state.drag_bars.clear();
            state.panel_seats.clear();
            state.sync_panel_stack();
            state.hover_tip = hover_tooltip(state, snap);
            hud::paint(&mut frame, state, snap);
            features::paint(&mut frame, state, snap);
            panels::paint(&mut frame, state, snap);
            modal::paint(&mut frame, state, snap);
            // Tip / popup z-band is reserved above panels+modal; paint tip last among chrome.
            panels::paint_tooltip(&mut frame, state, snap);
            hud::paint_drag_ghost(&mut frame, state);
        }
    }
    frame
}

/// Name + optional detail line for list / spellbook hover tips.
fn item_row_tip(row: &crate::snapshot::ItemRow) -> Option<String> {
    if row.name.is_empty() && row.detail.is_empty() {
        return None;
    }
    Some(if row.detail.is_empty() {
        row.name.clone()
    } else {
        format!("{}\n{}", row.name, row.detail)
    })
}

/// Fallback talent tip when the host has not expanded spell text yet.
fn talent_node_tip(node: &crate::snapshot::TalentNodeSnap) -> Option<String> {
    if node.name.is_empty() && node.detail.is_empty() {
        return None;
    }
    let mut lines = Vec::new();
    if !node.name.is_empty() {
        lines.push(node.name.clone());
    }
    lines.push(format!("等级 {}/{}", node.rank, node.max_rank));
    if !node.detail.is_empty() {
        for part in node.detail.split(" · ") {
            let t = part.trim();
            if !t.is_empty() {
                lines.push(t.to_string());
            }
        }
    }
    if node.learnable {
        lines.push("点击学习".into());
    }
    Some(lines.join("\n"))
}

fn bag_face_tooltip(face: &crate::snapshot::BagFaceSnap) -> Option<String> {
    if !face.purchased {
        if face.buy_cost == 0 {
            return Some("未购买的银行背包栏".into());
        }
        let g = face.buy_cost / 10000;
        let s = (face.buy_cost / 100) % 100;
        let c = face.buy_cost % 100;
        return Some(format!("购买银行背包栏（{g}金{s}银{c}铜）"));
    }
    if face.empty {
        return Some("空背包栏（拖入背包物品）".into());
    }
    let slots = if face.num_slots > 0 {
        format!("（{}格）", face.num_slots)
    } else {
        String::new()
    };
    if face.name.is_empty() {
        Some(format!("背包{slots}"))
    } else {
        Some(format!("{}{slots}（点击卸下）", face.name))
    }
}

fn hover_tooltip(state: &UiState, snap: &Snapshot) -> Option<String> {
    let id = state.hover?;
    use crate::product::hit as phit;
    use crate::state::id;
    if (phit::GM_QUICK.0..phit::GM_QUICK.0 + 6).contains(&id.0) {
        let index = (id.0 - phit::GM_QUICK.0) as usize;
        let name = ["GM", "无敌", "飞行", "水上行走", "复活", "杀死"][index];
        return Some(if index < 4 {
            format!("{name}开关（当前：{}）", if state.gm_quick_enabled[index] { "开" } else { "关" })
        } else {
            name.to_string()
        });
    }
    // Host `enrich_hover_tooltip` fills rich tips into `snap.tooltip` for bags /
    // bank / merchant / equip / items search / craft products / talents, and
    // (when options spell tips are on) action-bar spells·items and buff/debuff
    // auras — prefer that over short names.
    let itemish = (id::BAG_BASE.0..id::BAG_BASE.0 + id::BAG_SLOT_COUNT).contains(&id.0)
        || (id::BANK_BASE.0..id::BANK_BASE.0 + id::BANK_SLOT_COUNT).contains(&id.0)
        || (id::BAG_FACE_BASE.0..id::BAG_FACE_BASE.0 + id::BAG_FACE_COUNT).contains(&id.0)
        || (id::BANK_BAG_FACE_BASE.0..id::BANK_BAG_FACE_BASE.0 + id::BANK_BAG_FACE_COUNT)
            .contains(&id.0)
        || (id::MERCHANT_BASE.0..id::MERCHANT_BASE.0 + 64).contains(&id.0)
        || (id::LOOT_BASE.0..id::LOOT_BASE.0 + 64).contains(&id.0)
        || (id::EQUIP_BASE.0..id::EQUIP_BASE.0 + 19).contains(&id.0)
        || (id::INSPECT_EQUIP_BASE.0..id::INSPECT_EQUIP_BASE.0 + 19).contains(&id.0)
        || (phit::ITEM_RESULT.0..phit::ITEM_RESULT.0 + 32).contains(&id.0)
        || (id::CRAFT_ROW_BASE.0..id::CRAFT_ROW_BASE.0 + 48).contains(&id.0);
    let action_or_aura = (id::ACTION_BASE.0..id::ACTION_BASE.0 + id::ACTION_SLOT_COUNT)
        .contains(&id.0)
        || id
            .0
            .checked_sub(id::AURA_BASE.0)
            .is_some_and(|o| o < 128 || (160..168).contains(&o));
    let talent_node = (id::TALENT_NODE_BASE.0..id::TALENT_NODE_BASE.0 + 64).contains(&id.0);
    if itemish || action_or_aura || talent_node {
        if let Some(t) = snap.tooltip.as_ref().filter(|s| !s.is_empty()) {
            return Some(t.clone());
        }
    }
    if talent_node {
        let i = (id.0 - id::TALENT_NODE_BASE.0) as usize;
        return snap.talent_nodes.get(i).and_then(talent_node_tip);
    }
    if (id::BAG_BASE.0..id::BAG_BASE.0 + id::BAG_SLOT_COUNT).contains(&id.0) {
        let i = (id.0 - id::BAG_BASE.0) as usize;
        let slot = snap.bag.get(i)?;
        if slot.empty || slot.name.is_empty() {
            return None;
        }
        return Some(if slot.count > 1 {
            format!("{} ×{}", slot.name, slot.count)
        } else {
            slot.name.clone()
        });
    }
    if (id::ACTION_BASE.0..id::ACTION_BASE.0 + id::ACTION_SLOT_COUNT).contains(&id.0) {
        let i = (id.0 - id::ACTION_BASE.0) as usize;
        let a = snap.actions.get(i)?;
        if a.icon.is_none() {
            return None;
        }
        return Some(if a.name.is_empty() {
            format!("动作 {}", i + 1)
        } else {
            a.name.clone()
        });
    }
    if (id::BANK_BASE.0..id::BANK_BASE.0 + id::BANK_SLOT_COUNT).contains(&id.0) {
        let i = (id.0 - id::BANK_BASE.0) as usize;
        let slot = snap.bank.get(i)?;
        if slot.empty || slot.name.is_empty() {
            return None;
        }
        return Some(slot.name.clone());
    }
    if (id::BAG_FACE_BASE.0..id::BAG_FACE_BASE.0 + id::BAG_FACE_COUNT).contains(&id.0) {
        return bag_face_tooltip(snap.bag_faces.get((id.0 - id::BAG_FACE_BASE.0) as usize)?);
    }
    if (id::BANK_BAG_FACE_BASE.0..id::BANK_BAG_FACE_BASE.0 + id::BANK_BAG_FACE_COUNT)
        .contains(&id.0)
    {
        return bag_face_tooltip(
            snap.bank_bag_faces
                .get((id.0 - id::BANK_BAG_FACE_BASE.0) as usize)?,
        );
    }
    if (id::MERCHANT_BASE.0..id::MERCHANT_BASE.0 + 64).contains(&id.0) {
        let i = (id.0 - id::MERCHANT_BASE.0) as usize;
        let idx = i + crate::input::npc_item_list_offset(state, "merchant", snap.merchant.len());
        return snap.merchant.get(idx).and_then(item_row_tip);
    }
    if (id::LOOT_BASE.0..id::LOOT_BASE.0 + 64).contains(&id.0) {
        let i = (id.0 - id::LOOT_BASE.0) as usize;
        let idx = i + crate::input::npc_item_list_offset(state, "loot", snap.loot.len());
        return snap.loot.get(idx).and_then(item_row_tip);
    }
    if (phit::ITEM_RESULT.0..phit::ITEM_RESULT.0 + 32).contains(&id.0) {
        let j = (id.0 - phit::ITEM_RESULT.0) as usize + crate::input::items_list_offset(state);
        let entry = *state.item_hits.get(j)?;
        let it = crate::product::items_catalog::get(entry)?;
        return Some(it.label().to_string());
    }
    if (id::CRAFT_ROW_BASE.0..id::CRAFT_ROW_BASE.0 + 48).contains(&id.0) {
        let vis = (id.0 - id::CRAFT_ROW_BASE.0) as usize;
        let row =
            crate::input::craft_snap_index(state, snap, vis).and_then(|i| snap.craft.get(i))?;
        if row.name.is_empty() && row.reagents.is_empty() {
            return None;
        }
        return Some(if row.reagents.is_empty() {
            row.name.clone()
        } else {
            let mats = row
                .reagents
                .iter()
                .map(crate::snapshot::CraftReagent::label)
                .collect::<Vec<_>>()
                .join("，");
            format!("{}\n{mats}", row.name)
        });
    }
    if (id::TRAINER_BASE.0..id::TRAINER_BASE.0 + 64).contains(&id.0) {
        let visual = (id.0 - id::TRAINER_BASE.0) as usize;
        let view = crate::input::trainer_view_indices(&snap.trainer, state.trainer_only_learnable);
        let off = crate::input::trainer_list_offset(state, snap);
        let idx = view.get(off + visual).copied().unwrap_or(visual + off);
        return snap.trainer.get(idx).and_then(item_row_tip);
    }
    if (phit::SPELL_CAST.0..phit::SPELL_CAST.0 + 32).contains(&id.0) {
        let j = (id.0 - phit::SPELL_CAST.0) as usize;
        let tab = state.spell_tab.min(snap.spell_tabs.len().saturating_sub(1));
        let base = snap.spell_tabs.get(tab).map(|t| t.offset).unwrap_or(0);
        // Same clamp as paint / cast — raw list_offset can overshoot after paging.
        let off = crate::input::spellbook_list_offset(state, snap);
        let idx = base + off + j;
        return snap.spells.get(idx).and_then(item_row_tip);
    }
    if (phit::ACH_ROW_BASE.0..phit::ACH_ROW_BASE.0 + 16).contains(&id.0) {
        let vis = (id.0 - phit::ACH_ROW_BASE.0) as usize;
        let ach_id = crate::input::ach_row_id_at(state, snap, vis)?;
        return crate::features::achievement_hover_tip(snap, ach_id);
    }
    if (id::REP_ROW_BASE.0..id::REP_ROW_BASE.0 + id::REP_ROW_COUNT).contains(&id.0) {
        let j = (id.0 - id::REP_ROW_BASE.0) as usize;
        let abs = j + state.list_offset("reputation");
        return snap.reputations.get(abs).and_then(reputation_row_tip);
    }
    if (id::CHAR_STAT_BASE.0..id::CHAR_STAT_BASE.0 + id::CHAR_STAT_COUNT).contains(&id.0) {
        let i = (id.0 - id::CHAR_STAT_BASE.0) as usize;
        return char_stat_tooltip(i, snap);
    }
    if (id::EQUIP_BASE.0..id::EQUIP_BASE.0 + 19).contains(&id.0) {
        let si = (id.0 - id::EQUIP_BASE.0) as usize;
        let eq = snap.equipment.get(si)?;
        if eq.empty {
            return Some(eq.label.to_string());
        }
        return Some(eq.name.clone());
    }
    if (id::INSPECT_EQUIP_BASE.0..id::INSPECT_EQUIP_BASE.0 + 19).contains(&id.0) {
        let si = (id.0 - id::INSPECT_EQUIP_BASE.0) as usize;
        let eq = snap.inspect.as_ref()?.equipment.get(si)?;
        if eq.empty {
            return Some(eq.label.to_string());
        }
        return Some(eq.name.clone());
    }
    let aura_off = id.0.checked_sub(id::AURA_BASE.0);
    if aura_off.is_some_and(|o| o < 128 || (160..168).contains(&o)) {
        return aura_tooltip(aura_off.unwrap(), snap);
    }
    if id == id::XP_BAR {
        return xp_bar_tooltip(snap);
    }
    // Farm trigger: tooltip only while a session is active (mode / radius / time / kills / copper).
    // Inactive trigger shows nothing — the chevron alone signals the dropdown.
    if id == id::FARM_DROPDOWN {
        return farm_active_tooltip(snap);
    }
    // Command-strip tips: name + default hotkey (matches `input::key` / host forwards).
    const STRIP: &[(u32, &str)] = &[
        (id::TOGGLE_BAGS.0, "背包 (B)"),
        (id::CMD_BANK.0, "银行 (U)"),
        (id::TOGGLE_CHARACTER.0, "角色 (C)"),
        (id::TOGGLE_SPELLBOOK.0, "法术 (P)"),
        (id::TOGGLE_TALENTS.0, "天赋 (N)"),
        (id::TOGGLE_MAP.0, "地图 (M)"),
        (id::CMD_ACHIEVE.0, "成就 (Y)"),
        (id::CMD_TELEPORT.0, "传送 (J)"),
        (id::CMD_ITEMS.0, "物品 (I)"),
        (id::CMD_COMPANIONS.0, "宠物 (X)"),
        (id::CMD_GM.0, "GM (G)"),
        (id::CMD_DUNGEON.0, "副本 (L)"),
        (id::TOGGLE_MENU.0, "菜单 (Esc)"),
        (id::TOGGLE_SKILLS.0, "技能 (K)"),
        (id::TOGGLE_REPUTATION.0, "声望 (R)"),
        (id::TRACK_HERBS.0, "寻找草药"),
        (id::TRACK_MINERALS.0, "寻找矿物"),
    ];
    if let Some((_, tip)) = STRIP.iter().find(|(hid, _)| *hid == id.0) {
        return Some((*tip).to_string());
    }
    snap.tooltip.clone()
}

fn reputation_row_tip(row: &crate::snapshot::RepSnap) -> Option<String> {
    if row.is_header || row.name.is_empty() {
        return None;
    }
    let mut lines = vec![row.name.clone()];
    if !row.rank_label.is_empty() {
        lines.push(format!(
            "{}  {}/{}",
            row.rank_label, row.value, row.max
        ));
    }
    if row.at_war {
        lines.push("交战中".into());
    }
    if !row.description.is_empty() {
        lines.push(row.description.clone());
    }
    Some(lines.join("\n"))
}

/// XP strip hover: current / next-level, percent, remaining, optional rested pool.
fn xp_bar_tooltip(snap: &Snapshot) -> Option<String> {
    // Stock hides the strip at 60; we still paint it — tip says 满级 when there is no next.
    if snap.player.level >= 60 || snap.xp_max <= 0.0 {
        return Some("经验\n已满级".into());
    }
    let cur = snap.xp.round().max(0.0) as u32;
    let max = snap.xp_max.round().max(1.0) as u32;
    let pct = 100.0 * snap.xp / snap.xp_max;
    let need = max.saturating_sub(cur);
    let mut tip = format!("经验\n{cur} / {max}（{pct:.1}%）\n还需 {need}");
    if snap.xp_rested > 0.0 {
        tip.push_str(&format!(
            "\n休息经验 {}",
            snap.xp_rested.round().max(0.0) as u32
        ));
    }
    Some(tip)
}

/// Farm trigger hover while a session is active: mode, radius, elapsed time, kills, copper.
/// Returns `None` when idle — the trigger then shows no tooltip (see `hud::farm_bar`).
fn farm_active_tooltip(snap: &Snapshot) -> Option<String> {
    let f = &snap.farm;
    if !f.active {
        return None;
    }
    let mut tip = format!(
        "挂机\n模式：{}",
        if f.mode.is_empty() { "打怪" } else { &f.mode }
    );
    if f.radius > 0 {
        tip.push_str(&format!("\n半径：{}码", f.radius));
    }
    tip.push_str(&format!("\n时长：{}", format_clock_farm(f.elapsed_secs)));
    if f.kills > 0 {
        tip.push_str(&format!("\n击杀：{}", f.kills));
    }
    if f.copper_delta != 0 {
        let sign = if f.copper_delta > 0 { "+" } else { "" };
        tip.push_str(&format!(
            "\n铜币：{sign}{}",
            copper_farm_fmt(f.copper_delta.unsigned_abs() as u32)
        ));
    }
    Some(tip)
}

fn format_clock_farm(secs: u32) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

fn copper_farm_fmt(copper: u32) -> String {
    let g = copper / 10000;
    let s = (copper / 100) % 100;
    let c = copper % 100;
    if g > 0 {
        format!("{g}g{s:02}s")
    } else if s > 0 {
        format!("{s}s{c:02}c")
    } else {
        format!("{c}c")
    }
}

/// Paperdoll primary / armor hover: total (base +bonus), then concrete combat numbers
/// (crit / dodge / AP / DR / …) plus a short class note where useful.
fn char_stat_tooltip(index: usize, snap: &Snapshot) -> Option<String> {
    use crate::snapshot::StatParts;

    let (name, parts, kind): (&str, StatParts, StatTipKind) = match index {
        0 => ("力量", snap.char_stats.strength, StatTipKind::Strength),
        1 => ("敏捷", snap.char_stats.agility, StatTipKind::Agility),
        2 => ("耐力", snap.char_stats.stamina, StatTipKind::Stamina),
        3 => ("智力", snap.char_stats.intellect, StatTipKind::Intellect),
        4 => ("精神", snap.char_stats.spirit, StatTipKind::Spirit),
        5 => ("护甲", snap.char_stats.armor, StatTipKind::Armor),
        _ => return None,
    };

    let mut tip = format_stat_tip_header(name, &parts);
    tip.push('\n');
    tip.push_str(&stat_benefit_numbers(kind, snap));
    Some(tip)
}

#[derive(Clone, Copy)]
enum StatTipKind {
    Strength,
    Agility,
    Stamina,
    Intellect,
    Spirit,
    Armor,
}

fn format_stat_tip_header(name: &str, parts: &crate::snapshot::StatParts) -> String {
    if !parts.has_bonus() {
        return format!("{name} {}", parts.value);
    }
    let mut s = format!("{name} {} ({}", parts.value, parts.base);
    if parts.pos > 0 {
        s.push_str(&format!(" +{}", parts.pos));
    }
    if parts.neg < 0 {
        s.push_str(&format!(" {}", parts.neg));
    }
    s.push(')');
    s
}

fn format_pct(label: &str, pct: f32) -> String {
    format!("{label}：{pct:.2}%")
}

/// Stock `PaperDollFrame_SetArmor` reduction vs a same-level attacker.
fn armor_reduction_pct(effective_armor: i32, level: u8) -> f32 {
    let level = level.max(1) as f32;
    let armor = effective_armor.max(0) as f32;
    let x = armor / (85.0 * level + 400.0);
    100.0 * (x / (x + 1.0))
}

/// 1.12 `Unit::GetSpellCritFromIntellect` (intellect contribution only; no aura mods).
fn spell_crit_from_intellect(class_id: u8, intellect: i32, level: u8) -> Option<f32> {
    // (base, rate0, rate1) per class; unused / non-casters return None.
    let (base, rate0, rate1) = match class_id {
        2 | 8 => (3.70, 14.77, 0.65), // paladin / mage
        5 => (2.97, 10.03, 0.82),     // priest
        7 => (3.54, 11.51, 0.80),     // shaman
        9 => (3.18, 11.30, 0.82),     // warlock
        11 => (3.33, 12.41, 0.79),    // druid
        _ => return None,
    };
    let level = level.max(1) as f32;
    let ratio = rate0 + rate1 * level;
    if ratio <= 0.0 {
        return None;
    }
    Some((base + intellect.max(0) as f32 / ratio).max(0.0))
}

/// Concrete benefit lines for a primary / armor row.
fn stat_benefit_numbers(kind: StatTipKind, snap: &Snapshot) -> String {
    const AP_PER_DPS: f32 = 14.0; // ATTACK_POWER_MAGIC_NUMBER
    let st = &snap.char_stats;
    let mut lines: Vec<String> = Vec::new();
    match kind {
        StatTipKind::Strength => {
            lines.push(format!("近战攻击强度：{}", st.melee_ap));
            lines.push(format!(
                "近战每秒伤害 +{:.1}",
                st.melee_ap as f32 / AP_PER_DPS
            ));
            if st.block > 0.0 {
                lines.push(format_pct("格挡几率", st.block));
            }
            match snap.player.class_id {
                1 | 2 | 7 => lines.push("盾牌格挡时可减免更多伤害。".into()),
                _ => {}
            }
        }
        StatTipKind::Agility => {
            lines.push(format_pct("近战暴击", st.melee_crit));
            lines.push(format_pct("远程暴击", st.ranged_crit));
            lines.push(format_pct("闪躲", st.dodge));
            match snap.player.class_id {
                3 | 4 => {
                    lines.push(format!("近战攻击强度：{}", st.melee_ap));
                    lines.push(format!("远程攻击强度：{}", st.ranged_ap));
                }
                _ => {
                    if st.ranged_ap > 0 {
                        lines.push(format!("远程攻击强度：{}", st.ranged_ap));
                    }
                }
            }
        }
        StatTipKind::Stamina => {
            if snap.player.health_max > 0.0 {
                lines.push(format!("生命值上限：{:.0}", snap.player.health_max));
            } else {
                lines.push("提高生命值上限。".into());
            }
        }
        StatTipKind::Intellect => {
            if snap.player.power_type == 0 && snap.player.power_max > 0.0 {
                lines.push(format!("法力值上限：{:.0}", snap.player.power_max));
            }
            if let Some(pct) = spell_crit_from_intellect(
                snap.player.class_id,
                st.intellect.value,
                snap.player.level,
            ) {
                lines.push(format_pct("法术暴击（智力）", pct));
            } else {
                lines.push("提高武器技能熟练度提升速度。".into());
            }
        }
        StatTipKind::Spirit => {
            lines.push("提高生命值和法力值回复速度。".into());
        }
        StatTipKind::Armor => {
            let pct = armor_reduction_pct(st.armor.value, snap.player.level);
            lines.push("降低受到的物理伤害（与攻击者等级有关）。".into());
            lines.push(format!(
                "受到等级{}的敌人攻击时减免伤害：{:.1}%",
                snap.player.level.max(1),
                pct
            ));
        }
    }
    lines.join("\n")
}

fn aura_tooltip(global: u32, snap: &Snapshot) -> Option<String> {
    let (u, local) = if global < 32 {
        (&snap.player, global)
    } else if global < 64 {
        (&snap.target, global - 32)
    } else if global < 96 {
        (&snap.pet, global - 64)
    } else if global < 128 {
        let pi = (global - 96) / 8;
        let li = (global - 96) % 8;
        let u = snap.party.get(pi as usize)?;
        return ordered_aura_name(u, li as usize);
    } else if (160..168).contains(&global) {
        (&snap.targettarget, global - 160)
    } else {
        return None;
    };
    ordered_aura_name(u, local as usize)
}

fn ordered_aura_name(u: &crate::snapshot::UnitSnap, index: usize) -> Option<String> {
    let a = ordered_aura_at(u, index)?;
    match a.remaining_secs {
        Some(secs) => Some(format!(
            "{}\n{}",
            a.name,
            crate::hud::format_aura_remaining(secs)
        )),
        None => Some(a.name.clone()),
    }
}

/// Same helpful-then-harmful order the unit-frame aura hits use (8+8).
pub fn ordered_aura_at(
    u: &crate::snapshot::UnitSnap,
    index: usize,
) -> Option<&crate::snapshot::AuraSnap> {
    let mut helpful: Vec<_> = u.auras.iter().filter(|a| a.helpful).collect();
    let mut harmful: Vec<_> = u.auras.iter().filter(|a| !a.helpful).collect();
    helpful.truncate(8);
    harmful.truncate(8);
    let show: Vec<_> = helpful.into_iter().chain(harmful).collect();
    show.get(index).copied()
}

/// Resolve a painted aura hit (`AURA_BASE` offset) to the snap row.
pub fn aura_at_global(snap: &Snapshot, global: u32) -> Option<&crate::snapshot::AuraSnap> {
    let (u, local) = if global < 32 {
        (&snap.player, global)
    } else if global < 64 {
        (&snap.target, global - 32)
    } else if global < 96 {
        (&snap.pet, global - 64)
    } else if global < 128 {
        let pi = (global - 96) / 8;
        let li = (global - 96) % 8;
        (snap.party.get(pi as usize)?, li)
    } else if (160..168).contains(&global) {
        (&snap.targettarget, global - 160)
    } else {
        return None;
    };
    ordered_aura_at(u, local as usize)
}

#[cfg(test)]
mod strip_tip_tests {
    use super::*;
    use crate::state::id;

    #[test]
    fn command_strip_tips_include_default_hotkeys() {
        let snap = Snapshot::default();
        let mut state = UiState::default();
        let cases = [
            (id::TOGGLE_BAGS, "背包 (B)"),
            (id::CMD_BANK, "银行 (U)"),
            (id::TOGGLE_CHARACTER, "角色 (C)"),
            (id::TOGGLE_SPELLBOOK, "法术 (P)"),
            (id::TOGGLE_TALENTS, "天赋 (N)"),
            (id::TOGGLE_MAP, "地图 (M)"),
            (id::CMD_ACHIEVE, "成就 (Y)"),
            (id::CMD_TELEPORT, "传送 (J)"),
            (id::CMD_ITEMS, "物品 (I)"),
            (id::CMD_COMPANIONS, "宠物 (X)"),
            (id::CMD_GM, "GM (G)"),
            (id::CMD_DUNGEON, "副本 (L)"),
        ];
        for (hid, want) in cases {
            state.hover = Some(hid);
            assert_eq!(hover_tooltip(&state, &snap).as_deref(), Some(want));
        }
    }

    #[test]
    fn xp_bar_hover_shows_progress_and_rested() {
        use crate::snapshot::UnitSnap;
        let mut snap = Snapshot::default();
        snap.player = UnitSnap {
            level: 12,
            ..Default::default()
        };
        snap.xp = 1234.0;
        snap.xp_max = 5678.0;
        snap.xp_rested = 1400.0;
        let mut state = UiState::default();
        state.hover = Some(id::XP_BAR);
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("经验\n1234 / 5678（21.7%）\n还需 4444\n休息经验 1400")
        );
        snap.xp_rested = 0.0;
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("经验\n1234 / 5678（21.7%）\n还需 4444")
        );
        snap.player.level = 60;
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("经验\n已满级")
        );
    }

    #[test]
    fn talent_node_hover_prefers_host_tip_and_falls_back() {
        use crate::snapshot::TalentNodeSnap;
        let mut snap = Snapshot::default();
        snap.talent_nodes = vec![TalentNodeSnap {
            name: "强化火球术".into(),
            rank: 2,
            max_rank: 5,
            detail: "需要火焰专精 5 点".into(),
            learnable: true,
            display_spell: 11069,
            next_spell: 12341,
            ..Default::default()
        }];
        let mut state = UiState::default();
        state.hover = Some(id::TALENT_NODE_BASE);
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("强化火球术\n等级 2/5\n需要火焰专精 5 点\n点击学习")
        );
        snap.tooltip = Some(
            "强化火球术\n等级 2/5\n使你的火球术施法时间减少0.2秒。\n下一级：\n使你的火球术施法时间减少0.3秒。\n点击学习"
                .into(),
        );
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some(
                "强化火球术\n等级 2/5\n使你的火球术施法时间减少0.2秒。\n下一级：\n使你的火球术施法时间减少0.3秒。\n点击学习"
            )
        );
    }

    #[test]
    fn action_and_aura_hover_prefer_host_spell_tip() {
        use crate::snapshot::{ActionSlot, AuraSnap, UnitSnap};
        let mut snap = Snapshot::default();
        snap.actions = vec![ActionSlot {
            icon: Some("Spell_Fire".into()),
            name: "火球术".into(),
            spell_id: 133,
            ..Default::default()
        }];
        snap.player = UnitSnap {
            exists: true,
            auras: vec![AuraSnap {
                icon: Some("Spell_Holy".into()),
                name: "真言术：盾".into(),
                helpful: true,
                spell_id: 17,
                stacks: 1,
                remaining_secs: Some(12),
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut state = UiState::default();
        state.hover = Some(id::ACTION_BASE);
        assert_eq!(hover_tooltip(&state, &snap).as_deref(), Some("火球术"));
        snap.tooltip = Some("火球术\n对敌人造成火焰伤害。".into());
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("火球术\n对敌人造成火焰伤害。")
        );

        snap.tooltip = None;
        state.hover = Some(id::AURA_BASE);
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("真言术：盾\n12s")
        );
        snap.tooltip = Some("真言术：盾\n吸收伤害。\n12s".into());
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("真言术：盾\n吸收伤害。\n12s")
        );
    }

    #[test]
    fn craft_row_hover_prefers_host_product_tip() {
        use crate::snapshot::CraftRow;
        let mut snap = Snapshot::default();
        snap.craft = vec![CraftRow {
            name: "铜锭".into(),
            product_entry: 2840,
            reagents: vec![crate::snapshot::CraftReagent {
                name: "铜矿石".into(),
                need: 1,
                have: 2,
            }],
            spell_id: 2657,
            available: true,
            num_available: 2,
            ..Default::default()
        }];
        let mut state = UiState::default();
        state.craft_open = true;
        state.hover = Some(id::CRAFT_ROW_BASE);
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("铜锭\n铜矿石×1")
        );
        snap.tooltip = Some("|cQ1铜锭\n制造物品".into());
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("|cQ1铜锭\n制造物品"),
            "host enrich wins over name+reagents"
        );
    }

    #[test]
    fn merchant_hover_prefers_host_tip_and_survives_stale_list_offset() {
        use crate::snapshot::ItemRow;
        let mut snap = Snapshot::default();
        snap.merchant = vec![ItemRow {
            name: "亚麻布".into(),
            spell_id: 2589,
            price: 50,
            ..Default::default()
        }];
        let mut state = UiState::default();
        state.merchant_open = true;
        // Overshot › on a one-row merchant list — paint clamps to 0; tip must too.
        state.set_list_offset("merchant", 24);
        state.hover = Some(id::MERCHANT_BASE);
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("亚麻布"),
            "clamped offset still finds the painted row"
        );
        snap.tooltip = Some("|cQ1亚麻布\n材料".into());
        assert_eq!(
            hover_tooltip(&state, &snap).as_deref(),
            Some("|cQ1亚麻布\n材料"),
            "host enrich wins over short name"
        );
    }
}

#[cfg(test)]
mod char_stat_tip_tests {
    use super::*;
    use crate::snapshot::StatParts;

    #[test]
    fn parts_split_raw_into_base_and_value() {
        let p = StatParts::from_raw(225, 105, 0);
        assert_eq!((p.base, p.pos, p.neg, p.value), (120, 105, 0, 225));
        assert!(p.has_bonus());
    }

    #[test]
    fn tip_header_names_total_and_decomposition() {
        let p = StatParts::from_raw(225, 105, 0);
        assert_eq!(format_stat_tip_header("力量", &p), "力量 225 (120 +105)");
        let plain = StatParts::from_raw(80, 0, 0);
        assert_eq!(format_stat_tip_header("敏捷", &plain), "敏捷 80");
    }

    #[test]
    fn armor_tip_reports_same_level_reduction() {
        // Stock formula: armor / (85*level+400), then 100 * x/(x+1).
        assert!((armor_reduction_pct(2965, 60) - 35.0).abs() < 0.05);
    }

    #[test]
    fn warrior_strength_tip_lists_attack_power() {
        let tip = char_stat_tooltip(0, &{
            let mut s = Snapshot::default();
            s.player.class_id = 1;
            s.player.level = 60;
            s.char_stats.strength = StatParts::from_raw(225, 105, 0);
            s.char_stats.melee_ap = 800;
            s.char_stats.block = 5.25;
            s
        })
        .unwrap();
        assert!(tip.contains("力量 225 (120 +105)"));
        assert!(tip.contains("近战攻击强度：800"));
        assert!(tip.contains("格挡几率：5.25%"));
        assert!(tip.contains("盾牌格挡"));
    }

    #[test]
    fn agility_tip_lists_crit_and_dodge() {
        let tip = char_stat_tooltip(1, &{
            let mut s = Snapshot::default();
            s.player.class_id = 4;
            s.char_stats.agility = StatParts::from_raw(150, 0, 0);
            s.char_stats.melee_crit = 12.34;
            s.char_stats.ranged_crit = 15.0;
            s.char_stats.dodge = 7.25;
            s.char_stats.melee_ap = 400;
            s.char_stats.ranged_ap = 350;
            s
        })
        .unwrap();
        assert!(tip.contains("近战暴击：12.34%"));
        assert!(tip.contains("远程暴击：15.00%"));
        assert!(tip.contains("闪躲：7.25%"));
    }

    #[test]
    fn armor_row_tip_includes_reduction_percent() {
        let tip = char_stat_tooltip(5, &{
            let mut s = Snapshot::default();
            s.player.level = 60;
            s.char_stats.armor = StatParts::from_raw(2965, 0, 0);
            s
        })
        .unwrap();
        assert!(tip.starts_with("护甲 2965"));
        assert!(tip.contains("减免伤害：35.0%"));
    }

    #[test]
    fn mage_intellect_tip_estimates_spell_crit() {
        let tip = char_stat_tooltip(3, &{
            let mut s = Snapshot::default();
            s.player.class_id = 8;
            s.player.level = 60;
            s.player.power_type = 0;
            s.player.power_max = 3200.0;
            s.char_stats.intellect = StatParts::from_raw(200, 0, 0);
            s
        })
        .unwrap();
        assert!(tip.contains("法力值上限：3200"));
        assert!(tip.contains("法术暴击（智力）"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{click, click_snap, hit_test, right_click_hit, Action};
    use crate::product::hit as phit;
    use crate::quad::HitId;
    use crate::quad::Rect;
    use crate::snapshot::{ActionSlot, BagPage, BagSlot, GossipOptionSnap, ItemRow, UnitSnap};
    use crate::state::id;
    use crate::state::UnitMenuKind;

    fn filled_snap() -> Snapshot {
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        snap.player = UnitSnap {
            name: "Probe".into(),
            level: 60,
            class_id: 1,
            exists: true,
            health: 100.0,
            health_max: 100.0,
            power: 100.0,
            power_max: 100.0,
            select_token: "player".into(),
            ..Default::default()
        };
        snap.actions = (0..12)
            .map(|i| ActionSlot {
                icon: Some(format!("Ability_{i}")),
                name: format!("Spell {i}"),
                usable: true,
                ..Default::default()
            })
            .collect();
        snap.bag = (0..16)
            .map(|i| BagSlot {
                icon: if i < 3 {
                    Some("INV_Misc_Bag".into())
                } else {
                    None
                },
                name: if i < 3 {
                    format!("Item {i}")
                } else {
                    String::new()
                },
                count: if i < 3 { 1 } else { 0 },
                empty: i >= 3,
                ..Default::default()
            })
            .collect();
        snap.bag_pages = vec![BagPage {
            title: "背包".into(),
            slots: snap.bag.clone(),
            ..Default::default()
        }];
        snap.spells = vec![ItemRow {
            name: "Fireball".into(),
            spell_id: 133,
            icon: Some("Spell_Fire".into()),
            ..Default::default()
        }];
        snap.bag_free = 13;
        snap.bag_used = 3;
        snap.bag_max = 16;
        snap.clock = "12:00".into();
        snap.zone = "Elwynn".into();
        snap
    }

    fn has_hit(frame: &Frame, id: HitId) -> bool {
        frame.hits.iter().any(|h| h.id == id)
    }

    fn hit_center(frame: &Frame, id: HitId) -> (f32, f32) {
        let h = crate::hitmap::first_hit(frame, id).unwrap_or_else(|| panic!("missing hit {id:?}"));
        (h.rect.x + h.rect.w * 0.5, h.rect.y + h.rect.h * 0.5)
    }

    fn assert_on_screen(frame: &Frame, id: HitId, sw: f32, sh: f32) {
        let h = crate::hitmap::first_hit(frame, id).unwrap_or_else(|| panic!("missing hit {id:?}"));
        assert!(
            h.rect.w > 0.0 && h.rect.h > 0.0,
            "{id:?} empty rect {:?}",
            h.rect
        );
        assert!(
            h.rect.x < sw && h.rect.y < sh && h.rect.right() > 0.0 && h.rect.bottom() > 0.0,
            "{id:?} off-screen {:?} in {sw}x{sh}",
            h.rect
        );
    }

    #[test]
    fn world_frame_has_action_bar_hits() {
        let mut state = UiState::default();
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        let frame = paint(Mode::World, &mut state, &snap);
        assert!(frame.quads.len() > 10);
        assert!(frame.hits.iter().any(|h| h.id.0 >= id::ACTION_BASE.0));
    }

    #[test]
    fn click_toggles_bags() {
        let mut state = UiState::default();
        assert!(!state.bags_open);
        click(&mut state, id::TOGGLE_BAGS);
        assert!(state.bags_open);
    }

    #[test]
    fn merchant_opens_bags_and_closes_them_unless_preopened() {
        let mut state = UiState::default();
        state.set_merchant_open(true);
        assert!(state.merchant_open);
        assert!(state.bags_open, "vendor open brings bags up");
        state.set_merchant_open(false);
        assert!(!state.merchant_open);
        assert!(!state.bags_open, "vendor close dismisses bags it opened");

        state.bags_open = true;
        state.set_merchant_open(true);
        assert!(state.bags_open);
        state.set_merchant_open(false);
        assert!(
            state.bags_open,
            "bags the player already had open survive vendor close"
        );
    }

    #[test]
    fn filled_snap_product_panels_emit_close_and_cta_hits() {
        let snap = filled_snap();
        let mut state = UiState::default();

        let base = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&base, id::TOGGLE_BAGS));
        assert!(has_hit(&base, id::CMD_BANK));
        assert!(has_hit(&base, id::CMD_TELEPORT));
        assert!(has_hit(&base, id::CMD_ITEMS));
        assert!(has_hit(&base, id::CMD_DUNGEON));
        assert!(has_hit(&base, HitId(id::ACTION_BASE.0)));

        state.bags_open = true;
        let bags = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&bags, id::PANEL_CLOSE));
        assert!(has_hit(&bags, id::BAG_SORT));
        assert!(has_hit(&bags, HitId(id::BAG_BASE.0)));

        state.close_all_panels();
        state.teleport_open = true;
        let tele = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&tele, id::PANEL_CLOSE));
        assert!(has_hit(&tele, phit::TELE_SEARCH));
        assert!(has_hit(&tele, phit::TELE_GO_COORDS));
        assert!(has_hit(&tele, phit::TELE_BACK));

        state.close_all_panels();
        state.items_open = true;
        let items = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&items, id::PANEL_CLOSE));
        assert!(has_hit(&items, phit::ITEM_SEARCH));
        assert!(has_hit(&items, phit::ITEM_CLEAR));

        state.close_all_panels();
        state.dungeon_open = true;
        let dungeon = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&dungeon, id::PANEL_CLOSE));
        assert!(has_hit(&dungeon, phit::DUNGEON_TAB_LIST));
        assert!(has_hit(&dungeon, phit::DUNGEON_TAB_MAP));
        assert!(has_hit(&dungeon, phit::DUNGEON_GO));
        assert!(has_hit(&dungeon, phit::DUNGEON_RESET));

        state.close_all_panels();
        state.gm_open = true;
        let gm = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&gm, id::PANEL_CLOSE));
        assert!(has_hit(&gm, phit::GM));
        // Single page: every section's buttons are hits (last button = index 30).
        assert!(has_hit(&gm, HitId(phit::GM.0 + 4)));
        assert!(has_hit(
            &gm,
            HitId(phit::GM.0 + (product::GM_BTNS.len() as u32 - 1))
        ));
    }

    #[test]
    fn gossip_hides_pager_when_one_page_and_sizes_to_content() {
        let mut snap = filled_snap();
        snap.gossip_text =
            "现在还不是让你长眠的时候。我会帮你起死回生……但你也要为此付出一些代价。".into();
        snap.gossip = vec![GossipOptionSnap {
            label: "让我复活吧。".into(),
            icon_type: "healer".into(),
            ..Default::default()
        }];
        let mut state = UiState::default();
        state.gossip_open = true;
        let frame = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&frame, id::PANEL_CLOSE));
        assert!(has_hit(&frame, HitId(id::GOSSIP_BASE.0)));
        assert!(
            !has_hit(&frame, id::LIST_PREV) && !has_hit(&frame, id::LIST_NEXT),
            "‹ › must stay off when options fit one page"
        );
        let seat = state
            .panel_seats
            .iter()
            .find(|(k, _, _)| k == "gossip")
            .expect("gossip seat");
        assert!(
            seat.1.h < 180.0,
            "short gossip must not keep the old 180px floor, got {}",
            seat.1.h
        );

        // Past VIS=16 → pager appears.
        snap.gossip = (0..17)
            .map(|i| GossipOptionSnap {
                label: format!("选项 {i}"),
                icon_type: "gossip".into(),
                ..Default::default()
            })
            .collect();
        let mut state = UiState::default();
        state.gossip_open = true;
        let long = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&long, id::LIST_PREV));
        assert!(has_hit(&long, id::LIST_NEXT));
    }

    #[test]
    fn dock_and_feature_clicks_yield_actions() {
        let snap = filled_snap();
        let mut state = UiState::default();

        assert_eq!(
            click_snap(&mut state, id::TOGGLE_BAGS, &snap),
            Action::ToggleBags
        );
        assert!(state.bags_open);

        assert_eq!(
            click_snap(&mut state, id::CMD_TELEPORT, &snap),
            Action::OpenTeleport
        );
        assert!(state.teleport_open);
        // Panels stack: opening teleport keeps the bags open.
        assert!(state.bags_open);

        assert_eq!(
            click_snap(&mut state, id::CMD_ITEMS, &snap),
            Action::OpenItems
        );
        assert!(state.items_open);

        assert_eq!(
            click_snap(&mut state, id::CMD_DUNGEON, &snap),
            Action::OpenDungeon
        );
        assert!(state.dungeon_open);
        // Row name /「重置」must reach the host feat path (`.go` / `.instance reset`).
        assert_eq!(
            click_snap(&mut state, phit::DUNGEON_GO, &snap),
            Action::FeatCmd(phit::DUNGEON_GO.0)
        );
        assert_eq!(
            click_snap(&mut state, phit::DUNGEON_RESET, &snap),
            Action::FeatCmd(phit::DUNGEON_RESET.0)
        );

        assert_eq!(
            click_snap(&mut state, id::TOGGLE_CHARACTER, &snap),
            Action::ToggleCharacter
        );
        assert!(state.character_open);
        // Panels stack: opening the character sheet keeps the dungeon panel open.
        assert!(state.dungeon_open);

        assert_eq!(
            click_snap(&mut state, id::TOGGLE_SPELLBOOK, &snap),
            Action::ToggleSpellbook
        );
        assert_eq!(
            click_snap(&mut state, id::TOGGLE_MAP, &snap),
            Action::ToggleMap
        );
        assert_eq!(
            click_snap(&mut state, id::TOGGLE_MENU, &snap),
            Action::ToggleEsc
        );
        assert!(state.esc_open);
    }

    #[test]
    fn paint_hit_test_click_snap_full_path() {
        let snap = filled_snap();
        // Each case starts clean: open panels can cover the dock strip.
        for (hid, want) in [
            (id::TOGGLE_BAGS, Action::ToggleBags),
            (id::CMD_TELEPORT, Action::OpenTeleport),
            (id::CMD_ITEMS, Action::OpenItems),
        ] {
            let mut state = UiState::default();
            let frame = paint(Mode::World, &mut state, &snap);
            let (x, y) = hit_center(&frame, hid);
            assert_eq!(
                hit_test(&frame, x, y),
                Some(hid),
                "{hid:?} center ({x},{y}) must win hit_test"
            );
            assert_eq!(
                click_snap(&mut state, hit_test(&frame, x, y).unwrap(), &snap),
                want
            );
        }
    }

    #[test]
    fn key_hits_stay_in_geometry_bands() {
        for (sw, sh) in [(1280.0_f32, 800.0), (1600.0, 960.0)] {
            let mut snap = filled_snap();
            snap.screen_w = sw;
            snap.screen_h = sh;
            let mut state = UiState::default();
            let frame = paint(Mode::World, &mut state, &snap);

            assert_on_screen(&frame, id::TOGGLE_BAGS, sw, sh);
            assert_on_screen(&frame, id::CMD_TELEPORT, sw, sh);
            assert_on_screen(&frame, HitId(id::ACTION_BASE.0), sw, sh);

            let bags = crate::hitmap::first_hit(&frame, id::TOGGLE_BAGS).unwrap();
            // Command strip sits in the bottom-right, sized like MultiBarRight.
            assert!(
                bags.rect.x > sw * 0.45,
                "TOGGLE_BAGS expected right half, got {:?}",
                bags.rect
            );
            assert!(
                bags.rect.y > sh * 0.7,
                "TOGGLE_BAGS expected bottom band, got {:?}",
                bags.rect
            );
            let right_bar =
                crate::hitmap::first_hit(&frame, HitId(id::ACTION_BASE.0 + 36)).unwrap();
            assert!(
                (bags.rect.w - right_bar.rect.w).abs() < 0.5
                    && (bags.rect.h - right_bar.rect.h).abs() < 0.5,
                "TOGGLE_BAGS size {:?} should match right bar {:?}",
                bags.rect,
                right_bar.rect
            );

            let tele = crate::hitmap::first_hit(&frame, id::CMD_TELEPORT).unwrap();
            assert!(
                tele.rect.x > sw * 0.45 && tele.rect.y > sh * 0.7,
                "CMD_TELEPORT expected bottom-right, got {:?}",
                tele.rect
            );

            let action = crate::hitmap::first_hit(&frame, HitId(id::ACTION_BASE.0)).unwrap();
            // Main action bar sits near the bottom edge (center cluster).
            assert!(
                action.rect.y > sh * 0.7,
                "ACTION_BASE expected bottom band, got {:?}",
                action.rect
            );
            assert!(
                action.rect.x > sw * 0.15 && action.rect.x < sw * 0.6,
                "ACTION_BASE expected centered band, got {:?}",
                action.rect
            );
            // 主上 + left + right bars.
            assert!(
                crate::hitmap::first_hit(&frame, HitId(id::ACTION_BASE.0 + 12)).is_some(),
                "missing 主上 bar slot"
            );
            assert!(
                crate::hitmap::first_hit(&frame, HitId(id::ACTION_BASE.0 + 24)).is_some(),
                "missing left bar slot"
            );
            assert!(
                crate::hitmap::first_hit(&frame, HitId(id::ACTION_BASE.0 + 36)).is_some(),
                "missing right bar slot"
            );

            state.bags_open = true;
            let bags_frame = paint(Mode::World, &mut state, &snap);
            assert_on_screen(&bags_frame, id::PANEL_CLOSE, sw, sh);
            let close = crate::hitmap::first_hit(&bags_frame, id::PANEL_CLOSE).unwrap();
            assert!(
                close.rect.y < sh * 0.6,
                "bags PANEL_CLOSE expected upper panel band, got {:?}",
                close.rect
            );
        }
    }

    #[test]
    fn target_right_click_opens_observe_menu() {
        let mut snap = filled_snap();
        snap.target = UnitSnap {
            name: "Ally".into(),
            level: 60,
            class_id: 1,
            race_id: 1,
            exists: true,
            health: 80.0,
            health_max: 100.0,
            guid: 42,
            select_token: "target".into(),
            ..Default::default()
        };
        let mut state = UiState::default();
        let frame = paint(Mode::World, &mut state, &snap);
        // No floating spyglass under the target frame.
        assert!(
            crate::hitmap::first_hit(&frame, id::UNIT_MENU_INSPECT).is_none(),
            "观察 is menu-only, not a HUD button"
        );
        let anchor = Rect::new(100.0, 100.0, 120.0, 40.0);
        assert_eq!(
            right_click_hit(&mut state, id::UNIT_TARGET, &snap, Some(anchor)),
            Some(Action::None)
        );
        let menu = state.unit_menu.as_ref().expect("menu open");
        assert_eq!(menu.kind, UnitMenuKind::Target);
        assert_eq!(menu.title, "Ally");
        let frame = paint(Mode::World, &mut state, &snap);
        assert!(crate::hitmap::first_hit(&frame, id::UNIT_MENU_INSPECT).is_some());
        assert_eq!(
            click_snap(&mut state, id::UNIT_MENU_INSPECT, &snap),
            Action::OpenInspect
        );
        assert!(state.inspect_open);
        assert!(state.unit_menu.is_none());
    }

    #[test]
    fn panel_title_drags_and_persists_offset() {
        use crate::input::{begin_panel_drag, end_panel_drag, update_panel_drag};
        let mut state = UiState::default();
        state.spellbook_open = true;
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        let frame = paint(Mode::World, &mut state, &snap);
        assert!(frame.hits.iter().any(|h| h.id == id::PANEL_DRAG));
        assert!(frame.hits.iter().any(|h| h.id == id::PANEL_BODY));
        let bar = state.drag_bars.iter().find(|(k, _, _)| k == "spellbook");
        let (_, rect, _) = bar.expect("spellbook drag bar");
        let x = rect.x + rect.w * 0.5;
        let y = rect.y + 8.0;
        assert!(begin_panel_drag(&mut state, x, y));
        update_panel_drag(&mut state, x + 40.0, y + 25.0);
        assert!(end_panel_drag(&mut state));
        let (dx, dy) = state.layout.offset("spellbook");
        assert!((dx - 40.0).abs() < 0.1);
        assert!((dy - 25.0).abs() < 0.1);
    }

    #[test]
    fn glue_status_dialog_paints_adapta_modal() {
        use crate::snapshot::{ConfirmDialogSnap, ConfirmKind};
        let mut state = UiState::default();
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        snap.modal = Some(ConfirmDialogSnap {
            kind: ConfirmKind::GlueDialog,
            title: "请稍候".into(),
            body: "获取角色列表".into(),
            ok: "取消".into(),
            cancel: None,
            alt: None,
            icon: None,
            ok_enabled: true,
        });
        let frame = paint(Mode::Glue, &mut state, &snap);
        assert!(frame.hits.iter().any(|h| h.id == id::MODAL_SCRIM));
        assert!(frame.hits.iter().any(|h| h.id == id::MODAL_ACCEPT));
        let (ax, ay) = hit_center(&frame, id::MODAL_ACCEPT);
        assert_eq!(hit_test(&frame, ax, ay), Some(id::MODAL_ACCEPT));
        assert_eq!(
            click_snap(&mut state, id::MODAL_ACCEPT, &snap),
            Action::ModalAccept
        );
    }

    #[test]
    fn glue_select_paints_enter() {
        let mut state = UiState::default();
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        snap.chars.push(crate::snapshot::CharRow {
            name: "Test".into(),
            level: 1,
            class_name: "Warrior".into(),
            zone: "Elwynn".into(),
        });
        let frame = paint(Mode::Glue, &mut state, &snap);
        assert!(hit_test(&frame, 640.0, 765.0).is_some() || !frame.hits.is_empty());
        // Booth drag-rotate hit sits under chrome; center of screen wins GLUE_MODEL.
        assert_eq!(hit_test(&frame, 640.0, 400.0), Some(id::GLUE_MODEL));
        // Enter button still wins over the booth hit.
        assert_eq!(hit_test(&frame, 640.0, 765.0), Some(id::GLUE_ENTER));
    }

    #[test]
    fn glue_create_paints_race_class_icons_and_look_arrows() {
        let mut state = UiState::default();
        state.glue_create = true;
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        snap.create_races = vec![
            crate::snapshot::CreateRaceSnap {
                id: 1,
                name: "人类".into(),
                file: "Human".into(),
                faction: "Alliance".into(),
            },
            crate::snapshot::CreateRaceSnap {
                id: 3,
                name: "矮人".into(),
                file: "Dwarf".into(),
                faction: "Alliance".into(),
            },
            crate::snapshot::CreateRaceSnap {
                id: 2,
                name: "兽人".into(),
                file: "Orc".into(),
                faction: "Horde".into(),
            },
        ];
        snap.create_classes = vec![crate::snapshot::CreateClassSnap {
            id: 1,
            name: "战士".into(),
            file: "WARRIOR".into(),
        }];
        snap.create_look = crate::snapshot::CreateLookSnap {
            skin: 10,
            face: 12,
            hair_style: 12,
            hair_color: 10,
            facial_hair: 9,
        };
        let frame = paint(Mode::Glue, &mut state, &snap);
        assert!(
            frame.hits.iter().any(|h| h.id == id::GLUE_RACE_BASE),
            "race icon hit"
        );
        assert!(
            !frame
                .hits
                .iter()
                .any(|h| h.id == HitId(id::GLUE_RACE_BASE.0 + 2)),
            "Horde race hidden on Alliance"
        );
        assert!(
            frame.hits.iter().any(|h| h.id == id::GLUE_CLASS_BASE),
            "class icon hit"
        );
        assert!(
            frame.hits.iter().any(|h| h.id == id::GLUE_SEX_M),
            "male gender hit"
        );
        assert!(
            frame.hits.iter().any(|h| h.id == id::GLUE_FACTION_A)
                && frame.hits.iter().any(|h| h.id == id::GLUE_FACTION_H),
            "faction hits"
        );
        assert!(
            frame
                .hits
                .iter()
                .any(|h| h.id == id::GLUE_LOOK_BASE || h.id == HitId(id::GLUE_LOOK_BASE.0 + 1)),
            "look arrow hits"
        );
        // Gender glyph stays square; the faction crest is cropped to its art and height-matched,
        // so both toggle glyphs read the same size (the crest keeps its own aspect).
        let glyph = |needle: &str| {
            frame
                .quads
                .iter()
                .find(|q| q.texture.as_deref().is_some_and(|p| p.contains(needle)))
                .unwrap_or_else(|| panic!("{needle} drawn"))
        };
        let gender = glyph("UI-CharacterCreate-Gender");
        assert!(
            (gender.rect.w - gender.rect.h).abs() < 0.5,
            "gender icon square, got {}×{}",
            gender.rect.w,
            gender.rect.h
        );
        let crest = glyph("UI-PVP-Alliance");
        assert!(
            (crest.rect.h - gender.rect.h).abs() < 0.5,
            "faction crest height matches the gender glyph, got {} vs {}",
            crest.rect.h,
            gender.rect.h
        );
        assert!(
            crest.rect.w < crest.rect.h,
            "alliance crest keeps its tall aspect, got {}×{}",
            crest.rect.w,
            crest.rect.h
        );
        assert!(
            frame.quads.iter().any(|q| {
                q.texture
                    .as_deref()
                    .is_some_and(|p| p.contains("UI-CharacterCreate-Races"))
            }),
            "races atlas drawn"
        );
        assert!(
            frame.quads.iter().any(|q| {
                q.texture
                    .as_deref()
                    .is_some_and(|p| p.contains("UI-CharacterCreate-Classes"))
            }),
            "classes atlas drawn"
        );
    }

    #[test]
    fn glue_model_drag_yaws_with_drag_right() {
        use crate::input::{begin_glue_model_drag, end_glue_model_drag, update_glue_model_drag};
        let mut state = UiState::default();
        state.glue_model_facing = 0.5;
        assert!(begin_glue_model_drag(&mut state, 100.0));
        update_glue_model_drag(&mut state, 150.0);
        // Drag right → facing increases (same sense as paperdoll; figure follows the pointer).
        assert!((state.glue_model_facing - (0.5 + 50.0 * 0.02)).abs() < 1e-4);
        assert!(end_glue_model_drag(&mut state));
        assert!(state.glue_model_drag.is_none());
    }

    #[test]
    fn atlas_maps_cover_core_dungeons() {
        assert!(crate::product::atlas_for_dungeon_zh("怒焰裂谷").is_some());
        assert!(crate::product::atlas_for_dungeon_zh("纳克萨玛斯").is_some());
        assert!(!crate::product::ATLAS_MAPS.is_empty());
        let drops = crate::product::loot_for_line("RagefireChasm", 2).expect("Taragaman loot");
        assert!(drops.iter().any(|d| d.entry == 14149));
    }

    #[test]
    fn shared_close_hover_highlights_only_the_hit_rect() {
        use crate::input::set_hover;

        let mut state = UiState::default();
        state.bags_open = true;
        state.character_open = true;
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        let frame = paint(Mode::World, &mut state, &snap);
        let closes: Vec<_> = frame
            .hits
            .iter()
            .filter(|h| h.id == id::PANEL_CLOSE)
            .collect();
        assert!(closes.len() >= 2, "bags + character both emit close hits");

        let target = closes.iter().max_by_key(|h| h.z).expect("a close hit");
        set_hover(&mut state, &frame, target.rect.x + 1.0, target.rect.y + 1.0);
        assert!(state.hovering(id::PANEL_CLOSE, target.rect));
        for other in closes.iter().filter(|h| h.rect != target.rect) {
            assert!(
                !state.hovering(id::PANEL_CLOSE, other.rect),
                "other close at {:?} must stay cold while hovering {:?}",
                other.rect,
                target.rect
            );
        }
    }

    #[test]
    fn panel_close_dismisses_only_the_hit_panel() {
        use crate::input::{click_snap, set_hover, Action};

        let mut state = UiState::default();
        state.bags_open = true;
        state.bank_open = true;
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        let frame = paint(Mode::World, &mut state, &snap);
        assert!(state.panel_stack.iter().any(|k| k == "bags"));
        assert!(state.panel_stack.iter().any(|k| k == "bank"));

        let bank_seat = state
            .panel_seats
            .iter()
            .find(|(k, _, _)| k == "bank")
            .expect("bank seat")
            .1;
        let bank_close = frame
            .hits
            .iter()
            .filter(|h| h.id == id::PANEL_CLOSE)
            .filter(|h| bank_seat.contains(h.rect.x + 1.0, h.rect.y + 1.0))
            .max_by_key(|h| h.z)
            .expect("bank close");
        set_hover(
            &mut state,
            &frame,
            bank_close.rect.x + 1.0,
            bank_close.rect.y + 1.0,
        );
        assert_eq!(
            click_snap(&mut state, id::PANEL_CLOSE, &snap),
            Action::CloseNpc("bank")
        );
        assert!(!state.bank_open, "bank × must close the bank");
        assert!(state.bags_open, "bank × must leave bags open");
    }

    #[test]
    fn tooltip_and_popup_sit_above_deep_panel_stack() {
        let mut state = UiState::default();
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        // Open enough panels that BASE+rank×STEP would formerly bury the tip (was z≈420).
        state.bags_open = true;
        state.character_open = true;
        state.spellbook_open = true;
        state.map_open = true;
        state.talents_open = true;
        state.options_open = true;
        state.keybind_open = true;
        state.skills_open = true;
        // `paint` rebuilds `hover_tip` from hover/snap; seed the host tip path.
        snap.tooltip = Some("深堆叠提示".into());
        state.pointer = Some((80.0, 80.0));
        state.unit_menu = Some(crate::state::UnitMenu {
            kind: crate::state::UnitMenuKind::Player,
            title: "你".into(),
            guid: 1,
            anchor: crate::quad::Rect::new(100.0, 100.0, 80.0, 24.0),
        });

        let frame = paint(Mode::World, &mut state, &snap);
        let max_panel_z = state
            .panel_seats
            .iter()
            .map(|(_, _, z)| *z)
            .max()
            .unwrap_or(0);
        assert!(
            max_panel_z + 50 > crate::state::PANEL_Z_BASE + 5 * crate::state::PANEL_Z_STEP,
            "fixture must open a deep stack (max panel base {max_panel_z})"
        );
        let tip_z = frame
            .quads
            .iter()
            .filter(|q| q.z >= crate::state::Z_TOOLTIP)
            .map(|q| q.z)
            .min()
            .expect("tooltip quads");
        assert!(
            tip_z > max_panel_z + 50,
            "tooltip z {tip_z} must clear panel chrome above base {max_panel_z}"
        );
        let menu_hit = frame
            .hits
            .iter()
            .find(|h| h.id == id::UNIT_MENU_RESET)
            .expect("unit menu");
        assert!(
            menu_hit.z >= crate::state::Z_POPUP,
            "unit menu hit z {} under popup band",
            menu_hit.z
        );
        assert!(menu_hit.z < tip_z, "tip stays above context menu");
    }

    #[test]
    fn cast_bar_sits_above_deep_panel_stack() {
        let mut state = UiState::default();
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        state.bags_open = true;
        state.character_open = true;
        state.spellbook_open = true;
        state.map_open = true;
        state.talents_open = true;
        state.options_open = true;
        state.keybind_open = true;
        state.skills_open = true;
        snap.cast_name = Some("火球术".into());
        snap.cast_frac = 0.4;
        snap.cast_elapsed = 1.2;
        snap.cast_total = 3.0;
        snap.cast_icon = Some("Spell_Fire_FlameBolt".into());

        let frame = paint(Mode::World, &mut state, &snap);
        let max_panel_z = state
            .panel_seats
            .iter()
            .map(|(_, _, z)| *z)
            .max()
            .unwrap_or(0);
        assert!(
            max_panel_z + 50 > crate::state::PANEL_Z_BASE + 5 * crate::state::PANEL_Z_STEP,
            "fixture must open a deep stack (max panel base {max_panel_z})"
        );
        let cast_z = frame
            .quads
            .iter()
            .filter(|q| {
                (crate::state::Z_CAST..crate::state::Z_POPUP).contains(&q.z)
            })
            .map(|q| q.z)
            .min()
            .expect("cast bar quads");
        assert!(
            cast_z >= crate::state::Z_CAST,
            "cast z {cast_z} under cast band"
        );
        assert!(
            cast_z > max_panel_z + 50,
            "cast z {cast_z} must clear panel chrome above base {max_panel_z}"
        );
        assert!(
            cast_z < crate::state::Z_POPUP,
            "cast stays below popup / tip band"
        );
    }

    #[test]
    fn panel_stack_raises_on_open_and_click() {
        use crate::input::raise_panel_at;

        let mut state = UiState::default();
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;

        state.character_open = true;
        let _ = paint(Mode::World, &mut state, &snap);
        assert_eq!(
            state.panel_stack.last().map(String::as_str),
            Some("character")
        );
        let char_z = state.panel_z("character");

        state.bags_open = true;
        let _ = paint(Mode::World, &mut state, &snap);
        assert_eq!(state.panel_stack.last().map(String::as_str), Some("bags"));
        assert!(state.panel_z("bags") > char_z);

        // Click character chrome → bags lose the top slot.
        let char_seat = state
            .panel_seats
            .iter()
            .find(|(k, _, _)| k == "character")
            .expect("character seat");
        let (cx, cy) = (char_seat.1.x + 8.0, char_seat.1.y + 8.0);
        assert!(raise_panel_at(&mut state, cx, cy));
        let frame = paint(Mode::World, &mut state, &snap);
        assert_eq!(
            state.panel_stack.last().map(String::as_str),
            Some("character")
        );
        assert!(state.panel_z("character") > state.panel_z("bags"));

        let top_close = frame
            .hits
            .iter()
            .filter(|h| h.id == id::PANEL_CLOSE)
            .max_by_key(|h| h.z)
            .expect("top close");
        let char_seat = state
            .panel_seats
            .iter()
            .find(|(k, _, _)| k == "character")
            .expect("character seat");
        assert!(
            char_seat
                .1
                .contains(top_close.rect.x + 1.0, top_close.rect.y + 1.0),
            "highest close must belong to the raised character panel"
        );
    }

    #[test]
    fn top_panel_body_blocks_hits_on_covered_panel() {
        use crate::input::hit_test;

        let mut state = UiState::default();
        let mut snap = Snapshot::default();
        snap.screen_w = 1280.0;
        snap.screen_h = 800.0;
        state.character_open = true;
        let _ = paint(Mode::World, &mut state, &snap);
        let char_seat = state
            .panel_seats
            .iter()
            .find(|(k, _, _)| k == "character")
            .expect("character seat")
            .1;
        // Stack bags on top of the character plate so their bodies overlap.
        state.bags_open = true;
        let _ = paint(Mode::World, &mut state, &snap);
        let bags_seat = state
            .panel_seats
            .iter()
            .find(|(k, _, _)| k == "bags")
            .expect("bags seat")
            .1;
        state
            .layout
            .set_offset("bags", char_seat.x - bags_seat.x, char_seat.y - bags_seat.y);
        let frame = paint(Mode::World, &mut state, &snap);
        assert_eq!(state.panel_stack.last().map(String::as_str), Some("bags"));
        let bags = state
            .panel_seats
            .iter()
            .find(|(k, _, _)| k == "bags")
            .expect("bags seat")
            .1;
        let bags_z = state.panel_z("bags");
        // Mid-body: clear of title chrome; only the opaque plate (or a bags control) may win.
        let (x, y) = (bags.x + bags.w * 0.5, bags.y + bags.h * 0.55);
        let winner = hit_test(&frame, x, y).expect("top panel must register a hit");
        let winner_z = frame
            .hits
            .iter()
            .find(|h| h.id == winner && h.rect.contains(x, y))
            .map(|h| h.z)
            .expect("winner hit");
        assert!(
            winner_z >= bags_z,
            "covered character control must not win under bags body (got {winner:?} z={winner_z}, bags_z={bags_z})"
        );
        assert!(
            winner == id::PANEL_BODY
                || (id::BAG_BASE.0..id::BAG_BASE.0 + id::BAG_SLOT_COUNT).contains(&winner.0)
                || (id::BAG_FILTER_BASE.0..id::BAG_FILTER_BASE.0 + 5).contains(&winner.0),
            "empty/overlap point must resolve to bags plate or bags chrome, got {winner:?}"
        );
    }

    #[test]
    fn message_log_wheel_and_page_arrows() {
        use crate::input::{click, message_log_wheel};
        use crate::snapshot::LogLine;
        let mut snap = filled_snap();
        snap.log = (0..40)
            .map(|i| LogLine {
                text: format!("line {i}"),
                wrap_rows: 1,
            })
            .collect();
        let mut state = UiState::default();
        let frame = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&frame, id::MESSAGE_LOG));
        assert!(
            !has_hit(&frame, id::LOG_SCROLL_UP),
            "arrows only while hovering"
        );

        let page = state.log_page;
        assert!(page >= 1);
        assert_eq!(state.log_scroll, 0);

        message_log_wheel(&mut state, true);
        let frame = paint(Mode::World, &mut state, &snap);
        assert!(state.log_scroll >= 3);
        // Hover the log → arrows appear.
        let log = crate::hitmap::first_hit(&frame, id::MESSAGE_LOG).unwrap();
        crate::input::set_hover(&mut state, &frame, log.rect.x + 2.0, log.rect.y + 2.0);
        let frame = paint(Mode::World, &mut state, &snap);
        assert!(has_hit(&frame, id::LOG_SCROLL_UP));
        assert!(has_hit(&frame, id::LOG_SCROLL_DOWN));

        let before = state.log_scroll;
        click(&mut state, id::LOG_SCROLL_UP);
        let _ = paint(Mode::World, &mut state, &snap);
        assert!(
            state.log_scroll >= before + page,
            "up arrow should page by {page}, scroll {} → {}",
            before,
            state.log_scroll
        );
        click(&mut state, id::LOG_SCROLL_DOWN);
        let _ = paint(Mode::World, &mut state, &snap);
        assert!(state.log_scroll < before + page);
    }

    #[test]
    fn message_log_and_command_strip_share_edge_pad() {
        let snap = filled_snap();
        let mut state = UiState::default();
        let frame = paint(Mode::World, &mut state, &snap);
        let (log_w, log_h) = crate::hud::message_log_outer();
        let (strip_w, strip_h) = crate::hud::command_strip_outer();
        // Message log is taller than the 2-row command strip for readability.
        assert!(
            log_h > strip_h + 1.0,
            "message log height {log_h} should be taller than command strip {strip_h}"
        );
        assert!(
            log_w > strip_w + 1.0,
            "message log ({log_w}) should be wider than the command strip ({strip_w})"
        );
        // Shared corner outer pad (content pad − backdrop border).
        let edge = crate::hud::corner_outer_pad();
        let strip_outer_x = snap.screen_w - strip_w - edge;
        let strip_outer_y = snap.screen_h - strip_h - edge;

        // `backdrop` paints a border_ring of 1px (log) / 2px (strip) strips, not one
        // full-size quad — assert the top strip (spans the full outer width) instead.
        let log_bw = crate::tokens::UF_BORDER;
        let log_top = frame.quads.iter().any(|q| {
            q.color == crate::tokens::BORDER
                && (q.rect.x - edge).abs() < 0.5
                && (q.rect.y - (snap.screen_h - log_h - edge)).abs() < 0.5
                && (q.rect.w - log_w).abs() < 0.5
                && (q.rect.h - log_bw).abs() < 0.5
        });
        assert!(
            log_top,
            "message log should paint a top border strip at bottom-left with edge pad {edge}"
        );

        // strip_w/strip_h are the outer dimensions (command_strip_outer); the top strip
        // spans exactly that width at the outer top-left (strip_outer_x/y).
        let strip_border_w = hud::CORNER_BORDER;
        let strip_top = frame.quads.iter().any(|q| {
            q.color == crate::tokens::BORDER
                && (q.rect.w - strip_w).abs() < 0.5
                && (q.rect.h - strip_border_w).abs() < 0.5
                && (q.rect.x - strip_outer_x).abs() < 0.5
                && (q.rect.y - strip_outer_y).abs() < 0.5
        });
        assert!(
            strip_top,
            "command strip should paint a top border strip at bottom-right"
        );
    }

    #[test]
    fn chat_box_sits_above_upper_action_bar() {
        let snap = filled_snap();
        let mut state = UiState::default();
        state.chat_open = true;
        state.chat_focus = true;
        let frame = paint(Mode::World, &mut state, &snap);
        let chat = crate::hitmap::first_hit(&frame, id::CHAT_BOX).expect("chat hit");
        let upper =
            crate::hitmap::first_hit(&frame, HitId(id::ACTION_BASE.0 + 12)).expect("主上 slot");
        assert!(
            chat.rect.bottom() <= upper.rect.y + 0.5,
            "chat bottom {} must be at or above 主上 top {}",
            chat.rect.bottom(),
            upper.rect.y
        );
        // XP (4) + 2px pad sits between chat and 主上; side bars must not pull the seat up.
        let gap = upper.rect.y - chat.rect.bottom();
        assert!(
            (5.0..12.0).contains(&gap),
            "chat should sit just above XP/主上 (gap={gap})"
        );
        assert!(
            (chat.rect.x - upper.rect.x).abs() < 1.0,
            "chat should share 主上 horizontal seat"
        );
    }

    #[test]
    fn corpse_recover_modal_buttons_route_while_delay_dims_accept() {
        use crate::snapshot::{ConfirmDialogSnap, ConfirmKind};

        let mut snap = filled_snap();
        snap.modal = Some(ConfirmDialogSnap {
            kind: ConfirmKind::DeathRecover,
            title: "尸体".into(),
            body: "还需等待 12 秒才能复活。".into(),
            ok: "复活".into(),
            cancel: Some("取消".into()),
            alt: None,
            icon: None,
            ok_enabled: false,
        });
        let mut state = UiState::default();
        let frame = paint(Mode::World, &mut state, &snap);
        let (ax, ay) = hit_center(&frame, id::MODAL_ACCEPT);
        let (cx, cy) = hit_center(&frame, id::MODAL_DECLINE);
        assert_eq!(hit_test(&frame, ax, ay), Some(id::MODAL_ACCEPT));
        assert_eq!(
            click_snap(&mut state, id::MODAL_ACCEPT, &snap),
            Action::ModalAccept
        );
        assert_eq!(hit_test(&frame, cx, cy), Some(id::MODAL_DECLINE));
        assert_eq!(
            click_snap(&mut state, id::MODAL_DECLINE, &snap),
            Action::ModalDecline
        );
    }
}
