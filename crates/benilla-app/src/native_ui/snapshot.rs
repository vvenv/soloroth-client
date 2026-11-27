//! Fill [`soloroth_ui::snapshot::Snapshot`] from live Bevy resources.

use std::time::Instant;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use benilla_assets::coords::bevy_to_wow;
use benilla_protocol::messages::{
    ACTION_KIND_ITEM, ACTION_KIND_MACRO, ACTION_KIND_SPELL, BAG_PLAYER_INVENTORY, PLAYER_SKILL_SLOTS,
    SLOT_BAG_FIRST,
};
use benilla_formats::SpellDisplay;
use benilla_world::world_map::CurrentMap;
use soloroth_ui::snapshot::{
    AchSnap, ActionSlot, AuraSnap, BagPage, BagSlot, CharRow, CharStatsSnap, ConfirmDialogSnap,
    ConfirmKind, CraftRow, DungeonBossSnap, DungeonSnap, EquipSlotSnap, FarmSnap, InspectSnap,
    ItemRow, KeybindSnap, LogLine, MapZoneSnap, OptionsSnap, SkillSnap, Snapshot, TalentNodeSnap,
    TalentTabSnap, UnitSnap,
};
use soloroth_ui::Mode;

use crate::area::{AreaTableRes, CommittedZoneText};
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
    spell_action_icon, ActionSlots, PlayerActions, Spells, MISSING_ITEM_ICON,
};
use crate::ui_bank::BankOpen;
use crate::ui_gossip::GossipState;
use crate::ui_items::{item_icon, wire_pos};
use crate::ui_loot::{LootConfig, LootState};
use crate::ui_merchant::MerchantOpen;
use crate::ui_talent::{self, Known, Talents};
use crate::ui_trainer::TrainerOpen;
use crate::ui_tradeskill::TradeSkillOpen;
use crate::ui_craft::CraftOpen;
use crate::ui_world_map::{WorldMapCatalog, WorldMapUiData};
use crate::ui_spellbook::SkillLines;
use crate::death::{DeathLatches, DeathNet, ReleaseTimer};
use crate::ui_bind_confirm::{PendingBindOnUse, PendingEquip, PendingEquips};
use crate::ui_party::GroupState;
use crate::spell::cast_target::CastTargeting;
use crate::spell::{Cooldowns, SpellModifiers};
use crate::ui_action::ActionStateMemory;
use crate::ui_aura::PlayerAuraCache;

use super::{
    AchievementUiState, DungeonProgressSnap, NativeAchToast, NativeFarm, NativeLog,
};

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
    pub slots: Option<Res<'w, ActionSlots>>,
    pub spells: Option<Res<'w, Spells>>,
    pub actions: Option<Res<'w, PlayerActions>>,
    pub items: Option<Res<'w, Items>>,
    pub icons: Option<Res<'w, ItemDisplays>>,
    pub group: Option<Res<'w, GroupRoster>>,
    pub talents: Option<Res<'w, Talents>>,
    pub player: Option<Res<'w, Player>>,
    pub map: Option<Res<'w, CurrentMap>>,
    pub loot: Option<Res<'w, LootConfig>>,
    pub loot_state: Option<Res<'w, LootState>>,
    pub merchant: Option<Res<'w, MerchantOpen>>,
    pub trainer: Option<Res<'w, TrainerOpen>>,
    pub gossip: Option<Res<'w, GossipState>>,
    pub bank: Option<Res<'w, BankOpen>>,
    pub tradeskill: Option<Res<'w, TradeSkillOpen>>,
    pub craft: Option<Res<'w, CraftOpen>>,
    pub cvars: Option<Res<'w, Cvars>>,
    pub farm: Res<'w, NativeFarm>,
    pub log: Res<'w, NativeLog>,
    pub ach: Res<'w, AchievementUiState>,
    pub dungeon: Res<'w, DungeonProgressSnap>,
    pub ach_toast: Res<'w, NativeAchToast>,
    pub world_map: Option<Res<'w, WorldMapCatalog>>,
    pub world_map_data: Option<Res<'w, WorldMapUiData>>,
    pub aura_cache: Option<Res<'w, PlayerAuraCache>>,
    pub cooldowns: Option<Res<'w, Cooldowns>>,
    pub action_memory: Option<Res<'w, ActionStateMemory>>,
    pub skill_lines: Option<Res<'w, SkillLines>>,
    pub spell_mods: Option<Res<'w, SpellModifiers>>,
    pub targeting: CastTargeting<'w, 's>,
    pub death_net: Option<Res<'w, DeathNet>>,
    pub death_latches: Option<Res<'w, DeathLatches>>,
    pub group_state: Option<Res<'w, GroupState>>,
    pub pending_equips: Option<Res<'w, PendingEquips>>,
    pub pending_use: Option<Res<'w, PendingBindOnUse>>,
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
        minimap_rect: Some(soloroth_ui::quad::Rect::new(w - 160.0, 16.0, 140.0, 140.0)),
        clock: local_clock(),
        log: src
            .log
            .0
            .iter()
            .cloned()
            .map(|text| LogLine { text })
            .collect(),
        options: options_snap(src),
        farm: farm_snap(src),
        achievements: ach_snap(src),
        dungeon: dungeon_snap(src),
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
    }
    fill_world_map(&mut snap, src, map_continent);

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
            snap.player.auras = display_auras(crate::ui_aura::native_player_aura_snaps(cache, spells));
        }
        snap.gold = store.0.player_money().unwrap_or(0);
        snap.xp = store.0.player_xp().unwrap_or(0) as f32;
        snap.xp_max = store.0.player_next_level_xp().unwrap_or(0) as f32;

        fill_bags(&mut snap, src, store);
        fill_equipment(&mut snap, src, store);
        fill_char_stats(&mut snap, store);
        fill_talents(&mut snap, src, store, talent_tab);
        if src.bank.as_ref().is_some_and(|b| b.is_open()) {
            fill_bank(&mut snap, src, store);
        }
        fill_craft(&mut snap, src, store);
        fill_skills(&mut snap, src, store);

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
            snap.party.push(u);
        }
    }

    if let Ok(cast) = src.me_cast.single() {
        let name = src
            .spells
            .as_ref()
            .and_then(|s| s.catalog.get(cast.spell_id))
            .map(|d| d.name.clone())
            .unwrap_or_else(|| format!("#{}", cast.spell_id));
        snap.cast_name = Some(name);
        snap.cast_frac = cast.until.map_or(0.5, |until| {
            let left = until.saturating_duration_since(Instant::now());
            let ms = left.as_millis() as f32;
            (1.0 - (ms / 3000.0).clamp(0.0, 1.0)).clamp(0.0, 1.0)
        });
    }

    snap.actions = (0..12u8)
        .map(|slot| action_face(src, slot, me_store))
        .collect();

    if let (Some(actions), Some(spells)) = (src.actions.as_ref(), src.spells.as_ref()) {
        snap.spells = actions
            .spells
            .iter()
            .filter_map(|&id| {
                let d = spells.catalog.get(id)?;
                Some(ItemRow {
                    name: if let Some(rank) = &d.rank {
                        format!("{} ({})", d.name, rank)
                    } else {
                        d.name.clone()
                    },
                    icon: d.icon.clone(),
                    price: 0,
                    spell_id: id,
                    detail: spell_detail(d),
                })
            })
            .take(64)
            .collect();
        snap.companion_known = actions.spells.iter().copied().collect();
    }

    fill_npc_panels(&mut snap, src);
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
    snap.map_continents = catalog.0.iter().map(|c| c.name.clone()).collect();
    let ci = map_continent.min(catalog.0.len().saturating_sub(1));
    let Some(cont) = catalog.0.get(ci) else {
        return;
    };
    snap.map_continent_file = cont.map_file.clone();
    snap.map_continent_rect = cont.loc_rect;
    let map_id = src
        .world_map_data
        .as_ref()
        .and_then(|d| d.continent_map_id(ci))
        .unwrap_or(snap.map_id);
    snap.map_zones = cont
        .zones
        .iter()
        .map(|z| {
            let (l, r, t, b) = z.loc_rect;
            MapZoneSnap {
                name: z.name.clone(),
                map_id,
                x: (l + r) * 0.5,
                y: (t + b) * 0.5,
                loc_rect: z.loc_rect,
                map_file: z.map_file.clone(),
            }
        })
        .collect();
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

fn fill_npc_panels(snap: &mut Snapshot, src: &SnapSources) {
    if let (Some(loot), Some(items)) = (src.loot_state.as_ref(), src.items.as_ref()) {
        if loot.source().is_some() {
            snap.loot = loot
                .native_rows(items, src.icons.as_deref())
                .into_iter()
                .map(|row| ItemRow {
                    name: row.name,
                    icon: row.icon,
                    price: 0,
                    spell_id: 0,
                    detail: String::new(),
                })
                .collect();
        }
    }

    if let (Some(merchant), Some(items)) = (src.merchant.as_ref(), src.items.as_ref()) {
        if merchant.vendor.is_some() {
            snap.merchant = merchant
                .items
                .iter()
                .filter(|it| it.slot != 0)
                .take(48)
                .map(|it| {
                    let name = items
                        .template(it.entry, 0, Ask::Read)
                        .map(|t| t.name.clone())
                        .unwrap_or_else(|| format!("物品 #{}", it.entry));
                    let icon = src
                        .icons
                        .as_ref()
                        .and_then(|ic| ic.catalog.get(it.display_id))
                        .and_then(|d| d.icon.clone());
                    ItemRow {
                        name,
                        icon,
                        price: it.price,
                        spell_id: it.entry,
                        detail: String::new(),
                    }
                })
                .collect();
        }
    }

    if let Some(trainer) = src.trainer.as_ref() {
        if trainer.trainer.is_some() {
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
                    let icon = src
                        .spells
                        .as_ref()
                        .and_then(|s| s.catalog.get(svc.spell))
                        .and_then(|d| d.icon.clone());
                    ItemRow {
                        name,
                        icon,
                        price: svc.cost,
                        spell_id: svc.spell,
                        detail: String::new(),
                    }
                })
                .collect();
        }
    }

    if let Some(gossip) = src.gossip.as_ref() {
        if gossip.npc.is_some() && !gossip.text_pending() {
            let menu = crate::ui_gossip::menu(gossip);
            snap.gossip_text = menu.greeting;
            snap.gossip = menu.options.into_iter().map(|o| o.label).collect();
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
            let body = match death_net.map(|n| &n.release) {
                Some(ReleaseTimer::Off) => {
                    "释放灵魂将在你最近的墓地复活。你的护甲和任何未与你的灵魂绑定的物品将会受到损伤，并且你将以虚弱的灵魂复活。".to_string()
                }
                _ => {
                    "释放灵魂将在你最近的墓地复活。你的护甲和任何未与你的灵魂绑定的物品将会受到损伤，并且你将以虚弱的灵魂复活。\n\n（释放按钮在冷却结束后可用。）".to_string()
                }
            };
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
            });
            return;
        }
    }

    if let Some(offer) = death_net.and_then(|n| n.resurrect.as_ref()) {
        let mut body = format!("{}想要使你复活。", offer.name);
        if offer.sickness {
            body.push_str("\n接受复活会受到虚弱之魂的诅咒。");
        }
        snap.modal = Some(ConfirmDialogSnap {
            kind: ConfirmKind::DeathResurrect,
            title: "复活".into(),
            body,
            ok: "接受".into(),
            cancel: Some("拒绝".into()),
            alt: None,
            icon: None,
        });
        return;
    }

    if let (Some(store), Some(lat)) = (me, latches) {
        if store.0.player_is_ghost() && lat.corpse_in_range() {
            snap.modal = Some(ConfirmDialogSnap {
                kind: ConfirmKind::DeathRecover,
                title: "尸体".into(),
                body: "现在你可以在附近复活你的尸体。".into(),
                ok: "复活".into(),
                cancel: Some("取消".into()),
                alt: None,
                icon: None,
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
                body: "灵魂医者可以复活你，但你必须承受经验的损失。".into(),
                ok: "接受".into(),
                cancel: Some("取消".into()),
                alt: None,
                icon: None,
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
        });
        return;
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
        });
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
        });
    }
    snap.inspect = Some(InspectSnap {
        name: snap.target.name.clone(),
        level: snap.target.level,
        class_name,
        guid: snap.target.guid,
        equipment,
    });
}

fn options_snap(src: &SnapSources) -> OptionsSnap {
    let mut o = OptionsSnap::default();
    if let Some(loot) = src.loot.as_ref() {
        o.autoloot = loot.auto_loot;
        o.loot_spam = loot.show_loot_spam;
    }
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
        o.combat_damage = cvars.get("CombatDamage").is_some_and(|s| s != "0");
        o.player_guild_name = cvars.get("UnitNamePlayerGuild").is_some_and(|s| s != "0");
    }
    o
}

const EQUIP_LABELS: [&str; 19] = [
    "头", "颈", "肩", "衬衣", "胸", "腰", "腿", "脚", "腕", "手", "戒1", "戒2", "饰1", "饰2",
    "背", "主手", "副手", "远程", "战袍",
];

fn fill_bank(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore) {
    let mut slots = Vec::with_capacity(24);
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
    snap.bank = slots;
}

fn fill_craft(snap: &mut Snapshot, src: &SnapSources, _store: &ObjectStore) {
    let line = src
        .tradeskill
        .as_ref()
        .and_then(|t| t.line)
        .or_else(|| src.craft.as_ref().and_then(|c| c.line));
    let Some(line) = line else {
        return;
    };
    let Some(spells) = src.spells.as_ref() else {
        return;
    };
    let Some(actions) = src.actions.as_ref() else {
        return;
    };
    snap.craft_title = format!("专业 #{line}");
    snap.craft = actions
        .profession_order
        .iter()
        .filter_map(|&sid| {
            let d = spells.catalog.get(sid)?;
            Some(CraftRow {
                name: d.name.clone(),
                icon: d.icon.clone(),
                spell_id: sid,
                available: true,
                reagents: format_reagents(d, src.items.as_deref()),
            })
        })
        .take(48)
        .collect();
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
        });
    }
    snap.equipment = out;
}

fn fill_char_stats(snap: &mut Snapshot, store: &ObjectStore) {
    let s = crate::ui_char::unit_combat_stats(store);
    snap.char_stats = CharStatsSnap {
        strength: s.stats[0],
        agility: s.stats[1],
        stamina: s.stats[2],
        intellect: s.stats[3],
        spirit: s.stats[4],
        armor: s.resistances[0],
    };
}

fn fill_bags(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore) {
    let mut used = 0u32;
    let mut max = 0u32;
    let mut pages = Vec::new();

    // Backpack (32).
    let mut pack = Vec::with_capacity(32);
    for i in 0..32u8 {
        let (wire_bag, wire_slot) = wire_pos(0, u32::from(i) + 1).unwrap_or((BAG_PLAYER_INVENTORY, 23));
        let slot = item_slot(src, store.0.player_pack_slot(i).unwrap_or(0), wire_bag, wire_slot);
        if !slot.empty {
            used += 1;
        }
        max += 1;
        pack.push(slot);
    }
    pages.push(BagPage {
        title: "背包".into(),
        icon: Some("Interface\\Icons\\INV_Misc_Bag_08".into()),
        slots: pack.clone(),
    });
    snap.bag = pack;

    // Equipped bags inv 19–22 → Lua bags 1–4.
    for bag_i in 0..4u8 {
        let bag_guid = store.0.player_inv_slot(19 + bag_i).unwrap_or(0);
        if bag_guid == 0 {
            continue;
        }
        let bag_store = src.objects.store(bag_guid);
        let n = bag_store
            .and_then(|s| s.0.container_num_slots())
            .unwrap_or(0)
            .min(36) as u8;
        let icon = bag_store.and_then(|s| {
            let entry = s.0.object_entry()?;
            let t = src.items.as_ref()?.template(entry, bag_guid, Ask::Read)?;
            item_icon(src.icons.as_deref(), t.display_info_id)
        });
        let mut slots = Vec::with_capacity(n as usize);
        for i in 0..n {
            let guid = bag_store
                .and_then(|s| s.0.container_slot(i))
                .unwrap_or(0);
            let wire_bag = SLOT_BAG_FIRST + bag_i;
            let slot = item_slot(src, guid, wire_bag, i);
            if !slot.empty {
                used += 1;
            }
            max += 1;
            slots.push(slot);
        }
        pages.push(BagPage {
            title: format!("包{}", bag_i + 1),
            icon,
            slots,
        });
    }

    snap.bag_pages = pages;
    snap.bag_used = used;
    snap.bag_max = max;
    snap.bag_free = max.saturating_sub(used);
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
    let (name, icon, class, quality) = item
        .and_then(|s| {
            let entry = s.0.object_entry()?;
            let t = src.items.as_ref()?.template(entry, guid, Ask::Read)?;
            let icon = item_icon(src.icons.as_deref(), t.display_info_id)
                .or_else(|| Some(MISSING_ITEM_ICON.to_string()));
            Some((t.name.clone(), icon, t.class as u8, t.quality as u8))
        })
        .unwrap_or_else(|| (String::new(), Some(MISSING_ITEM_ICON.to_string()), 0, 0));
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
    }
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
            ActionSlot {
                icon,
                name: spell_def.map(|d| d.name.clone()).unwrap_or_default(),
                usable,
                oom,
                in_range,
                cooldown: cd,
                pressed: false,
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
            ActionSlot {
                icon,
                name,
                usable,
                oom,
                in_range: None,
                cooldown: cd,
                pressed: false,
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
        guid,
        select_token: String::new(),
        auras: vec![],
    }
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

fn spell_detail(d: &SpellDisplay) -> String {
    d.description.clone().unwrap_or_default()
}

/// Multi-line item tip from the live template (no Lua tooltip builder).
pub(super) fn rich_item_tooltip(t: &benilla_protocol::messages::ItemInfo) -> String {
    let mut lines = Vec::new();
    let qname = match t.quality {
        0 => format!("[粗糙] {}", t.name),
        2 => format!("[优秀] {}", t.name),
        3 => format!("[精良] {}", t.name),
        4 => format!("[史诗] {}", t.name),
        5 => format!("[传说] {}", t.name),
        _ => t.name.clone(),
    };
    lines.push(qname);
    match t.bonding {
        1 => lines.push("拾取后绑定".into()),
        2 => lines.push("装备后绑定".into()),
        3 => lines.push("使用后绑定".into()),
        4 | 5 => lines.push("任务物品".into()),
        _ => {}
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
        let label = match ty {
            0 => "法力",
            1 => "生命",
            3 => "敏捷",
            4 => "力量",
            5 => "智力",
            6 => "精神",
            7 => "耐力",
            _ => continue,
        };
        let sign = if val > 0 { "+" } else { "" };
        lines.push(format!("{sign}{val} {label}"));
    }
    for (i, &r) in t.resistances.iter().enumerate() {
        if r == 0 {
            continue;
        }
        let name = ["神圣", "火焰", "自然", "冰霜", "暗影", "奥术"]
            .get(i)
            .copied()
            .unwrap_or("抗性");
        let sign = if r > 0 { "+" } else { "" };
        lines.push(format!("{sign}{r} {name}抗性"));
    }
    if t.block > 0 {
        lines.push(format!("格挡 {}", t.block));
    }
    if t.required_level > 1 {
        lines.push(format!("需要等级 {}", t.required_level));
    }
    if t.max_durability > 0 {
        lines.push(format!("耐久度 {}/{}", t.max_durability, t.max_durability));
    }
    if !t.description.is_empty() {
        lines.push(t.description.clone());
    }
    if t.sell_price > 0 {
        let g = t.sell_price / 10000;
        let s = (t.sell_price / 100) % 100;
        let c = t.sell_price % 100;
        if g > 0 {
            lines.push(format!("售价 {g}金{s}银{c}铜"));
        } else if s > 0 {
            lines.push(format!("售价 {s}银{c}铜"));
        } else {
            lines.push(format!("售价 {c}铜"));
        }
    }
    lines.join("\n")
}

fn format_reagents(d: &SpellDisplay, items: Option<&Items>) -> String {
    d.reagents
        .iter()
        .filter(|(entry, count)| *entry != 0 && *count != 0)
        .filter_map(|(entry, count)| {
            let name = items
                .and_then(|it| it.template(*entry, 0, Ask::Read))
                .map(|t| t.name.clone())
                .unwrap_or_else(|| format!("#{entry}"));
            Some(format!("{name}×{count}"))
        })
        .collect::<Vec<_>>()
        .join("，")
}

fn display_auras(auras: Vec<AuraSnap>) -> Vec<AuraSnap> {
    let mut helpful: Vec<_> = auras.iter().filter(|a| a.helpful).cloned().collect();
    let mut harmful: Vec<_> = auras.iter().filter(|a| !a.helpful).cloned().collect();
    helpful.truncate(8);
    harmful.truncate(8usize.saturating_sub(helpful.len()));
    helpful.into_iter().chain(harmful).take(8).collect()
}

fn fill_skills(snap: &mut Snapshot, src: &SnapSources, store: &ObjectStore) {
    let Some(lines) = src.skill_lines.as_ref() else {
        return;
    };
    let race = store.0.unit_race().unwrap_or(1);
    let class = store.0.unit_class().unwrap_or(1);
    let level = store.0.unit_level().unwrap_or(1);
    let mut out = Vec::new();
    for i in 0..PLAYER_SKILL_SLOTS {
        let Some(slot) = store.0.player_skill(i) else {
            continue;
        };
        let Some(row) = crate::ui_char::skills_row(&slot, &lines.catalog, race, class, level) else {
            continue;
        };
        out.push(SkillSnap {
            name: row.name,
            value: row.value as i32,
            max: row.max as i32,
            category: row.category_name,
        });
    }
    snap.skills = out;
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
    const PREFIX: [&str; 8] = ["", "", "优秀", "精良", "史诗", "传说", "神器", "传家宝"];
    let p = PREFIX.get(quality as usize).copied().unwrap_or("");
    if p.is_empty() {
        name.to_string()
    } else {
        format!("|cQ{quality}{name}")
    }
}
