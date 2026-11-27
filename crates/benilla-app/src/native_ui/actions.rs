//! Route [`soloroth_ui::input::Action`] into game commands.

use bevy::prelude::*;
use benilla_protocol::messages::ACTION_KIND_SPELL;
use benilla_ui::script::SelectionRequest;
use soloroth_ui::input::Action;
use soloroth_ui::product::{self, hit as phit};
use soloroth_ui::quad::HitId;
use soloroth_ui::snapshot::{BagSlot, ConfirmKind, Snapshot};

use crate::cvars::Cvars;
use crate::spell::ScriptCast;
use crate::target::ScriptSelect;
use crate::ui_action::ActionBarSteps;
use crate::glue_session::roster::{send_pick, IntroEyes, Roster};
use crate::net::{CharPick, CharRequest, ChatKind, ClientCommand, NetCommands};
use crate::ui_bank::BankOpen;
use crate::ui_gossip::GossipState;
use crate::ui_loot::{LootConfig, LootState, NativeLootTake};
use crate::ui_merchant::MerchantOpen;
use crate::ui_trainer::TrainerOpen;

use super::{
    NativeAuraIds, NativeBagSlots, NativeBagSortReq, NativeBagUse, NativeBagUses, NativeBarPresses,
    NativeCraftIds, NativeFarm, NativeLog, NativeMapZones, NativeNpcCloseReq,
    NativePlayerPos, NativeSpellIds, NativeTalentIds, NativeTeleBack,
};

/// Apply one host action; returns whether the app should quit.
pub(super) fn apply(
    action: Action,
    selected: usize,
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
    action_bar: Option<&mut ActionBarSteps>,
    frame_snap: Option<&Snapshot>,
    script: Option<&mut benilla_ui::script::UiScript>,
    items: Option<&crate::items::Items>,
    party: Option<&mut crate::ui_party::GroupState>,
    death_net: Option<&mut crate::death::DeathNet>,
    pending_use: Option<&mut crate::ui_bind_confirm::PendingBindOnUse>,
) -> bool {
    match action {
        Action::Quit | Action::GlueBack => return true,
        Action::Logout => {
            if let Some(c) = commands {
                let _ = c.0.send(ClientCommand::Logout);
            }
        }
        Action::GlueEnter => {
            if let (Some(roster), Some(pick)) = (roster, pick) {
                let Some((guid, name)) = roster
                    .chars
                    .get(selected)
                    .map(|c| (c.guid, c.name.clone()))
                else {
                    return false;
                };
                send_pick(roster, pick, guid, eyes);
                log.push(format!("进入世界：{name}"));
            }
        }
        Action::GlueDelete => {
            if let (Some(roster), Some(pick)) = (roster, pick) {
                let Some((guid, name)) = roster
                    .chars
                    .get(selected)
                    .map(|c| (c.guid, c.name.clone()))
                else {
                    return false;
                };
                let _ = pick.0.send(CharRequest::Delete(guid));
                log.push(format!("删除角色：{name}"));
            }
        }
        Action::GlueSelect(i) => {
            log.push(format!("选择角色 #{}", i + 1));
        }
        Action::GlueCreate => {
            log.push("创建角色：选择种族 / 职业并输入名字".into());
        }
        Action::GlueCreateOk => {
            // Filled by host wrapper that has create catalog + name from UiState.
        }
        Action::ActionButton(i) => {
            bar.0.push(i);
        }
        // Panels already toggled in soloroth-ui::input::click.
        Action::OpenDungeon => {
            say(commands, log, ".dungeon progress");
        }
        Action::OpenAchievements => {
            say(commands, log, ".achievement sync");
        }
        Action::OpenBots
        | Action::OpenFarm
        | Action::OpenTeleport
        | Action::OpenItems
        | Action::OpenCompanions
        | Action::OpenGm
        | Action::OpenOptions
        | Action::OpenKeybind
        | Action::ToggleBags
        | Action::ToggleSpellbook
        | Action::ToggleCharacter
        | Action::ToggleTalents
        | Action::ToggleMap
        | Action::ToggleEsc
        | Action::BagPage(_)
        | Action::TalentTab(_)
        | Action::ListPrev
        | Action::ListNext
        | Action::CompanionTabPet
        | Action::CompanionTabMount
        | Action::DungeonProgressToggle => {}
        Action::ClosePanel => {}
        Action::CloseNpc => {
            queue_npc_closes(npc_close, loot_state.as_deref(), merchant, trainer, gossip, bank);
        }
        Action::BankSlot(i) => {
            if let Some(c) = commands {
                let wire_slot = 39 + i as u8;
                let _ = c.0.send(ClientCommand::AutoStoreBankItem {
                    bag: 255,
                    slot: wire_slot,
                });
                log.push("取出银行物品".into());
            }
        }
        Action::Craft(i) => {
            if let Some(&spell_id) = craft_ids.0.get(i as usize) {
                if spell_id != 0 {
                    if let Some(cast) = script_cast {
                        crate::ui_tradeskill::do_trade_skill(cast, spell_id, 1);
                        log.push(format!("制造法术 #{spell_id}"));
                    }
                }
            }
        }
        Action::CraftAll(i) => {
            if let Some(&spell_id) = craft_ids.0.get(i as usize) {
                if spell_id != 0 {
                    let count = 999;
                    if let Some(cast) = script_cast {
                        crate::ui_tradeskill::do_trade_skill(cast, spell_id, count);
                        log.push(format!("批量制造 #{spell_id} ×{count}"));
                    }
                }
            }
        }
        Action::BankSort => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                let mut indexed: Vec<(usize, &soloroth_ui::snapshot::BagSlot)> = snap
                    .bank
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| !s.empty)
                    .collect();
                if indexed.len() < 2 {
                    log.push("银行无需整理".into());
                } else {
                    indexed.sort_by(|a, b| {
                        a.1.class
                            .cmp(&b.1.class)
                            .then(b.1.quality.cmp(&a.1.quality))
                            .then(a.1.name.cmp(&b.1.name))
                    });
                    let mut slots_sorted: Vec<u8> =
                        indexed.iter().map(|(_, s)| s.wire_slot).collect();
                    slots_sorted.sort_unstable();
                    let mut desired: Vec<(u8, u64)> = indexed
                        .iter()
                        .map(|(_, s)| (s.wire_slot, s.guid))
                        .collect();
                    for (i, &dst_slot) in slots_sorted.iter().enumerate() {
                        let want_guid = indexed[i].1.guid;
                        let Some(cur_i) = desired.iter().position(|&(_, g)| g == want_guid) else {
                            continue;
                        };
                        let src_slot = desired[cur_i].0;
                        if src_slot == dst_slot {
                            continue;
                        }
                        let _ = c.0.send(ClientCommand::SwapInvItem { src_slot, dst_slot });
                        if let Some(other) = desired.iter().position(|&(s, _)| s == dst_slot) {
                            desired.swap(cur_i, other);
                        } else {
                            desired[cur_i].0 = dst_slot;
                        }
                    }
                    log.push(format!("已整理银行 {} 格", indexed.len()));
                }
            }
        }
        Action::Unequip(slot) => {
            if let Some(c) = commands {
                let _ = c.0.send(ClientCommand::AutoStoreBagItem {
                    src_bag: 255,
                    src_slot: slot,
                    dst_bag: 255,
                });
                log.push(format!("卸下装备槽 {slot}"));
            }
        }
        Action::PlaceSpellOnBar { spell_id } => {
            let Some(bar) = action_bar else {
                return false;
            };
            // ActionBarSteps already holds ActionSlots; avoid a second Res (B0002).
            let empty = (0..12u8).find(|s| {
                bar.button(u32::from(*s) + 1)
                    .map(|b| b.action == 0)
                    .unwrap_or(true)
            });
            let Some(slot) = empty else {
                log.push("动作条已满".into());
                return false;
            };
            let packed = (u32::from(ACTION_KIND_SPELL) << 24) | spell_id;
            bar.set(u32::from(slot) + 1, packed);
            log.push(format!("放置法术 #{spell_id}"));
        }
        Action::KeybindSet { command, key } => {
            if let Some(script) = script {
                let set = script.current_binding_set();
                let lua = format!(r#"SetBinding("{key}", "{command}") SaveBindings({set})"#);
                if let Err(e) = script.run(&lua) {
                    log.push(format!("绑定失败：{e}"));
                } else {
                    log.push(format!("{command} ← {key}"));
                }
            }
        }
        Action::KeybindClear { command } => {
            if let Some(script) = script {
                let keys: Vec<String> = script
                    .keybind_snapshot()
                    .into_iter()
                    .filter(|(cmd, _)| cmd.eq_ignore_ascii_case(&command))
                    .flat_map(|(_, ks)| ks)
                    .collect();
                for key in keys {
                    let _ = script.run(&format!(r#"SetBinding("{key}", nil)"#));
                }
                let set = script.current_binding_set();
                let _ = script.run(&format!("SaveBindings({set})"));
                log.push(format!("清除 {command}"));
            }
        }
        Action::CancelAura(idx) => {
            let Some(spell_id) = aura_ids.0.get(idx as usize).and_then(|id| *id) else {
                return false;
            };
            if let Some(c) = commands {
                let _ = c.0.send(ClientCommand::CancelAura { spell_id });
                log.push(format!("取消增益 #{spell_id}"));
            }
        }
        Action::SelectUnit { token } => {
            if let Some(select) = script_select {
                let _ = select.select(SelectionRequest::Unit(token));
            }
        }
        Action::BagSwap {
            from_page,
            from_index,
            to_page,
            to_index,
        } => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                if let (Some(src), Some(dst)) = (
                    bag_slot_at(snap, from_page, from_index),
                    bag_slot_at(snap, to_page, to_index),
                ) {
                    let _ = c.0.send(ClientCommand::SwapItem {
                        src_bag: src.wire_bag,
                        src_slot: src.wire_slot,
                        dst_bag: dst.wire_bag,
                        dst_slot: dst.wire_slot,
                    });
                }
            }
        }
        Action::BagPlace { page, index } => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                if let Some(dst) = bag_slot_at(snap, page, index) {
                    let _ = c.0.send(ClientCommand::AutoStoreBagItem {
                        src_bag: 255,
                        src_slot: 0,
                        dst_bag: dst.wire_bag,
                    });
                }
            }
        }
        Action::BagSplit { page, index } => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                if let Some(src) = bag_slot_at(snap, page, index) {
                    let _ = c.0.send(ClientCommand::SplitItem {
                        src_bag: src.wire_bag,
                        src_slot: src.wire_slot,
                        dst_bag: src.wire_bag,
                        dst_slot: 0xFF,
                        count: 1,
                    });
                }
            }
        }
        Action::ToggleCombatDamage => {
            if let Some(cvars) = cvars {
                let on = !cvars.get("CombatDamage").is_some_and(|s| s != "0");
                let _ = cvars.set("CombatDamage", if on { "1" } else { "0" });
                log.push(if on {
                    "战斗伤害数字：开".into()
                } else {
                    "战斗伤害数字：关".into()
                });
            }
        }
        Action::TogglePlayerGuildName => {
            if let Some(cvars) = cvars {
                let on = !cvars.get("UnitNamePlayerGuild").is_some_and(|s| s != "0");
                let _ = cvars.set("UnitNamePlayerGuild", if on { "1" } else { "0" });
                log.push(if on {
                    "显示公会名：开".into()
                } else {
                    "显示公会名：关".into()
                });
            }
        }
        Action::SoundDelta(d) => bump_volume(cvars, log, "SoundVolume", "音效", d),
        Action::BagSort => {
            bag_sort.0 = true;
            log.push("整理背包…".into());
        }
        Action::BagSlot(i) => {
            if let Some(slot) = bags.0.get(i as usize) {
                if slot.empty || slot.guid == 0 {
                    return false;
                }
                // Drain through `ScriptItemUse::use_wire_slot` (equip / use / open / read).
                bag_uses.0.push(NativeBagUse {
                    bag_index: slot.wire_bag,
                    slot: slot.wire_slot,
                    guid: slot.guid,
                    name: slot.name.clone(),
                });
            }
        }
        Action::LearnTalent(i) => {
            if let Some(&(talent_id, rank, learnable)) = talents.0.get(i as usize) {
                if !learnable {
                    return false;
                }
                if let Some(c) = commands {
                    let _ = c.0.send(ClientCommand::LearnTalent { talent_id, rank });
                }
                log.push(format!("学习天赋 #{talent_id}"));
            }
        }
        Action::ToggleAutoloot => {
            if let Some(loot) = loot {
                loot.auto_loot = !loot.auto_loot;
                let on = loot.auto_loot;
                if let Some(cvars) = cvars {
                    let _ = cvars.set("autoLootDefault", if on { "1" } else { "0" });
                }
                say(
                    commands,
                    log,
                    if on {
                        ".solo autoloot on"
                    } else {
                        ".solo autoloot off"
                    },
                );
            }
        }
        Action::ToggleLootSpam => {
            if let Some(loot) = loot {
                loot.show_loot_spam = !loot.show_loot_spam;
                log.push(if loot.show_loot_spam {
                    "详细拾取：开".into()
                } else {
                    "详细拾取：关".into()
                });
            }
        }
        Action::VolumeDelta(d) => bump_volume(cvars, log, "MasterVolume", "主音量", d),
        Action::MusicDelta(d) => bump_volume(cvars, log, "MusicVolume", "音乐", d),
        Action::Loot(i) => {
            if let (Some(loot_state), Some(c)) = (loot_state, commands) {
                match loot_state.native_take(i) {
                    Some(NativeLootTake::Money) => {
                        let _ = c.0.send(ClientCommand::LootMoney);
                        log.push("拾取金钱".into());
                    }
                    Some(NativeLootTake::Item {
                        wire_slot,
                        item_id,
                        display_row,
                    }) => {
                        let needs_bind = items
                            .is_some_and(|it| crate::ui_loot::bind_confirm_required(it, item_id));
                        if needs_bind {
                            loot_state.arm_pending_bind_confirm(display_row);
                            log.push("拾取需确认绑定".into());
                        } else {
                            let _ = c.0.send(ClientCommand::AutostoreLootItem { slot: wire_slot });
                            log.push("拾取物品".into());
                        }
                    }
                    None => {}
                }
            }
        }
        Action::ModalAccept => {
            apply_modal(
                true,
                false,
                frame_snap,
                loot_state,
                commands,
                script,
                party,
                death_net,
                pending_use,
                log,
            );
        }
        Action::ModalDecline => {
            apply_modal(
                false,
                false,
                frame_snap,
                loot_state,
                commands,
                script,
                party,
                death_net,
                pending_use,
                log,
            );
        }
        Action::ModalAlt => {
            apply_modal(
                false,
                true,
                frame_snap,
                loot_state,
                commands,
                script,
                party,
                death_net,
                pending_use,
                log,
            );
        }
        Action::OpenInspect => {
            if let (Some(snap), Some(c)) = (frame_snap, commands) {
                if let Some(ins) = snap.inspect.as_ref() {
                    if ins.guid != 0 {
                        let _ = c.0.send(ClientCommand::Inspect { target: ins.guid });
                        log.push(format!("观察：{}", ins.name));
                    }
                } else if snap.target.exists && snap.target.guid != 0 {
                    let _ = c.0.send(ClientCommand::Inspect {
                        target: snap.target.guid,
                    });
                    log.push(format!("观察：{}", snap.target.name));
                }
            }
        }
        Action::SkillsPrev | Action::SkillsNext => {}
        Action::Merchant(i) => {
            if let (Some(merchant), Some(c)) = (merchant, commands) {
                let Some(vendor) = merchant.vendor else {
                    return false;
                };
                let Some(item) = merchant
                    .items
                    .iter()
                    .filter(|it| it.slot != 0)
                    .nth(i as usize)
                else {
                    return false;
                };
                let _ = c.0.send(ClientCommand::BuyItem {
                    vendor,
                    entry: item.entry,
                    count: 1,
                });
                log.push(format!("购买 #{}", item.entry));
            }
        }
        Action::Trainer(i) => {
            if let (Some(trainer), Some(c)) = (trainer, commands) {
                let Some(guid) = trainer.trainer else {
                    return false;
                };
                let Some(svc) = trainer.services.get(i as usize) else {
                    return false;
                };
                let _ = c.0.send(ClientCommand::TrainerBuySpell {
                    trainer: guid,
                    spell_id: svc.spell,
                });
                log.push(format!("学习技能 #{}", svc.spell));
            }
        }
        Action::Gossip(i) => {
            if let (Some(gossip), Some(c)) = (gossip, commands) {
                let Some(npc) = gossip.npc else {
                    return false;
                };
                let Some(opt) = gossip
                    .options
                    .iter()
                    .filter(|o| (o.index as i32) >= 0)
                    .nth(i as usize)
                else {
                    return false;
                };
                let _ = c.0.send(ClientCommand::GossipSelectOption {
                    guid: npc,
                    option: opt.index,
                    code: None,
                });
                log.push(opt.message.clone());
            }
        }
        Action::FarmStop => {
            farm.stop();
            say(commands, log, ".solo stop");
        }
        Action::Teleport { name } => {
            remember_pos(tele_back, player_pos);
            say(commands, log, &format!(".tele {name}"));
        }
        Action::TeleportGo { map, x, y, z } => {
            let map = if map == u32::MAX {
                player_pos.map
            } else {
                map
            };
            remember_pos(tele_back, player_pos);
            say(commands, log, &format!(".go xyz {x} {y} {z} {map}"));
        }
        Action::TeleportBack => {
            if let Some((map, x, y, z)) = tele_back.pos {
                say(commands, log, &format!(".go xyz {x} {y} {z} {map}"));
            } else {
                log.push("没有上次传送位置".into());
            }
        }
        Action::MapZone(_) | Action::MapZoomOut | Action::GlueLookNudge { .. } => {
            // UI-only: zoom / look dials already applied in soloroth-ui::input.
        }
        Action::MapClick { u_milli, v_milli } => {
            let u = f32::from(u_milli) / 1000.0;
            let v = f32::from(v_milli) / 1000.0;
            let (l, r, t, b) = map_zones.click_rect;
            if (l - r).abs() < 1.0 || (t - b).abs() < 1.0 {
                log.push("地图点击：先选大陆 / 区域".into());
            } else {
                // Same UV→world law as stock Alt+click (`zone_world` per axis).
                let wy = l - (l - r) * u;
                let wx = t - (t - b) * v;
                remember_pos(tele_back, player_pos);
                say(
                    commands,
                    log,
                    &format!(".go xy {wx:.2} {wy:.2} {}", map_zones.click_map_id),
                );
            }
        }
        Action::MapHere => {
            remember_pos(tele_back, player_pos);
            say(
                commands,
                log,
                &format!(
                    ".go xyz {} {} {} {}",
                    player_pos.x, player_pos.y, player_pos.z, player_pos.map
                ),
            );
        }
        Action::DungeonResetAll => {
            if let Some(c) = commands {
                let _ = c.0.send(ClientCommand::ResetInstances);
            }
            log.push("重置全部副本".into());
        }
        Action::BotsDismiss => {
            say(commands, log, ".bots dismiss");
        }
        Action::AchCat(_) | Action::BagFilter(_) => {}
        Action::AddItem { entry, count } => {
            say(commands, log, &format!(".additem {entry} {count}"));
        }
        Action::ItemToggleFav { entry } => {
            log.push(format!("收藏物品 #{entry}"));
        }
        Action::FeatCmd(raw) => {
            note_farm_cmd(farm, raw);
            feat(raw, commands, log, spells, script_cast);
        }
        _ => {}
    }
    false
}

fn queue_npc_closes(
    npc_close: &mut NativeNpcCloseReq,
    loot_state: Option<&LootState>,
    merchant: Option<&MerchantOpen>,
    trainer: Option<&TrainerOpen>,
    gossip: Option<&GossipState>,
    bank: Option<&BankOpen>,
) {
    if loot_state.is_some_and(|l| l.source().is_some()) {
        npc_close.loot = true;
    }
    if merchant.is_some_and(|m| m.vendor.is_some()) {
        npc_close.merchant = true;
    }
    if trainer.is_some_and(|t| t.trainer.is_some()) {
        npc_close.trainer = true;
    }
    if gossip.is_some_and(|g| g.npc.is_some()) {
        npc_close.gossip = true;
    }
    if bank.is_some_and(|b| b.is_open()) {
        npc_close.bank = true;
    }
}

fn note_farm_cmd(farm: &mut NativeFarm, raw: u32) {
    if !(phit::FARM.0..phit::FARM.0 + product::FARM_BTNS.len() as u32).contains(&raw) {
        return;
    }
    let i = (raw - phit::FARM.0) as usize;
    let Some(b) = product::FARM_BTNS.get(i) else {
        return;
    };
    if b.cmd.contains("stop") {
        farm.stop();
        return;
    }
    let mode = b
        .cmd
        .strip_prefix(".solo ")
        .unwrap_or("")
        .split_whitespace()
        .next()
        .unwrap_or("");
    if !mode.is_empty() {
        farm.start(mode, 40, 0);
    }
}

fn feat(
    raw: u32,
    commands: Option<&NetCommands>,
    log: &mut NativeLog,
    spells: &NativeSpellIds,
    script_cast: Option<&mut ScriptCast>,
) {
    let id = HitId(raw);
    if (phit::BOTS.0..phit::BOTS.0 + product::BOTS_BTNS.len() as u32).contains(&raw) {
        let i = (raw - phit::BOTS.0) as usize;
        if let Some(b) = product::BOTS_BTNS.get(i) {
            say(commands, log, b.cmd);
        }
        return;
    }
    if (phit::FARM.0..phit::FARM.0 + product::FARM_BTNS.len() as u32).contains(&raw) {
        let i = (raw - phit::FARM.0) as usize;
        if let Some(b) = product::FARM_BTNS.get(i) {
            say(commands, log, b.cmd);
        }
        return;
    }
    if (phit::GM.0..phit::GM.0 + product::GM_BTNS.len() as u32).contains(&raw) {
        let i = (raw - phit::GM.0) as usize;
        if let Some(b) = product::GM_BTNS.get(i) {
            say(commands, log, b.cmd);
        }
        return;
    }
    if (phit::DUNGEON_GO.0..phit::DUNGEON_GO.0 + product::DUNGEONS.len() as u32).contains(&raw) {
        let i = (raw - phit::DUNGEON_GO.0) as usize;
        if let Some(d) = product::DUNGEONS.get(i) {
            say(
                commands,
                log,
                &format!(
                    ".go xyzo {:.1} {:.1} {:.1} {:.2} {}",
                    d.x, d.y, d.z, d.o, d.map
                ),
            );
        }
        return;
    }
    if (phit::DUNGEON_RESET.0..phit::DUNGEON_RESET.0 + product::DUNGEONS.len() as u32).contains(&raw)
    {
        let i = (raw - phit::DUNGEON_RESET.0) as usize;
        if let Some(d) = product::DUNGEONS.get(i) {
            say(commands, log, &format!(".instance reset {}", d.map));
        }
        return;
    }
    if (phit::TELE.0..phit::TELE.0 + product::TELES.len() as u32).contains(&raw) {
        let i = (raw - phit::TELE.0) as usize;
        if let Some(t) = product::TELES.get(i) {
            say(commands, log, &format!(".tele {}", t.name));
        }
        return;
    }
    if (phit::ITEM.0..phit::ITEM.0 + product::ITEMS.len() as u32).contains(&raw) {
        let i = (raw - phit::ITEM.0) as usize;
        if let Some(it) = product::ITEMS.get(i) {
            say(
                commands,
                log,
                &format!(".additem {} {}", it.entry, it.count),
            );
        }
        return;
    }
    if (phit::COMP.0..phit::COMP.0 + product::COMPANIONS.len() as u32).contains(&raw) {
        let i = (raw - phit::COMP.0) as usize;
        if let Some(c) = product::COMPANIONS.get(i) {
            if let Some(cast) = script_cast {
                let ctx = cast.targeting.context();
                cast.ladder.send_spell(c.spell_id, &ctx, false);
                log.push(format!("召唤：{}", c.zh));
            }
        }
        return;
    }
    if id == phit::ACH_SYNC {
        say(commands, log, ".achievement sync");
        return;
    }
    if (phit::SPELL_CAST.0..phit::SPELL_CAST.0 + 128).contains(&raw) {
        let i = (raw - phit::SPELL_CAST.0) as usize;
        if let Some(&spell_id) = spells.0.get(i) {
            if spell_id != 0 {
                if let Some(cast) = script_cast {
                    let ctx = cast.targeting.context();
                    cast.ladder.send_spell(spell_id, &ctx, false);
                }
            }
        }
    }
}

fn bump_volume(cvars: Option<&mut Cvars>, log: &mut NativeLog, key: &str, label: &str, delta: i8) {
    let Some(cvars) = cvars else {
        return;
    };
    let cur = cvars
        .get(key)
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(1.0);
    let next = (cur + f32::from(delta) * 0.1).clamp(0.0, 1.0);
    let _ = cvars.set(key, &format!("{next:.2}"));
    log.push(format!("{label} {:.0}%", next * 100.0));
}

fn remember_pos(tele_back: &mut NativeTeleBack, player_pos: &NativePlayerPos) {
    tele_back.pos = Some((
        player_pos.map,
        player_pos.x,
        player_pos.y,
        player_pos.z,
    ));
}

fn bag_slot_at(snap: &Snapshot, page: usize, index: u32) -> Option<&BagSlot> {
    let i = index as usize;
    let page = page.min(snap.bag_pages.len().saturating_sub(1));
    snap.bag_pages
        .get(page)
        .and_then(|p| p.slots.get(i))
        .or_else(|| snap.bag.get(i))
}

fn say(commands: Option<&NetCommands>, log: &mut NativeLog, text: &str) {
    log.push(text.into());
    if let Some(c) = commands {
        let _ = c.0.send(ClientCommand::Chat {
            kind: ChatKind::Say,
            target: None,
            text: text.to_string(),
            language: None,
        });
    }
}

fn apply_modal(
    accept: bool,
    alt: bool,
    frame_snap: Option<&Snapshot>,
    loot_state: Option<&mut LootState>,
    commands: Option<&NetCommands>,
    script: Option<&mut benilla_ui::script::UiScript>,
    party: Option<&mut crate::ui_party::GroupState>,
    death_net: Option<&mut crate::death::DeathNet>,
    pending_use: Option<&mut crate::ui_bind_confirm::PendingBindOnUse>,
    log: &mut NativeLog,
) {
    let Some(kind) = frame_snap.and_then(|s| s.modal.as_ref().map(|m| m.kind.clone())) else {
        return;
    };
    match kind {
        ConfirmKind::LootBind { row } => {
            if accept {
                if let (Some(loot), Some(c)) = (loot_state, commands) {
                    if let Some(NativeLootTake::Item { wire_slot, .. }) =
                        loot.native_take(row.saturating_sub(1))
                    {
                        let _ = c.0.send(ClientCommand::AutostoreLootItem { slot: wire_slot });
                        loot.clear_pending_bind_confirm();
                        log.push("已确认拾取".into());
                    }
                }
            } else if let Some(loot) = loot_state {
                loot.clear_pending_bind_confirm();
                log.push("取消绑定拾取".into());
            }
        }
        ConfirmKind::EquipBind { index } | ConfirmKind::AutoEquipBind { index } => {
            if let Some(script) = script {
                let chunk = if accept {
                    format!("EquipPendingItem({index})")
                } else {
                    format!("CancelPendingEquip({index})")
                };
                if let Err(e) = script.run(&chunk) {
                    log.push(format!("绑定确认失败：{e}"));
                } else {
                    log.push(if accept {
                        "已确认装备".into()
                    } else {
                        "取消装备".into()
                    });
                }
            }
        }
        ConfirmKind::UseBind => {
            if accept {
                if let Some(script) = script {
                    if let Err(e) = script.run("ConfirmBindOnUse()") {
                        log.push(format!("使用绑定失败：{e}"));
                    } else {
                        log.push("已确认使用".into());
                    }
                }
            } else if let Some(pending) = pending_use {
                pending.0 = None;
                log.push("取消使用绑定".into());
            }
        }
        ConfirmKind::PartyInvite => {
            if let Some(script) = script {
                let chunk = if accept {
                    "AcceptGroup()"
                } else {
                    "DeclineGroup()"
                };
                if let Err(e) = script.run(chunk) {
                    log.push(format!("组队回应失败：{e}"));
                } else {
                    if let Some(party) = party {
                        party.pending_invite = None;
                    }
                    log.push(if accept {
                        "已接受组队".into()
                    } else {
                        "已拒绝组队".into()
                    });
                }
            }
        }
        ConfirmKind::DeathRelease => {
            if let Some(script) = script {
                let chunk = if alt {
                    "UseSoulstone()"
                } else if accept {
                    "RepopMe()"
                } else {
                    return;
                };
                if let Err(e) = script.run(chunk) {
                    log.push(format!("死亡操作失败：{e}"));
                }
            }
        }
        ConfirmKind::DeathResurrect => {
            if let Some(script) = script {
                let chunk = if accept {
                    "AcceptResurrect()"
                } else {
                    "DeclineResurrect()"
                };
                if let Err(e) = script.run(chunk) {
                    log.push(format!("复活回应失败：{e}"));
                } else if !accept {
                    if let Some(dn) = death_net {
                        dn.resurrect = None;
                    }
                }
            }
        }
        ConfirmKind::DeathRecover => {
            if accept {
                if let Some(script) = script {
                    if let Err(e) = script.run("RetrieveCorpse()") {
                        log.push(format!("复活尸体失败：{e}"));
                    }
                }
            }
        }
        ConfirmKind::DeathXpLoss => {
            if accept {
                if let Some(script) = script {
                    if let Err(e) = script.run("AcceptXPLoss()") {
                        log.push(format!("灵魂医者失败：{e}"));
                    }
                }
            }
        }
    }
}
