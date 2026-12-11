//! Route [`soloroth_ui::input::Action`] into game commands.

use bevy::prelude::*;
use benilla_protocol::messages::{ACTION_KIND_ITEM, ACTION_KIND_SPELL};
use soloroth_ui::input::Action;
use soloroth_ui::product::{self, hit as phit};
use soloroth_ui::snapshot::{BagSlot, ConfirmKind, Snapshot};

use crate::cvars::Cvars;
use crate::ui_action::ActionBarSteps;
use crate::glue_session::roster::{send_pick, IntroEyes, Roster};
use crate::net::{CharPick, ChatKind, ClientCommand, NetCommands};
use crate::ui_bank::BankOpen;
use crate::ui_gossip::GossipState;
use crate::ui_loot::{LootConfig, LootState, NativeLootTake};
use super::loot_fx::NativeLootFx;
use crate::ui_merchant::MerchantOpen;
use crate::ui_trainer::TrainerOpen;

use super::{
    NativeAuraIds, NativeBagSlots, NativeBagSortReq, NativeBagUse, NativeBagUses, NativeBarPresses,
    NativeCastReq, NativeCastReqs, NativeClearPartyInvite, NativeCraftIds, NativeFarm, NativeLog,
    NativeFollowReq, NativeInvClicks, NativeMapZones, NativeNewSpellToast, NativeNpcCloseReq,
    NativePlayerPos, NativeSelectReq, NativeSpellIds, NativeTalentIds, NativeTeleBack,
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
    inv_clicks: &mut NativeInvClicks,
    talents: &NativeTalentIds,
    spells: &NativeSpellIds,
    craft_ids: &NativeCraftIds,
    loot_state: Option<&mut LootState>,
    loot_cfg: Option<&mut LootConfig>,
    loot_fx: Option<&mut NativeLootFx>,
    merchant: Option<&MerchantOpen>,
    trainer: Option<&TrainerOpen>,
    gossip: Option<&GossipState>,
    bank: Option<&BankOpen>,
    self_guid: Option<u64>,
    farm: &mut NativeFarm,
    npc_close: &mut NativeNpcCloseReq,
    mut cvars: Option<&mut Cvars>,
    tele_back: &mut NativeTeleBack,
    player_pos: &NativePlayerPos,
    map_zones: &NativeMapZones,
    bag_sort: &mut NativeBagSortReq,
    aura_ids: &NativeAuraIds,
    select_req: &mut NativeSelectReq,
    follow_req: &mut NativeFollowReq,
    cast_reqs: &mut NativeCastReqs,
    clear_party: &mut NativeClearPartyInvite,
    action_bar: Option<&mut ActionBarSteps>,
    frame_snap: Option<&Snapshot>,
    new_spells: &mut NativeNewSpellToast,
    mut script: Option<&mut benilla_ui::script::UiScript>,
    items: Option<&crate::items::Items>,
    death_net: Option<&mut crate::death::DeathNet>,
    death_latches: Option<&mut crate::death::DeathLatches>,
    pending_use: Option<&mut crate::ui_bind_confirm::PendingBindOnUse>,
    pending_enchant: Option<&mut crate::spell::targeting::PendingEnchantConfirm>,
    enchant_req: Option<&mut crate::spell::targeting::NativeEnchantModalReq>,
    binder: Option<&mut crate::ui_binder::BinderState>,
    talent_wipe: Option<&mut crate::ui_talent_wipe::TalentWipeState>,
) -> bool {
    match action {
        Action::Quit | Action::GlueBack => return true,
        Action::Restart => {
            restart_game();
            return true;
        }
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
        // Action::GlueDelete is intercepted in `ActionSinks::apply` (second-confirm modal);
        // accepting it calls `DeleteCharacter`. It never reaches this shared path.
        Action::GlueSelect(i) => {
            if let Some(script) = script.as_deref_mut() {
                let _ = script.run(&format!("SelectCharacter({})", i + 1));
            }
            log.push(format!("选择角色 #{}", i + 1));
        }
        Action::GlueCreate => {
            if let Some(script) = script.as_deref_mut() {
                let _ = script.run(r#"SetGlueScreen("charcreate")"#);
            }
            log.push("创建角色：选择种族 / 职业并输入名字".into());
        }
        Action::GlueCreateCancel => {
            if let Some(script) = script.as_deref_mut() {
                let _ = script.run(r#"SetGlueScreen("charselect")"#);
                let _ = script.run(&format!("SelectCharacter({})", selected + 1));
            }
        }
        Action::GlueCreateOk => {
            // Filled by host wrapper that has create catalog + name from UiState.
        }
        Action::GlueSyncCreate => {
            // Host wrapper syncs dials after apply (needs UiState).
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
        | Action::ToggleSkills
        | Action::ToggleReputation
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
        Action::ToggleTrack { spell_id, active } => {
            if active {
                if let Some(c) = commands {
                    let _ = c.0.send(ClientCommand::CancelAura { spell_id });
                    log.push(format!("关闭追踪 #{spell_id}"));
                }
            } else {
                cast_reqs.0.push(NativeCastReq {
                    spell_id,
                    trade_count: None,
                });
            }
        }
        Action::ToggleBank => {
            if bank.is_some_and(|b| b.is_open()) {
                npc_close.bank = true;
            } else if let (Some(c), Some(guid)) = (commands, self_guid) {
                let _ = c.0.send(ClientCommand::BankerActivate { guid });
                log.push("打开银行".into());
            } else {
                log.push("银行：角色未就绪".into());
            }
        }
        Action::ChatSay { text } => {
            if let Some(server_cmd) =
                handle_autoloot_slash(&text, log, cvars.as_deref_mut(), loot_cfg, loot_fx)
            {
                if let (Some(cmd), Some(c)) = (server_cmd, commands) {
                    let _ = c.0.send(ClientCommand::Chat {
                        kind: ChatKind::Say,
                        target: None,
                        text: cmd,
                        language: None,
                    });
                }
            } else {
                say(commands, log, &text);
            }
        }
        Action::ClosePanel => {}
        Action::CloseNpc(key) => {
            queue_npc_close(npc_close, key);
        }
        Action::BankSlot(i) => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                if let Some(slot) = snap.bank.get(i as usize).filter(|s| !s.empty) {
                    let _ = c.0.send(ClientCommand::AutoStoreBankItem {
                        bag: slot.wire_bag,
                        slot: slot.wire_slot,
                    });
                    log.push("取出银行物品".into());
                }
            }
        }
        Action::BagFacePlace {
            face_wire,
            from_page,
            from_index,
        } => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                if let Some(src) = bag_slot_at(snap, from_page, from_index) {
                    send_bag_to_face(c, src.wire_bag, src.wire_slot, face_wire);
                    log.push("装备背包".into());
                }
            }
        }
        Action::BagFaceUnequip { face_wire } => {
            if let Some(c) = commands {
                let _ = c.0.send(ClientCommand::AutoStoreBagItem {
                    src_bag: 255,
                    src_slot: face_wire,
                    dst_bag: 255,
                });
                log.push("卸下背包".into());
            }
        }
        Action::BagFaceSwap {
            from_wire,
            to_wire,
        } => {
            if let Some(c) = commands {
                let _ = c.0.send(ClientCommand::SwapInvItem {
                    src_slot: from_wire,
                    dst_slot: to_wire,
                });
                log.push("交换背包栏".into());
            }
        }
        Action::BagFaceToSlot {
            face_wire,
            to_page,
            to_index,
        } => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                if let Some(dst) = bag_slot_at(snap, to_page, to_index) {
                    if dst.wire_bag == 255 {
                        let _ = c.0.send(ClientCommand::SwapInvItem {
                            src_slot: face_wire,
                            dst_slot: dst.wire_slot,
                        });
                    } else {
                        let _ = c.0.send(ClientCommand::SwapItem {
                            src_bag: 255,
                            src_slot: face_wire,
                            dst_bag: dst.wire_bag,
                            dst_slot: dst.wire_slot,
                        });
                    }
                    log.push("卸下背包".into());
                }
            }
        }
        Action::BuyBankSlot => {
            if let (Some(c), Some(b)) = (commands, bank) {
                if let Some(guid) = b.banker {
                    let _ = c.0.send(ClientCommand::BuyBankSlot { guid });
                    log.push("购买银行背包栏…".into());
                }
            }
        }
        Action::Craft { index, count } => {
            if let Some(&spell_id) = craft_ids.0.get(index as usize) {
                if spell_id != 0 {
                    let n = count.max(1);
                    cast_reqs.0.push(NativeCastReq {
                        spell_id,
                        trade_count: Some(n),
                    });
                    let name = craft_log_name(frame_snap, items, index, spell_id);
                    log.push(format!("制造 {name} ×{n}"));
                }
            }
        }
        Action::CraftAll { index, count } => {
            if let Some(&spell_id) = craft_ids.0.get(index as usize) {
                if spell_id != 0 {
                    let n = count.max(1);
                    cast_reqs.0.push(NativeCastReq {
                        spell_id,
                        trade_count: Some(n),
                    });
                    let name = craft_log_name(frame_snap, items, index, spell_id);
                    log.push(format!("批量制造 {name} ×{n}"));
                }
            }
        }
        Action::BankSort => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                // Flat list is already vault ‖ bank bags (see fill_bank).
                let filled = snap.bank.iter().filter(|s| !s.empty).count();
                if filled == 0 {
                    log.push("银行无需整理".into());
                } else {
                    let swaps = soloroth_ui::bag_sort::plan_pack_swaps(&snap.bank);
                    if swaps.is_empty() {
                        log.push("银行无需整理".into());
                    } else {
                        for sw in &swaps {
                            if sw.src_bag == 255 && sw.dst_bag == 255 {
                                let _ = c.0.send(ClientCommand::SwapInvItem {
                                    src_slot: sw.src_slot,
                                    dst_slot: sw.dst_slot,
                                });
                            } else {
                                let _ = c.0.send(ClientCommand::SwapItem {
                                    dst_bag: sw.dst_bag,
                                    dst_slot: sw.dst_slot,
                                    src_bag: sw.src_bag,
                                    src_slot: sw.src_slot,
                                });
                            }
                        }
                        log.push(format!("已整理银行 {filled} 格"));
                    }
                }
            }
        }
        Action::Unequip(slot) => {
            // Drain checks item-target spells (Disenchant / enchant scroll) before unequip.
            // Prefer the painted equipment guid so bind does not depend on a second store read.
            let guid = frame_snap
                .and_then(|s| s.equipment.get(slot as usize))
                .filter(|e| !e.empty && e.guid != 0)
                .map(|e| e.guid);
            inv_clicks.0.push(super::NativeInvClick { slot, guid });
        }
        Action::PlaceSpellOnBar {
            spell_id,
            wire_slot,
        } => {
            let Some(bar) = action_bar else {
                return false;
            };
            let slot = match wire_slot {
                Some(s) => s,
                None => {
                    // First empty main-bar well (wire 0..12).
                    let empty = (0..12u8).find(|s| {
                        bar.button(u32::from(*s) + 1)
                            .map(|b| b.action == 0)
                            .unwrap_or(true)
                    });
                    let Some(s) = empty else {
                        log.push("动作条已满".into());
                        return false;
                    };
                    s
                }
            };
            let packed = (u32::from(ACTION_KIND_SPELL) << 24) | spell_id;
            bar.set(u32::from(slot) + 1, packed);
            log.push(format!("放置法术 #{spell_id}"));
        }
        Action::PlaceItemOnBar { entry, wire_slot } => {
            let Some(bar) = action_bar else {
                return false;
            };
            if let Some(items) = items {
                if let Some(tpl) =
                    items.template(entry, 0, crate::query_cache::Ask::Read)
                {
                    if !tpl.placeable_on_action_bar() {
                        log.push("无法放到动作条".into());
                        return false;
                    }
                }
            }
            let packed = (u32::from(ACTION_KIND_ITEM) << 24) | entry;
            bar.set(u32::from(wire_slot) + 1, packed);
            log.push(format!("放置物品 #{entry}"));
        }
        Action::ActionSwap {
            from_wire,
            to_wire,
        } => {
            let Some(bar) = action_bar else {
                return false;
            };
            let from_packed = bar
                .button(u32::from(from_wire) + 1)
                .map(|b| (u32::from(b.kind) << 24) | b.action)
                .unwrap_or(0);
            let to_packed = bar
                .button(u32::from(to_wire) + 1)
                .map(|b| (u32::from(b.kind) << 24) | b.action)
                .unwrap_or(0);
            bar.set(u32::from(to_wire) + 1, from_packed);
            bar.set(u32::from(from_wire) + 1, to_packed);
            log.push("已移动动作条技能".into());
        }
        Action::ActionClear { wire } => {
            let Some(bar) = action_bar else {
                return false;
            };
            bar.set(u32::from(wire) + 1, 0);
            log.push("已清除动作条格".into());
        }
        Action::KeybindSet { command, key } => {
            if let Some(script) = script {
                // Replace like BindingUI: clear this command's keys, then bind the new chord.
                let old: Vec<String> = script
                    .keybind_snapshot()
                    .into_iter()
                    .filter(|(cmd, _)| cmd.eq_ignore_ascii_case(&command))
                    .flat_map(|(_, ks)| ks)
                    .collect();
                let mut clear = String::new();
                for k in &old {
                    clear.push_str(&format!(r#"SetBinding("{k}", nil) "#));
                }
                let set = script.current_binding_set();
                let lua = format!(
                    r#"{clear}if SetBinding("{key}", "{command}") then SaveBindings({set}) else error("invalid key") end"#
                );
                if let Err(e) = script.run(&lua) {
                    // Restore prior keys if the new chord was refused.
                    for k in &old {
                        let _ = script.run(&format!(r#"SetBinding("{k}", "{command}")"#));
                    }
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
            select_req.0 = Some(token);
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
        Action::BagBankSwap {
            bag_page,
            bag_index,
            bank_index,
        } => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                if let (Some(src), Some(dst)) = (
                    bag_slot_at(snap, bag_page, bag_index),
                    snap.bank.get(bank_index as usize),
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
        Action::BankSwap {
            from_index,
            to_index,
        } => {
            if let (Some(c), Some(snap)) = (commands, frame_snap) {
                if let (Some(src), Some(dst)) = (
                    snap.bank.get(from_index as usize),
                    snap.bank.get(to_index as usize),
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
        Action::ToggleSpellTips => {
            if let Some(cvars) = cvars {
                let on = !cvars
                    .get("ShowSpellTips")
                    .map(|s| s != "0")
                    .unwrap_or(true);
                let _ = cvars.set("ShowSpellTips", if on { "1" } else { "0" });
                log.push(if on {
                    "技能说明：开".into()
                } else {
                    "技能说明：关".into()
                });
            }
        }
        Action::ToggleTargetOverhead => {
            if let Some(cvars) = cvars {
                let on = !cvars
                    .get("ShowTargetOverheadHp")
                    .map(|s| s != "0")
                    .unwrap_or(true);
                let _ = cvars.set("ShowTargetOverheadHp", if on { "1" } else { "0" });
                log.push(if on {
                    "目标头顶血量：开".into()
                } else {
                    "目标头顶血量：关".into()
                });
            }
        }
        Action::ToggleLootFx => {
            if let Some(cvars) = cvars {
                let on = !cvars
                    .get("ShowLootFx")
                    .map(|s| s != "0")
                    .unwrap_or(true);
                let _ = cvars.set("ShowLootFx", if on { "1" } else { "0" });
                log.push(if on {
                    "拾取特效：开".into()
                } else {
                    "拾取特效：关".into()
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
                clear_party,
                death_net,
                death_latches,
                pending_use,
                pending_enchant,
                enchant_req,
                binder,
                talent_wipe,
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
                clear_party,
                death_net,
                death_latches,
                pending_use,
                pending_enchant,
                enchant_req,
                binder,
                talent_wipe,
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
                clear_party,
                death_net,
                death_latches,
                pending_use,
                pending_enchant,
                enchant_req,
                binder,
                talent_wipe,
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
        Action::UnitInvite => {
            if let (Some(snap), Some(c)) = (frame_snap, commands) {
                let name = snap.target.name.trim();
                if snap.target.exists && !name.is_empty() {
                    let _ = c.0.send(ClientCommand::GroupInvite {
                        name: name.to_string(),
                    });
                    log.push(format!("邀请：{name}"));
                }
            }
        }
        Action::UnitFollow => {
            if let Some(snap) = frame_snap {
                if snap.target.exists {
                    let token = if snap.target.select_token.is_empty() {
                        "target".into()
                    } else {
                        snap.target.select_token.clone()
                    };
                    follow_req.0 = Some(token);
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
                use benilla_protocol::messages::trainer_spell_state;
                // Wire colour as sent: only GREEN is learnable now. RED / GRAY → red HUD tip,
                // no buy (stock still sends; product UI refuses locally so the player sees why).
                if svc.state != trainer_spell_state::GREEN {
                    let reason = if svc.state == trainer_spell_state::GRAY {
                        "已学会"
                    } else {
                        "不可学"
                    };
                    let name = frame_snap
                        .and_then(|s| s.trainer.get(i as usize))
                        .map(|r| r.name.as_str())
                        .filter(|n| !n.is_empty());
                    log.push(match name {
                        Some(n) => format!("|cffff2020{reason}：{n}|r"),
                        None => format!("|cffff2020{reason} #{}|r", svc.spell),
                    });
                } else {
                    let _ = c.0.send(ClientCommand::TrainerBuySpell {
                        trainer: guid,
                        spell_id: svc.spell,
                    });
                    log.push(format!("学习技能 #{}", svc.spell));
                }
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
        Action::DismissNewSpell(spell_id) => {
            new_spells.spells.retain(|t| t.spell_id != spell_id);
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
        Action::MapZone(_) | Action::MapZoomOut => {}
        Action::GlueLookNudge { which, delta } => {
            if let Some(script) = script.as_deref_mut() {
                let _ = script.run(&format!(
                    "CycleCharCustomization({}, {})",
                    which + 1,
                    delta
                ));
            }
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
        Action::TeleportMinimap { x_milli, y_milli } => {
            let x = x_milli as f32 / 1000.0;
            let y = y_milli as f32 / 1000.0;
            remember_pos(tele_back, player_pos);
            say(
                commands,
                log,
                &format!(".go xy {x:.2} {y:.2} {}", player_pos.map),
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
            feat(raw, commands, log, spells, cast_reqs, frame_snap);
        }
        _ => {}
    }
    false
}

fn queue_npc_close(npc_close: &mut NativeNpcCloseReq, key: &str) {
    match key {
        "loot" => npc_close.loot = true,
        "merchant" => npc_close.merchant = true,
        "trainer" => npc_close.trainer = true,
        "gossip" => npc_close.gossip = true,
        "bank" => npc_close.bank = true,
        "craft" => npc_close.craft = true,
        _ => {}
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
    cast_reqs: &mut NativeCastReqs,
    frame_snap: Option<&Snapshot>,
) {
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
    if (phit::GM_QUICK_CMD.0..phit::GM_QUICK_CMD.0 + 8).contains(&raw) {
        const COMMANDS: [&str; 8] = [
            ".gm on", ".cheat god on", ".cheat fly on", ".cheat waterwalk on",
            ".gm off", ".cheat god off", ".cheat fly off", ".cheat waterwalk off",
        ];
        say(commands, log, COMMANDS[(raw - phit::GM_QUICK_CMD.0) as usize]);
        return;
    }
    if (phit::GM_QUICK.0 + 4..phit::GM_QUICK.0 + 6).contains(&raw) {
        let i = [11usize, 25][(raw - phit::GM_QUICK.0 - 4) as usize];
        if let Some(b) = product::GM_BTNS.get(i) { say(commands, log, b.cmd); }
        return;
    }
    if (phit::GM.0..phit::GM.0 + product::GM_BTNS.len() as u32).contains(&raw) {
        let i = (raw - phit::GM.0) as usize;
        if let Some(b) = product::GM_BTNS.get(i) {
            // `.revive` 不带名字时只作用于"服务器认为的当前选中玩家"；客户端的 target 同步没落到
            // 服务器 SelectionGuid 上时就会报「找不到玩家！」。目标确实是玩家（class/race 非 0）时
            // 直接把名字带上，绕开这一跳；否则保持原命令（作用自己）。
            let cmd = if b.cmd == ".revive" {
                match player_target_name(frame_snap) {
                    Some(name) => format!(".revive {name}"),
                    None => b.cmd.to_string(),
                }
            } else {
                b.cmd.to_string()
            };
            say(commands, log, &cmd);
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
            cast_reqs.0.push(NativeCastReq {
                spell_id: c.spell_id,
                trade_count: None,
            });
            log.push(format!(
                "{}：{}",
                if c.mount { "骑乘" } else { "召唤" },
                c.zh
            ));
        }
        return;
    }
    if (phit::SPELL_CAST.0..phit::SPELL_CAST.0 + 128).contains(&raw) {
        let i = (raw - phit::SPELL_CAST.0) as usize;
        if let Some(&spell_id) = spells.0.get(i) {
            if spell_id != 0 {
                cast_reqs.0.push(NativeCastReq {
                    spell_id,
                    trade_count: None,
                });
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

/// Move / swap a container onto an equipped or bank bag face (`wire` 19–22 / 63–68).
fn send_bag_to_face(commands: &NetCommands, src_bag: u8, src_slot: u8, face_wire: u8) {
    if src_bag == 255 {
        let _ = commands.0.send(ClientCommand::SwapInvItem {
            src_slot,
            dst_slot: face_wire,
        });
    } else {
        let _ = commands.0.send(ClientCommand::SwapItem {
            src_bag,
            src_slot,
            dst_bag: 255,
            dst_slot: face_wire,
        });
    }
}

fn bag_slot_at(snap: &Snapshot, page: usize, index: u32) -> Option<&BagSlot> {
    let i = index as usize;
    // Unified bag: prefer flat snap.bag (page ignored when a single concatenated page).
    if snap.bag_pages.len() <= 1 || page == 0 {
        return snap.bag.get(i).or_else(|| {
            snap.bag_pages
                .first()
                .and_then(|p| p.slots.get(i))
        });
    }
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

/// 当前目标的玩家名，当且仅当目标是一个在线玩家（class/race 已知且有名字）。
/// 与 `input.rs::unit_looks_player` 同一定义：bot/队友/其他真人都算玩家，怪物/NPC 不算。
fn player_target_name(snap: Option<&Snapshot>) -> Option<String> {
    let snap = snap?;
    let t = &snap.target;
    if !t.exists || t.name.is_empty() {
        return None;
    }
    let is_player = t.class_id != 0 || t.race_id != 0;
    is_player.then(|| t.name.clone())
}

/// `/autoloot …` product slash. `Some(None)` = handled locally; `Some(Some(cmd))` = also send
/// `cmd` as chat (e.g. `.solo autoloot on`); `None` = not an autoloot slash.
fn handle_autoloot_slash(
    text: &str,
    log: &mut NativeLog,
    cvars: Option<&mut Cvars>,
    loot_cfg: Option<&mut LootConfig>,
    loot_fx: Option<&mut NativeLootFx>,
) -> Option<Option<String>> {
    let t = text.trim();
    let rest = t
        .strip_prefix("/autoloot")
        .or_else(|| t.strip_prefix("/AUTOLOOT"))
        .map(str::trim)?;
    let mut parts = rest.split_whitespace();
    let Some(head) = parts.next() else {
        let kill = loot_cfg.as_ref().map(|c| c.auto_loot).unwrap_or(true);
        let fx_on = cvars
            .as_ref()
            .and_then(|c| c.get("ShowLootFx"))
            .map(|s| s != "0")
            .unwrap_or(true);
        log.push(format!(
            "自动拾取：{}；拾取特效：{}",
            if kill { "开" } else { "关" },
            if fx_on { "开" } else { "关" }
        ));
        return Some(None);
    };
    match head {
        "on" | "off" => {
            let on = head == "on";
            if let Some(cfg) = loot_cfg {
                cfg.auto_loot = on;
            }
            if let Some(cvars) = cvars {
                let _ = cvars.set("autoLootDefault", if on { "1" } else { "0" });
            }
            log.push(format!("击杀后自动拾取：{}", if on { "开" } else { "关" }));
            Some(Some(format!(
                ".solo autoloot {} quiet",
                if on { "on" } else { "off" }
            )))
        }
        "fx" => {
            let sub = parts.next().unwrap_or("on");
            let on = sub != "off";
            if let Some(cvars) = cvars {
                let _ = cvars.set("ShowLootFx", if on { "1" } else { "0" });
            }
            if let Some(fx) = loot_fx {
                fx.enabled = on;
            }
            log.push(format!("拾取特效：{}", if on { "开" } else { "关" }));
            Some(None)
        }
        "test" => {
            if let Some(fx) = loot_fx {
                fx.push_test();
            }
            log.push("拾取特效预览".into());
            Some(None)
        }
        _ => {
            log.push("用法：/autoloot on|off · /autoloot fx on|off · /autoloot test".into());
            Some(None)
        }
    }
}

/// Label for craft / craft-all log lines: product item name when known, else recipe row name.
fn craft_log_name(
    frame_snap: Option<&Snapshot>,
    items: Option<&crate::items::Items>,
    index: u32,
    spell_id: u32,
) -> String {
    let row = frame_snap.and_then(|s| s.craft.get(index as usize));
    if let Some(row) = row {
        if row.product_entry != 0 {
            if let Some(name) = items
                .and_then(|it| {
                    it.template(row.product_entry, 0, crate::query_cache::Ask::Read)
                })
                .map(|t| t.name.as_str())
                .filter(|n| !n.is_empty())
            {
                return name.to_string();
            }
        }
        if !row.name.is_empty() {
            return row.name.clone();
        }
    }
    format!("#{spell_id}")
}

fn apply_modal(
    accept: bool,
    alt: bool,
    frame_snap: Option<&Snapshot>,
    loot_state: Option<&mut LootState>,
    commands: Option<&NetCommands>,
    script: Option<&mut benilla_ui::script::UiScript>,
    clear_party: &mut NativeClearPartyInvite,
    death_net: Option<&mut crate::death::DeathNet>,
    death_latches: Option<&mut crate::death::DeathLatches>,
    pending_use: Option<&mut crate::ui_bind_confirm::PendingBindOnUse>,
    pending_enchant: Option<&mut crate::spell::targeting::PendingEnchantConfirm>,
    enchant_req: Option<&mut crate::spell::targeting::NativeEnchantModalReq>,
    binder: Option<&mut crate::ui_binder::BinderState>,
    talent_wipe: Option<&mut crate::ui_talent_wipe::TalentWipeState>,
    log: &mut NativeLog,
) {
    let Some(modal) = frame_snap.and_then(|s| s.modal.as_ref()) else {
        return;
    };
    let kind = modal.kind.clone();
    let ok_enabled = modal.ok_enabled;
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
        ConfirmKind::EnchantBind | ConfirmKind::EnchantReplace => {
            if accept {
                // Native UI has no lent call host; queue for `drain_native_enchant_confirm`
                // (same reason death modals skip `RepopMe()`).
                let confirm = if matches!(kind, ConfirmKind::EnchantBind) {
                    benilla_ui::script::EnchantConfirm::Bind
                } else {
                    benilla_ui::script::EnchantConfirm::Replace
                };
                if let Some(req) = enchant_req {
                    req.0 = Some(confirm);
                    log.push(if matches!(kind, ConfirmKind::EnchantBind) {
                        "已确认附魔绑定".into()
                    } else {
                        "已确认替换附魔".into()
                    });
                } else {
                    log.push("附魔确认失败：无附魔状态".into());
                }
            } else if let Some(pending) = pending_enchant {
                // Stock decline leaves the targeting cursor up; only dismiss the native dialog.
                pending.clear();
                log.push("取消附魔确认".into());
            }
        }
        ConfirmKind::PartyInvite => {
            // Native UI has no lent call host; send the group packets directly.
            if let Some(c) = commands {
                let _ = c.0.send(if accept {
                    ClientCommand::GroupAccept
                } else {
                    ClientCommand::GroupDecline
                });
                clear_party.0 = true;
                log.push(if accept {
                    "已接受组队".into()
                } else {
                    "已拒绝组队".into()
                });
            } else {
                log.push("组队回应失败：无网络".into());
            }
        }
        ConfirmKind::Binder => {
            let Some(binder) = binder else {
                log.push("设置炉石失败：无绑定状态".into());
                return;
            };
            if accept {
                let Some(npc) = binder.pending() else {
                    log.push("设置炉石失败：没有待确认的旅店".into());
                    return;
                };
                if let Some(c) = commands {
                    let _ = c.0.send(ClientCommand::BinderActivate { binder: npc });
                    log.push("已确认设置炉石".into());
                } else {
                    log.push("设置炉石失败：无网络".into());
                }
            } else {
                binder.clear();
                log.push("已取消设置炉石".into());
            }
        }
        ConfirmKind::TalentWipe => {
            let Some(wipe) = talent_wipe else {
                log.push("遗忘天赋失败：无待确认状态".into());
                return;
            };
            if accept {
                let Some(npc) = wipe.pending() else {
                    log.push("遗忘天赋失败：没有训练师".into());
                    return;
                };
                // Stock dialog refuses past the purse (`ERR_NOT_ENOUGH_MONEY`, no packet).
                let cost = wipe.cost();
                let money = frame_snap.map_or(0, |s| s.gold);
                if cost > money {
                    log.push("你没有足够的金钱。".into());
                    return;
                }
                if let Some(c) = commands {
                    let _ = c.0.send(ClientCommand::TalentWipeConfirm { trainer: npc });
                    wipe.clear();
                    log.push("已遗忘天赋".into());
                } else {
                    log.push("遗忘天赋失败：无网络".into());
                }
            } else {
                wipe.clear();
            }
        }
        // Destroy confirm is applied in `ActionSinks` (needs `UiState` for pending + drag).
        ConfirmKind::DestroyItem { .. } => {}
        ConfirmKind::DeathRelease => {
            // Native clicks never lend a script call host, so RepopMe()/UseSoulstone()
            // would raise NO_HOST and leave the blocking death modal stuck.
            if let Some(c) = commands {
                if alt {
                    let _ = c.0.send(ClientCommand::SelfRes);
                    log.push("使用灵魂石".into());
                } else if accept {
                    let _ = c.0.send(ClientCommand::RepopRequest);
                    log.push("释放灵魂".into());
                }
            } else {
                log.push("死亡操作失败：无网络".into());
            }
        }
        ConfirmKind::DeathResurrect => {
            if accept && !ok_enabled {
                log.push("复活冷却中".into());
                return;
            }
            let Some(offer) = death_net.and_then(|d| d.resurrect.take()) else {
                log.push("复活回应失败：没有待处理的复活".into());
                return;
            };
            if let Some(c) = commands {
                let _ = c.0.send(ClientCommand::ResurrectResponse {
                    caster: offer.caster,
                    accept,
                });
                log.push(if accept {
                    "已接受复活".into()
                } else {
                    "已拒绝复活".into()
                });
            } else {
                log.push("复活回应失败：无网络".into());
            }
        }
        ConfirmKind::DeathRecover => {
            if accept {
                if !ok_enabled {
                    log.push("复活冷却中".into());
                    return;
                }
                let corpse = death_net
                    .as_ref()
                    .and_then(|d| d.corpse_guid)
                    .unwrap_or(0);
                if let Some(c) = commands {
                    let _ = c.0.send(ClientCommand::ReclaimCorpse { corpse });
                    log.push("复活尸体".into());
                } else {
                    log.push("复活尸体失败：无网络".into());
                }
            } else if let Some(lat) = death_latches {
                // Stock Cancel hides RECOVER_CORPSE until the next in-range edge.
                lat.dismiss_recover();
                log.push("已关闭尸体对话框".into());
            }
        }
        ConfirmKind::DeathXpLoss => {
            if accept {
                let Some(npc) = death_net.as_ref().and_then(|d| d.spirit_healer) else {
                    log.push("灵魂医者失败：附近没有灵魂医者".into());
                    return;
                };
                if let Some(c) = commands {
                    let _ = c.0.send(ClientCommand::SpiritHealerActivate { npc });
                    log.push("灵魂医者复活".into());
                } else {
                    log.push("灵魂医者失败：无网络".into());
                }
            } else if let Some(d) = death_net {
                d.spirit_healer = None;
                log.push("已取消灵魂医者".into());
            }
        }
        ConfirmKind::GlueDialog => {
            // Match stock GlueDialog_OnKeyDown / OnClick: Accept → button1; Decline → button2
            // when present, else button1 (CANCEL status dialogs only have button1 = 取消).
            let Some(script) = script else {
                log.push("对话框失败：无 glue VM".into());
                return;
            };
            let chunk = if alt {
                "if GlueDialogButton3 and GlueDialogButton3:IsShown() then GlueDialogButton3:Click() end"
            } else if accept {
                "if GlueDialogButton1 and GlueDialogButton1:IsShown() then GlueDialogButton1:Click() end"
            } else {
                "if GlueDialogButton2 and GlueDialogButton2:IsShown() then \
                   GlueDialogButton2:Click() \
                 elseif GlueDialogButton1 and GlueDialogButton1:IsShown() then \
                   GlueDialogButton1:Click() end"
            };
            if let Err(e) = script.run(chunk) {
                log.push(format!("对话框失败：{e}"));
            }
        }
        // Applied in `ActionSinks::apply_cinematic_skip_modal` before this shared path runs.
        ConfirmKind::CinematicSkip => {}
        // Armed by `Action::GlueDelete` and applied in `ActionSinks::apply_glue_delete_modal`.
        ConfirmKind::DeleteCharacter => {}
    }
}

/// Re-exec the client, replacing the process image in-place.
///
/// Prefers `SOLOROTH_START_SCRIPT` (set by `bundle.sh`) so the restart runs
/// through `start-client.sh` → `stage_client`, which copies a freshly compiled
/// binary into the app bundle before exec-ing it.  Falls back to `current_exe()`
/// when the env var is absent (e.g. launched by hand outside the scripts).
/// On Unix `exec` does not return on success; on failure the process continues
/// to its normal exit.
fn restart_game() {
    use std::os::unix::process::CommandExt;

    if let Ok(script) = std::env::var("SOLOROTH_START_SCRIPT") {
        let path = std::path::PathBuf::from(&script);
        if path.is_file() {
            info!("restart: exec start-client.sh {:?}", path);
            let err = std::process::Command::new(&path).exec();
            error!("restart: exec start-client.sh failed — {err}");
            return;
        }
        error!("restart: SOLOROTH_START_SCRIPT set but not found — {:?}", path);
    }

    // Fallback: re-exec the current binary directly (no stage_client update).
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            error!("restart: could not resolve current_exe — {e}");
            return;
        }
    };
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    info!("restart: exec {:?} {:?}", exe, args);
    let err = std::process::Command::new(&exe).args(&args).exec();
    error!("restart: exec failed — {err}");
}
