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
    /// Stack count (≥1); HUD shows a corner digit when > 1.
    pub stacks: u8,
    /// Remaining time as 0..1 of total (0 = unknown / permanent).
    pub remaining_frac: f32,
    /// Whole seconds left when the host has a duration stamp (`None` = permanent / unknown).
    pub remaining_secs: Option<u32>,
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
    /// `UNIT_FLAG_IN_COMBAT` — red-ish frame border while fighting.
    pub in_combat: bool,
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
    /// Bag / charge total for consumable items, or first-reagent stack for reagent spells.
    pub count: u32,
    /// Paint `count` in the corner — consumable items (1.12 `IsConsumableAction`) or
    /// product reagent spells (e.g. Slow Fall → Light Feather).
    pub show_count: bool,
    /// Bound spell id (0 when empty / pure item / unbound macro) — hover tip expand.
    pub spell_id: u32,
    /// Item template entry for item actions (0 otherwise).
    pub item_entry: u32,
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
    /// True when level / class / race / profession skill (etc.) blocks use — red icon tint.
    pub unusable: bool,
}

/// One equipped bag's face (inv slots 19–22) plus its inner slots.
#[derive(Clone, Debug, Default)]
pub struct BagPage {
    /// Short label ("背包" / "包1").
    pub title: String,
    pub icon: Option<String>,
    pub slots: Vec<BagSlot>,
}

/// Equipped / bank bag button (wire 19–22 or 63–68): install, remove, replace.
#[derive(Clone, Debug, Default)]
pub struct BagFaceSnap {
    pub icon: Option<String>,
    pub name: String,
    pub guid: u64,
    pub entry: u32,
    pub quality: u8,
    pub empty: bool,
    /// Player-array wire slot (19–22 equipped, 63–68 bank bags).
    pub wire_slot: u8,
    /// Bank only: false until the slot is bought.
    pub purchased: bool,
    /// Copper to buy this bank slot (only the next purchasable face).
    pub buy_cost: u32,
    /// Inner capacity when a bag is installed (`CONTAINER_FIELD_NUM_SLOTS`).
    pub num_slots: u32,
}

/// A line in the message log.
#[derive(Clone, Debug)]
pub struct LogLine {
    pub text: String,
    /// Rows this text wraps into at the log's text width, measured by the host's real
    /// text engine. 1 = single row; the HUD paints `wrap_rows` stacked rects.
    pub wrap_rows: usize,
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

/// Recipe skill-up band (1.12 `TradeSkillTypeColor` / `CraftTypeColor`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum CraftDifficulty {
    /// Orange — near-certain skill-up (`optimal`).
    Optimal,
    /// Yellow (`medium`).
    Medium,
    /// Green (`easy`).
    Easy,
    /// Gray — no skill-up (`trivial`).
    #[default]
    Trivial,
}

/// One recipe reagent for the craft list (`have` from bags; paint red when short).
#[derive(Clone, Debug, Default)]
pub struct CraftReagent {
    pub name: String,
    /// How many this recipe consumes.
    pub need: u32,
    /// How many the player's bags hold.
    pub have: u32,
}

impl CraftReagent {
    /// True when bags hold fewer than this recipe needs.
    pub fn short(&self) -> bool {
        self.have < self.need
    }

    /// List label (`铜锭×4`).
    pub fn label(&self) -> String {
        format!("{}×{}", self.name, self.need)
    }
}

/// Tradeskill recipe row while the craft window is open.
#[derive(Clone, Debug, Default)]
pub struct CraftRow {
    pub name: String,
    pub icon: Option<String>,
    pub spell_id: u32,
    /// Created item entry (`EffectItemType`); 0 for pure enchant / learn recipes.
    pub product_entry: u32,
    pub available: bool,
    /// Max crafts from bag reagents (`have / need` min); 0 when none / no reagents.
    pub num_available: u32,
    /// Reagents in display order; each paints red only when that item is short.
    pub reagents: Vec<CraftReagent>,
    /// Skill-up chance band; paints the recipe name orange / yellow / green / gray.
    pub difficulty: CraftDifficulty,
}

/// Character panel skill line (weapon / defense / …).
#[derive(Clone, Debug, Default)]
pub struct SkillSnap {
    pub name: String,
    pub value: i32,
    pub max: i32,
    pub category: String,
}

/// One row in the reputation panel (header or faction standing).
#[derive(Clone, Debug, Default)]
pub struct RepSnap {
    /// Section header (Alliance / Horde / …); no bar.
    pub is_header: bool,
    pub name: String,
    /// Stock `standingID` 1..=8 (Hated…Exalted); 0 for headers.
    pub standing_id: u8,
    /// Localized rank label (友善 / Friendly / …); empty for headers.
    pub rank_label: String,
    /// Progress within the current rank (`standing - barMin`).
    pub value: i32,
    /// Rank width (`barMax - barMin`).
    pub max: i32,
    /// Faction description for the hover tip; often empty.
    pub description: String,
    /// At-war flag (Hostile or toggled).
    pub at_war: bool,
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
    /// Red requirement lines (prereq / tier / required spell), joined with ` · `.
    pub detail: String,
    /// Spell id of rank `max(1, rank)` — tooltip description source.
    pub display_spell: u32,
    /// Next rank's spell id when `0 < rank < max_rank`, else 0.
    pub next_spell: u32,
    /// Prerequisite talent seats (1-based tier, column) for branch arrows.
    pub prereqs: Vec<(u32, u32)>,
}

/// One spellbook skill-line tab.
#[derive(Clone, Debug, Default)]
pub struct SpellTabSnap {
    pub name: String,
    pub icon: Option<String>,
    /// Index into [`Snapshot::spells`] where this tab starts.
    pub offset: usize,
    pub count: usize,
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
    /// ChrRaces fileString (`Human`, `NightElf`, `Scourge`, …) for the create atlas.
    pub file: String,
    /// `FactionGroup` InternalName (`Alliance` / `Horde`).
    pub faction: String,
}

/// Class option for the selected race.
#[derive(Clone, Debug, Default)]
pub struct CreateClassSnap {
    pub id: u8,
    pub name: String,
    /// ChrClasses file string (`WARRIOR`, `MAGE`, …) for the create atlas.
    pub file: String,
}

/// Product options the native panel can toggle.
#[derive(Clone, Debug, Default)]
pub struct OptionsSnap {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sound_volume: f32,
    /// Action-bar / buff·debuff hover shows expanded spell (or item) description.
    pub spell_tips: bool,
    /// Hostile target's health bar above its head when in range (default on).
    pub target_overhead_hp: bool,
    /// Item / money icons arc into the bag button (default on).
    pub loot_fx: bool,
}

/// One fly-to-bag icon frame (`t` from 0 at spawn to 1 at the bag).
///
/// One snap = one loot acquisition (one `ITEM_PUSH` / money notify), never one sprite per
/// stack unit — `count` is only a badge when above 1.
#[derive(Clone, Debug)]
pub struct LootFxSnap {
    pub icon: String,
    pub quality: u8,
    /// Stack size for the badge; `1` (or money) draws no digits.
    pub count: u32,
    /// Stable lane in `-n..n` so concurrent icons fan out instead of stacking on one arc.
    pub lane: i8,
    pub t: f32,
}

/// Projected overhead health for a hostile target (host fills when in range).
#[derive(Clone, Debug, Default)]
pub struct TargetOverheadSnap {
    /// Screen centre-x of the bar (logical px, y-down).
    pub x: f32,
    /// Screen y of the name-cleared lift point; the bar is drawn above this (y-down).
    pub y: f32,
    pub health: f32,
    pub health_max: f32,
    /// Unit's reaction toward the player (`Reaction` scale). Host only fills when
    /// Hostile (≤1); kept for the red nameplate tint.
    pub reaction: u8,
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

/// One newly learned class spell flashing at the top of the screen.
///
/// Solo: skills train themselves at level-up, so the player needs to know *what*
/// they just got. The icon doubles as a drag source onto the action bar.
#[derive(Clone, Debug, Default)]
pub struct NewSpellSnap {
    pub spell_id: u32,
    pub name: String,
    /// Extensionless `Interface\Icons\…` path.
    pub icon: Option<String>,
}

/// One boss in the current dungeon wing.
#[derive(Clone, Debug, Default)]
pub struct DungeonBossSnap {
    pub down: bool,
    pub name: String,
    pub x: Option<f32>,
    pub y: Option<f32>,
}

/// Minimap-left Find Herbs / Find Minerals toggle (1.12 tracking auras 2383 / 2580).
#[derive(Clone, Debug, Default)]
pub struct TrackButtonSnap {
    /// Player knows the spell (herbalism / mining trained).
    pub known: bool,
    /// Tracking aura currently on (yellow inner border when true).
    pub active: bool,
    pub spell_id: u32,
    /// Extensionless `Interface\Icons\…` leaf (or full path).
    pub icon: Option<String>,
}

/// Named place label on a zone map (WorldMapOverlay hover name).
#[derive(Clone, Debug, Default)]
pub struct MapPlaceSnap {
    pub name: String,
    /// UV on the zone's 4×3 art (detail-frame centre).
    pub u: f32,
    pub v: f32,
}

/// One `AreaPOI` landmark on a zone (or continent) map — Brill, inns, flight points, …
#[derive(Clone, Debug, Default)]
pub struct MapLandmarkSnap {
    pub name: String,
    pub u: f32,
    pub v: f32,
    /// Cell index in `Interface\Minimap\POIIcons` (8×8).
    pub icon: u32,
}

/// Guard-directions flag (`SMSG_GOSSIP_POI`): the red flag a guard drops on the map after the
/// player picks a gossip option with an `action_poi_id` (vmangos `GossipDef::SendPointOfInterest`).
/// Lives until 8 min pass, the player arrives within 10 yd, or the next set of directions
/// overwrites it (`benilla-app::poi_marker`). Painted as a POIIcons red-flag cell on the world map
/// and already drawn on the minimap by [`benilla_app::minimap::blips`].
#[derive(Clone, Debug, Default)]
pub struct MapPoiSnap {
    /// Wow map id the flag was dropped on (`PoiMarker.continent_id`).
    pub map_id: u32,
    pub x: f32,
    pub y: f32,
    /// Hover label from the packet's `locName` (e.g. "The Bank").
    pub name: String,
    /// POIIcons cell index; every 5875-era row ships 6 (red flag).
    pub icon: u32,
}

/// Ghost corpse for map markers (`MSG_CORPSE_QUERY` display map + wow XY).
/// Painted when its UV falls on the viewed sheet (stock `GetCorpseMapPosition` / `WorldMapCorpse`).
#[derive(Clone, Debug, Default)]
pub struct MapCorpseSnap {
    /// Display map id (entrance map for an instance corpse).
    pub map_id: u32,
    pub x: f32,
    pub y: f32,
    /// Hover label (stock `CORPSE_RED`).
    pub name: String,
}

/// Zone-map fog piece (`WorldMapOverlay.dbc`): bright art over the dark base tiles once any
/// explore bit is set (stock `GetMapOverlayInfo` / `WorldMapFrame.lua`).
#[derive(Clone, Debug, Default)]
pub struct MapOverlaySnap {
    /// Path prefix `Interface\WorldMap\<Zone>\<TexName>`; paint appends the 1-based piece number.
    pub texture: String,
    pub width: u32,
    pub height: u32,
    /// Placement in the 1002×668 detail frame, pixels from its top-left.
    pub offset_x: u32,
    pub offset_y: u32,
    /// `AreaTable.exploreFlag` bits that reveal this piece; empty never shows.
    pub explore_bits: Vec<u32>,
    /// Hover name from the first area slot; `None` skips the place label.
    pub area_name: Option<String>,
    /// DBC hit rect `(top, left, bottom, right)` in detail-frame pixels.
    pub hit_rect: (u32, u32, u32, u32),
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
    /// Sub-area / place names for the zone art (revealed overlays only).
    pub places: Vec<MapPlaceSnap>,
    /// Town / flight / dungeon POIs projected onto this zone's art.
    pub landmarks: Vec<MapLandmarkSnap>,
    /// Fog overlays for this zone; paint filters by [`Snapshot::map_explored`].
    pub overlays: Vec<MapOverlaySnap>,
}

/// One continent on the Azeroth (world-sheet) overview.
#[derive(Clone, Debug, Default)]
pub struct MapContinentSheetSnap {
    pub name: String,
    pub map_file: String,
    pub map_id: u32,
    /// Loc rect for continent UV ↔ world.
    pub loc_rect: (f32, f32, f32, f32),
    /// Placement on the world sheet `(u0, v0, u1, v1)`.
    pub world_rect: (f32, f32, f32, f32),
    /// `WorldMapContinent.dbc` projection (world-level player UV).
    pub offset_u: f32,
    pub offset_v: f32,
    pub scale: f32,
    /// Highlight BLP crop `(texPctX, texPctY)` — longer tile axis is 1.0.
    pub highlight_tex_pct: (f32, f32),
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
    /// Instance guid (0 when empty / inspect-visible-only); host resolves enchant lines from it.
    pub guid: u64,
}

/// One primary / armor row: unbuffed base, gear/buff halves, and the clamped total.
/// Matches stock `UnitStat` / `UnitArmor` decomposition (`PaperDollFrame_SetStats`).
#[derive(Clone, Copy, Debug, Default)]
pub struct StatParts {
    /// Raw − pos − neg (unbuffed).
    pub base: i32,
    /// Positive buff / gear (`PLAYER_FIELD_POSSTAT*` / resistance pos), ≥ 0.
    pub pos: i32,
    /// Negative buff (`PLAYER_FIELD_NEGSTAT*` / resistance neg), ≤ 0.
    pub neg: i32,
    /// `max(0, raw)` shown as the final value.
    pub value: i32,
}

impl StatParts {
    /// Build from the raw field and the two buff halves (stock UnitStat / UnitArmor math).
    pub fn from_raw(raw: i32, pos: i32, neg: i32) -> Self {
        Self {
            base: raw - pos - neg,
            pos,
            neg,
            value: raw.max(0),
        }
    }

    pub fn has_bonus(&self) -> bool {
        self.pos != 0 || self.neg != 0
    }
}

/// Main character stats for the C panel.
#[derive(Clone, Debug, Default)]
pub struct CharStatsSnap {
    pub strength: StatParts,
    pub agility: StatParts,
    pub stamina: StatParts,
    pub intellect: StatParts,
    pub spirit: StatParts,
    pub armor: StatParts,
    /// Live combat rates from player fields (already percents on the wire).
    pub melee_crit: f32,
    pub ranged_crit: f32,
    pub dodge: f32,
    pub parry: f32,
    pub block: f32,
    /// Effective melee / ranged attack power (`base + pos + neg`, floored at 0).
    pub melee_ap: i32,
    pub ranged_ap: i32,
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

/// One gossip menu option (label + stock `GOSSIP_ICON` type name).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GossipOptionSnap {
    pub label: String,
    /// Lowercase type from the client's icon table (`"vendor"`, `"binder"`, `"gossip"`, …).
    /// Painted as `Interface\GossipFrame\<type>GossipIcon`.
    pub icon_type: String,
}

/// Which exclusive dialog is showing (native StaticPopup stand-in).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmKind {
    LootBind { row: u32 },
    EquipBind { index: u32 },
    AutoEquipBind { index: u32 },
    UseBind,
    /// Enchant apply will soulbind the target item (`BIND_ENCHANT`).
    EnchantBind,
    /// Replace an existing enchant (`REPLACE_ENCHANT`); body names old then new.
    EnchantReplace,
    PartyInvite,
    /// Innkeeper hearthstone bind (`CONFIRM_BINDER`).
    Binder,
    /// Class trainer respec question (`CONFIRM_TALENT_WIPE`); body names the cost.
    TalentWipe,
    /// Drop held bag/bank item on empty world (`DELETE_ITEM` / `DELETE_GOOD_ITEM`).
    DestroyItem {
        wire_bag: u8,
        wire_slot: u8,
        /// `0` = whole stack (classic `DeleteCursorItem`).
        count: u8,
    },
    DeathRelease,
    DeathResurrect,
    DeathRecover,
    /// Spirit healer confirm (wire name leftover; Soloroth: sickness only).
    DeathXpLoss,
    /// Stock `GlueDialog` (status / confirm) mirrored into the Adapta modal on glue screens.
    GlueDialog,
    /// Second confirmation before calling `DeleteCharacter(index)` on the glue character list.
    DeleteCharacter,
    /// Confirm skipping a playing in-world cinematic (ESC during the race intro / a scene fly-by).
    CinematicSkip,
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
    /// Accept is live (false while corpse reclaim delay counts down).
    pub ok_enabled: bool,
}

/// Inspect / observe another player's paperdoll (no honor).
#[derive(Clone, Debug, Default)]
pub struct InspectSnap {
    pub name: String,
    pub level: u8,
    pub class_id: u8,
    pub class_name: String,
    pub guid: u64,
    pub equipment: Vec<EquipSlotSnap>,
}

/// One breath / fatigue / feign-death bar (`SMSG_START_MIRROR_TIMER`).
#[derive(Clone, Debug, Default)]
pub struct MirrorTimerSnap {
    /// Wire kind: 0 fatigue, 1 breath, 2 feign death.
    pub kind: u8,
    /// Caption ("溺水", spell name, …).
    pub caption: String,
    /// Remaining / duration fill (1 = full breath).
    pub frac: f32,
    pub remaining_s: f32,
    pub duration_s: f32,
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
    /// Flat reputation list: header rows then children (host-sorted).
    pub reputations: Vec<RepSnap>,
    pub target: UnitSnap,
    /// `targettarget` — whom the current target is targeting.
    pub targettarget: UnitSnap,
    pub pet: UnitSnap,
    pub party: Vec<UnitSnap>,
    /// Parallel to [`Self::party`]: each member's `partyNtarget` face.
    pub party_targets: Vec<UnitSnap>,
    pub xp: f32,
    pub xp_max: f32,
    /// Resting XP still available on the bar (`GetXPExhaustion`: pool × 2). 0 when not rested.
    pub xp_rested: f32,
    pub cast_name: Option<String>,
    pub cast_frac: f32,
    /// Elapsed cast time in seconds (shown as `elapsed / total`).
    pub cast_elapsed: f32,
    /// Total cast window in seconds (grows with pushback).
    pub cast_total: f32,
    /// Cast-bar face while casting: product art for CREATE_ITEM crafts, else the spell icon.
    pub cast_icon: Option<String>,
    /// True when the cast can be interrupted (tints the bar).
    pub cast_interruptible: bool,
    /// Active mirror timers (breath / fatigue / feign death), kind order.
    pub mirror_timers: Vec<MirrorTimerSnap>,
    pub actions: Vec<ActionSlot>,
    /// Flat backpack (page 0); kept for strip free/used counts.
    pub bag: Vec<BagSlot>,
    /// Backpack + equipped bags as switchable pages.
    pub bag_pages: Vec<BagPage>,
    /// Four equipped bag faces (inv 19–22), always length 4 while in world.
    pub bag_faces: Vec<BagFaceSnap>,
    /// Bank vault (24) ‖ bank-bag contents while the bank window is open.
    pub bank: Vec<BagSlot>,
    /// Six bank bag faces (inv 63–68) while the bank window is open.
    pub bank_bag_faces: Vec<BagFaceSnap>,
    /// Open tradeskill / craft recipe rows.
    pub craft: Vec<CraftRow>,
    pub craft_title: String,
    /// Open line's current skill (value + permanent bonus); header shows `title（rank/max）`.
    pub craft_rank: u32,
    /// Open line's skill cap (max + permanent bonus).
    pub craft_max: u32,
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
    /// Skill-line tabs for the spellbook (offsets into `spells`).
    pub spell_tabs: Vec<SpellTabSnap>,
    /// Legacy line list (unused once talent_nodes are filled).
    pub talents: Vec<String>,
    pub talent_tabs: Vec<TalentTabSnap>,
    pub talent_nodes: Vec<TalentNodeSnap>,
    pub talent_points: u32,
    /// Gossip greeting text (may be empty while pending).
    pub gossip_text: String,
    /// Gossip options (clickable; each carries its stock icon type).
    pub gossip: Vec<GossipOptionSnap>,
    pub tooltip: Option<String>,
    pub farm: FarmSnap,
    pub achievements: AchSnap,
    /// Newly learned class spells flashing at the top (dismissable / draggable).
    pub new_spells: Vec<NewSpellSnap>,
    pub dungeon: DungeonSnap,
    /// Find Herbs (left of minimap).
    pub track_herbs: TrackButtonSnap,
    /// Find Minerals (left of minimap, under herbs).
    pub track_minerals: TrackButtonSnap,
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
    /// Player body facing in WoW radians: 0 = north, +π/2 = west (same as minimap arrow).
    pub facing: f32,
    /// World-map continents (name) for the native M panel tabs.
    pub map_continents: Vec<String>,
    /// All continents for the Azeroth world-sheet overview.
    pub map_world_sheets: Vec<MapContinentSheetSnap>,
    /// Continent art stem + loc rect for the selected continent tab.
    pub map_continent_file: String,
    pub map_continent_rect: (f32, f32, f32, f32),
    /// Zones for the selected continent: (name, map_id, center_x, center_y).
    pub map_zones: Vec<MapZoneSnap>,
    /// The selected continent's 128×128 zone bitmap (`<Continent>.zmp`), 1-based indices into
    /// [`Self::map_zones`], 0 for none; empty when no bitmap ships, leaving the rect fallback.
    pub map_zone_grid: Vec<u16>,
    /// Player's continent index for map open (`SetMapToCurrentZone`); `None` → Azeroth sheet.
    pub map_player_continent: Option<usize>,
    /// Player's zone index on that continent; `None` = continent overview.
    pub map_player_zone: Option<usize>,
    /// `PLAYER_EXPLORED_ZONES` (64 dwords) — gates zone-map overlay fog.
    pub map_explored: Vec<u32>,
    /// Corpse query point while dead/ghost; paint projects onto the viewed map when in range.
    pub map_corpse: Option<MapCorpseSnap>,
    /// Guard-directions red flag (`SMSG_GOSSIP_POI`); `None` when no live directions are held.
    pub map_poi: Option<MapPoiSnap>,
    pub minimap_rect: Option<Rect>,
    pub options: OptionsSnap,
    pub keybinds: Vec<KeybindSnap>,
    /// Spell ids the player knows (companions / mounts filter).
    pub companion_known: Vec<u32>,
    /// Exclusive modal (bind confirm, death, party invite, …).
    pub modal: Option<ConfirmDialogSnap>,
    /// Target player inspect faces while the observe panel is open.
    pub inspect: Option<InspectSnap>,
    /// Standing spell wants an item (Disenchant, enchant scroll, poison, …):
    /// bag left-click binds instead of picking up.
    pub wants_item_target: bool,
    /// Hostile target overhead HP when option on and unit within range / on screen.
    pub target_overhead: Option<TargetOverheadSnap>,
    /// Active fly-to-bag loot icons.
    pub loot_fx: Vec<LootFxSnap>,
}
