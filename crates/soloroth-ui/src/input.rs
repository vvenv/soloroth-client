//! Pointer / key routing into [`UiState`].

use crate::product::{self, hit as phit};
use crate::quad::{Frame, HitId, Rect};
use crate::snapshot::{CraftRow, Snapshot};
use crate::state::{
    action_ui_to_wire, id, ContentDrag, DragPayload, ItemFilterMenu, MapMenu, PanelDrag,
    PendingDestroy, UiState, UnitMenu, UnitMenuKind,
};

// HitId patterns below match the const ids in `state::id`.

/// Host-facing action after a click.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    ToggleBags,
    /// Open bank via self banker, or close if already open.
    ToggleBank,
    ToggleSpellbook,
    ToggleCharacter,
    ToggleSkills,
    ToggleReputation,
    ToggleTalents,
    ToggleMap,
    ToggleEsc,
    /// Submit slash / say from the Enter chat box.
    ChatSay {
        text: String,
    },
    OpenOptions,
    OpenKeybind,
    Logout,
    Quit,
    /// Soloroth: re-exec the client binary — no reference equivalent.
    Restart,
    ClosePanel,
    /// Close one NPC / profession window on the wire (`loot` / `merchant` / `trainer` /
    /// `gossip` / `bank` / `craft`) — not just the paint flag.
    CloseNpc(&'static str),
    ActionButton(u32),
    BagSlot(u32),
    BagPage(usize),
    Loot(u32),
    /// Buy one from the open vendor (`BuyMerchantItem` — right-click the row).
    Merchant(u32),
    Trainer(u32),
    Gossip(u32),
    /// Withdraw bank vault slot → backpack.
    BankSlot(u32),
    /// Place / replace a container from the bag grid onto an equipped or bank bag face.
    BagFacePlace {
        face_wire: u8,
        from_page: usize,
        from_index: u32,
    },
    /// Unequip a bag face into the backpack (first free).
    BagFaceUnequip {
        face_wire: u8,
    },
    /// Swap two bag faces (equipped ↔ equipped, or bank ↔ bank).
    BagFaceSwap {
        from_wire: u8,
        to_wire: u8,
    },
    /// Unequip a bag face into a specific bag-grid slot.
    BagFaceToSlot {
        face_wire: u8,
        to_page: usize,
        to_index: u32,
    },
    /// Purchase the next bank bag slot.
    BuyBankSlot,
    /// Craft / tradeskill recipe index into snap.craft; `count` from the qty stepper.
    Craft {
        index: u32,
        count: u32,
    },
    /// 「全部」: same as [`Self::Craft`] with `count` = materials available (clamped ≥ 1).
    CraftAll {
        index: u32,
        count: u32,
    },
    /// Client-side bag sort request.
    BagSort,
    BankSort,
    Unequip(u8),
    /// `wire_slot = None` → first empty main-bar slot; `Some` → that 0-based wire slot.
    PlaceSpellOnBar {
        spell_id: u32,
        wire_slot: Option<u8>,
    },
    /// Place a bag item template on a 0-based wire action slot.
    PlaceItemOnBar {
        entry: u32,
        wire_slot: u8,
    },
    /// Swap/move two action buttons (0-based wire slots).
    ActionSwap {
        from_wire: u8,
        to_wire: u8,
    },
    /// Clear a 0-based wire action slot (dragged off the bar).
    ActionClear {
        wire: u8,
    },
    KeybindSet {
        command: String,
        key: String,
    },
    KeybindClear {
        command: String,
    },
    CancelAura(u32),
    SelectUnit {
        token: String,
    },
    BagSwap {
        from_page: usize,
        from_index: u32,
        to_page: usize,
        to_index: u32,
    },
    /// Swap / move between a bag-grid slot and a bank-grid slot.
    BagBankSwap {
        bag_page: usize,
        bag_index: u32,
        bank_index: u32,
    },
    /// Swap / move two bank-grid slots.
    BankSwap {
        from_index: u32,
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
    /// Options: action-bar / aura hover shows spell (or item) description.
    ToggleSpellTips,
    /// Options: show current target HP above its head when in range.
    ToggleTargetOverhead,
    /// Options: fly-to-bag loot animation.
    ToggleLootFx,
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
    VolumeDelta(i8),
    MusicDelta(i8),
    /// Product panel button: `.say` / cast / additem (host resolves by range).
    FeatCmd(u32),
    /// Items search: `.additem entry count` (count already resolved for shift).
    AddItem {
        entry: u32,
        count: u32,
    },
    /// Toggle favourite for an item entry.
    ItemToggleFav {
        entry: u32,
    },
    ListPrev,
    ListNext,
    CompanionTabPet,
    CompanionTabMount,
    /// Farm top-bar stop → `.solo stop`.
    FarmStop,
    /// `.tele <name>`.
    Teleport {
        name: String,
    },
    TeleportGo {
        map: u32,
        x: i32,
        y: i32,
        z: i32,
    },
    /// Restore position saved before the last tele / map jump.
    TeleportBack,
    DungeonResetAll,
    /// Toggle minimap boss-progress list (UI-only).
    DungeonProgressToggle,
    /// Toggle Find Herbs / Find Minerals (cast when off, cancel aura when on).
    ToggleTrack {
        spell_id: u32,
        active: bool,
    },
    /// World map zone row index into snap.map_zones (zoom into zone).
    MapZone(usize),
    /// Click on map canvas: UV milli (0..1000) → host `.go xy`.
    MapClick {
        u_milli: u16,
        v_milli: u16,
    },
    /// Confirm the minimap teleport marker → host `.go xy` on the current map. Coords are
    /// signed milli-yards (`Eq` on `Action` forbids float fields).
    TeleportMinimap {
        x_milli: i32,
        y_milli: i32,
    },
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
    /// Leave create back to character select (host switches glue screen).
    GlueCreateCancel,
    /// Submit create with current glue_* fields (host reads snapshot races/classes).
    GlueCreateOk,
    GlueSelect(usize),
    /// Push race / sex / class from UiState into the glue create booth.
    GlueSyncCreate,
    /// Nudge create look dial: which 0..4, delta ±1.
    GlueLookNudge {
        which: u8,
        delta: i8,
    },
    /// Exclusive modal accept / decline / alt (soulstone).
    ModalAccept,
    ModalDecline,
    ModalAlt,
    /// Open inspect panel for the current target (sends CMSG_INSPECT).
    OpenInspect,
    /// Invite the current target by name (`CMSG_GROUP_INVITE`).
    UnitInvite,
    /// Follow the current target (`FollowUnit("target")`).
    UnitFollow,
    SkillsPrev,
    SkillsNext,
    /// Dismiss one new-spell toast by spell id (host drops it from the queue).
    DismissNewSpell(u32),
}

pub fn hit_at(frame: &Frame, x: f32, y: f32) -> Option<&crate::quad::Hit> {
    let mut best: Option<&crate::quad::Hit> = None;
    for h in &frame.hits {
        if h.rect.contains(x, y) {
            match best {
                Some(b) if b.z >= h.z => {}
                _ => best = Some(h),
            }
        }
    }
    best
}

pub fn hit_test(frame: &Frame, x: f32, y: f32) -> Option<HitId> {
    hit_at(frame, x, y).map(|h| h.id)
}

pub fn set_hover(state: &mut UiState, frame: &Frame, x: f32, y: f32) {
    state.pointer = Some((x, y));
    match hit_at(frame, x, y) {
        Some(h) => {
            state.hover = Some(h.id);
            state.hover_rect = Some(h.rect);
        }
        None => {
            state.hover = None;
            state.hover_rect = None;
        }
    }
}

/// Hit ids that own the mouse wheel over the bottom-left message log.
pub fn message_log_takes_wheel(id: u32) -> bool {
    id == id::MESSAGE_LOG.0 || id == id::LOG_SCROLL_UP.0 || id == id::LOG_SCROLL_DOWN.0
}

/// One wheel notch: `up` = older lines (scroll away from bottom). Steps a few lines.
pub fn message_log_wheel(state: &mut UiState, up: bool) {
    const STEP: usize = 3;
    if up {
        state.log_scroll = state.log_scroll.saturating_add(STEP);
    } else {
        state.log_scroll = state.log_scroll.saturating_sub(STEP);
    }
}

/// Hit ids that own the mouse wheel over the talent tree canvas.
pub fn talent_takes_wheel(id: u32) -> bool {
    id == id::TALENT_CANVAS.0
        || id == id::TALENT_SCROLL_UP.0
        || id == id::TALENT_SCROLL_DOWN.0
        || (id::TALENT_NODE_BASE.0..id::TALENT_NODE_BASE.0 + 64).contains(&id)
}

/// One wheel notch over the talent tree: `up` scrolls toward the top.
pub fn talent_wheel(state: &mut UiState, up: bool) {
    // About half a talent row (CELL 48 + GAP 14).
    const STEP: f32 = 31.0;
    if up {
        state.talent_scroll = (state.talent_scroll - STEP).max(0.0);
    } else {
        state.talent_scroll += STEP;
    }
}

/// Panels that paint a ‹ › pager (wheel flips a page; talents use continuous scroll instead).
fn is_paged_panel(key: &str) -> bool {
    matches!(
        key,
        "spellbook"
            | "skills"
            | "reputation"
            | "craft"
            | "keybind"
            | "loot"
            | "merchant"
            | "trainer"
            | "gossip"
            | "dungeon"
            | "teleport"
            | "items"
            | "companions"
            | "achievements"
    )
}

/// Pointer over a ‹ › panel claims the wheel (stops camera zoom).
pub fn paged_panel_takes_wheel(state: &UiState, x: f32, y: f32) -> bool {
    panel_at(state, x, y).is_some_and(is_paged_panel)
}

/// One wheel notch over a paged panel: `up` = ‹ (previous), `down` = › (next).
pub fn paged_panel_wheel(state: &mut UiState, x: f32, y: f32, up: bool) {
    let Some(key) = panel_at(state, x, y).map(str::to_owned) else {
        return;
    };
    page_panel(state, &key, if up { -1 } else { 1 });
}

/// Pointer over the minimap tile (geometry from last paint; not a click hit).
pub fn minimap_takes_wheel(state: &UiState, x: f32, y: f32) -> bool {
    state.minimap_rect.is_some_and(|r| r.contains(x, y))
}

/// One wheel notch over the minimap: `up` zooms in (higher index, tighter radius).
pub fn minimap_wheel(state: &mut UiState, up: bool) {
    let step: i8 = if up { 1 } else { -1 };
    state.minimap_zoom_delta = state.minimap_zoom_delta.saturating_add(step);
}

/// Route a native-UI wheel notch. Returns true when consumed (do not zoom the camera).
pub fn try_native_wheel(state: &mut UiState, hit: Option<u32>, x: f32, y: f32, up: bool) -> bool {
    if hit.is_some_and(message_log_takes_wheel) {
        message_log_wheel(state, up);
        return true;
    }
    if hit.is_some_and(talent_takes_wheel) {
        talent_wheel(state, up);
        return true;
    }
    if paged_panel_takes_wheel(state, x, y) {
        paged_panel_wheel(state, x, y, up);
        return true;
    }
    if minimap_takes_wheel(state, x, y) {
        minimap_wheel(state, up);
        return true;
    }
    false
}

/// Flip one page on `key` (`dir` < 0 → prev, > 0 → next). Uses the panel under the cursor so
/// craft keeps its own offset when it shares the screen with the spellbook.
fn page_panel(state: &mut UiState, key: &str, dir: i32) {
    match key {
        "craft" => {
            const STEP: usize = CRAFT_VISIBLE;
            if dir < 0 {
                state.craft_offset = state.craft_offset.saturating_sub(STEP);
            } else {
                state.craft_offset = state.craft_offset.saturating_add(STEP);
            }
        }
        "dungeon" if state.dungeon_map_tab => cycle_atlas_map(state, dir),
        k if is_paged_panel(k) => {
            let step = page_step_for(k);
            if dir < 0 {
                state.list_offset = state.list_offset.saturating_sub(step);
            } else {
                state.list_offset = state.list_offset.saturating_add(step);
            }
        }
        _ => {}
    }
}

fn page_step_for(key: &str) -> usize {
    match key {
        "dungeon" => 12,
        "teleport" => 14,
        "companions" => 24,
        "items" => crate::features::ITEMS_VISIBLE,
        "gossip" => 16,
        "spellbook" => SPELLBOOK_VISIBLE,
        "achievements" => crate::features::ACH_LIST_VISIBLE,
        "loot" | "merchant" | "trainer" => NPC_ITEM_LIST_VISIBLE,
        "keybind" => KEYBIND_VISIBLE,
        "reputation" => REPUTATION_VISIBLE,
        _ => 8,
    }
}

/// Rows painted in the reputation panel.
pub const REPUTATION_VISIBLE: usize = 14;

/// Arrow click: scroll one painted page toward older (`up`) or newer.
fn message_log_page(state: &mut UiState, up: bool) {
    let page = state.log_page.max(1);
    if up {
        state.log_scroll = state.log_scroll.saturating_add(page);
    } else {
        state.log_scroll = state.log_scroll.saturating_sub(page);
    }
}

/// Highest-z panel seat under `(x,y)`, if any.
pub fn panel_at(state: &UiState, x: f32, y: f32) -> Option<&str> {
    let mut best: Option<&(String, crate::quad::Rect, u32)> = None;
    for seat in &state.panel_seats {
        if seat.1.contains(x, y) {
            match best {
                Some(b) if b.2 >= seat.2 => {}
                _ => best = Some(seat),
            }
        }
    }
    best.map(|(k, _, _)| k.as_str())
}

/// Bring the panel under `(x,y)` to the front (next paint). Returns true if a seat hit.
pub fn raise_panel_at(state: &mut UiState, x: f32, y: f32) -> bool {
    let Some(key) = panel_at(state, x, y).map(|k| k.to_string()) else {
        return false;
    };
    state.raise_panel(&key);
    true
}

/// Start a title-bar drag if `(x,y)` hits a painted drag bar (highest z wins).
pub fn begin_panel_drag(state: &mut UiState, x: f32, y: f32) -> bool {
    let mut best: Option<&(String, crate::quad::Rect, u32)> = None;
    for bar in &state.drag_bars {
        if bar.1.contains(x, y) {
            match best {
                Some(b) if b.2 >= bar.2 => {}
                _ => best = Some(bar),
            }
        }
    }
    let Some((key, _, _)) = best else {
        return false;
    };
    let key = key.clone();
    state.raise_panel(&key);
    let (dx, dy) = state.layout.offset(&key);
    state.panel_drag = Some(PanelDrag {
        key,
        start_x: x,
        start_y: y,
        origin_dx: dx,
        origin_dy: dy,
    });
    true
}

/// Follow the cursor while a title-bar drag is active.
pub fn update_panel_drag(state: &mut UiState, x: f32, y: f32) {
    let Some(drag) = state.panel_drag.clone() else {
        return;
    };
    state.layout.set_offset(
        &drag.key,
        drag.origin_dx + (x - drag.start_x),
        drag.origin_dy + (y - drag.start_y),
    );
}

/// End title-bar drag; returns true if one was in progress (caller may persist layout).
pub fn end_panel_drag(state: &mut UiState) -> bool {
    state.panel_drag.take().is_some()
}

/// Start paperdoll well drag-rotate at pointer `x` (character or observe).
pub fn begin_char_model_drag(state: &mut UiState, x: f32) -> bool {
    let has_well = (state.character_open && state.char_model_rect.is_some())
        || (state.inspect_open && state.inspect_model_rect.is_some());
    if !has_well {
        return false;
    }
    state.char_model_drag = Some(crate::state::CharModelDrag {
        start_x: x,
        start_facing: state.char_model_facing,
    });
    true
}

/// Follow horizontal pointer motion → paperdoll yaw (drag right turns the model with the drag).
pub fn update_char_model_drag(state: &mut UiState, x: f32) {
    let Some(drag) = state.char_model_drag.as_ref() else {
        return;
    };
    // ~0.02 rad/px; drag right increases facing (CCW about +Y), so the figure follows the pointer.
    state.char_model_facing = drag.start_facing + (x - drag.start_x) * 0.02;
}

/// End paperdoll drag-rotate; returns true if one was active.
pub fn end_char_model_drag(state: &mut UiState) -> bool {
    state.char_model_drag.take().is_some()
}

/// Start glue booth drag-rotate at pointer `x` (facing already seeded by the host).
pub fn begin_glue_model_drag(state: &mut UiState, x: f32) -> bool {
    state.glue_model_drag = Some(crate::state::CharModelDrag {
        start_x: x,
        start_facing: state.glue_model_facing,
    });
    true
}

/// Follow horizontal pointer motion → glue booth yaw (same sense as paperdoll).
pub fn update_glue_model_drag(state: &mut UiState, x: f32) {
    let Some(drag) = state.glue_model_drag.as_ref() else {
        return;
    };
    state.glue_model_facing = drag.start_facing + (x - drag.start_x) * 0.02;
}

/// End glue booth drag-rotate; returns true if one was active.
pub fn end_glue_model_drag(state: &mut UiState) -> bool {
    state.glue_model_drag.take().is_some()
}

fn track_toggle(snap: &Snapshot, herbs: bool) -> Action {
    let btn = if herbs {
        &snap.track_herbs
    } else {
        &snap.track_minerals
    };
    if !btn.known || btn.spell_id == 0 {
        return Action::None;
    }
    Action::ToggleTrack {
        spell_id: btn.spell_id,
        active: btn.active,
    }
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
    // Unit / map context menus: row click, or dismiss on any other left click.
    if state.unit_menu.is_some() {
        if let Some(action) = unit_menu_click(state, id) {
            return action;
        }
        state.unit_menu = None;
    }
    if state.map_menu.is_some() && id != phit::MAP_MENU_TELE && id != phit::MAP_MENU_ZOOM {
        state.map_menu = None;
    }
    if state.minimap_tele.is_some() && id != phit::MAP_MINIMAP && id != phit::MAP_MINIMAP_TELE {
        state.minimap_tele = None;
    }
    // Farm dropdown: dismiss on any click that is not the trigger or a row.
    if state.farm_open
        && id != id::FARM_DROPDOWN
        && !(phit::FARM.0..phit::FARM.0 + crate::product::FARM_BTNS.len() as u32).contains(&id.0)
    {
        state.farm_open = false;
    }
    if state.item_filter_menu.is_some()
        && !matches!(
            id,
            phit::ITEM_FILTER_QUALITY
                | phit::ITEM_FILTER_CLASS
                | phit::ITEM_FILTER_SUBCLASS
                | phit::ITEM_FILTER_SLOT
        )
        && !(phit::ITEM_FILTER_OPTION.0..phit::ITEM_FILTER_OPTION.0 + 32).contains(&id.0)
    {
        state.item_filter_menu = None;
    }
    match id {
        id::MODAL_ACCEPT => Action::ModalAccept,
        id::MODAL_DECLINE => Action::ModalDecline,
        id::MODAL_ALT => Action::ModalAlt,
        id::UNIT_MENU_INSPECT
        | id::UNIT_MENU_INVITE
        | id::UNIT_MENU_FOLLOW
        | id::UNIT_MENU_RESET
        | id::UNIT_MENU_BOTS_FILL2
        | id::UNIT_MENU_BOTS_FILL3
        | id::UNIT_MENU_BOTS_DISMISS
        | id::UNIT_MENU_CANCEL => unit_menu_click(state, id).unwrap_or(Action::None),
        id::SKILLS_PREV => {
            page_panel(state, "skills", -1);
            Action::SkillsPrev
        }
        id::SKILLS_NEXT => {
            page_panel(state, "skills", 1);
            Action::SkillsNext
        }
        id::CRAFT_PREV => {
            page_panel(state, "craft", -1);
            Action::ListPrev
        }
        id::CRAFT_NEXT => {
            page_panel(state, "craft", 1);
            Action::ListNext
        }
        id::CRAFT_HAVE_MATS => {
            state.craft_have_mats = !state.craft_have_mats;
            state.craft_offset = 0;
            Action::None
        }
        id::TRAINER_ONLY_LEARNABLE => {
            state.trainer_only_learnable = !state.trainer_only_learnable;
            state.list_offset = 0;
            Action::None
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
            state.list_offset = 0;
            state.keybind_listen = None;
            Action::OpenKeybind
        }
        id::ESC_LOGOUT => Action::Logout,
        id::ESC_QUIT => Action::Quit,
        id::ESC_RESTART => {
            state.esc_open = false;
            Action::Restart
        }
        id::TOGGLE_BAGS => {
            state.bags_open = !state.bags_open;
            Action::ToggleBags
        }
        id::CMD_BANK | id::BAG_BANK => Action::ToggleBank,
        id::TOGGLE_SPELLBOOK => {
            let on = !state.spellbook_open;
            state.close_all_panels();
            state.spellbook_open = on;
            state.spell_tab = 0;
            state.list_offset = 0;
            Action::ToggleSpellbook
        }
        id::TOGGLE_CHARACTER => {
            let on = !state.character_open;
            state.close_all_panels();
            state.character_open = on;
            Action::ToggleCharacter
        }
        id::CHAR_MODEL | id::GLUE_MODEL => Action::None,
        id::TOGGLE_SKILLS => {
            let on = !state.skills_open;
            state.close_all_panels();
            state.skills_open = on;
            state.skills_offset = 0;
            Action::ToggleSkills
        }
        id::TOGGLE_REPUTATION => {
            // Leave skills / craft open — same coexistence as GUIDE「可与技能 / 专业窗并存」.
            let on = !state.reputation_open;
            state.reputation_open = on;
            if on {
                state.list_offset = 0;
            }
            Action::ToggleReputation
        }
        id::TOGGLE_TALENTS => {
            let on = !state.talents_open;
            state.close_all_panels();
            state.talents_open = on;
            state.talent_scroll = 0.0;
            Action::ToggleTalents
        }
        id::TOGGLE_MAP => {
            let on = !state.map_open;
            state.close_all_panels();
            state.map_open = on;
            // Stock WorldMapFrame OnShow → SetMapToCurrentZone.
            if on {
                focus_map_on_player(state, snap);
            }
            Action::ToggleMap
        }
        id::TOGGLE_MENU => {
            state.esc_open = !state.esc_open;
            Action::ToggleEsc
        }
        id::FARM_STOP => Action::FarmStop,
        id::FARM_DROPDOWN => {
            // Toggle the top-center farm option list (does not close other panels).
            state.farm_open = !state.farm_open;
            Action::None
        }
        id::DUNGEON_PROGRESS => {
            state.dungeon_progress_open = !state.dungeon_progress_open;
            Action::DungeonProgressToggle
        }
        id::TRACK_HERBS => track_toggle(snap, true),
        id::TRACK_MINERALS => track_toggle(snap, false),
        id::PANEL_CLOSE => close_one_panel(state),
        id::PANEL_DRAG | id::PANEL_BODY => Action::None,
        id::OPT_VOL_DOWN => Action::VolumeDelta(-1),
        id::OPT_VOL_UP => Action::VolumeDelta(1),
        id::OPT_MUSIC_DOWN => Action::MusicDelta(-1),
        id::OPT_MUSIC_UP => Action::MusicDelta(1),
        id::OPT_SOUND_DOWN => Action::SoundDelta(-1),
        id::OPT_SOUND_UP => Action::SoundDelta(1),
        id::OPT_SPELL_TIPS => Action::ToggleSpellTips,
        id::OPT_TARGET_OVERHEAD => Action::ToggleTargetOverhead,
        id::OPT_LOOT_FX => Action::ToggleLootFx,
        id::CHAT_BOX => {
            state.chat_open = true;
            state.chat_focus = true;
            Action::None
        }
        id::TALENT_SCROLL_UP => {
            // One talent row toward the top.
            state.talent_scroll = (state.talent_scroll - 62.0).max(0.0);
            Action::None
        }
        id::TALENT_SCROLL_DOWN => {
            state.talent_scroll += 62.0;
            Action::None
        }
        id::TALENT_CANVAS => Action::None,
        id::LOG_SCROLL_UP => {
            message_log_page(state, true);
            Action::None
        }
        id::LOG_SCROLL_DOWN => {
            message_log_page(state, false);
            Action::None
        }
        id::MESSAGE_LOG => Action::None,
        HitId(v) if (id::SPELL_TAB_BASE.0..id::SPELL_TAB_BASE.0 + 16).contains(&v) => {
            state.spell_tab = (v - id::SPELL_TAB_BASE.0) as usize;
            state.list_offset = 0;
            Action::None
        }
        HitId(v) if (id::NEW_SPELL_X_BASE.0..id::NEW_SPELL_X_BASE.0 + 16).contains(&v) => {
            let i = (v - id::NEW_SPELL_X_BASE.0) as usize;
            match snap.new_spells.get(i) {
                Some(sp) => Action::DismissNewSpell(sp.spell_id),
                None => Action::None,
            }
        }
        // Toast icon is a drag source; a plain click does nothing (use the X to dismiss).
        HitId(v) if (id::NEW_SPELL_ICON_BASE.0..id::NEW_SPELL_ICON_BASE.0 + 16).contains(&v) => {
            Action::None
        }
        id::UNIT_PLAYER => unit_select_action(&snap.player),
        id::UNIT_TARGET => unit_select_action(&snap.target),
        id::UNIT_TARGETTARGET => unit_select_action(&snap.targettarget),
        id::UNIT_PET => unit_select_action(&snap.pet),
        HitId(v) if (id::UNIT_PARTY_BASE.0..id::UNIT_PARTY_BASE.0 + 4).contains(&v) => {
            party_select_action(&snap.party, (v - id::UNIT_PARTY_BASE.0) as usize)
        }
        HitId(v)
            if (id::UNIT_PARTY_TARGET_BASE.0..id::UNIT_PARTY_TARGET_BASE.0 + 4).contains(&v) =>
        {
            party_select_action(
                &snap.party_targets,
                (v - id::UNIT_PARTY_TARGET_BASE.0) as usize,
            )
        }
        HitId(v) if (id::EQUIP_BASE.0..id::EQUIP_BASE.0 + 19).contains(&v) => {
            Action::Unequip((v - id::EQUIP_BASE.0) as u8)
        }
        HitId(v) if (id::AURA_BASE.0..id::AURA_BASE.0 + 128).contains(&v) => {
            Action::CancelAura(v - id::AURA_BASE.0)
        }
        id if id == id::BANK_SORT => Action::BankSort,
        HitId(v) if (id::CRAFT_QTY_DOWN_BASE.0..id::CRAFT_QTY_DOWN_BASE.0 + 48).contains(&v) => {
            let vis = (v - id::CRAFT_QTY_DOWN_BASE.0) as usize;
            if let Some(row) = craft_row_at(state, snap, vis) {
                state.nudge_craft_qty(row.spell_id, row.num_available, -1);
            }
            Action::None
        }
        HitId(v) if (id::CRAFT_QTY_UP_BASE.0..id::CRAFT_QTY_UP_BASE.0 + 48).contains(&v) => {
            let vis = (v - id::CRAFT_QTY_UP_BASE.0) as usize;
            if let Some(row) = craft_row_at(state, snap, vis) {
                state.nudge_craft_qty(row.spell_id, row.num_available, 1);
            }
            Action::None
        }
        HitId(v) if (id::CRAFT_ALL_BASE.0..id::CRAFT_ALL_BASE.0 + 48).contains(&v) => {
            let vis = (v - id::CRAFT_ALL_BASE.0) as usize;
            match craft_snap_index(state, snap, vis) {
                Some(index) => match snap.craft.get(index) {
                    Some(row) if row.spell_id != 0 => Action::CraftAll {
                        index: index as u32,
                        count: row.num_available.max(1),
                    },
                    _ => Action::None,
                },
                None => Action::None,
            }
        }
        // Recipe body is hover-only (product tip); craft still goes through 「制造」.
        HitId(v) if (id::CRAFT_ROW_BASE.0..id::CRAFT_ROW_BASE.0 + 48).contains(&v) => Action::None,
        HitId(v) if (id::KEYBIND_ROW_BASE.0..id::KEYBIND_ROW_BASE.0 + 64).contains(&v) => {
            let vis = (v - id::KEYBIND_ROW_BASE.0) as usize;
            state.keybind_listen = Some(keybind_list_offset(state, snap) + vis);
            Action::None
        }
        id::CMD_DUNGEON => {
            let on = !state.dungeon_open;
            state.close_all_panels();
            state.dungeon_open = on;
            if on && snap.dungeon.active {
                state.dungeon_map_tab = true;
            }
            state.list_offset = 0;
            Action::OpenDungeon
        }
        id::CMD_BOTS => {
            // 组队 button removed from the strip; kept as a no-op for keybind back-compat.
            Action::None
        }
        id::CMD_FARM => {
            // 挂机 trigger lives at top-center (see `hud::farm_bar`); strip button is gone.
            Action::None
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
            if on {
                state.ach_cat = 0;
                state.list_offset = 0;
            }
            Action::OpenAchievements
        }
        id::CMD_GM => {
            let on = !state.gm_open;
            state.close_all_panels();
            state.gm_open = on;
            Action::OpenGm
        }
        id::LIST_PREV => {
            page_panel(state, list_pager_key(state), -1);
            Action::ListPrev
        }
        id::LIST_NEXT => {
            page_panel(state, list_pager_key(state), 1);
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
                state.glue_name_focus = false;
                Action::GlueCreateCancel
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
            Action::GlueSyncCreate
        }
        id::GLUE_SEX_F => {
            state.glue_sex = 1;
            reset_glue_look(state);
            Action::GlueSyncCreate
        }
        id::GLUE_FACTION_A => {
            if state.glue_faction != 0 {
                state.glue_faction = 0;
                pick_glue_race_for_faction(state, snap, true);
                reset_glue_look(state);
                Action::GlueSyncCreate
            } else {
                Action::None
            }
        }
        id::GLUE_FACTION_H => {
            if state.glue_faction != 1 {
                state.glue_faction = 1;
                pick_glue_race_for_faction(state, snap, false);
                reset_glue_look(state);
                Action::GlueSyncCreate
            } else {
                Action::None
            }
        }
        HitId(v) if (id::GLUE_RACE_BASE.0..id::GLUE_RACE_BASE.0 + 16).contains(&v) => {
            let i = (v - id::GLUE_RACE_BASE.0) as usize;
            state.glue_race_i = i;
            if let Some(race) = snap.create_races.get(i) {
                state.glue_faction = if race.faction.eq_ignore_ascii_case("Horde") {
                    1
                } else {
                    0
                };
            }
            state.glue_class_i = 0;
            reset_glue_look(state);
            Action::GlueSyncCreate
        }
        HitId(v) if (id::GLUE_CLASS_BASE.0..id::GLUE_CLASS_BASE.0 + 16).contains(&v) => {
            state.glue_class_i = (v - id::GLUE_CLASS_BASE.0) as usize;
            Action::GlueSyncCreate
        }
        HitId(v) if (id::GLUE_LOOK_BASE.0..id::GLUE_LOOK_BASE.0 + 10).contains(&v) => {
            let i = (v - id::GLUE_LOOK_BASE.0) as u8;
            let which = i / 2;
            let delta = if i % 2 == 0 { -1_i8 } else { 1 };
            nudge_glue_look(state, which, delta);
            Action::GlueLookNudge { which, delta }
        }
        // Craft 「制造」 before bag/action ranges; ids live at 1350+ (not under glue look).
        HitId(v) if (id::CRAFT_BASE.0..id::CRAFT_BASE.0 + 48).contains(&v) => {
            let vis = (v - id::CRAFT_BASE.0) as usize;
            match craft_snap_index(state, snap, vis) {
                Some(index) => match snap.craft.get(index) {
                    Some(row) if row.spell_id != 0 => {
                        let count = state.craft_qty(row.spell_id, row.num_available);
                        Action::Craft {
                            index: index as u32,
                            count,
                        }
                    }
                    _ => Action::None,
                },
                None => Action::None,
            }
        }
        HitId(v) if (id::ACTION_BASE.0..id::ACTION_BASE.0 + id::ACTION_SLOT_COUNT).contains(&v) => {
            let ui_i = v - id::ACTION_BASE.0;
            if let Some(drag) = state.drag.take() {
                state.drag_icon = None;
                return drop_on_action(state, drag, ui_i, snap);
            }
            // Host `native_press_slot` keys the wire ActionButton slot.
            Action::ActionButton(u32::from(action_ui_to_wire(ui_i)))
        }
        HitId(v) if (id::BAG_BASE.0..id::BAG_BASE.0 + id::BAG_SLOT_COUNT).contains(&v) => {
            bag_left_click(state, v - id::BAG_BASE.0, snap)
        }
        HitId(v) if (id::BAG_FILTER_BASE.0..id::BAG_FILTER_BASE.0 + 5).contains(&v) => {
            let f = (v - id::BAG_FILTER_BASE.0) as u8;
            state.bag_filter = f;
            Action::BagFilter(f)
        }
        HitId(v) if (id::LOOT_BASE.0..id::LOOT_BASE.0 + 64).contains(&v) => {
            Action::Loot(v - id::LOOT_BASE.0 + npc_item_list_offset(state, snap.loot.len()) as u32)
        }
        // Classic: left-click is PickupMerchantItem (cursor hold → bag slot). Native
        // buy is right-click only (`MerchantFrame.lua`); pickup cursor arc not wired yet.
        HitId(v) if (id::MERCHANT_BASE.0..id::MERCHANT_BASE.0 + 64).contains(&v) => Action::None,
        HitId(v) if (id::TRAINER_BASE.0..id::TRAINER_BASE.0 + 64).contains(&v) => {
            // Painted slot → filtered view index → raw snap.trainer index.
            let visual = (v - id::TRAINER_BASE.0) as usize;
            let view = trainer_view_indices(&snap.trainer, state.trainer_only_learnable);
            let off = trainer_list_offset(state, snap);
            let raw = view.get(off + visual).copied().unwrap_or(visual + off);
            Action::Trainer(raw as u32)
        }
        HitId(v) if (id::GOSSIP_BASE.0..id::GOSSIP_BASE.0 + 32).contains(&v) => {
            // Match paint's clamp — raw list_offset can overshoot after › on a short menu.
            let off = state
                .list_offset
                .min(page_max_offset(snap.gossip.len(), 16));
            Action::Gossip(v - id::GOSSIP_BASE.0 + off as u32)
        }
        HitId(v) if (id::BANK_BASE.0..id::BANK_BASE.0 + id::BANK_SLOT_COUNT).contains(&v) => {
            bank_left_click(state, v - id::BANK_BASE.0, snap)
        }
        HitId(v)
            if (id::BAG_FACE_BASE.0..id::BAG_FACE_BASE.0 + id::BAG_FACE_COUNT).contains(&v) =>
        {
            bag_face_click(state, (v - id::BAG_FACE_BASE.0) as usize, snap, false)
        }
        HitId(v)
            if (id::BANK_BAG_FACE_BASE.0..id::BANK_BAG_FACE_BASE.0 + id::BANK_BAG_FACE_COUNT)
                .contains(&v) =>
        {
            bag_face_click(state, (v - id::BANK_BAG_FACE_BASE.0) as usize, snap, true)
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
            state.talent_scroll = 0.0;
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
        id if id == phit::ITEM_FILTER_QUALITY => {
            toggle_item_filter_menu(state, ItemFilterMenu::Quality);
            Action::None
        }
        id if id == phit::ITEM_FILTER_CLASS => {
            toggle_item_filter_menu(state, ItemFilterMenu::Class);
            Action::None
        }
        id if id == phit::ITEM_FILTER_SUBCLASS => {
            toggle_item_filter_menu(state, ItemFilterMenu::Subclass);
            Action::None
        }
        id if id == phit::ITEM_FILTER_SLOT => {
            toggle_item_filter_menu(state, ItemFilterMenu::Slot);
            Action::None
        }
        HitId(v) if (phit::ITEM_FILTER_OPTION.0..phit::ITEM_FILTER_OPTION.0 + 32).contains(&v) => {
            select_item_filter_option(state, (v - phit::ITEM_FILTER_OPTION.0) as usize)
        }
        HitId(v) if (phit::ITEM_RESULT.0..phit::ITEM_RESULT.0 + 32).contains(&v) => {
            let i = (v - phit::ITEM_RESULT.0) as usize + items_list_offset(state);
            item_add_at(state, i)
        }
        id if id == phit::DUNGEON_TAB_LIST => {
            state.dungeon_map_tab = false;
            state.atlas_line = None;
            state.list_offset = 0;
            Action::None
        }
        id if id == phit::DUNGEON_TAB_MAP => {
            state.dungeon_map_tab = true;
            state.atlas_line = None;
            state.list_offset = 0;
            Action::None
        }
        id if id == phit::ATLAS_LOOT_BACK => {
            state.atlas_line = None;
            Action::None
        }
        HitId(v) if (phit::ATLAS_LINE_BASE.0..phit::ATLAS_LINE_BASE.0 + 64).contains(&v) => {
            let i = (v - phit::ATLAS_LINE_BASE.0) as usize;
            state.atlas_line = Some(i);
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
            // Tab 0 = Azeroth world sheet; 1.. = continents.
            let tab = (v - phit::MAP_CONT_BASE.0) as usize;
            state.map_menu = None;
            state.list_offset = 0;
            if tab == 0 {
                state.map_world = true;
                state.map_zone = None;
            } else {
                state.map_world = false;
                state.map_continent = tab - 1;
                state.map_zone = None;
            }
            Action::None
        }
        HitId(v) if (phit::MAP_ZONE_BASE.0..phit::MAP_ZONE_BASE.0 + 32).contains(&v) => {
            let i = (v - phit::MAP_ZONE_BASE.0) as usize + state.list_offset;
            state.map_world = false;
            state.map_zone = Some(i);
            state.map_menu = None;
            Action::MapZone(i)
        }
        id if id == phit::MAP_ZOOM_OUT => {
            state.map_world = true;
            state.map_zone = None;
            state.map_menu = None;
            Action::MapZoomOut
        }
        // Left-click canvas: drill into a zone under the UV, or open the ops menu at leaf.
        id if id == phit::MAP_CANVAS => map_canvas_left(state, snap),
        // Minimap click: the host already filled `state.minimap_tele` (world point + anchor)
        // before `click_snap`; the confirm icon paints on the next frame.
        id if id == phit::MAP_MINIMAP => Action::None,
        id if id == phit::MAP_MINIMAP_TELE => {
            let Some(marker) = state.minimap_tele.take() else {
                return Action::None;
            };
            Action::TeleportMinimap {
                x_milli: (marker.world.0 * 1000.0) as i32,
                y_milli: (marker.world.1 * 1000.0) as i32,
            }
        }
        id if id == phit::MAP_MENU_TELE => {
            let uv = state.map_menu.as_ref().and_then(|m| m.uv);
            state.map_menu = None;
            if let Some((u, v)) = uv {
                Action::MapClick {
                    u_milli: (u.clamp(0.0, 1.0) * 1000.0) as u16,
                    v_milli: (v.clamp(0.0, 1.0) * 1000.0) as u16,
                }
            } else {
                Action::None
            }
        }
        id if id == phit::MAP_MENU_ZOOM => {
            state.map_world = true;
            state.map_zone = None;
            state.map_menu = None;
            Action::MapZoomOut
        }
        HitId(v) if (phit::ATLAS_SELECT_BASE.0..phit::ATLAS_SELECT_BASE.0 + 64).contains(&v) => {
            let i = (v - phit::ATLAS_SELECT_BASE.0) as usize;
            if let Some(d) = product::DUNGEONS.get(i) {
                if let Some(m) = product::atlas_for_dungeon_zh(d.zh) {
                    state.atlas_key = m.key.to_string();
                    state.atlas_line = None;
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
        // Achievement rows: hover tip only (no click expand).
        HitId(v) if (phit::ACH_ROW_BASE.0..phit::ACH_ROW_BASE.0 + 16).contains(&v) => Action::None,
        HitId(v) if (phit::SPELL_CAST.0..phit::SPELL_CAST.0 + 32).contains(&v) => {
            let vis = (v - phit::SPELL_CAST.0) as usize;
            let idx = spell_abs_index(state, snap, vis);
            Action::FeatCmd(phit::SPELL_CAST.0 + idx as u32)
        }
        HitId(v)
            if (phit::BOTS.0..phit::BOTS.0 + crate::product::BOTS_BTNS.len() as u32)
                .contains(&v)
                || (phit::FARM.0..phit::FARM.0 + crate::product::FARM_BTNS.len() as u32)
                    .contains(&v)
                || (phit::GM.0..phit::GM.0 + crate::product::GM_BTNS.len() as u32).contains(&v)
                || (phit::DUNGEON_GO.0
                    ..phit::DUNGEON_GO.0 + crate::product::DUNGEONS.len() as u32)
                    .contains(&v)
                || (phit::DUNGEON_RESET.0
                    ..phit::DUNGEON_RESET.0 + crate::product::DUNGEONS.len() as u32)
                    .contains(&v)
                || (phit::TELE.0..phit::TELE.0 + crate::product::TELES.len() as u32)
                    .contains(&v)
                || (phit::ITEM.0..phit::ITEM.0 + crate::product::ITEMS.len() as u32)
                    .contains(&v)
                || (phit::COMP.0..phit::COMP.0 + crate::product::COMPANIONS.len() as u32)
                    .contains(&v) =>
        {
            // Farm dropdown rows: close the picker after choosing a mode.
            if (phit::FARM.0..phit::FARM.0 + crate::product::FARM_BTNS.len() as u32).contains(&v) {
                state.farm_open = false;
            }
            Action::FeatCmd(v)
        }
        _ => Action::None,
    }
}

/// Spells painted in the spellbook grid (must match [`crate::panels`] paint: 6×2).
pub const SPELLBOOK_VISIBLE: usize = 12;

/// Start offset of the last discrete page (`0`, `vis`, `2*vis`, …).
///
/// Unlike `total.saturating_sub(vis)`, a short last page is **not** back-filled with
/// rows from the previous page — that fill made paint show overlapping tails while
/// hover/click still used the stepped offset (or a healed slide), so tips mismatched.
pub fn page_max_offset(total: usize, vis: usize) -> usize {
    if vis == 0 || total == 0 {
        0
    } else {
        (total.saturating_sub(1) / vis) * vis
    }
}

fn spell_tab_offset(state: &UiState, snap: &Snapshot) -> usize {
    let tab = state.spell_tab.min(snap.spell_tabs.len().saturating_sub(1));
    snap.spell_tabs.get(tab).map(|t| t.offset).unwrap_or(0)
}

/// Clamped page offset for the active spellbook tab — paint, hover tip, and cast
/// must all use this. Raw [`UiState::list_offset`] can overshoot after › clicks
/// (page step used to exceed the visible window), which made row N's tip/cast
/// resolve to a later tab's spell while the list still showed the clamped page.
pub fn spellbook_list_offset(state: &UiState, snap: &Snapshot) -> usize {
    let tab = state.spell_tab.min(snap.spell_tabs.len().saturating_sub(1));
    let slice_len = snap
        .spell_tabs
        .get(tab)
        .map(|t| t.count)
        .unwrap_or(snap.spells.len());
    state
        .list_offset
        .min(page_max_offset(slice_len, SPELLBOOK_VISIBLE))
}

/// Visible rows in the merchant / loot / trainer two-column list (`panels::item_list`).
pub const NPC_ITEM_LIST_VISIBLE: usize = 12;

/// Clamped page offset for merchant / loot / trainer — paint, hover tip, and buy/take/train
/// must all use this. `list_offset` is shared with spellbook / items / …, so a leftover page
/// from another window would otherwise miss the tip (and click the wrong row).
pub fn npc_item_list_offset(state: &UiState, total: usize) -> usize {
    state
        .list_offset
        .min(page_max_offset(total, NPC_ITEM_LIST_VISIBLE))
}

/// Indices into `snap.craft` for the painted list (`craft_have_mats` drops short recipes).
pub fn craft_view_indices(craft: &[CraftRow], have_mats_only: bool) -> Vec<usize> {
    if !have_mats_only {
        return (0..craft.len()).collect();
    }
    craft
        .iter()
        .enumerate()
        .filter(|(_, row)| row.available)
        .map(|(i, _)| i)
        .collect()
}

/// Indices into `snap.trainer` for the painted list (`trainer_only_learnable` drops known /
/// unavailable rows). Same unavailable / known detection as `panels::item_list` row colouring.
pub fn trainer_view_indices(
    trainer: &[crate::snapshot::ItemRow],
    only_learnable: bool,
) -> Vec<usize> {
    if !only_learnable {
        return (0..trainer.len()).collect();
    }
    trainer
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            let unavailable = row.detail.contains("不可") || row.detail.contains("不够");
            let known = row.detail.contains("已学");
            !unavailable && !known
        })
        .map(|(i, _)| i)
        .collect()
}

/// Clamped page offset for the filtered trainer list (paint / tip / train agree).
pub fn trainer_list_offset(state: &UiState, snap: &Snapshot) -> usize {
    let total = trainer_view_indices(&snap.trainer, state.trainer_only_learnable).len();
    state
        .list_offset
        .min(page_max_offset(total, NPC_ITEM_LIST_VISIBLE))
}

/// Craft / tradeskill rows painted per page (must match [`crate::panels`] craft list).
pub const CRAFT_VISIBLE: usize = 12;

/// Clamped craft page offset — paint, hover tip, and craft/create agree.
pub fn craft_list_offset(state: &UiState, snap: &Snapshot) -> usize {
    let total = craft_view_indices(&snap.craft, state.craft_have_mats).len();
    state
        .craft_offset
        .min(page_max_offset(total, CRAFT_VISIBLE))
}

/// `snap.craft` index for a painted craft row (`visual` = hit slot 0..VIS).
pub fn craft_snap_index(state: &UiState, snap: &Snapshot, visual: usize) -> Option<usize> {
    let view = craft_view_indices(&snap.craft, state.craft_have_mats);
    let off = craft_list_offset(state, snap);
    view.get(off + visual).copied()
}

fn craft_row_at<'a>(state: &UiState, snap: &'a Snapshot, visual: usize) -> Option<&'a CraftRow> {
    craft_snap_index(state, snap, visual).and_then(|i| snap.craft.get(i))
}

fn spell_abs_index(state: &UiState, snap: &Snapshot, visible_row: usize) -> usize {
    spell_tab_offset(state, snap) + spellbook_list_offset(state, snap) + visible_row
}

/// Pixel move before a left-press becomes a cursor drag.
const CONTENT_DRAG_PX: f32 = 8.0;

/// Shift-click a spellbook visible row → action bar placement; plain click casts.
pub fn spellbook_click(
    state: &UiState,
    visible_row: usize,
    shift: bool,
    snap: &Snapshot,
) -> Action {
    let idx = spell_abs_index(state, snap, visible_row);
    let Some(sp) = snap.spells.get(idx) else {
        return Action::None;
    };
    if shift {
        Action::PlaceSpellOnBar {
            spell_id: sp.spell_id,
            wire_slot: None,
        }
    } else {
        Action::FeatCmd(phit::SPELL_CAST.0 + idx as u32)
    }
}

/// Right-click a spellbook row → hold spell on the cursor for action-bar drop.
pub fn spellbook_pickup(state: &mut UiState, visible_row: usize, snap: &Snapshot) -> Action {
    let idx = spell_abs_index(state, snap, visible_row);
    let Some(sp) = snap.spells.get(idx) else {
        return Action::None;
    };
    if sp.spell_id == 0 {
        return Action::None;
    }
    set_drag(state, DragPayload::Spell(sp.spell_id), sp.icon.clone());
    Action::None
}

/// Companion catalog index from a pets/mounts hit id (absolute into [`product::COMPANIONS`]).
fn companion_index(id: HitId) -> Option<usize> {
    let n = product::COMPANIONS.len() as u32;
    if (phit::COMP.0..phit::COMP.0 + n).contains(&id.0) {
        Some((id.0 - phit::COMP.0) as usize)
    } else {
        None
    }
}

fn companion_at(id: HitId, snap: &Snapshot) -> Option<&'static product::Companion> {
    let i = companion_index(id)?;
    let c = product::COMPANIONS.get(i)?;
    if c.spell_id == 0 || !snap.companion_known.contains(&c.spell_id) {
        return None;
    }
    Some(c)
}

/// Shift-click a pet/mount icon → first empty main-bar slot; plain click summons/mounts.
pub fn companion_click(id: HitId, shift: bool, snap: &Snapshot) -> Action {
    let Some(c) = companion_at(id, snap) else {
        return Action::None;
    };
    if shift {
        Action::PlaceSpellOnBar {
            spell_id: c.spell_id,
            wire_slot: None,
        }
    } else {
        Action::FeatCmd(id.0)
    }
}

/// Right-click a pet/mount icon → hold its spell for action-bar drop.
pub fn companion_pickup(state: &mut UiState, id: HitId, snap: &Snapshot) -> Action {
    let Some(c) = companion_at(id, snap) else {
        return Action::None;
    };
    set_drag(
        state,
        DragPayload::Spell(c.spell_id),
        Some(c.icon.to_string()),
    );
    Action::None
}

/// Right-click a bag slot → use / auto-store (equip, sell, bank deposit, …), like classic.
/// With an item already on the cursor, place / swap instead.
pub fn bag_right_click(state: &mut UiState, index: u32, snap: &Snapshot) -> Action {
    if state.drag.is_some() {
        return bag_left_click(state, index, snap);
    }
    if bag_slot_empty(state, snap, index) {
        return Action::None;
    }
    Action::BagSlot(index)
}

/// Right-click a bank slot → withdraw to backpack. Cursor hold places / swaps instead.
pub fn bank_right_click(state: &mut UiState, index: u32, snap: &Snapshot) -> Action {
    if state.drag.is_some() {
        return bank_left_click(state, index, snap);
    }
    if bank_slot_empty(snap, index) {
        return Action::None;
    }
    Action::BankSlot(index)
}

/// Right-click an occupied bag / bank-bag face → unequip into the backpack (first free).
pub fn bag_face_right_click(
    state: &mut UiState,
    index: usize,
    snap: &Snapshot,
    bank: bool,
) -> Action {
    if state.drag.is_some() {
        return bag_face_click(state, index, snap, bank);
    }
    let Some(face) = bag_face_at(snap, index, bank) else {
        return Action::None;
    };
    if face.empty || !face.purchased {
        return Action::None;
    }
    Action::BagFaceUnequip {
        face_wire: face.wire_slot,
    }
}

/// Right-click an occupied action slot → hold it for move/swap/clear.
pub fn action_pickup(state: &mut UiState, ui_i: u32, snap: &Snapshot) -> Action {
    let Some(a) = snap.actions.get(ui_i as usize) else {
        return Action::None;
    };
    if a.icon.is_none() {
        return Action::None;
    }
    set_drag(
        state,
        DragPayload::Action {
            wire: action_ui_to_wire(ui_i),
        },
        a.icon.clone(),
    );
    Action::None
}

fn set_drag(state: &mut UiState, payload: DragPayload, icon: Option<String>) {
    state.content_drag = None;
    state.drag = Some(payload);
    state.drag_icon = icon;
}

fn clear_drag(state: &mut UiState) {
    state.drag = None;
    state.drag_icon = None;
    state.content_drag = None;
    state.pending_destroy = None;
}

/// Left-release empty world with a held cursor payload (classic world-drop delete confirm).
///
/// Bag / bank items arm [`UiState::pending_destroy`] (modal next paint); other payloads clear.
/// Host must call this on release (after freelook Stop), not press — a press-time modal scrim
/// would eat the release and leave the look cursor hidden.
pub fn world_click_held(state: &mut UiState, snap: &Snapshot) -> Action {
    match state.drag.clone() {
        Some(DragPayload::Bag { page: _, index }) => {
            let Some(slot) = snap.bag.get(index as usize).filter(|s| !s.empty) else {
                clear_drag(state);
                return Action::None;
            };
            arm_destroy(state, slot);
            Action::None
        }
        Some(DragPayload::Bank { index }) => {
            let Some(slot) = snap.bank.get(index as usize).filter(|s| !s.empty) else {
                clear_drag(state);
                return Action::None;
            };
            arm_destroy(state, slot);
            Action::None
        }
        Some(
            DragPayload::Spell(_)
            | DragPayload::Action { .. }
            | DragPayload::Equip(_)
            | DragPayload::BagFace { .. },
        ) => {
            // Nothing leg: non-item payloads clear (`0x492de1`).
            clear_drag(state);
            Action::None
        }
        None => Action::None,
    }
}

fn arm_destroy(state: &mut UiState, slot: &crate::snapshot::BagSlot) {
    state.pending_destroy = Some(PendingDestroy {
        wire_bag: slot.wire_bag,
        wire_slot: slot.wire_slot,
        count: 0,
        name: slot.name.clone(),
        quality: slot.quality,
        icon: slot.icon.clone(),
    });
}

/// Right-click empty world with a held payload: clear without destroying (classic).
pub fn world_right_click_held(state: &mut UiState) -> Action {
    if state.drag.is_some() || state.content_drag.is_some() {
        clear_drag(state);
    }
    Action::None
}

/// Start a left-button content drag if `id` is a spell / companion / bag / action source.
///
/// Returns true when the host should wait for move/release instead of firing a click.
pub fn try_begin_content_drag(
    state: &mut UiState,
    id: HitId,
    x: f32,
    y: f32,
    shift: bool,
    snap: &Snapshot,
) -> bool {
    if state.drag.is_some() || state.content_drag.is_some() || state.panel_drag.is_some() {
        return false;
    }
    // Shift shortcuts skip drag: spell/pet → first empty bar slot; bag → split stack.
    if shift
        && (spellbook_visible_row(id).is_some()
            || companion_index(id).is_some()
            || (id::BAG_BASE.0..id::BAG_BASE.0 + id::BAG_SLOT_COUNT).contains(&id.0))
    {
        return false;
    }
    let (payload, icon) = match content_drag_source(state, id, snap) {
        Some(v) => v,
        None => return false,
    };
    state.content_drag = Some(ContentDrag {
        payload,
        icon,
        start_x: x,
        start_y: y,
        active: false,
        source_hit: id,
        shift,
    });
    true
}

fn spellbook_visible_row(id: HitId) -> Option<usize> {
    if (phit::SPELL_CAST.0..phit::SPELL_CAST.0 + 32).contains(&id.0) {
        Some((id.0 - phit::SPELL_CAST.0) as usize)
    } else {
        None
    }
}

fn content_drag_source(
    state: &UiState,
    id: HitId,
    snap: &Snapshot,
) -> Option<(DragPayload, Option<String>)> {
    if let Some(row) = spellbook_visible_row(id) {
        let idx = spell_abs_index(state, snap, row);
        let sp = snap.spells.get(idx)?;
        if sp.spell_id == 0 {
            return None;
        }
        return Some((DragPayload::Spell(sp.spell_id), sp.icon.clone()));
    }
    if let Some(c) = companion_at(id, snap) {
        return Some((DragPayload::Spell(c.spell_id), Some(c.icon.to_string())));
    }
    if (id::BAG_BASE.0..id::BAG_BASE.0 + id::BAG_SLOT_COUNT).contains(&id.0) {
        // Item-target spells (Disenchant …) take the left-click as a bind, not a drag.
        if snap.wants_item_target {
            return None;
        }
        let index = id.0 - id::BAG_BASE.0;
        let slot = snap.bag.get(index as usize)?;
        if slot.empty || slot.entry == 0 {
            return None;
        }
        return Some((DragPayload::Bag { page: 0, index }, slot.icon.clone()));
    }
    if (id::BANK_BASE.0..id::BANK_BASE.0 + id::BANK_SLOT_COUNT).contains(&id.0) {
        let index = id.0 - id::BANK_BASE.0;
        let slot = snap.bank.get(index as usize)?;
        if slot.empty || slot.entry == 0 {
            return None;
        }
        return Some((DragPayload::Bank { index }, slot.icon.clone()));
    }
    if (id::BAG_FACE_BASE.0..id::BAG_FACE_BASE.0 + id::BAG_FACE_COUNT).contains(&id.0) {
        let i = (id.0 - id::BAG_FACE_BASE.0) as usize;
        let face = snap.bag_faces.get(i)?;
        if face.empty || !face.purchased {
            return None;
        }
        return Some((
            DragPayload::BagFace {
                wire_slot: face.wire_slot,
            },
            face.icon.clone(),
        ));
    }
    if (id::BANK_BAG_FACE_BASE.0..id::BANK_BAG_FACE_BASE.0 + id::BANK_BAG_FACE_COUNT)
        .contains(&id.0)
    {
        let i = (id.0 - id::BANK_BAG_FACE_BASE.0) as usize;
        let face = snap.bank_bag_faces.get(i)?;
        if face.empty || !face.purchased {
            return None;
        }
        return Some((
            DragPayload::BagFace {
                wire_slot: face.wire_slot,
            },
            face.icon.clone(),
        ));
    }
    if (id::ACTION_BASE.0..id::ACTION_BASE.0 + id::ACTION_SLOT_COUNT).contains(&id.0) {
        let ui_i = id.0 - id::ACTION_BASE.0;
        let a = snap.actions.get(ui_i as usize)?;
        if a.icon.is_none() {
            return None;
        }
        return Some((
            DragPayload::Action {
                wire: action_ui_to_wire(ui_i),
            },
            a.icon.clone(),
        ));
    }
    // New-spell toast icon → drag the spell onto the action bar.
    if (id::NEW_SPELL_ICON_BASE.0..id::NEW_SPELL_ICON_BASE.0 + 16).contains(&id.0) {
        let i = (id.0 - id::NEW_SPELL_ICON_BASE.0) as usize;
        let sp = snap.new_spells.get(i)?;
        return Some((DragPayload::Spell(sp.spell_id), sp.icon.clone()));
    }
    None
}

/// Follow the pointer; promote to a held [`UiState::drag`] past the move threshold.
pub fn update_content_drag(state: &mut UiState, x: f32, y: f32) {
    state.pointer = Some((x, y));
    let Some(drag) = state.content_drag.as_mut() else {
        return;
    };
    if drag.active {
        return;
    }
    let dx = x - drag.start_x;
    let dy = y - drag.start_y;
    if dx * dx + dy * dy < CONTENT_DRAG_PX * CONTENT_DRAG_PX {
        return;
    }
    drag.active = true;
    state.drag = Some(drag.payload.clone());
    state.drag_icon = drag.icon.clone();
}

/// Finish a left-button content drag: drop on an action slot, keep cursor hold, or click-activate.
pub fn end_content_drag(
    state: &mut UiState,
    frame: &Frame,
    x: f32,
    y: f32,
    snap: &Snapshot,
) -> Action {
    state.pointer = Some((x, y));
    let Some(pending) = state.content_drag.take() else {
        return Action::None;
    };
    if pending.active {
        if let Some(id) = hit_test(frame, x, y) {
            if (id::ACTION_BASE.0..id::ACTION_BASE.0 + id::ACTION_SLOT_COUNT).contains(&id.0) {
                let ui_i = id.0 - id::ACTION_BASE.0;
                clear_drag(state);
                return drop_on_action(state, pending.payload, ui_i, snap);
            }
            if (id::BAG_FACE_BASE.0..id::BAG_FACE_BASE.0 + id::BAG_FACE_COUNT).contains(&id.0)
                || (id::BANK_BAG_FACE_BASE.0..id::BANK_BAG_FACE_BASE.0 + id::BANK_BAG_FACE_COUNT)
                    .contains(&id.0)
            {
                state.drag = Some(pending.payload);
                state.drag_icon = pending.icon;
                let bank = id.0 >= id::BANK_BAG_FACE_BASE.0;
                let idx = if bank {
                    (id.0 - id::BANK_BAG_FACE_BASE.0) as usize
                } else {
                    (id.0 - id::BAG_FACE_BASE.0) as usize
                };
                return bag_face_click(state, idx, snap, bank);
            }
            if (id::BAG_BASE.0..id::BAG_BASE.0 + id::BAG_SLOT_COUNT).contains(&id.0) {
                state.drag = Some(pending.payload);
                state.drag_icon = pending.icon;
                return bag_left_click(state, id.0 - id::BAG_BASE.0, snap);
            }
            if (id::BANK_BASE.0..id::BANK_BASE.0 + id::BANK_SLOT_COUNT).contains(&id.0) {
                state.drag = Some(pending.payload);
                state.drag_icon = pending.icon;
                return bank_left_click(state, id.0 - id::BANK_BASE.0, snap);
            }
        }
        // Released off the bars: action pickups clear the source (classic drag-off);
        // spell/bag stay on the cursor for a later click-drop.
        match pending.payload {
            DragPayload::Action { wire } => {
                clear_drag(state);
                Action::ActionClear { wire }
            }
            other => {
                state.drag = Some(other);
                state.drag_icon = pending.icon;
                Action::None
            }
        }
    } else {
        // No real drag — treat as a normal click on the source.
        dispatch_source_click(state, pending.source_hit, pending.shift, snap)
    }
}

fn dispatch_source_click(state: &mut UiState, id: HitId, shift: bool, snap: &Snapshot) -> Action {
    if let Some(row) = spellbook_visible_row(id) {
        return spellbook_click(state, row, shift, snap);
    }
    if companion_index(id).is_some() {
        return companion_click(id, shift, snap);
    }
    click_snap(state, id, snap)
}

fn drop_on_action(state: &mut UiState, drag: DragPayload, ui_i: u32, snap: &Snapshot) -> Action {
    let wire = action_ui_to_wire(ui_i);
    match drag {
        DragPayload::Spell(spell_id) => Action::PlaceSpellOnBar {
            spell_id,
            wire_slot: Some(wire),
        },
        DragPayload::Bag { page: _, index } => {
            let entry = snap.bag.get(index as usize).map(|s| s.entry).unwrap_or(0);
            if entry == 0 {
                Action::None
            } else {
                Action::PlaceItemOnBar {
                    entry,
                    wire_slot: wire,
                }
            }
        }
        DragPayload::Action { wire: from } => {
            if from == wire {
                Action::None
            } else {
                Action::ActionSwap {
                    from_wire: from,
                    to_wire: wire,
                }
            }
        }
        DragPayload::Equip(_) | DragPayload::BagFace { .. } | DragPayload::Bank { .. } => {
            // Equip / bag faces / bank stay a bag/character concern; ignore on the bar.
            let _ = state;
            Action::None
        }
    }
}

/// ITEM_CLASS_CONTAINER (1) or ITEM_CLASS_QUIVER (11) — both go on bag faces.
fn is_bag_item(slot: &crate::snapshot::BagSlot) -> bool {
    slot.class == 1 || slot.class == 11
}

fn bag_face_at<'a>(
    snap: &'a Snapshot,
    index: usize,
    bank: bool,
) -> Option<&'a crate::snapshot::BagFaceSnap> {
    if bank {
        snap.bank_bag_faces.get(index)
    } else {
        snap.bag_faces.get(index)
    }
}

fn bag_face_click(state: &mut UiState, index: usize, snap: &Snapshot, bank: bool) -> Action {
    let Some(face) = bag_face_at(snap, index, bank) else {
        return Action::None;
    };
    if !face.purchased {
        return if face.buy_cost > 0 {
            Action::BuyBankSlot
        } else {
            Action::None
        };
    }
    if let Some(drag) = state.drag.take() {
        state.drag_icon = None;
        return match drag {
            DragPayload::Bag { page, index: from } => {
                let ok = snap.bag.get(from as usize).is_some_and(is_bag_item);
                if ok {
                    Action::BagFacePlace {
                        face_wire: face.wire_slot,
                        from_page: page,
                        from_index: from,
                    }
                } else {
                    Action::None
                }
            }
            DragPayload::BagFace { wire_slot } => {
                if wire_slot == face.wire_slot {
                    Action::None
                } else {
                    Action::BagFaceSwap {
                        from_wire: wire_slot,
                        to_wire: face.wire_slot,
                    }
                }
            }
            DragPayload::Spell(_)
            | DragPayload::Action { .. }
            | DragPayload::Equip(_)
            | DragPayload::Bank { .. } => Action::None,
        };
    }
    if face.empty {
        Action::None
    } else {
        // Left-click selects: lift the face onto the cursor (classic).
        set_drag(
            state,
            DragPayload::BagFace {
                wire_slot: face.wire_slot,
            },
            face.icon.clone(),
        );
        Action::None
    }
}

pub fn bag_shift_click(_state: &UiState, index: u32) -> Action {
    Action::BagSplit { page: 0, index }
}

/// Rows painted in the keybind panel (must match [`crate::panels`] paint).
pub const KEYBIND_VISIBLE: usize = 12;

/// Clamped page offset for the keybind list — paint, arm, and clear must agree.
pub fn keybind_list_offset(state: &UiState, snap: &Snapshot) -> usize {
    state
        .list_offset
        .min(page_max_offset(snap.keybinds.len(), KEYBIND_VISIBLE))
}

/// Clamped page offset for the item-search list.
pub fn items_list_offset(state: &UiState) -> usize {
    state.list_offset.min(page_max_offset(
        state.item_hits.len(),
        crate::features::ITEMS_VISIBLE,
    ))
}

/// Clamped page offset for the teleport-search list.
pub fn tele_list_offset(state: &UiState) -> usize {
    const VIS: usize = 14;
    state
        .list_offset
        .min(page_max_offset(state.tele_hits.len(), VIS))
}

/// Absolute row for a visible keybind hit (`KEYBIND_ROW_BASE + vis`).
pub fn keybind_abs_row(state: &UiState, snap: &Snapshot, visible_row: usize) -> usize {
    keybind_list_offset(state, snap) + visible_row
}

pub fn keybind_listen_key(state: &mut UiState, key: &str, snap: &Snapshot) -> Action {
    let Some(row) = state.keybind_listen.take() else {
        return Action::None;
    };
    // Escape cancels arming (stock BindingUI binds ESCAPE; here Esc dismisses listen).
    if key.eq_ignore_ascii_case("ESCAPE") {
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

/// Right-click a visible keybind row (adds the clamped list offset).
pub fn right_click_keybind_hit(state: &UiState, visible_row: usize, snap: &Snapshot) -> Action {
    right_click_keybind_row(state, keybind_abs_row(state, snap, visible_row), snap)
}

fn bag_left_click(state: &mut UiState, index: u32, snap: &Snapshot) -> Action {
    if let Some(drag) = state.drag.take() {
        state.drag_icon = None;
        return match drag {
            DragPayload::Bag { page, index: from } => Action::BagSwap {
                from_page: page,
                from_index: from,
                to_page: 0,
                to_index: index,
            },
            DragPayload::Bank { index: bank_index } => Action::BagBankSwap {
                bag_page: 0,
                bag_index: index,
                bank_index,
            },
            DragPayload::BagFace { wire_slot } => Action::BagFaceToSlot {
                face_wire: wire_slot,
                to_page: 0,
                to_index: index,
            },
            // Spells / action buttons don't land in bags — drop the cursor.
            DragPayload::Spell(_) | DragPayload::Action { .. } => Action::None,
            DragPayload::Equip(slot) => Action::Unequip(slot),
        };
    }
    if bag_slot_empty(state, snap, index) {
        return Action::None;
    }
    // Disenchant / enchant scroll / poison: left-click binds like PickupContainerItem.
    if snap.wants_item_target {
        return Action::BagSlot(index);
    }
    // Left-click selects: lift onto the cursor (classic).
    let icon = snap.bag.get(index as usize).and_then(|s| s.icon.clone());
    set_drag(state, DragPayload::Bag { page: 0, index }, icon);
    Action::None
}

fn bank_left_click(state: &mut UiState, index: u32, snap: &Snapshot) -> Action {
    if let Some(drag) = state.drag.take() {
        state.drag_icon = None;
        return match drag {
            DragPayload::Bag {
                page,
                index: bag_index,
            } => Action::BagBankSwap {
                bag_page: page,
                bag_index,
                bank_index: index,
            },
            DragPayload::Bank { index: from } => {
                if from == index {
                    Action::None
                } else {
                    Action::BankSwap {
                        from_index: from,
                        to_index: index,
                    }
                }
            }
            // Faces / spells / actions don't land in the bank grid.
            DragPayload::BagFace { .. }
            | DragPayload::Spell(_)
            | DragPayload::Action { .. }
            | DragPayload::Equip(_) => Action::None,
        };
    }
    if bank_slot_empty(snap, index) {
        return Action::None;
    }
    let icon = snap.bank.get(index as usize).and_then(|s| s.icon.clone());
    set_drag(state, DragPayload::Bank { index }, icon);
    Action::None
}

fn bag_slot_empty(_state: &UiState, snap: &Snapshot, index: u32) -> bool {
    snap.bag
        .get(index as usize)
        .map(|s| s.empty)
        .unwrap_or(true)
}

fn bank_slot_empty(snap: &Snapshot, index: u32) -> bool {
    snap.bank
        .get(index as usize)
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
    party.get(i).map(unit_select_action).unwrap_or(Action::None)
}

/// Left-click a search row → `.additem` ×1.
pub fn click_item_result(state: &mut UiState, row: usize, _shift: bool) -> Action {
    item_add_at(state, items_list_offset(state) + row)
}

/// Right-click a search row → favourite toggle.
pub fn right_click_item_result(state: &mut UiState, row: usize) -> Action {
    let i = items_list_offset(state) + row;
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

fn unit_looks_player(u: &crate::snapshot::UnitSnap) -> bool {
    u.class_id != 0 || u.race_id != 0
}

fn unit_menu_click(state: &mut UiState, id: HitId) -> Option<Action> {
    match id {
        id::UNIT_MENU_INSPECT => {
            state.unit_menu = None;
            let on = !state.inspect_open;
            state.close_all_panels();
            state.inspect_open = on;
            Some(Action::OpenInspect)
        }
        id::UNIT_MENU_INVITE => {
            state.unit_menu = None;
            Some(Action::UnitInvite)
        }
        id::UNIT_MENU_FOLLOW => {
            state.unit_menu = None;
            Some(Action::UnitFollow)
        }
        id::UNIT_MENU_RESET => {
            state.unit_menu = None;
            Some(Action::DungeonResetAll)
        }
        // Bots shortcuts live in the player right-click menu; route through FeatCmd
        // so the host sends the matching `.bots fill / dismiss` command.
        id::UNIT_MENU_BOTS_FILL2 => {
            state.unit_menu = None;
            Some(Action::FeatCmd(crate::product::hit::BOTS.0))
        }
        id::UNIT_MENU_BOTS_FILL3 => {
            state.unit_menu = None;
            Some(Action::FeatCmd(crate::product::hit::BOTS.0 + 1))
        }
        id::UNIT_MENU_BOTS_DISMISS => {
            state.unit_menu = None;
            Some(Action::FeatCmd(crate::product::hit::BOTS.0 + 2))
        }
        id::UNIT_MENU_CANCEL => {
            state.unit_menu = None;
            Some(Action::None)
        }
        _ => None,
    }
}

/// Jump the open map to the player's continent / zone (stock `SetMapToCurrentZone`).
fn focus_map_on_player(state: &mut UiState, snap: &Snapshot) {
    state.map_menu = None;
    match snap.map_player_continent {
        Some(ci) => {
            state.map_world = false;
            state.map_continent = ci;
            state.map_zone = snap.map_player_zone;
            if let Some(i) = snap.map_player_zone {
                state.list_offset = i.saturating_sub(4);
            }
        }
        None => {
            // Instance / unknown map: Azeroth overview (resolver's world-view miss).
            state.map_world = true;
            state.map_zone = None;
        }
    }
}

/// Left-click the world-map canvas: enter continent / zone under the UV; at leaf, open the ops menu.
fn map_canvas_left(state: &mut UiState, snap: &Snapshot) -> Action {
    let uv = state.map_click_uv;
    if state.map_world {
        if let Some((u, v)) = uv {
            if let Some(i) = crate::panels::continent_index_at_world_uv(snap, u, v) {
                state.map_world = false;
                state.map_continent = i;
                state.map_zone = None;
                state.map_menu = None;
                return Action::None;
            }
        }
        state.map_menu = None;
        return Action::None;
    }
    if state.map_zone.is_none() {
        if let Some((u, v)) = uv {
            if let Some(i) = crate::panels::zone_index_at_uv(snap, u, v) {
                state.map_zone = Some(i);
                state.map_menu = None;
                state.list_offset = i.saturating_sub(4);
                return Action::MapZone(i);
            }
        }
        // Continent overview with no enterable hit: stay put (menu is leaf-only).
        state.map_menu = None;
        return Action::None;
    }
    // Leaf ops menu only needs a click UV (「传送到此处」).
    if uv.is_some() {
        open_map_menu(state, uv);
    } else {
        state.map_menu = None;
    }
    Action::None
}

/// Seat the map ops menu at the click UV (not the full canvas rect).
fn open_map_menu(state: &mut UiState, uv: Option<(f32, f32)>) {
    let Some((u, v)) = uv else {
        state.map_menu = None;
        return;
    };
    let anchor = match state.map_canvas_rect {
        Some(canvas) => {
            let cx = canvas.x + u.clamp(0.0, 1.0) * canvas.w;
            let cy = canvas.y + v.clamp(0.0, 1.0) * canvas.h;
            Rect::new(cx, cy, 1.0, 1.0)
        }
        None => state
            .hover_rect
            .unwrap_or_else(|| Rect::new(0.0, 0.0, 140.0, 40.0)),
    };
    state.map_menu = Some(MapMenu {
        anchor,
        uv: Some((u, v)),
    });
}

/// Right-click a merchant list row → buy (`BuyMerchantItem`, classic).
pub fn merchant_right_click(state: &UiState, visible: u32, snap: &Snapshot) -> Action {
    Action::Merchant(visible + npc_item_list_offset(state, snap.merchant.len()) as u32)
}

/// Right-click a unit frame (or dismiss / strip cmds). `Some` → consume the world click.
pub fn right_click_hit(
    state: &mut UiState,
    id: HitId,
    snap: &Snapshot,
    anchor: Option<Rect>,
) -> Option<Action> {
    if state.unit_menu.is_some() {
        state.unit_menu = None;
        // Fall through: another right-click on a unit frame may reopen.
    }
    if state.map_menu.is_some() {
        state.map_menu = None;
    }
    if id == phit::MAP_MINIMAP {
        state.minimap_tele = None;
        // Not consumed: the right-click still reaches the world to turn the camera.
        return None;
    }
    let anchor = anchor.unwrap_or(Rect::new(0.0, 0.0, 140.0, 40.0));
    match id {
        // Plate / title / ×: consume so the click does not reach a covered panel or the world.
        id::PANEL_BODY | id::PANEL_DRAG | id::PANEL_CLOSE => Some(Action::None),
        HitId(v) if (id::MERCHANT_BASE.0..id::MERCHANT_BASE.0 + 64).contains(&v) => {
            Some(merchant_right_click(state, v - id::MERCHANT_BASE.0, snap))
        }
        id if id == phit::MAP_CANVAS
            || (phit::MAP_ZONE_BASE.0..phit::MAP_ZONE_BASE.0 + 32).contains(&id.0) =>
        {
            // Right-click: zone → continent → Azeroth world sheet.
            if state.map_zone.is_some() {
                state.map_zone = None;
                state.map_menu = None;
                return Some(Action::MapZoomOut);
            }
            if !state.map_world {
                state.map_world = true;
                state.map_menu = None;
                return Some(Action::MapZoomOut);
            }
            Some(Action::None)
        }
        id::UNIT_PLAYER if snap.player.exists => {
            let title = if snap.player.name.is_empty() {
                "玩家".into()
            } else {
                snap.player.name.clone()
            };
            state.unit_menu = Some(UnitMenu {
                kind: UnitMenuKind::Player,
                title,
                guid: snap.player.guid,
                anchor,
            });
            Some(Action::None)
        }
        id::UNIT_TARGET if snap.target.exists && unit_looks_player(&snap.target) => {
            let title = if snap.target.name.is_empty() {
                "目标".into()
            } else {
                snap.target.name.clone()
            };
            state.unit_menu = Some(UnitMenu {
                kind: UnitMenuKind::Target,
                title,
                guid: snap.target.guid,
                anchor,
            });
            Some(Action::None)
        }
        _ => {
            let action = right_click_cmd(id);
            if action == Action::None {
                None
            } else {
                Some(action)
            }
        }
    }
}

/// Left-click a teleport search row (`shift` → `.go xyz`).
pub fn click_tele_result(state: &mut UiState, row: usize, shift: bool) -> Action {
    tele_travel_at(state, tele_list_offset(state) + row, shift)
}

/// Right-click a teleport search row → favourite toggle.
pub fn right_click_tele_result(state: &mut UiState, row: usize) -> Action {
    let i = tele_list_offset(state) + row;
    let Some(&idx) = state.tele_hits.get(i) else {
        return Action::None;
    };
    let Some(t) = crate::product::tele_catalog::get(idx) else {
        return Action::None;
    };
    let name = t.name.clone();
    if let Some(pos) = state
        .tele_fav
        .iter()
        .position(|n| n.eq_ignore_ascii_case(&name))
    {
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
    crate::product::ACH_CATS.get(i).map(|c| c.id)
}

/// Achievement id for a visible list / overview cell (must match paint paging).
pub(crate) fn ach_row_id_at(state: &UiState, snap: &Snapshot, vis: usize) -> Option<u32> {
    if state.ach_cat == 0 {
        return crate::features::ach_overview_in_progress(snap)
            .get(vis)
            .map(|(a, _, _)| a.id);
    }
    let rows: Vec<_> = crate::product::ACH_ROWS
        .iter()
        .filter(|a| ach_matches_cat_input(a.category, state.ach_cat))
        .collect();
    let off = state.list_offset.min(page_max_offset(
        rows.len(),
        crate::features::ACH_LIST_VISIBLE,
    ));
    rows.get(off + vis).map(|a| a.id)
}

fn ach_matches_cat_input(row_cat: u32, sel: u32) -> bool {
    if row_cat == sel {
        return true;
    }
    match sel {
        3 => row_cat == 31 || row_cat == 32,
        4 => row_cat == 41 || row_cat == 42,
        _ => false,
    }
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
        Action::Teleport {
            name: t.name.clone(),
        }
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

/// Which soloroth-ui text field currently owns the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextField {
    Chat,
    ItemSearch,
    TeleSearch,
    TeleCoords,
    GlueName,
}

/// Focused field, if any.
pub fn focused_field(state: &UiState) -> Option<TextField> {
    if state.chat_open && state.chat_focus {
        Some(TextField::Chat)
    } else if state.items_open && state.item_search_focus {
        Some(TextField::ItemSearch)
    } else if state.teleport_open && state.tele_coords_focus {
        Some(TextField::TeleCoords)
    } else if state.teleport_open && state.tele_search_focus {
        Some(TextField::TeleSearch)
    } else if state.glue_create && state.glue_name_focus {
        Some(TextField::GlueName)
    } else {
        None
    }
}

fn field_max_chars(field: TextField) -> usize {
    match field {
        TextField::Chat => 200,
        TextField::ItemSearch | TextField::TeleSearch => 48,
        TextField::TeleCoords => 64,
        TextField::GlueName => 12,
    }
}

fn field_buf(state: &mut UiState, field: TextField) -> &mut String {
    match field {
        TextField::Chat => &mut state.chat_text,
        TextField::ItemSearch => &mut state.item_query,
        TextField::TeleSearch => &mut state.tele_query,
        TextField::TeleCoords => &mut state.tele_coords,
        TextField::GlueName => &mut state.glue_name,
    }
}

fn field_buf_ref(state: &UiState, field: TextField) -> &str {
    match field {
        TextField::Chat => state.chat_text.as_str(),
        TextField::ItemSearch => state.item_query.as_str(),
        TextField::TeleSearch => state.tele_query.as_str(),
        TextField::TeleCoords => state.tele_coords.as_str(),
        TextField::GlueName => state.glue_name.as_str(),
    }
}

fn after_field_edit(state: &mut UiState, field: TextField) {
    state.ime_preedit.clear();
    state.text_all_selected = false;
    match field {
        TextField::ItemSearch => {
            state.list_offset = 0;
            invalidate_item_hits(state);
        }
        TextField::TeleSearch => {
            state.list_offset = 0;
            invalidate_tele_hits(state);
        }
        _ => {}
    }
}

/// Append printable characters into `dst`, stopping at `max_chars`.
fn append_chars(dst: &mut String, src: &str, max_chars: usize) {
    for ch in src.chars().filter(|c| !c.is_control()) {
        if dst.chars().count() >= max_chars {
            break;
        }
        dst.push(ch);
    }
}

/// Label text for a focused field: committed + IME preedit + caret (or placeholder).
pub fn field_display(
    text: &str,
    preedit: &str,
    focused: bool,
    all_selected: bool,
    placeholder: &str,
) -> String {
    if text.is_empty() && preedit.is_empty() && !focused {
        return placeholder.to_string();
    }
    if !focused {
        return text.to_string();
    }
    if all_selected && preedit.is_empty() && !text.is_empty() {
        return format!("[{text}]");
    }
    format!("{text}{preedit}|")
}

/// Record where the OS IME candidate window should sit (field bottom-left).
pub fn note_ime_anchor(state: &mut UiState, rect: crate::quad::Rect) {
    if state.text_focused() {
        state.ime_anchor = Some((rect.x + 8.0, rect.y + rect.h));
    }
}

/// Full contents of the focused field (for copy / cut).
pub fn field_clipboard_text(state: &UiState) -> Option<String> {
    focused_field(state).map(|f| field_buf_ref(state, f).to_string())
}

/// Cmd/Ctrl+A on the focused field.
pub fn field_select_all(state: &mut UiState) -> bool {
    let Some(field) = focused_field(state) else {
        return false;
    };
    if field_buf_ref(state, field).is_empty() {
        return true;
    }
    state.text_all_selected = true;
    state.ime_preedit.clear();
    true
}

/// Cmd/Ctrl+X: copy then clear the focused field.
pub fn field_cut(state: &mut UiState) -> Option<String> {
    let field = focused_field(state)?;
    let text = field_buf_ref(state, field).to_string();
    field_buf(state, field).clear();
    after_field_edit(state, field);
    Some(text)
}

/// Cmd/Ctrl+V into the focused field. Replaces when select-all is armed.
pub fn field_paste(state: &mut UiState, clip: &str) -> bool {
    let Some(field) = focused_field(state) else {
        return false;
    };
    let max = field_max_chars(field);
    let replace = state.text_all_selected;
    let buf = field_buf(state, field);
    if replace {
        buf.clear();
    }
    append_chars(buf, clip, max);
    after_field_edit(state, field);
    true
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
            if state.text_all_selected {
                state.tele_query.clear();
            } else {
                state.tele_query.pop();
            }
        }
        "\n" | "\r" => {}
        c if c.chars().all(|x| !x.is_control()) => {
            if state.text_all_selected {
                state.tele_query.clear();
            }
            append_chars(
                &mut state.tele_query,
                c,
                field_max_chars(TextField::TeleSearch),
            );
        }
        _ => return true,
    }
    after_field_edit(state, TextField::TeleSearch);
    true
}

fn tele_coords_input(state: &mut UiState, ch: &str) -> bool {
    match ch {
        "\u{8}" => {
            if state.text_all_selected {
                state.tele_coords.clear();
            } else {
                state.tele_coords.pop();
            }
        }
        "\n" | "\r" => {}
        c if c.chars().all(|x| !x.is_control()) => {
            if state.text_all_selected {
                state.tele_coords.clear();
            }
            append_chars(
                &mut state.tele_coords,
                c,
                field_max_chars(TextField::TeleCoords),
            );
        }
        _ => {}
    }
    after_field_edit(state, TextField::TeleCoords);
    true
}

/// Type into the glue create name field.
pub fn glue_name_input(state: &mut UiState, ch: &str) -> bool {
    if !state.glue_create || !state.glue_name_focus {
        return false;
    }
    match ch {
        "\u{8}" => {
            if state.text_all_selected {
                state.glue_name.clear();
            } else {
                state.glue_name.pop();
            }
        }
        "\n" | "\r" => {}
        c if c.chars().all(|x| !x.is_control()) => {
            if state.text_all_selected {
                state.glue_name.clear();
            }
            append_chars(
                &mut state.glue_name,
                c,
                field_max_chars(TextField::GlueName),
            );
        }
        _ => {}
    }
    after_field_edit(state, TextField::GlueName);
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

fn toggle_item_filter_menu(state: &mut UiState, menu: ItemFilterMenu) {
    if menu == ItemFilterMenu::Subclass && state.item_filter.class.is_none() {
        state.item_filter_menu = None;
        return;
    }
    state.item_filter_menu = if state.item_filter_menu == Some(menu) {
        None
    } else {
        Some(menu)
    };
}

fn select_item_filter_option(state: &mut UiState, index: usize) -> Action {
    let Some(menu) = state.item_filter_menu else {
        return Action::None;
    };
    let options = match menu {
        ItemFilterMenu::Quality => product::items_catalog::QUALITY_OPTIONS.to_vec(),
        ItemFilterMenu::Class => product::items_catalog::CLASS_OPTIONS.to_vec(),
        ItemFilterMenu::Subclass => {
            product::items_catalog::subclass_options(state.item_filter.class)
        }
        ItemFilterMenu::Slot => product::items_catalog::SLOT_OPTIONS.to_vec(),
    };
    let Some(option) = options.get(index).copied() else {
        return Action::None;
    };
    match menu {
        ItemFilterMenu::Quality => state.item_filter.quality = option.id,
        ItemFilterMenu::Class => {
            if state.item_filter.class != option.id {
                state.item_filter.class = option.id;
                state.item_filter.subclass = None;
                state.item_filter.slot = None;
            }
        }
        ItemFilterMenu::Subclass => state.item_filter.subclass = option.id,
        ItemFilterMenu::Slot => state.item_filter.slot = option.id,
    }
    state.item_filter_menu = None;
    state.list_offset = 0;
    invalidate_item_hits(state);
    Action::None
}

fn item_add_at(state: &mut UiState, index: usize) -> Action {
    let Some(&entry) = state.item_hits.get(index) else {
        return Action::None;
    };
    remember_recent(state, entry);
    Action::AddItem { entry, count: 1 }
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
    let filter = state.item_filter;
    let mut hits: Vec<u32> = if q.is_empty() && !filter.is_active() {
        crate::product::items_catalog::base_list(&state.item_fav, &state.item_recent)
            .into_iter()
            .map(|i| i.entry)
            .collect()
    } else {
        crate::product::items_catalog::search(q, usable, filter, 400)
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
    state.item_filter.hash(&mut h);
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
            if state.text_all_selected {
                state.item_query.clear();
            } else {
                state.item_query.pop();
            }
        }
        "\n" | "\r" => {
            // Enter: if exactly one hit, add it.
            if state.item_hits.len() == 1 {
                // Caller still needs AddItem — signal via refreshing then leaving hits.
            }
        }
        c if c.chars().all(|x| !x.is_control()) => {
            if state.text_all_selected {
                state.item_query.clear();
            }
            append_chars(
                &mut state.item_query,
                c,
                field_max_chars(TextField::ItemSearch),
            );
        }
        _ => return true,
    }
    after_field_edit(state, TextField::ItemSearch);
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
        return item_add_at(state, 0);
    }
    if !state.item_filter.is_active() {
    if let Some(it) = crate::product::items_catalog::resolve_one(&state.item_query) {
        remember_recent(state, it.entry);
        return Action::AddItem {
            entry: it.entry,
            count: 1,
        };
    }
    }
    Action::None
}

/// Cycle `atlas_key` across dungeons that have Atlas art (`dir` = ±1).
fn cycle_atlas_map(state: &mut UiState, dir: i32) {
    let keys: Vec<&str> = product::DUNGEONS
        .iter()
        .filter_map(|d| product::atlas_for_dungeon_zh(d.zh).map(|m| m.key))
        .collect::<Vec<_>>()
        .into_iter()
        .fold(Vec::new(), |mut acc, k| {
            if acc.last().copied() != Some(k) {
                acc.push(k);
            }
            acc
        });
    if keys.is_empty() {
        return;
    }
    let cur = if state.atlas_key.is_empty() {
        0
    } else {
        keys.iter()
            .position(|k| *k == state.atlas_key.as_str())
            .unwrap_or(0)
    };
    let n = keys.len() as i32;
    let next = ((cur as i32 + dir).rem_euclid(n)) as usize;
    state.atlas_key = keys[next].to_string();
    state.atlas_line = None;
}

/// Which shared-`list_offset` panel owns the painted LIST_PREV/NEXT pair.
fn list_pager_key(state: &UiState) -> &'static str {
    if state.dungeon_open {
        "dungeon"
    } else if state.teleport_open {
        "teleport"
    } else if state.companions_open {
        "companions"
    } else if state.items_open {
        "items"
    } else if state.gossip_open {
        "gossip"
    } else if state.spellbook_open {
        "spellbook"
    } else if state.achievements_open {
        "achievements"
    } else if state.loot_open {
        "loot"
    } else if state.merchant_open {
        "merchant"
    } else if state.trainer_open {
        "trainer"
    } else if state.keybind_open {
        "keybind"
    } else if state.reputation_open {
        "reputation"
    } else {
        "spellbook"
    }
}

/// Keyboard shortcuts while in-world.
pub fn key(state: &mut UiState, key: &str) -> Action {
    key_snap(state, key, &Snapshot::default())
}

pub fn key_snap(state: &mut UiState, key: &str, snap: &Snapshot) -> Action {
    match key {
        "Escape" => {
            // Modal first (host also gates Escape); decline clears pending destroy + drag.
            if snap.modal.is_some() {
                return if crate::modal::esc_declines(snap) {
                    Action::ModalDecline
                } else {
                    Action::None
                };
            }
            if state.drag.is_some()
                || state.content_drag.is_some()
                || state.pending_destroy.is_some()
            {
                clear_drag(state);
                return Action::None;
            }
            if state.minimap_tele.is_some() {
                state.minimap_tele = None;
                return Action::None;
            }
            if state.map_menu.is_some() {
                state.map_menu = None;
                return Action::None;
            }
            if state.unit_menu.is_some() {
                state.unit_menu = None;
                return Action::None;
            }
            if state.item_filter_menu.is_some() {
                state.item_filter_menu = None;
                return Action::None;
            }
            if state.chat_open {
                state.chat_open = false;
                state.chat_focus = false;
                state.chat_text.clear();
                return Action::None;
            }
            if state.esc_open {
                state.esc_open = false;
                Action::ToggleEsc
            } else if state.panel_stack.last().is_some() {
                // Same as ×: dismiss only the topmost panel.
                close_one_panel(state)
            } else {
                state.esc_open = true;
                Action::ToggleEsc
            }
        }
        "Return" | "Enter" => {
            if state.chat_open && state.chat_focus {
                let text = state.chat_text.trim().to_string();
                state.chat_text.clear();
                state.chat_open = false;
                state.chat_focus = false;
                if text.is_empty() {
                    Action::None
                } else {
                    Action::ChatSay { text }
                }
            } else if !state.item_search_focus
                && !state.tele_search_focus
                && !state.tele_coords_focus
                && !state.glue_name_focus
            {
                state.chat_open = true;
                state.chat_focus = true;
                Action::None
            } else {
                Action::None
            }
        }
        "b" | "B" => click_snap(state, id::TOGGLE_BAGS, snap),
        "u" | "U" => click_snap(state, id::CMD_BANK, snap),
        "p" | "P" => click_snap(state, id::TOGGLE_SPELLBOOK, snap),
        "c" | "C" => click_snap(state, id::TOGGLE_CHARACTER, snap),
        "k" | "K" => click_snap(state, id::TOGGLE_SKILLS, snap),
        "r" | "R" => click_snap(state, id::TOGGLE_REPUTATION, snap),
        "n" | "N" => click_snap(state, id::TOGGLE_TALENTS, snap),
        "m" | "M" => click_snap(state, id::TOGGLE_MAP, snap),
        "y" | "Y" => click(state, id::CMD_ACHIEVE),
        "j" | "J" => click(state, id::CMD_TELEPORT),
        "i" | "I" => click(state, id::CMD_ITEMS),
        "x" | "X" => click(state, id::CMD_COMPANIONS),
        "o" | "O" => Action::None,
        "h" | "H" => click(state, id::FARM_DROPDOWN),
        "l" | "L" => click(state, id::CMD_DUNGEON),
        "g" | "G" => click(state, id::CMD_GM),
        _ => Action::None,
    }
}

/// Append / backspace into the Enter chat box. Returns submit action when Enter is pressed.
pub fn chat_text_input(state: &mut UiState, ch: &str) -> Action {
    if !state.chat_open {
        return Action::None;
    }
    state.chat_focus = true;
    if ch == "\u{8}" {
        if state.text_all_selected {
            state.chat_text.clear();
        } else {
            state.chat_text.pop();
        }
        after_field_edit(state, TextField::Chat);
        return Action::None;
    }
    if ch == "\n" || ch == "\r" {
        return key(state, "Enter");
    }
    if state.text_all_selected {
        state.chat_text.clear();
    }
    append_chars(&mut state.chat_text, ch, field_max_chars(TextField::Chat));
    after_field_edit(state, TextField::Chat);
    Action::None
}

/// Panel under the pointer (× click), else the top of the stack (Esc).
fn panel_close_target(state: &UiState) -> Option<String> {
    if let Some((x, y)) = state.pointer {
        if let Some(key) = panel_at(state, x, y) {
            return Some(key.to_string());
        }
    }
    state.panel_stack.last().cloned()
}

fn npc_panel_key(key: &str) -> Option<&'static str> {
    match key {
        "loot" => Some("loot"),
        "merchant" => Some("merchant"),
        "trainer" => Some("trainer"),
        "gossip" => Some("gossip"),
        "bank" => Some("bank"),
        "craft" => Some("craft"),
        _ => None,
    }
}

/// Close only the panel that owns the × (or the topmost on Esc).
fn close_one_panel(state: &mut UiState) -> Action {
    let Some(key) = panel_close_target(state) else {
        return Action::None;
    };
    let npc = npc_panel_key(&key);
    state.close_panel(&key);
    match npc {
        Some(k) => Action::CloseNpc(k),
        None => Action::ClosePanel,
    }
}

fn reset_glue_look(state: &mut UiState) {
    state.glue_skin = 0;
    state.glue_face = 0;
    state.glue_hair = 0;
    state.glue_hair_color = 0;
    state.glue_facial = 0;
}

/// First create-race index for Alliance / Horde; also resets class to 0.
fn pick_glue_race_for_faction(state: &mut UiState, snap: &Snapshot, alliance: bool) {
    let found = snap.create_races.iter().enumerate().find(|(_, race)| {
        let is_alliance = !race.faction.eq_ignore_ascii_case("Horde");
        is_alliance == alliance
    });
    if let Some((i, _)) = found {
        state.glue_race_i = i;
        state.glue_class_i = 0;
    }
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

#[cfg(test)]
mod map_click_tests {
    use super::*;
    use crate::snapshot::MapZoneSnap;

    fn sample_snap() -> Snapshot {
        let mut snap = Snapshot::default();
        // Continent rect: left/right = wy, top/bottom = wx (yards).
        snap.map_continent_rect = (100.0, 0.0, 100.0, 0.0);
        snap.map_zones = vec![
            MapZoneSnap {
                name: "West".into(),
                map_id: 0,
                x: 25.0,
                y: 50.0,
                loc_rect: (100.0, 50.0, 100.0, 0.0),
                map_file: "West".into(),
                places: Vec::new(),
                landmarks: Vec::new(),
                overlays: Vec::new(),
            },
            MapZoneSnap {
                name: "EastSmall".into(),
                map_id: 0,
                x: 75.0,
                y: 50.0,
                loc_rect: (50.0, 0.0, 75.0, 25.0),
                map_file: "EastSmall".into(),
                places: Vec::new(),
                landmarks: Vec::new(),
                overlays: Vec::new(),
            },
        ];
        snap
    }

    #[test]
    fn left_click_enters_zone_under_uv() {
        let snap = sample_snap();
        let mut state = UiState::default();
        state.map_open = true;
        state.map_canvas_rect = Some(Rect::new(0.0, 0.0, 100.0, 100.0));
        // u=0.75 → wy=25 (east half); v=0.5 → wx=50 → hits EastSmall.
        state.map_click_uv = Some((0.75, 0.5));
        let action = click_snap(&mut state, phit::MAP_CANVAS, &snap);
        assert_eq!(action, Action::MapZone(1));
        assert_eq!(state.map_zone, Some(1));
        assert!(state.map_menu.is_none());
    }

    #[test]
    fn left_click_leaf_opens_menu() {
        let snap = sample_snap();
        let mut state = UiState::default();
        state.map_open = true;
        state.map_zone = Some(1);
        state.map_canvas_rect = Some(Rect::new(10.0, 20.0, 200.0, 100.0));
        state.map_click_uv = Some((0.25, 0.5));
        let action = click_snap(&mut state, phit::MAP_CANVAS, &snap);
        assert_eq!(action, Action::None);
        let menu = state.map_menu.expect("ops menu");
        assert_eq!(menu.uv, Some((0.25, 0.5)));
        assert!((menu.anchor.x - 60.0).abs() < 0.1);
        assert!((menu.anchor.y - 70.0).abs() < 0.1);
    }

    #[test]
    fn right_click_zooms_zone_to_continent() {
        let snap = sample_snap();
        let mut state = UiState::default();
        state.map_zone = Some(0);
        let action = right_click_hit(&mut state, phit::MAP_CANVAS, &snap, None);
        assert_eq!(action, Some(Action::MapZoomOut));
        assert!(state.map_zone.is_none());
        assert!(!state.map_world);
    }

    #[test]
    fn right_click_zooms_continent_to_azeroth() {
        let snap = sample_snap();
        let mut state = UiState::default();
        state.map_zone = None;
        state.map_world = false;
        let action = right_click_hit(&mut state, phit::MAP_CANVAS, &snap, None);
        assert_eq!(action, Some(Action::MapZoomOut));
        assert!(state.map_world);
    }

    #[test]
    fn reopen_map_focuses_player_zone() {
        let mut snap = sample_snap();
        snap.map_player_continent = Some(1);
        snap.map_player_zone = Some(1);
        let mut state = UiState::default();
        // Closed after browsing another continent / world sheet.
        state.map_world = true;
        state.map_continent = 0;
        state.map_zone = None;
        assert_eq!(
            click_snap(&mut state, id::TOGGLE_MAP, &snap),
            Action::ToggleMap
        );
        assert!(state.map_open);
        assert!(!state.map_world);
        assert_eq!(state.map_continent, 1);
        assert_eq!(state.map_zone, Some(1));
        // Close, then reopen still lands on the player zone.
        assert_eq!(
            click_snap(&mut state, id::TOGGLE_MAP, &snap),
            Action::ToggleMap
        );
        assert!(!state.map_open);
        state.map_continent = 0;
        state.map_zone = None;
        state.map_world = true;
        assert_eq!(
            click_snap(&mut state, id::TOGGLE_MAP, &snap),
            Action::ToggleMap
        );
        assert_eq!(state.map_continent, 1);
        assert_eq!(state.map_zone, Some(1));
    }
}

#[cfg(test)]
mod minimap_tele_tests {
    use super::*;
    use crate::state::MinimapTele;

    fn state_with_marker() -> UiState {
        let mut state = UiState::default();
        state.minimap_tele = Some(MinimapTele {
            world: (1234.5, -567.25),
            anchor: (80.0, 90.0),
        });
        state
    }

    #[test]
    fn confirm_emits_world_milli_coords_and_clears_marker() {
        let mut state = state_with_marker();
        assert_eq!(
            click_snap(&mut state, phit::MAP_MINIMAP, &Snapshot::default()),
            Action::None
        );
        assert!(state.minimap_tele.is_some());
        assert_eq!(
            click_snap(&mut state, phit::MAP_MINIMAP_TELE, &Snapshot::default()),
            Action::TeleportMinimap {
                x_milli: 1_234_500,
                y_milli: -567_250,
            }
        );
        assert!(state.minimap_tele.is_none());
    }

    #[test]
    fn other_left_click_clears_marker() {
        let mut state = state_with_marker();
        assert_eq!(
            click_snap(&mut state, HitId(0), &Snapshot::default()),
            Action::None
        );
        assert!(state.minimap_tele.is_none());
    }

    #[test]
    fn escape_clears_marker_without_opening_menu() {
        let mut state = state_with_marker();
        assert_eq!(key(&mut state, "Escape"), Action::None);
        assert!(state.minimap_tele.is_none());
        assert!(!state.esc_open);
    }

    #[test]
    fn minimap_right_click_clears_marker_without_consuming() {
        let mut state = state_with_marker();
        assert_eq!(
            right_click_hit(&mut state, phit::MAP_MINIMAP, &Snapshot::default(), None),
            None
        );
        assert!(state.minimap_tele.is_none());
    }
}

#[cfg(test)]
mod item_filter_tests {
    use super::*;

    #[test]
    fn type_changes_clear_dependent_subclass_and_slot() {
        let mut state = UiState::default();
        state.items_open = true;
        click(&mut state, phit::ITEM_FILTER_CLASS);
        assert_eq!(state.item_filter_menu, Some(ItemFilterMenu::Class));
        click(&mut state, HitId(phit::ITEM_FILTER_OPTION.0 + 3));
        assert_eq!(state.item_filter.class, Some(2));
        assert_eq!(state.item_filter_menu, None);

        assert_eq!(click(&mut state, phit::ITEM_FILTER_SUBCLASS), Action::None);
        let options = product::items_catalog::subclass_options(Some(2));
        let index = options.iter().position(|o| o.id == Some(7)).unwrap();
        click(&mut state, HitId(phit::ITEM_FILTER_OPTION.0 + index as u32));
        assert_eq!(state.item_filter.subclass, Some(7));

        click(&mut state, phit::ITEM_FILTER_SLOT);
        click(&mut state, HitId(phit::ITEM_FILTER_OPTION.0 + 1));
        assert_eq!(state.item_filter.slot, Some(1));

        click(&mut state, phit::ITEM_FILTER_CLASS);
        click(&mut state, HitId(phit::ITEM_FILTER_OPTION.0 + 4));
        assert_eq!(state.item_filter.class, Some(4));
        assert_eq!(state.item_filter.subclass, None);
        assert_eq!(state.item_filter.slot, None);
    }

    #[test]
    fn selecting_quality_refreshes_an_empty_query() {
        let mut state = UiState::default();
        state.items_open = true;
        state.item_usable = false;
        refresh_item_hits(&mut state, None);
        assert!(state.item_hits.is_empty());

        click(&mut state, phit::ITEM_FILTER_QUALITY);
        click(&mut state, HitId(phit::ITEM_FILTER_OPTION.0 + 5));
        refresh_item_hits(&mut state, None);
        assert_eq!(state.item_filter.quality, Some(4));
        assert!(!state.item_hits.is_empty());
        assert!(state.item_hits.iter().all(|&entry| {
            product::items_catalog::get(entry).is_some_and(|item| item.quality == 4)
        }));
    }

    #[test]
    fn escape_closes_only_the_dropdown() {
        let mut state = UiState::default();
        state.items_open = true;
        click(&mut state, phit::ITEM_FILTER_CLASS);
        assert_eq!(state.item_filter_menu, Some(ItemFilterMenu::Class));
        assert_eq!(key(&mut state, "Escape"), Action::None);
        assert_eq!(state.item_filter_menu, None);
        assert!(state.items_open);
    }
}

#[cfg(test)]
mod action_drag_tests {
    use super::*;
    use crate::quad::Frame;
    use crate::snapshot::{ActionSlot, BagSlot, ItemRow};

    fn snap_with_bar() -> Snapshot {
        let mut snap = Snapshot::default();
        snap.actions = (0..60)
            .map(|i| ActionSlot {
                icon: if i == 0 {
                    Some("Spell_Fire".into())
                } else {
                    None
                },
                name: if i == 0 {
                    "Fireball".into()
                } else {
                    String::new()
                },
                usable: true,
                ..Default::default()
            })
            .collect();
        snap.bag = vec![BagSlot {
            icon: Some("INV_Misc_Food".into()),
            name: "面包".into(),
            entry: 4541,
            count: 5,
            empty: false,
            ..Default::default()
        }];
        snap.spells = vec![ItemRow {
            name: "Fireball".into(),
            spell_id: 133,
            icon: Some("Spell_Fire".into()),
            ..Default::default()
        }];
        snap.spell_tabs = vec![crate::snapshot::SpellTabSnap {
            name: "通用".into(),
            offset: 0,
            count: 1,
            ..Default::default()
        }];
        snap
    }

    #[test]
    fn drop_spell_on_action_slot() {
        let snap = snap_with_bar();
        let mut state = UiState::default();
        state.drag = Some(DragPayload::Spell(133));
        let action = click_snap(&mut state, HitId(id::ACTION_BASE.0 + 3), &snap);
        assert_eq!(
            action,
            Action::PlaceSpellOnBar {
                spell_id: 133,
                wire_slot: Some(3),
            }
        );
        assert!(state.drag.is_none());
    }

    #[test]
    fn drop_bag_item_on_action_slot() {
        let snap = snap_with_bar();
        let mut state = UiState::default();
        state.drag = Some(DragPayload::Bag { page: 0, index: 0 });
        let action = click_snap(&mut state, HitId(id::ACTION_BASE.0), &snap);
        assert_eq!(
            action,
            Action::PlaceItemOnBar {
                entry: 4541,
                wire_slot: 0,
            }
        );
    }

    #[test]
    fn shift_spellbook_places_on_first_empty() {
        let snap = snap_with_bar();
        let state = UiState::default();
        let action = spellbook_click(&state, 0, true, &snap);
        assert_eq!(
            action,
            Action::PlaceSpellOnBar {
                spell_id: 133,
                wire_slot: None,
            }
        );
    }

    #[test]
    fn page_max_offset_keeps_partial_last_page() {
        // 15 rows / 12 visible: last page starts at 12 (3 rows), not at 3
        // (which would back-fill nine rows from page 0).
        assert_eq!(page_max_offset(15, 12), 12);
        assert_eq!(page_max_offset(12, 12), 0);
        assert_eq!(page_max_offset(24, 12), 12);
        assert_eq!(page_max_offset(25, 12), 24);
        assert_eq!(page_max_offset(0, 12), 0);
        assert_eq!(page_max_offset(5, 12), 0);
    }

    #[test]
    fn npc_last_page_offset_is_page_aligned() {
        let mut state = UiState::default();
        state.list_offset = NPC_ITEM_LIST_VISIBLE; // › from a full first page
                                                   // 15 merchant rows → last page is indices 12..14, not a slide to 3..14.
        assert_eq!(npc_item_list_offset(&state, 15), 12);
        assert_eq!(
            npc_item_list_offset(&state, 15) + 0,
            12,
            "hover slot 0 on last page is the first leftover row"
        );
        // Stale overshoot from another panel still clamps to the last page start.
        state.list_offset = 99;
        assert_eq!(npc_item_list_offset(&state, 15), 12);
        assert_eq!(npc_item_list_offset(&state, 1), 0);
    }

    #[test]
    fn craft_last_page_hover_matches_paint() {
        use crate::snapshot::CraftRow;
        let mut snap = Snapshot::default();
        snap.craft = (0..15)
            .map(|i| CraftRow {
                name: format!("recipe-{i}"),
                ..Default::default()
            })
            .collect();
        let mut state = UiState::default();
        state.craft_open = true;
        state.craft_offset = CRAFT_VISIBLE;
        assert_eq!(craft_list_offset(&state, &snap), 12);
        assert_eq!(craft_snap_index(&state, &snap, 0), Some(12));
        assert_eq!(craft_snap_index(&state, &snap, 2), Some(14));
        assert_eq!(craft_snap_index(&state, &snap, 3), None);
    }

    #[test]
    fn spellbook_overshot_offset_still_hits_painted_row() {
        // Two tabs: General has 6 spells (fits one page); Frost starts at 6.
        // A › click used to leave list_offset past max_off so hover/cast read
        // Frost while paint still showed General.
        let mut snap = Snapshot::default();
        snap.spells = (0..12u32)
            .map(|i| ItemRow {
                name: format!("spell-{i}"),
                spell_id: 1000 + i,
                ..Default::default()
            })
            .collect();
        snap.spell_tabs = vec![
            crate::snapshot::SpellTabSnap {
                name: "通用".into(),
                offset: 0,
                count: 6,
                ..Default::default()
            },
            crate::snapshot::SpellTabSnap {
                name: "冰霜".into(),
                offset: 6,
                count: 6,
                ..Default::default()
            },
        ];
        let mut state = UiState::default();
        state.spellbook_open = true;
        state.list_offset = 12; // overshot like the old page_step=12 on a 6-row tab
        assert_eq!(spellbook_list_offset(&state, &snap), 0);
        let action = spellbook_click(&state, 2, true, &snap);
        assert_eq!(
            action,
            Action::PlaceSpellOnBar {
                spell_id: 1002,
                wire_slot: None,
            },
            "visible row 2 must stay General spell-2, not Frost"
        );
    }

    #[test]
    fn craft_pager_does_not_move_spellbook_offset() {
        // Profession window shares the screen with the spellbook (opened from a
        // profession spell). Its ‹ › must page craft_offset only.
        let snap = Snapshot::default();
        let mut state = UiState::default();
        state.spellbook_open = true;
        state.craft_open = true;
        state.list_offset = 0;
        state.craft_offset = 0;
        assert_eq!(
            click_snap(&mut state, id::CRAFT_NEXT, &snap),
            Action::ListNext
        );
        assert_eq!(state.craft_offset, 12);
        assert_eq!(state.list_offset, 0, "spellbook list_offset must stay put");
        assert_eq!(
            click_snap(&mut state, id::CRAFT_PREV, &snap),
            Action::ListPrev
        );
        assert_eq!(state.craft_offset, 0);
        assert_eq!(state.list_offset, 0);
    }

    #[test]
    fn wheel_pages_panel_under_cursor() {
        use crate::quad::Rect;
        let mut state = UiState::default();
        state.spellbook_open = true;
        state.craft_open = true;
        state.list_offset = 0;
        state.craft_offset = 0;
        // Seats come from paint; synthesize two overlapping-safe rects for the wheel router.
        state.panel_seats = vec![
            (
                "spellbook".into(),
                Rect::new(100.0, 100.0, 200.0, 300.0),
                10,
            ),
            ("craft".into(), Rect::new(400.0, 100.0, 200.0, 300.0), 11),
        ];
        assert!(paged_panel_takes_wheel(&state, 150.0, 200.0));
        paged_panel_wheel(&mut state, 150.0, 200.0, false);
        assert_eq!(state.list_offset, SPELLBOOK_VISIBLE);
        assert_eq!(state.craft_offset, 0);

        paged_panel_wheel(&mut state, 450.0, 200.0, false);
        assert_eq!(state.craft_offset, 12);
        assert_eq!(
            state.list_offset, SPELLBOOK_VISIBLE,
            "spellbook offset stays"
        );

        paged_panel_wheel(&mut state, 150.0, 200.0, true);
        assert_eq!(state.list_offset, 0);
        assert!(!paged_panel_takes_wheel(&state, 10.0, 10.0));
    }

    #[test]
    fn wheel_over_minimap_zooms_and_blocks_camera() {
        use crate::quad::Rect;
        let mut state = UiState::default();
        state.minimap_rect = Some(Rect::new(1400.0, 20.0, 175.0, 175.0));
        assert!(try_native_wheel(&mut state, None, 1450.0, 50.0, true));
        assert_eq!(state.minimap_zoom_delta, 1);
        assert!(try_native_wheel(&mut state, None, 1450.0, 50.0, false));
        assert_eq!(state.minimap_zoom_delta, 0);
        // Outside the tile: camera keeps the notch.
        assert!(!try_native_wheel(&mut state, None, 10.0, 10.0, true));
        assert_eq!(state.minimap_zoom_delta, 0);
    }

    #[test]
    fn keybind_arm_and_set_use_list_offset() {
        use crate::snapshot::KeybindSnap;
        let mut snap = Snapshot::default();
        snap.keybinds = (0..24)
            .map(|i| KeybindSnap {
                command: format!("CMD{i}"),
                keys: String::new(),
            })
            .collect();
        let mut state = UiState::default();
        state.keybind_open = true;
        state.list_offset = 12;
        // Visible row 0 is absolute index 12.
        assert_eq!(
            click_snap(&mut state, id::KEYBIND_ROW_BASE, &snap),
            Action::None
        );
        assert_eq!(state.keybind_listen, Some(12));
        let action = keybind_listen_key(&mut state, "F", &snap);
        assert_eq!(
            action,
            Action::KeybindSet {
                command: "CMD12".into(),
                key: "F".into(),
            }
        );
        assert!(state.keybind_listen.is_none());
        // Right-click clear also follows the page offset.
        let clear = right_click_keybind_hit(&state, 1, &snap);
        assert_eq!(
            clear,
            Action::KeybindClear {
                command: "CMD13".into(),
            }
        );
    }

    #[test]
    fn keybind_escape_cancels_listen() {
        use crate::snapshot::KeybindSnap;
        let mut snap = Snapshot::default();
        snap.keybinds = vec![KeybindSnap {
            command: "JUMP".into(),
            keys: "SPACE".into(),
        }];
        let mut state = UiState::default();
        state.keybind_listen = Some(0);
        assert_eq!(
            keybind_listen_key(&mut state, "ESCAPE", &snap),
            Action::None
        );
        assert!(state.keybind_listen.is_none());
    }

    #[test]
    fn opening_keybind_resets_list_offset() {
        let snap = Snapshot::default();
        let mut state = UiState::default();
        state.list_offset = 40;
        state.keybind_listen = Some(3);
        assert_eq!(
            click_snap(&mut state, id::ESC_KEYBIND, &snap),
            Action::OpenKeybind
        );
        assert!(state.keybind_open);
        assert_eq!(state.list_offset, 0);
        assert!(state.keybind_listen.is_none());
    }

    #[test]
    fn craft_qty_stepper_and_craft_action() {
        use crate::snapshot::CraftRow;
        let mut snap = Snapshot::default();
        snap.craft = vec![
            CraftRow {
                name: "铜锭".into(),
                spell_id: 2657,
                available: true,
                num_available: 3,
                ..Default::default()
            },
            CraftRow {
                name: "青铜锭".into(),
                spell_id: 2659,
                available: true,
                num_available: 9,
                ..Default::default()
            },
        ];
        let mut state = UiState::default();
        state.craft_open = true;
        // Row 0 qty is independent of row 1.
        assert_eq!(
            click_snap(&mut state, id::CRAFT_QTY_UP_BASE, &snap),
            Action::None
        );
        assert_eq!(state.craft_qty(2657, 3), 2);
        assert_eq!(state.craft_qty(2659, 9), 1, "other recipe stays at 1");
        assert_eq!(
            click_snap(&mut state, id::CRAFT_QTY_UP_BASE, &snap),
            Action::None
        );
        assert_eq!(state.craft_qty(2657, 3), 3);
        assert_eq!(
            click_snap(&mut state, id::CRAFT_QTY_UP_BASE, &snap),
            Action::None
        );
        assert_eq!(state.craft_qty(2657, 3), 3, "qty caps at num_available");
        assert_eq!(
            click_snap(&mut state, id::CRAFT_QTY_DOWN_BASE, &snap),
            Action::None
        );
        assert_eq!(state.craft_qty(2657, 3), 2);
        // Row 1 stepper only touches that spell.
        assert_eq!(
            click_snap(&mut state, HitId(id::CRAFT_QTY_UP_BASE.0 + 1), &snap),
            Action::None
        );
        assert_eq!(state.craft_qty(2659, 9), 2);
        assert_eq!(state.craft_qty(2657, 3), 2);
        state.craft_offset = 0;
        assert_eq!(
            click_snap(&mut state, id::CRAFT_BASE, &snap),
            Action::Craft { index: 0, count: 2 }
        );
        // 「全部」must not land in AURA_BASE (CancelAura); materials cap the count.
        assert_eq!(
            click_snap(&mut state, id::CRAFT_ALL_BASE, &snap),
            Action::CraftAll { index: 0, count: 3 }
        );
        assert_eq!(
            click_snap(&mut state, HitId(id::CRAFT_ALL_BASE.0 + 1), &snap),
            Action::CraftAll { index: 1, count: 9 }
        );
        assert!(
            !(id::AURA_BASE.0..id::AURA_BASE.0 + 128).contains(&id::CRAFT_ALL_BASE.0),
            "CRAFT_ALL must stay clear of the CancelAura id range"
        );
    }

    #[test]
    fn craft_have_mats_filters_and_remaps_index() {
        use crate::snapshot::{CraftDifficulty, CraftRow};
        let mut snap = Snapshot::default();
        snap.craft = vec![
            CraftRow {
                name: "缺料".into(),
                spell_id: 100,
                available: false,
                num_available: 0,
                difficulty: CraftDifficulty::Easy,
                ..Default::default()
            },
            CraftRow {
                name: "齐备".into(),
                spell_id: 200,
                available: true,
                num_available: 2,
                difficulty: CraftDifficulty::Easy,
                ..Default::default()
            },
            CraftRow {
                name: "也缺".into(),
                spell_id: 300,
                available: false,
                num_available: 0,
                difficulty: CraftDifficulty::Medium,
                ..Default::default()
            },
        ];
        assert_eq!(
            craft_view_indices(&snap.craft, true),
            vec![1],
            "only ready recipes stay in the filtered view"
        );

        let mut state = UiState::default();
        state.craft_open = true;
        state.craft_offset = 24;
        assert_eq!(
            click_snap(&mut state, id::CRAFT_HAVE_MATS, &snap),
            Action::None
        );
        assert!(state.craft_have_mats);
        assert_eq!(state.craft_offset, 0, "toggling filter resets the page");
        // Visible row 0 is snap index 1 (齐备).
        assert_eq!(
            click_snap(&mut state, HitId(id::CRAFT_BASE.0), &snap),
            Action::Craft { index: 1, count: 1 }
        );
        assert_eq!(
            click_snap(&mut state, id::CRAFT_HAVE_MATS, &snap),
            Action::None
        );
        assert!(!state.craft_have_mats);
    }

    #[test]
    fn trainer_only_learnable_filters_and_remaps_index() {
        use crate::snapshot::ItemRow;
        let mut snap = Snapshot::default();
        snap.trainer = vec![
            ItemRow {
                name: "已学会".into(),
                detail: "已学会".into(),
                ..Default::default()
            },
            ItemRow {
                name: "可学".into(),
                detail: "等级足够".into(),
                ..Default::default()
            },
            ItemRow {
                name: "等级不够".into(),
                detail: "等级不够".into(),
                ..Default::default()
            },
            ItemRow {
                name: "也可学".into(),
                detail: "等级足够".into(),
                ..Default::default()
            },
        ];
        // Unfiltered: all four rows.
        assert_eq!(trainer_view_indices(&snap.trainer, false), vec![0, 1, 2, 3]);
        // Filtered: drop known (0) and unavailable (2); keep 1 and 3.
        assert_eq!(trainer_view_indices(&snap.trainer, true), vec![1, 3]);

        let mut state = UiState::default();
        state.trainer_open = true;
        state.list_offset = 24;
        assert_eq!(
            click_snap(&mut state, id::TRAINER_ONLY_LEARNABLE, &snap),
            Action::None
        );
        assert!(state.trainer_only_learnable);
        assert_eq!(state.list_offset, 0, "toggling filter resets the page");
        // Visible row 0 → raw index 1 (可学); row 1 → raw index 3 (也可学).
        assert_eq!(
            click_snap(&mut state, HitId(id::TRAINER_BASE.0), &snap),
            Action::Trainer(1)
        );
        assert_eq!(
            click_snap(&mut state, HitId(id::TRAINER_BASE.0 + 1), &snap),
            Action::Trainer(3)
        );
        assert_eq!(
            click_snap(&mut state, id::TRAINER_ONLY_LEARNABLE, &snap),
            Action::None
        );
        assert!(!state.trainer_only_learnable);
    }

    #[test]
    fn content_drag_promotes_and_drops_on_bar() {
        let snap = snap_with_bar();
        let mut state = UiState::default();
        let src = HitId(phit::SPELL_CAST.0);
        assert!(try_begin_content_drag(
            &mut state, src, 10.0, 10.0, false, &snap
        ));
        update_content_drag(&mut state, 30.0, 10.0);
        assert_eq!(state.drag, Some(DragPayload::Spell(133)));

        let mut frame = Frame::default();
        let slot = HitId(id::ACTION_BASE.0 + 5);
        frame.hits.push(crate::quad::Hit {
            id: slot,
            rect: Rect::new(100.0, 100.0, 20.0, 20.0),
            z: 1,
        });
        let action = end_content_drag(&mut state, &frame, 110.0, 110.0, &snap);
        assert_eq!(
            action,
            Action::PlaceSpellOnBar {
                spell_id: 133,
                wire_slot: Some(5),
            }
        );
        assert!(state.drag.is_none());
    }

    #[test]
    fn companion_drag_drops_on_bar() {
        let mut snap = snap_with_bar();
        let c = &product::COMPANIONS[0];
        snap.companion_known = vec![c.spell_id];
        let mut state = UiState::default();
        let src = HitId(phit::COMP.0);
        assert!(try_begin_content_drag(
            &mut state, src, 10.0, 10.0, false, &snap
        ));
        update_content_drag(&mut state, 30.0, 10.0);
        assert_eq!(state.drag, Some(DragPayload::Spell(c.spell_id)));

        let mut frame = Frame::default();
        frame.hits.push(crate::quad::Hit {
            id: HitId(id::ACTION_BASE.0 + 2),
            rect: Rect::new(100.0, 100.0, 20.0, 20.0),
            z: 1,
        });
        let action = end_content_drag(&mut state, &frame, 110.0, 110.0, &snap);
        assert_eq!(
            action,
            Action::PlaceSpellOnBar {
                spell_id: c.spell_id,
                wire_slot: Some(2),
            }
        );
    }

    #[test]
    fn companion_click_without_drag_casts() {
        let mut snap = snap_with_bar();
        let c = &product::COMPANIONS[0];
        snap.companion_known = vec![c.spell_id];
        let mut state = UiState::default();
        let src = HitId(phit::COMP.0);
        assert!(try_begin_content_drag(
            &mut state, src, 10.0, 10.0, false, &snap
        ));
        let frame = Frame::default();
        let action = end_content_drag(&mut state, &frame, 11.0, 11.0, &snap);
        assert_eq!(action, Action::FeatCmd(phit::COMP.0));
    }

    #[test]
    fn shift_companion_places_on_first_empty() {
        let mut snap = snap_with_bar();
        let c = &product::COMPANIONS[0];
        snap.companion_known = vec![c.spell_id];
        let src = HitId(phit::COMP.0);
        assert_eq!(
            companion_click(src, true, &snap),
            Action::PlaceSpellOnBar {
                spell_id: c.spell_id,
                wire_slot: None,
            }
        );
        assert!(!try_begin_content_drag(
            &mut UiState::default(),
            src,
            0.0,
            0.0,
            true,
            &snap
        ));
    }

    #[test]
    fn content_drag_without_move_casts_spell() {
        let snap = snap_with_bar();
        let mut state = UiState::default();
        let src = HitId(phit::SPELL_CAST.0);
        assert!(try_begin_content_drag(
            &mut state, src, 10.0, 10.0, false, &snap
        ));
        let frame = Frame::default();
        let action = end_content_drag(&mut state, &frame, 12.0, 11.0, &snap);
        assert_eq!(action, Action::FeatCmd(phit::SPELL_CAST.0));
        assert!(state.drag.is_none());
    }

    #[test]
    fn action_swap_and_clear() {
        let snap = snap_with_bar();
        let mut state = UiState::default();
        state.drag = Some(DragPayload::Action { wire: 0 });
        let action = click_snap(&mut state, HitId(id::ACTION_BASE.0 + 2), &snap);
        assert_eq!(
            action,
            Action::ActionSwap {
                from_wire: 0,
                to_wire: 2,
            }
        );

        let mut state = UiState::default();
        let src = HitId(id::ACTION_BASE.0);
        assert!(try_begin_content_drag(
            &mut state, src, 0.0, 0.0, false, &snap
        ));
        update_content_drag(&mut state, 40.0, 0.0);
        let frame = Frame::default();
        let action = end_content_drag(&mut state, &frame, 200.0, 200.0, &snap);
        assert_eq!(action, Action::ActionClear { wire: 0 });
    }

    #[test]
    fn bag_left_click_picks_up_right_click_uses() {
        let snap = snap_with_bar();
        let mut state = UiState::default();
        let slot = HitId(id::BAG_BASE.0);
        assert_eq!(click_snap(&mut state, slot, &snap), Action::None);
        assert_eq!(state.drag, Some(DragPayload::Bag { page: 0, index: 0 }));

        let mut state = UiState::default();
        assert_eq!(bag_right_click(&mut state, 0, &snap), Action::BagSlot(0));
        assert!(state.drag.is_none());
    }

    #[test]
    fn merchant_right_click_buys_left_does_not() {
        let mut snap = Snapshot::default();
        snap.merchant = (0..15)
            .map(|i| crate::snapshot::ItemRow {
                name: format!("货{i}"),
                ..Default::default()
            })
            .collect();
        let mut state = UiState::default();
        state.merchant_open = true;
        let row = HitId(id::MERCHANT_BASE.0);
        assert_eq!(click_snap(&mut state, row, &snap), Action::None);
        assert_eq!(
            right_click_hit(&mut state, row, &snap, None),
            Some(Action::Merchant(0))
        );
        // Visible row 1 on last page (offset 12) → absolute index 13.
        state.list_offset = 12;
        assert_eq!(
            right_click_hit(&mut state, HitId(id::MERCHANT_BASE.0 + 1), &snap, None),
            Some(Action::Merchant(13))
        );
    }

    #[test]
    fn bag_left_click_binds_when_item_target_armed() {
        let mut snap = snap_with_bar();
        snap.wants_item_target = true;
        let mut state = UiState::default();
        let slot = HitId(id::BAG_BASE.0);
        assert_eq!(click_snap(&mut state, slot, &snap), Action::BagSlot(0));
        assert!(state.drag.is_none());
        assert!(
            !try_begin_content_drag(&mut state, slot, 0.0, 0.0, false, &snap),
            "armed item-target must not start a bag drag"
        );
    }

    #[test]
    fn equip_left_click_unequips_action_when_item_target_armed() {
        // Host drain turns Unequip into an item-target bind while targeting is armed.
        let mut snap = Snapshot::default();
        snap.wants_item_target = true;
        let mut state = UiState::default();
        let slot = HitId(id::EQUIP_BASE.0 + 15); // main hand
        assert_eq!(click_snap(&mut state, slot, &snap), Action::Unequip(15));
    }

    #[test]
    fn bank_left_click_picks_up_right_click_withdraws() {
        let mut snap = Snapshot::default();
        snap.bank = vec![BagSlot {
            icon: Some("INV_Misc_Coin".into()),
            name: "铜币".into(),
            entry: 1,
            count: 1,
            empty: false,
            wire_bag: 255,
            wire_slot: 39,
            ..Default::default()
        }];
        let mut state = UiState::default();
        assert_eq!(
            click_snap(&mut state, HitId(id::BANK_BASE.0), &snap),
            Action::None
        );
        assert_eq!(state.drag, Some(DragPayload::Bank { index: 0 }));

        let mut state = UiState::default();
        assert_eq!(bank_right_click(&mut state, 0, &snap), Action::BankSlot(0));
        assert!(state.drag.is_none());
    }

    #[test]
    fn bag_item_on_cursor_drops_onto_bank() {
        let mut snap = snap_with_bar();
        snap.bank = vec![BagSlot {
            empty: true,
            wire_bag: 255,
            wire_slot: 39,
            ..Default::default()
        }];
        let mut state = UiState::default();
        state.drag = Some(DragPayload::Bag { page: 0, index: 0 });
        assert_eq!(
            click_snap(&mut state, HitId(id::BANK_BASE.0), &snap),
            Action::BagBankSwap {
                bag_page: 0,
                bag_index: 0,
                bank_index: 0,
            }
        );
        assert!(state.drag.is_none());
    }

    #[test]
    fn bag_item_on_empty_world_arms_destroy_confirm() {
        let mut snap = snap_with_bar();
        snap.bag = vec![BagSlot {
            empty: false,
            name: "Tough Jerky".into(),
            quality: 1,
            wire_bag: 255,
            wire_slot: 23,
            icon: Some("Interface\\Icons\\INV_Misc_Food_16".into()),
            ..Default::default()
        }];
        let mut state = UiState::default();
        state.drag = Some(DragPayload::Bag { page: 0, index: 0 });
        state.drag_icon = snap.bag[0].icon.clone();
        assert_eq!(world_click_held(&mut state, &snap), Action::None);
        let pending = state.pending_destroy.expect("destroy armed");
        assert_eq!(pending.wire_bag, 255);
        assert_eq!(pending.wire_slot, 23);
        assert_eq!(pending.count, 0);
        assert_eq!(pending.name, "Tough Jerky");
        // Cursor stays held until Yes / No (classic DELETE_ITEM).
        assert_eq!(state.drag, Some(DragPayload::Bag { page: 0, index: 0 }));
    }

    #[test]
    fn spell_on_empty_world_clears_without_destroy() {
        let snap = snap_with_bar();
        let mut state = UiState::default();
        state.drag = Some(DragPayload::Spell(133));
        assert_eq!(world_click_held(&mut state, &snap), Action::None);
        assert!(state.drag.is_none());
        assert!(state.pending_destroy.is_none());
    }

    #[test]
    fn right_click_empty_clears_held_bag_item() {
        let mut state = UiState::default();
        state.drag = Some(DragPayload::Bag { page: 0, index: 0 });
        state.pending_destroy = Some(PendingDestroy {
            wire_bag: 255,
            wire_slot: 23,
            count: 0,
            name: "x".into(),
            quality: 0,
            icon: None,
        });
        assert_eq!(world_right_click_held(&mut state), Action::None);
        assert!(state.drag.is_none());
        assert!(state.pending_destroy.is_none());
    }
}

#[cfg(test)]
mod chat_focus_tests {
    use super::*;

    #[test]
    fn enter_opens_chat_with_text_focus() {
        let mut state = UiState::default();
        assert!(!state.text_focused());
        assert_eq!(key(&mut state, "Enter"), Action::None);
        assert!(state.chat_open);
        assert!(state.chat_focus);
        assert!(state.text_focused());
    }

    #[test]
    fn chat_text_input_keeps_focus() {
        let mut state = UiState::default();
        let _ = key(&mut state, "Enter");
        assert_eq!(chat_text_input(&mut state, "w"), Action::None);
        assert_eq!(state.chat_text, "w");
        assert!(state.text_focused());
    }

    #[test]
    fn chat_accepts_chinese_and_paste() {
        let mut state = UiState::default();
        let _ = key(&mut state, "Enter");
        assert_eq!(chat_text_input(&mut state, "你好"), Action::None);
        assert_eq!(state.chat_text, "你好");
        assert!(field_paste(&mut state, "世界"));
        assert_eq!(state.chat_text, "你好世界");
        assert_eq!(field_clipboard_text(&state).as_deref(), Some("你好世界"));
        assert!(field_select_all(&mut state));
        assert!(state.text_all_selected);
        assert!(field_paste(&mut state, "嗯"));
        assert_eq!(state.chat_text, "嗯");
        assert!(!state.text_all_selected);
        assert_eq!(field_cut(&mut state).as_deref(), Some("嗯"));
        assert!(state.chat_text.is_empty());
    }
}
