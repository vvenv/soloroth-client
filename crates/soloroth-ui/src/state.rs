//! Which panels are open and ephemeral UI state.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::quad::{HitId, Rect};

/// Which item-search filter dropdown is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemFilterMenu {
    Quality,
    Class,
    Subclass,
    Slot,
}

/// Per-panel page offsets. Panels stack instead of being mutually exclusive, so
/// each paged list keeps its own `‹ ›` / wheel page — opening the spellbook no
/// longer resets the items panel's page (and vice-versa).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListOffsets {
    pub spellbook: usize,
    pub reputation: usize,
    pub loot: usize,
    pub merchant: usize,
    pub trainer: usize,
    pub gossip: usize,
    pub keybind: usize,
    pub dungeon: usize,
    pub teleport: usize,
    pub items: usize,
    pub companions: usize,
    pub achievements: usize,
    /// World-map zone list (MAP_ZONE row hit indexing).
    pub map_zone: usize,
}

/// Minimal drag payload for bag / spell / equip / action-bar moves (host completes wire).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DragPayload {
    Bag {
        page: usize,
        index: u32,
    },
    /// Bank vault / bank-bag grid slot lifted for place / swap.
    Bank {
        index: u32,
    },
    /// Equipped / bank bag face lifted for unequip or swap (`wire_slot` 19–22 / 63–68).
    BagFace {
        wire_slot: u8,
    },
    Spell(u32),
    Equip(u8),
    /// 0-based wire ActionButton slot lifted from the bar.
    Action {
        wire: u8,
    },
}

/// Left-button press that may promote to a cursor drag after a short move.
#[derive(Clone, Debug)]
pub struct ContentDrag {
    pub payload: DragPayload,
    pub icon: Option<String>,
    pub start_x: f32,
    pub start_y: f32,
    /// True once the pointer moved past the drag threshold.
    pub active: bool,
    /// Hit to activate if released without promoting (cast / pick up / press).
    pub source_hit: HitId,
    pub shift: bool,
}

/// Persistable layout seats (pixel offsets; grid cells can follow later).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LayoutStore {
    pub version: u32,
    /// Optional panel id → (dx, dy) nudge from the baked default seat.
    #[serde(default)]
    pub offsets: Vec<(String, f32, f32)>,
}

impl LayoutStore {
    pub fn offset(&self, key: &str) -> (f32, f32) {
        self.offsets
            .iter()
            .find(|(k, _, _)| k == key)
            .map(|(_, dx, dy)| (*dx, *dy))
            .unwrap_or((0.0, 0.0))
    }

    pub fn set_offset(&mut self, key: &str, dx: f32, dy: f32) {
        if let Some(row) = self.offsets.iter_mut().find(|(k, _, _)| k == key) {
            row.1 = dx;
            row.2 = dy;
        } else {
            self.offsets.push((key.to_string(), dx, dy));
        }
        if self.version == 0 {
            self.version = 1;
        }
    }
}

/// Title-bar drag in progress (panel key + press origin).
#[derive(Clone, Debug)]
pub struct PanelDrag {
    pub key: String,
    pub start_x: f32,
    pub start_y: f32,
    pub origin_dx: f32,
    pub origin_dy: f32,
}

/// 3D preview drag-to-rotate (horizontal pointer → yaw): paperdoll well or glue booth.
#[derive(Clone, Debug)]
pub struct CharModelDrag {
    pub start_x: f32,
    pub start_facing: f32,
}

/// Which unit frame opened the context menu (classic UnitPopup stand-in).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitMenuKind {
    /// Player frame: 重置副本.
    Player,
    /// Target frame (player target): 观察 / 邀请 / 跟随.
    Target,
}

/// Open unit-frame right-click menu.
#[derive(Clone, Debug)]
pub struct UnitMenu {
    pub kind: UnitMenuKind,
    /// Unit name shown as the title row.
    pub title: String,
    /// Target guid when [`UnitMenuKind::Target`]; closes if the selection changes.
    pub guid: u64,
    /// Unit-frame rect used to seat the dropdown.
    pub anchor: Rect,
}

/// World-map leaf-level ops menu (teleport …). Opened by left-click when already zoomed.
#[derive(Clone, Debug)]
pub struct MapMenu {
    pub anchor: Rect,
    /// Canvas UV when opened from the map art (for 「传送到此处」).
    pub uv: Option<(f32, f32)>,
}

/// Minimap teleport target: a world point picked by left-clicking the minimap. The host fills it
/// immediately before `input::click_snap`, so the click teleports in one step.
#[derive(Clone, Debug)]
pub struct MinimapTele {
    /// Target WoW world `(x, y)` on the current map (host-computed from the click).
    pub world: (f32, f32),
}

/// Bag/bank item held for a destroy confirm (native `DELETE_ITEM` stand-in).
#[derive(Clone, Debug)]
pub struct PendingDestroy {
    pub wire_bag: u8,
    pub wire_slot: u8,
    /// `0` = whole stack.
    pub count: u8,
    pub name: String,
    pub quality: u8,
    pub icon: Option<String>,
}

/// Character delete armed on the glue screen; the Adapta confirm modal is painted from it, and
/// accepting calls `DeleteCharacter(index)` (1-based, matching the glue VM's index).
#[derive(Clone, Debug)]
pub struct PendingGlueDelete {
    pub name: String,
    /// 1-based index passed to the Lua `DeleteCharacter(index)` global.
    pub index: usize,
}

/// Open panels / modes.
#[derive(Clone, Debug)]
pub struct UiState {
    pub bags_open: bool,
    /// Legacy page index (unified bag always uses flat `snap.bag`; kept for drag wire).
    pub bag_page: usize,
    pub esc_open: bool,
    pub spellbook_open: bool,
    /// Selected spellbook skill-line tab.
    pub spell_tab: usize,
    pub character_open: bool,
    /// Standalone skills panel (K).
    pub skills_open: bool,
    /// Standalone reputation panel (R).
    pub reputation_open: bool,
    /// Inspect / observe another player.
    pub inspect_open: bool,
    /// Unit-frame right-click context menu (观察 / 重置副本 / …).
    pub unit_menu: Option<UnitMenu>,
    /// World-map right-click menu.
    pub map_menu: Option<MapMenu>,
    /// Minimap teleport target; set by the host on a minimap click and consumed immediately.
    pub minimap_tele: Option<MinimapTele>,
    /// Skills panel scroll offset (rows).
    pub skills_offset: usize,
    pub talents_open: bool,
    /// Selected talent tab index.
    pub talent_tab: usize,
    /// Talent tree vertical scroll in pixels (0 = top).
    pub talent_scroll: f32,
    /// Message-log lines above the newest visible window (0 = pinned to bottom).
    pub log_scroll: usize,
    /// Last painted visible line count (arrow click = one page).
    pub log_page: usize,
    /// `snap.log.len()` last seen — keeps absolute lines stable while scrolled up.
    pub log_len_seen: usize,
    pub map_open: bool,
    pub options_open: bool,
    pub keybind_open: bool,
    pub loot_open: bool,
    pub merchant_open: bool,
    /// Bags were already open when the merchant opened (1.12 `backpackWasOpen`):
    /// close the vendor without dismissing those bags.
    pub merchant_bags_was_open: bool,
    pub trainer_open: bool,
    pub gossip_open: bool,
    pub bank_open: bool,
    pub craft_open: bool,
    /// Craft / tradeskill recipe list scroll (own offset so it never pages the spellbook).
    pub craft_offset: usize,
    /// Title-bar「材料齐备」: only recipes with reagents / tools in bags.
    pub craft_have_mats: bool,
    /// Trainer title-bar「只显示可学」: drop known / unavailable rows (level / skill short).
    pub trainer_only_learnable: bool,
    /// Per-recipe craft qty keyed by spell_id (‹ n › · 制造); clamped to that row's materials.
    pub craft_counts: HashMap<u32, u32>,
    pub dungeon_open: bool,
    /// Dungeon panel: false = list, true = map / Atlas.
    pub dungeon_map_tab: bool,
    /// Selected Atlas map key (empty = auto from progress / first dungeon).
    pub atlas_key: String,
    /// Selected Atlas legend line (boss); `Some` shows that boss's loot.
    pub atlas_line: Option<usize>,
    /// Minimap boss-progress chip expanded.
    pub dungeon_progress_open: bool,
    /// Minimap tile rect painted this frame (wheel zoom; not a click hit).
    pub minimap_rect: Option<crate::quad::Rect>,
    /// Accumulated wheel notches over the minimap (+ = zoom in); host drains each frame.
    pub minimap_zoom_delta: i8,
    pub bots_open: bool,
    pub farm_open: bool,
    pub teleport_open: bool,
    pub items_open: bool,
    pub companions_open: bool,
    pub achievements_open: bool,
    pub gm_open: bool,
    /// Last requested values for the four right-edge GM toggles, in toolbar order.
    pub gm_quick_enabled: [bool; 4],
    /// Per-panel page offsets for stacked list panels — see [`ListOffsets`].
    pub list_offsets: ListOffsets,
    /// Companions: false = pets, true = mounts.
    pub companion_mounts: bool,
    /// Items panel search box contents.
    pub item_query: String,
    /// Whether the items search box owns keyboard input.
    pub item_search_focus: bool,
    ///「我能用」filter.
    pub item_usable: bool,
    /// Only show favourites in the result list.
    pub item_fav_only: bool,
    /// Quality / type / subtype / equipment-slot filters.
    pub item_filter: crate::product::ItemFilter,
    /// Currently open filter dropdown; only one can be open at a time.
    pub item_filter_menu: Option<ItemFilterMenu>,
    /// Favourite item entries (persisted by the host).
    pub item_fav: Vec<u32>,
    /// Recently added item entries (persisted by the host).
    pub item_recent: Vec<u32>,
    /// Cached search hit entries for the open items panel (filled on paint/query).
    pub item_hits: Vec<u32>,
    /// Fingerprint of the last [`crate::input::refresh_item_hits`] inputs (skip redundant scans).
    pub item_hits_key: u64,
    pub tele_query: String,
    pub tele_search_focus: bool,
    pub tele_fav_only: bool,
    pub tele_fav: Vec<String>,
    pub tele_recent: Vec<String>,
    pub tele_hits: Vec<usize>,
    pub tele_hits_key: u64,
    /// Selected achievement category (top-level id; `0` = 总览).
    pub ach_cat: u32,
    /// World map continent tab index.
    pub map_continent: usize,
    /// Azeroth world-sheet overview (both continents); above continent zoom.
    pub map_world: bool,
    /// Zoomed zone index into snap.map_zones; None = continent overview.
    pub map_zone: Option<usize>,
    /// Last canvas click UV (0..1) for MapClick action (host fills before click).
    pub map_click_uv: Option<(f32, f32)>,
    /// Live cursor UV on the map canvas (host updates while hovering).
    pub map_hover_uv: Option<(f32, f32)>,
    /// Canvas rect painted this frame (host UV from cursor).
    pub map_canvas_rect: Option<crate::quad::Rect>,
    /// Character paperdoll 3D well (host seats a PlayerModel booth here).
    pub char_model_rect: Option<crate::quad::Rect>,
    /// Observe / inspect paperdoll 3D well (target PlayerModel).
    pub inspect_model_rect: Option<crate::quad::Rect>,
    /// Paperdoll yaw in radians (stock `Model_OnLoad` starts at 0.61); shared by C / observe.
    pub char_model_facing: f32,
    /// Active drag-rotate on a paperdoll well (character or observe).
    pub char_model_drag: Option<CharModelDrag>,
    /// Glue booth yaw in radians (`SetCharacterSelectFacing` / `SetCharacterCreateFacing`).
    pub glue_model_facing: f32,
    /// Active drag-rotate on the glue character preview.
    pub glue_model_drag: Option<CharModelDrag>,
    /// Teleport panel: freeform `map x y z` (or `x y z` on current map).
    pub tele_coords: String,
    pub tele_coords_focus: bool,
    /// Bag panel filter: 0=all, 1=gear, 2=consumable, 3=recipe, 4=junk.
    pub bag_filter: u8,
    /// Slash / say edit box open (Enter).
    pub chat_open: bool,
    pub chat_text: String,
    pub chat_focus: bool,
    /// IME composition (pinyin → hanzi) shown after the committed field text.
    pub ime_preedit: String,
    /// Client-area anchor for the OS IME candidate box (bottom-left of the focused field).
    pub ime_anchor: Option<(f32, f32)>,
    /// Cmd/Ctrl+A: next type / paste replaces the whole field.
    pub text_all_selected: bool,
    /// Action bar slot currently held (pressed highlight).
    pub action_pressed: Option<u32>,
    /// Keybind panel: row index awaiting the next key press.
    pub keybind_listen: Option<usize>,
    pub drag: Option<DragPayload>,
    /// Icon path for the held [`Self::drag`] ghost under the cursor.
    pub drag_icon: Option<String>,
    /// Destroy confirm armed by dropping a bag/bank item on empty world.
    pub pending_destroy: Option<PendingDestroy>,
    /// Character-delete confirm armed on the glue screen (see [`PendingGlueDelete`]).
    pub pending_glue_delete: Option<PendingGlueDelete>,
    /// Left-button content drag in progress (spell / bag / action).
    pub content_drag: Option<ContentDrag>,
    /// Latest pointer position (host updates each frame; ghost + drop use it).
    pub pointer: Option<(f32, f32)>,
    /// Title-bar panel move (not bag/spell drag).
    pub panel_drag: Option<PanelDrag>,
    /// Titlebar drag regions painted this frame (key, rect, z); cleared each paint.
    pub drag_bars: Vec<(String, crate::quad::Rect, u32)>,
    /// MRU panel keys (last = topmost). Synced each paint; click/open raises.
    pub panel_stack: Vec<String>,
    /// Full panel rects painted this frame (key, rect, base z); cleared each paint.
    pub panel_seats: Vec<(String, crate::quad::Rect, u32)>,
    /// Base z of the panel currently being painted (`chrome` sets; content uses +N).
    pub panel_paint_z: u32,
    pub hover: Option<HitId>,
    /// Rect of the winning hit from the last [`crate::input::set_hover`] (disambiguates shared ids).
    pub hover_rect: Option<Rect>,
    /// Hover item / slot tip painted near the top (filled each paint).
    pub hover_tip: Option<String>,
    pub layout: LayoutStore,
    /// Glue: character select vs create.
    pub glue_create: bool,
    pub glue_selected: usize,
    pub glue_name: String,
    pub glue_name_focus: bool,
    pub glue_race_i: usize,
    pub glue_class_i: usize,
    /// 0 Alliance, 1 Horde — filters the create race grid.
    pub glue_faction: u8,
    /// 0 male, 1 female.
    pub glue_sex: u8,
    pub glue_skin: u8,
    pub glue_face: u8,
    pub glue_hair: u8,
    pub glue_hair_color: u8,
    pub glue_facial: u8,
}

/// Panel stack band: base + rank×step. Count is unbounded, so floating overlays live in a
/// reserved high band instead of squeezing under a fixed tip/modal ceiling.
pub const PANEL_Z_BASE: u32 = 150;
pub const PANEL_Z_STEP: u32 = 50;

/// Cast progress — above every stacked panel; below modal / popup / tooltip / drag.
pub const Z_CAST: u32 = 7900;
/// Blocking dialogs (confirm / glue status / death release) — above every stacked panel and
/// the cast bar, so an open panel can never cover them; below popup / tooltip / drag.
pub const Z_MODAL: u32 = 7950;
/// Context menus (unit / map) — above every stacked panel and modal.
pub const Z_POPUP: u32 = 8000;
/// Hover tips — above popups; drag ghost sits higher still.
pub const Z_TOOLTIP: u32 = 8100;
/// Cursor icon while a spell / bag / action is held.
pub const Z_DRAG_GHOST: u32 = 8200;

impl UiState {
    /// Whether this exact button region is the current hover target.
    /// Shared hit ids (e.g. [`id::PANEL_CLOSE`]) need the rect so only one X highlights.
    pub fn hovering(&self, id: HitId, rect: Rect) -> bool {
        self.hover == Some(id) && self.hover_rect == Some(rect)
    }

    /// Craft qty for one recipe: floor 1, ceiling `num_available` (or 1 when none craftable).
    pub fn craft_qty(&self, spell_id: u32, num_available: u32) -> u32 {
        let ceiling = num_available.clamp(1, 99);
        self.craft_counts
            .get(&spell_id)
            .copied()
            .unwrap_or(1)
            .clamp(1, ceiling)
    }

    /// Nudge one recipe's craft qty by `delta` (−1 / +1), clamped to materials.
    pub fn nudge_craft_qty(&mut self, spell_id: u32, num_available: u32, delta: i32) {
        let cur = self.craft_qty(spell_id, num_available);
        let ceiling = num_available.clamp(1, 99);
        let next = (cur as i32 + delta).clamp(1, ceiling as i32) as u32;
        self.craft_counts.insert(spell_id, next);
    }

    /// A soloroth-ui text field owns the keyboard (chat, item/tele search, glue name).
    /// Hosts OR this into the binding walk's typing gate so WASD is not movement while typing.
    pub fn text_focused(&self) -> bool {
        (self.items_open && self.item_search_focus)
            || (self.teleport_open && (self.tele_search_focus || self.tele_coords_focus))
            || (self.glue_create && self.glue_name_focus)
            || (self.chat_open && self.chat_focus)
    }

    /// Keys of panels that should paint this frame (chrome drag / stack ids).
    pub fn open_panel_keys(&self) -> Vec<&'static str> {
        let mut keys = Vec::new();
        let mut push = |on: bool, key: &'static str| {
            if on {
                keys.push(key);
            }
        };
        push(self.bags_open, "bags");
        push(self.bank_open, "bank");
        push(self.craft_open, "craft");
        push(self.character_open, "character");
        push(self.skills_open, "skills");
        push(self.reputation_open, "reputation");
        push(self.inspect_open, "inspect");
        push(self.talents_open, "talents");
        push(self.map_open, "map");
        push(self.options_open, "options");
        push(self.keybind_open, "keybind");
        push(self.loot_open, "loot");
        push(self.merchant_open, "merchant");
        push(self.trainer_open, "trainer");
        push(self.gossip_open, "gossip");
        push(self.spellbook_open, "spellbook");
        push(self.dungeon_open, "dungeon");
        push(self.teleport_open, "teleport");
        push(self.items_open, "items");
        push(self.companions_open, "companions");
        push(self.achievements_open, "achievements");
        push(self.gm_open, "gm");
        keys
    }

    /// Drop closed panels; append newly opened ones on top (highest z).
    pub fn sync_panel_stack(&mut self) {
        let open = self.open_panel_keys();
        self.panel_stack
            .retain(|k| open.iter().any(|o| *o == k.as_str()));
        for key in open {
            if !self.panel_stack.iter().any(|k| k == key) {
                self.panel_stack.push(key.to_string());
            }
        }
    }

    /// Base z for a panel key (missing → bottom band).
    pub fn panel_z(&self, key: &str) -> u32 {
        let rank = self
            .panel_stack
            .iter()
            .position(|k| k == key)
            .map(|i| i as u32 + 1)
            .unwrap_or(1);
        PANEL_Z_BASE + rank * PANEL_Z_STEP
    }

    /// Move `key` to the top of the stack when it is open.
    pub fn raise_panel(&mut self, key: &str) {
        if !self.open_panel_keys().iter().any(|k| *k == key) {
            return;
        }
        self.panel_stack.retain(|k| k != key);
        self.panel_stack.push(key.to_string());
    }

    /// Wire merchant visibility. Opens bags with the vendor (1.12 `OpenBackpack`);
    /// closes them again only when they were closed at open time.
    pub fn set_merchant_open(&mut self, open: bool) {
        if open == self.merchant_open {
            return;
        }
        if open {
            self.merchant_bags_was_open = self.bags_open;
            self.bags_open = true;
            self.merchant_open = true;
        } else {
            self.merchant_open = false;
            if !self.merchant_bags_was_open {
                self.bags_open = false;
            }
            self.merchant_bags_was_open = false;
        }
    }

    /// Page offset for the paged list `key` (spellbook / items / reputation / …).
    /// Unknown keys read 0 (panels that never page, e.g. character / talents).
    pub fn list_offset(&self, key: &str) -> usize {
        match key {
            "spellbook" => self.list_offsets.spellbook,
            "reputation" => self.list_offsets.reputation,
            "loot" => self.list_offsets.loot,
            "merchant" => self.list_offsets.merchant,
            "trainer" => self.list_offsets.trainer,
            "gossip" => self.list_offsets.gossip,
            "keybind" => self.list_offsets.keybind,
            "dungeon" => self.list_offsets.dungeon,
            "teleport" => self.list_offsets.teleport,
            "items" => self.list_offsets.items,
            "companions" => self.list_offsets.companions,
            "achievements" => self.list_offsets.achievements,
            "map_zone" => self.list_offsets.map_zone,
            _ => 0,
        }
    }

    /// Set the page offset for the paged list `key`.
    pub fn set_list_offset(&mut self, key: &str, off: usize) {
        match key {
            "spellbook" => self.list_offsets.spellbook = off,
            "reputation" => self.list_offsets.reputation = off,
            "loot" => self.list_offsets.loot = off,
            "merchant" => self.list_offsets.merchant = off,
            "trainer" => self.list_offsets.trainer = off,
            "gossip" => self.list_offsets.gossip = off,
            "keybind" => self.list_offsets.keybind = off,
            "dungeon" => self.list_offsets.dungeon = off,
            "teleport" => self.list_offsets.teleport = off,
            "items" => self.list_offsets.items = off,
            "companions" => self.list_offsets.companions = off,
            "achievements" => self.list_offsets.achievements = off,
            "map_zone" => self.list_offsets.map_zone = off,
            _ => {}
        }
    }

    /// Close one stacked panel by chrome key (bags / bank / …). Leaves others open.
    pub fn close_panel(&mut self, key: &str) {
        match key {
            "bags" => self.bags_open = false,
            "bank" => self.bank_open = false,
            "craft" => {
                self.craft_open = false;
                self.craft_offset = 0;
            }
            "character" => {
                self.character_open = false;
                self.char_model_drag = None;
            }
            "skills" => {
                self.skills_open = false;
                self.skills_offset = 0;
            }
            "reputation" => {
                self.reputation_open = false;
            }
            "inspect" => self.inspect_open = false,
            "talents" => {
                self.talents_open = false;
                self.talent_scroll = 0.0;
            }
            "map" => {
                self.map_open = false;
                self.map_menu = None;
            }
            "options" => self.options_open = false,
            "keybind" => {
                self.keybind_open = false;
                self.keybind_listen = None;
            }
            "loot" => self.loot_open = false,
            "merchant" => self.set_merchant_open(false),
            "trainer" => self.trainer_open = false,
            "gossip" => self.gossip_open = false,
            "spellbook" => self.spellbook_open = false,
            "dungeon" => {
                self.dungeon_open = false;
                self.dungeon_map_tab = false;
                self.atlas_line = None;
                self.dungeon_progress_open = false;
            }
            "bots" => self.bots_open = false,
            "farm" => {
                // Farm dropdown is not a panel — ignore close-panel requests.
            }
            "teleport" => {
                self.teleport_open = false;
                self.tele_search_focus = false;
            }
            "items" => {
                self.items_open = false;
                self.item_search_focus = false;
                self.item_filter_menu = None;
            }
            "companions" => self.companions_open = false,
            "achievements" => {
                self.achievements_open = false;
            }
            "gm" => self.gm_open = false,
            _ => {}
        }
        self.panel_stack.retain(|k| k != key);
        self.set_list_offset(key, 0);
    }

    pub fn close_all_panels(&mut self) {
        self.bags_open = false;
        self.esc_open = false;
        self.spellbook_open = false;
        self.character_open = false;
        self.char_model_drag = None;
        self.skills_open = false;
        self.reputation_open = false;
        self.inspect_open = false;
        self.unit_menu = None;
        self.map_menu = None;
        self.minimap_tele = None;
        self.skills_offset = 0;
        self.talents_open = false;
        self.talent_scroll = 0.0;
        self.map_open = false;
        self.options_open = false;
        self.keybind_open = false;
        self.loot_open = false;
        self.merchant_open = false;
        self.merchant_bags_was_open = false;
        self.trainer_open = false;
        self.gossip_open = false;
        self.bank_open = false;
        self.craft_open = false;
        self.craft_offset = 0;
        self.dungeon_open = false;
        self.bots_open = false;
        // `farm_open` is the top-center dropdown, not a panel — keep it open.
        self.teleport_open = false;
        self.items_open = false;
        self.companions_open = false;
        self.achievements_open = false;
        self.gm_open = false;
        self.list_offsets = ListOffsets::default();
        self.keybind_listen = None;
        self.item_search_focus = false;
        self.item_filter_menu = None;
        self.tele_search_focus = false;
        self.dungeon_map_tab = false;
        self.atlas_line = None;
        self.dungeon_progress_open = false;
        self.chat_focus = false;
        self.ime_preedit.clear();
        self.ime_anchor = None;
        self.text_all_selected = false;
        self.panel_stack.clear();
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            bags_open: false,
            bag_page: 0,
            esc_open: false,
            spellbook_open: false,
            spell_tab: 0,
            character_open: false,
            skills_open: false,
            reputation_open: false,
            inspect_open: false,
            unit_menu: None,
            map_menu: None,
            minimap_tele: None,
            skills_offset: 0,
            talents_open: false,
            talent_tab: 0,
            talent_scroll: 0.0,
            log_scroll: 0,
            log_page: 1,
            log_len_seen: 0,
            map_open: false,
            options_open: false,
            keybind_open: false,
            loot_open: false,
            merchant_open: false,
            merchant_bags_was_open: false,
            trainer_open: false,
            gossip_open: false,
            bank_open: false,
            craft_open: false,
            craft_offset: 0,
            craft_have_mats: false,
            trainer_only_learnable: false,
            craft_counts: HashMap::new(),
            dungeon_open: false,
            dungeon_map_tab: false,
            atlas_key: String::new(),
            atlas_line: None,
            dungeon_progress_open: false,
            minimap_rect: None,
            minimap_zoom_delta: 0,
            bots_open: false,
            farm_open: false,
            teleport_open: false,
            items_open: false,
            companions_open: false,
            achievements_open: false,
            gm_open: false,
            gm_quick_enabled: [false; 4],
            list_offsets: ListOffsets::default(),
            companion_mounts: false,
            item_query: String::new(),
            item_search_focus: false,
            item_usable: true,
            item_fav_only: false,
            item_filter: crate::product::ItemFilter::default(),
            item_filter_menu: None,
            item_fav: Vec::new(),
            item_recent: Vec::new(),
            item_hits: Vec::new(),
            item_hits_key: u64::MAX,
            tele_query: String::new(),
            tele_search_focus: false,
            tele_fav_only: false,
            tele_fav: Vec::new(),
            tele_recent: Vec::new(),
            tele_hits: Vec::new(),
            tele_hits_key: u64::MAX,
            ach_cat: 0,
            map_continent: 0,
            map_world: false,
            map_zone: None,
            map_click_uv: None,
            map_hover_uv: None,
            map_canvas_rect: None,
            char_model_rect: None,
            inspect_model_rect: None,
            char_model_facing: 0.61,
            char_model_drag: None,
            glue_model_facing: 0.0,
            glue_model_drag: None,
            tele_coords: String::new(),
            tele_coords_focus: false,
            bag_filter: 0,
            chat_open: false,
            chat_text: String::new(),
            chat_focus: false,
            ime_preedit: String::new(),
            ime_anchor: None,
            text_all_selected: false,
            action_pressed: None,
            keybind_listen: None,
            drag: None,
            drag_icon: None,
            pending_destroy: None,
            pending_glue_delete: None,
            content_drag: None,
            pointer: None,
            panel_drag: None,
            drag_bars: Vec::new(),
            panel_stack: Vec::new(),
            panel_seats: Vec::new(),
            panel_paint_z: PANEL_Z_BASE + PANEL_Z_STEP,
            hover: None,
            hover_rect: None,
            hover_tip: None,
            layout: LayoutStore::default(),
            glue_create: false,
            glue_selected: 0,
            glue_name: String::new(),
            glue_name_focus: false,
            glue_race_i: 0,
            glue_class_i: 0,
            glue_faction: 0,
            glue_sex: 0,
            glue_skin: 0,
            glue_face: 0,
            glue_hair: 0,
            glue_hair_color: 0,
            glue_facial: 0,
        }
    }
}

/// UI action-strip index → 0-based wire ActionButton slot (1.12 MultiBar).
///
/// `0..12` main (wire 0–11), `12..24` 主上 (wire 60–71).
/// Left `24..42` (6×3): wire 36–53 (MultiBarLeft 36–47, then BottomRight 48–53).
/// Right `42..60` (6×3): wire 24–35 (MultiBarRight), then BottomRight 54–59.
/// Stance pages (wire 72–119) and main page 2 (12–23) stay unused.
pub fn action_ui_to_wire(ui: u32) -> u8 {
    match ui {
        0..=11 => ui as u8,
        12..=23 => (60 + (ui - 12)) as u8,
        24..=41 => (36 + (ui - 24)) as u8,
        42..=53 => (24 + (ui - 42)) as u8,
        54..=59 => (54 + (ui - 54)) as u8,
        _ => 0,
    }
}

/// Stable hit ids (keep dense for match arms).
pub mod id {
    use crate::quad::HitId;

    pub const ESC_RESUME: HitId = HitId(1);
    pub const ESC_OPTIONS: HitId = HitId(2);
    pub const ESC_KEYBIND: HitId = HitId(3);
    pub const ESC_LOGOUT: HitId = HitId(4);
    pub const ESC_QUIT: HitId = HitId(5);
    pub const ESC_RESTART: HitId = HitId(6);
    pub const TOGGLE_BAGS: HitId = HitId(10);
    pub const TOGGLE_SPELLBOOK: HitId = HitId(11);
    pub const TOGGLE_CHARACTER: HitId = HitId(12);
    pub const TOGGLE_TALENTS: HitId = HitId(13);
    pub const TOGGLE_MAP: HitId = HitId(14);
    pub const TOGGLE_MENU: HitId = HitId(15);
    pub const TOGGLE_SKILLS: HitId = HitId(16);
    /// Open / close the bank anywhere (self as banker).
    pub const CMD_BANK: HitId = HitId(17);
    /// Standalone reputation panel (R / TOGGLECHARACTER1).
    pub const TOGGLE_REPUTATION: HitId = HitId(18);
    /// Visible reputation rows (`list_offset` + j); +j indexes painted faces.
    pub const REP_ROW_BASE: HitId = HitId(1650);
    pub const REP_ROW_COUNT: u32 = 24;
    pub const CMD_TELEPORT: HitId = HitId(20);
    pub const CMD_ITEMS: HitId = HitId(21);
    pub const CMD_COMPANIONS: HitId = HitId(22);
    pub const CMD_GM: HitId = HitId(23);
    pub const CMD_BOTS: HitId = HitId(24);
    pub const CMD_FARM: HitId = HitId(25);
    pub const CMD_DUNGEON: HitId = HitId(26);
    pub const CMD_ACHIEVE: HitId = HitId(27);
    /// Stop button on the farm top bar.
    pub const FARM_STOP: HitId = HitId(28);
    /// Minimap-left dungeon boss progress chip.
    pub const DUNGEON_PROGRESS: HitId = HitId(29);
    pub const PANEL_CLOSE: HitId = HitId(30);
    /// Title-bar drag handle (resolve panel via [`UiState::drag_bars`]).
    pub const PANEL_DRAG: HitId = HitId(31);
    /// Full panel plate — blocks clicks from falling through to a covered panel / the world.
    pub const PANEL_BODY: HitId = HitId(32);
    /// Minimap-left Find Herbs toggle.
    pub const TRACK_HERBS: HitId = HitId(33);
    /// Minimap-left Find Minerals toggle.
    pub const TRACK_MINERALS: HitId = HitId(34);
    /// Thin XP strip above 主上 (hover tip only).
    pub const XP_BAR: HitId = HitId(35);
    pub const OPT_VOL_DOWN: HitId = HitId(42);
    pub const OPT_VOL_UP: HitId = HitId(43);
    pub const OPT_MUSIC_DOWN: HitId = HitId(44);
    pub const OPT_MUSIC_UP: HitId = HitId(45);
    pub const OPT_SOUND_DOWN: HitId = HitId(46);
    pub const OPT_SOUND_UP: HitId = HitId(47);
    pub const OPT_SPELL_TIPS: HitId = HitId(49);
    pub const OPT_TARGET_OVERHEAD: HitId = HitId(50);
    pub const OPT_LOOT_FX: HitId = HitId(51);
    pub const ACTION_BASE: HitId = HitId(100);
    /// Main + 主上 + left + right (see [`crate::action_ui_to_wire`]).
    pub const ACTION_SLOT_COUNT: u32 = 60;
    pub const UNIT_PLAYER: HitId = HitId(1050);
    pub const UNIT_TARGET: HitId = HitId(1051);
    pub const UNIT_PET: HitId = HitId(1052);
    pub const UNIT_PARTY_BASE: HitId = HitId(1053);
    /// `targettarget` unit frame.
    pub const UNIT_TARGETTARGET: HitId = HitId(1057);
    /// `party1target`…`party4target` (4 slots).
    pub const UNIT_PARTY_TARGET_BASE: HitId = HitId(1058);
    /// Paperdoll primary + armor rows (6): strength…spirit, armor.
    pub const CHAR_STAT_BASE: HitId = HitId(1090);
    pub const CHAR_STAT_COUNT: u32 = 6;
    /// Paperdoll 3D well (drag to rotate).
    pub const CHAR_MODEL: HitId = HitId(1099);
    pub const EQUIP_BASE: HitId = HitId(1100);
    /// Observe panel 3D well (drag to rotate; same facing as [`CHAR_MODEL`]).
    pub const INSPECT_MODEL: HitId = HitId(1119);
    /// Observe paperdoll slots (hover tips only; not unequippable).
    pub const INSPECT_EQUIP_BASE: HitId = HitId(1120);
    pub const AURA_BASE: HitId = HitId(1200);
    pub const BAG_BASE: HitId = HitId(200);
    /// Flat backpack + bags (up to ~192 slots).
    pub const BAG_SLOT_COUNT: u32 = 192;
    /// Bag category filters under the title (5 tabs).
    pub const BAG_FILTER_BASE: HitId = HitId(392);
    pub const LOOT_BASE: HitId = HitId(1550);
    pub const MERCHANT_BASE: HitId = HitId(400);
    pub const TRAINER_BASE: HitId = HitId(500);
    pub const GOSSIP_BASE: HitId = HitId(600);
    /// Vault (24) + up to six bank bags (≤36 each). Lives above loot, below product hits.
    pub const BANK_BASE: HitId = HitId(1700);
    pub const BANK_SLOT_COUNT: u32 = 240;
    /// Equipped bag faces (4) then bank bag faces (6); sits between bank grid and product hits.
    pub const BAG_FACE_BASE: HitId = HitId(1940);
    pub const BAG_FACE_COUNT: u32 = 4;
    pub const BANK_BAG_FACE_BASE: HitId = HitId(1944);
    pub const BANK_BAG_FACE_COUNT: u32 = 6;
    /// Craft 「制造」 buttons (48). Kept clear of glue look dials (760+) and CRAFT_ALL.
    pub const CRAFT_BASE: HitId = HitId(1350);
    pub const BAG_SORT: HitId = HitId(984);
    pub const BANK_SORT: HitId = HitId(985);
    /// Bags title-bar: open the bank.
    pub const BAG_BANK: HitId = HitId(986);
    /// Craft / tradeskill title pager (not shared with spellbook [`LIST_PREV`]/[`LIST_NEXT`]).
    pub const CRAFT_PREV: HitId = HitId(987);
    pub const CRAFT_NEXT: HitId = HitId(988);
    /// Craft title「材料齐备」filter (left of the pager).
    pub const CRAFT_HAVE_MATS: HitId = HitId(989);
    /// Trainer title「只显示可学」filter (left of the pager).
    pub const TRAINER_ONLY_LEARNABLE: HitId = HitId(990);
    /// Per-row craft qty steppers (48 each; past spellbook cast hits).
    pub const CRAFT_QTY_DOWN_BASE: HitId = HitId(3032);
    pub const CRAFT_QTY_UP_BASE: HitId = HitId(3080);
    /// Recipe body (icon + name + reagents) for product hover tips (48).
    pub const CRAFT_ROW_BASE: HitId = HitId(3128);
    /// 「全部」per row (48). Kept with the other craft-row hits — not under
    /// [`AURA_BASE`] (1200..1328), which used to swallow these clicks as CancelAura.
    pub const CRAFT_ALL_BASE: HitId = HitId(3176);
    pub const KEYBIND_ROW_BASE: HitId = HitId(1400);
    pub const GLUE_ENTER: HitId = HitId(700);
    pub const GLUE_BACK: HitId = HitId(701);
    pub const GLUE_DELETE: HitId = HitId(702);
    pub const GLUE_CREATE: HitId = HitId(703);
    pub const GLUE_CREATE_OK: HitId = HitId(704);
    pub const GLUE_NAME: HitId = HitId(705);
    pub const GLUE_SEX_M: HitId = HitId(706);
    pub const GLUE_SEX_F: HitId = HitId(707);
    /// Glue ModelFFX booth (drag to rotate).
    pub const GLUE_MODEL: HitId = HitId(708);
    pub const GLUE_FACTION_A: HitId = HitId(709);
    pub const GLUE_RACE_BASE: HitId = HitId(710);
    /// Horde faction hit (after race range 710..725).
    pub const GLUE_FACTION_H: HitId = HitId(726);
    pub const GLUE_CLASS_BASE: HitId = HitId(730);
    /// Create look dials: skin/face/hair/color/facial × (prev, next).
    pub const GLUE_LOOK_BASE: HitId = HitId(760);
    pub const GLUE_CHAR_BASE: HitId = HitId(800);
    pub const TALENT_TAB_BASE: HitId = HitId(900);
    pub const TALENT_NODE_BASE: HitId = HitId(920);
    pub const LIST_PREV: HitId = HitId(980);
    pub const LIST_NEXT: HitId = HitId(981);
    pub const COMP_TAB_PET: HitId = HitId(982);
    pub const COMP_TAB_MOUNT: HitId = HitId(983);
    /// Exclusive modal buttons (StaticPopup stand-in).
    pub const MODAL_ACCEPT: HitId = HitId(1500);
    pub const MODAL_DECLINE: HitId = HitId(1501);
    pub const MODAL_ALT: HitId = HitId(1502);
    /// Full-screen scrim under the dialog (blocks world clicks).
    pub const MODAL_SCRIM: HitId = HitId(1503);
    /// Unit context-menu rows (classic UnitPopup).
    pub const UNIT_MENU_INSPECT: HitId = HitId(1510);
    pub const SKILLS_PREV: HitId = HitId(1511);
    pub const SKILLS_NEXT: HitId = HitId(1512);
    pub const UNIT_MENU_INVITE: HitId = HitId(1513);
    pub const UNIT_MENU_FOLLOW: HitId = HitId(1514);
    pub const UNIT_MENU_RESET: HitId = HitId(1515);
    pub const UNIT_MENU_CANCEL: HitId = HitId(1516);
    pub const TALENT_SCROLL_UP: HitId = HitId(1517);
    pub const TALENT_SCROLL_DOWN: HitId = HitId(1518);
    /// Player right-click menu: bots fill/dismiss (两人 / 三人 / 解散).
    /// Sits between [`LOOT_BASE`] (1550+64) and [`BANK_BASE`] (1700).
    pub const UNIT_MENU_BOTS_FILL2: HitId = HitId(1620);
    pub const UNIT_MENU_BOTS_FILL3: HitId = HitId(1621);
    pub const UNIT_MENU_BOTS_DISMISS: HitId = HitId(1622);
    /// New-spell toast icon (drag onto the action bar); +i indexes snap.new_spells.
    pub const NEW_SPELL_ICON_BASE: HitId = HitId(1630);
    /// New-spell toast close button (X); +i indexes snap.new_spells.
    pub const NEW_SPELL_X_BASE: HitId = HitId(1640);
    /// Top-center farm dropdown trigger (toggles `farm_open`).
    pub const FARM_DROPDOWN: HitId = HitId(1623);
    /// Talent tree canvas (wheel + hover for ▲ ▼).
    pub const TALENT_CANVAS: HitId = HitId(1540);
    pub const CHAT_BOX: HitId = HitId(1519);
    pub const SPELL_TAB_BASE: HitId = HitId(1520);
    /// Bottom-left message log body (wheel + hover for scroll arrows).
    pub const MESSAGE_LOG: HitId = HitId(1497);
    pub const LOG_SCROLL_UP: HitId = HitId(1498);
    pub const LOG_SCROLL_DOWN: HitId = HitId(1499);
}

#[cfg(test)]
mod tests {
    use super::action_ui_to_wire;

    #[test]
    fn side_bars_18_do_not_share_wire_slots() {
        let mut seen = [false; 72];
        for ui in 0..60u32 {
            let w = usize::from(action_ui_to_wire(ui));
            assert!(w < 72, "ui {ui} -> wire {w}");
            assert!(!seen[w], "ui {ui} collides on wire {w}");
            seen[w] = true;
        }
        assert_eq!(action_ui_to_wire(0), 0);
        assert_eq!(action_ui_to_wire(11), 11);
        assert_eq!(action_ui_to_wire(12), 60);
        assert_eq!(action_ui_to_wire(23), 71);
        assert_eq!(action_ui_to_wire(24), 36);
        assert_eq!(action_ui_to_wire(41), 53);
        assert_eq!(action_ui_to_wire(42), 24);
        assert_eq!(action_ui_to_wire(53), 35);
        assert_eq!(action_ui_to_wire(54), 54);
        assert_eq!(action_ui_to_wire(59), 59);
        assert!(!seen[12] && !seen[23], "main page 2 stays free");
    }
}
