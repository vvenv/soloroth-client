//! Pointer / key routing into [`UiState`].

use crate::product::{self, hit as phit};
use crate::quad::{Frame, HitId};
use crate::snapshot::Snapshot;
use crate::state::{id, DragPayload, UiState};

// HitId patterns below match the const ids in `state::id`.

/// Host-facing action after a click.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    ToggleBags,
    ToggleSpellbook,
    ToggleCharacter,
    ToggleTalents,
    ToggleMap,
    ToggleEsc,
    OpenOptions,
    OpenKeybind,
    Logout,
    Quit,
    ClosePanel,
    /// Close loot / merchant / trainer / gossip on the wire (not just the paint flag).
    CloseNpc,
    ActionButton(u32),
    BagSlot(u32),
    BagPage(usize),
    Loot(u32),
    Merchant(u32),
    Trainer(u32),
    Gossip(u32),
    /// Withdraw bank vault slot → backpack.
    BankSlot(u32),
    /// Craft / tradeskill recipe index into snap.craft.
    Craft(u32),
    CraftAll(u32),
    /// Client-side bag sort request.
    BagSort,
    BankSort,
    Unequip(u8),
    PlaceSpellOnBar { spell_id: u32 },
    KeybindSet { command: String, key: String },
    KeybindClear { command: String },
    CancelAura(u32),
    SelectUnit { token: String },
    BagSwap {
        from_page: usize,
        from_index: u32,
        to_page: usize,
        to_index: u32,
    },
    BagPlace {
        page: usize,
        index: u32,
    },
    BagSplit {
        page: usize,
        index: u32,
    },
    ToggleCombatDamage,
    TogglePlayerGuildName,
    SoundDelta(i8),
    OpenDungeon,
    OpenBots,
    OpenFarm,
    OpenTeleport,
    OpenItems,
    OpenCompanions,
    OpenAchievements,
    OpenGm,
    TalentTab(usize),
    LearnTalent(u32),
    ToggleAutoloot,
    ToggleLootSpam,
    VolumeDelta(i8),
    MusicDelta(i8),
    /// Product panel button: `.say` / cast / additem (host resolves by range).
    FeatCmd(u32),
    /// Items search: `.additem entry count` (count already resolved for shift).
    AddItem { entry: u32, count: u32 },
    /// Toggle favourite for an item entry.
    ItemToggleFav { entry: u32 },
    ListPrev,
    ListNext,
    CompanionTabPet,
    CompanionTabMount,
    /// Farm top-bar stop → `.solo stop`.
    FarmStop,
    /// `.tele <name>`.
    Teleport { name: String },
    TeleportGo { map: u32, x: i32, y: i32, z: i32 },
    /// Restore position saved before the last tele / map jump.
    TeleportBack,
    DungeonResetAll,
    /// Toggle minimap boss-progress list (UI-only).
    DungeonProgressToggle,
    /// World map zone row index into snap.map_zones (zoom into zone).
    MapZone(usize),
    /// `.go` to the player's current position (bookmark / self-jump).
    MapHere,
    /// Click on map canvas: UV milli (0..1000) → host `.go xy`.
    MapClick { u_milli: u16, v_milli: u16 },
    /// Zoom world map out to continent overview.
    MapZoomOut,
    BotsDismiss,
    AchCat(u32),
    BagFilter(u8),
    /// Spellbook row → cast spell id from snap.spells index… actually FeatCmd via SPELL_CAST.
    GlueEnter,
    GlueBack,
    GlueDelete,
    GlueCreate,
    /// Submit create with current glue_* fields (host reads snapshot races/classes).
    GlueCreateOk,
    GlueSelect(usize),
    /// Nudge create look dial: which 0..4, delta ±1.
    GlueLookNudge { which: u8, delta: i8 },
    /// Exclusive modal accept / decline / alt (soulstone).
    ModalAccept,
    ModalDecline,
    ModalAlt,
    /// Open inspect panel for the current target (sends CMSG_INSPECT).
    OpenInspect,
    SkillsPrev,
    SkillsNext,
}

pub fn hit_test(frame: &Frame, x: f32, y: f32) -> Option<HitId> {
    let mut best: Option<(u32, HitId)> = None;
    for h in &frame.hits {
        if h.rect.contains(x, y) {
            match best {
                Some((z, _)) if z >= h.z => {}
                _ => best = Some((h.z, h.id)),
            }
        }
    }
    best.map(|(_, id)| id)
}

pub fn set_hover(state: &mut UiState, frame: &Frame, x: f32, y: f32) {
    state.hover = hit_test(frame, x, y);
}

pub fn click(state: &mut UiState, id: HitId) -> Action {
    click_snap(state, id, &Snapshot::default())
}

pub fn click_snap(state: &mut UiState, id: HitId, snap: &Snapshot) -> Action {
    // Modal eats all clicks while up (scrim + buttons).
    if snap.modal.is_some() {
        return match id {
            id::MODAL_ACCEPT => Action::ModalAccept,
            id::MODAL_DECLINE => Action::ModalDecline,
            id::MODAL_ALT => Action::ModalAlt,
            id::MODAL_SCRIM => {
                if crate::modal::esc_declines(snap) {
                    Action::ModalDecline
                } else {
                    Action::None
                }
            }
            _ => Action::None,
        };
    }
    match id {
        id::MODAL_ACCEPT => Action::ModalAccept,
        id::MODAL_DECLINE => Action::ModalDecline,
        id::MODAL_ALT => Action::ModalAlt,
        id::TARGET_INSPECT => {
            let on = !state.inspect_open;
            state.close_all_panels();
            state.inspect_open = on;
            Action::OpenInspect
        }
        id::SKILLS_PREV => {
            state.skills_offset = state.skills_offset.saturating_sub(8);
            Action::SkillsPrev
        }
        id::SKILLS_NEXT => {
            state.skills_offset = state.skills_offset.saturating_add(8);
            Action::SkillsNext
        }
        id::ESC_RESUME => {
            state.esc_open = false;
            Action::None
        }
        id::ESC_OPTIONS => {
            state.esc_open = false;
            state.options_open = true;
            Action::OpenOptions
        }
        id::ESC_KEYBIND => {
            state.esc_open = false;
            state.keybind_open = true;
            Action::OpenKeybind
        }
        id::ESC_LOGOUT => Action::Logout,
        id::ESC_QUIT => Action::Quit,
        id::TOGGLE_BAGS => {
            state.bags_open = !state.bags_open;
            Action::ToggleBags
        }
        id::TOGGLE_SPELLBOOK => {
            let on = !state.spellbook_open;
            state.close_all_panels();
            state.spellbook_open = on;
            Action::ToggleSpellbook
        }
        id::TOGGLE_CHARACTER => {
            let on = !state.character_open;
            state.close_all_panels();
            state.character_open = on;
            Action::ToggleCharacter
        }
        id::TOGGLE_TALENTS => {
            let on = !state.talents_open;
            state.close_all_panels();
            state.talents_open = on;
            Action::ToggleTalents
        }
        id::TOGGLE_MAP => {
            let on = !state.map_open;
            state.close_all_panels();
            state.map_open = on;
            Action::ToggleMap
        }
        id::TOGGLE_MENU => {
            state.esc_open = !state.esc_open;
            Action::ToggleEsc
        }
        id::FARM_STOP => Action::FarmStop,
        id::DUNGEON_PROGRESS => {
            state.dungeon_progress_open = !state.dungeon_progress_open;
            Action::DungeonProgressToggle
        }
        id::PANEL_CLOSE => {
            let npc = npc_open(state);
            let other = other_panel_open(state);
            state.close_all_panels();
            // Bag/spellbook X must not dismiss an open vendor behind them.
            if npc && !other {
                Action::CloseNpc
            } else {
                Action::ClosePanel
            }
        }
        id::OPT_AUTOLOOT => Action::ToggleAutoloot,
        id::OPT_LOOT_SPAM => Action::ToggleLootSpam,
        id::OPT_VOL_DOWN => Action::VolumeDelta(-1),
        id::OPT_VOL_UP => Action::VolumeDelta(1),
        id::OPT_MUSIC_DOWN => Action::MusicDelta(-1),
        id::OPT_MUSIC_UP => Action::MusicDelta(1),
        id::OPT_SOUND_DOWN => Action::SoundDelta(-1),
        id::OPT_SOUND_UP => Action::SoundDelta(1),
        id::OPT_COMBAT_TEXT => Action::ToggleCombatDamage,
        id::OPT_GUILD_NAME => Action::TogglePlayerGuildName,
        id::CHAR_TAB_CHAR => {
            state.char_tab = 0;
            Action::None
        }
        id::CHAR_TAB_SKILLS => {
            state.char_tab = 1;
            Action::None
        }
        id::UNIT_PLAYER => unit_select_action(&snap.player),
        id::UNIT_TARGET => unit_select_action(&snap.target),
        id::UNIT_PET => unit_select_action(&snap.pet),
        HitId(v) if (id::UNIT_PARTY_BASE.0..id::UNIT_PARTY_BASE.0 + 4).contains(&v) => {
            party_select_action(&snap.party, (v - id::UNIT_PARTY_BASE.0) as usize)
        }
        HitId(v) if (id::EQUIP_BASE.0..id::EQUIP_BASE.0 + 19).contains(&v) => {
            Action::Unequip((v - id::EQUIP_BASE.0) as u8)
        }
        HitId(v) if (id::AURA_BASE.0..id::AURA_BASE.0 + 128).contains(&v) => {
            Action::CancelAura(v - id::AURA_BASE.0)
        }
        id if id == id::BANK_SORT => Action::BankSort,
        HitId(v) if (id::CRAFT_ALL_BASE.0..id::CRAFT_ALL_BASE.0 + 48).contains(&v) => {
            Action::CraftAll(v - id::CRAFT_ALL_BASE.0 + state.list_offset as u32)
        }
        HitId(v) if (id::KEYBIND_ROW_BASE.0..id::KEYBIND_ROW_BASE.0 + 64).contains(&v) => {
            let row = (v - id::KEYBIND_ROW_BASE.0) as usize;
            state.keybind_listen = Some(row);
            Action::None
        }
        id::CMD_DUNGEON => {
            let on = !state.dungeon_open;
            state.close_all_panels();
            state.dungeon_open = on;
            state.list_offset = 0;
            Action::OpenDungeon
        }
        id::CMD_BOTS => {
            let on = !state.bots_open;
            state.close_all_panels();
            state.bots_open = on;
            Action::OpenBots
        }
        id::CMD_FARM => {
            let on = !state.farm_open;
            state.close_all_panels();
            state.farm_open = on;
            Action::OpenFarm
        }
        id::CMD_TELEPORT => {
            let on = !state.teleport_open;
            state.close_all_panels();
            state.teleport_open = on;
            state.list_offset = 0;
            if on {
                state.tele_search_focus = true;
                invalidate_tele_hits(state);
            }
            Action::OpenTeleport
        }
        id::CMD_ITEMS => {
            let on = !state.items_open;
            state.close_all_panels();
            state.items_open = on;
            state.list_offset = 0;
            if on {
                state.item_search_focus = true;
                invalidate_item_hits(state);
            }
            Action::OpenItems
        }
        id::CMD_COMPANIONS => {
            let on = !state.companions_open;
            state.close_all_panels();
            state.companions_open = on;
            state.list_offset = 0;
            Action::OpenCompanions
        }
        id::CMD_ACHIEVE => {
            let on = !state.achievements_open;
            state.close_all_panels();
            state.achievements_open = on;
            Action::OpenAchievements
        }
        id::CMD_GM => {
            let on = !state.gm_open;
            state.close_all_panels();
            state.gm_open = on;
            Action::OpenGm
        }
        id::LIST_PREV => {
            state.list_offset = state.list_offset.saturating_sub(page_step(state));
            Action::ListPrev
        }
        id::LIST_NEXT => {
            state.list_offset = state.list_offset.saturating_add(page_step(state));
            Action::ListNext
        }
        id::COMP_TAB_PET => {
            state.companion_mounts = false;
            state.list_offset = 0;
            Action::CompanionTabPet
        }
        id::COMP_TAB_MOUNT => {
            state.companion_mounts = true;
            state.list_offset = 0;
            Action::CompanionTabMount
        }
        id::GLUE_ENTER => Action::GlueEnter,
        id::GLUE_BACK => {
            if state.glue_create {
                state.glue_create = false;
                Action::None
            } else {
                Action::GlueBack
            }
        }
        id::GLUE_DELETE => Action::GlueDelete,
        id::GLUE_CREATE => {
            state.glue_create = true;
            state.glue_name_focus = true;
            Action::GlueCreate
        }
        id::GLUE_CREATE_OK => Action::GlueCreateOk,
        id::GLUE_NAME => {
            state.glue_name_focus = true;
            Action::None
        }
        id::GLUE_SEX_M => {
            state.glue_sex = 0;
            reset_glue_look(state);
            Action::None
        }
        id::GLUE_SEX_F => {
            state.glue_sex = 1;
            reset_glue_look(state);
            Action::None
        }
        HitId(v) if (id::GLUE_RACE_BASE.0..id::GLUE_RACE_BASE.0 + 16).contains(&v) => {
            state.glue_race_i = (v - id::GLUE_RACE_BASE.0) as usize;
            state.glue_class_i = 0;
            reset_glue_look(state);
            Action::None
        }
        HitId(v) if (id::GLUE_CLASS_BASE.0..id::GLUE_CLASS_BASE.0 + 16).contains(&v) => {
            state.glue_class_i = (v - id::GLUE_CLASS_BASE.0) as usize;
            Action::None
        }
        HitId(v) if (id::GLUE_LOOK_BASE.0..id::GLUE_LOOK_BASE.0 + 10).contains(&v) => {
            let i = (v - id::GLUE_LOOK_BASE.0) as u8;
            let which = i / 2;
            let delta = if i % 2 == 0 { -1_i8 } else { 1 };
            nudge_glue_look(state, which, delta);
            Action::GlueLookNudge { which, delta }
        }
        HitId(v) if (id::ACTION_BASE.0..id::ACTION_BASE.0 + 24).contains(&v) => {
            Action::ActionButton(v - id::ACTION_BASE.0)
        }
        HitId(v) if (id::BAG_BASE.0..id::BAG_BASE.0 + 128).contains(&v) => {
            bag_left_click(state, v - id::BAG_BASE.0, snap)
        }
        HitId(v) if (id::BAG_PAGE_BASE.0..id::BAG_PAGE_BASE.0 + 5).contains(&v) => {
            let page = (v - id::BAG_PAGE_BASE.0) as usize;
            state.bag_page = page;
            Action::BagPage(page)
        }
        HitId(v) if (id::BAG_FILTER_BASE.0..id::BAG_FILTER_BASE.0 + 5).contains(&v) => {
            let f = (v - id::BAG_FILTER_BASE.0) as u8;
            state.bag_filter = f;
            Action::BagFilter(f)
        }
        HitId(v) if (id::LOOT_BASE.0..id::LOOT_BASE.0 + 64).contains(&v) => {
            Action::Loot(v - id::LOOT_BASE.0 + state.list_offset as u32)
        }
        HitId(v) if (id::MERCHANT_BASE.0..id::MERCHANT_BASE.0 + 64).contains(&v) => {
            Action::Merchant(v - id::MERCHANT_BASE.0 + state.list_offset as u32)
        }
        HitId(v) if (id::TRAINER_BASE.0..id::TRAINER_BASE.0 + 64).contains(&v) => {
            Action::Trainer(v - id::TRAINER_BASE.0 + state.list_offset as u32)
        }
        HitId(v) if (id::GOSSIP_BASE.0..id::GOSSIP_BASE.0 + 32).contains(&v) => {
            Action::Gossip(v - id::GOSSIP_BASE.0 + state.list_offset as u32)
        }
        HitId(v) if (id::BANK_BASE.0..id::BANK_BASE.0 + 48).contains(&v) => {
            Action::BankSlot(v - id::BANK_BASE.0)
        }
        HitId(v) if (id::CRAFT_BASE.0..id::CRAFT_BASE.0 + 48).contains(&v) => {
            Action::Craft(v - id::CRAFT_BASE.0 + state.list_offset as u32)
        }
        id if id == id::BAG_SORT => Action::BagSort,
        HitId(v) if (id::GLUE_CHAR_BASE.0..id::GLUE_CHAR_BASE.0 + 32).contains(&v) => {
            let i = (v - id::GLUE_CHAR_BASE.0) as usize;
            state.glue_selected = i;
            Action::GlueSelect(i)
        }
        HitId(v) if (id::TALENT_TAB_BASE.0..id::TALENT_TAB_BASE.0 + 8).contains(&v) => {
            let tab = (v - id::TALENT_TAB_BASE.0) as usize;
            state.talent_tab = tab;
            Action::TalentTab(tab)
        }
        HitId(v) if (id::TALENT_NODE_BASE.0..id::TALENT_NODE_BASE.0 + 64).contains(&v) => {
            Action::LearnTalent(v - id::TALENT_NODE_BASE.0)
        }
        id if id == phit::ITEM_SEARCH => {
            state.item_search_focus = true;
            Action::None
        }
        id if id == phit::ITEM_CLEAR => {
            state.item_query.clear();
            state.list_offset = 0;
            state.item_search_focus = true;
            invalidate_item_hits(state);
            Action::None
        }
        id if id == phit::ITEM_QTY_DOWN => {
            state.item_count = state.item_count.saturating_sub(1).max(1);
            Action::None
        }
        id if id == phit::ITEM_QTY_UP => {
            state.item_count = (state.item_count + 1).min(200);
            Action::None
        }
        id if id == phit::ITEM_USABLE => {
            state.item_usable = !state.item_usable;
            state.list_offset = 0;
            invalidate_item_hits(state);
            Action::None
        }
        id if id == phit::ITEM_FAV_ONLY => {
            state.item_fav_only = !state.item_fav_only;
            state.list_offset = 0;
            invalidate_item_hits(state);
            Action::None
        }
        HitId(v) if (phit::ITEM_RESULT.0..phit::ITEM_RESULT.0 + 32).contains(&v) => {
            let i = (v - phit::ITEM_RESULT.0) as usize + state.list_offset;
            item_add_at(state, i, false)
        }
        id if id == phit::DUNGEON_TAB_LIST => {
            state.dungeon_map_tab = false;
            state.list_offset = 0;
            Action::None
        }
        id if id == phit::DUNGEON_TAB_MAP => {
            state.dungeon_map_tab = true;
            state.list_offset = 0;
            Action::None
        }
        id if id == phit::TELE_SEARCH => {
            state.tele_search_focus = true;
            Action::None
        }
        id if id == phit::TELE_CLEAR => {
            state.tele_query.clear();
            state.list_offset = 0;
            state.tele_search_focus = true;
            invalidate_tele_hits(state);
            Action::None
        }
        id if id == phit::TELE_FAV_ONLY => {
            state.tele_fav_only = !state.tele_fav_only;
            state.list_offset = 0;
            invalidate_tele_hits(state);
            Action::None
        }
        id if id == phit::TELE_COORDS => {
            state.tele_coords_focus = true;
            state.tele_search_focus = false;
            Action::None
        }
        id if id == phit::TELE_GO_COORDS => parse_tele_coords(state),
        id if id == phit::TELE_BACK => Action::TeleportBack,
        HitId(v) if (phit::TELE_RESULT.0..phit::TELE_RESULT.0 + 32).contains(&v) => {
            let row = (v - phit::TELE_RESULT.0) as usize;
            click_tele_result(state, row, false)
        }
        HitId(v) if (phit::MAP_CONT_BASE.0..phit::MAP_CONT_BASE.0 + 8).contains(&v) => {
            state.map_continent = (v - phit::MAP_CONT_BASE.0) as usize;
            state.map_zone = None;
            state.list_offset = 0;
            Action::None
        }
        HitId(v) if (phit::MAP_ZONE_BASE.0..phit::MAP_ZONE_BASE.0 + 32).contains(&v) => {
            let i = (v - phit::MAP_ZONE_BASE.0) as usize + state.list_offset;
            state.map_zone = Some(i);
            Action::MapZone(i)
        }
        id if id == phit::MAP_HERE => Action::MapHere,
        id if id == phit::MAP_ZOOM_OUT => {
            state.map_zone = None;
            Action::MapZoomOut
        }
        id if id == phit::MAP_CANVAS => {
            if let Some((u, v)) = state.map_click_uv {
                Action::MapClick {
                    u_milli: (u.clamp(0.0, 1.0) * 1000.0) as u16,
                    v_milli: (v.clamp(0.0, 1.0) * 1000.0) as u16,
                }
            } else {
                Action::None
            }
        }
        HitId(v) if (phit::ATLAS_SELECT_BASE.0..phit::ATLAS_SELECT_BASE.0 + 64).contains(&v) => {
            let i = (v - phit::ATLAS_SELECT_BASE.0) as usize;
            if let Some(d) = product::DUNGEONS.get(i) {
                if let Some(m) = product::atlas_for_dungeon_zh(d.zh) {
                    state.atlas_key = m.key.to_string();
                }
            }
            Action::None
        }
        HitId(v) if top_ach_cat_hit(v).is_some() => {
            if let Some(cat) = top_ach_cat_hit(v) {
                state.ach_cat = cat;
                state.list_offset = 0;
                Action::AchCat(cat)
            } else {
                Action::None
            }
        }
        HitId(v) if (phit::SPELL_CAST.0..phit::SPELL_CAST.0 + 32).contains(&v) => {
            let row = (v - phit::SPELL_CAST.0) as usize + state.list_offset;
            Action::FeatCmd(phit::SPELL_CAST.0 + row as u32)
        }
        HitId(v) if (phit::BOTS.0..phit::ACH_SYNC.0 + 1).contains(&v) => Action::FeatCmd(v),
        _ => Action::None,
    }
}

/// Shift-click a spellbook visible row → action bar placement.
pub fn spellbook_click(state: &UiState, visible_row: usize, shift: bool, snap: &Snapshot) -> Action {
    let idx = state.list_offset + visible_row;
    let Some(sp) = snap.spells.get(idx) else {
        return Action::None;
    };
    if shift {
        Action::PlaceSpellOnBar {
            spell_id: sp.spell_id,
        }
    } else {
        Action::FeatCmd(phit::SPELL_CAST.0 + idx as u32)
    }
}

pub fn bag_right_click(state: &mut UiState, index: u32, snap: &Snapshot) -> Action {
    if bag_slot_empty(state, snap, index) {
        state.drag = None;
        return Action::None;
    }
    state.drag = Some(DragPayload::Bag {
        page: state.bag_page,
        index,
    });
    Action::None
}

pub fn bag_shift_click(state: &UiState, index: u32) -> Action {
    Action::BagSplit {
        page: state.bag_page,
        index,
    }
}

pub fn keybind_listen_key(state: &mut UiState, key: &str, snap: &Snapshot) -> Action {
    let Some(row) = state.keybind_listen.take() else {
        return Action::None;
    };
    if key == "Escape" {
        return Action::None;
    }
    let Some(kb) = snap.keybinds.get(row) else {
        return Action::None;
    };
    Action::KeybindSet {
        command: kb.command.clone(),
        key: key.to_string(),
    }
}

pub fn right_click_keybind_row(_state: &UiState, row: usize, snap: &Snapshot) -> Action {
    let Some(kb) = snap.keybinds.get(row) else {
        return Action::None;
    };
    Action::KeybindClear {
        command: kb.command.clone(),
    }
}

fn bag_left_click(state: &mut UiState, index: u32, snap: &Snapshot) -> Action {
    if let Some(drag) = state.drag.take() {
        let to_page = state.bag_page;
        return match drag {
            DragPayload::Bag { page, index: from } => Action::BagSwap {
                from_page: page,
                from_index: from,
                to_page,
                to_index: index,
            },
            DragPayload::Spell(_) => Action::BagPlace {
                page: to_page,
                index,
            },
            DragPayload::Equip(slot) => Action::Unequip(slot),
        };
    }
    let _ = snap;
    Action::BagSlot(index)
}

fn bag_slot_empty(state: &UiState, snap: &Snapshot, index: u32) -> bool {
    let i = index as usize;
    let page = state.bag_page.min(snap.bag_pages.len().saturating_sub(1));
    snap.bag_pages
        .get(page)
        .and_then(|p| p.slots.get(i))
        .or_else(|| snap.bag.get(i))
        .map(|s| s.empty)
        .unwrap_or(true)
}

fn unit_select_action(u: &crate::snapshot::UnitSnap) -> Action {
    if u.select_token.is_empty() {
        Action::None
    } else {
        Action::SelectUnit {
            token: u.select_token.clone(),
        }
    }
}

fn party_select_action(party: &[crate::snapshot::UnitSnap], i: usize) -> Action {
    party
        .get(i)
        .map(unit_select_action)
        .unwrap_or(Action::None)
}

/// Left-click a search row with an optional shift (count = 1).
pub fn click_item_result(state: &mut UiState, row: usize, shift: bool) -> Action {
    item_add_at(state, state.list_offset + row, shift)
}

/// Right-click a search row → favourite toggle.
pub fn right_click_item_result(state: &mut UiState, row: usize) -> Action {
    let i = state.list_offset + row;
    let Some(&entry) = state.item_hits.get(i) else {
        return Action::None;
    };
    if let Some(pos) = state.item_fav.iter().position(|&e| e == entry) {
        state.item_fav.remove(pos);
    } else {
        state.item_fav.push(entry);
    }
    invalidate_item_hits(state);
    Action::ItemToggleFav { entry }
}

/// Right-click command-strip icons for product actions.
pub fn right_click_cmd(id: HitId) -> Action {
    match id {
        id::CMD_BOTS => Action::BotsDismiss,
        id::CMD_FARM => Action::FarmStop,
        id::CMD_DUNGEON => Action::DungeonResetAll,
        _ => Action::None,
    }
}

/// Left-click a teleport search row (`shift` → `.go xyz`).
pub fn click_tele_result(state: &mut UiState, row: usize, shift: bool) -> Action {
    tele_travel_at(state, state.list_offset + row, shift)
}

/// Right-click a teleport search row → favourite toggle.
pub fn right_click_tele_result(state: &mut UiState, row: usize) -> Action {
    let i = state.list_offset + row;
    let Some(&idx) = state.tele_hits.get(i) else {
        return Action::None;
    };
    let Some(t) = crate::product::tele_catalog::get(idx) else {
        return Action::None;
    };
    let name = t.name.clone();
    if let Some(pos) = state.tele_fav.iter().position(|n| n.eq_ignore_ascii_case(&name)) {
        state.tele_fav.remove(pos);
    } else {
        state.tele_fav.push(name);
    }
    invalidate_tele_hits(state);
    Action::None
}

fn top_ach_cat_hit(v: u32) -> Option<u32> {
    let base = phit::ACH_CAT_BASE.0;
    if !(base..base + 16).contains(&v) {
        return None;
    }
    let i = (v - base) as usize;
    let tops: Vec<u32> = crate::product::ACH_CATS
        .iter()
        .filter(|c| c.parent == 0)
        .map(|c| c.id)
        .collect();
    tops.get(i).copied()
}

fn tele_travel_at(state: &mut UiState, index: usize, shift: bool) -> Action {
    let Some(&idx) = state.tele_hits.get(index) else {
        return Action::None;
    };
    let Some(t) = crate::product::tele_catalog::get(idx) else {
        return Action::None;
    };
    remember_tele_recent(state, &t.name);
    if shift {
        Action::TeleportGo {
            map: t.map,
            x: t.x.round() as i32,
            y: t.y.round() as i32,
            z: t.z.round() as i32,
        }
    } else {
        Action::Teleport { name: t.name.clone() }
    }
}

fn remember_tele_recent(state: &mut UiState, name: &str) {
    if let Some(pos) = state
        .tele_recent
        .iter()
        .position(|n| n.eq_ignore_ascii_case(name))
    {
        state.tele_recent.remove(pos);
    }
    state.tele_recent.insert(0, name.to_string());
    state.tele_recent.truncate(12);
}

/// Recompute [`UiState::tele_hits`] from the query / fav / recent lists.
pub fn refresh_tele_hits(state: &mut UiState) {
    let key = tele_hits_fingerprint(state);
    if key == state.tele_hits_key {
        return;
    }
    let q = state.tele_query.trim();
    let mut hits: Vec<usize> = if q.is_empty() {
        crate::product::tele_catalog::base_list(&state.tele_fav, &state.tele_recent)
    } else {
        crate::product::tele_catalog::search(q, 400)
    };
    if state.tele_fav_only {
        let fav = &state.tele_fav;
        hits.retain(|&i| {
            crate::product::tele_catalog::get(i)
                .map(|t| fav.iter().any(|n| n.eq_ignore_ascii_case(&t.name)))
                .unwrap_or(false)
        });
    }
    state.tele_hits = hits;
    state.tele_hits_key = key;
}

fn tele_hits_fingerprint(state: &UiState) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    state.tele_query.hash(&mut h);
    state.tele_fav_only.hash(&mut h);
    state.tele_fav.hash(&mut h);
    state.tele_recent.hash(&mut h);
    h.finish()
}

/// Type into the teleport search box while it has focus.
pub fn tele_text_input(state: &mut UiState, ch: &str) -> bool {
    if state.teleport_open && state.tele_coords_focus {
        return tele_coords_input(state, ch);
    }
    if !state.teleport_open || !state.tele_search_focus {
        return false;
    }
    match ch {
        "\u{8}" => {
            state.tele_query.pop();
        }
        "\n" | "\r" => {}
        c if c.chars().all(|x| !x.is_control()) => {
            if state.tele_query.len() < 48 {
                state.tele_query.push_str(c);
            }
        }
        _ => return true,
    }
    state.list_offset = 0;
    invalidate_tele_hits(state);
    true
}

fn tele_coords_input(state: &mut UiState, ch: &str) -> bool {
    match ch {
        "\u{8}" => {
            state.tele_coords.pop();
        }
        "\n" | "\r" => {}
        c if c.chars().all(|x| !x.is_control()) => {
            if state.tele_coords.len() < 64 {
                state.tele_coords.push_str(c);
            }
        }
        _ => {}
    }
    true
}

/// Type into the glue create name field.
pub fn glue_name_input(state: &mut UiState, ch: &str) -> bool {
    if !state.glue_create || !state.glue_name_focus {
        return false;
    }
    match ch {
        "\u{8}" => {
            state.glue_name.pop();
        }
        "\n" | "\r" => {}
        c if c.chars().all(|x| !x.is_control()) => {
            if state.glue_name.len() < 12 {
                state.glue_name.push_str(c);
            }
        }
        _ => {}
    }
    true
}

/// Parse `map x y z` or `x y z` (current map filled by host).
pub fn parse_tele_coords(state: &UiState) -> Action {
    let parts: Vec<&str> = state.tele_coords.split_whitespace().collect();
    match parts.as_slice() {
        [x, y, z] => {
            let Ok(x) = x.parse::<i32>() else {
                return Action::None;
            };
            let Ok(y) = y.parse::<i32>() else {
                return Action::None;
            };
            let Ok(z) = z.parse::<i32>() else {
                return Action::None;
            };
            Action::TeleportGo {
                map: u32::MAX, // host substitutes current map
                x,
                y,
                z,
            }
        }
        [map, x, y, z] => {
            let Ok(map) = map.parse::<u32>() else {
                return Action::None;
            };
            let Ok(x) = x.parse::<i32>() else {
                return Action::None;
            };
            let Ok(y) = y.parse::<i32>() else {
                return Action::None;
            };
            let Ok(z) = z.parse::<i32>() else {
                return Action::None;
            };
            Action::TeleportGo { map, x, y, z }
        }
        _ => Action::None,
    }
}

fn invalidate_tele_hits(state: &mut UiState) {
    state.tele_hits_key = u64::MAX;
}

/// Enter in the teleport search box: travel to the sole match when unique.
pub fn tele_submit(state: &mut UiState) -> Action {
    if !state.teleport_open {
        return Action::None;
    }
    if state.tele_hits.len() == 1 {
        return tele_travel_at(state, 0, false);
    }
    if let Some(t) = crate::product::tele_catalog::resolve_one(&state.tele_query) {
        remember_tele_recent(state, &t.name);
        return Action::Teleport {
            name: t.name.clone(),
        };
    }
    Action::None
}

fn item_add_at(state: &mut UiState, index: usize, shift: bool) -> Action {
    let Some(&entry) = state.item_hits.get(index) else {
        return Action::None;
    };
    let count = if shift { 1 } else { state.item_count.max(1) };
    remember_recent(state, entry);
    Action::AddItem { entry, count }
}

fn remember_recent(state: &mut UiState, entry: u32) {
    if let Some(pos) = state.item_recent.iter().position(|&e| e == entry) {
        state.item_recent.remove(pos);
    }
    state.item_recent.insert(0, entry);
    state.item_recent.truncate(12);
}

/// Recompute [`UiState::item_hits`] from the query / fav / recent lists.
pub fn refresh_item_hits(state: &mut UiState, me: Option<crate::product::UsableMe>) {
    let usable = if state.item_usable { me } else { None };
    let key = item_hits_fingerprint(state, usable);
    if key == state.item_hits_key {
        return;
    }
    let q = state.item_query.trim();
    let mut hits: Vec<u32> = if q.is_empty() {
        crate::product::items_catalog::base_list(&state.item_fav, &state.item_recent)
            .into_iter()
            .map(|i| i.entry)
            .collect()
    } else {
        crate::product::items_catalog::search(q, usable, 400)
            .into_iter()
            .map(|i| i.entry)
            .collect()
    };
    if state.item_fav_only {
        hits.retain(|e| state.item_fav.contains(e));
    }
    state.item_hits = hits;
    state.item_hits_key = key;
}

fn item_hits_fingerprint(state: &UiState, me: Option<crate::product::UsableMe>) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    state.item_query.hash(&mut h);
    state.item_usable.hash(&mut h);
    state.item_fav_only.hash(&mut h);
    state.item_fav.hash(&mut h);
    state.item_recent.hash(&mut h);
    match me {
        Some(m) => {
            m.level.hash(&mut h);
            m.class_id.hash(&mut h);
            m.race_id.hash(&mut h);
        }
        None => 0u8.hash(&mut h),
    }
    h.finish()
}

/// Type into the items search box while it has focus.
pub fn item_text_input(state: &mut UiState, ch: &str) -> bool {
    if !state.items_open || !state.item_search_focus {
        return false;
    }
    match ch {
        "\u{8}" => {
            state.item_query.pop();
        }
        "\n" | "\r" => {
            // Enter: if exactly one hit, add it.
            if state.item_hits.len() == 1 {
                // Caller still needs AddItem — signal via refreshing then leaving hits.
            }
        }
        c if c.chars().all(|x| !x.is_control()) => {
            if state.item_query.len() < 48 {
                state.item_query.push_str(c);
            }
        }
        _ => return true,
    }
    state.list_offset = 0;
    invalidate_item_hits(state);
    true
}

fn invalidate_item_hits(state: &mut UiState) {
    state.item_hits_key = u64::MAX;
}

/// Enter in the items search box: add the sole match when unique.
pub fn item_submit(state: &mut UiState) -> Action {
    if !state.items_open {
        return Action::None;
    }
    if state.item_hits.len() == 1 {
        return item_add_at(state, 0, false);
    }
    if let Some(it) = crate::product::items_catalog::resolve_one(&state.item_query) {
        remember_recent(state, it.entry);
        return Action::AddItem {
            entry: it.entry,
            count: state.item_count.max(1),
        };
    }
    Action::None
}

fn page_step(state: &UiState) -> usize {
    if state.dungeon_open {
        12
    } else if state.teleport_open {
        14
    } else if state.companions_open {
        24
    } else if state.items_open {
        16
    } else if state.gossip_open {
        16
    } else if state.spellbook_open
        || state.loot_open
        || state.merchant_open
        || state.trainer_open
        || state.craft_open
        || state.keybind_open
    {
        12
    } else {
        8
    }
}

/// Keyboard shortcuts while in-world.
pub fn key(state: &mut UiState, key: &str) -> Action {
    match key {
        "Escape" => {
            if state.esc_open
                || state.bags_open
                || state.spellbook_open
                || state.character_open
                || state.inspect_open
                || state.talents_open
                || state.map_open
                || state.options_open
                || state.keybind_open
                || state.dungeon_open
                || state.bots_open
                || state.farm_open
                || state.teleport_open
                || state.items_open
                || state.companions_open
                || state.achievements_open
                || state.gm_open
                || state.loot_open
                || state.merchant_open
                || state.trainer_open
                || state.gossip_open
            {
                let npc = npc_open(state);
                state.close_all_panels();
                if npc {
                    Action::CloseNpc
                } else {
                    Action::ClosePanel
                }
            } else {
                state.esc_open = true;
                Action::ToggleEsc
            }
        }
        "b" | "B" => click(state, id::TOGGLE_BAGS),
        "p" | "P" => click(state, id::TOGGLE_SPELLBOOK),
        "c" | "C" => click(state, id::TOGGLE_CHARACTER),
        "n" | "N" => click(state, id::TOGGLE_TALENTS),
        "m" | "M" => click(state, id::TOGGLE_MAP),
        "y" | "Y" => click(state, id::CMD_ACHIEVE),
        "j" | "J" => click(state, id::CMD_TELEPORT),
        "i" | "I" => click(state, id::CMD_ITEMS),
        "o" | "O" => click(state, id::CMD_BOTS),
        "h" | "H" => click(state, id::CMD_FARM),
        "l" | "L" => click(state, id::CMD_DUNGEON),
        "g" | "G" => click(state, id::CMD_GM),
        _ => Action::None,
    }
}

fn npc_open(state: &UiState) -> bool {
    state.loot_open
        || state.merchant_open
        || state.trainer_open
        || state.gossip_open
        || state.bank_open
}

fn other_panel_open(state: &UiState) -> bool {
    state.bags_open
        || state.spellbook_open
        || state.character_open
        || state.inspect_open
        || state.talents_open
        || state.map_open
        || state.options_open
        || state.keybind_open
        || state.dungeon_open
        || state.bots_open
        || state.farm_open
        || state.teleport_open
        || state.items_open
        || state.companions_open
        || state.achievements_open
        || state.gm_open
        || state.esc_open
}

fn reset_glue_look(state: &mut UiState) {
    state.glue_skin = 0;
    state.glue_face = 0;
    state.glue_hair = 0;
    state.glue_hair_color = 0;
    state.glue_facial = 0;
}

fn nudge_glue_look(state: &mut UiState, which: u8, delta: i8) {
    let slot = match which {
        0 => &mut state.glue_skin,
        1 => &mut state.glue_face,
        2 => &mut state.glue_hair,
        3 => &mut state.glue_hair_color,
        _ => &mut state.glue_facial,
    };
    let next = i16::from(*slot) + i16::from(delta);
    *slot = next.clamp(0, 255) as u8;
}

/// Clamp look dials against snapshot maxima (host calls after fill).
pub fn clamp_glue_look(state: &mut UiState, look: &crate::snapshot::CreateLookSnap) {
    let caps = [
        look.skin,
        look.face,
        look.hair_style,
        look.hair_color,
        look.facial_hair,
    ];
    let vals = [
        &mut state.glue_skin,
        &mut state.glue_face,
        &mut state.glue_hair,
        &mut state.glue_hair_color,
        &mut state.glue_facial,
    ];
    for (v, cap) in vals.into_iter().zip(caps) {
        if cap > 0 {
            *v = (*v).min(cap.saturating_sub(1));
        }
    }
}
