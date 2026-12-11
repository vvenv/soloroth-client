//! Fill [`soloroth_ui::snapshot::Snapshot`] from live Bevy resources.

use std::time::Instant;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use benilla_assets::coords::bevy_to_wow;
use benilla_protocol::messages::{
    ACTION_KIND_ITEM, ACTION_KIND_MACRO, ACTION_KIND_SPELL, BAG_PLAYER_INVENTORY, PLAYER_SKILL_SLOTS,
    SLOT_BAG_FIRST,
};
use benilla_formats::{SpellDisplay, SPELL_EFFECT_CREATE_ITEM};
use benilla_world::world_map::CurrentMap;
use soloroth_ui::snapshot::{
    AchSnap, ActionSlot, AuraSnap, BagPage, BagSlot, CharRow, CharStatsSnap, ConfirmDialogSnap,
    ConfirmKind, CraftDifficulty, CraftReagent, CraftRow, DungeonBossSnap, DungeonSnap, EquipSlotSnap,
    FarmSnap, GossipOptionSnap, InspectSnap, ItemRow, KeybindSnap, LogLine, MapContinentSheetSnap,
    MapCorpseSnap, MapLandmarkSnap, MapOverlaySnap, MapPlaceSnap, MapPoiSnap, MapZoneSnap,
    OptionsSnap, RepSnap, SkillSnap, Snapshot, SpellTabSnap, TalentNodeSnap, TalentTabSnap,
    TrackButtonSnap, UnitSnap,
};
use soloroth_ui::Mode;

use crate::area::{AreaTableRes, CommittedZone, CommittedZoneText};
use crate::chr_classes::ChrClassTable;
use crate::creature_anim::Casting;
use crate::cvars::Cvars;
use crate::entities::ItemDisplays;
use crate::glue_session::roster::Roster;
use crate::items::Items;
use crate::names::NameCache;
use crate::net::{NetCommands, ObjectStore, Objects, SelfGuid, SelfPlayer};
use crate::player::Player;
use crate::query_cache::Ask;
use crate::spell::group_relation::GroupRoster;
use crate::target::Selection;
use crate::ui_action::{
    spell_action_icon, ActionSlots, LearnedAbilities, PlayerActions, Spells, MISSING_ITEM_ICON,
};
use crate::ui_bank::BankOpen;
use crate::ui_gossip::GossipState;
use crate::ui_items::{item_icon, wire_pos};
use crate::ui_loot::LootState;
use crate::ui_merchant::MerchantOpen;
use crate::ui_talent::{self, Known, Talents};
use crate::ui_trainer::TrainerOpen;
use crate::ui_tradeskill::TradeSkillOpen;
use crate::ui_craft::CraftOpen;
use crate::ui_world_map::{WorldMapCatalog, WorldMapUiData};
use crate::ui_spellbook::SkillLines;
use crate::death::{DeathLatches, DeathNet};
use crate::ui_bind_confirm::{PendingBindOnUse, PendingEquip, PendingEquips};
use crate::ui_party::GroupState;
use crate::spell::cast_target::CastTargeting;
use crate::spell::targeting::TargetingWants;
use crate::spell::{Cooldowns, SpellModifiers, SpellTargeting};
use crate::ui_action::ActionStateMemory;
use crate::ui_aura::PlayerAuraCache;

use super::{
    loot_fx::NativeLootFx, AchievementUiState, DungeonProgressSnap, NativeAchToast,
    NativeFarm, NativeLog, NativeNewSpellToast,
};
use crate::ui_mirror::MirrorTimers;

/// Live world/glue facts for one paint.
#[derive(SystemParam)]
pub(super) struct SnapSources<'w, 's> {
    pub self_guid: Res<'w, SelfGuid>,
    pub objects: Objects<'w, 's>,
    pub me_cast: Query<'w, 's, &'static Casting, With<SelfPlayer>>,
    pub selection: Option<Res<'w, Selection>>,
    pub names: Option<Res<'w, NameCache>>,
    pub commands: Option<Res<'w, NetCommands>>,
    pub roster: Option<Res<'w, Roster>>,
    pub classes: Option<Res<'w, ChrClassTable>>,
    pub areas: Option<Res<'w, AreaTableRes>>,
    pub zone_text: Option<Res<'w, CommittedZoneText>>,
    /// Top-level area id for world-map open (`SetMapToCurrentZone` resolver).
    pub committed_zone: Option<Res<'w, CommittedZone>>,
    pub slots: Option<Res<'w, ActionSlots>>,
    pub spells: Option<Res<'w, Spells>>,
    pub actions: Option<Res<'w, PlayerActions>>,
    pub items: Option<Res<'w, Items>>,
    pub icons: Option<Res<'w, ItemDisplays>>,
    pub group: Option<Res<'w, GroupRoster>>,
    pub talents: Option<Res<'w, Talents>>,
    pub player: Option<Res<'w, Player>>,
    pub map: Option<Res<'w, CurrentMap>>,
    pub loot_state: Option<Res<'w, LootState>>,
    pub merchant: Option<Res<'w, MerchantOpen>>,
    pub trainer: Option<Res<'w, TrainerOpen>>,
    pub gossip: Option<Res<'w, GossipState>>,
    pub bank: Option<Res<'w, BankOpen>>,
    pub bank_prices: Option<Res<'w, crate::ui_bank::BankPrices>>,
    pub tradeskill: Option<Res<'w, TradeSkillOpen>>,
    pub craft: Option<Res<'w, CraftOpen>>,
    pub cvars: Option<Res<'w, Cvars>>,
    pub farm: Res<'w, NativeFarm>,
    pub log: Res<'w, NativeLog>,
    pub ach: Res<'w, AchievementUiState>,
    pub dungeon: Res<'w, DungeonProgressSnap>,
    pub ach_toast: Res<'w, NativeAchToast>,
    pub new_spells: Res<'w, NativeNewSpellToast>,
    pub loot_fx: Res<'w, NativeLootFx>,
    pub mirror_timers: Res<'w, MirrorTimers>,
    pub world_map: Option<Res<'w, WorldMapCatalog>>,
    pub world_map_data: Option<Res<'w, WorldMapUiData>>,
    pub area_poi: Option<Res<'w, crate::area_poi::AreaPoiRes>>,
    /// Guard-directions flag (`SMSG_GOSSIP_POI`); already drawn on the minimap, this feeds the
    /// product-UI world map so the red flag shows alongside the DBC landmarks.
    pub poi_marker: Option<Res<'w, crate::poi_marker::PoiMarker>>,
    pub aura_cache: Option<Res<'w, PlayerAuraCache>>,
    pub aura_durations: Option<Res<'w, crate::ui_aura::AuraDurations>>,
    pub time: Res<'w, Time<Real>>,
    pub cooldowns: Option<Res<'w, Cooldowns>>,
    pub action_memory: Option<Res<'w, ActionStateMemory>>,
    pub skill_lines: Option<Res<'w, SkillLines>>,
    pub factions: Option<Res<'w, crate::target::Factions>>,
    pub reputations: Option<Res<'w, crate::net::Reputations>>,
    /// The registrar's latches (skinning spell id, …) for world tooltips.
    pub learned: Option<Res<'w, LearnedAbilities>>,
    pub spell_mods: Option<Res<'w, SpellModifiers>>,
    pub targeting: CastTargeting<'w, 's>,
    /// Cursor word for Disenchant / enchant scroll / poison item binds.
    pub spell_targeting: Option<Res<'w, SpellTargeting>>,
    /// Native `BIND_ENCHANT` / `REPLACE_ENCHANT` (FrameXML StaticPopup skipped).
    pub pending_enchant: Option<Res<'w, crate::spell::targeting::PendingEnchantConfirm>>,
    pub death_net: Option<Res<'w, DeathNet>>,
    pub death_latches: Option<Res<'w, DeathLatches>>,
    pub group_state: Option<Res<'w, GroupState>>,
    pub pending_equips: Option<Res<'w, PendingEquips>>,
    pub pending_use: Option<Res<'w, PendingBindOnUse>>,
    /// Innkeeper `CONFIRM_BINDER` latch (native modal; FrameXML StaticPopup is skipped).
    pub binder: Option<Res<'w, crate::ui_binder::BinderState>>,
    /// Class trainer respec latch (`CONFIRM_TALENT_WIPE`, native modal; StaticPopup is skipped).
    pub talent_wipe: Option<Res<'w, crate::ui_talent_wipe::TalentWipeState>>,
    pub dialog_reach: crate::ui_dialog_verbs::DialogReach<'w, 's>,
    pub area_underfoot: benilla_world::world_point::AreaUnderfoot<'w>,
    /// `SpellItemEnchantment.dbc` names for tip enchant / random-suffix lines.
    pub enchants: Option<Res<'w, crate::items::Enchants>>,
    /// `ItemRandomProperties.dbc` for suffixed names and catalog random-roll tips.
    pub random_props: Option<Res<'w, crate::items::RandomProperties>>,
}

/// Build one frame of UI facts. `talent_tab` is the open talent tree index from [`UiState`].
/// `map_continent` selects which continent's zones are listed.
pub(super) fn build(
    w: f32,
    h: f32,
    mode: Mode,
    src: &SnapSources,
    talent_tab: usize,
    map_continent: usize,
) -> Snapshot {
    let mut snap = Snapshot {
        screen_w: w,
        screen_h: h,
        // Solo Adapta minimap: same corner outer pad as message log / command strip.
        minimap_rect: Some(soloroth_ui::hud::minimap_seat(w)),
        clock: local_clock(),
        log: src
            .log
            .0
            .iter()
            .cloned()
            .map(|text| LogLine { text, wrap_rows: 1 })
            .collect(),
        options: options_snap(src),
        farm: farm_snap(src),
        achievements: ach_snap(src),
        new_spells: src
            .new_spells
            .spells
            .iter()
            .map(|t| soloroth_ui::snapshot::NewSpellSnap {
                spell_id: t.spell_id,
                name: t.name.clone(),
                icon: new_spell_toast_icon(t, src),
            })
            .collect(),
        dungeon: dungeon_snap(src),
        loot_fx: src.loot_fx.snaps(),
        wants_item_target: src
            .spell_targeting
            .as_ref()
            .is_some_and(|t| t.wants(TargetingWants::Item)),
        ..Default::default()
    };

    if mode == Mode::Glue {
        if let Some(roster) = src.roster.as_deref() {
            snap.chars = roster
                .chars
                .iter()
                .map(|c| CharRow {
                    name: c.name.clone(),
                    level: c.level,
                    class_name: src
                        .classes
                        .as_ref()
                        .and_then(|t| t.0.name(u32::from(c.class)))
                        .unwrap_or("")
                        .to_string(),
                    zone: src
                        .areas
                        .as_ref()
                        .and_then(|a| a.0.name(c.zone))
                        .unwrap_or("")
                        .to_string(),
                })
                .collect();
            if let Some(pick) = roster.pending_pick {
                if let Some(i) = roster.chars.iter().position(|c| c.guid == pick) {
                    snap.selected_char = i;
                }
            }
        }
        // Create catalog is filled by the host after build (needs World).
        return snap;
    }

    snap.zone = src
        .zone_text
        .as_ref()
        .map(|z| z.0.clone())
        .unwrap_or_default();
    snap.map_id = src.map.as_ref().map(|m| m.0).unwrap_or(0);
    if let Some(player) = src.player.as_ref() {
        let wow = bevy_to_wow(player.pos);
        snap.pos_x = wow[0];
        snap.pos_y = wow[1];
        snap.pos_z = wow[2];
        snap.facing = player.facing();
    }
    fill_world_map(&mut snap, src, map_continent);
    snap.map_corpse = src.death_net.as_ref().and_then(|d| {
        let c = d.corpse.as_ref()?;
        Some(MapCorpseSnap {
            map_id: u32::try_from(c.display_map).unwrap_or(u32::MAX),
            x: c.position[0],
            y: c.position[1],
            // Stock CORPSE_RED; Soloroth product UI is Chinese.
            name: "尸体".into(),
        })
    });
    // The guard's directions red flag, if the packet holds one (SMSG_GOSSIP_POI → PoiMarker).
    // The minimap already draws it via `minimap::blips::emit_landmarks`; this is the product-UI
    // world-map half. The host-side `expire_marker` clears the resource at 8 min / 10 yd arrival.
    snap.map_poi = src
        .poi_marker
        .as_ref()
        .and_then(|m| m.poi.clone())
        .map(|poi| MapPoiSnap {
            map_id: poi.continent_id,
            x: poi.pos[0],
            y: poi.pos[1],
            name: poi.name.clone(),
            icon: poi.icon,
        });

    let me_guid = src.self_guid.0;
    let me_store = me_guid.and_then(|g| src.objects.store(g));

    if let Some(store) = me_store {
        snap.player = unit_snap(
            me_guid.unwrap_or(0),
            store,
            src.names.as_deref(),
            src.commands.as_deref(),
        );
        snap.player.select_token = "player".into();
        if let (Some(cache), Some(spells)) = (src.aura_cache.as_ref(), src.spells.as_ref()) {
            let now = src.time.elapsed_secs_f64();
            snap.player.auras = display_auras(crate::ui_aura::native_player_aura_snaps(
                cache,
                spells,
                src.aura_durations.as_deref(),
                now,
            ));
        }
        snap.gold = store.0.player_money().unwrap_or(0);
        snap.xp = store.0.player_xp().unwrap_or(0) as f32;
        snap.xp_max = store.0.player_next_level_xp().unwrap_or(0) as f32;
        // `GetXPExhaustion`: rest byte 1 → pool × Exhaustion.dbc row-1 factor (2.0).
        snap.xp_rested = match store.0.player_rest_state() {
            Some(1) => store.0.player_rest_state_experience().unwrap_or(0) as f32 * 2.0,
            _ => 0.0,
        };

        fill_bags(&mut snap, src, store);
        fill_equipment(&mut snap, src, store);
        fill_char_stats(&mut snap, store);
        fill_talents(&mut snap, src, store, talent_tab);
        if src.bank.as_ref().is_some_and(|b| b.is_open()) {
            fill_bank(&mut snap, src, store);
        }
        fill_craft(&mut snap, src, store);
        fill_skills(&mut snap, src, store);
        fill_reputations(&mut snap, src, store);

        if let Some(pet_guid) = store.0.unit_pet_guid().filter(|g| *g != 0) {
            if let Some(pet_store) = src.objects.store(pet_guid) {
                snap.pet = unit_snap(
                    pet_guid,
                    pet_store,
                    src.names.as_deref(),
                    src.commands.as_deref(),
                );
                snap.pet.select_token = "pet".into();
                if let Some(spells) = src.spells.as_ref() {
                    snap.pet.auras =
                        display_auras(crate::ui_aura::native_unit_aura_snaps(pet_store, spells));
                }
            }
        }
    } else if let Some(row) = src.roster.as_ref().and_then(|r| r.pending_row()) {
        snap.player = UnitSnap {
            name: row.name.clone(),
            level: row.level,
            class_id: 0,
            race_id: 0,
            health: 1.0,
            health_max: 1.0,
            power: 0.0,
            power_max: 0.0,
            power_type: 0,
            exists: true,
            guid: row.guid,
            select_token: "player".into(),
            ..Default::default()
        };
    }

    if let Some(sel) = src.selection.as_ref().and_then(|s| s.guid.zip(s.target)) {
        if let Some(store) = src.objects.store_of(sel.1) {
            snap.target = unit_snap(sel.0, store, src.names.as_deref(), src.commands.as_deref());
            snap.target.select_token = "target".into();
            if let Some(spells) = src.spells.as_ref() {
                snap.target.auras =
                    display_auras(crate::ui_aura::native_unit_aura_snaps(store, spells));
            }
            // `targettarget`: one hop off the target's UNIT_FIELD_TARGET.
            snap.targettarget = hop_target_snap(store, src, "targettarget".into(), true);
        }
    }

    if let Some(group) = src.group.as_deref() {
        for (i, &guid) in group.party.iter().take(4).enumerate() {
            if guid == 0 || Some(guid) == me_guid {
                continue;
            }
            let Some(store) = src.objects.store(guid) else {
                continue;
            };
            let mut u = unit_snap(guid, store, src.names.as_deref(), src.commands.as_deref());
            u.select_token = format!("party{}", i + 1);
            if let Some(spells) = src.spells.as_ref() {
                u.auras = display_auras(crate::ui_aura::native_unit_aura_snaps(store, spells));
            }
            // Compact partyNtarget face (no auras) — parallel to `snap.party`.
            let pt = hop_target_snap(store, src, format!("party{}target", i + 1), false);
            snap.party.push(u);
            snap.party_targets.push(pt);
        }
    }

    if let Ok(cast) = src.me_cast.single() {
        let display = src
            .spells
            .as_ref()
            .and_then(|s| s.catalog.get(cast.spell_id));
        let name = display
            .map(|d| d.name.clone())
            .unwrap_or_else(|| format!("#{}", cast.spell_id));
        snap.cast_name = Some(name);
        // Crafted product art when the spell creates an item (same idea as GetTradeSkillIcon);
        // otherwise the spell / skill icon.
        let ask = match src.commands.as_deref() {
            Some(c) => Ask::New(c),
            None => Ask::Read,
        };
        snap.cast_icon = display.and_then(|d| {
            cast_progress_icon(d, src.items.as_deref(), src.icons.as_deref(), ask)
        });
        // Any interrupt flag / channeled cast → reddish bar (Adapta interruptible).
        snap.cast_interruptible = display.is_some_and(|d| {
            d.interrupt_flags != 0 || d.attributes_ex & 0x4 != 0 // SPELL_ATTR_EX_IS_CHANNELED
        });
        // Fill and timer use the real cast window (not a fixed 3s), so the thumb tracks progress.
        let total_ms = cast.duration_ms.max(1) as f32;
        let (elapsed_ms, frac) = match cast.until {
            Some(until) => {
                let left = until.saturating_duration_since(Instant::now()).as_millis() as f32;
                let elapsed = (total_ms - left).clamp(0.0, total_ms);
                (elapsed, (elapsed / total_ms).clamp(0.0, 1.0))
            }
            None => (total_ms * 0.5, 0.5),
        };
        snap.cast_frac = frac;
        snap.cast_elapsed = elapsed_ms / 1000.0;
        snap.cast_total = cast.duration_ms as f32 / 1000.0;
    }

    // Breath / fatigue / feign: integrate off the wire; caption from spell or product label.
    snap.mirror_timers = src.mirror_timers.snaps(|spell_id| {
        (spell_id != 0)
            .then(|| {
                src.spells
                    .as_ref()
                    .and_then(|s| s.catalog.get(spell_id).map(|d| d.name.clone()))
            })
            .flatten()
    });

    // Main 0..12 + 主上 12..24 + left 24..42 + right 42..60 (soloroth_ui::action_ui_to_wire).
    snap.actions = (0..soloroth_ui::state::id::ACTION_SLOT_COUNT)
        .map(|ui| {
            action_face(
                src,
                soloroth_ui::action_ui_to_wire(ui),
                me_store,
            )
        })
        .collect();

    if let (Some(actions), Some(spells)) = (src.actions.as_ref(), src.spells.as_ref()) {
        let race = me_store
            .map(|s| s.0.unit_race().unwrap_or(1))
            .unwrap_or(1);
        let class = me_store
            .map(|s| s.0.unit_class().unwrap_or(1))
            .unwrap_or(1);
        let lines = src.skill_lines.as_ref().map(|l| &l.catalog);
        let order = crate::ui_spellbook::book_order(&actions.spells, &spells.catalog, lines, race, class);
        // Rebuild tabs against the rows we actually keep, so a missing catalog
        // entry cannot shift later slots relative to tab offsets.
        let mut spells_out = Vec::with_capacity(order.slots.len());
        let mut tabs_out = Vec::with_capacity(order.tabs.len());
        for t in &order.tabs {
            let name = match &t.name {
                benilla_ui::script::SpellTabName::General => "通用".to_string(),
                benilla_ui::script::SpellTabName::Line(n) => n.clone(),
                benilla_ui::script::SpellTabName::Missing => "其他".to_string(),
            };
            let start = spells_out.len();
            let slot_start = t.offset as usize;
            let slot_end = slot_start.saturating_add(t.num_spells as usize);
            for &id in order.slots.get(slot_start..slot_end).unwrap_or(&[]) {
                let Some(d) = spells.catalog.get(id) else {
                    continue;
                };
                spells_out.push(ItemRow {
                    name: if let Some(rank) = &d.rank {
                        format!("{} ({})", d.name, rank)
                    } else {
                        d.name.clone()
                    },
                    icon: d.icon.clone(),
                    price: 0,
                    spell_id: id,
                    // Expanded later by [`expand_spell_details`] (needs TokenContext + globals).
                    detail: String::new(),
                });
            }
            tabs_out.push(SpellTabSnap {
                name,
                icon: t.texture.clone(),
                offset: start,
                count: spells_out.len() - start,
            });
        }
        snap.spell_tabs = tabs_out;
        snap.spells = spells_out;
        snap.companion_known = actions.spells.iter().copied().collect();
        fill_track_buttons(&mut snap, &actions.spells, &spells.catalog, me_store);
    }

    fill_npc_panels(&mut snap, src, me_store);
    fill_modals(&mut snap, src, me_store);
    fill_inspect(&mut snap, src);
    fill_keybinds(&mut snap, src);

    snap
}

fn farm_snap(src: &SnapSources) -> FarmSnap {
    let f = &src.farm;
    if !f.active {
        return FarmSnap::default();
    }
    let elapsed = f
        .started
        .map(|t| t.elapsed().as_secs() as u32)
        .unwrap_or(0);
    FarmSnap {
        active: true,
        mode: f.mode_zh.clone(),
        radius: f.radius,
        elapsed_secs: elapsed,
        kills: f.kills,
        copper_delta: f.copper_delta,
    }
}

fn ach_snap(src: &SnapSources) -> AchSnap {
    let mut toasts = Vec::new();
    if let Some((title, _)) = &src.ach_toast.current {
        toasts.push(title.clone());
    }
    // Criteria ids are `achievement_id * 100 + n` (tools/achievements/gen-achievements.py).
    let mut by_ach: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    for (&criteria_id, &counter) in &src.ach.progress {
        let ach_id = criteria_id / 100;
        if ach_id == 0 {
            continue;
        }
        let e = by_ach.entry(ach_id).or_insert(0);
        *e = (*e).max(counter);
    }
    AchSnap {
        earned: src.ach.earned.keys().copied().collect(),
        progress: src.ach.progress.iter().map(|(&k, &v)| (k, v)).collect(),
        row_progress: by_ach.into_iter().collect(),
        toasts,
    }
}

fn fill_world_map(snap: &mut Snapshot, src: &SnapSources, map_continent: usize) {
    let Some(catalog) = src.world_map.as_ref() else {
        return;
    };
    // Classic WorldMapDetailFrame is 1002×668; overlay hit centres → zone-map UV.
    const DETAIL_W: f32 = 1002.0;
    const DETAIL_H: f32 = 668.0;
    snap.map_explored = src
        .self_guid
        .0
        .and_then(|g| src.objects.store(g))
        .map(|store| crate::ui_world_map::explored_of(&store.0))
        .unwrap_or_default();
    snap.map_continents = catalog.0.iter().map(|c| c.name.clone()).collect();
    snap.map_world_sheets = catalog
        .0
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let (offset_u, offset_v, scale, highlight_tex_pct) = c.sheet.map_or(
                (0.0, 0.0, 1.0, (1.0, 1.0)),
                |s| {
                    let count =
                        |lo: u32, hi: u32| (hi as i32).wrapping_sub(lo as i32).wrapping_add(1) as f32;
                    let (tw, th) = (
                        count(s.tiles.0, s.tiles.1),
                        count(s.tiles.2, s.tiles.3),
                    );
                    // Stock world highlight: longer axis fills the BLP (`0x4a83b9`).
                    let tex_pct = if tw > th {
                        (1.0, th / tw)
                    } else if th > 0.0 {
                        (tw / th, 1.0)
                    } else {
                        (1.0, 1.0)
                    };
                    (s.offset.0, s.offset.1, s.scale, tex_pct)
                },
            );
            MapContinentSheetSnap {
                name: c.name.clone(),
                map_file: c.map_file.clone(),
                map_id: src
                    .world_map_data
                    .as_ref()
                    .and_then(|d| d.continent_map_id(i))
                    .unwrap_or(0),
                loc_rect: c.loc_rect,
                world_rect: c.world_rect,
                offset_u,
                offset_v,
                scale,
                highlight_tex_pct,
            }
        })
        .collect();
    let ci = map_continent.min(catalog.0.len().saturating_sub(1));
    let Some(cont) = catalog.0.get(ci) else {
        return;
    };
    snap.map_continent_file = cont.map_file.clone();
    snap.map_continent_rect = cont.loc_rect;
    // The hover/click law the reference uses (`0x4a6ec0`): the continent's zone bitmap, not the
    // loc rects' bounding boxes, which overlap at coasts and so misname the hover region.
    snap.map_zone_grid = cont.zone_grid.clone();
    // Stock OnShow → SetMapToCurrentZone: continent + zone from map id + committed top area.
    if let Some(data) = src.world_map_data.as_ref() {
        let top = src.committed_zone.as_ref().and_then(|z| z.0);
        if let Some((pci, pzi)) = data.player_map_focus(snap.map_id, top) {
            snap.map_player_continent = Some(pci);
            snap.map_player_zone = pzi;
        }
    }
    let map_id = src
        .world_map_data
        .as_ref()
        .and_then(|d| d.continent_map_id(ci))
        .unwrap_or(snap.map_id);
    let pois = src.area_poi.as_ref().map(|p| &p.0);
    let explored = &snap.map_explored;
    snap.map_zones = cont
        .zones
        .iter()
        .map(|z| {
            let (l, r, t, b) = z.loc_rect;
            let overlays: Vec<MapOverlaySnap> = z
                .overlays
                .iter()
                .map(|o| MapOverlaySnap {
                    texture: o.texture.clone(),
                    width: o.width,
                    height: o.height,
                    offset_x: o.offset_x,
                    offset_y: o.offset_y,
                    explore_bits: o.explore_bits.clone(),
                    area_name: o.area_name.clone(),
                    hit_rect: o.hit_rect,
                })
                .collect();
            // Place labels only for revealed overlays (stock fog hides fogged sub-area names).
            let places: Vec<MapPlaceSnap> = overlays
                .iter()
                .filter(|o| map_overlay_revealed(o, explored))
                .filter_map(|o| {
                    let name = o.area_name.as_ref()?.clone();
                    let (top, left, bottom, right) = o.hit_rect;
                    if right <= left || bottom <= top {
                        return None;
                    }
                    Some(MapPlaceSnap {
                        name,
                        u: (left as f32 + right as f32) * 0.5 / DETAIL_W,
                        v: (top as f32 + bottom as f32) * 0.5 / DETAIL_H,
                    })
                })
                .collect();
            // Zone-level AreaPOI (Brill, inns, …): flag 0x04, projected into this zone's rect.
            let landmarks: Vec<MapLandmarkSnap> = pois
                .map(|cat| {
                    cat.rows()
                        .filter_map(|(_, poi)| {
                            if poi.continent_id != map_id || poi.flags & 0x04 == 0 {
                                return None;
                            }
                            if poi.name.is_empty() {
                                return None;
                            }
                            let (u, v) = map_zone_uv(z.loc_rect, poi.pos[0], poi.pos[1])?;
                            // Stock substitutes cell 15 at zone level unless Flags & 0x80.
                            let icon = if poi.flags & 0x80 != 0 {
                                poi.icon
                            } else {
                                15
                            };
                            Some(MapLandmarkSnap {
                                name: poi.name.clone(),
                                u,
                                v,
                                icon,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            MapZoneSnap {
                name: z.name.clone(),
                map_id,
                x: (l + r) * 0.5,
                y: (t + b) * 0.5,
                loc_rect: z.loc_rect,
                map_file: z.map_file.clone(),
                places,
                landmarks,
                overlays,
            }
        })
        .collect();
}

fn map_overlay_revealed(o: &MapOverlaySnap, explored: &[u32]) -> bool {
    o.explore_bits.iter().any(|&bit| {
        explored
            .get((bit / 32) as usize)
            .is_some_and(|w| w & (1 << (bit % 32)) != 0)
    })
}

/// Stock `zone_uv` (`0x4a7360`): None when outside the rect (Lua hides as 0,0).
fn map_zone_uv(rect: (f32, f32, f32, f32), wx: f32, wy: f32) -> Option<(f32, f32)> {
    let (left, right, top, bottom) = rect;
    let span_y = left - right;
    let span_x = top - bottom;
    if span_y == 0.0 || span_x == 0.0 {
        return None;
    }
    let u = if wy - right != 0.0 {
        1.0 - (wy - right) / span_y
    } else {
        0.0
    };
    let v = if wx - bottom != 0.0 {
        1.0 - (wx - bottom) / span_x
    } else {
        0.0
    };
    ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)).then_some((u, v))
}

fn dungeon_snap(src: &SnapSources) -> DungeonSnap {
    let d = &src.dungeon;
    if !d.active {
        return DungeonSnap::default();
    }
    DungeonSnap {
        active: true,
        wing_name: d.wing_name.clone(),
        clears: d.clears,
        bosses: d
            .bosses
            .iter()
            .map(|b| DungeonBossSnap {
                down: b.down,
                name: b.name.clone(),
                x: b.x,
                y: b.y,
            })
            .collect(),
        player_x: d.player_x,
        player_y: d.player_y,
    }
}

/// 1.12 Find Herbs / Find Minerals — `PLAYER_TRACK_RESOURCES` bit `1 << (LockType − 1)`.
const SPELL_FIND_HERBS: u32 = 2383;
const SPELL_FIND_MINERALS: u32 = 2580;
const TRACK_BIT_HERBALISM: u32 = 1 << 1; // LockType 2
const TRACK_BIT_MINING: u32 = 1 << 2; // LockType 3

fn fill_track_buttons(
    snap: &mut Snapshot,
    known: &std::collections::BTreeSet<u32>,
    catalog: &benilla_formats::SpellCatalog,
    me: Option<&ObjectStore>,
) {
    let resources = me
        .map(|s| s.0.player_track_resources())
        .unwrap_or(0);
    snap.track_herbs = track_button(
        known,
        catalog,
        SPELL_FIND_HERBS,
        resources & TRACK_BIT_HERBALISM != 0,
        "INV_Misc_Flower_02",
    );
    snap.track_minerals = track_button(
        known,
        catalog,
        SPELL_FIND_MINERALS,
        resources & TRACK_BIT_MINING != 0,
        "Trade_Mining",
    );
}

fn track_button(
    known: &std::collections::BTreeSet<u32>,
    catalog: &benilla_formats::SpellCatalog,
    spell_id: u32,
    active: bool,
    fallback_icon: &str,
) -> TrackButtonSnap {
    if !known.contains(&spell_id) {
        return TrackButtonSnap::default();
    }
    let icon = catalog
        .get(spell_id)
        .and_then(|d| d.icon.clone())
        .or_else(|| Some(fallback_icon.to_string()));
    TrackButtonSnap {
        known: true,
        active,
        spell_id,
        icon,
    }
}

fn fill_npc_panels(snap: &mut Snapshot, src: &SnapSources, me: Option<&ObjectStore>) {
    if let (Some(loot), Some(items)) = (src.loot_state.as_ref(), src.items.as_ref()) {
        if loot.source().is_some() {
            snap.loot = loot
                .native_rows(items, src.icons.as_deref())
                .into_iter()
                .map(|row| ItemRow {
                    name: row.name,
                    icon: row.icon,
                    price: 0,
                    // Host enrich reads entry from spell_id (same stash as merchant rows).
                    spell_id: row.entry,
                    detail: String::new(),
                })
                .collect();
        }
    }

    if let (Some(merchant), Some(items)) = (src.merchant.as_ref(), src.items.as_ref()) {
        if merchant.vendor.is_some() {
            // GetMerchantItemInfo asks with a callback (`0x4faf1a`); native paint is every
            // frame, so Ask::New on first sight of an uncached entry (stock ammo is usually
            // already in WDB; vendor-only recipes like 16111 are not).
            let ask = match src.commands.as_deref() {
                Some(c) => Ask::New(c),
                None => Ask::Read,
            };
            snap.merchant = merchant
                .items
                .iter()
                .filter(|it| it.slot != 0)
                .take(48)
                .map(|it| {
                    let tpl = items.template(it.entry, 0, ask);
                    let name = tpl
                        .map(|t| t.name.clone())
                        .unwrap_or_else(|| format!("物品 #{}", it.entry));
                    let icon = src
                        .icons
                        .as_ref()
                        .and_then(|ic| ic.catalog.get(it.display_id))
                        .and_then(|d| d.icon.clone());
                    // Known recipe →「已学会」(grey); else gated goods →「不可用」(red).
                    let skill_cat = src.skill_lines.as_ref().map(|l| &l.catalog);
                    let known = src.actions.as_ref().map(|a| &a.spells);
                    let detail = match tpl {
                        Some(t)
                            if known.is_some_and(|k| {
                                crate::ui_items::feed::recipe_already_known(
                                    t,
                                    src.spells.as_deref(),
                                    skill_cat,
                                    k,
                                )
                            }) =>
                        {
                            "已学会".to_string()
                        }
                        Some(t) if !item_req_met(t, me) => "不可用".to_string(),
                        _ => String::new(),
                    };
                    ItemRow {
                        name,
                        icon,
                        price: it.price,
                        spell_id: it.entry,
                        detail,
                    }
                })
                .collect();
        }
    }

    if let Some(trainer) = src.trainer.as_ref() {
        if trainer.trainer.is_some() {
            use benilla_protocol::messages::trainer_spell_state;
            // GetTrainerServiceIcon: tradeskill trainers show the taught spell's product
            // item; class / mount / pet keep the wire spell's own icon.
            let ask = match src.commands.as_deref() {
                Some(c) => Ask::New(c),
                None => Ask::Read,
            };
            let trainer_type = trainer.trainer_type;
            snap.trainer = trainer
                .services
                .iter()
                .take(48)
                .map(|svc| {
                    let name = src
                        .spells
                        .as_ref()
                        .and_then(|s| s.catalog.get(svc.spell))
                        .map(|d| {
                            if let Some(rank) = &d.rank {
                                format!("{} ({})", d.name, rank)
                            } else {
                                d.name.clone()
                            }
                        })
                        .unwrap_or_else(|| format!("法术 #{}", svc.spell));
                    let icon = src.spells.as_ref().and_then(|spells| {
                        let Some(items) = src.items.as_ref() else {
                            return spells.catalog.get(svc.spell).and_then(|d| d.icon.clone());
                        };
                        let mut wait = None;
                        crate::ui_trainer::service_icon_waiting(
                            svc.spell,
                            trainer_type,
                            &spells.catalog,
                            src.icons.as_deref(),
                            items,
                            ask,
                            &mut wait,
                        )
                    });
                    // Wire colour as sent: red = skill/level/prereq short, grey = known.
                    let detail = match svc.state {
                        trainer_spell_state::RED => "不可用".to_string(),
                        trainer_spell_state::GRAY => "已学会".to_string(),
                        _ => String::new(),
                    };
                    ItemRow {
                        name,
                        icon,
                        price: svc.cost,
                        spell_id: svc.spell,
                        detail,
                    }
                })
                .collect();
        }
    }

    if let Some(gossip) = src.gossip.as_ref() {
        if gossip.npc.is_some() && !gossip.text_pending() {
            let menu = crate::ui_gossip::menu(gossip);
            snap.gossip_text = menu.greeting;
            snap.gossip = menu
                .options
                .into_iter()
                .map(|o| GossipOptionSnap {
                    label: o.label,
                    icon_type: o.icon_type,
                })
                .collect();
        }
    }
}

fn fill_modals(snap: &mut Snapshot, src: &SnapSources, me: Option<&ObjectStore>) {
    let death_net = src.death_net.as_deref();
    let latches = src.death_latches.as_deref();

    if let Some(store) = me {
        let dead = store.0.unit_is_dead();
        let ghost = store.0.player_is_ghost();
        if dead && !ghost {
            // ReleaseTimer::At is Bevy elapsed time; skip a wrong wall-clock estimate here.
            // The release button is always enabled (no client-side cooldown gate), so the body
            // stays the same regardless of the arm bit; any timer would have to live on the button.
            let body = "释放灵魂将在你最近的墓地复活。你的护甲和任何未与你的灵魂绑定的物品将会受到损伤，并且你将以虚弱的灵魂复活。".to_string();
            let alt = store
                .0
                .player_self_res_spell()
                .filter(|&id| id != 0)
                .and_then(|id| {
                    src.spells
                        .as_ref()
                        .and_then(|s| s.catalog.get(id))
                        .map(|d| d.name.clone())
                });
            snap.modal = Some(ConfirmDialogSnap {
                kind: ConfirmKind::DeathRelease,
                title: "你死了".into(),
                body,
                ok: "释放灵魂".into(),
                cancel: None,
                alt,
                icon: None,
                ok_enabled: true,
            });
            return;
        }
    }

    if let Some(offer) = death_net.and_then(|n| n.resurrect.as_ref()) {
        let mut body = format!("{}想要使你复活。", offer.name);
        if offer.sickness {
            body.push_str("\n接受复活会受到虚弱之魂的诅咒。");
        }
        // Stock RESURRECT StartDelay uses GetCorpseRecoveryDelay when the offer has a timer.
        let delay_secs = if offer.has_timer {
            death_net
                .and_then(|n| n.reclaim_at)
                .map_or(0.0, |at| (at - src.time.elapsed_secs_f64()).max(0.0))
                .floor() as u32
        } else {
            0
        };
        if delay_secs > 0 {
            body.push_str(&format!("\n还需等待 {delay_secs} 秒。"));
        }
        snap.modal = Some(ConfirmDialogSnap {
            kind: ConfirmKind::DeathResurrect,
            title: "复活".into(),
            body,
            ok: "接受".into(),
            cancel: Some("拒绝".into()),
            alt: None,
            icon: None,
            ok_enabled: delay_secs == 0,
        });
        return;
    }

    if let (Some(store), Some(lat)) = (me, latches) {
        if store.0.player_is_ghost() && lat.corpse_in_range() && !lat.recover_dismissed() {
            // Stock RECOVER_CORPSE StartDelay: Accept stays disabled until reclaim_at.
            let delay_secs = death_net
                .and_then(|n| n.reclaim_at)
                .map_or(0.0, |at| (at - src.time.elapsed_secs_f64()).max(0.0))
                .floor() as u32;
            let (body, ok_enabled) = if delay_secs > 0 {
                (format!("还需等待 {delay_secs} 秒才能复活。"), false)
            } else {
                ("现在你可以在附近复活你的尸体。".into(), true)
            };
            snap.modal = Some(ConfirmDialogSnap {
                kind: ConfirmKind::DeathRecover,
                title: "尸体".into(),
                body,
                ok: "复活".into(),
                cancel: Some("取消".into()),
                alt: None,
                icon: None,
                ok_enabled,
            });
            return;
        }
    }

    if let Some(store) = me {
        if store.0.player_is_ghost()
            && death_net.is_some_and(|n| n.spirit_healer.is_some())
        {
            snap.modal = Some(ConfirmDialogSnap {
                kind: ConfirmKind::DeathXpLoss,
                title: "死亡".into(),
                // Solo: no XP / durability loss; spirit healer only applies resurrection sickness.
                body: "灵魂医者可以立刻复活你。你会受到复活虚弱（属性和伤害降低）；不损失经验与装备耐久。".into(),
                ok: "接受".into(),
                cancel: Some("取消".into()),
                alt: None,
                icon: None,
                ok_enabled: true,
            });
            return;
        }
    }

    if let (Some(loot), Some(items), Some(row)) = (
        src.loot_state.as_ref(),
        src.items.as_ref(),
        src.loot_state.as_ref().and_then(|l| l.pending_bind_confirm()),
    ) {
        let idx = row.saturating_sub(1) as usize;
        let fallback_name = format!("物品 #{row}");
        let (name, icon) = loot
            .native_rows(items, src.icons.as_deref())
            .get(idx)
            .map(|r| (r.name.clone(), r.icon.clone()))
            .unwrap_or((fallback_name, None));
        snap.modal = Some(ConfirmDialogSnap {
            kind: ConfirmKind::LootBind { row },
            title: "绑定".into(),
            body: format!(
                "拾取的{name}将与你永久绑定，而且不能再交易，你确定你想要拾取这件物品吗？"
            ),
            ok: "确定".into(),
            cancel: Some("取消".into()),
            alt: None,
            icon,
            ok_enabled: true,
        });
        return;
    }

    if let Some(equips) = src.pending_equips.as_deref() {
        if let Some((index, rec)) = equips.first_pending() {
            let (kind, title, body) = match rec {
                PendingEquip::AutoEquip { .. } => (
                    ConfirmKind::AutoEquipBind { index },
                    "自动装备",
                    "这件物品与你绑定，装备后将无法交易。确定装备吗？",
                ),
                PendingEquip::Swap { .. } => (
                    ConfirmKind::EquipBind { index },
                    "装备",
                    "这件物品与你绑定，装备后将无法交易。确定装备吗？",
                ),
            };
            snap.modal = Some(ConfirmDialogSnap {
                kind,
                title: title.into(),
                body: body.into(),
                ok: "确定".into(),
                cancel: Some("取消".into()),
                alt: None,
                icon: None,
                ok_enabled: true,
            });
            return;
        }
    }

    if src
        .pending_use
        .as_ref()
        .is_some_and(|u| u.0.is_some())
    {
        snap.modal = Some(ConfirmDialogSnap {
            kind: ConfirmKind::UseBind,
            title: "使用".into(),
            body: "你要使用这件物品吗？它将与你的灵魂绑定，并且不能再交易。".into(),
            ok: "确定".into(),
            cancel: Some("取消".into()),
            alt: None,
            icon: None,
            ok_enabled: true,
        });
        return;
    }

    // Enchant scroll / Disenchant-style item bind: only while item targeting is still armed.
    let item_targeting = src
        .spell_targeting
        .as_ref()
        .is_some_and(|t| t.wants(crate::spell::targeting::TargetingWants::Item));
    if item_targeting {
        if let Some(kind) = src.pending_enchant.as_ref().and_then(|p| p.0.clone()) {
            let (kind, title, body) = match kind {
                crate::spell::targeting::EnchantConfirmKind::Bind => (
                    ConfirmKind::EnchantBind,
                    "附魔",
                    "附魔这件物品会使其与你绑定。".to_string(),
                ),
                crate::spell::targeting::EnchantConfirmKind::Replace { existing, new } => (
                    ConfirmKind::EnchantReplace,
                    "替换附魔",
                    format!("你想用「{new}」替换「{existing}」吗？"),
                ),
            };
            snap.modal = Some(ConfirmDialogSnap {
                kind,
                title: title.into(),
                body,
                ok: "确定".into(),
                cancel: Some("取消".into()),
                alt: None,
                icon: None,
                ok_enabled: true,
            });
            return;
        }
    }

    if let Some(inviter) = src
        .group_state
        .as_ref()
        .and_then(|g| g.pending_invite.as_deref())
    {
        snap.modal = Some(ConfirmDialogSnap {
            kind: ConfirmKind::PartyInvite,
            title: "组队邀请".into(),
            body: format!("{inviter}邀请你加入他的队伍。"),
            ok: "接受".into(),
            cancel: Some("拒绝".into()),
            alt: None,
            icon: None,
            ok_enabled: true,
        });
        return;
    }

    // Innkeeper bind: latch is set by SMSG_BINDER_CONFIRM; hide while out of range
    // (stock CheckBinderDist). Area name fills the %s of CONFIRM_BINDER.
    if let Some(npc) = src.binder.as_ref().and_then(|b| b.pending()) {
        if src.dialog_reach.polled(npc) {
            let leaf = src.area_underfoot.area();
            let place = crate::ui_binder::area_name_of(
                leaf,
                src.areas.as_deref(),
                &|_| Some("旅店".into()),
            );
            let place = if place.is_empty() {
                "这里".to_string()
            } else {
                place
            };
            snap.modal = Some(ConfirmDialogSnap {
                kind: ConfirmKind::Binder,
                title: "设置炉石".into(),
                body: format!("你想将「{place}」设为你的家吗？"),
                ok: "确定".into(),
                cancel: Some("取消".into()),
                alt: None,
                icon: Some("Interface\\GossipFrame\\binderGossipIcon".into()),
                ok_enabled: true,
            });
            return;
        }
    }

    // Class trainer respec: MSG_TALENT_WIPE_CONFIRM's latch; hide while out of range
    // (stock CheckTalentMasterDist). FrameXML's CONFIRM_TALENT_WIPE popup is not loaded here.
    if let Some(npc) = src.talent_wipe.as_ref().and_then(|w| w.pending()) {
        if src.dialog_reach.polled(npc) {
            let cost = src.talent_wipe.as_ref().map_or(0, |w| w.cost());
            snap.modal = Some(ConfirmDialogSnap {
                kind: ConfirmKind::TalentWipe,
                title: "遗忘天赋".into(),
                body: format!(
                    "确定要遗忘所有天赋吗？\n费用：{}",
                    crate::ui_loot::native_copper_label(cost)
                ),
                ok: "确定".into(),
                cancel: Some("取消".into()),
                alt: None,
                icon: Some("Interface\\GossipFrame\\trainerGossipIcon".into()),
                ok_enabled: true,
            });
        }
    }
}

fn fill_inspect(snap: &mut Snapshot, src: &SnapSources) {
    if !snap.target.exists || snap.target.guid == 0 {
        return;
    }
    let looks_player = snap.target.class_id != 0
        || snap.target.race_id != 0
        || snap.target.level > 0;
    if !looks_player {
        return;
    }
    let Some(store) = src.objects.store(snap.target.guid) else {
        return;
    };
    let has_gear = (0..19u8).any(|i| {
        store
            .0
            .player_visible_item_entry(i)
            .is_some_and(|e| e != 0)
    });
    if !has_gear && snap.target.class_id == 0 {
        return;
    }
    let class_name = src
        .classes
        .as_ref()
        .and_then(|t| t.0.name(u32::from(snap.target.class_id)))
        .unwrap_or("")
        .to_string();
    let mut equipment = Vec::with_capacity(19);
    for i in 0..19u8 {
        let entry = store.0.player_visible_item_entry(i).unwrap_or(0);
        if entry == 0 {
            equipment.push(EquipSlotSnap {
                label: EQUIP_LABELS[i as usize],
                empty: true,
                ..Default::default()
            });
            continue;
        }
        let name = src
            .items
            .as_ref()
            .and_then(|items| items.template(entry, 0, Ask::Read))
            .map(|t| t.name.clone())
            .unwrap_or_else(|| format!("物品 #{entry}"));
        let tpl = src
            .items
            .as_ref()
            .and_then(|items| items.template(entry, 0, Ask::Read));
        let quality = tpl.map(|t| t.quality.min(255) as u8).unwrap_or(0);
        let icon = tpl.and_then(|t| {
            src.icons
                .as_ref()
                .and_then(|ic| ic.catalog.get(t.display_info_id))
                .and_then(|d| d.icon.clone())
        });
        equipment.push(EquipSlotSnap {
            label: EQUIP_LABELS[i as usize],
            icon,
            name,
            quality,
            empty: false,
            entry,
            // Inspect uses visible-item fields, not a streamed item object.
            guid: 0,
        });
    }
    snap.inspect = Some(InspectSnap {
        name: snap.target.name.clone(),
        level: snap.target.level,
        class_id: snap.target.class_id,
        class_name,
        guid: snap.target.guid,
        equipment,
    });
}

fn options_snap(src: &SnapSources) -> OptionsSnap {
    let mut o = OptionsSnap::default();
    if let Some(cvars) = src.cvars.as_ref() {
        o.master_volume = cvars
            .get("MasterVolume")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.0);
        o.music_volume = cvars
            .get("MusicVolume")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.0);
        o.sound_volume = cvars
            .get("SoundVolume")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.0);
        // Default on when the cvar is unset (fresh install / pre-option configs).
        o.spell_tips = cvars
            .get("ShowSpellTips")
            .map(|s| s != "0")
            .unwrap_or(true);
        o.target_overhead_hp = cvars
            .get("ShowTargetOverheadHp")
            .map(|s| s != "0")
            .unwrap_or(true);
        o.loot_fx = cvars
            .get("ShowLootFx")
            .map(|s| s != "0")
            .unwrap_or(true);
    } else {
        o.spell_tips = true;
        o.target_overhead_hp = true;
        o.loot_fx = true;
    }
    o
}

const EQUIP_LABELS: [&str; 19] = [
    "头", "颈", "肩", "衬衣", "胸", "腰", "腿", "脚", "腕", "手", "戒1", "戒2", "饰1", "饰2",
    "背", "主手", "副手", "远程", "战袍",
];

fn fill_bank(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore) {
    use crate::ui_items::{BANK_BAGS, BANK_BAG_SLOT_FIRST};
    use soloroth_ui::snapshot::BagFaceSnap;

    let mut slots = Vec::with_capacity(24 + usize::from(BANK_BAGS) * 36);
    for i in 0..24u8 {
        // Wire: bank vault uses bag 255, slots 39..62 (see wire_pos BANK_CONTAINER).
        let wire_slot = 39 + i;
        slots.push(item_slot(
            src,
            store.0.player_bank_slot(i).unwrap_or(0),
            BAG_PLAYER_INVENTORY,
            wire_slot,
        ));
    }
    let bought = store.0.player_bank_bag_slots_purchased().unwrap_or(0);
    let next_cost = src
        .bank_prices
        .as_ref()
        .and_then(|p| p.0.next_slot_price(bought))
        .unwrap_or(0);
    let mut faces = Vec::with_capacity(usize::from(BANK_BAGS));
    // Purchased bank bags (player slots 63..68): same merge as equipped bags on the B panel.
    for bag_i in 0..BANK_BAGS {
        let purchased = bag_i < bought;
        let bag_guid = if purchased {
            store.0.player_bank_bag_slot(bag_i).unwrap_or(0)
        } else {
            0
        };
        let wire_bag = BANK_BAG_SLOT_FIRST + bag_i;
        let face_slot = item_slot(src, bag_guid, BAG_PLAYER_INVENTORY, wire_bag);
        let n = bag_capacity(src, bag_guid);
        faces.push(BagFaceSnap {
            icon: face_slot.icon.clone(),
            name: face_slot.name.clone(),
            guid: face_slot.guid,
            entry: face_slot.entry,
            quality: face_slot.quality,
            empty: face_slot.empty,
            wire_slot: wire_bag,
            purchased,
            buy_cost: if bag_i == bought { next_cost } else { 0 },
            num_slots: n,
        });
        if bag_guid == 0 || n == 0 {
            continue;
        }
        let bag_store = src.objects.store(bag_guid);
        for i in 0..n as u8 {
            let guid = bag_store
                .and_then(|s| s.0.container_slot(i))
                .unwrap_or(0);
            slots.push(item_slot(src, guid, wire_bag, i));
        }
    }
    snap.bank = slots;
    snap.bank_bag_faces = faces;
}

fn fill_craft(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore) {
    let Some(spells) = src.spells.as_ref() else {
        return;
    };
    let Some(actions) = src.actions.as_ref() else {
        return;
    };
    let skill_lines = src.skill_lines.as_ref();
    let (race, class) = store.race_class();

    // Prefer TradeSkill (smithing / cooking / …); else Craft (enchanting).
    if let Some(line) = src.tradeskill.as_ref().and_then(|t| t.line) {
        let title = skill_lines
            .and_then(|l| l.catalog.line(line))
            .map(|l| l.name.clone())
            .unwrap_or_else(|| format!("专业 #{line}"));
        snap.craft_title = title;
        let (header_rank, header_max) = crate::ui_tradeskill::skill_rank(store, line);
        snap.craft_rank = header_rank;
        snap.craft_max = header_max;
        // TradeSkill bands on the raw slot value (`0x4fcc31`).
        let rank = player_skill_raw(store, line);
        // GetTradeSkillIcon: product `EffectItemType[0]`, never the spell icon.
        let ask = match src.commands.as_deref() {
            Some(c) => Ask::New(c),
            None => Ask::Read,
        };
        let recipes: Vec<CraftRow> = actions
            .profession_order
            .iter()
            .copied()
            .filter(|&sid| {
                spells
                    .catalog
                    .get(sid)
                    .is_some_and(|d| d.attributes & benilla_formats::SPELL_ATTR_IS_TRADESKILL != 0)
                    && skill_lines
                        .and_then(|l| l.catalog.spell_to_line(sid, race, class))
                        == Some(line)
            })
            .filter_map(|sid| {
                let d = spells.catalog.get(sid)?;
                let num_available = craft_row_num_available(d, store, &src.objects);
                let difficulty =
                    craft_row_difficulty(skill_lines.map(|v| &**v), sid, race, class, rank);
                Some(CraftRow {
                    name: d.name.clone(),
                    icon: tradeskill_product_icon(d, src.items.as_deref(), src.icons.as_deref(), ask),
                    spell_id: sid,
                    product_entry: craft_product_entry(d),
                    available: craft_row_available(d, store, &src.objects),
                    num_available,
                    reagents: format_reagents(d, src.items.as_deref(), store, &src.objects, ask),
                    difficulty,
                })
            })
            .collect();
        snap.craft = craft_rows_grouped_by_skill_up(recipes);
        return;
    }

    let Some(craft) = src.craft.as_ref() else {
        return;
    };
    let Some(line) = craft.line else {
        return;
    };
    let craft_type = craft.craft_type;
    let title = skill_lines
        .and_then(|l| l.catalog.line(line))
        .map(|l| l.name.clone())
        .unwrap_or_else(|| format!("专业 #{line}"));
    snap.craft_title = title;
    let (header_rank, header_max) = crate::ui_tradeskill::skill_rank(store, line);
    snap.craft_rank = header_rank;
    snap.craft_max = header_max;
    // Craft window bands on rank + permanent bonus (`0x5ea520`).
    let rank = player_skill_total(store, line);
    // Craft UI paints the spell icon; still ask product templates so hover tips are ready.
    let ask = match src.commands.as_deref() {
        Some(c) => Ask::New(c),
        None => Ask::Read,
    };
    let recipes: Vec<CraftRow> = actions
        .craft_order
        .iter()
        .copied()
        .filter(|&sid| {
            spells.catalog.get(sid).is_some_and(|d| {
                d.cast_ui == craft_type && d.attributes & benilla_formats::SPELL_ATTR_IS_TRADESKILL == 0
            })
        })
        .filter_map(|sid| {
            let d = spells.catalog.get(sid)?;
            let product_entry = craft_product_entry(d);
            if product_entry != 0 {
                let _ = src.items.as_ref().and_then(|it| it.template(product_entry, 0, ask));
            }
            let num_available = craft_row_num_available(d, store, &src.objects);
            let difficulty =
                craft_row_difficulty(skill_lines.map(|v| &**v), sid, race, class, rank);
            Some(CraftRow {
                name: d.name.clone(),
                icon: d.icon.clone(),
                spell_id: sid,
                product_entry,
                available: craft_row_available(d, store, &src.objects),
                num_available,
                reagents: format_reagents(d, src.items.as_deref(), store, &src.objects, ask),
                difficulty,
            })
        })
        .collect();
    snap.craft = craft_rows_grouped_by_skill_up(recipes);
}

/// Sort recipes by skill-up band (Optimal → Trivial), then name ascending.
/// Band is shown by recipe-name colour only — no colour-name headers.
fn craft_rows_grouped_by_skill_up(mut recipes: Vec<CraftRow>) -> Vec<CraftRow> {
    recipes.sort_by(|a, b| {
        a.difficulty
            .cmp(&b.difficulty)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.spell_id.cmp(&b.spell_id))
    });
    recipes.truncate(64);
    recipes
}

/// Stock `TradeSkillTypeColor` band from the recipe's `SkillLineAbility` trivial ranks.
fn craft_row_difficulty(
    skill_lines: Option<&SkillLines>,
    spell_id: u32,
    race: u8,
    class: u8,
    rank: u32,
) -> CraftDifficulty {
    let Some(sla) = skill_lines.and_then(|l| l.catalog.ability(spell_id, race, class)) else {
        return CraftDifficulty::Trivial;
    };
    match crate::ui_tradeskill::difficulty(rank, sla.trivial_low, sla.trivial_high) {
        benilla_ui::script::TradeSkillDifficulty::Optimal => CraftDifficulty::Optimal,
        benilla_ui::script::TradeSkillDifficulty::Medium => CraftDifficulty::Medium,
        benilla_ui::script::TradeSkillDifficulty::Easy => CraftDifficulty::Easy,
        benilla_ui::script::TradeSkillDifficulty::Trivial => CraftDifficulty::Trivial,
    }
}

/// Raw `PLAYER_SKILL_INFO` value (TradeSkill recipe colours band on this).
fn player_skill_raw(store: &ObjectStore, skill_id: u32) -> u32 {
    for i in 0..PLAYER_SKILL_SLOTS {
        let Some(s) = store.0.player_skill(i) else {
            continue;
        };
        if u32::from(s.skill_id) == skill_id {
            return u32::from(s.value);
        }
    }
    0
}

/// First `CREATE_ITEM` product, else TradeSkill's `EffectItemType[0]` (may be 0).
fn craft_product_entry(d: &SpellDisplay) -> u32 {
    for i in 0..3 {
        if d.effects[i] == SPELL_EFFECT_CREATE_ITEM && d.effect_item_type[i] != 0 {
            return d.effect_item_type[i];
        }
    }
    d.effect_item_type[0]
}

/// Max crafts from bag reagents (`have / need` min); 0 with no reagents — same as stock.
fn craft_row_num_available(
    d: &SpellDisplay,
    store: &ObjectStore,
    objects: &crate::net::Objects<'_, '_>,
) -> u32 {
    use crate::ui_items::{count_of, InventoryScope};

    let mut num = u32::MAX;
    let mut any = false;
    for &(entry, need) in d.reagents.iter().filter(|&&(e, n)| e != 0 && n != 0) {
        any = true;
        let have = count_of(&store.0, objects, entry, InventoryScope::DEFAULT);
        num = num.min(have / need);
    }
    if !any {
        0
    } else {
        num
    }
}

/// First consumed reagent's bag stack for the action-bar corner count (product UI).
///
/// `(count, show)` — `show` when the spell lists a reagent; `count` is that item's mask-0 bag
/// total (Light Feather for Slow Fall). Totems are tools, not shown.
fn spell_reagent_bag_count(
    spell: Option<&SpellDisplay>,
    me: Option<&ObjectStore>,
    objects: &crate::net::Objects<'_, '_>,
) -> (u32, bool) {
    use crate::ui_items::{count_of, InventoryScope};

    let Some(d) = spell else {
        return (0, false);
    };
    let Some((entry, _)) = d.reagents.iter().copied().find(|&(e, n)| e != 0 && n != 0) else {
        return (0, false);
    };
    let count = me
        .map(|s| count_of(&s.0, objects, entry, InventoryScope::DEFAULT))
        .unwrap_or(0);
    (count, true)
}

/// Enough bag reagents and required tools (totems) to craft once — matches tradeskill counts.
fn craft_row_available(
    d: &SpellDisplay,
    store: &ObjectStore,
    objects: &crate::net::Objects<'_, '_>,
) -> bool {
    use crate::ui_items::{count_of, InventoryScope};

    for &(entry, need) in d.reagents.iter().filter(|&&(e, n)| e != 0 && n != 0) {
        if count_of(&store.0, objects, entry, InventoryScope::DEFAULT) < need {
            return false;
        }
    }
    for &tool in d.totems.iter().filter(|&&t| t != 0) {
        if count_of(&store.0, objects, tool, InventoryScope::DEFAULT) == 0 {
            return false;
        }
    }
    true
}

fn fill_equipment(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore) {
    let mut out = Vec::with_capacity(19);
    for i in 0..19u8 {
        let guid = store.0.player_inv_slot(i).unwrap_or(0);
        let slot = item_slot(src, guid, BAG_PLAYER_INVENTORY, i);
        out.push(EquipSlotSnap {
            label: EQUIP_LABELS[i as usize],
            icon: slot.icon,
            name: slot.name,
            quality: slot.quality,
            empty: slot.empty,
            entry: slot.entry,
            guid: slot.guid,
        });
    }
    snap.equipment = out;
}

fn fill_char_stats(snap: &mut Snapshot, store: &ObjectStore) {
    use soloroth_ui::snapshot::StatParts;

    let s = crate::ui_char::unit_combat_stats(store);
    let f = &store.0;
    let primary = |i: usize| StatParts::from_raw(s.stats[i], s.stat_pos[i], s.stat_neg[i]);
    let ap = |base: i32, pos: i32, neg: i32| (base + pos + neg).max(0);
    snap.char_stats = CharStatsSnap {
        strength: primary(0),
        agility: primary(1),
        stamina: primary(2),
        intellect: primary(3),
        spirit: primary(4),
        armor: StatParts::from_raw(
            s.resistances[0],
            s.resistance_pos[0],
            s.resistance_neg[0],
        ),
        // Avoidance / crit sit on the player block; `StatsObject::unit` leaves them at 0.
        melee_crit: f.player_crit_percentage().unwrap_or(0.0),
        ranged_crit: f.player_ranged_crit_percentage().unwrap_or(0.0),
        dodge: f.player_dodge_percentage().unwrap_or(0.0),
        parry: f.player_parry_percentage().unwrap_or(0.0),
        block: f.player_block_percentage().unwrap_or(0.0),
        melee_ap: ap(s.attack_power, s.attack_power_pos, s.attack_power_neg),
        ranged_ap: ap(
            s.ranged_attack_power,
            s.ranged_attack_power_pos,
            s.ranged_attack_power_neg,
        ),
    };
}

fn fill_bags(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore) {
    use soloroth_ui::snapshot::BagFaceSnap;

    let mut used = 0u32;
    let mut max = 0u32;
    let mut flat = Vec::new();

    // Backpack (16) + equipped bags → one concatenated grid for the native B panel.
    for i in 0..16u8 {
        let (wire_bag, wire_slot) = wire_pos(0, u32::from(i) + 1).unwrap_or((BAG_PLAYER_INVENTORY, 23));
        let slot = item_slot(src, store.0.player_pack_slot(i).unwrap_or(0), wire_bag, wire_slot);
        if !slot.empty {
            used += 1;
        }
        max += 1;
        flat.push(slot);
    }

    let mut faces = Vec::with_capacity(4);
    // Equipped bags inv 19–22 → Lua bags 1–4.
    for bag_i in 0..4u8 {
        let wire_face = SLOT_BAG_FIRST + bag_i;
        let bag_guid = store.0.player_inv_slot(wire_face).unwrap_or(0);
        let face_slot = item_slot(src, bag_guid, BAG_PLAYER_INVENTORY, wire_face);
        let n = bag_capacity(src, bag_guid);
        faces.push(BagFaceSnap {
            icon: face_slot.icon.clone(),
            name: face_slot.name.clone(),
            guid: face_slot.guid,
            entry: face_slot.entry,
            quality: face_slot.quality,
            empty: face_slot.empty,
            wire_slot: wire_face,
            purchased: true,
            buy_cost: 0,
            num_slots: n,
        });
        if bag_guid == 0 || n == 0 {
            continue;
        }
        let bag_store = src.objects.store(bag_guid);
        for i in 0..n as u8 {
            let guid = bag_store
                .and_then(|s| s.0.container_slot(i))
                .unwrap_or(0);
            let wire_bag = SLOT_BAG_FIRST + bag_i;
            let slot = item_slot(src, guid, wire_bag, i);
            if !slot.empty {
                used += 1;
            }
            max += 1;
            flat.push(slot);
        }
    }

    // Single page mirrors the flat list so drag/wire helpers stay page-aware.
    snap.bag_pages = vec![BagPage {
        title: "背包".into(),
        icon: Some("Interface\\Icons\\INV_Misc_Bag_08".into()),
        slots: flat.clone(),
    }];
    snap.bag = flat;
    snap.bag_faces = faces;
    snap.bag_used = used;
    snap.bag_max = max;
    snap.bag_free = max.saturating_sub(used);
}

/// Live `CONTAINER_FIELD_NUM_SLOTS`, falling back to the item template when the object
/// field is missing (avoids under-counting capacity while bag objects stream in).
fn bag_capacity(src: &SnapSources, bag_guid: u64) -> u32 {
    if bag_guid == 0 {
        return 0;
    }
    let bag_store = src.objects.store(bag_guid);
    let from_obj = bag_store
        .and_then(|s| s.0.container_num_slots())
        .unwrap_or(0);
    if from_obj > 0 {
        return from_obj.min(36);
    }
    let entry = bag_store.and_then(|s| s.0.object_entry()).unwrap_or(0);
    if entry == 0 {
        return 0;
    }
    src.items
        .as_ref()
        .and_then(|items| items.template(entry, bag_guid, Ask::Read))
        .map(|t| t.container_slots.min(36))
        .unwrap_or(0)
}

fn item_slot(src: &SnapSources, guid: u64, wire_bag: u8, wire_slot: u8) -> BagSlot {
    if guid == 0 {
        return BagSlot {
            empty: true,
            wire_bag,
            wire_slot,
            ..Default::default()
        };
    }
    let item = src.objects.store(guid);
    let count = item
        .map(|s| s.0.item_stack_count().unwrap_or(1))
        .unwrap_or(1);
    let entry = item.and_then(|s| s.0.object_entry()).unwrap_or(0);
    let me = src.self_guid.0.and_then(|g| src.objects.store(g));
    let (name, icon, class, quality, unusable) = item
        .and_then(|s| {
            let entry = s.0.object_entry()?;
            let t = src.items.as_ref()?.template(entry, guid, Ask::Read)?;
            let icon = item_icon(src.icons.as_deref(), t.display_info_id)
                .or_else(|| Some(MISSING_ITEM_ICON.to_string()));
            // Join "of the Bear" / locale suffix when the instance rolled a random property.
            let roll = s.0.item_random_properties_id() as i32;
            let name = crate::items::item_display_name(
                &t.name,
                roll,
                src.random_props.as_deref(),
            );
            let unusable = !item_req_met(t, me);
            Some((name, icon, t.class as u8, t.quality as u8, unusable))
        })
        .unwrap_or_else(|| (String::new(), Some(MISSING_ITEM_ICON.to_string()), 0, 0, false));
    BagSlot {
        icon,
        count,
        name,
        guid,
        entry,
        wire_bag,
        wire_slot,
        empty: false,
        class,
        quality,
        unusable,
    }
}

/// Stock bag / tip gate legs that paint red: level, class, race, profession skill.
fn item_req_met(t: &benilla_protocol::messages::ItemInfo, me: Option<&ObjectStore>) -> bool {
    let Some(store) = me else {
        return true;
    };
    let level = store.0.unit_level().unwrap_or(0);
    // Fail-open with no player level streamed yet (same as stock `0x5ea930`).
    if level == 0 {
        return true;
    }
    if t.required_level > level {
        return false;
    }
    let class_id = store.0.unit_class().unwrap_or(0);
    if class_id == 0 || t.allowable_class as u32 & (1 << (class_id - 1)) == 0 {
        return false;
    }
    let race_id = store.0.unit_race().unwrap_or(0);
    if race_id == 0 || t.allowable_race as u32 & (1 << (race_id - 1)) == 0 {
        return false;
    }
    if t.required_skill != 0 {
        let have = player_skill_total(store, t.required_skill);
        if have == 0 || have < t.required_skill_rank {
            return false;
        }
    }
    true
}

/// Value + permanent bonus for a skill line (0 when the player has no slot).
fn player_skill_total(store: &ObjectStore, skill_id: u32) -> u32 {
    for i in 0..PLAYER_SKILL_SLOTS {
        let Some(s) = store.0.player_skill(i) else {
            continue;
        };
        if u32::from(s.skill_id) != skill_id {
            continue;
        }
        return match s.value {
            0 => 0,
            v => u32::from(v) + u32::from(s.perm_bonus as u16),
        };
    }
    0
}

fn fill_talents(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore, talent_tab: usize) {
    let (Some(talents), Some(spells), Some(actions)) =
        (src.talents.as_ref(), src.spells.as_ref(), src.actions.as_ref())
    else {
        return;
    };
    let race = store.0.unit_race().unwrap_or(1);
    let class = store.0.unit_class().unwrap_or(1);
    let points = (
        store.0.player_talent_points().unwrap_or(0),
        store.0.player_free_professions().unwrap_or(0),
    );
    snap.talent_points = points.0;
    let known = Known {
        spells: &actions.spells,
        lines: None,
    };
    let state = ui_talent::build_pages(&talents.catalog, known, &spells.catalog, race, class, points);
    snap.talent_tabs = state
        .tabs
        .iter()
        .map(|t| TalentTabSnap {
            name: t.name.clone(),
            icon: t.texture.clone(),
            spent: t.points_spent,
        })
        .collect();
    let tab = talent_tab.min(state.talents.len().saturating_sub(1));
    if let Some(nodes) = state.talents.get(tab) {
        snap.talent_nodes = nodes
            .iter()
            .map(|n| {
                let detail = n
                    .reqs
                    .iter()
                    .map(|r| match r {
                        benilla_ui::script::TalentReq::Prereq { rank, name } => {
                            format!("需要 {name} {rank} 点")
                        }
                        benilla_ui::script::TalentReq::Tier { points, tab } => {
                            format!("需要{tab} {points} 点")
                        }
                        benilla_ui::script::TalentReq::Spell { name } => {
                            format!("需要技能 {name}")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" · ");
                TalentNodeSnap {
                    talent_id: n.talent_id,
                    name: n.name.clone(),
                    icon: n.texture.clone(),
                    tier: n.tier,
                    column: n.column,
                    rank: n.rank,
                    max_rank: n.max_rank,
                    learnable: n.learnable,
                    detail,
                    display_spell: n.display_spell,
                    next_spell: n.next_spell,
                    prereqs: n.prereqs.iter().map(|p| (p.tier, p.column)).collect(),
                }
            })
            .collect();
    }
}

fn action_face(src: &SnapSources, slot: u8, me: Option<&ObjectStore>) -> ActionSlot {
    let Some(btn) = src.slots.as_ref().and_then(|s| s.buttons.get(&slot)) else {
        return ActionSlot::default();
    };
    let lua_action = u32::from(slot) + 1;
    let (usable, oom) = src
        .action_memory
        .as_ref()
        .map(|m| m.usable_pair(lua_action))
        .unwrap_or((true, false));
    let now = Instant::now();
    match btn.kind {
        ACTION_KIND_SPELL if btn.action != 0 => {
            let spell_def = src.spells.as_ref().and_then(|s| s.catalog.get(btn.action));
            let icon = match (src.spells.as_ref(), src.items.as_ref()) {
                (Some(spells), Some(items)) => spell_def.and_then(|d| {
                    spell_action_icon(
                        btn.action,
                        d,
                        spells,
                        me,
                        &src.objects,
                        items,
                        src.icons.as_deref(),
                    )
                }),
                (Some(spells), None) => spells
                    .catalog
                    .get(btn.action)
                    .and_then(|d| d.icon.clone()),
                _ => None,
            };
            let cd = cooldown_frac(src, btn.action, 0, spell_def, now);
            let in_range = spell_def.and_then(|d| spell_in_range(src, d));
            // Product: reagent spells (Slow Fall / Light Feather, …) show bag count — stock
            // ActionButton hides SPELL counts (`IsConsumableAction` is item-only).
            let (count, show_count) = spell_reagent_bag_count(spell_def, me, &src.objects);
            ActionSlot {
                icon,
                name: spell_def.map(|d| d.name.clone()).unwrap_or_default(),
                usable,
                oom,
                in_range,
                cooldown: cd,
                pressed: false,
                count,
                show_count,
                spell_id: btn.action,
                item_entry: 0,
            }
        }
        ACTION_KIND_ITEM if btn.action != 0 => {
            let template = src
                .items
                .as_ref()
                .and_then(|items| items.template(btn.action, 0, Ask::Read));
            let icon = template
                .and_then(|t| item_icon(src.icons.as_deref(), t.display_info_id))
                .or_else(|| Some(MISSING_ITEM_ICON.to_string()));
            let name = template.map(|t| t.name.clone()).unwrap_or_default();
            let cd = cooldown_frac(src, 0, btn.action, None, now);
            // 1.12 GetActionCount + IsConsumableAction: depleting use / ammo / thrown only.
            let count = me
                .map(|s| {
                    crate::ui_items::action_count(&s.0, &src.objects, btn.action, template)
                })
                .unwrap_or(0);
            let show_count = template.is_some_and(|t| t.is_consumable());
            ActionSlot {
                icon,
                name,
                usable,
                oom,
                in_range: None,
                cooldown: cd,
                pressed: false,
                count,
                show_count,
                spell_id: 0,
                item_entry: btn.action,
            }
        }
        ACTION_KIND_MACRO if btn.action != 0 => ActionSlot {
            icon: Some("Interface\\Icons\\INV_Misc_QuestionMark".into()),
            name: "宏".into(),
            usable,
            oom,
            in_range: None,
            cooldown: 0.0,
            pressed: false,
            count: 0,
            show_count: false,
            spell_id: 0,
            item_entry: 0,
        },
        _ => ActionSlot::default(),
    }
}

fn local_clock() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    // SAFETY: `localtime_r` fully writes the out-param (same pattern as ui_chat::logging).
    let mut tm = unsafe { std::mem::zeroed::<libc::tm>() };
    if unsafe { libc::localtime_r(&time, &mut tm) }.is_null() {
        return "??:??".into();
    }
    format!("{:02}:{:02}", tm.tm_hour, tm.tm_min)
}

fn unit_snap(
    guid: u64,
    store: &ObjectStore,
    names: Option<&NameCache>,
    commands: Option<&NetCommands>,
) -> UnitSnap {
    let ask = match commands {
        Some(c) => Ask::New(c),
        None => Ask::Read,
    };
    let name = names
        .and_then(|n| n.resolve_unit(guid, Some(store), ask))
        .unwrap_or("")
        .to_string();
    let health = store.0.unit_shown_health().unwrap_or(0) as f32;
    let health_max = store.0.unit_max_health().unwrap_or(0) as f32;
    let power_type = store.0.unit_power_type();
    let power = store.0.unit_shown_power(power_type).unwrap_or(0) as f32;
    let power_max = store.0.unit_shown_max_power(power_type).unwrap_or(0) as f32;
    UnitSnap {
        name,
        level: store.0.unit_level().unwrap_or(0).min(255) as u8,
        class_id: store.0.unit_class().unwrap_or(0).min(255) as u8,
        race_id: store.0.unit_race().unwrap_or(0).min(255) as u8,
        health,
        health_max,
        power,
        power_max,
        power_type,
        exists: true,
        in_combat: store.0.unit_flags() & crate::player::UNIT_FLAG_IN_COMBAT != 0,
        guid,
        select_token: String::new(),
        auras: vec![],
    }
}

/// One hop off `store`'s `UNIT_FIELD_TARGET` (stock `targettarget` / `partyNtarget`).
fn hop_target_snap(
    store: &ObjectStore,
    src: &SnapSources<'_, '_>,
    select_token: String,
    with_auras: bool,
) -> UnitSnap {
    let Some(guid) = store.0.unit_target().filter(|&g| g != 0) else {
        return UnitSnap::default();
    };
    let Some(tstore) = src.objects.store(guid) else {
        return UnitSnap::default();
    };
    let mut u = unit_snap(guid, tstore, src.names.as_deref(), src.commands.as_deref());
    u.select_token = select_token;
    if with_auras {
        if let Some(spells) = src.spells.as_ref() {
            u.auras = display_auras(crate::ui_aura::native_unit_aura_snaps(tstore, spells));
        }
    }
    u
}

/// Resolve macro slot faces from [`MacroBoundSpells`] (call after [`build`]).
pub(super) fn patch_macro_actions(
    snap: &mut Snapshot,
    slots: &crate::ui_action::ActionSlots,
    bound: &crate::ui_macro::MacroBoundSpells,
    script: Option<&benilla_ui::script::UiScript>,
    src: &SnapSources,
    me: Option<&ObjectStore>,
) {
    for (slot, btn) in &slots.buttons {
        if btn.kind != ACTION_KIND_MACRO || *slot >= 12 {
            continue;
        }
        let Some(face) = snap.actions.get_mut(usize::from(*slot)) else {
            continue;
        };
        let spell_id = match bound.0.get(&btn.action).map(|b| b.spell) {
            Some(crate::ui_macro::run::BoundSpell::Spell(id)) => id,
            _ => {
                if let Some(script) = script {
                    if let Some(m) = script.macros().by_id(btn.action) {
                        face.name = m.name.clone();
                        if let Some(tex) = &m.texture {
                            face.icon = Some(tex.clone());
                        }
                    }
                }
                continue;
            }
        };
        let Some(spells) = src.spells.as_ref() else {
            continue;
        };
        let Some(d) = spells.catalog.get(spell_id) else {
            continue;
        };
        if let Some(items) = src.items.as_ref() {
            face.icon = spell_action_icon(
                spell_id,
                d,
                spells,
                me,
                &src.objects,
                items,
                src.icons.as_deref(),
            );
        } else {
            face.icon = d.icon.clone();
        }
        face.name = d.name.clone();
        face.spell_id = spell_id;
        face.item_entry = 0;
        face.in_range = spell_in_range(src, d);
        face.cooldown = cooldown_frac(src, spell_id, 0, Some(d), Instant::now());
    }
}

fn cooldown_frac(
    src: &SnapSources,
    spell_id: u32,
    item_entry: u32,
    spell: Option<&SpellDisplay>,
    now: Instant,
) -> f32 {
    let Some(cd) = src.cooldowns.as_ref() else {
        return 0.0;
    };
    let info = cd.info(spell_id, item_entry, spell, now);
    if info.duration_ms > 0 {
        info.remaining_ms as f32 / info.duration_ms as f32
    } else {
        0.0
    }
}

fn spell_in_range(src: &SnapSources, d: &SpellDisplay) -> Option<bool> {
    let mods = src.spell_mods.as_deref()?;
    let row = src.spells.as_ref().and_then(|s| s.ranges.get(d.range_index));
    let ctx = src.targeting.context();
    crate::spell::range_check::action_in_range(d, &ctx, row, mods)
}

/// Native talent tip: name, rank, unmet reqs, current description, next-rank block, learn hint.
/// Mirrors stock `GameTooltip:SetTalent` line order without the Lua builders.
pub(super) fn rich_talent_tooltip(
    node: &TalentNodeSnap,
    src: &SnapSources,
    me: Option<&ObjectStore>,
    script: Option<&benilla_ui::script::UiScript>,
) -> String {
    let mut lines = Vec::new();
    if !node.name.is_empty() {
        lines.push(node.name.clone());
    }
    lines.push(format!("等级 {}/{}", node.rank, node.max_rank));
    if !node.detail.is_empty() {
        for part in node.detail.split(" · ") {
            let t = part.trim();
            if !t.is_empty() {
                lines.push(t.to_string());
            }
        }
    }
    if node.display_spell != 0 {
        if let Some(desc) = expand_one_spell_text(
            node.display_spell,
            false,
            benilla_formats::ExpandAt::default(),
            src,
            me,
            script,
        )
        .filter(|s| !s.is_empty())
        {
            lines.push(desc);
        }
    }
    if node.next_spell != 0 {
        if let Some(next) = expand_one_spell_text(
            node.next_spell,
            false,
            benilla_formats::ExpandAt::default(),
            src,
            me,
            script,
        )
        .filter(|s| !s.is_empty())
        {
            lines.push("下一级：".into());
            lines.push(next);
        }
    }
    if node.learnable {
        lines.push("点击学习".into());
    }
    lines.join("\n")
}

/// Expand `$`-tokens in a spell's book description or aura text.
pub(super) fn expand_one_spell_text(
    spell_id: u32,
    aura: bool,
    at: benilla_formats::ExpandAt,
    src: &SnapSources,
    me: Option<&ObjectStore>,
    script: Option<&benilla_ui::script::UiScript>,
) -> Option<String> {
    let spells = src.spells.as_ref()?;
    let d = spells.catalog.get(spell_id)?;
    let template = if aura {
        d.aura_description
            .as_deref()
            .filter(|t| !t.is_empty())
            .or_else(|| d.description.as_deref().filter(|t| !t.is_empty()))?
    } else {
        d.description.as_deref().filter(|t| !t.is_empty())?
    };
    let empty_mods = SpellModifiers::default();
    let mods = src.spell_mods.as_deref().unwrap_or(&empty_mods);
    let skills = crate::spell::PlayerSkills {
        lines: src.skill_lines.as_ref().map(|l| &l.catalog),
        spells: Some(&spells.catalog),
        items: src.items.as_deref(),
    };
    // Aura tips leave talent point modifiers off (stock `0x52f880`).
    let aura_mods = SpellModifiers::default();
    let use_mods = if aura { &aura_mods } else { mods };
    let mut out = String::new();
    crate::spell::with_token_contexts(spells, skills, use_mods, (me, None), None, |(player, _)| {
        let parts = benilla_formats::substitute_parts(template, d, player, at);
        out = benilla_formats::resolve_parts(
            &parts,
            &|key| {
                script
                    .and_then(|s| benilla_ui::strings::global(s.lua(), key))
                    .or_else(|| host_spell_global(key))
            },
            &crate::ui_script::token_printf,
        );
    });
    (!out.is_empty()).then_some(out)
}

/// Expand `$`-tokens in each spellbook row's description (duration `$d`, effect `$s1`,
/// cross-spell `$5405s1`, …). Prefers `GlobalStrings.lua` from the boot VM; falls back to
/// Chinese host templates so native UI never leaves raw tokens when the VM is absent.
pub(super) fn expand_spell_details(
    snap: &mut Snapshot,
    src: &SnapSources,
    me: Option<&ObjectStore>,
    script: Option<&benilla_ui::script::UiScript>,
) {
    if snap.spells.is_empty() {
        return;
    }
    for row in &mut snap.spells {
        row.detail = expand_one_spell_text(
            row.spell_id,
            false,
            benilla_formats::ExpandAt::default(),
            src,
            me,
            script,
        )
        .unwrap_or_default();
    }
}

/// Chinese stand-ins for the `$d` / spread GlobalStrings keys when the boot VM has none.
fn host_spell_global(key: &str) -> Option<String> {
    Some(
        match key {
            "SPELL_DURATION_UNTIL_CANCELLED" => "直到取消",
            "INT_SPELL_DURATION_SEC" | "INT_SPELL_DURATION_SEC_P1" => "%d秒",
            "INT_SPELL_DURATION_MIN" | "INT_SPELL_DURATION_MIN_P1" => "%d分钟",
            "INT_SPELL_DURATION_HOURS" | "INT_SPELL_DURATION_HOURS_P1" => "%d小时",
            "INT_SPELL_DURATION_DAYS" | "INT_SPELL_DURATION_DAYS_P1" => "%d天",
            "SPELL_DURATION_SEC" => "%.1f秒",
            "SPELL_DURATION_MIN" => "%.1f分钟",
            "SPELL_DURATION_HOURS" => "%.1f小时",
            "SPELL_DURATION_DAYS" => "%.1f天",
            "INT_SPELL_POINTS_SPREAD_TEMPLATE" => "%d到%d",
            "SPELL_POINTS_SPREAD_TEMPLATE" => "%.1f到%.1f",
            "HOME_INN" => "旅店",
            _ => return None,
        }
        .into(),
    )
}

/// Inputs for expanding item ON_EQUIP / ON_USE / ON_PROC spell descriptions on tips.
pub(super) struct ItemTipSpellCtx<'a> {
    pub spells: &'a Spells,
    pub me: Option<&'a ObjectStore>,
    pub mods: &'a SpellModifiers,
    pub skill_lines: Option<&'a SkillLines>,
    pub items: Option<&'a Items>,
    pub script: Option<&'a benilla_ui::script::UiScript>,
    /// Ask for nested recipe products / reagents that are not cached yet.
    pub ask: Ask<'a>,
    /// Player's known spells — recipe tip `ITEM_SPELL_KNOWN` /「已学会」.
    pub known: Option<&'a std::collections::BTreeSet<u32>>,
}

/// Stock nests a recipe product at most this deep (`0x52dbce`); deeper would only matter for a
/// cyclic teach→create chain, which we refuse so a bad Spell.dbc cannot blow the tip stack.
const MAX_RECIPE_PRODUCT_DEPTH: u8 = 4;

/// Instance / roll lines the template alone cannot show (enchants, random-suffix stats).
#[derive(Clone, Debug, Default)]
pub(super) struct ItemTipInstance {
    /// Permanent / temporary / random-suffix enchant rows (stock slots 0..6).
    pub enchants: Vec<benilla_ui::script::EnchantView>,
    /// Name with random suffix joined (`ITEM_SUFFIX_TEMPLATE`); `None` keeps the template name.
    pub display_name: Option<String>,
    /// Template can roll a suffix but this tip has no item object → green「随机附魔」.
    pub random_placeholder: bool,
}

/// `|cffff2020` when a requirement is unmet; empty when met (default tip ink).
fn tip_req_prefix(ok: bool) -> &'static str {
    if ok {
        ""
    } else {
        "|cffff2020"
    }
}

/// Multi-line item tip from the live template (no Lua tooltip builder).
pub(super) fn rich_item_tooltip(
    t: &benilla_protocol::messages::ItemInfo,
    spell_ctx: Option<&ItemTipSpellCtx<'_>>,
    inst: Option<&ItemTipInstance>,
) -> String {
    item_tooltip_lines(t, None, spell_ctx, inst, 0).join("\n")
}

/// Equipped-slot tip: name ends with「（当前）」.
pub(super) fn rich_equipped_tooltip(
    t: &benilla_protocol::messages::ItemInfo,
    spell_ctx: Option<&ItemTipSpellCtx<'_>>,
    inst: Option<&ItemTipInstance>,
) -> String {
    item_tooltip_lines(t, Some("（当前）"), spell_ctx, inst, 0).join("\n")
}

fn item_tooltip_lines(
    t: &benilla_protocol::messages::ItemInfo,
    name_suffix: Option<&str>,
    spell_ctx: Option<&ItemTipSpellCtx<'_>>,
    inst: Option<&ItemTipInstance>,
    product_depth: u8,
) -> Vec<String> {
    let mut lines = Vec::new();
    // `|cQ{n}` — soloroth-ui paints the name with GetItemQualityColor (绿/蓝/紫…).
    let q = t.quality.min(6) as u8;
    let suffix = name_suffix.unwrap_or("");
    let name = inst
        .and_then(|i| i.display_name.as_deref())
        .unwrap_or(t.name.as_str());
    lines.push(format!("|cQ{q}{name}{suffix}"));
    match t.bonding {
        1 => lines.push("拾取后绑定".into()),
        2 => lines.push("装备后绑定".into()),
        3 => lines.push("使用后绑定".into()),
        4 | 5 => lines.push("任务物品".into()),
        _ => {}
    }
    if let Some(line) = slot_and_type_line(t) {
        lines.push(line);
    }
    if t.armor > 0 {
        lines.push(format!("护甲 {}", t.armor));
    }
    if t.dmg_max > 0.0 {
        let speed = if t.delay_ms > 0 {
            format!(" · 速度 {:.2}", t.delay_ms as f32 / 1000.0)
        } else {
            String::new()
        };
        lines.push(format!(
            "{:.0} - {:.0} 伤害{speed}",
            t.dmg_min, t.dmg_max
        ));
    }
    for &(ty, val) in &t.stats {
        if val == 0 {
            continue;
        }
        let Some(label) = item_stat_label(ty) else {
            continue;
        };
        let sign = if val > 0 { "+" } else { "" };
        lines.push(format!("{sign}{val} {label}"));
    }
    for (i, &r) in t.resistances.iter().enumerate() {
        if r == 0 {
            continue;
        }
        let name = resist_label(i).unwrap_or("抗性");
        let sign = if r > 0 { "+" } else { "" };
        lines.push(format!("{sign}{r} {name}抗性"));
    }
    if t.block > 0 {
        lines.push(format!("格挡 {}", t.block));
    }
    // Permanent / temp / "of the Bear" suffix lines live on the item object, not ItemStat.
    if let Some(inst) = inst {
        if inst.random_placeholder {
            lines.push("|cff20ff20随机附魔".into());
        }
        lines.extend(enchant_tip_lines(&inst.enchants));
    }
    // Rings / trinkets / many blues put combat bonuses here (AP, crit, hit…), not in ItemStat.
    // Recipe / blueprint / schematic blocks also nest the created item's tip here (`0x52dbce`).
    if let Some(ctx) = spell_ctx {
        lines.extend(item_spell_effect_lines(t, ctx, product_depth));
    }
    // Level / profession skill: white when met, red (`|cffff2020`) when not — stock tip colours.
    // Recipe patterns (图纸 / 配方) gate on required_skill; insufficient rank must read red.
    if t.required_level > 1 {
        let ok = spell_ctx.and_then(|c| c.me).is_some_and(|s| {
            let level = s.0.unit_level().unwrap_or(0);
            // Fail-open while level is still 0 (not streamed); else compare.
            level == 0 || level >= t.required_level
        });
        lines.push(format!(
            "{}需要等级 {}",
            tip_req_prefix(ok),
            t.required_level
        ));
    }
    if t.required_skill != 0 {
        let name = spell_ctx
            .and_then(|c| c.skill_lines)
            .and_then(|l| l.catalog.line(t.required_skill))
            .map(|l| l.name.as_str())
            .unwrap_or("专业");
        let have = spell_ctx
            .and_then(|c| c.me)
            .map(|s| player_skill_total(s, t.required_skill))
            .unwrap_or(0);
        // Tip colours against `max(1)` (stock `0x52d34e`); a missing skill slot is unmet.
        let ok = have >= t.required_skill_rank.max(1);
        if t.required_skill_rank > 0 {
            lines.push(format!(
                "{}需要{name}（{}）",
                tip_req_prefix(ok),
                t.required_skill_rank
            ));
        } else {
            lines.push(format!("{}需要{name}", tip_req_prefix(ok)));
        }
    }
    // Stock `ITEM_SPELL_KNOWN` between skill and required spell (`0x52d54f`..`0x52d5de`).
    if spell_ctx.is_some_and(|ctx| {
        ctx.known.is_some_and(|known| {
            crate::ui_items::feed::recipe_already_known(
                t,
                Some(ctx.spells),
                ctx.skill_lines.map(|l| &l.catalog),
                known,
            )
        })
    }) {
        lines.push("|cffff2020已学会".into());
    }
    if t.max_durability > 0 {
        lines.push(format!("耐久度 {}/{}", t.max_durability, t.max_durability));
    }
    if !t.description.is_empty() {
        lines.push(t.description.clone());
    }
    if t.sell_price > 0 {
        // `|m{copper}` → soloroth-ui paints「售价」+ coin icons (not 金/银/铜 text).
        lines.push(format!("|m{}", t.sell_price));
    }
    lines
}

/// Colour enchant lines like stock: slots 0–1 green/red, suffix slots 2–6 white.
fn enchant_tip_lines(enchants: &[benilla_ui::script::EnchantView]) -> Vec<String> {
    enchants
        .iter()
        .map(|e| {
            let mut text = e.name.clone();
            if e.charges != 0 {
                text.push_str(&format!(" （{}）", e.charges));
            }
            match (e.slot < 2, e.negative) {
                (true, false) => format!("|cff20ff20{text}"),
                (true, true) => format!("|cffff2020{text}"),
                (false, _) => text,
            }
        })
        .collect()
}

/// Resolve tip instance data from a live item guid.
///
/// `catalog_style`: merchant / loot / item browser — no rolled instance yet, so a template with
/// `random_property` shows green「随机附魔」. Own bag/equip/bank and inspect pass `false`.
pub(super) fn tip_instance_for(
    guid: u64,
    template: &benilla_protocol::messages::ItemInfo,
    objects: &crate::net::Objects,
    enchants: Option<&crate::items::Enchants>,
    props: Option<&crate::items::RandomProperties>,
    catalog_style: bool,
) -> ItemTipInstance {
    if guid != 0 {
        if let Some(fields) = objects.object(guid) {
            let lines = crate::items::enchant_lines(
                (0..7).map(|s| {
                    (
                        s,
                        fields.item_enchant(s).unwrap_or(0),
                        fields.item_enchant_charges(s),
                        None,
                    )
                }),
                enchants,
            );
            let roll = fields.item_random_properties_id() as i32;
            let display_name =
                (roll != 0).then(|| crate::items::item_display_name(&template.name, roll, props));
            return ItemTipInstance {
                enchants: lines,
                display_name,
                random_placeholder: false,
            };
        }
    }
    ItemTipInstance {
        enchants: Vec::new(),
        display_name: None,
        random_placeholder: catalog_style && template.random_property != 0,
    }
}

/// 「使用：/装备：/击中时可能：」lines from the template's spell blocks (1.12 triggers 0–2).
///
/// A recipe / blueprint / schematic (teach → CREATE_ITEM) paints its use line white and nests
/// the product's full tip plus reagents (`0x52daf5`..`0x52dd38`), matching stock GameTooltip.
fn item_spell_effect_lines(
    t: &benilla_protocol::messages::ItemInfo,
    ctx: &ItemTipSpellCtx<'_>,
    product_depth: u8,
) -> Vec<String> {
    if t.spells.is_empty() {
        return Vec::new();
    }
    let skills = crate::spell::PlayerSkills {
        lines: ctx.skill_lines.as_ref().map(|l| &l.catalog),
        spells: Some(&ctx.spells.catalog),
        items: ctx.items,
    };
    let mut out = Vec::new();
    crate::spell::with_token_contexts(
        ctx.spells,
        skills,
        ctx.mods,
        (ctx.me, None),
        None,
        |(player, _)| {
            for s in &t.spells {
                if s.spell_id == 0 {
                    continue;
                }
                let Some(d) = ctx.spells.catalog.get(s.spell_id) else {
                    continue;
                };
                let Some(desc) = d.description.as_deref().filter(|x| !x.is_empty()) else {
                    continue;
                };
                let parts = benilla_formats::substitute_parts(
                    desc,
                    d,
                    player,
                    benilla_formats::ExpandAt::default(),
                );
                let text = benilla_formats::resolve_parts(
                    &parts,
                    &|key| {
                        ctx.script
                            .and_then(|sc| benilla_ui::strings::global(sc.lua(), key))
                            .or_else(|| host_spell_global(key))
                    },
                    &crate::ui_script::token_printf,
                );
                if text.is_empty() {
                    continue;
                }
                let prefix = match s.trigger {
                    0 => "使用：",
                    1 => "装备：",
                    2 => "击中时可能：",
                    _ => "",
                };
                // Stock: recipe use lines are white (`0x52db25`); other triggers stay green.
                let recipe = crate::ui_items::feed::recipe_of(Some(ctx.spells), s.spell_id);
                if recipe.is_some() {
                    out.push(format!("{prefix}{text}"));
                } else {
                    out.push(format!("|cff20ff20{prefix}{text}"));
                }
                if let Some(recipe) = recipe {
                    append_recipe_product_tip(&mut out, &recipe, ctx, product_depth);
                }
            }
        },
    );
    out
}

/// Nest the taught craft's product tip and reagent list after a recipe use line.
fn append_recipe_product_tip(
    out: &mut Vec<String>,
    recipe: &benilla_ui::script::ItemRecipe,
    ctx: &ItemTipSpellCtx<'_>,
    product_depth: u8,
) {
    if product_depth < MAX_RECIPE_PRODUCT_DEPTH {
        if let Some(items) = ctx.items {
            if let Some(product) = items.template(recipe.product, 0, ctx.ask) {
                // Stock incremental build separates with a leading newline (`0x52b874`).
                out.push(String::new());
                let nested = ItemTipInstance {
                    random_placeholder: product.random_property != 0,
                    ..Default::default()
                };
                out.extend(item_tooltip_lines(
                    product,
                    None,
                    Some(ctx),
                    Some(&nested),
                    product_depth + 1,
                ));
            }
        }
    }
    if let Some(line) = format_recipe_reagents(&recipe.reagents, ctx) {
        out.push(String::new());
        out.push(line);
    }
}

/// Stock `ITEM_REQ_SKILL` over the taught spell's reagents (`0x52dbee`..`0x52dd38`).
/// Omits the line entirely while any reagent template is still in flight.
fn format_recipe_reagents(
    reagents: &[(u32, i32)],
    ctx: &ItemTipSpellCtx<'_>,
) -> Option<String> {
    let items = ctx.items?;
    if reagents.is_empty() {
        return None;
    }
    let mut parts = Vec::with_capacity(reagents.len());
    for &(id, count) in reagents {
        let t = items.template(id, 0, ctx.ask)?;
        parts.push(if count > 1 {
            format!("{} ({count})", t.name)
        } else {
            t.name.clone()
        });
    }
    let list = parts.join(", ");
    let template = ctx
        .script
        .and_then(|sc| benilla_ui::strings::global(sc.lua(), "ITEM_REQ_SKILL"))
        .unwrap_or_else(|| "需要 %s".into());
    Some(template.replacen("%s", &list, 1))
}

fn item_stat_label(ty: u32) -> Option<&'static str> {
    Some(match ty {
        0 => "法力",
        1 => "生命",
        3 => "敏捷",
        4 => "力量",
        5 => "智力",
        6 => "精神",
        7 => "耐力",
        _ => return None,
    })
}

fn resist_label(i: usize) -> Option<&'static str> {
    ["神圣", "火焰", "自然", "冰霜", "暗影", "奥术"].get(i).copied()
}

/// Green / red lines for the net change of replacing `old` with `new` (paperdoll colours).
fn equip_stat_delta_lines(
    new: &benilla_protocol::messages::ItemInfo,
    old: Option<&benilla_protocol::messages::ItemInfo>,
) -> Vec<String> {
    let mut lines = Vec::new();
    let old_armor = old.map(|o| o.armor).unwrap_or(0);
    push_signed_delta(&mut lines, "护甲", new.armor as i32 - old_armor as i32);

    let mut stats = std::collections::BTreeMap::<u32, i32>::new();
    for &(ty, val) in &new.stats {
        *stats.entry(ty).or_default() += val;
    }
    if let Some(old) = old {
        for &(ty, val) in &old.stats {
            *stats.entry(ty).or_default() -= val;
        }
    }
    for (ty, delta) in stats {
        let Some(label) = item_stat_label(ty) else {
            continue;
        };
        push_signed_delta(&mut lines, label, delta);
    }

    for i in 0..6 {
        let neu = new.resistances.get(i).copied().unwrap_or(0);
        let old_r = old
            .and_then(|o| o.resistances.get(i).copied())
            .unwrap_or(0);
        let Some(name) = resist_label(i) else {
            continue;
        };
        push_signed_delta(&mut lines, &format!("{name}抗性"), neu - old_r);
    }

    let new_block = new.block as i32;
    let old_block = old.map(|o| o.block as i32).unwrap_or(0);
    push_signed_delta(&mut lines, "格挡", new_block - old_block);

    let new_dps = item_dps(new);
    let old_dps = old.map(item_dps).unwrap_or(0.0);
    let dps_delta = new_dps - old_dps;
    if dps_delta.abs() >= 0.05 {
        let color = if dps_delta > 0.0 {
            "|cff20ff20"
        } else {
            "|cffff2020"
        };
        let sign = if dps_delta > 0.0 { "+" } else { "" };
        lines.push(format!("{color}每秒伤害 {sign}{dps_delta:.1}"));
    }
    lines
}

fn item_dps(t: &benilla_protocol::messages::ItemInfo) -> f32 {
    if t.dmg_max <= 0.0 || t.delay_ms == 0 {
        return 0.0;
    }
    let avg = (t.dmg_min + t.dmg_max) * 0.5;
    avg / (t.delay_ms as f32 / 1000.0)
}

fn push_signed_delta(lines: &mut Vec<String>, label: &str, delta: i32) {
    if delta == 0 {
        return;
    }
    let color = if delta > 0 {
        "|cff20ff20"
    } else {
        "|cffff2020"
    };
    let sign = if delta > 0 { "+" } else { "" };
    lines.push(format!("{color}{label} {sign}{delta}"));
}

/// Slot cell + type cell on one line (stock `AddDoubleLine` left|right).
///
/// Bags (`InventoryType` 18) take the CONTAINER_SLOTS seat: `N格箭袋`. Cloaks and
/// `ItemSubClass.dbc` displayFlags-hidden subclasses omit the type cell.
fn slot_and_type_line(t: &benilla_protocol::messages::ItemInfo) -> Option<String> {
    if t.inventory_type == 18 {
        let ty = item_subclass_label(t)?;
        return Some(if t.container_slots > 0 {
            format!("{}格{ty}", t.container_slots)
        } else {
            ty.to_string()
        });
    }
    // Stock: projectiles use `ItemClass.dbc` ("弹药") as the slot cell (`0x52c0bc`).
    let slot = if t.class == 6 {
        Some("弹药")
    } else {
        inv_type_label(t)
    };
    // Cloaks always hide the type cell; other hide bits come from ItemSubClass displayFlags.
    let ty = if t.inventory_type == 16 {
        None
    } else {
        item_subclass_label(t)
    };
    match (slot, ty) {
        (Some(s), Some(ty)) => Some(format!("{s} · {ty}")),
        (Some(s), None) => Some(s.to_string()),
        (None, Some(ty)) => Some(ty.to_string()),
        (None, None) => None,
    }
}

/// 1.12 InventoryType → short zh slot cell (left half of the slot|type line).
fn inv_type_label(t: &benilla_protocol::messages::ItemInfo) -> Option<&'static str> {
    Some(match t.inventory_type {
        1 => "头部",
        2 => "颈部",
        3 => "肩部",
        4 => "衬衣",
        5 | 20 => "胸部",
        6 => "腰部",
        7 => "腿部",
        8 => "脚",
        9 => "手腕",
        10 => "手",
        11 => "手指",
        12 => "饰品",
        13 => "单手",
        14 => "副手",
        15 | 25 | 26 => "远程",
        16 => "背部",
        17 => "双手",
        18 => "背包",
        19 => "战袍",
        21 => "主手",
        22 | 23 => "副手",
        24 => "弹药",
        28 => "圣物",
        _ => return None,
    })
}

/// `ItemSubClass.dbc` DisplayName (zh), skipped when displayFlags bit 0 hides the type cell.
fn item_subclass_label(t: &benilla_protocol::messages::ItemInfo) -> Option<&'static str> {
    Some(match (t.class, t.subclass) {
        // Weapon (class 2). Hidden: Obsolete/Exotic/Miscellaneous.
        (2, 0) | (2, 1) => "斧",
        (2, 2) => "弓",
        (2, 3) => "枪械",
        (2, 4) | (2, 5) => "锤",
        (2, 6) => "长柄武器",
        (2, 7) | (2, 8) => "剑",
        (2, 10) => "法杖",
        (2, 13) => "拳套",
        (2, 15) => "匕首",
        (2, 16) => "投掷武器",
        (2, 17) => "矛",
        (2, 18) => "弩",
        (2, 19) => "魔杖",
        (2, 20) => "鱼竿",
        // Armor (class 4). Subclass 0 Miscellaneous (rings/trinkets/…) is hidden.
        (4, 1) => "布甲",
        (4, 2) => "皮甲",
        (4, 3) => "锁甲",
        (4, 4) => "板甲",
        (4, 6) => "盾牌",
        (4, 7) => "圣契",
        (4, 8) => "神像",
        (4, 9) => "图腾",
        // Container (class 1) / quiver (class 11) — bag tip uses these as the `%s`.
        (1, 0) => "背包",
        (1, 1) => "灵魂袋",
        (1, 2) => "草药袋",
        (1, 3) => "附魔材料袋",
        (1, 4) => "工程学材料包",
        (11, 2) => "箭袋",
        (11, 3) => "弹药袋",
        // Projectile (class 6).
        (6, 2) => "箭",
        (6, 3) => "子弹",
        _ => return None,
    })
}

/// Append「装备后」stat deltas and a hairline + worn-item block (ShoppingTooltip style).
///
/// The `|hr` tip marker paints as a rule before the worn piece. Worn names end with「（当前）」.
/// If the hovered template is already worn in a matching slot, the hovered name itself gets
/// 「（当前）」and that slot is skipped.
pub(super) fn with_equip_compare(
    hovered_entry: u32,
    hovered: &benilla_protocol::messages::ItemInfo,
    equipment: &[soloroth_ui::snapshot::EquipSlotSnap],
    items: &crate::items::Items,
    spell_ctx: Option<&ItemTipSpellCtx<'_>>,
    hovered_inst: Option<&ItemTipInstance>,
    worn_inst: &dyn Fn(u64, &benilla_protocol::messages::ItemInfo) -> ItemTipInstance,
) -> String {
    let slots = crate::ui_items::find_equip_slot(hovered.inventory_type, false);
    let mut already_worn = false;
    let mut compares: Vec<(
        Option<benilla_protocol::messages::ItemInfo>,
        u8,
        String,
        ItemTipInstance,
    )> = Vec::new();
    let mut saw_empty = false;
    for live in slots {
        if live == 0 {
            continue; // ammo
        }
        let wire = (live - 1) as usize;
        let Some(eq) = equipment.get(wire).filter(|e| !e.empty && e.entry != 0) else {
            saw_empty = true;
            continue;
        };
        if eq.entry == hovered_entry {
            already_worn = true;
            continue;
        }
        let worn = items
            .template(eq.entry, 0, crate::query_cache::Ask::Read)
            .cloned();
        let inst = worn
            .as_ref()
            .map(|t| worn_inst(eq.guid, t))
            .unwrap_or_default();
        compares.push((worn, eq.quality.min(6), eq.name.clone(), inst));
    }

    let name_suffix = if already_worn {
        Some("（当前）")
    } else {
        None
    };
    let mut lines = item_tooltip_lines(hovered, name_suffix, spell_ctx, hovered_inst, 0);

    if compares.is_empty() {
        // Nothing worn in these slots: still show gains from putting it on.
        if saw_empty && !already_worn {
            let deltas = equip_stat_delta_lines(hovered, None);
            if !deltas.is_empty() {
                lines.push(String::new());
                lines.push("装备后".into());
                lines.extend(deltas);
            }
        }
    } else {
        for (worn, quality, name, inst) in compares {
            let deltas = equip_stat_delta_lines(hovered, worn.as_ref());
            if !deltas.is_empty() {
                lines.push(String::new());
                lines.push("装备后".into());
                lines.extend(deltas);
            }
            lines.push("|hr".into());
            if let Some(worn) = worn.as_ref() {
                lines.extend(item_tooltip_lines(
                    worn,
                    Some("（当前）"),
                    spell_ctx,
                    Some(&inst),
                    0,
                ));
            } else {
                lines.push(format!("|cQ{quality}{name}（当前）"));
            }
        }
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

fn format_reagents(
    d: &SpellDisplay,
    items: Option<&Items>,
    store: &ObjectStore,
    objects: &crate::net::Objects<'_, '_>,
    ask: Ask<'_>,
) -> Vec<CraftReagent> {
    use crate::ui_items::{count_of, InventoryScope};

    d.reagents
        .iter()
        .filter(|(entry, count)| *entry != 0 && *count != 0)
        .map(|(entry, need)| {
            let name = items
                .and_then(|it| it.template(*entry, 0, ask))
                .map(|t| t.name.clone())
                .unwrap_or_else(|| format!("#{entry}"));
            let have = count_of(&store.0, objects, *entry, InventoryScope::DEFAULT);
            CraftReagent {
                name,
                need: *need,
                have,
            }
        })
        .collect()
}

/// `GetTradeSkillIcon` (`0x4fdae0`): `EffectItemType[0]`'s item art, nil on miss / zero id —
/// never the recipe spell's icon (Craft / enchant rows still use that).
fn tradeskill_product_icon(
    d: &SpellDisplay,
    items: Option<&Items>,
    icons: Option<&ItemDisplays>,
    ask: Ask<'_>,
) -> Option<String> {
    let entry = d.effect_item_type[0];
    if entry == 0 {
        return None;
    }
    let t = items?.template(entry, 0, ask)?;
    item_icon(icons, t.display_info_id)
}

/// Cast-bar face: product art when the spell creates an item (tradeskill / scroll crafts),
/// else the spell icon (combat, mining open-lock, pure enchant, …).
fn cast_progress_icon(
    d: &SpellDisplay,
    items: Option<&Items>,
    icons: Option<&ItemDisplays>,
    ask: Ask<'_>,
) -> Option<String> {
    let entry = craft_product_entry(d);
    if entry != 0 {
        if let Some(icon) = items
            .and_then(|it| it.template(entry, 0, ask))
            .and_then(|t| item_icon(icons, t.display_info_id))
        {
            return Some(icon);
        }
    }
    d.icon.clone()
}

/// Toast face for a newly learned spell.
///
/// Same product-over-spell rule as the cast bar: alchemy / craft recipes often ship
/// `Interface\Icons\Temp` on the spell row (classic placeholder — a photo face in
/// our MPQ), while the created item has the real potion / gear art.
fn new_spell_toast_icon(t: &super::NewSpellToast, src: &SnapSources<'_, '_>) -> Option<String> {
    let ask = match src.commands.as_deref() {
        Some(c) => Ask::New(c),
        None => Ask::Read,
    };
    if let Some(d) = src
        .spells
        .as_ref()
        .and_then(|s| s.catalog.get(t.spell_id))
    {
        if let Some(icon) =
            cast_progress_icon(d, src.items.as_deref(), src.icons.as_deref(), ask)
        {
            if !is_temp_icon(&icon) {
                return Some(icon);
            }
        }
    }
    match t.icon.as_deref() {
        Some(p) if is_temp_icon(p) => Some(MISSING_ITEM_ICON.to_string()),
        Some(p) => Some(p.to_string()),
        None => None,
    }
}

/// Classic `SpellIcon` id 1 → `Interface\Icons\Temp` (placeholder, not real art).
fn is_temp_icon(path: &str) -> bool {
    path.rsplit(['\\', '/'])
        .next()
        .is_some_and(|leaf| leaf.eq_ignore_ascii_case("Temp"))
}

fn display_auras(auras: Vec<AuraSnap>) -> Vec<AuraSnap> {
    let mut helpful: Vec<_> = auras.iter().filter(|a| a.helpful).cloned().collect();
    let mut harmful: Vec<_> = auras.iter().filter(|a| !a.helpful).cloned().collect();
    helpful.truncate(8);
    harmful.truncate(8usize.saturating_sub(helpful.len()));
    helpful.into_iter().chain(harmful).take(8).collect()
}

fn fill_reputations(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore) {
    let (Some(factions), Some(reps)) = (src.factions.as_ref(), src.reputations.as_ref()) else {
        return;
    };
    let race = store.0.unit_race().unwrap_or(1);
    let class = store.0.unit_class().unwrap_or(1);
    let catalog = factions.catalog();
    // Visible non-header children, keyed by parent team name (stock header / FACTION_OTHER).
    let mut children: Vec<(String, benilla_ui::script::FactionEntry)> = Vec::new();
    for (faction_id, info) in catalog.reputation_factions() {
        let (flags, wire) =
            usize::try_from(info.rep_index).map_or((0, 0), |i| reps.slot(i));
        let Some(row) =
            crate::ui_reputation::reputation_row(faction_id, info, catalog, flags, wire, race, class)
        else {
            continue;
        };
        if !row.visible || row.is_header || row.inactive {
            continue;
        }
        let header = if row.parent_id == 0 {
            "其他".to_string()
        } else {
            catalog
                .faction_name(row.parent_id)
                .unwrap_or("其他")
                .to_string()
        };
        children.push((header, row));
    }
    children.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase()))
    });
    let mut out: Vec<RepSnap> = Vec::new();
    let mut last_header = String::new();
    for (header, e) in children {
        if header != last_header {
            out.push(RepSnap {
                is_header: true,
                name: header.clone(),
                ..Default::default()
            });
            last_header = header;
        }
        let span = (e.bar_max - e.bar_min).max(1);
        let within = (e.standing - e.bar_min).clamp(0, span);
        out.push(RepSnap {
            is_header: false,
            name: e.name,
            standing_id: e.standing_id,
            rank_label: standing_label_zh(e.standing_id),
            value: within,
            max: span,
            description: e.description,
            at_war: e.at_war,
        });
    }
    snap.reputations = out;
}

/// zhCN `FACTION_STANDING_LABEL<n>` stand-ins (product UI is Chinese-facing).
fn standing_label_zh(standing_id: u8) -> String {
    match standing_id {
        1 => "仇恨",
        2 => "敌对",
        3 => "冷淡",
        4 => "中立",
        5 => "友善",
        6 => "尊敬",
        7 => "崇敬",
        8 => "崇拜",
        _ => "",
    }
    .to_string()
}

fn fill_skills(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore) {
    let Some(lines) = src.skill_lines.as_ref() else {
        return;
    };
    let race = store.0.unit_race().unwrap_or(1);
    let class = store.0.unit_class().unwrap_or(1);
    let level = store.0.unit_level().unwrap_or(1);
    // Slot order is sparse; group by SkillLine category so the panel shows one header per group
    // (stock SkillFrame `0x4d3070`), not a repeat each time the same category reappears.
    let mut staged: Vec<(u32, u32, bool, String, SkillSnap)> = Vec::new();
    for i in 0..PLAYER_SKILL_SLOTS {
        let Some(slot) = store.0.player_skill(i) else {
            continue;
        };
        let Some(row) = crate::ui_char::skills_row(&slot, &lines.catalog, race, class, level) else {
            continue;
        };
        staged.push((
            row.category_order,
            row.category_id,
            row.value == 0,
            row.name.to_lowercase(),
            SkillSnap {
                name: row.name,
                value: row.value as i32,
                max: row.max as i32,
                category: row.category_name,
            },
        ));
    }
    staged.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then(a.1.cmp(&b.1))
            .then(a.2.cmp(&b.2))
            .then_with(|| a.3.cmp(&b.3))
    });
    snap.skills = staged.into_iter().map(|(_, _, _, _, s)| s).collect();
}

const KEYBIND_COMMANDS: &[&str] = &[
    "MOVEFORWARD",
    "MOVEBACKWARD",
    "TURNLEFT",
    "TURNRIGHT",
    "STRAFELEFT",
    "STRAFERIGHT",
    "JUMP",
    "SITORSTAND",
    "TOGGLESHEATH",
    "TOGGLEAUTORUN",
    "TARGETNEARESTENEMY",
    "TARGETPREVIOUSENEMY",
    "TARGETNEARESTFRIEND",
    "ASSISTTARGET",
    "INTERACTTARGET",
    "ACTIONBUTTON1",
    "ACTIONBUTTON2",
    "ACTIONBUTTON3",
    "ACTIONBUTTON4",
    "ACTIONBUTTON5",
    "ACTIONBUTTON6",
    "ACTIONBUTTON7",
    "ACTIONBUTTON8",
    "ACTIONBUTTON9",
    "ACTIONBUTTON10",
    "ACTIONBUTTON11",
    "ACTIONBUTTON12",
    "SHAPESHIFTBUTTON1",
    "SHAPESHIFTBUTTON2",
    "SHAPESHIFTBUTTON3",
    "SHAPESHIFTBUTTON4",
    "TOGGLECHARACTER0",
    "TOGGLESPELLBOOK",
    "TOGGLEBAG",
    "TOGGLEBACKPACK",
    "OPENALLBAGS",
    "TOGGLEWORLDMAP",
    "TOGGLEMINIMAP",
    "TOGGLECHARACTER1",
    "TOGGLECHARACTER2",
    "TOGGLECHARACTER3",
    "TOGGLECHARACTER4",
    "TOGGLEQUESTLOG",
    "TOGGLESOCIAL",
    "TOGGLELFGPARENT",
    "TOGGLECHANNELTAB",
    "TOGGLEKEYRING",
    "TOGGLERUN",
];

fn fill_keybinds(snap: &mut Snapshot, _src: &SnapSources) {
    snap.keybinds = KEYBIND_COMMANDS
        .iter()
        .map(|&command| KeybindSnap {
            command: command.to_string(),
            keys: String::new(),
        })
        .collect();
}

/// Map painted aura hits (`AURA_BASE` offsets) to spell ids for `CancelAura`.
pub(super) fn sync_aura_spell_ids(out: &mut Vec<Option<u32>>, snap: &Snapshot) {
    if out.len() < 128 {
        out.resize(128, None);
    } else {
        out.fill(None);
    }
    write_aura_spell_ids(out, 0, &snap.player.auras);
    write_aura_spell_ids(out, 32, &snap.target.auras);
    write_aura_spell_ids(out, 64, &snap.pet.auras);
    for (i, u) in snap.party.iter().enumerate().take(4) {
        write_aura_spell_ids(out, 96 + i as u32 * 8, &u.auras);
    }
}

fn write_aura_spell_ids(out: &mut Vec<Option<u32>>, base: u32, auras: &[AuraSnap]) {
    let shown = display_auras(auras.to_vec());
    for (i, a) in shown.iter().enumerate().take(8) {
        let gi = base as usize + i;
        if gi < out.len() {
            out[gi] = Some(a.spell_id);
        }
    }
}

/// Merge live VM bindings into [`Snapshot::keybinds`] rows.
pub(super) fn merge_keybind_keys(snap: &mut Snapshot, script: &benilla_ui::script::UiScript) {
    let live: std::collections::HashMap<String, Vec<String>> = script
        .keybind_snapshot()
        .into_iter()
        .map(|(cmd, keys)| (cmd.to_ascii_uppercase(), keys))
        .collect();
    for row in &mut snap.keybinds {
        if let Some(keys) = live.get(&row.command.to_ascii_uppercase()) {
            row.keys = keys.join("，");
        }
    }
}

/// Quality-coloured item label for native hover (`snap.tooltip`).
pub(super) fn item_tooltip_label(name: &str, quality: u8) -> String {
    let q = quality.min(6);
    format!("|cQ{q}{name}")
}

#[cfg(test)]
mod equip_tip_tests {
    use super::*;
    use crate::items::test_template;

    #[test]
    fn equipped_name_gets_current_suffix() {
        let t = test_template("旧披风");
        let tip = rich_equipped_tooltip(&t, None, None);
        assert!(
            tip.lines().next().unwrap().ends_with("（当前）"),
            "{tip}"
        );
    }

    #[test]
    fn tip_includes_flat_stats_without_spell_ctx() {
        let mut t = test_template("敏捷之戒");
        t.inventory_type = 11;
        t.class = 4;
        t.subclass = 0; // Miscellaneous armor — type cell hidden
        t.stats = vec![(3, 5), (7, 4)];
        let tip = rich_item_tooltip(&t, None, None);
        assert!(tip.contains("+5 敏捷"), "{tip}");
        assert!(tip.contains("+4 耐力"), "{tip}");
        assert!(tip.contains("手指"), "{tip}");
        assert!(!tip.contains("杂项"), "{tip}");
    }

    #[test]
    fn tip_shows_armor_and_weapon_subclass() {
        let mut cloth = test_template("亚麻衬衣");
        cloth.inventory_type = 5;
        cloth.class = 4;
        cloth.subclass = 1;
        let tip = rich_item_tooltip(&cloth, None, None);
        assert!(tip.contains("胸部 · 布甲"), "{tip}");

        let mut staff = test_template("学徒法杖");
        staff.inventory_type = 17;
        staff.class = 2;
        staff.subclass = 10;
        let tip = rich_item_tooltip(&staff, None, None);
        assert!(tip.contains("双手 · 法杖"), "{tip}");

        let mut wand = test_template("劣质魔杖");
        wand.inventory_type = 26;
        wand.class = 2;
        wand.subclass = 19;
        let tip = rich_item_tooltip(&wand, None, None);
        assert!(tip.contains("远程 · 魔杖"), "{tip}");

        let mut cloak = test_template("破旧披风");
        cloak.inventory_type = 16;
        cloak.class = 4;
        cloak.subclass = 1;
        let tip = rich_item_tooltip(&cloak, None, None);
        assert!(tip.contains("背部"), "{tip}");
        assert!(!tip.contains("布甲"), "cloaks hide the type cell: {tip}");

        let mut bag = test_template("小型弹药袋");
        bag.inventory_type = 18;
        bag.class = 11;
        bag.subclass = 3;
        bag.container_slots = 8;
        let tip = rich_item_tooltip(&bag, None, None);
        assert!(tip.contains("8格弹药袋"), "{tip}");
    }

    #[test]
    fn tip_includes_random_suffix_enchant_lines() {
        let mut t = test_template("黄金戒指");
        t.inventory_type = 11;
        t.random_property = 1;
        let inst = ItemTipInstance {
            enchants: vec![
                benilla_ui::script::EnchantView {
                    slot: 2,
                    name: "耐力 +7".into(),
                    ..Default::default()
                },
                benilla_ui::script::EnchantView {
                    slot: 3,
                    name: "精神 +7".into(),
                    ..Default::default()
                },
            ],
            display_name: Some("黄金戒指 of the Whale".into()),
            random_placeholder: false,
        };
        let tip = rich_item_tooltip(&t, None, Some(&inst));
        assert!(tip.contains("黄金戒指 of the Whale"), "{tip}");
        assert!(tip.contains("耐力 +7"), "{tip}");
        assert!(tip.contains("精神 +7"), "{tip}");
        assert!(!tip.contains("随机附魔"), "{tip}");
    }

    #[test]
    fn catalog_random_property_shows_placeholder() {
        let mut t = test_template("黄金戒指");
        t.random_property = 42;
        let inst = ItemTipInstance {
            random_placeholder: true,
            ..Default::default()
        };
        let tip = rich_item_tooltip(&t, None, Some(&inst));
        assert!(tip.contains("|cff20ff20随机附魔"), "{tip}");
    }

    #[test]
    fn equip_deltas_are_signed_and_coloured() {
        let mut neu = test_template("新胸甲");
        neu.armor = 120;
        neu.stats = vec![(4, 10), (7, 5)];
        let mut old = test_template("旧胸甲");
        old.armor = 100;
        old.stats = vec![(4, 6), (7, 8)];
        let lines = equip_stat_delta_lines(&neu, Some(&old));
        assert!(
            lines.iter().any(|l| l == "|cff20ff20护甲 +20"),
            "{lines:?}"
        );
        assert!(
            lines.iter().any(|l| l == "|cff20ff20力量 +4"),
            "{lines:?}"
        );
        assert!(
            lines.iter().any(|l| l == "|cffff2020耐力 -3"),
            "{lines:?}"
        );
    }

    #[test]
    fn empty_slot_deltas_are_all_gains() {
        let mut neu = test_template("新戒指");
        neu.stats = vec![(3, 5)];
        let lines = equip_stat_delta_lines(&neu, None);
        assert_eq!(lines, vec!["|cff20ff20敏捷 +5".to_string()]);
    }

    /// Recipe / blueprint item tips nest the taught craft's product (stock `0x52dbce`).
    #[test]
    fn recipe_item_tip_nests_product_gear_details() {
        use benilla_formats::{SpellCatalog, SpellDisplay, SPELL_EFFECT_CREATE_ITEM};
        use benilla_protocol::messages::ItemSpellEntry;
        use std::collections::HashMap;

        const TEACH: u32 = 9001;
        const CRAFT: u32 = 9002;
        const CHEST: u32 = 9200;
        const COPPER: u32 = 9300;

        let mut spells = Spells::empty_for_tests();
        spells.catalog = SpellCatalog::from_displays(HashMap::from([
            (
                TEACH,
                SpellDisplay {
                    effects: [36, 0, 0],
                    effect_trigger_spell: [CRAFT, 0, 0],
                    description: Some("教你学会制作铜质胸甲。".into()),
                    ..Default::default()
                },
            ),
            (
                CRAFT,
                {
                    let mut reagents = [(0, 0); 8];
                    reagents[0] = (COPPER, 4);
                    SpellDisplay {
                        effects: [SPELL_EFFECT_CREATE_ITEM, 0, 0],
                        effect_item_type: [CHEST, 0, 0],
                        reagents,
                        ..Default::default()
                    }
                },
            ),
        ]));

        let mut items = Items::default();
        let mut chest = test_template("铜质胸甲");
        chest.inventory_type = 5;
        chest.armor = 80;
        chest.stats = vec![(4, 3)];
        chest.quality = 2;
        items.insert_template(CHEST, Some(chest));
        items.insert_template(COPPER, Some(test_template("铜锭")));

        let mut recipe = test_template("设计图：铜质胸甲");
        recipe.class = 9;
        recipe.spells = vec![ItemSpellEntry {
            index: 0,
            spell_id: TEACH,
            trigger: 0,
            charges: -1,
            cooldown_ms: -1,
            category: 0,
            category_cooldown_ms: -1,
        }];

        let mods = SpellModifiers::default();
        let ctx = ItemTipSpellCtx {
            spells: &spells,
            me: None,
            mods: &mods,
            skill_lines: None,
            items: Some(&items),
            script: None,
            ask: Ask::Read,
            known: None,
        };
        let tip = rich_item_tooltip(&recipe, Some(&ctx), None);
        assert!(tip.contains("设计图：铜质胸甲"), "{tip}");
        assert!(
            tip.contains("使用：教你学会制作铜质胸甲。")
                && !tip.contains("|cff20ff20使用：教你学会制作铜质胸甲。"),
            "recipe use line is white, not green: {tip}"
        );
        assert!(tip.contains("|cQ2铜质胸甲"), "{tip}");
        assert!(tip.contains("护甲 80"), "{tip}");
        assert!(tip.contains("+3 力量"), "{tip}");
        assert!(tip.contains("需要 铜锭 (4)") || tip.contains("需要：铜锭 (4)"), "{tip}");
        assert!(!tip.contains("已学会"), "unknown craft must not show 已学会: {tip}");
    }

    /// Known taught craft (or a higher rank) paints red「已学会」like stock `ITEM_SPELL_KNOWN`.
    #[test]
    fn recipe_item_tip_shows_already_known_when_taught_spell_is_known() {
        use benilla_formats::{SpellCatalog, SpellDisplay};
        use benilla_protocol::messages::ItemSpellEntry;
        use std::collections::{BTreeSet, HashMap};

        const TEACH: u32 = 9101;
        const CRAFT: u32 = 9102;

        let mut spells = Spells::empty_for_tests();
        spells.catalog = SpellCatalog::from_displays(HashMap::from([(
            TEACH,
            SpellDisplay {
                effects: [36, 0, 0],
                effect_trigger_spell: [CRAFT, 0, 0],
                description: Some("教你学会制作。".into()),
                ..Default::default()
            },
        )]));

        let mut recipe = test_template("配方：测试");
        recipe.class = 9;
        recipe.required_skill = 164;
        recipe.required_skill_rank = 1;
        recipe.spells = vec![ItemSpellEntry {
            index: 0,
            spell_id: TEACH,
            trigger: 0,
            charges: -1,
            cooldown_ms: -1,
            category: 0,
            category_cooldown_ms: -1,
        }];

        let mods = SpellModifiers::default();
        let known = BTreeSet::from([CRAFT]);
        let ctx = ItemTipSpellCtx {
            spells: &spells,
            me: None,
            mods: &mods,
            skill_lines: None,
            items: None,
            script: None,
            ask: Ask::Read,
            known: Some(&known),
        };
        let tip = rich_item_tooltip(&recipe, Some(&ctx), None);
        assert!(
            tip.contains("|cffff2020已学会"),
            "known recipe must show red 已学会: {tip}"
        );
    }

    /// Recipe patterns with a profession gate paint the skill line red when unmet.
    #[test]
    fn recipe_skill_req_line_is_red_when_unmet() {
        let mut t = test_template("设计图：铜斧");
        t.required_skill = 164;
        t.required_skill_rank = 75;
        let tip = rich_item_tooltip(&t, None, None);
        assert!(
            tip.contains("|cffff2020需要专业（75）"),
            "unmet profession skill must be red: {tip}"
        );
    }

    #[test]
    fn required_level_line_is_red_without_player() {
        let mut t = test_template("高等级剑");
        t.required_level = 40;
        let tip = rich_item_tooltip(&t, None, None);
        assert!(
            tip.contains("|cffff2020需要等级 40"),
            "unmet level must be red: {tip}"
        );
    }
}

#[cfg(test)]
mod craft_group_tests {
    use super::*;

    fn recipe(name: &str, difficulty: CraftDifficulty, spell_id: u32) -> CraftRow {
        CraftRow {
            name: name.into(),
            spell_id,
            difficulty,
            available: true,
            ..Default::default()
        }
    }

    #[test]
    fn recipes_sort_by_skill_up_chance_descending() {
        let rows = craft_rows_grouped_by_skill_up(vec![
            recipe("灰乙", CraftDifficulty::Trivial, 3),
            recipe("橙甲", CraftDifficulty::Optimal, 1),
            recipe("绿丁", CraftDifficulty::Easy, 4),
            recipe("橙乙", CraftDifficulty::Optimal, 2),
            recipe("黄丙", CraftDifficulty::Medium, 5),
        ]);
        let labels: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            labels,
            [
                "橙乙", "橙甲", // Optimal, name asc
                "黄丙", // Medium
                "绿丁", // Easy
                "灰乙", // Trivial
            ]
        );
        assert_eq!(rows[0].spell_id, 2);
        assert_eq!(rows[1].spell_id, 1);
    }
}
