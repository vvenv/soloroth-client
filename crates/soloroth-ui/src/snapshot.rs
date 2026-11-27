//! Per-frame game facts the host fills from Bevy resources (no Lua).

use crate::quad::Rect;

/// Buff/debuff icon on a unit frame (host fills).
#[derive(Clone, Debug, Default)]
pub struct AuraSnap {
    pub icon: Option<String>,
    pub name: String,
    /// Helpful vs harmful — border colour in HUD.
    pub helpful: bool,
    /// Spell id for cancel / tooltip.
    pub spell_id: u32,
}

/// Unit vitals for a frame.
#[derive(Clone, Debug, Default)]
pub struct UnitSnap {
    pub name: String,
    pub level: u8,
    /// 1.12 class id (1 warrior … 11 druid); 0 if unknown.
    pub class_id: u8,
    /// 1.12 race id; 0 if unknown.
    pub race_id: u8,
    pub health: f32,
    pub health_max: f32,
    pub power: f32,
    pub power_max: f32,
    /// 0 mana, 1 rage, 2 focus, 3 energy, 4 happiness.
    pub power_type: u8,
    pub exists: bool,
    /// Up to 8 shown under the frame (helpful first in HUD paint).
    pub auras: Vec<AuraSnap>,
    pub guid: u64,
    /// Token for [`crate::input::Action::SelectUnit`].
    pub select_token: String,
}

/// One action-button face.
#[derive(Clone, Debug, Default)]
pub struct ActionSlot {
    /// Extensionless `Interface\Icons\…` path.
    pub icon: Option<String>,
    pub name: String,
    pub usable: bool,
    /// Out of mana / rage / energy — blue-ish tint on the bar.
    pub oom: bool,
    /// `Some(false)` → red border (not in range); `None` → no range hint.
    pub in_range: Option<bool>,
    pub cooldown: f32,
    /// True while the slot is held (mouse / key) — pressed highlight.
    pub pressed: bool,
}

/// Bag / container slot (backpack or equipped bag).
#[derive(Clone, Debug, Default)]
pub struct BagSlot {
    pub icon: Option<String>,
    pub count: u32,
    pub name: String,
    /// Instance guid (0 when empty); host uses it to run the real item-use fork.
    pub guid: u64,
    /// Item template entry (0 when empty); host builds rich tooltips from it.
    pub entry: u32,
    /// Wire `bag_index` for `UseItem` / `AutoEquipItem` (255 = player inventory).
    pub wire_bag: u8,
    /// Wire slot inside that bag.
    pub wire_slot: u8,
    pub empty: bool,
    /// ItemTemplate class (1.12).
    pub class: u8,
    /// ItemTemplate quality (0 grey).
    pub quality: u8,
}

/// One equipped bag's face (inv slots 19–22) plus its inner slots.
#[derive(Clone, Debug, Default)]
pub struct BagPage {
    /// Short label ("背包" / "包1").
    pub title: String,
    pub icon: Option<String>,
    pub slots: Vec<BagSlot>,
}

/// A line in the message log.
#[derive(Clone, Debug)]
pub struct LogLine {
    pub text: String,
}

/// Loot / merchant / spellbook row.
#[derive(Clone, Debug, Default)]
pub struct ItemRow {
    pub name: String,
    pub icon: Option<String>,
    pub price: u32,
    /// Spell id when this row is a castable spellbook entry.
    pub spell_id: u32,
    /// Secondary line (spell description in spellbook, …).
    pub detail: String,
}

/// Tradeskill recipe row while the craft window is open.
#[derive(Clone, Debug, Default)]
pub struct CraftRow {
    pub name: String,
    pub icon: Option<String>,
    pub spell_id: u32,
    pub available: bool,
    pub reagents: String,
}

/// Character panel skill line (weapon / defense / …).
#[derive(Clone, Debug, Default)]
pub struct SkillSnap {
    pub name: String,
    pub value: i32,
    pub max: i32,
    pub category: String,
}

/// One row in the keybind settings panel.
#[derive(Clone, Debug, Default)]
pub struct KeybindSnap {
    pub command: String,
    pub keys: String,
}

/// One talent tab (tree).
#[derive(Clone, Debug, Default)]
pub struct TalentTabSnap {
    pub name: String,
    pub icon: Option<String>,
    pub spent: u32,
}

/// One talent node on the open tab.
#[derive(Clone, Debug, Default)]
pub struct TalentNodeSnap {
    pub talent_id: u32,
    pub name: String,
    pub icon: Option<String>,
    /// 1-based tier / column (Talent.dbc row/col + 1).
    pub tier: u32,
    pub column: u32,
    pub rank: u32,
    pub max_rank: u32,
    pub learnable: bool,
    pub detail: String,
}

/// Character on the select screen.
#[derive(Clone, Debug, Default)]
pub struct CharRow {
    pub name: String,
    pub level: u8,
    pub class_name: String,
    pub zone: String,
}

/// Race option on the create screen.
#[derive(Clone, Debug, Default)]
pub struct CreateRaceSnap {
    pub id: u8,
    pub name: String,
}

/// Class option for the selected race.
#[derive(Clone, Debug, Default)]
pub struct CreateClassSnap {
    pub id: u8,
    pub name: String,
}

/// Product options the native panel can toggle.
#[derive(Clone, Debug, Default)]
pub struct OptionsSnap {
    pub autoloot: bool,
    pub loot_spam: bool,
    pub master_volume: f32,
    pub music_volume: f32,
    pub sound_volume: f32,
    pub combat_damage: bool,
    pub player_guild_name: bool,
}

/// Solo farm / grind top-bar status (from `[solo] farm=` chat + local tallies).
#[derive(Clone, Debug, Default)]
pub struct FarmSnap {
    pub active: bool,
    /// Chinese mode label (打怪 / 钓鱼 / …).
    pub mode: String,
    pub radius: u32,
    pub elapsed_secs: u32,
    pub kills: u32,
    /// Copper gained since the run started (may be negative if spent).
    pub copper_delta: i64,
}

/// Achievement panel + toast feed (from SoloAch addon).
#[derive(Clone, Debug, Default)]
pub struct AchSnap {
    /// Earned achievement ids.
    pub earned: Vec<u32>,
    /// Criteria id → counter (incomplete only).
    pub progress: Vec<(u32, u32)>,
    /// Achievement id → current progress for list rows (unearned).
    pub row_progress: Vec<(u32, u32)>,
    /// Titles to flash at the top of the screen this frame (host drains queue).
    pub toasts: Vec<String>,
}

/// One boss in the current dungeon wing.
#[derive(Clone, Debug, Default)]
pub struct DungeonBossSnap {
    pub down: bool,
    pub name: String,
    pub x: Option<f32>,
    pub y: Option<f32>,
}

/// One zone row on the native world map.
#[derive(Clone, Debug, Default)]
pub struct MapZoneSnap {
    pub name: String,
    pub map_id: u32,
    pub x: f32,
    pub y: f32,
    /// `WorldMapArea` loc rect `(left, right, top, bottom)` for UV→world.
    pub loc_rect: (f32, f32, f32, f32),
    /// `Interface\WorldMap\<map_file>\` art folder stem.
    pub map_file: String,
}

/// Customization dial maxima for the selected race/sex on the create screen.
#[derive(Clone, Debug, Default)]
pub struct CreateLookSnap {
    pub skin: u8,
    pub face: u8,
    pub hair_style: u8,
    pub hair_color: u8,
    pub facial_hair: u8,
}

/// One paperdoll equipment slot (0 head … 18 tabard).
#[derive(Clone, Debug, Default)]
pub struct EquipSlotSnap {
    pub label: &'static str,
    pub icon: Option<String>,
    pub name: String,
    pub quality: u8,
    pub empty: bool,
    /// Item template entry (0 when empty).
    pub entry: u32,
}

/// Main character stats for the C panel.
#[derive(Clone, Debug, Default)]
pub struct CharStatsSnap {
    pub strength: i32,
    pub agility: i32,
    pub stamina: i32,
    pub intellect: i32,
    pub spirit: i32,
    pub armor: i32,
}

/// Current-instance dungeon progress (from SoloDun addon).
#[derive(Clone, Debug, Default)]
pub struct DungeonSnap {
    pub active: bool,
    pub wing_name: String,
    pub clears: u32,
    pub bosses: Vec<DungeonBossSnap>,
    pub player_x: f32,
    pub player_y: f32,
}

/// Which exclusive dialog is showing (native StaticPopup stand-in).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmKind {
    LootBind { row: u32 },
    EquipBind { index: u32 },
    AutoEquipBind { index: u32 },
    UseBind,
    PartyInvite,
    DeathRelease,
    DeathResurrect,
    DeathRecover,
    DeathXpLoss,
}

/// One exclusive confirm / death / invite dialog.
#[derive(Clone, Debug)]
pub struct ConfirmDialogSnap {
    pub kind: ConfirmKind,
    pub title: String,
    pub body: String,
    pub ok: String,
    /// Decline / cancel; `None` when the dialog cannot be dismissed (death release).
    pub cancel: Option<String>,
    /// Optional third button (soulstone / self-res).
    pub alt: Option<String>,
    pub icon: Option<String>,
}

/// Inspect / observe another player's paperdoll (no honor).
#[derive(Clone, Debug, Default)]
pub struct InspectSnap {
    pub name: String,
    pub level: u8,
    pub class_name: String,
    pub guid: u64,
    pub equipment: Vec<EquipSlotSnap>,
}

/// Everything native UI needs this frame.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub screen_w: f32,
    pub screen_h: f32,
    pub player: UnitSnap,
    /// Equipped slots 0..18 (head…tabard); empty when unknown.
    pub equipment: Vec<EquipSlotSnap>,
    pub char_stats: CharStatsSnap,
    pub skills: Vec<SkillSnap>,
    pub target: UnitSnap,
    pub pet: UnitSnap,
    pub party: Vec<UnitSnap>,
    pub xp: f32,
    pub xp_max: f32,
    pub cast_name: Option<String>,
    pub cast_frac: f32,
    pub actions: Vec<ActionSlot>,
    /// Flat backpack (page 0); kept for strip free/used counts.
    pub bag: Vec<BagSlot>,
    /// Backpack + equipped bags as switchable pages.
    pub bag_pages: Vec<BagPage>,
    /// Bank vault slots (24) while the bank window is open.
    pub bank: Vec<BagSlot>,
    /// Open tradeskill / craft recipe rows.
    pub craft: Vec<CraftRow>,
    pub craft_title: String,
    /// Free bag slots (all bags the product counts).
    pub bag_free: u32,
    pub bag_used: u32,
    pub bag_max: u32,
    /// Local clock `HH:MM`.
    pub clock: String,
    pub log: Vec<LogLine>,
    pub loot: Vec<ItemRow>,
    pub merchant: Vec<ItemRow>,
    pub trainer: Vec<ItemRow>,
    pub spells: Vec<ItemRow>,
    /// Legacy line list (unused once talent_nodes are filled).
    pub talents: Vec<String>,
    pub talent_tabs: Vec<TalentTabSnap>,
    pub talent_nodes: Vec<TalentNodeSnap>,
    pub talent_points: u32,
    /// Gossip greeting text (may be empty while pending).
    pub gossip_text: String,
    /// Gossip option labels (clickable).
    pub gossip: Vec<String>,
    pub tooltip: Option<String>,
    pub farm: FarmSnap,
    pub achievements: AchSnap,
    pub dungeon: DungeonSnap,
    pub chars: Vec<CharRow>,
    pub selected_char: usize,
    pub create_races: Vec<CreateRaceSnap>,
    pub create_classes: Vec<CreateClassSnap>,
    /// Max indices (inclusive count) for create look dials; 0 = unknown.
    pub create_look: CreateLookSnap,
    /// Copper.
    pub gold: u32,
    pub zone: String,
    pub subzone: String,
    /// Wow map id.
    pub map_id: u32,
    /// Player position in wow XY (yards).
    pub pos_x: f32,
    pub pos_y: f32,
    pub pos_z: f32,
    /// World-map continents (name) for the native M panel.
    pub map_continents: Vec<String>,
    /// Continent art stem + loc rect for the selected continent tab.
    pub map_continent_file: String,
    pub map_continent_rect: (f32, f32, f32, f32),
    /// Zones for the selected continent: (name, map_id, center_x, center_y).
    pub map_zones: Vec<MapZoneSnap>,
    pub minimap_rect: Option<Rect>,
    pub options: OptionsSnap,
    pub keybinds: Vec<KeybindSnap>,
    /// Spell ids the player knows (companions / mounts filter).
    pub companion_known: Vec<u32>,
    /// Exclusive modal (bind confirm, death, party invite, …).
    pub modal: Option<ConfirmDialogSnap>,
    /// Target player inspect faces while the observe panel is open.
    pub inspect: Option<InspectSnap>,
}
