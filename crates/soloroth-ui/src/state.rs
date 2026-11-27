//! Which panels are open and ephemeral UI state.

use serde::{Deserialize, Serialize};

use crate::quad::HitId;

/// Minimal drag payload for bag / spell / equip moves (host completes wire).
#[derive(Clone, Debug)]
pub enum DragPayload {
    Bag { page: usize, index: u32 },
    Spell(u32),
    Equip(u8),
}

/// Persistable layout seats (pixel offsets; grid cells can follow later).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LayoutStore {
    pub version: u32,
    /// Optional panel id → (dx, dy) nudge from the baked default seat.
    #[serde(default)]
    pub offsets: Vec<(String, f32, f32)>,
}

/// Open panels / modes.
#[derive(Clone, Debug)]
pub struct UiState {
    pub bags_open: bool,
    /// Which bag page is shown: 0 = backpack, 1..=4 = equipped bags.
    pub bag_page: usize,
    pub esc_open: bool,
    pub spellbook_open: bool,
    pub character_open: bool,
    /// Inspect / observe another player.
    pub inspect_open: bool,
    /// 0 角色 / 1 技能
    pub char_tab: u8,
    /// Skills tab scroll offset (rows).
    pub skills_offset: usize,
    pub talents_open: bool,
    /// Selected talent tab index.
    pub talent_tab: usize,
    pub map_open: bool,
    pub options_open: bool,
    pub keybind_open: bool,
    pub loot_open: bool,
    pub merchant_open: bool,
    pub trainer_open: bool,
    pub gossip_open: bool,
    pub bank_open: bool,
    pub craft_open: bool,
    pub dungeon_open: bool,
    /// Dungeon panel: false = list, true = map / Atlas.
    pub dungeon_map_tab: bool,
    /// Selected Atlas map key (empty = auto from progress / first dungeon).
    pub atlas_key: String,
    /// Minimap boss-progress chip expanded.
    pub dungeon_progress_open: bool,
    pub bots_open: bool,
    pub farm_open: bool,
    pub teleport_open: bool,
    pub items_open: bool,
    pub companions_open: bool,
    pub achievements_open: bool,
    pub gm_open: bool,
    /// Scroll offset (rows) for list panels (dungeon / teleport / companions / items).
    pub list_offset: usize,
    /// Companions: false = pets, true = mounts.
    pub companion_mounts: bool,
    /// Items panel search box contents.
    pub item_query: String,
    /// Whether the items search box owns keyboard input.
    pub item_search_focus: bool,
    /// `.additem` stack count (bottom of items panel).
    pub item_count: u32,
    ///「我能用」filter.
    pub item_usable: bool,
    /// Only show favourites in the result list.
    pub item_fav_only: bool,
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
    /// Selected achievement category (top-level id).
    pub ach_cat: u32,
    /// World map continent tab index.
    pub map_continent: usize,
    /// Zoomed zone index into snap.map_zones; None = continent overview.
    pub map_zone: Option<usize>,
    /// Last canvas click UV (0..1) for MapClick action (host fills before click).
    pub map_click_uv: Option<(f32, f32)>,
    /// Canvas rect painted this frame (host UV from cursor).
    pub map_canvas_rect: Option<crate::quad::Rect>,
    /// Teleport panel: freeform `map x y z` (or `x y z` on current map).
    pub tele_coords: String,
    pub tele_coords_focus: bool,
    /// Bag panel filter: 0=all, 1=gear, 2=consumable, 3=recipe, 4=junk.
    pub bag_filter: u8,
    /// Action bar slot currently held (pressed highlight).
    pub action_pressed: Option<u32>,
    /// Keybind panel: row index awaiting the next key press.
    pub keybind_listen: Option<usize>,
    pub drag: Option<DragPayload>,
    pub hover: Option<HitId>,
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
    /// 0 male, 1 female.
    pub glue_sex: u8,
    pub glue_skin: u8,
    pub glue_face: u8,
    pub glue_hair: u8,
    pub glue_hair_color: u8,
    pub glue_facial: u8,
}

impl UiState {
    pub fn close_all_panels(&mut self) {
        self.bags_open = false;
        self.esc_open = false;
        self.spellbook_open = false;
        self.character_open = false;
        self.inspect_open = false;
        self.skills_offset = 0;
        self.talents_open = false;
        self.map_open = false;
        self.options_open = false;
        self.keybind_open = false;
        self.loot_open = false;
        self.merchant_open = false;
        self.trainer_open = false;
        self.gossip_open = false;
        self.bank_open = false;
        self.craft_open = false;
        self.dungeon_open = false;
        self.bots_open = false;
        self.farm_open = false;
        self.teleport_open = false;
        self.items_open = false;
        self.companions_open = false;
        self.achievements_open = false;
        self.gm_open = false;
        self.list_offset = 0;
        self.keybind_listen = None;
        self.item_search_focus = false;
        self.tele_search_focus = false;
        self.dungeon_map_tab = false;
        self.dungeon_progress_open = false;
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            bags_open: false,
            bag_page: 0,
            esc_open: false,
            spellbook_open: false,
            character_open: false,
            inspect_open: false,
            char_tab: 0,
            skills_offset: 0,
            talents_open: false,
            talent_tab: 0,
            map_open: false,
            options_open: false,
            keybind_open: false,
            loot_open: false,
            merchant_open: false,
            trainer_open: false,
            gossip_open: false,
            bank_open: false,
            craft_open: false,
            dungeon_open: false,
            dungeon_map_tab: false,
            atlas_key: String::new(),
            dungeon_progress_open: false,
            bots_open: false,
            farm_open: false,
            teleport_open: false,
            items_open: false,
            companions_open: false,
            achievements_open: false,
            gm_open: false,
            list_offset: 0,
            companion_mounts: false,
            item_query: String::new(),
            item_search_focus: false,
            item_count: 1,
            item_usable: true,
            item_fav_only: false,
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
            ach_cat: 1,
            map_continent: 0,
            map_zone: None,
            map_click_uv: None,
            map_canvas_rect: None,
            tele_coords: String::new(),
            tele_coords_focus: false,
            bag_filter: 0,
            action_pressed: None,
            keybind_listen: None,
            drag: None,
            hover: None,
            hover_tip: None,
            layout: LayoutStore::default(),
            glue_create: false,
            glue_selected: 0,
            glue_name: String::new(),
            glue_name_focus: false,
            glue_race_i: 0,
            glue_class_i: 0,
            glue_sex: 0,
            glue_skin: 0,
            glue_face: 0,
            glue_hair: 0,
            glue_hair_color: 0,
            glue_facial: 0,
        }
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
    pub const TOGGLE_BAGS: HitId = HitId(10);
    pub const TOGGLE_SPELLBOOK: HitId = HitId(11);
    pub const TOGGLE_CHARACTER: HitId = HitId(12);
    pub const TOGGLE_TALENTS: HitId = HitId(13);
    pub const TOGGLE_MAP: HitId = HitId(14);
    pub const TOGGLE_MENU: HitId = HitId(15);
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
    pub const OPT_AUTOLOOT: HitId = HitId(40);
    pub const OPT_LOOT_SPAM: HitId = HitId(41);
    pub const OPT_VOL_DOWN: HitId = HitId(42);
    pub const OPT_VOL_UP: HitId = HitId(43);
    pub const OPT_MUSIC_DOWN: HitId = HitId(44);
    pub const OPT_MUSIC_UP: HitId = HitId(45);
    pub const OPT_SOUND_DOWN: HitId = HitId(46);
    pub const OPT_SOUND_UP: HitId = HitId(47);
    pub const OPT_COMBAT_TEXT: HitId = HitId(48);
    pub const OPT_GUILD_NAME: HitId = HitId(49);
    pub const ACTION_BASE: HitId = HitId(100);
    pub const UNIT_PLAYER: HitId = HitId(1050);
    pub const UNIT_TARGET: HitId = HitId(1051);
    pub const UNIT_PET: HitId = HitId(1052);
    pub const UNIT_PARTY_BASE: HitId = HitId(1053);
    pub const CHAR_TAB_CHAR: HitId = HitId(1060);
    pub const CHAR_TAB_SKILLS: HitId = HitId(1061);
    pub const EQUIP_BASE: HitId = HitId(1100);
    pub const AURA_BASE: HitId = HitId(1200);
    pub const BAG_BASE: HitId = HitId(200);
    /// Bag page tabs (backpack + 4 bags).
    pub const BAG_PAGE_BASE: HitId = HitId(340);
    /// Bag category filters under the title (5 tabs).
    pub const BAG_FILTER_BASE: HitId = HitId(345);
    pub const LOOT_BASE: HitId = HitId(350);
    pub const MERCHANT_BASE: HitId = HitId(400);
    pub const TRAINER_BASE: HitId = HitId(500);
    pub const GOSSIP_BASE: HitId = HitId(600);
    pub const BANK_BASE: HitId = HitId(650);
    pub const CRAFT_BASE: HitId = HitId(750);
    pub const BAG_SORT: HitId = HitId(984);
    pub const BANK_SORT: HitId = HitId(985);
    pub const CRAFT_ALL_BASE: HitId = HitId(1300);
    pub const KEYBIND_ROW_BASE: HitId = HitId(1400);
    pub const GLUE_ENTER: HitId = HitId(700);
    pub const GLUE_BACK: HitId = HitId(701);
    pub const GLUE_DELETE: HitId = HitId(702);
    pub const GLUE_CREATE: HitId = HitId(703);
    pub const GLUE_CREATE_OK: HitId = HitId(704);
    pub const GLUE_NAME: HitId = HitId(705);
    pub const GLUE_SEX_M: HitId = HitId(706);
    pub const GLUE_SEX_F: HitId = HitId(707);
    pub const GLUE_RACE_BASE: HitId = HitId(710);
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
    /// 「观察」on the target unit frame.
    pub const TARGET_INSPECT: HitId = HitId(1510);
    pub const SKILLS_PREV: HitId = HitId(1511);
    pub const SKILLS_NEXT: HitId = HitId(1512);
}
