//! Soloroth native UI — no Lua. Host paints [`Frame`] quads and routes input via [`input`].

pub mod features;
pub mod glue;
pub mod hud;
pub mod input;
pub mod modal;
pub mod panels;
pub mod product;
pub mod quad;
pub mod snapshot;
pub mod state;
pub mod tokens;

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
    match mode {
        Mode::Glue => glue::paint(&mut frame, state, snap),
        Mode::World => {
            state.hover_tip = hover_tooltip(state, snap);
            hud::paint(&mut frame, state, snap);
            features::paint(&mut frame, state, snap);
            panels::paint(&mut frame, state, snap);
            modal::paint(&mut frame, state, snap);
        }
    }
    frame
}

fn hover_tooltip(state: &UiState, snap: &Snapshot) -> Option<String> {
    let id = state.hover?;
    use crate::product::hit as phit;
    use crate::state::id;
    if (id::BAG_BASE.0..id::BAG_BASE.0 + 128).contains(&id.0) {
        let i = (id.0 - id::BAG_BASE.0) as usize;
        let page = state.bag_page.min(snap.bag_pages.len().saturating_sub(1));
        let slot = snap
            .bag_pages
            .get(page)
            .and_then(|p| p.slots.get(i))
            .or_else(|| snap.bag.get(i))?;
        if slot.empty || slot.name.is_empty() {
            return None;
        }
        return Some(if slot.count > 1 {
            format!("{} ×{}", slot.name, slot.count)
        } else {
            slot.name.clone()
        });
    }
    if (id::ACTION_BASE.0..id::ACTION_BASE.0 + 24).contains(&id.0) {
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
    if (id::BANK_BASE.0..id::BANK_BASE.0 + 48).contains(&id.0) {
        let i = (id.0 - id::BANK_BASE.0) as usize;
        let slot = snap.bank.get(i)?;
        if slot.empty || slot.name.is_empty() {
            return None;
        }
        return Some(slot.name.clone());
    }
    if (id::MERCHANT_BASE.0..id::MERCHANT_BASE.0 + 64).contains(&id.0) {
        let i = (id.0 - id::MERCHANT_BASE.0) as usize;
        let idx = i + state.list_offset;
        return snap.merchant.get(idx).map(|r| r.name.clone());
    }
    if (id::LOOT_BASE.0..id::LOOT_BASE.0 + 64).contains(&id.0) {
        let i = (id.0 - id::LOOT_BASE.0) as usize;
        let idx = i + state.list_offset;
        return snap.loot.get(idx).map(|r| r.name.clone());
    }
    if (phit::SPELL_CAST.0..phit::SPELL_CAST.0 + 32).contains(&id.0) {
        let j = (id.0 - phit::SPELL_CAST.0) as usize;
        let idx = j + state.list_offset;
        return snap.spells.get(idx).map(|r| r.name.clone());
    }
    if (id::EQUIP_BASE.0..id::EQUIP_BASE.0 + 19).contains(&id.0) {
        let si = (id.0 - id::EQUIP_BASE.0) as usize;
        let eq = snap.equipment.get(si)?;
        if eq.empty {
            return Some(eq.label.to_string());
        }
        return Some(eq.name.clone());
    }
    if (id::AURA_BASE.0..id::AURA_BASE.0 + 128).contains(&id.0) {
        return aura_tooltip(id.0 - id::AURA_BASE.0, snap);
    }
    snap.tooltip.clone()
}

fn aura_tooltip(global: u32, snap: &Snapshot) -> Option<String> {
    let (u, local) = if global < 32 {
        (&snap.player, global)
    } else if global < 64 {
        (&snap.target, global - 32)
    } else if global < 96 {
        (&snap.pet, global - 64)
    } else {
        let pi = (global - 96) / 8;
        let li = (global - 96) % 8;
        let u = snap.party.get(pi as usize)?;
        return ordered_aura_name(u, li as usize);
    };
    ordered_aura_name(u, local as usize)
}

fn ordered_aura_name(u: &crate::snapshot::UnitSnap, index: usize) -> Option<String> {
    let mut helpful: Vec<_> = u.auras.iter().filter(|a| a.helpful).collect();
    let mut harmful: Vec<_> = u.auras.iter().filter(|a| !a.helpful).collect();
    helpful.truncate(8);
    let room = 8usize.saturating_sub(helpful.len());
    harmful.truncate(room);
    let show: Vec<_> = helpful.into_iter().chain(harmful).take(8).collect();
    show.get(index).map(|a| a.name.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{click, hit_test};
    use crate::state::id;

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
    }

    #[test]
    fn atlas_maps_cover_core_dungeons() {
        assert!(crate::product::atlas_for_dungeon_zh("怒焰裂谷").is_some());
        assert!(crate::product::atlas_for_dungeon_zh("纳克萨玛斯").is_some());
        assert!(!crate::product::ATLAS_MAPS.is_empty());
    }
}
