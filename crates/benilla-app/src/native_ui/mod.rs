//! Soloroth native UI host: paints [`soloroth_ui`] into [`UiQuads`], skips FrameXML when enabled.

mod actions;
mod addon_state;
mod items_prefs;
mod layout_prefs;
mod loot_fx;
mod snapshot;
mod tele_prefs;

pub(crate) use addon_state::{AchievementUiState, DungeonProgressSnap};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, RawHandleWrapper};
use soloroth_ui::input::{self, Action};
use soloroth_ui::quad::{Align, Frame as SoloFrame, HitId as SoloHitId};
use soloroth_ui::snapshot::BagSlot;
use soloroth_ui::state::UiState;
use soloroth_ui::{paint, Mode};

use benilla_assets::WorldAssets;
use benilla_protocol::messages::ACTION_KIND_MACRO;
use benilla_ui::order::{DrawLayer, Strata, ZKey};
use benilla_ui::script::{
    CharacterPaneFrame, EditAction, JustifyH, JustifyV, Outline, UiScript,
};
use benilla_ui::widget::{CharacterPane, CopyCamera, FrameHandle, FrameKind, ModelLight};

use crate::client_state::ClientState;
use crate::cvars::Cvars;
use crate::glue_session::roster::{IntroEyes, Roster};
use crate::minimap::{
    apply_default_mask, apply_square_mask, blips as minimap_blips, MinimapAssets, MinimapInside,
    MinimapSlot, MinimapWidget, MinimapZoom, SquareMinimapMask,
};
use crate::entities::{overhead_anchor, BoneAttach, OverheadFallback};
use crate::net::{CharPick, CharRequest, ClientCommand, Embodied, NetCommands, Objects, SelfGuid};
use crate::portrait::{PaneRequest, PaneRequests, PaneSync};
use crate::run_mode;
use crate::spell::ScriptCast;
use crate::textinput::{keymap, wayland_display, HostClipboard};
use crate::chr_classes::ChrRaceTable;
use crate::creature_type::CreatureTypeSources;
use crate::go_anim::GoAnim;
use crate::go_templates::{GameObjectTemplates, GoTemplate, Locks};
use crate::names::gated_rank;
use crate::query_cache::Ask;
use crate::target::{
    go_is_nearest, CreatureTypes, Hovered, HoveredObject, ScriptSelect, Selection,
};
use crate::ui_pass::project_overlay;
use benilla_world::view::WorldCamera;
use crate::ui_action::{native_press_slot, ActionBarSteps, ActionPress, AttackPress};
use crate::ui_chat::ChatWindows;
use crate::ui_party::GroupState;
use crate::ui_gossip::GossipState;
use crate::ui_items::ScriptItemUse;
use crate::ui_loot::LootState;
use loot_fx::NativeLootFx;
use crate::ui_bank::BankOpen;
use crate::ui_merchant::MerchantOpen;
use crate::ui_pass::{overlay_z, UiQuad, UiQuadAppend, UiQuads, UvRect};
use crate::ui_script::{NativeUiHits, PlayerUiClickConsumed, PlayerUiHover, UiKeyboardCapture};
use crate::ui_text::{layout_text_quads, measure_wrapped_rows, FontSpec, Justify, TextSeat, UiFontAtlas};
use crate::ui_trainer::TrainerOpen;

use snapshot::SnapSources;

#[derive(Resource, Default)]
struct NativeHits(SoloFrame);

/// Host-driven paperdoll booth for the native character panel (no FrameXML PlayerModel).
#[derive(Resource, Default)]
struct NativePaperdoll {
    pane: CharacterPane,
    /// Last frame's open flag — reopen asks for a fresh copy.
    was_open: bool,
}

/// Host-driven paperdoll booth for the observe panel (target unit; no FrameXML InspectModelFrame).
#[derive(Resource, Default)]
struct NativeInspect {
    pane: CharacterPane,
    was_open: bool,
}

#[derive(Resource)]
pub(crate) struct NativeState(pub(crate) UiState);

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

/// Queued wire ActionButton slots (0-based) from clicks / digit keys.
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

/// Queued paper-doll slot click: 0-based wire slot + optional item guid from the last paint
/// (used when item-target bind must not depend on a second store lookup).
#[derive(Clone, Copy, Debug)]
pub(crate) struct NativeInvClick {
    pub(crate) slot: u8,
    pub(crate) guid: Option<u64>,
}

/// Queued paper-doll slot clicks; item-target spells bind, else unequip.
#[derive(Resource, Default)]
pub(crate) struct NativeInvClicks(pub(crate) Vec<NativeInvClick>);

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

/// Set by BagSort action; drained to pack the merged bag grid by importance/quality.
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

/// One newly learned class spell queued for the top-of-screen toast.
#[derive(Clone, Debug, Default)]
pub(crate) struct NewSpellToast {
    pub spell_id: u32,
    pub name: String,
    pub icon: Option<String>,
}

/// Newly learned class spells flashing at the top (auto-trained on level-up).
/// Kept as a live list: the player may dismiss any of them with ×, or drag the
/// icon onto the action bar. `dismissed` marks ids dropped via Action so the UI
/// stops repainting them.
#[derive(Resource, Default)]
pub(crate) struct NativeNewSpellToast {
    pub spells: Vec<NewSpellToast>,
}

/// Position remembered before a tele / map jump (for「回到上次」).
#[derive(Resource, Default)]
pub(crate) struct NativeTeleBack {
    pub pos: Option<(u32, i32, i32, i32)>,
}

/// Last painted player wow position + map (for tele back / map jumps).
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
        "all" => "自动",
        "fight" => "半自动",
        _ => "挂机",
    }
}

/// Close NPC / profession windows from Escape / panel X (drained with `&mut World`).
#[derive(Resource, Default)]
struct NativeNpcCloseReq {
    loot: bool,
    merchant: bool,
    trainer: bool,
    gossip: bool,
    bank: bool,
    /// TradeSkill / Craft (manufacture or enchant) window.
    craft: bool,
}

impl NativeNpcCloseReq {
    fn any(&self) -> bool {
        self.loot || self.merchant || self.trainer || self.gossip || self.bank || self.craft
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
    cine: Option<Res<'w, crate::cinematic::Cinematic>>,
    cine_skip: ResMut<'w, NativeCinematicSkip>,
}

/// Unit token queued by a native click; drained with ScriptSelect alone (avoids B0002).
#[derive(Resource, Default)]
struct NativeSelectReq(pub Option<String>);

/// Follow token queued by the unit context menu; drained with FollowSteps alone.
#[derive(Resource, Default)]
struct NativeFollowReq(pub Option<String>);

/// Spell / craft cast queued by a native click; `trade_count` Some → DoTradeSkill.
#[derive(Resource, Default)]
struct NativeCastReqs(pub Vec<NativeCastReq>);

#[derive(Clone, Debug)]
struct NativeCastReq {
    spell_id: u32,
    /// `None` = ladder.send_spell; `Some(n)` = DoTradeSkill × n.
    trade_count: Option<u32>,
}

/// Clear party invite popup after AcceptGroup/DeclineGroup.
#[derive(Resource, Default)]
struct NativeClearPartyInvite(pub bool);

/// The native "skip the playing cinematic?" confirm is up; ESC opened it, the accept/decline
/// handler clears it. Kept separate from [`UiState`] so the world cinematic need not live in the
/// product-UI crate.
#[derive(Resource, Default)]
struct NativeCinematicSkip(pub bool);

/// Glue / chat / log / bag / talent / options sinks for a native click / key.
///
/// Does not hold ScriptSelect / ScriptCast / GroupState: those conflict with
/// loot_state via AttackSeam (B0002). Clicks queue NativeSelectReq / NativeCastReqs
/// / NativeClearPartyInvite instead; drains run next in the chain.
#[derive(SystemParam)]
struct ActionSinks<'w> {
    roster: Option<ResMut<'w, Roster>>,
    pick: Option<Res<'w, CharPick>>,
    eyes: IntroEyes<'w>,
    commands: Option<Res<'w, NetCommands>>,
    bar: ResMut<'w, NativeBarPresses>,
    log: ResMut<'w, NativeLog>,
    bags: Res<'w, NativeBagSlots>,
    bag_uses: ResMut<'w, NativeBagUses>,
    inv_clicks: ResMut<'w, NativeInvClicks>,
    talents: Res<'w, NativeTalentIds>,
    spells: Res<'w, NativeSpellIds>,
    craft_ids: Res<'w, NativeCraftIds>,
    loot_state: Option<ResMut<'w, LootState>>,
    loot_cfg: Option<ResMut<'w, crate::ui_loot::LootConfig>>,
    loot_fx: Option<ResMut<'w, NativeLootFx>>,
    merchant: Option<Res<'w, MerchantOpen>>,
    trainer: Option<Res<'w, TrainerOpen>>,
    gossip: Option<Res<'w, GossipState>>,
    bank: Option<Res<'w, BankOpen>>,
    self_guid: Res<'w, SelfGuid>,
    farm: ResMut<'w, NativeFarm>,
    npc_close: ResMut<'w, NativeNpcCloseReq>,
    cvars: Option<ResMut<'w, Cvars>>,
    tele_back: ResMut<'w, NativeTeleBack>,
    player_pos: Res<'w, NativePlayerPos>,
    map_zones: Res<'w, NativeMapZones>,
    bag_sort: ResMut<'w, NativeBagSortReq>,
    glue_cat: Res<'w, NativeGlueCatalog>,
    aura_ids: Res<'w, NativeAuraIds>,
    select_req: ResMut<'w, NativeSelectReq>,
    follow_req: ResMut<'w, NativeFollowReq>,
    cast_reqs: ResMut<'w, NativeCastReqs>,
    clear_party: ResMut<'w, NativeClearPartyInvite>,
    action_bar: ActionBarSteps<'w>,
    frame_snap: Res<'w, NativeFrameSnap>,
    new_spells: ResMut<'w, NativeNewSpellToast>,
    script: Option<NonSendMut<'w, UiScript>>,
    items: Option<Res<'w, crate::items::Items>>,
    death_net: Option<ResMut<'w, crate::death::DeathNet>>,
    death_latches: Option<ResMut<'w, crate::death::DeathLatches>>,
    pending_use: Option<ResMut<'w, crate::ui_bind_confirm::PendingBindOnUse>>,
    pending_enchant: Option<ResMut<'w, crate::spell::targeting::PendingEnchantConfirm>>,
    enchant_req: Option<ResMut<'w, crate::spell::targeting::NativeEnchantModalReq>>,
    binder: Option<ResMut<'w, crate::ui_binder::BinderState>>,
    talent_wipe: Option<ResMut<'w, crate::ui_talent_wipe::TalentWipeState>>,
    cine_skip: ResMut<'w, NativeCinematicSkip>,
    session_posts: Option<Res<'w, crate::ui_logout::SessionPosts>>,
}

impl ActionSinks<'_> {
    fn apply(&mut self, action: Action, selected: usize, state: &mut UiState) -> bool {
        if self.apply_destroy_modal(&action, state) {
            return false;
        }
        if self.apply_cinematic_skip_modal(&action) {
            return false;
        }
        if self.apply_glue_delete_modal(&action, state) {
            return false;
        }
        // Delete is destructive: arm the second-confirm modal instead of deleting directly.
        // Accepting it calls `DeleteCharacter` (handled in `apply_glue_delete_modal` above).
        if let Action::GlueDelete = action {
            let name = self
                .roster
                .as_deref()
                .and_then(|r| r.chars.get(selected).map(|c| c.name.clone()))
                .unwrap_or_default();
            state.pending_glue_delete = Some(soloroth_ui::state::PendingGlueDelete {
                name,
                index: selected + 1,
            });
            return false;
        }
        if matches!(
            action,
            Action::GlueCreate | Action::GlueSyncCreate
        ) {
            if let Some(script) = self.script.as_deref_mut() {
                if matches!(action, Action::GlueCreate) {
                    let _ = script.run(r#"SetGlueScreen("charcreate")"#);
                }
                sync_glue_create_booth(script, state);
            }
        }
        if let Action::GlueCreateOk = action {
            let Some(pick) = self.pick.as_deref() else {
                self.log.push("创角目录未就绪".into());
                return false;
            };
            let race = self.glue_cat.races.get(state.glue_race_i).map(|(id, ..)| *id);
            let class = race.and_then(|rid| {
                self.glue_cat
                    .classes
                    .get(&rid)
                    .and_then(|cs| cs.get(state.glue_class_i).map(|(id, ..)| *id))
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
            if let Some(script) = self.script.as_deref_mut() {
                let _ = script.run(r#"SetGlueScreen("charselect")"#);
            }
            return false;
        }
        let save_layout = matches!(action, Action::ClosePanel);
        let quit = actions::apply(
            action,
            selected,
            self.roster.as_deref_mut(),
            self.pick.as_deref(),
            &self.eyes,
            self.commands.as_deref(),
            &mut self.bar,
            &mut self.log,
            &self.bags,
            &mut self.bag_uses,
            &mut self.inv_clicks,
            &self.talents,
            &self.spells,
            &self.craft_ids,
            self.loot_state.as_deref_mut(),
            self.loot_cfg.as_deref_mut(),
            self.loot_fx.as_deref_mut(),
            self.merchant.as_deref(),
            self.trainer.as_deref(),
            self.gossip.as_deref(),
            self.bank.as_deref(),
            self.self_guid.0,
            &mut self.farm,
            &mut self.npc_close,
            self.cvars.as_deref_mut(),
            &mut self.tele_back,
            &self.player_pos,
            &self.map_zones,
            &mut self.bag_sort,
            &self.aura_ids,
            &mut self.select_req,
            &mut self.follow_req,
            &mut self.cast_reqs,
            &mut self.clear_party,
            Some(&mut self.action_bar),
            Some(&self.frame_snap.0),
            &mut self.new_spells,
            self.script.as_deref_mut(),
            self.items.as_deref(),
            self.death_net.as_deref_mut(),
            self.death_latches.as_deref_mut(),
            self.pending_use.as_deref_mut(),
            self.pending_enchant.as_deref_mut(),
            self.enchant_req.as_deref_mut(),
            self.binder.as_deref_mut(),
            self.talent_wipe.as_deref_mut(),
        );
        if save_layout {
            layout_prefs::save(&layout_prefs::LayoutPrefs::from_state(state));
        }
        quit
    }

    /// Native `DELETE_ITEM` accept / decline: send destroy or clear the cursor hold.
    /// Returns true when the modal kind was destroy (caller skips the shared modal path).
    fn apply_destroy_modal(&mut self, action: &Action, state: &mut UiState) -> bool {
        let accept = match action {
            Action::ModalAccept => true,
            Action::ModalDecline => false,
            _ => return false,
        };
        let Some(soloroth_ui::snapshot::ConfirmKind::DestroyItem {
            wire_bag,
            wire_slot,
            count,
        }) = self.frame_snap.0.modal.as_ref().map(|m| m.kind.clone())
        else {
            return false;
        };
        let name = state
            .pending_destroy
            .as_ref()
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "物品".into());
        if accept {
            if let Some(c) = self.commands.as_ref() {
                let _ = c.0.send(ClientCommand::DestroyItem {
                    bag_index: wire_bag,
                    slot: wire_slot,
                    count,
                });
                self.log.push(format!("销毁：{name}"));
            } else {
                self.log.push("销毁失败：无网络".into());
            }
        } else {
            self.log.push("取消销毁".into());
        }
        state.pending_destroy = None;
        state.drag = None;
        state.drag_icon = None;
        state.content_drag = None;
        true
    }

    /// Native ESC-confirm for a playing cinematic: accept posts the skip (the cinematic chain's
    /// `take_stop` pays it), decline keeps the shot running. Returns true when the modal kind was
    /// `CinematicSkip` so the caller skips the shared modal path.
    fn apply_cinematic_skip_modal(&mut self, action: &Action) -> bool {
        let accept = match action {
            Action::ModalAccept => true,
            Action::ModalDecline => false,
            _ => return false,
        };
        let Some(soloroth_ui::snapshot::ConfirmKind::CinematicSkip) =
            self.frame_snap.0.modal.as_ref().map(|m| m.kind.clone())
        else {
            return false;
        };
        if accept {
            if let Some(posts) = self.session_posts.as_deref() {
                posts.request_stop_cinematic();
                self.log.push("已跳过过场动画".into());
            } else {
                self.log.push("跳过失败：无会话".into());
            }
        } else {
            self.log.push("继续播放过场动画".into());
        }
        self.cine_skip.0 = false;
        true
    }

    /// Glue character-delete second confirm: accepting calls `DeleteCharacter(index)` (the glue
    /// manager then shows its own status dialog and refreshes the roster); decline just clears the
    /// arm. Returns true when the modal kind was `DeleteCharacter` so the caller skips the shared
    /// modal path.
    fn apply_glue_delete_modal(&mut self, action: &Action, state: &mut UiState) -> bool {
        let accept = match action {
            Action::ModalAccept => true,
            Action::ModalDecline => false,
            _ => return false,
        };
        let Some(soloroth_ui::snapshot::ConfirmKind::DeleteCharacter) =
            self.frame_snap.0.modal.as_ref().map(|m| m.kind.clone())
        else {
            return false;
        };
        let Some(p) = state.pending_glue_delete.take() else {
            return true;
        };
        if accept {
            if let Some(script) = self.script.as_deref_mut() {
                match script.run(&format!("DeleteCharacter({})", p.index)) {
                    Ok(_) => self.log.push(format!("删除角色：{}", p.name)),
                    Err(e) => self.log.push(format!("删除失败：{e}")),
                }
            } else {
                self.log.push("删除失败：脚本未就绪".into());
            }
        } else {
            self.log.push("取消删除".into());
        }
        true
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
            .init_resource::<NativeNewSpellToast>()
            .init_resource::<NativeLootFx>()
            .init_resource::<NativeTeleBack>()
            .init_resource::<NativePlayerPos>()
            .init_resource::<NativeMapZones>()
            .init_resource::<NativeNpcCloseReq>()
            .init_resource::<NativeBarPresses>()
            .init_resource::<NativeBagSlots>()
            .init_resource::<NativeBagUses>()
            .init_resource::<NativeInvClicks>()
            .init_resource::<NativeTalentIds>()
            .init_resource::<NativeSpellIds>()
            .init_resource::<NativeCraftIds>()
            .init_resource::<NativeBagSortReq>()
            .init_resource::<NativeAuraIds>()
            .init_resource::<NativeFrameSnap>()
            .init_resource::<NativeGlueCatalog>()
            .init_resource::<NativeAttackPending>()
            .init_resource::<NativeSelectReq>()
            .init_resource::<NativeFollowReq>()
            .init_resource::<NativeCastReqs>()
            .init_resource::<NativeClearPartyInvite>()
            .init_resource::<NativeCinematicSkip>()
            .init_resource::<NativePaperdoll>()
            .init_resource::<NativeInspect>()
            // Paint must sit in [`UiQuadAppend`]: overlays clear before that set and the mesh
            // rebuilds after it. Pointer/keys need this frame's hit list, so they follow paint.
            // Seat the minimap before `emit_minimap` so tiles/blips land in the chrome hole.
            // Paperdoll: steal booth answers before the VM feed drains them, then append a
            // synthetic CharacterPane + PaneRequest before sync_panes builds the copy.
            .add_systems(
                Update,
                (
                    apply_native_paperdoll_answers
                        .run_if(native_on)
                        .before(crate::ui_panes::feed_character_panes),
                    apply_native_inspect_answers
                        .run_if(native_on)
                        .before(crate::ui_panes::feed_character_panes),
                    seat_native_paperdoll
                        .run_if(native_on)
                        .after(crate::ui_panes::feed_character_panes)
                        .before(PaneSync),
                    seat_native_inspect
                        .run_if(native_on)
                        .after(crate::ui_panes::feed_character_panes)
                        .before(PaneSync),
                    seat_glue_create_catalog.run_if(native_on),
                    seat_native_minimap
                        .run_if(native_on)
                        .in_set(UiQuadAppend)
                        .before(crate::minimap::MinimapEmit),
                    // After blip emit so this frame's `MinimapBlipHover` feeds the native tip.
                    native_paint
                        .run_if(native_on)
                        .in_set(UiQuadAppend)
                        .after(crate::minimap::MinimapEmit),
                ),
            )
            .add_systems(
                Update,
                (
                    drain_chat_tee.run_if(native_on),
                    loot_fx::drain_loot_fx_tee.run_if(native_on),
                    loot_fx::tick_loot_fx.run_if(native_on),
                    tick_ach_toast.run_if(native_on),
                    sync_farm_money.run_if(native_on),
                    drain_npc_closes.run_if(native_on),
                    native_pointer.run_if(native_on),
                    sync_native_ime.run_if(native_on),
                    native_ime.run_if(native_on),
                    native_keys.run_if(native_on),
                    drain_native_select.run_if(native_on),
                    drain_native_follow.run_if(native_on),
                    drain_native_casts.run_if(native_on),
                    drain_native_clear_party.run_if(native_on),
                    drain_bag_uses.run_if(native_on),
                    drain_inv_clicks.run_if(native_on),
                    drain_bag_sort.run_if(native_on),
                    drain_bar_presses.run_if(native_on),
                    // Profession openers land in TradeSkillOpens via send_spell; open the book
                    // after both spellbook casts and action-bar presses (Lua path does this in
                    // script_calls).
                    drain_trade_skill_opens.run_if(native_on),
                    drain_native_attack.run_if(native_on),
                )
                    .chain()
                    .after(native_paint),
            )
            // Kept out of the 20-system chain above; still after bag/equip item-target drains.
            .add_systems(
                Update,
                drain_native_enchant_confirm
                    .run_if(native_on)
                    .after(drain_inv_clicks),
            );
    }
}

fn drain_native_select(mut req: ResMut<NativeSelectReq>, mut select: ScriptSelect) {
    let Some(token) = req.0.take() else {
        return;
    };
    let _ = select.select(benilla_ui::script::SelectionRequest::Unit(token));
}

fn drain_native_follow(
    mut req: ResMut<NativeFollowReq>,
    mut follow: crate::target::FollowSteps,
    mut log: ResMut<NativeLog>,
) {
    let Some(token) = req.0.take() else {
        return;
    };
    use crate::player::FollowRequest;
    use crate::target::FollowStart;
    match follow.start(&FollowRequest::Unit(token)) {
        FollowStart::Started { guid, name, .. } => {
            follow.arm(guid, name.clone());
            log.push(format!("跟随：{name}"));
        }
        FollowStart::Refused(key) => {
            log.push(format!("无法跟随（{key}）"));
        }
        FollowStart::Silent => {}
    }
}

fn drain_native_casts(
    mut reqs: ResMut<NativeCastReqs>,
    mut cast: ScriptCast,
    mut script: Option<NonSendMut<UiScript>>,
) {
    for req in reqs.0.drain(..) {
        if let Some(count) = req.trade_count {
            // Lua DoTradeSkill arms the Create All repeat ahead of the cast (`0x500307`).
            if let Some(script) = script.as_deref_mut() {
                script.arm_trade_skill_repeat(req.spell_id, count);
            }
            crate::ui_tradeskill::do_trade_skill(&mut cast, req.spell_id, count);
        } else {
            let ctx = cast.targeting.context();
            cast.ladder.send_spell(req.spell_id, &ctx, false);
        }
    }
}

/// Apply intercepted profession openers (`TradeSkillOpens`) after native casts / bar presses.
fn drain_trade_skill_opens(
    mut steps: crate::ui_tradeskill::TradeSkillSteps,
    mut script: Option<NonSendMut<UiScript>>,
) {
    let Some(script) = script.as_deref_mut() else {
        return;
    };
    let _ = steps.toggle_opens(script);
}

fn drain_native_clear_party(
    mut flag: ResMut<NativeClearPartyInvite>,
    mut party: Option<ResMut<GroupState>>,
) {
    if !flag.0 {
        return;
    }
    flag.0 = false;
    if let Some(party) = party.as_mut() {
        party.pending_invite = None;
    }
}

fn native_on() -> bool {
    run_mode::native_ui()
}

/// Apply last frame's booth answers to the native paperdoll before the VM feed drains them.
fn apply_native_paperdoll_answers(
    mut answers: ResMut<crate::ui_panes::PaneAnswers>,
    mut native: ResMut<NativePaperdoll>,
) {
    let h = FrameHandle::native_paperdoll();
    answers.built.retain(|&(handle, build)| {
        if handle == h {
            native.pane.copy_built(build);
            false
        } else {
            true
        }
    });
    answers.missed.retain(|&(handle, build)| {
        if handle == h {
            native.pane.copy_missed(build);
            false
        } else {
            true
        }
    });
    answers.finished.retain(|&(handle, build, serial)| {
        if handle == h {
            native.pane.finished(build, serial);
            false
        } else {
            true
        }
    });
}

/// Seat a synthetic PlayerModel booth in the character panel's well.
fn seat_native_paperdoll(
    state: Res<NativeState>,
    self_guid: Res<SelfGuid>,
    mut native: ResMut<NativePaperdoll>,
    mut panes: ResMut<crate::ui_panes::CharacterPanes>,
    mut requests: ResMut<PaneRequests>,
    windows: Query<&Window, With<PrimaryWindow>>,
    client: Res<State<ClientState>>,
) {
    let open = *client.get() == ClientState::InWorld && state.0.character_open;
    let guid = self_guid.0.unwrap_or(0);
    if !open || guid == 0 {
        native.was_open = false;
        return;
    }
    let Ok(win) = windows.single() else {
        return;
    };
    let mut snap = soloroth_ui::snapshot::Snapshot::default();
    snap.screen_w = win.width();
    snap.screen_h = win.height();
    let Some(well) = soloroth_ui::panels::character_model_rect(&state.0, &snap) else {
        native.was_open = false;
        return;
    };

    if native.pane.guid != guid {
        native.pane.guid = guid;
        native.pane.display = 0;
        native.pane.request_build();
    } else if !native.was_open {
        native.pane.request_build();
    }
    native.was_open = true;

    let dpi = win.resolution.scale_factor() as f32;
    let size_px = UVec2::new(
        (well.w * dpi).round().max(1.0) as u32,
        (well.h * dpi).round().max(1.0) as u32,
    );
    // Same z band as the well chrome (Z+3 = 253); slots at Z+4 draw above the model edges.
    let z_key = overlay_z::native_layer(253);
    let handle = FrameHandle::native_paperdoll();
    requests.insert(
        handle,
        PaneRequest {
            rect: Rect::new(well.x, well.y, well.right(), well.bottom()),
            z_key,
            alpha: 1.0,
            clip: None,
            size_px,
            units: Default::default(),
        },
    );
    panes.rows.push(CharacterPaneFrame {
        handle,
        kind: FrameKind::PlayerModel,
        name: Some("SolorothCharModel".into()),
        guid: native.pane.guid,
        display: native.pane.display,
        builds: native.pane.builds,
        pending: native.pane.pending(),
        copy: native.pane.copy,
        file: false,
        camera: CopyCamera::Pane,
        facing: state.0.char_model_facing,
        light: ModelLight::character(),
        fog: None,
    });
}

/// Apply last frame's booth answers to the observe paperdoll before the VM feed drains them.
fn apply_native_inspect_answers(
    mut answers: ResMut<crate::ui_panes::PaneAnswers>,
    mut native: ResMut<NativeInspect>,
) {
    let h = FrameHandle::native_inspect();
    answers.built.retain(|&(handle, build)| {
        if handle == h {
            native.pane.copy_built(build);
            false
        } else {
            true
        }
    });
    answers.missed.retain(|&(handle, build)| {
        if handle == h {
            native.pane.copy_missed(build);
            false
        } else {
            true
        }
    });
    answers.finished.retain(|&(handle, build, serial)| {
        if handle == h {
            native.pane.finished(build, serial);
            false
        } else {
            true
        }
    });
}

/// Seat a synthetic PlayerModel booth in the observe panel's well (current inspect target).
fn seat_native_inspect(
    state: Res<NativeState>,
    frame_snap: Res<NativeFrameSnap>,
    mut native: ResMut<NativeInspect>,
    mut panes: ResMut<crate::ui_panes::CharacterPanes>,
    mut requests: ResMut<PaneRequests>,
    windows: Query<&Window, With<PrimaryWindow>>,
    client: Res<State<ClientState>>,
) {
    let open = *client.get() == ClientState::InWorld && state.0.inspect_open;
    let guid = frame_snap
        .0
        .inspect
        .as_ref()
        .map(|i| i.guid)
        .filter(|g| *g != 0)
        .or_else(|| {
            frame_snap
                .0
                .target
                .exists
                .then_some(frame_snap.0.target.guid)
                .filter(|g| *g != 0)
        })
        .unwrap_or(0);
    if !open || guid == 0 {
        native.was_open = false;
        return;
    }
    let Ok(win) = windows.single() else {
        return;
    };
    let mut snap = soloroth_ui::snapshot::Snapshot::default();
    snap.screen_w = win.width();
    snap.screen_h = win.height();
    let Some(well) = soloroth_ui::panels::inspect_model_rect(&state.0, &snap) else {
        native.was_open = false;
        return;
    };

    if native.pane.guid != guid {
        native.pane.guid = guid;
        native.pane.display = 0;
        native.pane.request_build();
    } else if !native.was_open {
        native.pane.request_build();
    }
    native.was_open = true;

    let dpi = win.resolution.scale_factor() as f32;
    let size_px = UVec2::new(
        (well.w * dpi).round().max(1.0) as u32,
        (well.h * dpi).round().max(1.0) as u32,
    );
    let z_key = overlay_z::native_layer(253);
    let handle = FrameHandle::native_inspect();
    requests.insert(
        handle,
        PaneRequest {
            rect: Rect::new(well.x, well.y, well.right(), well.bottom()),
            z_key,
            alpha: 1.0,
            clip: None,
            size_px,
            units: Default::default(),
        },
    );
    panes.rows.push(CharacterPaneFrame {
        handle,
        kind: FrameKind::PlayerModel,
        name: Some("SolorothInspectModel".into()),
        guid: native.pane.guid,
        display: native.pane.display,
        builds: native.pane.builds,
        pending: native.pane.pending(),
        copy: native.pane.copy,
        file: false,
        camera: CopyCamera::Pane,
        facing: state.0.char_model_facing,
        light: ModelLight::character(),
        fog: None,
    });
}

/// Persist a wheel zoom step through the live outdoor / indoor CVar (0..=5).
fn apply_minimap_zoom_delta(
    cvars: Option<&mut Cvars>,
    zoom: &MinimapZoom,
    inside: bool,
    delta: i8,
) {
    let Some(cvars) = cvars else {
        return;
    };
    let (cur, key) = if inside {
        (zoom.inside, "minimapInsideZoom")
    } else {
        (zoom.outdoor, "minimapZoom")
    };
    // Same six levels as `Minimap:SetZoom` / `MINIMAP_ZOOM_LEVELS`.
    let next = (cur as i32 + i32::from(delta)).clamp(0, 5) as u32;
    if next != cur {
        let _ = cvars.set(key, &next.to_string());
    }
}

/// Park the Adapta-default minimap slot so [`crate::minimap::emit_minimap`] draws tiles.
fn seat_native_minimap(
    mut widget: ResMut<MinimapWidget>,
    zoom: Res<MinimapZoom>,
    windows: Query<&Window, With<PrimaryWindow>>,
    client: Res<State<ClientState>>,
    mut assets: Option<ResMut<MinimapAssets>>,
    square: Option<Res<SquareMinimapMask>>,
) {
    if *client.get() != ClientState::InWorld {
        widget.0 = None;
        // Stock circular disc again so a FrameXML fallback is not stuck on the square clip.
        if let Some(ref mut assets) = assets {
            apply_default_mask(assets);
        }
        return;
    }
    let Ok(win) = windows.single() else {
        return;
    };
    let w = win.width();
    // Match soloroth-ui Adapta seat (Bevy Rect = min/max).
    let seat = soloroth_ui::hud::minimap_seat(w);
    let mm = Rect::new(seat.x, seat.y, seat.x + seat.w, seat.y + seat.h);
    // Chrome in soloroth-ui uses z≈90; tiles sit just above that hole.
    let z = overlay_z::native_layer(91);
    widget.0 = Some(MinimapSlot {
        rect: mm,
        z,
        zoom: zoom.outdoor,
        inside_zoom: zoom.inside,
        alpha: 1.0,
    });
    // pfUI Adapta: square hole, not the stock circular MinimapMask.
    if let (Some(ref mut assets), Some(square)) = (assets.as_mut(), square.as_ref()) {
        apply_square_mask(assets, &square.0);
    }
}

/// Races / class lists / look counts for the native create screen (from DBC catalog).
#[derive(Resource, Default)]
struct NativeGlueCatalog {
    /// (id, localized name, ChrRaces fileString, FactionGroup InternalName).
    races: Vec<(u8, String, String, String)>,
    /// race_id → (id, name, ChrClasses file).
    classes: std::collections::HashMap<u8, Vec<(u8, String, String)>>,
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
        .map(|r| {
            let faction = r
                .faction
                .as_ref()
                .map(|(_, internal)| internal.clone())
                .unwrap_or_default();
            (r.id, r.name.clone(), r.file.clone(), faction)
        })
        .collect();
    cat.classes.clear();
    for (race_id, class_ids) in &catalog.class_lists {
        let list: Vec<(u8, String, String)> = class_ids
            .iter()
            .filter_map(|&cid| {
                let c = catalog.classes.get(&cid)?;
                Some((cid, c.name.clone(), c.file.clone()))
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

/// Push native create dials into the glue create booth (1-based SetSelected* / Cycle*).
fn sync_glue_create_booth(script: &mut UiScript, state: &UiState) {
    let _ = script.run(&format!("SetSelectedRace({})", state.glue_race_i + 1));
    let _ = script.run(&format!("SetSelectedSex({})", state.glue_sex as usize + 1));
    let _ = script.run(&format!("SetSelectedClass({})", state.glue_class_i + 1));
    let dials = [
        state.glue_skin,
        state.glue_face,
        state.glue_hair,
        state.glue_hair_color,
        state.glue_facial,
    ];
    for (which, &target) in dials.iter().enumerate() {
        for _ in 0..target {
            let _ = script.run(&format!("CycleCharCustomization({}, 1)", which + 1));
        }
    }
}

/// Push native glue booth yaw into the select / create facing cell (degrees).
fn sync_glue_model_facing(script: &mut UiScript, state: &UiState) {
    let deg = f64::from(state.glue_model_facing.to_degrees());
    if state.glue_create {
        let _ = script.run(&format!("SetCharacterCreateFacing({deg})"));
    } else {
        let _ = script.run(&format!("SetCharacterSelectFacing({deg})"));
    }
}

/// Seed [`UiState::glue_model_facing`] from the glue VM's select / create cell.
fn seed_glue_model_facing(script: &UiScript, state: &mut UiState) {
    state.glue_model_facing = if state.glue_create {
        script.glue_create_facing()
    } else {
        script.glue_select_cells().facing
    };
}

/// Native bag/bank drop-on-world destroy confirm (stock `DELETE_ITEM` / `DELETE_GOOD_ITEM`).
fn fill_destroy_modal(snap: &mut soloroth_ui::snapshot::Snapshot, state: &UiState) {
    if snap.modal.is_some() {
        return;
    }
    let Some(p) = state.pending_destroy.as_ref() else {
        return;
    };
    let name = if p.name.is_empty() {
        "物品".to_string()
    } else {
        p.name.clone()
    };
    // Quality 3+ (rare) gets the stronger copy; solo UI skips the stock "type DELETE" edit box.
    let body = if p.quality >= 3 {
        format!("「{name}」是珍稀物品，销毁后无法恢复。确定要销毁吗？")
    } else {
        format!("确定要销毁「{name}」吗？")
    };
    snap.modal = Some(soloroth_ui::snapshot::ConfirmDialogSnap {
        kind: soloroth_ui::snapshot::ConfirmKind::DestroyItem {
            wire_bag: p.wire_bag,
            wire_slot: p.wire_slot,
            count: p.count,
        },
        title: "销毁物品".into(),
        body,
        ok: "销毁".into(),
        cancel: Some("取消".into()),
        alt: None,
        icon: p.icon.clone(),
        ok_enabled: true,
    });
}

/// Second confirmation before deleting a glue character: `Action::GlueDelete` arms
/// [`UiState::pending_glue_delete`]; accepting calls the glue VM's `DeleteCharacter(index)`.
fn fill_glue_delete_modal(snap: &mut soloroth_ui::snapshot::Snapshot, state: &UiState) {
    if snap.modal.is_some() {
        return;
    }
    let Some(p) = state.pending_glue_delete.as_ref() else {
        return;
    };
    let name = if p.name.is_empty() {
        "该角色".to_string()
    } else {
        p.name.clone()
    };
    snap.modal = Some(soloroth_ui::snapshot::ConfirmDialogSnap {
        kind: soloroth_ui::snapshot::ConfirmKind::DeleteCharacter,
        title: "删除角色".into(),
        body: format!("确定要删除角色「{name}」吗？删除后无法恢复。"),
        ok: "删除".into(),
        cancel: Some("取消".into()),
        alt: None,
        icon: None,
        ok_enabled: true,
    });
}

/// Native ESC-confirm to skip a playing in-world cinematic (race intro / a scene fly-by). The
/// dialog is opened by [`native_keys`] on ESC and applied in `ActionSinks::apply`; this only
/// keeps it on screen while the shot plays, and drops it if the cinematic ends on its own.
fn fill_cinematic_skip_modal(
    snap: &mut soloroth_ui::snapshot::Snapshot,
    cine: Option<&crate::cinematic::Cinematic>,
    pending: &mut NativeCinematicSkip,
) {
    if snap.modal.is_some() {
        return;
    }
    if !pending.0 {
        return;
    }
    if cine.is_some_and(|c| c.is_playing()) {
        snap.modal = Some(soloroth_ui::snapshot::ConfirmDialogSnap {
            kind: soloroth_ui::snapshot::ConfirmKind::CinematicSkip,
            title: "跳过动画".into(),
            body: "是否跳过当前动画播放？".into(),
            ok: "跳过".into(),
            cancel: Some("取消".into()),
            alt: None,
            icon: None,
            ok_enabled: true,
        });
    } else {
        // The cinematic ended (naturally or already skipped) while the dialog was up.
        pending.0 = false;
    }
}

/// Mirror stock `GlueDialog` into the Adapta modal (paint is muted on the GlueXML frame).
fn fill_glue_dialog(snap: &mut soloroth_ui::snapshot::Snapshot, script: &UiScript) {
    let Ok((shown, which, text, btn1, btn2, btn3)) = script.eval::<(
        bool,
        String,
        String,
        String,
        String,
        String,
    )>(
        r#"
local shown = GlueDialog and GlueDialog:IsShown() == 1
if not shown then return false, '', '', '', '', '' end
local which = GlueDialog.which or ''
local text = ''
if GlueDialogText and GlueDialogText:IsShown() then
  text = GlueDialogText:GetText() or ''
elseif GlueDialogHTML and GlueDialogHTML:IsShown() then
  text = GlueDialogHTML:GetText() or ''
end
local b1 = (GlueDialogButton1 and GlueDialogButton1:IsShown() == 1)
  and (GlueDialogButton1:GetText() or '') or ''
local b2 = (GlueDialogButton2 and GlueDialogButton2:IsShown() == 1)
  and (GlueDialogButton2:GetText() or '') or ''
local b3 = (GlueDialogButton3 and GlueDialogButton3:IsShown() == 1)
  and (GlueDialogButton3:GetText() or '') or ''
return shown, which, text, b1, b2, b3
"#,
    ) else {
        return;
    };
    if !shown {
        return;
    }
    let title = match which.as_str() {
        "CANCEL" | "QUEUED_WITH_FCM" => "请稍候",
        _ => "提示",
    };
    let ok = if btn1.is_empty() {
        "确定".to_string()
    } else {
        btn1
    };
    let cancel = if btn2.is_empty() {
        None
    } else {
        Some(btn2)
    };
    let alt = if btn3.is_empty() { None } else { Some(btn3) };
    snap.modal = Some(soloroth_ui::snapshot::ConfirmDialogSnap {
        kind: soloroth_ui::snapshot::ConfirmKind::GlueDialog,
        title: title.into(),
        body: text,
        ok,
        cancel,
        alt,
        icon: None,
        ok_enabled: true,
    });
}

fn fill_glue_create(snap: &mut soloroth_ui::snapshot::Snapshot, state: &mut UiState, cat: &NativeGlueCatalog) {
    snap.create_races = cat
        .races
        .iter()
        .map(|(id, name, file, faction)| soloroth_ui::snapshot::CreateRaceSnap {
            id: *id,
            name: name.clone(),
            file: file.clone(),
            faction: faction.clone(),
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
        .map(|(id, name, file)| soloroth_ui::snapshot::CreateClassSnap { id, name, file })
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
    if req.craft {
        if let Some(mut open) = world.get_resource_mut::<crate::ui_tradeskill::TradeSkillOpen>() {
            open.line = None;
        }
        if let Some(mut open) = world.get_resource_mut::<crate::ui_craft::CraftOpen>() {
            open.line = None;
        }
        if let Some(mut script) = world.get_non_send_resource_mut::<UiScript>() {
            script.set_trade_skill(None);
            script.set_craft(None);
        }
    }
}

/// World picks the native tooltip reads when the pointer is not over UI.
#[derive(SystemParam)]
struct WorldMouseover<'w, 's> {
    hovered: Res<'w, Hovered>,
    hovered_go: Res<'w, HoveredObject>,
    go_templates: Option<Res<'w, GameObjectTemplates>>,
    locks: Option<Res<'w, Locks>>,
    anims: Query<'w, 's, &'static GoAnim>,
    creature_types: Option<Res<'w, CreatureTypes>>,
    races: Option<Res<'w, ChrRaceTable>>,
}

/// Camera / unit geometry for projecting the selected target's overhead HP.
#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
struct TargetOverheadView<'w, 's> {
    camera: Query<'w, 's, (&'static Camera, &'static Transform), With<WorldCamera>>,
    me: Query<'w, 's, &'static Transform, With<Embodied>>,
    transforms: Query<'w, 's, &'static Transform>,
    bones: Query<'w, 's, &'static BoneAttach>,
    poses: Query<'w, 's, &'static benilla_world::rig_anim::RigPose>,
    fallbacks: Query<'w, 's, &'static OverheadFallback>,
    globals: Query<'w, 's, &'static GlobalTransform>,
    mounts: Query<'w, 's, (), With<crate::entities::mount::MountChild>>,
    selection: Option<Res<'w, Selection>>,
    /// Unit→player standing for the overhead bar colour (same scale as nameplates).
    relations: crate::target::RelationWorld<'w, 's>,
}

/// Mouseover tip + target overhead projection (one system param for the paint budget).
#[derive(SystemParam)]
struct WorldEnrich<'w, 's> {
    mouseover: WorldMouseover<'w, 's>,
    overhead: TargetOverheadView<'w, 's>,
}

/// Same 20 yd gate as V-key nameplates (`[0xc4d988]`).
const TARGET_OVERHEAD_DIST_SQ: f32 = 20.0 * 20.0;
/// Lift above the name attachment, matching plate seat (`[0x80abfc]`).
const TARGET_OVERHEAD_LIFT: f32 = 2.0 / 3.0;

fn native_paint(
    mut quads: ResMut<UiQuads>,
    mut hits: ResMut<NativeHits>,
    mut input_hits: ResMut<NativeUiHits>,
    mut state: ResMut<NativeState>,
    mut out: NativePaintOut,
    glue_cat: Res<NativeGlueCatalog>,
    windows: Query<&Window, With<PrimaryWindow>>,
    client: Res<State<ClientState>>,
    atlas: Option<Res<UiFontAtlas>>,
    mut assets: Option<ResMut<WorldAssets>>,
    mut images: ResMut<Assets<Image>>,
    src: SnapSources,
    enrich: WorldEnrich,
    blip_hover: Res<minimap_blips::MinimapBlipHover>,
    mut script: Option<NonSendMut<UiScript>>,
    mut last_glue_sel: Local<Option<usize>>,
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
    fill_destroy_modal(&mut snap, &state.0);
    fill_glue_delete_modal(&mut snap, &state.0);
    fill_cinematic_skip_modal(&mut snap, out.cine.as_deref(), &mut out.cine_skip);
    if mode == Mode::Glue && !snap.chars.is_empty() && state.0.glue_selected >= snap.chars.len() {
        state.0.glue_selected = snap.selected_char.min(snap.chars.len() - 1);
    }
    if mode == Mode::Glue {
        fill_glue_create(&mut snap, &mut state.0, &glue_cat);
        if let Some(script) = script.as_deref() {
            fill_glue_dialog(&mut snap, script);
        }
        // Keep the ModelFFX booth on the selected row (also covers first roster paint).
        if !state.0.glue_create && !snap.chars.is_empty() {
            let sel = state.0.glue_selected;
            if *last_glue_sel != Some(sel) {
                *last_glue_sel = Some(sel);
                // SelectCharacter squares facing to 0; drop any in-flight drag.
                state.0.glue_model_facing = 0.0;
                state.0.glue_model_drag = None;
                if let Some(script) = script.as_deref_mut() {
                    let _ = script.run(&format!("SelectCharacter({})", sel + 1));
                }
            }
        } else if state.0.glue_create {
            *last_glue_sel = None;
        }
    } else {
        *last_glue_sel = None;
        state.0.glue_model_drag = None;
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
        // Token expansion is only needed while the book (or its hover tip) is visible.
        if state.0.spellbook_open {
            snapshot::expand_spell_details(
                &mut snap,
                &src,
                me_store.as_deref(),
                script.as_deref(),
            );
        }
        enrich_hover_tooltip(
            &mut snap,
            &state.0,
            &src,
            me_store.as_deref(),
            script.as_deref(),
        );
        // Blip probe text (herb / ore / party / landmark) when the cursor is on a minimap
        // dot — no FrameXML Minimap, so the Lua GameTooltip drive never runs.
        enrich_minimap_blip_tooltip(&mut snap, &state.0, &blip_hover, &src);
        enrich_world_mouseover_tooltip(
            &mut snap,
            &state.0,
            &src,
            &enrich.mouseover,
            &enrich.overhead.relations,
        );
        fill_target_overhead(&mut snap, &enrich.overhead);
        // Pointer is normally written after paint; seed it here so world / blip tips track the
        // cursor on the same frame (UI hit still comes from last frame's hover walk).
        if let Some(pos) = win.cursor_position() {
            state.0.pointer = Some((pos.x, pos.y));
        }
    }

    // NPC windows follow Bevy resources (FrameXML is skipped in native mode).
    if mode == Mode::World {
        let gossip_was = state.0.gossip_open;
        let merchant_was = state.0.merchant_open;
        let trainer_was = state.0.trainer_open;
        let loot_was = state.0.loot_open;
        // Auto-loot sessions hide the list (fly FX + chat); Shift-open keeps the panel.
        state.0.loot_open = src.loot_state.as_ref().is_some_and(|l| {
            l.source().is_some() && !l.native_hide_panel()
        });
        // MerchantFrame OnShow → OpenBackpack; OnHide closes bags the vendor opened.
        state.0.set_merchant_open(
            src.merchant
                .as_ref()
                .is_some_and(|m| m.vendor.is_some()),
        );
        state.0.trainer_open = src
            .trainer
            .as_ref()
            .is_some_and(|t| t.trainer.is_some());
        state.0.gossip_open = src.gossip.as_ref().is_some_and(|g| {
            g.npc.is_some() && !g.text_pending() && (!g.text.is_empty() || !g.options.is_empty())
        });
        // Fresh NPC list: reset that panel's own › offset so option clicks index
        // the painted rows (panels now page independently).
        if state.0.gossip_open && !gossip_was {
            state.0.set_list_offset("gossip", 0);
        }
        if state.0.merchant_open && !merchant_was {
            state.0.set_list_offset("merchant", 0);
        }
        if state.0.trainer_open && !trainer_was {
            state.0.set_list_offset("trainer", 0);
        }
        if state.0.loot_open && !loot_was {
            state.0.set_list_offset("loot", 0);
        }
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

    // Host click tables mirror the unified flat bag grid.
    out.bag_slots.0 = snap.bag.clone();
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

    // Measure each message-log line with the real text engine so soloroth-ui stacks the right
    // number of rows. Width mirrors `hud::message_log` (outer 320, UF_BORDER inset, PAD_X×2,
    // GUTTER). FONT matches the HUD's 11.0.
    {
        let (w, _h) = soloroth_ui::hud::message_log_outer();
        let edge = soloroth_ui::hud::corner_outer_pad();
        let _ = edge;
        let content_w = w - soloroth_ui::tokens::UF_BORDER * 2.0;
        let text_w = (content_w - 8.0 * 2.0 - 16.0).max(24.0);
        if let Some(atlas) = atlas.as_ref() {
            let mut engine = atlas.lock();
            let ui_font_override = crate::run_mode::ui_font_override();
            let ui_font_path: Option<&str> = ui_font_override.as_deref();
            for line in &mut snap.log {
                let spec = FontSpec {
                    path: ui_font_path,
                    height: Some(11.0),
                    outline: Outline::Normal,
                    monochrome: false,
                    spacing: 0.0,
                    shadow_x: 0.0,
                    alpha_gradient: None,
                    non_space_wrap: false,
                    max_lines: 0,
                };
                line.wrap_rows = measure_wrapped_rows(&mut engine, &line.text, text_w, spec)
                    .max(1) as usize;
            }
        }
    }

    out.frame_snap.0 = snap.clone();

    let frame = paint(mode, &mut state.0, &snap);
    hits.0 = frame.clone();
    // Same list the next frame's input pass hit-tests (dispatch runs before this paint).
    input_hits.0 = frame.clone();

    // World: low overlay band under FrameXML. Glue: Tooltip-strata keys so chrome sorts
    // above the fullscreen ModelFFX booth (same merge sort as base; overlays clear each frame).
    let glue_chrome = mode == Mode::Glue;
    let z_of = |layer_z: u32, text: bool| -> u128 {
        if glue_chrome {
            let decl = layer_z.min(0xFFF) as u16;
            ZKey::region(
                Strata::Tooltip,
                1000,
                0,
                DrawLayer::Overlay,
                0,
                text,
                decl,
            )
            .raw()
        } else {
            overlay_z::native_layer(layer_z)
        }
    };

    // `$SOLOROTH_UI_FONT` swaps the whole product UI off the default Friz face; resolved once per
    // frame so each text quad does not re-read the env. Unset keeps the reference layout; a path
    // that misses falls back to Friz in the engine, so a bad env value only warns once.
    let ui_font = crate::run_mode::ui_font_override();
    let ui_font_path: Option<&str> = ui_font.as_deref();

    let mut out = Vec::with_capacity(frame.quads.len() * 2);
    for q in &frame.quads {
        let rect = Rect::new(q.rect.x, q.rect.y, q.rect.right(), q.rect.bottom());
        let tex = q.texture.as_ref().and_then(|path| {
            // Already-qualified Interface\… paths (media bars, icons) stay as-is.
            let path = soloroth_ui::tokens::icon(path);
            assets
                .as_mut()
                .and_then(|a| a.sprite_texture(&path, &mut images))
        });
        let draw_solid = q.texture.is_none() && q.color[3] > 0.001;
        let draw_tex = tex.is_some();
        if draw_solid || draw_tex {
            // Textured faces keep RGB tint (status-bar bar.tga × HEALTH/POWER).
            let color = if draw_tex {
                [
                    q.color[0].clamp(0.0, 1.0),
                    q.color[1].clamp(0.0, 1.0),
                    q.color[2].clamp(0.0, 1.0),
                    q.color[3].clamp(0.0, 1.0),
                ]
            } else {
                q.color
            };
            let uv = q
                .uv
                .map(UvRect::from_tex_coords)
                .unwrap_or(UvRect::FULL);
            // Stock WorldMapHighlight is ADD (`WorldMapFrame.xml` alphaMode="ADD").
            let blend = if q
                .texture
                .as_deref()
                .is_some_and(|p| p.ends_with("Highlight"))
            {
                benilla_ui::script::BlendMode::Add
            } else {
                benilla_ui::script::BlendMode::Blend
            };
            // World-map player-facing chevron: soloroth-ui emits the fan corners directly
            // (same idiom as the minimap player arrow); no texture, no UV.
            let corners = q
                .corners
                .map(|c| c.map(|(x, y)| bevy::math::Vec2::new(x, y)));
            out.push(UiQuad {
                rect,
                z_key: z_of(q.z, false),
                color,
                texture: tex,
                uv,
                blend,
                corners,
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
                    v: if run.top_align {
                        JustifyV::Top
                    } else {
                        JustifyV::Middle
                    },
                },
                z_of(q.z + 1, true),
                FontSpec {
                    path: ui_font_path,
                    height: Some(run.size),
                    outline: if run.outline {
                        Outline::Normal
                    } else {
                        Outline::None
                    },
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

/// Minimap blip names under the cursor (probe `0x4eb0c0` content) into `snap.tooltip`.
/// Skips when a UI hit owns the pointer or an item tip already filled the plate. The minimap
/// tile's hit only captures teleport clicks; it must not hide hover tips for the blips above it.
fn enrich_minimap_blip_tooltip(
    snap: &mut soloroth_ui::snapshot::Snapshot,
    state: &UiState,
    hover: &minimap_blips::MinimapBlipHover,
    src: &SnapSources,
) {
    if matches!(state.hover, Some(id) if id != soloroth_ui::product::hit::MAP_MINIMAP)
        || snap.tooltip.is_some()
    {
        return;
    }
    let Some(names) = src.names.as_ref() else {
        return;
    };
    if let Some(tip) =
        minimap_blips::blip_tooltip_text(hover, names, &src.objects, src.commands.as_deref())
    {
        snap.tooltip = Some(tip);
    }
}

/// Fill `snap.tooltip` from the world mouseover when no UI hit owns the pointer.
/// Stock GameTooltip is absent under native UI; this is the plate the player sees.
/// Project a hostile target's HP onto the screen when the option is on and in range.
fn fill_target_overhead(snap: &mut soloroth_ui::snapshot::Snapshot, view: &TargetOverheadView) {
    snap.target_overhead = None;
    if !snap.options.target_overhead_hp || !snap.target.exists || snap.target.health_max <= 0.0 {
        return;
    }
    let Some(sel) = view.selection.as_ref() else {
        return;
    };
    let Some(entity) = sel.target else {
        return;
    };
    // Never draw over the camera's own unit.
    if view.me.get(entity).is_ok() {
        return;
    }
    let Ok(me_tf) = view.me.single() else {
        return;
    };
    let Ok(tf) = view.transforms.get(entity) else {
        return;
    };
    if (tf.translation - me_tf.translation).length_squared() > TARGET_OVERHEAD_DIST_SQ {
        return;
    }
    let Ok((cam, cam_pose)) = view.camera.single() else {
        return;
    };
    let Some(viewport) = cam.logical_viewport_size() else {
        return;
    };
    let anchor = overhead_anchor(
        entity,
        tf,
        &view.bones,
        &view.poses,
        &view.fallbacks,
        &view.globals,
        &view.mounts,
    );
    let cam_tf = GlobalTransform::from(*cam_pose);
    let Some(screen) =
        project_overlay(cam, &cam_tf, anchor + Vec3::Y * TARGET_OVERHEAD_LIFT, viewport)
    else {
        return;
    };
    // Same palette as V-key nameplates (`0x7cbaa0`). Only Hostile (≤1): neutrals / friendlies
    // keep a clean name; a neutral that turns Hostile in combat picks the bar up then.
    let reaction = {
        let rel = view.relations.get();
        match (sel.guid, view.relations.me()) {
            (Some(guid), Some(me)) => view
                .relations
                .unit(guid)
                .map(|u| rel.reaction(&u, &me))
                .unwrap_or(benilla_formats::Reaction::Neutral as u8),
            _ => benilla_formats::Reaction::Neutral as u8,
        }
    };
    if reaction > benilla_formats::Reaction::Hostile as u8 {
        return;
    }
    snap.target_overhead = Some(soloroth_ui::snapshot::TargetOverheadSnap {
        x: screen.x,
        y: screen.y,
        health: snap.target.health,
        health_max: snap.target.health_max,
        reaction,
    });
}

fn enrich_world_mouseover_tooltip(
    snap: &mut soloroth_ui::snapshot::Snapshot,
    state: &UiState,
    src: &SnapSources,
    mouseover: &WorldMouseover,
    relations: &crate::target::RelationWorld,
) {
    if state.hover.is_some() || snap.tooltip.is_some() {
        return;
    }
    let hovered = &*mouseover.hovered;
    let hovered_go = &*mouseover.hovered_go;
    if let Some((entity, guid)) = hovered.mouseover(hovered_go) {
        if let Some(tip) = world_unit_tooltip(entity, guid, src, mouseover, relations) {
            snap.tooltip = Some(tip);
        }
        return;
    }
    let go = hovered_go.target.zip(hovered_go.guid).filter(|_| {
        (hovered.target.is_none() && hovered.corpse.is_none()) || go_is_nearest(hovered, hovered_go)
    });
    if let Some((entity, _guid)) = hovered
        .corpse
        .zip(hovered.corpse_guid)
        .filter(|_| go.is_none())
    {
        if let Some(tip) = world_corpse_tooltip(entity, src) {
            snap.tooltip = Some(tip);
        }
        return;
    }
    if let Some((entity, _guid)) = go {
        if let Some(tip) = world_go_tooltip(entity, src, mouseover) {
            snap.tooltip = Some(tip);
        }
    }
}

fn world_unit_tooltip(
    entity: Entity,
    guid: u64,
    src: &SnapSources,
    mouseover: &WorldMouseover,
    relations: &crate::target::RelationWorld,
) -> Option<String> {
    let store = src.objects.store_of(entity)?;
    let ask = match src.commands.as_deref() {
        Some(c) => Ask::New(c),
        None => Ask::Read,
    };
    let name = src
        .names
        .as_ref()
        .and_then(|n| n.resolve_unit(guid, Some(store), ask))
        .unwrap_or("未知目标")
        .to_string();
    let level = store.0.unit_level().unwrap_or(0);
    let is_player = benilla_protocol::guid::is_player(guid)
        || store.0.object_type() == Some(benilla_protocol::messages::ObjectType::Player);
    // Stock `GameTooltip_UnitColor`: NPC names use `FACTION_BAR_COLORS[UnitReaction]`;
    // players here follow product unit frames (class colour). Tip border stays gold.
    let name_color = if is_player {
        soloroth_ui::tokens::class_color(store.0.unit_class().unwrap_or(0).min(255) as u8)
    } else {
        let lua_reaction = match (relations.unit(guid), relations.me()) {
            (Some(u), Some(me)) => relations.get().reaction(&u, &me).saturating_add(1),
            _ => 4, // neutral yellow when relations are not ready
        };
        soloroth_ui::tokens::faction_bar_color(lua_reaction)
    };
    let mut lines = vec![format!(
        "{}{name}",
        soloroth_ui::tokens::tip_rgb(name_color)
    )];
    let detail = if is_player {
        let level_text = if level == 0 {
            "??".to_string()
        } else {
            level.to_string()
        };
        let race = store
            .0
            .unit_race()
            .and_then(|r| mouseover.races.as_ref()?.0.names(u32::from(r)))
            .map(|(n, _)| n.to_string())
            .unwrap_or_default();
        let class = store
            .0
            .unit_class()
            .and_then(|c| src.classes.as_ref()?.0.name(u32::from(c)))
            .unwrap_or("")
            .to_string();
        let race_class = [race.as_str(), class.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if race_class.is_empty() {
            format!("等级 {level_text}")
        } else {
            format!("等级 {level_text} {race_class}")
        }
    } else {
        let entry = store.0.object_entry().unwrap_or(0);
        let rec = src
            .names
            .as_ref()
            .filter(|_| entry != 0)
            .and_then(|n| n.creature_record(entry));
        if let Some(sub) = rec.and_then(|r| r.subname.as_deref()).filter(|s| !s.is_empty()) {
            lines.push(sub.to_string());
        }
        let type_word = src
            .names
            .as_deref()
            .map(|names| {
                let types = CreatureTypeSources::of_resources(
                    names,
                    src.spells.as_deref(),
                    mouseover.creature_types.as_deref(),
                );
                types.word(types.of(store)).unwrap_or("").to_string()
            })
            .unwrap_or_default();
        let rank = gated_rank(rec, Some(store));
        // World boss / unknown level → "??", same gate the stock tooltip uses for rank 3.
        let level_text = if level == 0 || rank == 3 {
            "??".to_string()
        } else {
            level.to_string()
        };
        let rank_word = match rank {
            1 | 2 => Some("精英"),
            3 => Some("首领"),
            4 => Some("稀有"),
            _ => None,
        };
        match (type_word.is_empty(), rank_word) {
            (false, Some(r)) => format!("等级 {level_text} {type_word}（{r}）"),
            (false, None) => format!("等级 {level_text} {type_word}"),
            (true, Some(r)) => format!("等级 {level_text}（{r}）"),
            (true, None) => format!("等级 {level_text}"),
        }
    };
    lines.push(detail);
    // 可剥皮 line at the bottom when the unit carries `UNIT_FLAG_SKINNABLE` (creature corpse
    // ready to skin): colour by the player's skinning skill vs the creature's required skill —
    // same ramp as herb / ore nodes (`skill_ramp_tip_prefix`). Red when the spell is unknown.
    if store.0.unit_flags() & UNIT_FLAG_SKINNABLE != 0 && !is_player {
        let required = skinning_required_skill(level);
        let color = player_skinning_value(src).map_or(SKIN_COLOR_UNKNOWN, |value| {
            skill_difficulty_color(required, value)
        });
        lines.push(format!("{color}可剥皮"));
    }
    Some(lines.join("\n"))
}

/// `UNIT_FIELD_FLAGS` bit 26 (vmangos `UnitDefines.h:517`): the corpse can be skinned.
const UNIT_FLAG_SKINNABLE: u32 = 0x0400_0000;

/// Red when the player has not learned Skinning (stock `GameTooltip`'s UNIT_SKINNABLE line).
const SKIN_COLOR_UNKNOWN: &str = "|cffff2020";

/// The skinning skill a creature of `level` requires (`0x529f60`-`0x529f7c`): 1 to level 10,
/// then `(5·level − 50)·2` below 20, else `5·level`.
fn skinning_required_skill(level: u32) -> i32 {
    let level = level as i32;
    if level <= 10 {
        1
    } else if level < 20 {
        (5 * level - 50) * 2
    } else {
        5 * level
    }
}

/// Player's current skinning skill value (0 when unknown), from the latched Skinning spell's
/// `SKINNING` effect points — same read as [`crate::ui_items::requirements::player_req_state`].
fn player_skinning_value(src: &SnapSources) -> Option<i32> {
    let spell_id = src.learned.as_ref()?.skinning?;
    let d = src.spells.as_ref()?.catalog.get(spell_id)?;
    let e = d
        .effects
        .iter()
        .position(|&e| e == benilla_formats::SPELL_EFFECT_SKINNING)?;
    let me = src.self_guid.0.and_then(|g| src.objects.store(g));
    let catalog = src.skill_lines.as_ref().map(|s| &s.catalog);
    let skill = crate::spell::spell_skill_value(me.as_deref(), catalog, spell_id);
    let v = d.effect_points_int(e, skill);
    (v > 0).then_some(v)
}

/// Stock skill-difficulty ramp as a native `|cffRRGGBB` prefix (same colours as
/// [`skill_ramp_tip_prefix`]): grey when out of skill-up range, green/yellow/orange/red by margin.
fn skill_difficulty_color(required: i32, value: i32) -> &'static str {
    if value >= required.wrapping_add(100) {
        "|cff808080" // gray — no skill-up
    } else if value >= required.wrapping_add(50) {
        "|cff40c040" // green
    } else if value >= required.wrapping_add(25) {
        "|cffffff00" // yellow
    } else if value >= required {
        "|cffff8040" // orange
    } else {
        "|cffff2020" // red — cannot skin
    }
}

fn world_corpse_tooltip(entity: Entity, src: &SnapSources) -> Option<String> {
    let store = src.objects.store_of(entity)?;
    if !crate::target::corpse_mouseover_eligible(store) {
        return None;
    }
    let owner = store.0.corpse_owner()?;
    let ask = match src.commands.as_deref() {
        Some(c) => Ask::New(c),
        None => Ask::Read,
    };
    let name = src
        .names
        .as_ref()
        .and_then(|n| n.resolve_player(owner, ask))
        .unwrap_or("未知目标");
    Some(format!("{name}的尸体"))
}

fn world_go_tooltip(
    entity: Entity,
    src: &SnapSources,
    mouseover: &WorldMouseover,
) -> Option<String> {
    let store = src.objects.store_of(entity)?;
    let template = mouseover
        .go_templates
        .as_ref()?
        .of(&store.0)
        .filter(|t| !t.name.is_empty())?;
    let name = template.name.as_str();
    match gather_skill_tip_prefix(entity, store, template, src, mouseover) {
        Some(prefix) => Some(format!("{prefix}{name}")),
        None => Some(name.to_string()),
    }
}

/// `LockType.dbc` Herbalism / Mining — product hover colours their node names by skill-up chance.
const LOCK_TYPE_HERBALISM: u32 = 2;
const LOCK_TYPE_MINING: u32 = 3;

/// Stock skill-difficulty ramp `0x529fa0` as a native tip `|cffRRGGBB` prefix.
fn skill_ramp_tip_prefix(required: i32, value: i32) -> &'static str {
    if value >= required.wrapping_add(100) {
        "|cff808080" // gray — no skill-up
    } else if value >= required.wrapping_add(50) {
        "|cff40c040" // green
    } else if value >= required.wrapping_add(25) {
        "|cffffff00" // yellow
    } else if value >= required {
        "|cffff8040" // orange
    } else {
        "|cffff2020" // red — cannot gather
    }
}

/// Colour prefix for a herb / ore name from the player's open-lock skill vs the node's requirement.
/// `None` when the object is not a gather node (chest, door, … stay default tip ink).
fn gather_skill_tip_prefix(
    entity: Entity,
    store: &crate::net::ObjectStore,
    template: &GoTemplate,
    src: &SnapSources,
    mouseover: &WorldMouseover,
) -> Option<&'static str> {
    if template.lock_id == 0 {
        return None;
    }
    let slots = mouseover.locks.as_ref()?.0.slots(template.lock_id)?;
    let state = crate::go_anim::go_state(mouseover.anims.get(entity).ok(), store);
    let facts = crate::target::lock::go_facts(Some((store, state)));
    let gather = slots.iter().any(|s| {
        s.key_type == benilla_formats::LOCK_KEY_SKILL
            && s.available(facts.state, facts.flag_locked)
            && matches!(s.index, LOCK_TYPE_HERBALISM | LOCK_TYPE_MINING)
    });
    if !gather {
        return None;
    }
    let me = src.self_guid.0.and_then(|g| src.objects.store(g));
    let openers = src.actions.as_ref().map(|a| a.openers.as_slice()).unwrap_or(&[]);
    let mut matched = None;
    let _ = crate::target::lock::resolve_lock(
        slots,
        openers,
        src.spells.as_deref(),
        src.skill_lines.as_ref().map(|s| &s.catalog),
        me,
        &src.objects,
        facts,
        &mut matched,
    );
    Some(match matched {
        Some(m) => skill_ramp_tip_prefix(m.required, m.points),
        None => "|cffff2020",
    })
}

#[cfg(test)]
mod gather_tip_tests {
    use super::skill_ramp_tip_prefix;

    #[test]
    fn skill_ramp_matches_stock_margins() {
        assert_eq!(skill_ramp_tip_prefix(100, 99), "|cffff2020");
        assert_eq!(skill_ramp_tip_prefix(100, 100), "|cffff8040");
        assert_eq!(skill_ramp_tip_prefix(100, 124), "|cffff8040");
        assert_eq!(skill_ramp_tip_prefix(100, 125), "|cffffff00");
        assert_eq!(skill_ramp_tip_prefix(100, 149), "|cffffff00");
        assert_eq!(skill_ramp_tip_prefix(100, 150), "|cff40c040");
        assert_eq!(skill_ramp_tip_prefix(100, 199), "|cff40c040");
        assert_eq!(skill_ramp_tip_prefix(100, 200), "|cff808080");
    }
}

fn enrich_hover_tooltip(
    snap: &mut soloroth_ui::snapshot::Snapshot,
    state: &UiState,
    src: &SnapSources,
    me: Option<&crate::net::ObjectStore>,
    script: Option<&benilla_ui::script::UiScript>,
) {
    let Some(id) = state.hover else {
        return;
    };
    use soloroth_ui::product::hit as phit;
    use soloroth_ui::state::id;

    let items = src.items.as_deref();
    let ask = match src.commands.as_deref() {
        Some(c) => crate::query_cache::Ask::New(c),
        None => crate::query_cache::Ask::Read,
    };

    // Message log: hover an `|Hitem:…|` name → same rich tip as a bag slot.
    if id == id::MESSAGE_LOG {
        if let Some(tip) = message_log_item_tip(snap, state, items, ask, src, me, script) {
            snap.tooltip = Some(tip);
        }
        return;
    }
    let empty_mods = crate::spell::SpellModifiers::default();
    let spell_ctx = src.spells.as_deref().map(|sp| snapshot::ItemTipSpellCtx {
        spells: sp,
        me,
        mods: src.spell_mods.as_deref().unwrap_or(&empty_mods),
        skill_lines: src.skill_lines.as_deref(),
        items,
        script,
        ask,
        known: src.actions.as_ref().map(|a| &a.spells),
    });
    let spell_ctx = spell_ctx.as_ref();
    let enchants = src.enchants.as_deref();
    let props = src.random_props.as_deref();
    let resolve_inst = |guid: u64,
                        t: &benilla_protocol::messages::ItemInfo,
                        catalog_style: bool|
     -> snapshot::ItemTipInstance {
        snapshot::tip_instance_for(guid, t, &src.objects, enchants, props, catalog_style)
    };
    // Worn compare tips always come from the player's own equipment objects.
    let resolve_worn =
        |guid: u64, t: &benilla_protocol::messages::ItemInfo| -> snapshot::ItemTipInstance {
            resolve_inst(guid, t, false)
        };

    // Talent nodes: always the stock SetTalent shape (name / rank / reqs / desc / next / learn).
    if (id::TALENT_NODE_BASE.0..id::TALENT_NODE_BASE.0 + 64).contains(&id.0) {
        let i = (id.0 - id::TALENT_NODE_BASE.0) as usize;
        if let Some(node) = snap.talent_nodes.get(i) {
            let tip = snapshot::rich_talent_tooltip(node, src, me, script);
            if !tip.is_empty() {
                snap.tooltip = Some(tip);
            }
        }
        return;
    }

    // Action bar / buff·debuff: name + expanded description when「技能说明」is on.
    if snap.options.spell_tips {
        if (id::ACTION_BASE.0..id::ACTION_BASE.0 + id::ACTION_SLOT_COUNT).contains(&id.0) {
            let i = (id.0 - id::ACTION_BASE.0) as usize;
            if let Some(face) = snap.actions.get(i).filter(|a| a.icon.is_some()) {
                if face.item_entry != 0 {
                    let entry = face.item_entry;
                    let name = face.name.clone();
                    let tip = if let Some(it) = items {
                        if let Some(t) = it.template(entry, 0, ask) {
                            let inst = resolve_inst(0, t, false);
                            Some(snapshot::with_equip_compare(
                                entry,
                                t,
                                &snap.equipment,
                                it,
                                spell_ctx,
                                Some(&inst),
                                &resolve_worn,
                            ))
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    snap.tooltip = Some(tip.unwrap_or_else(|| {
                        if name.is_empty() {
                            format!("动作 {}", i + 1)
                        } else {
                            name
                        }
                    }));
                    return;
                }
                if face.spell_id != 0 {
                    let name = if face.name.is_empty() {
                        format!("动作 {}", i + 1)
                    } else {
                        face.name.clone()
                    };
                    let tip = match snapshot::expand_one_spell_text(
                        face.spell_id,
                        false,
                        benilla_formats::ExpandAt::default(),
                        src,
                        me,
                        script,
                    ) {
                        Some(desc) => format!("{name}\n{desc}"),
                        None => name,
                    };
                    snap.tooltip = Some(tip);
                    return;
                }
                // Macro / empty-bound: name only (UI fallback also covers this).
                if !face.name.is_empty() {
                    snap.tooltip = Some(face.name.clone());
                    return;
                }
            }
            return;
        }
        if let Some(off) = id.0.checked_sub(id::AURA_BASE.0) {
            if off < 128 || (160..168).contains(&off) {
                if let Some(aura) = soloroth_ui::aura_at_global(snap, off) {
                    let name = aura.name.clone();
                    let spell_id = aura.spell_id;
                    let stacks = aura.stacks;
                    let remaining = aura.remaining_secs;
                    if name.is_empty() && spell_id == 0 {
                        return;
                    }
                    let stack = src
                        .spells
                        .as_ref()
                        .and_then(|s| s.catalog.get(spell_id))
                        .map(|d| {
                            if d.stack_amount > 1 {
                                u32::from(stacks.max(1))
                            } else {
                                1
                            }
                        })
                        .unwrap_or(1);
                    let desc = snapshot::expand_one_spell_text(
                        spell_id,
                        true,
                        benilla_formats::ExpandAt { level: 0, stack },
                        src,
                        me,
                        script,
                    );
                    let mut lines = Vec::new();
                    if !name.is_empty() {
                        lines.push(name);
                    }
                    if let Some(d) = desc.filter(|s| !s.is_empty()) {
                        lines.push(d);
                    }
                    if let Some(secs) = remaining {
                        lines.push(soloroth_ui::hud::format_aura_remaining(secs));
                    }
                    if !lines.is_empty() {
                        snap.tooltip = Some(lines.join("\n"));
                    }
                }
                return;
            }
        }
    }

    // Compare = bag/bank/merchant/loot/catalog vs worn; Equipped = paperdoll slot tip.
    #[derive(Clone, Copy)]
    enum TipKind {
        Plain,
        Compare,
        Equipped,
    }
    // catalog_style: merchant / loot / browser →「随机附魔」placeholder when no roll yet.
    let (entry, name, quality, kind, guid, catalog_style) = if (id::BAG_BASE.0
        ..id::BAG_BASE.0 + id::BAG_SLOT_COUNT)
        .contains(&id.0)
    {
        let i = (id.0 - id::BAG_BASE.0) as usize;
        let Some(slot) = snap.bag.get(i).filter(|s| !s.empty) else {
            return;
        };
        (
            slot.entry,
            slot.name.clone(),
            slot.quality,
            TipKind::Compare,
            slot.guid,
            false,
        )
    } else if (id::EQUIP_BASE.0..id::EQUIP_BASE.0 + 19).contains(&id.0) {
        let si = (id.0 - id::EQUIP_BASE.0) as usize;
        let Some(eq) = snap.equipment.get(si).filter(|e| !e.empty) else {
            return;
        };
        (
            eq.entry,
            eq.name.clone(),
            eq.quality,
            TipKind::Equipped,
            eq.guid,
            false,
        )
    } else if (id::INSPECT_EQUIP_BASE.0..id::INSPECT_EQUIP_BASE.0 + 19).contains(&id.0) {
        let si = (id.0 - id::INSPECT_EQUIP_BASE.0) as usize;
        let Some(eq) = snap
            .inspect
            .as_ref()
            .and_then(|ins| ins.equipment.get(si))
            .filter(|e| !e.empty)
        else {
            return;
        };
        // Target's gear: plain tip (not "（当前）" — that label is for the player's worn slot).
        (
            eq.entry,
            eq.name.clone(),
            eq.quality,
            TipKind::Plain,
            eq.guid,
            false,
        )
    } else if (id::BANK_BASE.0..id::BANK_BASE.0 + id::BANK_SLOT_COUNT).contains(&id.0) {
        let i = (id.0 - id::BANK_BASE.0) as usize;
        let Some(slot) = snap.bank.get(i).filter(|s| !s.empty) else {
            return;
        };
        (
            slot.entry,
            slot.name.clone(),
            slot.quality,
            TipKind::Compare,
            slot.guid,
            false,
        )
    } else if (id::BAG_FACE_BASE.0..id::BAG_FACE_BASE.0 + id::BAG_FACE_COUNT).contains(&id.0) {
        let i = (id.0 - id::BAG_FACE_BASE.0) as usize;
        let Some(face) = snap.bag_faces.get(i).filter(|f| !f.empty) else {
            return;
        };
        (
            face.entry,
            face.name.clone(),
            face.quality,
            TipKind::Plain,
            face.guid,
            false,
        )
    } else if (id::BANK_BAG_FACE_BASE.0..id::BANK_BAG_FACE_BASE.0 + id::BANK_BAG_FACE_COUNT)
        .contains(&id.0)
    {
        let i = (id.0 - id::BANK_BAG_FACE_BASE.0) as usize;
        let Some(face) = snap.bank_bag_faces.get(i).filter(|f| !f.empty) else {
            return;
        };
        (
            face.entry,
            face.name.clone(),
            face.quality,
            TipKind::Plain,
            face.guid,
            false,
        )
    } else if (id::MERCHANT_BASE.0..id::MERCHANT_BASE.0 + 64).contains(&id.0) {
        let i = (id.0 - id::MERCHANT_BASE.0) as usize
            + soloroth_ui::input::npc_item_list_offset(state, "merchant", snap.merchant.len());
        let Some(row) = snap.merchant.get(i) else {
            return;
        };
        // Merchant rows stash entry in spell_id.
        (row.spell_id, row.name.clone(), 1, TipKind::Compare, 0, true)
    } else if (id::LOOT_BASE.0..id::LOOT_BASE.0 + 64).contains(&id.0) {
        let i = (id.0 - id::LOOT_BASE.0) as usize
            + soloroth_ui::input::npc_item_list_offset(state, "loot", snap.loot.len());
        let Some(row) = snap.loot.get(i) else {
            return;
        };
        (row.spell_id, row.name.clone(), 1, TipKind::Compare, 0, true)
    } else if (phit::ITEM_RESULT.0..phit::ITEM_RESULT.0 + 32).contains(&id.0) {
        let j = (id.0 - phit::ITEM_RESULT.0) as usize + state.list_offset("items");
        let Some(&entry) = state.item_hits.get(j) else {
            return;
        };
        let (name, quality) = soloroth_ui::product::items_catalog::get(entry)
            .map(|it| (it.label().to_string(), it.quality))
            .unwrap_or_else(|| (format!("#{entry}"), 1));
        (entry, name, quality, TipKind::Compare, 0, true)
    } else if (id::CRAFT_ROW_BASE.0..id::CRAFT_ROW_BASE.0 + 48).contains(&id.0) {
        let vis = (id.0 - id::CRAFT_ROW_BASE.0) as usize;
        let Some(i) = soloroth_ui::input::craft_snap_index(state, snap, vis) else {
            return;
        };
        let Some(row) = snap.craft.get(i) else {
            return;
        };
        if row.product_entry == 0 {
            // Pure enchant / learn: leave tip alone (UI falls back to name + reagents).
            return;
        }
        // Ask for the product template; until it lands, keep tip empty so UI shows
        // name+reagents instead of a weak coloured recipe name.
        let Some(it) = items else {
            return;
        };
        match it.template(row.product_entry, 0, ask) {
            Some(t) => {
                let inst = resolve_inst(0, t, true);
                snap.tooltip = Some(snapshot::with_equip_compare(
                    row.product_entry,
                    t,
                    &snap.equipment,
                    it,
                    spell_ctx,
                    Some(&inst),
                    &resolve_worn,
                ));
            }
            None => {}
        }
        return;
    } else {
        return;
    };

    snap.tooltip = Some(match items {
        Some(it) if entry != 0 => match (it.template(entry, guid, ask), kind) {
            (Some(t), TipKind::Compare) => {
                let inst = resolve_inst(guid, t, catalog_style);
                snapshot::with_equip_compare(
                    entry,
                    t,
                    &snap.equipment,
                    it,
                    spell_ctx,
                    Some(&inst),
                    &resolve_worn,
                )
            }
            (Some(t), TipKind::Equipped) => {
                let inst = resolve_inst(guid, t, false);
                snapshot::rich_equipped_tooltip(t, spell_ctx, Some(&inst))
            }
            (Some(t), TipKind::Plain) => {
                let inst = resolve_inst(guid, t, catalog_style);
                snapshot::rich_item_tooltip(t, spell_ctx, Some(&inst))
            }
            (None, _) => snapshot::item_tooltip_label(&name, quality),
        },
        _ => snapshot::item_tooltip_label(&name, quality),
    });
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
    mm_zoom: Res<MinimapZoom>,
    mm_inside: Res<MinimapInside>,
) {
    // Wheel notches queued by `try_native_wheel` over the minimap tile.
    if state.0.minimap_zoom_delta != 0 {
        let delta = std::mem::take(&mut state.0.minimap_zoom_delta);
        apply_minimap_zoom_delta(sinks.cvars.as_deref_mut(), &mm_zoom, mm_inside.0, delta);
    }
    let Ok(win) = windows.single() else {
        return;
    };
    let Some(pos) = win.cursor_position() else {
        hover.0 = None;
        if state.0.panel_drag.is_some() && !buttons.pressed(MouseButton::Left) {
            if input::end_panel_drag(&mut state.0) {
                layout_prefs::save(&layout_prefs::LayoutPrefs::from_state(&state.0));
            }
        }
        if state.0.char_model_drag.is_some() && !buttons.pressed(MouseButton::Left) {
            input::end_char_model_drag(&mut state.0);
        }
        if state.0.glue_model_drag.is_some() && !buttons.pressed(MouseButton::Left) {
            input::end_glue_model_drag(&mut state.0);
        }
        return;
    };
    input::set_hover(&mut state.0, &hits.0, pos.x, pos.y);
    hover.0 = input::hit_test(&hits.0, pos.x, pos.y).map(|id| id.0);
    // Live map cursor UV for the bottom「当前位置 · 鼠标」readout.
    if state.0.map_open && hover.0 == Some(soloroth_ui::product::hit::MAP_CANVAS.0) {
        fill_map_hover_uv(&mut state.0, pos.x, pos.y);
    } else {
        state.0.map_hover_uv = None;
    }

    // Title-bar panel drag: follow while held, persist when released.
    if state.0.panel_drag.is_some() {
        if buttons.pressed(MouseButton::Left) {
            input::update_panel_drag(&mut state.0, pos.x, pos.y);
            click_consumed.0 = true;
            return;
        }
        if input::end_panel_drag(&mut state.0) {
            layout_prefs::save(&layout_prefs::LayoutPrefs::from_state(&state.0));
            click_consumed.0 = true;
        }
    }

    // Paperdoll 3D well: drag horizontally to yaw the model.
    if state.0.char_model_drag.is_some() {
        if buttons.pressed(MouseButton::Left) {
            input::update_char_model_drag(&mut state.0, pos.x);
            click_consumed.0 = true;
            return;
        }
        input::end_char_model_drag(&mut state.0);
        click_consumed.0 = true;
    }

    // Glue ModelFFX booth: drag horizontally to yaw select / create preview.
    if state.0.glue_model_drag.is_some() {
        if buttons.pressed(MouseButton::Left) {
            input::update_glue_model_drag(&mut state.0, pos.x);
            if let Some(script) = sinks.script.as_deref_mut() {
                sync_glue_model_facing(script, &state.0);
            }
            click_consumed.0 = true;
            return;
        }
        input::end_glue_model_drag(&mut state.0);
        click_consumed.0 = true;
    }

    // Spell / bag / action content drag: promote past move threshold, drop on release.
    if state.0.content_drag.is_some() {
        if buttons.pressed(MouseButton::Left) {
            input::update_content_drag(&mut state.0, pos.x, pos.y);
            click_consumed.0 = true;
            if state.0.content_drag.as_ref().is_some_and(|d| d.active) {
                if let Some(id) = input::hit_test(&hits.0, pos.x, pos.y) {
                    let base = soloroth_ui::state::id::ACTION_BASE.0;
                    let n = soloroth_ui::state::id::ACTION_SLOT_COUNT;
                    if (base..base + n).contains(&id.0) {
                        state.0.action_pressed = Some(id.0 - base);
                    }
                }
            }
            return;
        }
        let action =
            input::end_content_drag(&mut state.0, &hits.0, pos.x, pos.y, &frame_snap.0);
        click_consumed.0 = true;
        if sinks.apply(action, state.0.glue_selected, &mut state.0) {
            exit.write(AppExit::Success);
        }
        return;
    }

    // Action-bar press highlight while LMB held on a slot.
    if buttons.pressed(MouseButton::Left) {
        if let Some(id) = input::hit_test(&hits.0, pos.x, pos.y) {
            let base = soloroth_ui::state::id::ACTION_BASE.0;
            let n = soloroth_ui::state::id::ACTION_SLOT_COUNT;
            if (base..base + n).contains(&id.0) {
                // UI strip index for press highlight (not the wire slot).
                state.0.action_pressed = Some(id.0 - base);
            }
        }
    } else {
        state.0.action_pressed = None;
    }

    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let snap = &frame_snap.0;
    if buttons.just_pressed(MouseButton::Left) {
        let hit = input::hit_test(&hits.0, pos.x, pos.y);
        // Empty-hit clicks still route through click_snap: they dismiss open popups
        // (map ops menu, unit menu, farm dropdown) and then fall through as a world click.
        let id = hit.unwrap_or(SoloHitId(0));
        if let Some(id) = hit {
            click_consumed.0 = true;
            // Draggable title bar (map header etc.) must also dismiss open popups —
            // it short-circuits below before reaching the click_snap dismiss path.
            if id == soloroth_ui::state::id::PANEL_DRAG && state.0.map_menu.is_some() {
                state.0.map_menu = None;
            }
            let _ = input::raise_panel_at(&mut state.0, pos.x, pos.y);
            if id == soloroth_ui::state::id::PANEL_DRAG
                && input::begin_panel_drag(&mut state.0, pos.x, pos.y)
            {
                return;
            }
            if (id == soloroth_ui::state::id::CHAR_MODEL
                || id == soloroth_ui::state::id::INSPECT_MODEL)
                && input::begin_char_model_drag(&mut state.0, pos.x)
            {
                return;
            }
            if id == soloroth_ui::state::id::GLUE_MODEL {
                if let Some(script) = sinks.script.as_deref_mut() {
                    seed_glue_model_facing(script, &mut state.0);
                }
                if input::begin_glue_model_drag(&mut state.0, pos.x) {
                    return;
                }
            }
            if id == soloroth_ui::product::hit::MAP_CANVAS {
                fill_map_click_uv(&mut state.0, pos.x, pos.y);
            }
            if id == soloroth_ui::product::hit::MAP_MINIMAP {
                fill_minimap_tele(&mut state.0, pos.x, pos.y, snap, &mm_zoom, mm_inside.0);
            }
            // Cursor already holds a payload → drop/swap on this click.
            // Otherwise start a content drag from spellbook / bag / action.
            if state.0.drag.is_none()
                && input::try_begin_content_drag(&mut state.0, id, pos.x, pos.y, shift, snap)
            {
                return;
            }
        }
        let action = if state.0.items_open {
            if hit.is_some_and(|row_id| item_result_row(row_id).is_some()) {
                input::click_item_result(&mut state.0, item_result_row(id).unwrap(), shift)
            } else {
                state.0.item_search_focus = false;
                input::click_snap(&mut state.0, id, snap)
            }
        } else if state.0.teleport_open {
            if hit.is_some_and(|row_id| tele_result_row(row_id).is_some()) {
                input::click_tele_result(&mut state.0, tele_result_row(id).unwrap(), shift)
            } else {
                state.0.tele_search_focus = false;
                input::click_snap(&mut state.0, id, snap)
            }
        } else if state.0.spellbook_open {
            if hit.is_some_and(|row_id| spellbook_row(row_id).is_some()) {
                input::spellbook_click(&state.0, spellbook_row(id).unwrap(), shift, snap)
            } else {
                input::click_snap(&mut state.0, id, snap)
            }
        } else if hit.is_some_and(|hid| state.0.companions_open
            && (soloroth_ui::product::hit::COMP.0
                ..soloroth_ui::product::hit::COMP.0
                    + soloroth_ui::product::COMPANIONS.len() as u32)
                .contains(&hid.0))
        {
            input::companion_click(id, shift, snap)
        } else if state.0.bags_open
            && shift
            && hit.is_some_and(|hid| (soloroth_ui::state::id::BAG_BASE.0
                ..soloroth_ui::state::id::BAG_BASE.0 + soloroth_ui::state::id::BAG_SLOT_COUNT)
                .contains(&hid.0))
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
    // Stock DELETE_ITEM arms on release after CameraOrSelectOrMoveStop: arming on press
    // painted the scrim under a still-held look bit, so the release cleared the latch
    // without Stop and left the cursor hidden.
    if buttons.just_released(MouseButton::Left)
        && input::hit_test(&hits.0, pos.x, pos.y).is_none()
        && (state.0.drag.is_some() || state.0.pending_destroy.is_some())
    {
        click_consumed.0 = true;
        let action = input::world_click_held(&mut state.0, snap);
        if sinks.apply(action, state.0.glue_selected, &mut state.0) {
            exit.write(AppExit::Success);
        }
    }
    if buttons.just_pressed(MouseButton::Right) {
        if let Some(id) = input::hit_test(&hits.0, pos.x, pos.y) {
            let _ = input::raise_panel_at(&mut state.0, pos.x, pos.y);
            if id == soloroth_ui::product::hit::MAP_CANVAS {
                fill_map_click_uv(&mut state.0, pos.x, pos.y);
            }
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
                if let Some(vis) = keybind_row(id) {
                    click_consumed.0 = true;
                    let action = input::right_click_keybind_hit(&state.0, vis, snap);
                    let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                }
            } else if state.0.spellbook_open {
                if let Some(row) = spellbook_row(id) {
                    click_consumed.0 = true;
                    let action = input::spellbook_pickup(&mut state.0, row, snap);
                    let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                } else {
                    let anchor = state.0.hover_rect;
                    if let Some(action) = input::right_click_hit(&mut state.0, id, snap, anchor) {
                        click_consumed.0 = true;
                        let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                    }
                }
            } else if state.0.companions_open
                && (soloroth_ui::product::hit::COMP.0
                    ..soloroth_ui::product::hit::COMP.0
                        + soloroth_ui::product::COMPANIONS.len() as u32)
                    .contains(&id.0)
            {
                click_consumed.0 = true;
                let action = input::companion_pickup(&mut state.0, id, snap);
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
            } else if state.0.bags_open
                && (soloroth_ui::state::id::BAG_BASE.0
                    ..soloroth_ui::state::id::BAG_BASE.0 + soloroth_ui::state::id::BAG_SLOT_COUNT)
                    .contains(&id.0)
            {
                click_consumed.0 = true;
                let action =
                    input::bag_right_click(&mut state.0, id.0 - soloroth_ui::state::id::BAG_BASE.0, snap);
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
            } else if state.0.bank_open
                && (soloroth_ui::state::id::BANK_BASE.0
                    ..soloroth_ui::state::id::BANK_BASE.0 + soloroth_ui::state::id::BANK_SLOT_COUNT)
                    .contains(&id.0)
            {
                click_consumed.0 = true;
                let action = input::bank_right_click(
                    &mut state.0,
                    id.0 - soloroth_ui::state::id::BANK_BASE.0,
                    snap,
                );
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
            } else if (soloroth_ui::state::id::BAG_FACE_BASE.0
                ..soloroth_ui::state::id::BAG_FACE_BASE.0 + soloroth_ui::state::id::BAG_FACE_COUNT)
                    .contains(&id.0)
            {
                click_consumed.0 = true;
                let i = (id.0 - soloroth_ui::state::id::BAG_FACE_BASE.0) as usize;
                let action = input::bag_face_right_click(&mut state.0, i, snap, false);
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
            } else if state.0.bank_open
                && (soloroth_ui::state::id::BANK_BAG_FACE_BASE.0
                    ..soloroth_ui::state::id::BANK_BAG_FACE_BASE.0
                        + soloroth_ui::state::id::BANK_BAG_FACE_COUNT)
                    .contains(&id.0)
            {
                click_consumed.0 = true;
                let i = (id.0 - soloroth_ui::state::id::BANK_BAG_FACE_BASE.0) as usize;
                let action = input::bag_face_right_click(&mut state.0, i, snap, true);
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
            } else if (soloroth_ui::state::id::ACTION_BASE.0
                ..soloroth_ui::state::id::ACTION_BASE.0 + soloroth_ui::state::id::ACTION_SLOT_COUNT)
                .contains(&id.0)
            {
                click_consumed.0 = true;
                let ui_i = id.0 - soloroth_ui::state::id::ACTION_BASE.0;
                let action = input::action_pickup(&mut state.0, ui_i, snap);
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
            } else {
                let anchor = state.0.hover_rect;
                if let Some(action) = input::right_click_hit(&mut state.0, id, snap, anchor) {
                    click_consumed.0 = true;
                    let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                }
            }
        } else if state.0.map_menu.is_some() {
            // Right-click off the map canvas closes the ops menu (left-click path
            // already does this via click_snap).
            state.0.map_menu = None;
            click_consumed.0 = true;
        } else if state.0.unit_menu.is_some() {
            state.0.unit_menu = None;
            click_consumed.0 = true;
        } else if state.0.drag.is_some() || state.0.content_drag.is_some() {
            // Right-click empty world clears the cursor without destroying.
            click_consumed.0 = true;
            let _ = input::world_right_click_held(&mut state.0);
        }
    }
}

fn fill_map_click_uv(state: &mut soloroth_ui::state::UiState, x: f32, y: f32) {
    if let Some((u, v)) = map_canvas_uv(state, x, y) {
        state.map_click_uv = Some((u, v));
    }
}

/// Convert a left-click on the minimap tile into a world point on the current map and stage it
/// for `input::click_snap`, which teleports immediately. Inverts the blip world→screen transform
/// the minimap renderer uses: screen = center + ((wy - Y)·k, (wx - X)·k) with k = (side/2)/radius,
/// so X = wx - (y - cy)/k and Y = wy - (x - cx)/k (1/k = 2·radius/side).
fn fill_minimap_tele(
    state: &mut soloroth_ui::state::UiState,
    x: f32,
    y: f32,
    snap: &soloroth_ui::snapshot::Snapshot,
    zoom: &MinimapZoom,
    inside: bool,
) {
    let Some(r) = state.minimap_rect else {
        return;
    };
    let side = r.w.min(r.h);
    if side <= 0.0 {
        return;
    }
    let radius = benilla_ui::widget::minimap_radius_yd(zoom.outdoor, zoom.inside, inside);
    let k = side * 0.5 / radius;
    let cx = r.x + r.w * 0.5;
    let cy = r.y + r.h * 0.5;
    let world_x = snap.pos_x - (y - cy) / k;
    let world_y = snap.pos_y - (x - cx) / k;
    state.minimap_tele = Some(soloroth_ui::state::MinimapTele {
        world: (world_x, world_y),
    });
}

fn fill_map_hover_uv(state: &mut soloroth_ui::state::UiState, x: f32, y: f32) {
    state.map_hover_uv = map_canvas_uv(state, x, y);
}

fn map_canvas_uv(state: &soloroth_ui::state::UiState, x: f32, y: f32) -> Option<(f32, f32)> {
    let r = state.map_canvas_rect?;
    if r.w <= 0.0 || r.h <= 0.0 {
        return None;
    }
    Some((
        ((x - r.x) / r.w).clamp(0.0, 1.0),
        ((y - r.y) / r.h).clamp(0.0, 1.0),
    ))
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

/// Toggle window IME while a soloroth-ui field is focused (needed for Chinese composition).
fn sync_native_ime(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut state: ResMut<NativeState>,
) {
    let Ok(mut win) = windows.single_mut() else {
        return;
    };
    let want = state.0.text_focused();
    if win.ime_enabled != want {
        win.ime_enabled = want;
        if !want {
            state.0.ime_preedit.clear();
            state.0.text_all_selected = false;
        }
    }
    if want {
        if let Some((x, y)) = state.0.ime_anchor {
            win.ime_position = Vec2::new(x, y);
        }
    }
}

/// IME Commit inserts Chinese (and other composed) text; Preedit shows the draft.
fn native_ime(
    mut events: MessageReader<bevy::window::Ime>,
    mut state: ResMut<NativeState>,
    mut sinks: ActionSinks,
) {
    use bevy::window::Ime;
    for ev in events.read() {
        match ev {
            Ime::Preedit { value, .. } => {
                if state.0.text_focused() {
                    state.0.ime_preedit = value.clone();
                }
            }
            Ime::Commit { value, .. } => {
                if !state.0.text_focused() || value.is_empty() {
                    state.0.ime_preedit.clear();
                    continue;
                }
                state.0.ime_preedit.clear();
                apply_native_text_chars(&mut state.0, value, &mut sinks);
            }
            Ime::Enabled { .. } | Ime::Disabled { .. } => {
                state.0.ime_preedit.clear();
            }
        }
    }
}

fn apply_native_text_chars(state: &mut UiState, text: &str, sinks: &mut ActionSinks) {
    match input::focused_field(state) {
        Some(input::TextField::Chat) => {
            let action = input::chat_text_input(state, text);
            if action != Action::None {
                let _ = sinks.apply(action, state.glue_selected, state);
            }
        }
        Some(input::TextField::ItemSearch) => {
            let _ = input::item_text_input(state, text);
        }
        Some(input::TextField::TeleSearch | input::TextField::TeleCoords) => {
            let _ = input::tele_text_input(state, text);
        }
        Some(input::TextField::GlueName) => {
            let _ = input::glue_name_input(state, text);
        }
        None => {}
    }
}

/// Copy / cut / paste / select-all for the focused native field.
fn apply_native_clipboard(
    state: &mut UiState,
    op: keymap::Chord,
    clipboard: &mut HostClipboard,
    wl_display: Option<*mut std::ffi::c_void>,
) {
    match op {
        keymap::Chord::Copy => {
            if let Some(text) = input::field_clipboard_text(state) {
                if !text.is_empty() {
                    clipboard.write(wl_display, &text);
                }
            }
        }
        keymap::Chord::Cut => {
            if let Some(text) = input::field_cut(state) {
                if !text.is_empty() {
                    clipboard.write(wl_display, &text);
                }
            }
        }
        keymap::Chord::Paste => {
            if let Some(text) = clipboard.read(wl_display) {
                let _ = input::field_paste(state, &text);
            }
        }
        keymap::Chord::Edit(EditAction::SelectAll) => {
            let _ = input::field_select_all(state);
        }
        keymap::Chord::Edit(_) => {}
    }
}

fn native_clipboard_chord(
    key: KeyCode,
    layout: Option<&crate::bindings::LayoutNames>,
    mods: keymap::Mods,
) -> Option<keymap::Chord> {
    let name = layout.and_then(|l| crate::bindings::chord::key_token(key, l));
    match keymap::chord(key, name, mods, cfg!(target_os = "macos"))? {
        c @ (keymap::Chord::Copy
        | keymap::Chord::Cut
        | keymap::Chord::Paste
        | keymap::Chord::Edit(EditAction::SelectAll)) => Some(c),
        _ => None,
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
    mut clipboard: NonSendMut<HostClipboard>,
    window: Query<(&Window, Option<&RawHandleWrapper>), With<PrimaryWindow>>,
    cine: Option<Res<crate::cinematic::Cinematic>>,
) {
    let in_world = *client.get() == ClientState::InWorld;

    if in_world && state.0.keybind_open && state.0.keybind_listen.is_some() {
        let Some(layout) = layout.as_deref() else {
            return;
        };
        for key in keys.get_just_pressed() {
            // Lone modifiers stay armed (1.12 BindingUI); wait for the real key.
            if matches!(
                *key,
                KeyCode::ShiftLeft
                    | KeyCode::ShiftRight
                    | KeyCode::ControlLeft
                    | KeyCode::ControlRight
                    | KeyCode::AltLeft
                    | KeyCode::AltRight
                    | KeyCode::SuperLeft
                    | KeyCode::SuperRight
            ) {
                continue;
            }
            let Some(token) = crate::bindings::chord::walk_name(*key, layout) else {
                continue;
            };
            if matches!(token.as_str(), "UNKNOWN" | "SHIFT" | "CTRL" | "ALT") {
                continue;
            }
            // Escape cancels arming without binding.
            if token == "ESCAPE" {
                state.0.keybind_listen = None;
                capture.consumed.push(*key);
                return;
            }
            // KeyBindingsPage order: SHIFT-, then CTRL-, then ALT- prefixes.
            let mut chord = token;
            if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
                chord = format!("SHIFT-{chord}");
            }
            if keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight) {
                chord = format!("CTRL-{chord}");
            }
            if keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight) {
                chord = format!("ALT-{chord}");
            }
            let action = input::keybind_listen_key(&mut state.0, &chord, &frame_snap.0);
            if action != Action::None {
                let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
            }
            capture.consumed.push(*key);
            return;
        }
    }

    // Also set during UiInput (binding walk); keep it true for free-fly / later readers.
    capture.typing = state.0.text_focused();

    let mods = keymap::Mods {
        shift: keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight),
        ctrl: keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight),
        alt: keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight),
        sup: keys.pressed(KeyCode::SuperLeft) || keys.pressed(KeyCode::SuperRight),
    };
    let wl_display = window
        .single()
        .ok()
        .and_then(|(_, handle)| wayland_display(handle));
    let layout_ref = layout.as_deref();

    // Text fields (chat / search / glue name) own typing while focused — glue included.
    if state.0.text_focused() && !keys.just_pressed(KeyCode::Escape) {
        use bevy::input::keyboard::Key;
        let field = input::focused_field(&state.0);
        for ev in key_events.read() {
            if ev.state != bevy::input::ButtonState::Pressed {
                continue;
            }
            if let Some(op) = native_clipboard_chord(ev.key_code, layout_ref, mods) {
                apply_native_clipboard(&mut state.0, op, &mut clipboard, wl_display);
                continue;
            }
            // Cmd/Ctrl letters never insert (Cmd+L must not type "l"); AltGr = Ctrl+Alt passes.
            let skip_char = mods.sup || (mods.ctrl && !mods.alt);
            match &ev.logical_key {
                Key::Backspace => match field {
                    Some(input::TextField::Chat) => {
                        let _ = input::chat_text_input(&mut state.0, "\u{8}");
                    }
                    Some(input::TextField::ItemSearch) => {
                        let _ = input::item_text_input(&mut state.0, "\u{8}");
                    }
                    Some(input::TextField::TeleSearch | input::TextField::TeleCoords) => {
                        let _ = input::tele_text_input(&mut state.0, "\u{8}");
                    }
                    Some(input::TextField::GlueName) => {
                        let _ = input::glue_name_input(&mut state.0, "\u{8}");
                    }
                    None => {}
                },
                Key::Enter => match field {
                    Some(input::TextField::Chat) => {
                        let action = input::chat_text_input(&mut state.0, "\n");
                        if action != Action::None {
                            let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                        }
                    }
                    Some(input::TextField::ItemSearch) => {
                        let action = input::item_submit(&mut state.0);
                        if action != Action::None {
                            let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                        }
                        items_prefs::save(&items_prefs::ItemsPrefs::from_state(&state.0));
                    }
                    Some(input::TextField::TeleSearch | input::TextField::TeleCoords) => {
                        let action = input::tele_submit(&mut state.0);
                        if action != Action::None {
                            let _ = sinks.apply(action, state.0.glue_selected, &mut state.0);
                        }
                        tele_prefs::save(&tele_prefs::TelePrefs::from_state(&state.0));
                    }
                    Some(input::TextField::GlueName) | None => {}
                },
                Key::Character(c) if !skip_char => {
                    apply_native_text_chars(&mut state.0, c.as_str(), &mut sinks);
                }
                _ => {}
            }
        }
        if matches!(
            field,
            Some(input::TextField::ItemSearch | input::TextField::TeleSearch)
        ) {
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

    if !in_world {
        return;
    }

    let snap = &frame_snap.0;
    let action = if keys.just_pressed(KeyCode::Escape) {
        if soloroth_ui::modal::is_blocking(snap) {
            if soloroth_ui::modal::esc_declines(snap) {
                Action::ModalDecline
            } else {
                Action::None
            }
        } else if cine.as_deref().is_some_and(|c| c.is_playing()) {
            // A cinematic is on screen: ESC pops the skip-confirm instead of opening the menu;
            // the dialog is painted next frame from `NativeCinematicSkip`.
            sinks.cine_skip.0 = true;
            Action::None
        } else {
            input::key_snap(&mut state.0, "Escape", snap)
        }
    } else if keys.just_pressed(KeyCode::KeyB) {
        input::key_snap(&mut state.0, "b", snap)
    } else if keys.just_pressed(KeyCode::KeyP) {
        input::key_snap(&mut state.0, "p", snap)
    } else if keys.just_pressed(KeyCode::KeyC) {
        input::key_snap(&mut state.0, "c", snap)
    } else if keys.just_pressed(KeyCode::KeyK) {
        input::key_snap(&mut state.0, "k", snap)
    } else if keys.just_pressed(KeyCode::KeyR) {
        input::key_snap(&mut state.0, "r", snap)
    } else if keys.just_pressed(KeyCode::KeyN) {
        input::key_snap(&mut state.0, "n", snap)
    } else if keys.just_pressed(KeyCode::KeyM) {
        input::key_snap(&mut state.0, "m", snap)
    } else if keys.just_pressed(KeyCode::KeyY) {
        input::key_snap(&mut state.0, "y", snap)
    } else if keys.just_pressed(KeyCode::KeyU) {
        input::key_snap(&mut state.0, "u", snap)
    } else if keys.just_pressed(KeyCode::KeyJ) {
        input::key_snap(&mut state.0, "j", snap)
    } else if keys.just_pressed(KeyCode::KeyI) {
        input::key_snap(&mut state.0, "i", snap)
    } else if keys.just_pressed(KeyCode::KeyX) {
        input::key_snap(&mut state.0, "x", snap)
    } else if keys.just_pressed(KeyCode::KeyO) {
        input::key_snap(&mut state.0, "o", snap)
    } else if keys.just_pressed(KeyCode::KeyH) {
        input::key_snap(&mut state.0, "h", snap)
    } else if keys.just_pressed(KeyCode::KeyL) {
        input::key_snap(&mut state.0, "l", snap)
    } else if keys.just_pressed(KeyCode::KeyG) {
        input::key_snap(&mut state.0, "g", snap)
    } else if keys.just_pressed(KeyCode::Enter) {
        input::key_snap(&mut state.0, "Enter", snap)
    } else if let Some(i) = digit_action(&keys) {
        Action::ActionButton(i)
    } else {
        Action::None
    };

    let mut consumed = Vec::new();
    let esc_pressed = keys.just_pressed(KeyCode::Escape);
    // ESC just opened the cinematic skip-confirm (action stays None): eat the key so it does not
    // also toggle the game menu or reach the world frame.
    if esc_pressed && action == Action::None && sinks.cine_skip.0 {
        consumed.push(KeyCode::Escape);
    }
    if action != Action::None {
        if esc_pressed {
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
        || state.0.skills_open
        || state.0.reputation_open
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
        || state.0.gm_open
        || state.0.chat_open;
    if panel_open || !consumed.is_empty() {
        capture.consumed.extend(consumed);
        if panel_open && keys.just_pressed(KeyCode::Escape) {
            capture.consumed.push(KeyCode::Escape);
        }
        if keys.just_pressed(KeyCode::Enter) {
            capture.consumed.push(KeyCode::Enter);
        }
    }
}

/// Pack the merged bag grid (backpack + equipped bags) by importance / quality / name.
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
    // Flat list is already backpack ‖ equipped bags (see fill_bags).
    let filled = bags.0.iter().filter(|s| !s.empty).count();
    if filled == 0 {
        log.push("无需整理".into());
        return;
    }
    let swaps = soloroth_ui::bag_sort::plan_pack_swaps(&bags.0);
    if swaps.is_empty() {
        log.push("无需整理".into());
        return;
    }
    for sw in &swaps {
        // Same as drag-swap / ui_items: backpack↔backpack uses SwapInvItem, else SwapItem.
        if sw.src_bag == 255 && sw.dst_bag == 255 {
            let _ = commands.0.send(ClientCommand::SwapInvItem {
                src_slot: sw.src_slot,
                dst_slot: sw.dst_slot,
            });
        } else {
            let _ = commands.0.send(ClientCommand::SwapItem {
                dst_bag: sw.dst_bag,
                dst_slot: sw.dst_slot,
                src_bag: sw.src_bag,
                src_slot: sw.src_slot,
            });
        }
    }
    log.push(format!("已整理 {} 格", filled));
}

/// Run queued bag right-clicks through the real item-use fork (bank / sell / equip / use /
/// open / read), or item-target bind when a spell like Disenchant is armed.
///
/// `ScriptItemUse` and `LootSteps` both touch `NetCommands` / `Objects` / `Items`, so they
/// share a [`ParamSet`]. A lootable open (clam) returns [`WireUseKind::Open`] and must go
/// through [`LootSteps::open_item`] — a bare `CMSG_OPEN_ITEM` leaves the latch cold and the
/// type-1 answer is refused.
fn drain_bag_uses(
    mut uses: ResMut<NativeBagUses>,
    mut log: ResMut<NativeLog>,
    mut script: Option<NonSendMut<UiScript>>,
    mut set: ParamSet<(ScriptItemUse, crate::ui_loot::LootSteps)>,
    bags: Res<NativeBagSlots>,
    items: Option<Res<crate::items::Items>>,
) {
    let Some(script) = script.as_deref_mut() else {
        uses.0.clear();
        return;
    };
    for click in uses.0.drain(..) {
        // Merchant open → right-click sells (left-click still picks up). Log「卖出…得到…」.
        let kind = set
            .p0()
            .use_wire_slot(script, click.bag_index, click.slot, click.guid, true);
        match kind {
            crate::ui_items::WireUseKind::Sold if !click.name.is_empty() => {
                let copper = bag_sell_copper(&bags, items.as_deref(), click.guid);
                log.push(format!(
                    "卖出 {}，得到 {}",
                    click.name,
                    crate::ui_loot::native_copper_label(copper)
                ));
            }
            crate::ui_items::WireUseKind::Open(open) => {
                // `open_item_native`: latch + send without ScriptCallHost Resume.
                set.p1().open_item_native(script, open);
                if !click.name.is_empty() {
                    log.push(format!("使用：{}", click.name));
                }
            }
            crate::ui_items::WireUseKind::Used if !click.name.is_empty() => {
                log.push(format!("使用：{}", click.name));
            }
            crate::ui_items::WireUseKind::Banked if !click.name.is_empty() => {
                log.push(format!("存入：{}", click.name));
            }
            _ => {}
        }
    }
}

/// Vendor pay for a bag stack: template sell price × count (whole stack sold).
fn bag_sell_copper(bags: &NativeBagSlots, items: Option<&crate::items::Items>, guid: u64) -> u32 {
    let Some(slot) = bags.0.iter().find(|s| s.guid == guid && !s.empty) else {
        return 0;
    };
    let Some(items) = items else {
        return 0;
    };
    let Some(t) = items.template(slot.entry, guid, crate::query_cache::Ask::Read) else {
        return 0;
    };
    t.sell_price.saturating_mul(slot.count.max(1))
}

/// Visible message-log line under the pointer → rich tip for its `|Hitem:…|` link.
fn message_log_item_tip(
    snap: &soloroth_ui::snapshot::Snapshot,
    state: &UiState,
    items: Option<&crate::items::Items>,
    ask: crate::query_cache::Ask<'_>,
    src: &SnapSources,
    me: Option<&crate::net::ObjectStore>,
    script: Option<&benilla_ui::script::UiScript>,
) -> Option<String> {
    let (px, py) = state.pointer?;
    let items = items?;
    // Match `hud::message_log` layout.
    let (w, h) = soloroth_ui::hud::message_log_outer();
    let edge = soloroth_ui::hud::corner_outer_pad();
    let r = soloroth_ui::quad::Rect::new(edge, snap.screen_h - h - edge, w, h);
    let content = r.inset(soloroth_ui::tokens::UF_BORDER);
    const LINE_H: f32 = 15.0;
    const PAD_X: f32 = 8.0;
    const PAD_Y: f32 = 5.0;
    const GUTTER: f32 = 16.0;
    let max_lines = ((content.h - PAD_Y * 2.0) / LINE_H).floor().max(1.0) as usize;
    let max_scroll = snap.log.len().saturating_sub(max_lines);
    let scroll = state.log_scroll.min(max_scroll);
    let end = snap.log.len().saturating_sub(scroll);
    let start = end.saturating_sub(max_lines);
    if py < content.y + PAD_Y || py > content.bottom() - PAD_Y {
        return None;
    }
    // Map the pointer's device-row back to a log line: a line that wrapped into N rows owns N
    // consecutive bands of LINE_H.
    let row = ((py - content.y - PAD_Y) / LINE_H).floor() as usize;
    let mut acc = 0usize;
    let mut picked = None;
    for (i, line) in snap.log[start..end].iter().enumerate() {
        let rows = line.wrap_rows.max(1);
        if row >= acc && row < acc + rows {
            picked = Some(i);
            break;
        }
        acc += rows;
    }
    let line = &snap.log[start + picked?];
    let (entry, enchant, prop, _suffix) = parse_item_hyperlink(&line.text)?;
    // Approximate: tip when pointer is in the text band (full line is fine for one-link loot).
    let text_w = (content.w - PAD_X * 2.0 - GUTTER).max(24.0);
    if px < content.x + PAD_X || px > content.x + PAD_X + text_w {
        return None;
    }
    let t = items.template(entry, 0, ask)?;
    let empty_mods = crate::spell::SpellModifiers::default();
    let spell_ctx = src.spells.as_deref().map(|sp| snapshot::ItemTipSpellCtx {
        spells: sp,
        me,
        mods: src.spell_mods.as_deref().unwrap_or(&empty_mods),
        skill_lines: src.skill_lines.as_deref(),
        items: Some(items),
        script,
        ask,
        known: src.actions.as_ref().map(|a| &a.spells),
    });
    let props = src.random_props.as_deref();
    let roll = prop as i32;
    let display_name =
        (roll != 0).then(|| crate::items::item_display_name(&t.name, roll, props));
    let enchants = if enchant != 0 {
        crate::items::enchant_lines(
            std::iter::once((0u8, enchant as i32, 0u32, None)),
            src.enchants.as_deref(),
        )
    } else {
        Vec::new()
    };
    let inst = snapshot::ItemTipInstance {
        enchants,
        display_name,
        random_placeholder: false,
    };
    Some(snapshot::with_equip_compare(
        entry,
        t,
        &snap.equipment,
        items,
        spell_ctx.as_ref(),
        Some(&inst),
        &|guid, worn| {
            snapshot::tip_instance_for(guid, worn, &src.objects, src.enchants.as_deref(), props, false)
        },
    ))
}

/// `|Hitem:entry:enchant:prop:suffix|h[Name]|h` → numeric fields.
fn parse_item_hyperlink(text: &str) -> Option<(u32, u32, u32, u32)> {
    let start = text.find("|Hitem:")?;
    let rest = &text[start + 7..];
    let end = rest.find("|h")?;
    let payload = &rest[..end];
    let mut parts = payload.split(':');
    let entry = parts.next()?.parse().ok()?;
    let enchant = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let prop = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let suffix = parts.next().unwrap_or("0").parse().unwrap_or(0);
    Some((entry, enchant, prop, suffix))
}

/// Native `BIND_ENCHANT` / `REPLACE_ENCHANT` Accept: apply without a lent call host.
fn drain_native_enchant_confirm(
    mut req: ResMut<crate::spell::targeting::NativeEnchantModalReq>,
    mut pending: ResMut<crate::spell::targeting::PendingEnchantConfirm>,
    mut parked: ResMut<crate::spell::targeting::EnchantConfirmItem>,
    mut ladder: crate::spell::CastLadder,
    enchants: Option<Res<crate::items::Enchants>>,
    mut script: Option<NonSendMut<UiScript>>,
) {
    let Some(confirm) = req.0.take() else {
        return;
    };
    pending.clear();
    let popup = crate::spell::targeting::confirm_enchant(
        &mut ladder,
        enchants.as_deref(),
        &mut parked,
        benilla_ui::script::EnchantAnswer {
            confirm,
            may_cast: true,
        },
    );
    if let Some(popup) = popup {
        pending.latch(&popup);
        if let Some(script) = script.as_deref_mut() {
            popup.fire(script);
        }
    }
}

/// Paper-doll clicks: item-target bind when armed, else unequip into the backpack.
/// Native UI does not need FrameXML — bind works with or without a VM.
fn drain_inv_clicks(
    mut clicks: ResMut<NativeInvClicks>,
    mut log: ResMut<NativeLog>,
    mut script: Option<NonSendMut<UiScript>>,
    mut item_use: ScriptItemUse,
    commands: Option<Res<NetCommands>>,
) {
    for click in clicks.0.drain(..) {
        if item_use.pick_inventory_wire(script.as_deref_mut(), click.slot, click.guid) {
            continue;
        }
        if let Some(c) = commands.as_deref() {
            let _ = c.0.send(ClientCommand::AutoStoreBagItem {
                src_bag: 255,
                src_slot: click.slot,
                dst_bag: 255,
            });
            log.push(format!("卸下装备槽 {}", click.slot));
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

fn drain_native_attack(mut pending: ResMut<NativeAttackPending>, mut attack: AttackPress) {
    if !pending.0 {
        return;
    }
    pending.0 = false;
    // AttackPress already holds Selection as ResMut — don't take a second Res (B0002).
    let passed = attack.selection.guid;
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

#[cfg(test)]
mod minimap_tele_tests {
    use super::*;
    use soloroth_ui::quad::Rect;
    use soloroth_ui::snapshot::Snapshot;

    fn run(px: f32, py: f32, click_x: f32, click_y: f32) -> (f32, f32) {
        let mut state = UiState::default();
        // 140×140 minimap seat with centre (170, 170).
        state.minimap_rect = Some(Rect::new(100.0, 100.0, 140.0, 140.0));
        let mut snap = Snapshot::default();
        snap.pos_x = px;
        snap.pos_y = py;
        let zoom = MinimapZoom {
            outdoor: 3,
            inside: 3,
        };
        fill_minimap_tele(&mut state, click_x, click_y, &snap, &zoom, false);
        state.minimap_tele.expect("marker set").world
    }

    #[test]
    fn centre_click_maps_to_player() {
        let (x, y) = run(1000.0, 2000.0, 170.0, 170.0);
        assert!((x - 1000.0).abs() < 0.01, "x={x}");
        assert!((y - 2000.0).abs() < 0.01, "y={y}");
    }

    #[test]
    fn inverse_matches_forward_transform() {
        let px = 1000.0;
        let py = 2000.0;
        let side = 140.0;
        let radius = benilla_ui::widget::minimap_radius_yd(3, 3, false);
        let k = side * 0.5 / radius;
        let (cx, cy) = (170.0, 170.0);
        // World point north (+X) and west-ish (-Y) of the player.
        let wx = px + 50.0;
        let wy = py - 30.0;
        // Forward (BlipCtx::offset): screen = centre + ((py - wy)·k, (px - wx)·k).
        let sx = cx + (py - wy) * k;
        let sy = cy + (px - wx) * k;
        let (x, y) = run(px, py, sx, sy);
        assert!((x - wx).abs() < 0.01, "x={x} expected {wx}");
        assert!((y - wy).abs() < 0.01, "y={y} expected {wy}");
    }

    #[test]
    fn axes_point_the_right_way() {
        // +Y world renders to the left → clicking right of centre lowers world Y.
        let (_x, right_y) = run(1000.0, 2000.0, 170.0 + 40.0, 170.0);
        assert!(right_y < 2000.0, "right_y={right_y}");
        // +X world (north) renders up → clicking above centre raises world X.
        let (up_x, _y) = run(1000.0, 2000.0, 170.0, 170.0 - 40.0);
        assert!(up_x > 1000.0, "up_x={up_x}");
    }
}

#[cfg(test)]
mod cine_skip_tests {
    use super::*;
    use crate::cinematic::Cinematic;
    use soloroth_ui::snapshot::{ConfirmKind, Snapshot};

    fn modal_kind(snap: &Snapshot) -> Option<ConfirmKind> {
        snap.modal.as_ref().map(|m| m.kind.clone())
    }

    #[test]
    fn pending_with_playing_cinematic_opens_confirm() {
        let cine = Cinematic::playing_for_test();
        let mut pending = NativeCinematicSkip(true);
        let mut snap = Snapshot::default();
        fill_cinematic_skip_modal(&mut snap, Some(&cine), &mut pending);
        assert_eq!(modal_kind(&snap), Some(ConfirmKind::CinematicSkip));
        assert!(pending.0, "kept pending while the shot still plays");
    }

    #[test]
    fn pending_dropped_when_cinematic_absent() {
        let mut pending = NativeCinematicSkip(true);
        let mut snap = Snapshot::default();
        fill_cinematic_skip_modal(&mut snap, None, &mut pending);
        assert!(snap.modal.is_none(), "no dialog once the shot ended");
        assert!(!pending.0, "stale pending cleared when nothing is playing");
    }

    #[test]
    fn no_pending_leaves_modal_alone() {
        let cine = Cinematic::playing_for_test();
        let mut pending = NativeCinematicSkip(false);
        let mut snap = Snapshot::default();
        fill_cinematic_skip_modal(&mut snap, Some(&cine), &mut pending);
        assert!(snap.modal.is_none());
    }

    #[test]
    fn does_not_overwrite_an_open_dialog() {
        let cine = Cinematic::playing_for_test();
        let mut pending = NativeCinematicSkip(true);
        let mut snap = Snapshot::default();
        snap.modal = Some(soloroth_ui::modal::sample_for_tests());
        let before = modal_kind(&snap);
        fill_cinematic_skip_modal(&mut snap, Some(&cine), &mut pending);
        assert_eq!(modal_kind(&snap), before, "an existing modal keeps priority");
    }
}
