//! Soloroth native UI host: paints [`soloroth_ui`] into [`UiQuads`], skips FrameXML when enabled.

mod actions;
mod addon_state;
mod items_prefs;
mod layout_prefs;
mod snapshot;
mod tele_prefs;

pub(crate) use addon_state::{AchievementUiState, DungeonProgressSnap};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use soloroth_ui::input::{self, Action};
use soloroth_ui::quad::{Align, Frame as SoloFrame};
use soloroth_ui::snapshot::BagSlot;
use soloroth_ui::state::UiState;
use soloroth_ui::{paint, Mode};

use benilla_assets::WorldAssets;
use benilla_protocol::messages::ACTION_KIND_MACRO;
use benilla_ui::script::{JustifyH, JustifyV, Outline, UiScript};

use crate::client_state::ClientState;
use crate::cvars::Cvars;
use crate::glue_session::roster::{IntroEyes, Roster};
use crate::minimap::{MinimapSlot, MinimapWidget, MinimapZoom};
use crate::net::{CharPick, CharRequest, ClientCommand, NetCommands, Objects, SelfGuid};
use crate::run_mode;
use crate::script_calls::disjoint::disjoint_set;
use crate::spell::ScriptCast;
use crate::target::ScriptSelect;
use crate::ui_action::{native_press_slot, ActionBarSteps, ActionPress, AttackPress};
use crate::ui_party::GroupState;
use crate::ui_chat::ChatWindows;
use crate::ui_gossip::GossipState;
use crate::ui_items::ScriptItemUse;
use crate::ui_loot::{LootConfig, LootState};
use crate::ui_bank::BankOpen;
use crate::ui_merchant::MerchantOpen;
use crate::ui_pass::{UiQuad, UiQuadAppend, UiQuads, UvRect};
use crate::ui_script::{PlayerUiClickConsumed, PlayerUiHover, UiKeyboardCapture};
use crate::ui_text::{layout_text_quads, FontSpec, Justify, TextSeat, UiFontAtlas};
use crate::ui_trainer::TrainerOpen;

use snapshot::SnapSources;

#[derive(Resource, Default)]
struct NativeHits(SoloFrame);

#[derive(Resource)]
struct NativeState(UiState);

impl Default for NativeState {
    fn default() -> Self {
        let mut state = UiState::default();
        items_prefs::load().apply(&mut state);
        tele_prefs::load().apply(&mut state);
        layout_prefs::load().apply(&mut state);
        Self(state)
    }
}

/// Set when the main-bar Attack slot was pressed; drained by [`drain_native_attack`].
#[derive(Resource, Default)]
struct NativeAttackPending(pub bool);

/// Queued main-bar slot indices (0..11) from clicks / digit keys.
#[derive(Resource, Default)]
pub(crate) struct NativeBarPresses(pub(crate) Vec<u32>);

/// Current bag page slots for click → use fork (index = BAG_BASE hit).
#[derive(Resource, Default)]
pub(crate) struct NativeBagSlots(pub(crate) Vec<BagSlot>);

/// One bag-slot click waiting for [`ScriptItemUse::use_wire_slot`].
#[derive(Clone, Debug)]
pub(crate) struct NativeBagUse {
    pub bag_index: u8,
    pub slot: u8,
    pub guid: u64,
    pub name: String,
}

/// Queued bag uses from the native panel (drained after pointer/keys).
#[derive(Resource, Default)]
pub(crate) struct NativeBagUses(pub(crate) Vec<NativeBagUse>);

/// Open talent tab nodes: (talent_id, current_rank, learnable).
#[derive(Resource, Default)]
pub(crate) struct NativeTalentIds(pub(crate) Vec<(u32, u32, bool)>);

/// Spellbook row spell ids (SPELL_CAST hit index).
#[derive(Resource, Default)]
pub(crate) struct NativeSpellIds(pub(crate) Vec<u32>);

/// Craft panel recipe spell ids (CRAFT_BASE hit index).
#[derive(Resource, Default)]
pub(crate) struct NativeCraftIds(pub(crate) Vec<u32>);

/// Global aura hit index → spell id (see soloroth-ui `AURA_BASE` layout).
#[derive(Resource, Default)]
pub(crate) struct NativeAuraIds(pub(crate) Vec<Option<u32>>);

/// Last painted snapshot for click routing that needs bag pages / keybind rows.
#[derive(Resource, Default)]
pub(crate) struct NativeFrameSnap(pub(crate) soloroth_ui::snapshot::Snapshot);

/// Set by BagSort action; drained to swap backpack into class/quality order.
#[derive(Resource, Default)]
pub(crate) struct NativeBagSortReq(pub bool);

/// Recent message-log lines for the native HUD.
#[derive(Resource)]
pub(crate) struct NativeLog(pub(crate) std::collections::VecDeque<String>);

impl Default for NativeLog {
    fn default() -> Self {
        let mut q = std::collections::VecDeque::new();
        q.push_back("欢迎来到 Soloroth".into());
        Self(q)
    }
}

impl NativeLog {
    pub(crate) fn push(&mut self, line: String) {
        self.0.push_back(line);
        while self.0.len() > 40 {
            self.0.pop_front();
        }
    }
}

/// Active achievement toast (title + when it started).
#[derive(Resource, Default)]
pub(crate) struct NativeAchToast {
    pub current: Option<(String, std::time::Instant)>,
    pub queue: std::collections::VecDeque<String>,
}

/// Position remembered before a tele / map jump (for「回到上次」).
#[derive(Resource, Default)]
pub(crate) struct NativeTeleBack {
    pub pos: Option<(u32, i32, i32, i32)>,
}

/// Last painted player wow position + map (for tele back / map here).
#[derive(Resource, Default)]
pub(crate) struct NativePlayerPos {
    pub map: u32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// Zones listed on the open world-map continent + canvas click projection.
#[derive(Resource, Default)]
pub(crate) struct NativeMapZones {
    pub zones: Vec<soloroth_ui::snapshot::MapZoneSnap>,
    /// Active canvas map id for MapClick → `.go xy`.
    pub click_map_id: u32,
    /// `(left, right, top, bottom)` WorldMapArea loc rect.
    pub click_rect: (f32, f32, f32, f32),
}

/// Solo farm top-bar run (parsed from `[solo] farm=` + local tallies).
#[derive(Resource, Default)]
pub(crate) struct NativeFarm {
    pub active: bool,
    pub mode: String,
    pub mode_zh: String,
    pub radius: u32,
    pub started: Option<std::time::Instant>,
    pub kills: u32,
    pub money0: u32,
    pub copper_delta: i64,
}

impl NativeFarm {
    fn start(&mut self, mode: &str, radius: u32, money: u32) {
        self.active = true;
        self.mode = mode.to_string();
        self.mode_zh = farm_mode_zh(mode).to_string();
        self.radius = radius;
        self.started = Some(std::time::Instant::now());
        self.kills = 0;
        self.money0 = money;
        self.copper_delta = 0;
    }

    fn stop(&mut self) {
        *self = Self::default();
    }

    fn note_money(&mut self, copper: u32) {
        if self.active {
            self.copper_delta = i64::from(copper) - i64::from(self.money0);
        }
    }
}

fn farm_mode_zh(mode: &str) -> &'static str {
    match mode {
        "grind" => "打怪",
        "fish" => "钓鱼",
        "gather" => "采集",
        "all" => "全能",
        "fight" => "半自动",
        _ => "挂机",
    }
}

/// Close NPC windows from Escape / panel X (drained with `&mut World`).
#[derive(Resource, Default)]
struct NativeNpcCloseReq {
    loot: bool,
    merchant: bool,
    trainer: bool,
    gossip: bool,
    bank: bool,
}

impl NativeNpcCloseReq {
    fn any(&self) -> bool {
        self.loot || self.merchant || self.trainer || self.gossip || self.bank
    }

    fn take(&mut self) -> Self {
        std::mem::take(self)
    }
}

/// Host click tables and the last snapshot (keeps `native_paint` under Bevy's param limit).
#[derive(SystemParam)]
struct NativePaintOut<'w> {
    bag_slots: ResMut<'w, NativeBagSlots>,
    talent_ids: ResMut<'w, NativeTalentIds>,
    spell_ids: ResMut<'w, NativeSpellIds>,
    craft_ids: ResMut<'w, NativeCraftIds>,
    aura_ids: ResMut<'w, NativeAuraIds>,
    frame_snap: ResMut<'w, NativeFrameSnap>,
    map_zones: ResMut<'w, NativeMapZones>,
    player_pos: ResMut<'w, NativePlayerPos>,
}

// Select / cast / party touch Selection and GroupState in conflicting ways — one at a time.
disjoint_set! {
    struct NativeExclusive, NativeExclusiveState {
        select: ScriptSelect<'static, 'static>,
        cast: ScriptCast<'static, 'static>,
        party: Option<ResMut<'static, GroupState>>,
    }
}

/// Glue / chat / log / bag / talent / options sinks for a native click / key.
#[derive(SystemParam)]
struct ActionSinks<'w, 's> {
    roster: Option<ResMut<'w, Roster>>,
    pick: Option<Res<'w, CharPick>>,
    eyes: IntroEyes<'w>,
    commands: Option<Res<'w, NetCommands>>,
    bar: ResMut<'w, NativeBarPresses>,
    log: ResMut<'w, NativeLog>,
    bags: Res<'w, NativeBagSlots>,
    bag_uses: ResMut<'w, NativeBagUses>,
    talents: Res<'w, NativeTalentIds>,
    spells: Res<'w, NativeSpellIds>,
    craft_ids: Res<'w, NativeCraftIds>,
    loot: Option<ResMut<'w, LootConfig>>,
    loot_state: Option<ResMut<'w, LootState>>,
    merchant: Option<Res<'w, MerchantOpen>>,
    trainer: Option<Res<'w, TrainerOpen>>,
    gossip: Option<Res<'w, GossipState>>,
    bank: Option<Res<'w, BankOpen>>,
    farm: ResMut<'w, NativeFarm>,
    npc_close: ResMut<'w, NativeNpcCloseReq>,
    cvars: Option<ResMut<'w, Cvars>>,
    tele_back: ResMut<'w, NativeTeleBack>,
    player_pos: Res<'w, NativePlayerPos>,
    map_zones: Res<'w, NativeMapZones>,
    bag_sort: ResMut<'w, NativeBagSortReq>,
    glue_cat: Res<'w, NativeGlueCatalog>,
    aura_ids: Res<'w, NativeAuraIds>,
    exclusive: NativeExclusive<'w, 's>,
    action_bar: ActionBarSteps<'w>,
    frame_snap: Res<'w, NativeFrameSnap>,
    script: Option<NonSendMut<'w, UiScript>>,
    items: Option<Res<'w, crate::items::Items>>,
    death_net: Option<ResMut<'w, crate::death::DeathNet>>,
    pending_use: Option<ResMut<'w, crate::ui_bind_confirm::PendingBindOnUse>>,
}

impl ActionSinks<'_, '_> {
    fn apply(&mut self, action: Action, selected: usize, state: &mut UiState) -> bool {
        if let Action::GlueCreateOk = action {
            let Some(pick) = self.pick.as_deref() else {
                self.log.push("创角目录未就绪".into());
                return false;
            };
            let race = self.glue_cat.races.get(state.glue_race_i).map(|(id, _)| *id);
            let class = race.and_then(|rid| {
                self.glue_cat
                    .classes
                    .get(&rid)
                    .and_then(|cs| cs.get(state.glue_class_i).map(|(id, _)| *id))
            });
            let name = state.glue_name.trim().to_string();
            if name.is_empty() {
                self.log.push("请输入角色名".into());
                return false;
            }
            let (Some(race), Some(class)) = (race, class) else {
                self.log.push("请选择种族和职业".into());
                return false;
            };
            let _ = pick.0.send(CharRequest::Create(benilla_protocol::CharCreateReq {
                name: name.clone(),
                race,
                class,
                gender: state.glue_sex,
                skin: state.glue_skin,
                face: state.glue_face,
                hair_style: state.glue_hair,
                hair_color: state.glue_hair_color,
                facial_hair: state.glue_facial,
            }));
            self.log.push(format!("正在创建：{name}"));
            state.glue_create = false;
            state.glue_name.clear();
            return false;
        }
        // Selection / GroupState writers vs readers — one exclusive member at a time.
        let save_layout = matches!(action, Action::ClosePanel);
        let call = |action,
                    roster: Option<&mut Roster>,
                    pick: Option<&CharPick>,
                    eyes: &IntroEyes,
                    commands: Option<&NetCommands>,
                    bar: &mut NativeBarPresses,
                    log: &mut NativeLog,
                    bags: &NativeBagSlots,
                    bag_uses: &mut NativeBagUses,
                    talents: &NativeTalentIds,
                    spells: &NativeSpellIds,
                    craft_ids: &NativeCraftIds,
                    loot: Option<&mut LootConfig>,
                    loot_state: Option<&mut LootState>,
                    merchant: Option<&MerchantOpen>,
                    trainer: Option<&TrainerOpen>,
                    gossip: Option<&GossipState>,
                    bank: Option<&BankOpen>,
                    farm: &mut NativeFarm,
                    npc_close: &mut NativeNpcCloseReq,
                    cvars: Option<&mut Cvars>,
                    tele_back: &mut NativeTeleBack,
                    player_pos: &NativePlayerPos,
                    map_zones: &NativeMapZones,
                    bag_sort: &mut NativeBagSortReq,
                    aura_ids: &NativeAuraIds,
                    script_select: Option<&mut ScriptSelect>,
                    script_cast: Option<&mut ScriptCast>,
                    action_bar: &mut ActionBarSteps,
                    frame_snap: &soloroth_ui::snapshot::Snapshot,
                    script: Option<&mut UiScript>,
                    items: Option<&crate::items::Items>,
                    party: Option<&mut GroupState>,
                    death_net: Option<&mut crate::death::DeathNet>,
                    pending_use: Option<&mut crate::ui_bind_confirm::PendingBindOnUse>| {
            actions::apply(
                action,
                selected,
                roster,
                pick,
                eyes,
                commands,
                bar,
                log,
                bags,
                bag_uses,
                talents,
                spells,
                craft_ids,
                loot,
                loot_state,
                merchant,
                trainer,
                gossip,
                bank,
                farm,
                npc_close,
                cvars,
                tele_back,
                player_pos,
                map_zones,
                bag_sort,
                aura_ids,
                script_select,
                script_cast,
                Some(action_bar),
                Some(frame_snap),
                script,
                items,
                party,
                death_net,
                pending_use,
            )
        };
        let quit = if matches!(action, Action::SelectUnit { .. }) {
            let mut select = self.exclusive.select();
            call(
                action,
                self.roster.as_deref_mut(),
                self.pick.as_deref(),
                &self.eyes,
                self.commands.as_deref(),
                &mut self.bar,
                &mut self.log,
                &self.bags,
                &mut self.bag_uses,
                &self.talents,
                &self.spells,
                &self.craft_ids,
                self.loot.as_deref_mut(),
                self.loot_state.as_deref_mut(),
                self.merchant.as_deref(),
                self.trainer.as_deref(),
                self.gossip.as_deref(),
                self.bank.as_deref(),
                &mut self.farm,
                &mut self.npc_close,
                self.cvars.as_deref_mut(),
                &mut self.tele_back,
                &self.player_pos,
                &self.map_zones,
                &mut self.bag_sort,
                &self.aura_ids,
                Some(&mut select),
                None,
                &mut self.action_bar,
                &self.frame_snap.0,
                self.script.as_deref_mut(),
                self.items.as_deref(),
                None,
                self.death_net.as_deref_mut(),
                self.pending_use.as_deref_mut(),
            )
        } else if matches!(
            action,
            Action::ModalAccept | Action::ModalDecline | Action::ModalAlt
        ) {
            let mut party = self.exclusive.party();
            call(
                action,
                self.roster.as_deref_mut(),
                self.pick.as_deref(),
                &self.eyes,
                self.commands.as_deref(),
                &mut self.bar,
                &mut self.log,
                &self.bags,
                &mut self.bag_uses,
                &self.talents,
                &self.spells,
                &self.craft_ids,
                self.loot.as_deref_mut(),
                self.loot_state.as_deref_mut(),
                self.merchant.as_deref(),
                self.trainer.as_deref(),
                self.gossip.as_deref(),
                self.bank.as_deref(),
                &mut self.farm,
                &mut self.npc_close,
                self.cvars.as_deref_mut(),
                &mut self.tele_back,
                &self.player_pos,
                &self.map_zones,
                &mut self.bag_sort,
                &self.aura_ids,
                None,
                None,
                &mut self.action_bar,
                &self.frame_snap.0,
                self.script.as_deref_mut(),
                self.items.as_deref(),
                party.as_deref_mut(),
                self.death_net.as_deref_mut(),
                self.pending_use.as_deref_mut(),
            )
        } else {
            let mut cast = self.exclusive.cast();
            call(
                action,
                self.roster.as_deref_mut(),
                self.pick.as_deref(),
                &self.eyes,
                self.commands.as_deref(),
                &mut self.bar,
                &mut self.log,
                &self.bags,
                &mut self.bag_uses,
                &self.talents,
                &self.spells,
                &self.craft_ids,
                self.loot.as_deref_mut(),
                self.loot_state.as_deref_mut(),
                self.merchant.as_deref(),
                self.trainer.as_deref(),
                self.gossip.as_deref(),
                self.bank.as_deref(),
                &mut self.farm,
                &mut self.npc_close,
                self.cvars.as_deref_mut(),
                &mut self.tele_back,
                &self.player_pos,
                &self.map_zones,
                &mut self.bag_sort,
                &self.aura_ids,
                None,
                Some(&mut cast),
                &mut self.action_bar,
                &self.frame_snap.0,
                self.script.as_deref_mut(),
                self.items.as_deref(),
                None,
                self.death_net.as_deref_mut(),
                self.pending_use.as_deref_mut(),
            )
        };
        if save_layout {
            layout_prefs::save(&layout_prefs::LayoutPrefs::from_state(state));
        }
        quit
    }
}

pub struct NativeUiPlugin;

impl Plugin for NativeUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NativeHits>()
            .init_resource::<NativeState>()
            .init_resource::<NativeLog>()
            .init_resource::<NativeFarm>()
            .init_resource::<AchievementUiState>()
            .init_resource::<DungeonProgressSnap>()
            .init_resource::<NativeAchToast>()
            .init_resource::<NativeTeleBack>()
            .init_resource::<NativePlayerPos>()
            .init_resource::<NativeMapZones>()
            .init_resource::<NativeNpcCloseReq>()
            .init_resource::<NativeBarPresses>()
            .init_resource::<NativeBagSlots>()
            .init_resource::<NativeBagUses>()
            .init_resource::<NativeTalentIds>()
            .init_resource::<NativeSpellIds>()
            .init_resource::<NativeCraftIds>()
            .init_resource::<NativeBagSortReq>()
            .init_resource::<NativeAuraIds>()
            .init_resource::<NativeFrameSnap>()
            .init_resource::<NativeGlueCatalog>()
            .init_resource::<NativeAttackPending>()
            // Paint must sit in [`UiQuadAppend`]: overlays clear before that set and the mesh
            // rebuilds after it. Pointer/keys need this frame's hit list, so they follow paint.
            // Seat the minimap before `emit_minimap` so tiles/blips land in the chrome hole.
            .add_systems(
                Update,
                (
                    seat_glue_create_catalog.run_if(native_on),
                    seat_native_minimap
                        .run_if(native_on)
                        .in_set(UiQuadAppend)
                        .before(crate::minimap::MinimapEmit),
                    native_paint.run_if(native_on).in_set(UiQuadAppend),
                ),
            )
            .add_systems(
                Update,
                (
                    drain_chat_tee.run_if(native_on),
                    tick_ach_toast.run_if(native_on),
                    sync_farm_money.run_if(native_on),
                    drain_npc_closes.run_if(native_on),
                    native_pointer.run_if(native_on),
                    native_keys.run_if(native_on),
                    drain_bag_uses.run_if(native_on),
                    drain_bag_sort.run_if(native_on),
                    drain_bar_presses.run_if(native_on),
                    drain_native_attack.run_if(native_on),
                )
                    .chain()
                    .after(native_paint),
            );
    }
}

fn native_on() -> bool {
    run_mode::native_ui()
}

/// Park the Adapta-default minimap slot so [`crate::minimap::emit_minimap`] draws tiles.
fn seat_native_minimap(
    mut widget: ResMut<MinimapWidget>,
    zoom: Res<MinimapZoom>,
    windows: Query<&Window, With<PrimaryWindow>>,
    client: Res<State<ClientState>>,
) {
    if *client.get() != ClientState::InWorld {
        widget.0 = None;
        return;
    }
    let Ok(win) = windows.single() else {
        return;
    };
    let w = win.width();
    let mm = Rect::new(w - 160.0, 16.0, w - 20.0, 156.0);
    // Chrome in soloroth-ui uses z≈90; tiles sit just above that hole.
    let z = (u128::from(91_u32) << 40) | 0xA000_0000_0000;
    widget.0 = Some(MinimapSlot {
        rect: mm,
        z,
        zoom: zoom.outdoor,
        inside_zoom: zoom.inside,
        alpha: 1.0,
    });
}

/// Races / class lists / look counts for the native create screen (from DBC catalog).
#[derive(Resource, Default)]
struct NativeGlueCatalog {
    races: Vec<(u8, String)>,
    /// race_id → classes
    classes: std::collections::HashMap<u8, Vec<(u8, String)>>,
    /// (race, sex) → customization maxima.
    counts: std::collections::HashMap<(u8, u8), soloroth_ui::snapshot::CreateLookSnap>,
}

fn seat_glue_create_catalog(
    mut cat: ResMut<NativeGlueCatalog>,
    create: crate::ui_script::glue_create::CreateSources,
) {
    if !cat.races.is_empty() || !create.complete() {
        return;
    }
    let catalog = create.catalog();
    cat.races = catalog
        .races
        .iter()
        .map(|r| (r.id, r.name.clone()))
        .collect();
    cat.classes.clear();
    for (race_id, class_ids) in &catalog.class_lists {
        let list: Vec<(u8, String)> = class_ids
            .iter()
            .filter_map(|&cid| {
                let c = catalog.classes.get(&cid)?;
                Some((cid, c.name.clone()))
            })
            .collect();
        cat.classes.insert(*race_id, list);
    }
    cat.counts.clear();
    for ((race, sex), c) in &catalog.counts {
        let hair_colors = c.hair_colors.first().copied().unwrap_or(0).max(0) as u8;
        cat.counts.insert(
            (*race, *sex),
            soloroth_ui::snapshot::CreateLookSnap {
                skin: c.skin.max(0) as u8,
                face: c.face.max(0) as u8,
                hair_style: c.hair_styles.max(0) as u8,
                hair_color: hair_colors,
                facial_hair: c.facial_hair.max(0) as u8,
            },
        );
    }
}

fn fill_glue_create(snap: &mut soloroth_ui::snapshot::Snapshot, state: &mut UiState, cat: &NativeGlueCatalog) {
    snap.create_races = cat
        .races
        .iter()
        .map(|(id, name)| soloroth_ui::snapshot::CreateRaceSnap {
            id: *id,
            name: name.clone(),
        })
        .collect();
    if state.glue_race_i >= snap.create_races.len() && !snap.create_races.is_empty() {
        state.glue_race_i = 0;
    }
    let race_id = snap
        .create_races
        .get(state.glue_race_i)
        .map(|r| r.id)
        .unwrap_or(0);
    snap.create_classes = cat
        .classes
        .get(&race_id)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| soloroth_ui::snapshot::CreateClassSnap { id, name })
        .collect();
    if state.glue_class_i >= snap.create_classes.len() && !snap.create_classes.is_empty() {
        state.glue_class_i = 0;
    }
    snap.create_look = cat
        .counts
        .get(&(race_id, state.glue_sex))
        .cloned()
        .unwrap_or_default();
    // Hair color max depends on style; use style 0's count already stored, then clamp.
    if let Some(c) = cat.counts.get(&(race_id, state.glue_sex)) {
        snap.create_look = c.clone();
    }
    input::clamp_glue_look(state, &snap.create_look);
}

/// Pull composed chat lines teed by [`crate::ui_chat::frames::route`] into the HUD log,
/// and SoloAch / SoloDun addon payloads into achievement / dungeon state.
fn drain_chat_tee(
    mut windows: Option<ResMut<ChatWindows>>,
    mut log: ResMut<NativeLog>,
    mut farm: ResMut<NativeFarm>,
    mut ach: ResMut<AchievementUiState>,
    mut dun: ResMut<DungeonProgressSnap>,
) {
    let Some(windows) = windows.as_mut() else {
        return;
    };
    for line in windows.native_tee.drain(..) {
        note_farm_chat(&mut farm, &line);
        log.push(line);
    }
    for (prefix, message) in windows.addon_tee.drain(..) {
        addon_state::ingest_addon(&mut ach, &mut dun, &prefix, &message);
    }
}

const ACH_TOAST_SECS: u64 = 5;

/// Promote SoloAch `N` earns into a short top-of-screen toast.
fn tick_ach_toast(mut ach: ResMut<AchievementUiState>, mut toast: ResMut<NativeAchToast>) {
    for id in ach.take_toasts() {
        let title = soloroth_ui::product::ACH_ROWS
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.zh.to_string())
            .unwrap_or_else(|| format!("成就 #{id}"));
        toast.queue.push_back(title);
    }
    if let Some((_, started)) = &toast.current {
        if started.elapsed().as_secs() >= ACH_TOAST_SECS {
            toast.current = None;
        }
    }
    if toast.current.is_none() {
        if let Some(title) = toast.queue.pop_front() {
            toast.current = Some((title, std::time::Instant::now()));
        }
    }
}

fn note_farm_chat(farm: &mut NativeFarm, line: &str) {
    if let Some(rest) = line.strip_prefix("[solo] farm=") {
        let mut parts = rest.split_whitespace();
        let mode = parts.next().unwrap_or("");
        if mode == "off" {
            farm.stop();
            return;
        }
        let radius = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        farm.start(mode, radius, 0);
        return;
    }
    if !farm.active {
        return;
    }
    // Kill tallies (en / zh 1.12 system lines).
    if line.contains("You have slain")
        || line.contains(" dies, you gain")
        || line.contains("你杀死了")
        || line.contains("你获得了经验")
    {
        farm.kills = farm.kills.saturating_add(1);
    }
}

fn sync_farm_money(mut farm: ResMut<NativeFarm>, self_guid: Res<SelfGuid>, objects: Objects) {
    if !farm.active {
        return;
    }
    let Some(guid) = self_guid.0 else {
        return;
    };
    let Some(store) = objects.store(guid) else {
        return;
    };
    let copper = store.0.player_money().unwrap_or(0);
    if farm.money0 == 0 {
        farm.money0 = copper;
        farm.copper_delta = 0;
    } else {
        farm.note_money(copper);
    }
}

fn drain_npc_closes(world: &mut World) {
    let req = {
        let mut r = world.resource_mut::<NativeNpcCloseReq>();
        if !r.any() {
            return;
        }
        r.take()
    };
    if req.merchant {
        crate::ui_merchant::close_core(world);
    }
    if req.trainer {
        crate::ui_trainer::close_core(world);
    }
    if req.gossip {
        crate::ui_gossip::close_core(world);
    }
    if req.loot {
        if let Some(guid) = world.resource::<LootState>().source() {
            if let Some(net) = world.get_resource::<NetCommands>() {
                let _ = net.0.send(ClientCommand::LootRelease { guid });
            }
        }
    }
    if req.bank {
        crate::ui_bank::close_core(world);
    }
}

fn native_paint(
    mut quads: ResMut<UiQuads>,
    mut hits: ResMut<NativeHits>,
    mut state: ResMut<NativeState>,
    mut out: NativePaintOut,
    glue_cat: Res<NativeGlueCatalog>,
    windows: Query<&Window, With<PrimaryWindow>>,
    client: Res<State<ClientState>>,
    atlas: Option<Res<UiFontAtlas>>,
    mut assets: Option<ResMut<WorldAssets>>,
    mut images: ResMut<Assets<Image>>,
    src: SnapSources,
    script: Option<NonSendMut<UiScript>>,
) {
    let Ok(win) = windows.single() else {
        return;
    };
    let mode = if *client.get() == ClientState::InWorld {
        Mode::World
    } else {
        Mode::Glue
    };
    let mut snap = snapshot::build(
        win.width(),
        win.height(),
        mode,
        &src,
        state.0.talent_tab,
        state.0.map_continent,
    );
    if mode == Mode::Glue && !snap.chars.is_empty() && state.0.glue_selected >= snap.chars.len() {
        state.0.glue_selected = snap.selected_char.min(snap.chars.len() - 1);
    }
    if mode == Mode::Glue {
        fill_glue_create(&mut snap, &mut state.0, &glue_cat);
    }

    if mode == Mode::World {
        let me_store = src
            .self_guid
            .0
            .and_then(|g| src.objects.store(g));
        if let (Some(slots), Some(script)) = (src.slots.as_deref(), script.as_deref()) {
            let bound = crate::ui_macro::MacroBoundSpells::of(
                script,
                slots
                    .buttons
                    .values()
                    .filter(|b| b.kind == ACTION_KIND_MACRO && b.action != 0)
                    .map(|b| b.action),
            );
            snapshot::patch_macro_actions(
                &mut snap,
                slots,
                &bound,
                Some(script),
                &src,
                me_store.as_deref(),
            );
        }
        if let Some(script) = script.as_deref() {
            snapshot::merge_keybind_keys(&mut snap, script);
        }
        enrich_hover_tooltip(&mut snap, &state.0, src.items.as_deref());
    }

    // NPC windows follow Bevy resources (FrameXML is skipped in native mode).
    if mode == Mode::World {
        state.0.loot_open = src.loot_state.as_ref().is_some_and(|l| l.source().is_some());
        state.0.merchant_open = src
            .merchant
            .as_ref()
            .is_some_and(|m| m.vendor.is_some());
        state.0.trainer_open = src
            .trainer
            .as_ref()
            .is_some_and(|t| t.trainer.is_some());
        state.0.gossip_open = src.gossip.as_ref().is_some_and(|g| {
            g.npc.is_some() && !g.text_pending() && (!g.text.is_empty() || !g.options.is_empty())
        });
        state.0.bank_open = src.bank.as_ref().is_some_and(|b| b.is_open());
        let craft_line = src.tradeskill.as_ref().and_then(|t| t.line).or_else(|| {
            src.craft.as_ref().and_then(|c| c.line)
        });
        // Manufacture vs enchant: opening one closes the other (GUIDE).
        if src.tradeskill.as_ref().and_then(|t| t.line).is_some()
            && src.craft.as_ref().and_then(|c| c.line).is_some()
        {
            // Prefer the most recently opened — craft takes precedence if both set.
        }
        state.0.craft_open = craft_line.is_some();
    }

    // Host click tables mirror what paint will hit-test this frame.
    let page = state.0.bag_page.min(snap.bag_pages.len().saturating_sub(1));
    out.bag_slots.0 = snap
        .bag_pages
        .get(page)
        .map(|p| p.slots.clone())
        .unwrap_or_else(|| snap.bag.clone());
    out.talent_ids.0 = snap
        .talent_nodes
        .iter()
        .map(|n| (n.talent_id, n.rank, n.learnable))
        .collect();
    out.spell_ids.0 = snap.spells.iter().map(|s| s.spell_id).collect();
    out.craft_ids.0 = snap.craft.iter().map(|s| s.spell_id).collect();
    out.map_zones.zones = snap.map_zones.clone();
    if let Some(i) = state.0.map_zone {
        if let Some(z) = snap.map_zones.get(i) {
            out.map_zones.click_map_id = z.map_id;
            out.map_zones.click_rect = z.loc_rect;
        }
    } else {
        out.map_zones.click_map_id = snap
            .map_zones
            .first()
            .map(|z| z.map_id)
            .unwrap_or(snap.map_id);
        out.map_zones.click_rect = snap.map_continent_rect;
    }
    out.player_pos.map = snap.map_id;
    out.player_pos.x = snap.pos_x as i32;
    out.player_pos.y = snap.pos_y as i32;
    out.player_pos.z = snap.pos_z as i32;

    if state.0.items_open {
        let me = soloroth_ui::product::UsableMe {
            level: snap.player.level.max(1),
            class_id: snap.player.class_id.max(1),
            race_id: snap.player.race_id.max(1),
        };
        input::refresh_item_hits(&mut state.0, Some(me));
    }
    if state.0.teleport_open {
        input::refresh_tele_hits(&mut state.0);
    }

    snapshot::sync_aura_spell_ids(&mut out.aura_ids.0, &snap);
    out.frame_snap.0 = snap.clone();

    let frame = paint(mode, &mut state.0, &snap);
    hits.0 = frame.clone();

    let mut out = Vec::with_capacity(frame.quads.len() * 2);
    for q in &frame.quads {
        let rect = Rect::new(q.rect.x, q.rect.y, q.rect.right(), q.rect.bottom());
        let tex = q.texture.as_ref().and_then(|path| {
            let path = soloroth_ui::tokens::icon(path);
            assets
                .as_mut()
                .and_then(|a| a.sprite_texture(&path, &mut images))
        });
        let draw_solid = q.texture.is_none() && q.color[3] > 0.001;
        let draw_tex = tex.is_some();
        if draw_solid || draw_tex {
            // Textured faces: white × alpha (unusable actions dim to 0.4).
            let color = if draw_tex {
                [1.0, 1.0, 1.0, q.color[3].clamp(0.0, 1.0)]
            } else {
                q.color
            };
            out.push(UiQuad {
                rect,
                z_key: (u128::from(q.z) << 40) | 0xA000_0000_0000,
                color,
                texture: tex,
                uv: UvRect::FULL,
                ..Default::default()
            });
        }
        if let (Some(run), Some(atlas)) = (&q.text, atlas.as_ref()) {
            let mut engine = atlas.lock();
            let glyphs = layout_text_quads(
                &mut engine,
                &run.text,
                rect,
                run.color,
                Justify {
                    h: match run.align {
                        Align::Left => JustifyH::Left,
                        Align::Center => JustifyH::Center,
                        Align::Right => JustifyH::Right,
                    },
                    v: JustifyV::Middle,
                },
                (u128::from(q.z + 1) << 40) | 0xA000_0000_0000,
                FontSpec {
                    path: None,
                    height: Some(run.size),
                    outline: Outline::None,
                    monochrome: false,
                    spacing: 0.0,
                    shadow_x: 0.0,
                    alpha_gradient: None,
                    non_space_wrap: false,
                    max_lines: 2,
                },
                TextSeat::Exact,
            );
            out.extend(glyphs);
        }
    }
    quads.overlays.extend(out);
}

fn enrich_hover_tooltip(
    snap: &mut soloroth_ui::snapshot::Snapshot,
    state: &UiState,
    items: Option<&crate::items::Items>,
) {
    let Some(id) = state.hover else {
        return;
    };
    use soloroth_ui::state::id;
    let tip_from_entry = |entry: u32, name: &str, quality: u8| -> String {
        if entry != 0 {
            if let Some(t) = items.and_then(|it| it.template(entry, 0, crate::query_cache::Ask::Read))
            {
                return snapshot::rich_item_tooltip(t);
            }
        }
        snapshot::item_tooltip_label(name, quality)
    };
    if (id::BAG_BASE.0..id::BAG_BASE.0 + 128).contains(&id.0) {
        let i = (id.0 - id::BAG_BASE.0) as usize;
        let page = state.bag_page.min(snap.bag_pages.len().saturating_sub(1));
        if let Some(slot) = snap
            .bag_pages
            .get(page)
            .and_then(|p| p.slots.get(i))
            .filter(|s| !s.empty)
        {
            snap.tooltip = Some(tip_from_entry(slot.entry, &slot.name, slot.quality));
        }
    } else if (id::EQUIP_BASE.0..id::EQUIP_BASE.0 + 19).contains(&id.0) {
        let si = (id.0 - id::EQUIP_BASE.0) as usize;
        if let Some(eq) = snap.equipment.get(si).filter(|e| !e.empty) {
            snap.tooltip = Some(tip_from_entry(eq.entry, &eq.name, eq.quality));
        }
    } else if (id::BANK_BASE.0..id::BANK_BASE.0 + 48).contains(&id.0) {
        let i = (id.0 - id::BANK_BASE.0) as usize;
        if let Some(slot) = snap.bank.get(i).filter(|s| !s.empty) {
            snap.tooltip = Some(tip_from_entry(slot.entry, &slot.name, slot.quality));
        }
    } else if (id::MERCHANT_BASE.0..id::MERCHANT_BASE.0 + 64).contains(&id.0) {
        let i = (id.0 - id::MERCHANT_BASE.0) as usize + state.list_offset;
        if let Some(row) = snap.merchant.get(i) {
            // Merchant rows stash entry in spell_id.
            snap.tooltip = Some(tip_from_entry(row.spell_id, &row.name, 1));
        }
    }
}

fn native_pointer(
    windows: Query<&Window, With<PrimaryWindow>>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<NativeState>,
    hits: Res<NativeHits>,
    frame_snap: Res<NativeFrameSnap>,
    mut exit: MessageWriter<AppExit>,
    mut click_consumed: ResMut<PlayerUiClickConsumed>,
    mut hover: ResMut<PlayerUiHover>,
    mut sinks: ActionSinks,
) {
    let Ok(win) = windows.single() else {
        return;
    };
    let Some(pos) = win.cursor_position() else {
        hover.0 = None;
        return;
    };
    input::set_hover(&mut state.0, &hits.0, pos.x, pos.y);
    hover.0 = input::hit_test(&hits.0, pos.x, pos.y).map(|id| id.0);

    // Action-bar press highlight while LMB held on a slot.
    if buttons.pressed(MouseButton::Left) {
        if let Some(id) = input::hit_test(&hits.0, pos.x, pos.y) {
            let base = soloroth_ui::state::id::ACTION_BASE.0;
            if (base..base + 12).contains(&id.0) {
                state.0.action_pressed = Some(id.0 - base);
            }
        }
    } else {
        state.0.action_pressed = None;
    }

    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let snap = &frame_snap.0;
    if buttons.just_pressed(MouseButton::Left) {
        if let Some(id) = input::hit_test(&hits.0, pos.x, pos.y) {
            click_consumed.0 = true;
            if id == soloroth_ui::product::hit::MAP_CANVAS {
                if let Some(r) = state.0.map_canvas_rect {
                    let u = ((pos.x - r.x) / r.w).clamp(0.0, 1.0);
                    let v = ((pos.y - r.y) / r.h).clamp(0.0, 1.0);
                    state.0.map_click_uv = Some((u, v));
                }
            }
            let action = if state.0.items_open {
                if let Some(row) = item_result_row(id) {
                    input::click_item_result(&mut state.0, row, shift)
                } else {
                    state.0.item_search_focus = false;
                    input::click_snap(&mut state.0, id, snap)
                }
            } else if state.0.teleport_open {
                if let Some(row) = tele_result_row(id) {
                    input::click_tele_result(&mut state.0, row, shift)
                } else {
                    state.0.tele_search_focus = false;
                    input::click_snap(&mut state.0, id, snap)
                }
            } else if state.0.spellbook_open {
                if let Some(row) = spellbook_row(id) {
                    input::spellbook_click(&state.0, row, shift, snap)
                } else {
                    input::click_snap(&mut state.0, id, snap)
                }
            } else if state.0.bags_open
                && shift
                && (soloroth_ui::state::id::BAG_BASE.0..soloroth_ui::state::id::BAG_BASE.0 + 128)
                    .contains(&id.0)
            {
                input::bag_shift_click(&state.0, id.0 - soloroth_ui::state::id::BAG_BASE.0)
            } else {
                input::click_snap(&mut state.0, id, snap)
            };
            if sinks.apply(action, state.0.glue_selected, &mut state.0) {
                exit.write(AppExit::Success);
            }
            if state.0.items_open {
                items_prefs::save(&items_prefs::ItemsPrefs::from_state(&state.0));
            }
            if state.0.teleport_open {
                tele_prefs::save(&tele_prefs::TelePrefs::from_state(&state.0));
            }
        }
    }
    if buttons.just_pressed(MouseButton::Right) {
        if let Some(id) = input::hit_test(&hits.0, pos.x, pos.y) {
            if let Some(row) = item_result_row(id) {
                click_consumed.0 = true;
                let action = input::right_click_item_result(&mut state.0, row);
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                items_prefs::save(&items_prefs::ItemsPrefs::from_state(&state.0));
            } else if let Some(row) = tele_result_row(id) {
                click_consumed.0 = true;
                let _ = input::right_click_tele_result(&mut state.0, row);
                tele_prefs::save(&tele_prefs::TelePrefs::from_state(&state.0));
            } else if state.0.keybind_open {
                if let Some(row) = keybind_row(id) {
                    click_consumed.0 = true;
                    let action = input::right_click_keybind_row(&state.0, row, snap);
                    let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                }
            } else if state.0.bags_open
                && (soloroth_ui::state::id::BAG_BASE.0..soloroth_ui::state::id::BAG_BASE.0 + 128)
                    .contains(&id.0)
            {
                click_consumed.0 = true;
                let action =
                    input::bag_right_click(&mut state.0, id.0 - soloroth_ui::state::id::BAG_BASE.0, snap);
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
            } else {
                let action = input::right_click_cmd(id);
                if action != Action::None {
                    click_consumed.0 = true;
                    let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                }
            }
        }
    }
}

fn spellbook_row(id: soloroth_ui::quad::HitId) -> Option<usize> {
    let base = soloroth_ui::product::hit::SPELL_CAST.0;
    if (base..base + 32).contains(&id.0) {
        Some((id.0 - base) as usize)
    } else {
        None
    }
}

fn keybind_row(id: soloroth_ui::quad::HitId) -> Option<usize> {
    let base = soloroth_ui::state::id::KEYBIND_ROW_BASE.0;
    if (base..base + 64).contains(&id.0) {
        Some((id.0 - base) as usize)
    } else {
        None
    }
}

fn item_result_row(id: soloroth_ui::quad::HitId) -> Option<usize> {
    let base = soloroth_ui::product::hit::ITEM_RESULT.0;
    if (base..base + 32).contains(&id.0) {
        Some((id.0 - base) as usize)
    } else {
        None
    }
}

fn tele_result_row(id: soloroth_ui::quad::HitId) -> Option<usize> {
    let base = soloroth_ui::product::hit::TELE_RESULT.0;
    if (base..base + 32).contains(&id.0) {
        Some((id.0 - base) as usize)
    } else {
        None
    }
}

fn native_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut key_events: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut state: ResMut<NativeState>,
    client: Res<State<ClientState>>,
    mut capture: ResMut<UiKeyboardCapture>,
    mut exit: MessageWriter<AppExit>,
    mut sinks: ActionSinks,
    frame_snap: Res<NativeFrameSnap>,
    layout: Option<Res<crate::bindings::LayoutNames>>,
) {
    if *client.get() != ClientState::InWorld {
        return;
    }

    if state.0.keybind_open && state.0.keybind_listen.is_some() {
        let Some(layout) = layout.as_deref() else {
            return;
        };
        for key in keys.get_just_pressed() {
            let Some(token) = crate::bindings::chord::walk_name(*key, layout) else {
                continue;
            };
            let action = input::keybind_listen_key(&mut state.0, &token, &frame_snap.0);
            if action != Action::None {
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
            }
            capture.consumed.push(*key);
            return;
        }
    }

    capture.typing = (state.0.items_open && state.0.item_search_focus)
        || (state.0.teleport_open && (state.0.tele_search_focus || state.0.tele_coords_focus))
        || (state.0.glue_create && state.0.glue_name_focus);

    // Search boxes own typing while focused (Escape still closes the panel).
    if state.0.items_open && state.0.item_search_focus && !keys.just_pressed(KeyCode::Escape) {
        use bevy::input::keyboard::Key;
        for ev in key_events.read() {
            if ev.state != bevy::input::ButtonState::Pressed {
                continue;
            }
            match &ev.logical_key {
                Key::Backspace => {
                    let _ = input::item_text_input(&mut state.0, "\u{8}");
                }
                Key::Enter => {
                    let action = input::item_submit(&mut state.0);
                    if action != Action::None {
                        let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                    }
                    items_prefs::save(&items_prefs::ItemsPrefs::from_state(&state.0));
                }
                Key::Character(c) => {
                    let _ = input::item_text_input(&mut state.0, c.as_str());
                }
                _ => {}
            }
        }
        if keys.just_pressed(KeyCode::ArrowLeft) {
            let _ = sinks.apply(
                input::click(&mut state.0, soloroth_ui::state::id::LIST_PREV),
                state.0.glue_selected,
                &mut state.0,
            );
        } else if keys.just_pressed(KeyCode::ArrowRight) {
            let _ = sinks.apply(
                input::click(&mut state.0, soloroth_ui::state::id::LIST_NEXT),
                state.0.glue_selected,
                &mut state.0,
            );
        }
        capture.consumed.extend([
            KeyCode::Backspace,
            KeyCode::Enter,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
        ]);
        return;
    }
    if state.0.glue_create && state.0.glue_name_focus && !keys.just_pressed(KeyCode::Escape) {
        use bevy::input::keyboard::Key;
        for ev in key_events.read() {
            if ev.state != bevy::input::ButtonState::Pressed {
                continue;
            }
            match &ev.logical_key {
                Key::Backspace => {
                    let _ = input::glue_name_input(&mut state.0, "\u{8}");
                }
                Key::Character(c) => {
                    let _ = input::glue_name_input(&mut state.0, c.as_str());
                }
                _ => {}
            }
        }
        capture.consumed.extend([KeyCode::Backspace, KeyCode::Enter]);
        return;
    }
    if state.0.teleport_open
        && (state.0.tele_search_focus || state.0.tele_coords_focus)
        && !keys.just_pressed(KeyCode::Escape)
    {
        use bevy::input::keyboard::Key;
        for ev in key_events.read() {
            if ev.state != bevy::input::ButtonState::Pressed {
                continue;
            }
            match &ev.logical_key {
                Key::Backspace => {
                    let _ = input::tele_text_input(&mut state.0, "\u{8}");
                }
                Key::Enter => {
                    let action = input::tele_submit(&mut state.0);
                    if action != Action::None {
                        let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                    }
                    tele_prefs::save(&tele_prefs::TelePrefs::from_state(&state.0));
                }
                Key::Character(c) => {
                    let _ = input::tele_text_input(&mut state.0, c.as_str());
                }
                _ => {}
            }
        }
        if keys.just_pressed(KeyCode::ArrowLeft) {
            let _ = sinks.apply(
                input::click(&mut state.0, soloroth_ui::state::id::LIST_PREV),
                state.0.glue_selected,
                &mut state.0,
            );
        } else if keys.just_pressed(KeyCode::ArrowRight) {
            let _ = sinks.apply(
                input::click(&mut state.0, soloroth_ui::state::id::LIST_NEXT),
                state.0.glue_selected,
                &mut state.0,
            );
        }
        capture.consumed.extend([
            KeyCode::Backspace,
            KeyCode::Enter,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
        ]);
        return;
    }
    key_events.clear();

    let action = if keys.just_pressed(KeyCode::Escape) {
        if soloroth_ui::modal::is_blocking(&frame_snap.0) {
            if soloroth_ui::modal::esc_declines(&frame_snap.0) {
                Action::ModalDecline
            } else {
                Action::None
            }
        } else {
            input::key(&mut state.0, "Escape")
        }
    } else if keys.just_pressed(KeyCode::KeyB) {
        input::key(&mut state.0, "b")
    } else if keys.just_pressed(KeyCode::KeyP) {
        input::key(&mut state.0, "p")
    } else if keys.just_pressed(KeyCode::KeyC) {
        input::key(&mut state.0, "c")
    } else if keys.just_pressed(KeyCode::KeyN) {
        input::key(&mut state.0, "n")
    } else if keys.just_pressed(KeyCode::KeyM) {
        input::key(&mut state.0, "m")
    } else if keys.just_pressed(KeyCode::KeyY) {
        input::key(&mut state.0, "y")
    } else if keys.just_pressed(KeyCode::KeyJ) {
        input::key(&mut state.0, "j")
    } else if keys.just_pressed(KeyCode::KeyI) {
        input::key(&mut state.0, "i")
    } else if keys.just_pressed(KeyCode::KeyO) {
        input::key(&mut state.0, "o")
    } else if keys.just_pressed(KeyCode::KeyH) {
        input::key(&mut state.0, "h")
    } else if keys.just_pressed(KeyCode::KeyL) {
        input::key(&mut state.0, "l")
    } else if keys.just_pressed(KeyCode::KeyG) {
        input::key(&mut state.0, "g")
    } else if let Some(i) = digit_action(&keys) {
        Action::ActionButton(i)
    } else {
        Action::None
    };

    let mut consumed = Vec::new();
    if action != Action::None {
        if keys.just_pressed(KeyCode::Escape) {
            consumed.push(KeyCode::Escape);
        }
        if sinks.apply(action, state.0.glue_selected, &mut state.0) {
            exit.write(AppExit::Success);
        }
    }

    let panel_open = state.0.esc_open
        || state.0.bags_open
        || state.0.spellbook_open
        || state.0.character_open
        || state.0.talents_open
        || state.0.map_open
        || state.0.options_open
        || state.0.keybind_open
        || state.0.dungeon_open
        || state.0.bots_open
        || state.0.farm_open
        || state.0.teleport_open
        || state.0.items_open
        || state.0.companions_open
        || state.0.achievements_open
        || state.0.gm_open;
    if panel_open || !consumed.is_empty() {
        capture.consumed.extend(consumed);
        if panel_open && keys.just_pressed(KeyCode::Escape) {
            capture.consumed.push(KeyCode::Escape);
        }
    }
}

/// Sort backpack slots by (class, quality desc, name) via SwapInvItem.
fn drain_bag_sort(
    mut req: ResMut<NativeBagSortReq>,
    bags: Res<NativeBagSlots>,
    commands: Option<Res<NetCommands>>,
    mut log: ResMut<NativeLog>,
) {
    if !req.0 {
        return;
    }
    req.0 = false;
    let Some(commands) = commands.as_ref() else {
        return;
    };
    // Only sort the currently shown page when it's the backpack (wire bag 255).
    let mut indexed: Vec<(usize, &BagSlot)> = bags
        .0
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.empty && s.wire_bag == 255)
        .collect();
    if indexed.len() < 2 {
        log.push("无需整理".into());
        return;
    }
    indexed.sort_by(|a, b| {
        a.1.class
            .cmp(&b.1.class)
            .then(b.1.quality.cmp(&a.1.quality))
            .then(a.1.name.cmp(&b.1.name))
    });
    // Selection-sort style swaps into wire slots of the packed prefix.
    let targets: Vec<u8> = indexed.iter().map(|(_, s)| s.wire_slot).collect();
    let mut desired: Vec<(u8, u64)> = indexed
        .iter()
        .map(|(_, s)| (s.wire_slot, s.guid))
        .collect();
    // Rebuild order: place sorted items into the lowest wire slots among occupied.
    let mut slots_sorted = targets.clone();
    slots_sorted.sort_unstable();
    for (i, &dst_slot) in slots_sorted.iter().enumerate() {
        let want_guid = indexed[i].1.guid;
        let Some(cur_i) = desired.iter().position(|&(_, g)| g == want_guid) else {
            continue;
        };
        let src_slot = desired[cur_i].0;
        if src_slot == dst_slot {
            continue;
        }
        let _ = commands.0.send(ClientCommand::SwapInvItem {
            src_slot,
            dst_slot,
        });
        // Reflect local desired for subsequent swaps this frame.
        if let Some(other) = desired.iter().position(|&(s, _)| s == dst_slot) {
            desired.swap(cur_i, other);
        } else {
            desired[cur_i].0 = dst_slot;
        }
    }
    log.push(format!("已整理 {} 格", indexed.len()));
}

/// Run queued bag clicks through the real item-use fork (equip / use / open / read / sell).
fn drain_bag_uses(
    mut uses: ResMut<NativeBagUses>,
    mut log: ResMut<NativeLog>,
    mut script: Option<NonSendMut<UiScript>>,
    mut item_use: ScriptItemUse,
) {
    let Some(script) = script.as_deref_mut() else {
        uses.0.clear();
        return;
    };
    for click in uses.0.drain(..) {
        if item_use.use_wire_slot(script, click.bag_index, click.slot, click.guid, true)
            && !click.name.is_empty()
        {
            log.push(format!("使用：{}", click.name));
        }
    }
}

fn drain_bar_presses(
    mut presses: ResMut<NativeBarPresses>,
    mut script: Option<NonSendMut<UiScript>>,
    mut action: ActionPress,
    mut attack_pending: ResMut<NativeAttackPending>,
) {
    for slot in presses.0.drain(..) {
        if native_press_slot(&mut action, script.as_deref_mut(), slot) {
            attack_pending.0 = true;
        }
    }
}

fn drain_native_attack(
    mut pending: ResMut<NativeAttackPending>,
    mut attack: AttackPress,
    selection: Res<crate::target::Selection>,
) {
    if !pending.0 {
        return;
    }
    pending.0 = false;
    let passed = selection.guid;
    if attack.pick_attack_at(passed, true).is_none() {
        return;
    }
    if let Some(guid) = attack.settle_attack() {
        attack.start_attack(guid);
    }
}

fn digit_action(keys: &ButtonInput<KeyCode>) -> Option<u32> {
    const MAP: [(KeyCode, u32); 12] = [
        (KeyCode::Digit1, 0),
        (KeyCode::Digit2, 1),
        (KeyCode::Digit3, 2),
        (KeyCode::Digit4, 3),
        (KeyCode::Digit5, 4),
        (KeyCode::Digit6, 5),
        (KeyCode::Digit7, 6),
        (KeyCode::Digit8, 7),
        (KeyCode::Digit9, 8),
        (KeyCode::Digit0, 9),
        (KeyCode::Minus, 10),
        (KeyCode::Equal, 11),
    ];
    for (k, i) in MAP {
        if keys.just_pressed(k) {
            return Some(i);
        }
    }
    None
}
