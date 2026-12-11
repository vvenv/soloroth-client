//! Solo product catalogs and hit-id ranges for feature panels.

pub mod achievements_data;
pub mod atlas_loot;
pub mod atlas_maps;
pub mod data;
pub mod items_catalog;
pub mod tele_catalog;

pub use achievements_data::{AchCat, AchCrit, AchRow, ACH_CATS, ACH_LEVEL, ACH_ROWS};
pub use atlas_loot::{loot_for_line, AtlasDrop};
pub use atlas_maps::{atlas_by_key, atlas_for_dungeon_zh, AtlasLine, AtlasMap, ATLAS_MAPS};
pub use data::*;
pub use items_catalog::{CatalogItem, FilterOption, ItemFilter, UsableMe};

/// Hit id bases for clickable product rows (keep clear of `state::id`).
pub mod hit {
    use crate::quad::HitId;

    pub const BOTS: HitId = HitId(2000);
    pub const FARM: HitId = HitId(2020);
    pub const GM: HitId = HitId(2040);
    /// Six always-visible GM quick actions on the right edge.
    pub const GM_QUICK: HitId = HitId(2080);
    /// On/off command payloads for the four quick toggles (four on, then four off).
    pub const GM_QUICK_CMD: HitId = HitId(2090);
    pub const DUNGEON_GO: HitId = HitId(2100);
    pub const DUNGEON_RESET: HitId = HitId(2200);
    pub const DUNGEON_TAB_LIST: HitId = HitId(2290);
    pub const DUNGEON_TAB_MAP: HitId = HitId(2291);
    /// Map-tab legend line / boss row (up to 64).
    pub const ATLAS_LINE_BASE: HitId = HitId(2560);
    /// Return from boss loot list to legend.
    pub const ATLAS_LOOT_BACK: HitId = HitId(2559);
    /// Legacy curated list (unused when tele_catalog search is active).
    pub const TELE: HitId = HitId(2300);
    /// Search result rows (up to 32 visible).
    pub const TELE_RESULT: HitId = HitId(2330);
    pub const TELE_SEARCH: HitId = HitId(2362);
    pub const TELE_CLEAR: HitId = HitId(2363);
    pub const TELE_FAV_ONLY: HitId = HitId(2364);
    pub const TELE_COORDS: HitId = HitId(2365);
    pub const TELE_GO_COORDS: HitId = HitId(2366);
    pub const TELE_BACK: HitId = HitId(2367);
    pub const MAP_CONT_BASE: HitId = HitId(2370);
    pub const MAP_ZONE_BASE: HitId = HitId(2380);
    /// World-map canvas click (UV tele).
    pub const MAP_CANVAS: HitId = HitId(2481);
    pub const MAP_ZOOM_OUT: HitId = HitId(2482);
    /// Map context menu: teleport to click UV.
    pub const MAP_MENU_TELE: HitId = HitId(2483);
    pub const MAP_MENU_ZOOM: HitId = HitId(2485);
    /// Minimap tile: left-click converts the click to a current-map `.go xy`.
    pub const MAP_MINIMAP: HitId = HitId(2486);
    /// Dungeon atlas: select map for dungeon list row / legend scroll.
    pub const ATLAS_SELECT_BASE: HitId = HitId(2490);
    /// Curated quick gifts (legacy `ITEMS` const).
    pub const ITEM: HitId = HitId(2500);
    /// Search result rows (up to 32 visible).
    pub const ITEM_RESULT: HitId = HitId(2520);
    pub const ITEM_SEARCH: HitId = HitId(2552);
    pub const ITEM_USABLE: HitId = HitId(2555);
    pub const ITEM_FAV_ONLY: HitId = HitId(2556);
    pub const ITEM_CLEAR: HitId = HitId(2557);
    pub const ITEM_FILTER_QUALITY: HitId = HitId(2624);
    pub const ITEM_FILTER_CLASS: HitId = HitId(2625);
    pub const ITEM_FILTER_SUBCLASS: HitId = HitId(2626);
    pub const ITEM_FILTER_SLOT: HitId = HitId(2627);
    /// Rows of the currently open item-filter dropdown (up to 32).
    pub const ITEM_FILTER_OPTION: HitId = HitId(2640);
    pub const COMP: HitId = HitId(2700);
    pub const ACH_CAT_BASE: HitId = HitId(2910);
    /// Visible achievement list cells (up to 16).
    pub const ACH_ROW_BASE: HitId = HitId(2926);
    pub const SPELL_CAST: HitId = HitId(3000);
}
