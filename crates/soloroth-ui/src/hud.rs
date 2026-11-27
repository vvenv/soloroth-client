//! Core HUD: unit frames, action bar, xp/cast, bags, message log, minimap chrome.

use crate::quad::{Align, Frame, HitId, Rect};
use crate::snapshot::Snapshot;
use crate::state::{id, UiState};
use crate::tokens;

const Z_HUD: u32 = 100;
const Z_LOG: u32 = 80;
const Z_BARS: u32 = 120;
const Z_MM: u32 = 90;

/// Grid cell = screen_w / 128 (pfUI seat unit).
fn cell(snap: &Snapshot) -> f32 {
    (snap.screen_w / 128.0).max(1.0)
}

pub fn paint(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    unit_frames(frame, state, snap);
    farm_bar(frame, state, snap);
    ach_toast(frame, snap);
    message_log(frame, snap);
    let bar_bottom = action_bar(frame, state, snap);
    xp_cast(frame, snap, bar_bottom);
    minimap_chrome(frame, snap);
    dungeon_progress_chip(frame, state, snap);

    if state.bags_open {
        paint_bags(frame, state, snap);
    }
    if state.esc_open {
        paint_esc(frame, state, snap);
    }
}

fn ach_toast(frame: &mut Frame, snap: &Snapshot) {
    let Some(title) = snap.achievements.toasts.first() else {
        return;
    };
    let w = 360.0_f32.min(snap.screen_w - 40.0);
    let r = Rect::new((snap.screen_w - w) * 0.5, 48.0, w, 44.0);
    frame.border_box(r, 380, tokens::PANEL, [0.85, 0.7, 0.2, 1.0]);
    frame.label(
        Rect::new(r.x, r.y + 4.0, r.w, 16.0),
        382,
        "成就达成",
        11.0,
        tokens::TEXT_DIM,
        Align::Center,
    );
    frame.label(
        Rect::new(r.x + 8.0, r.y + 18.0, r.w - 16.0, 22.0),
        382,
        title.clone(),
        15.0,
        [1.0, 0.84, 0.0, 1.0],
        Align::Center,
    );
}

/// Left of the minimap: killed/total bosses while inside an instance.
fn dungeon_progress_chip(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    if !snap.dungeon.active || snap.dungeon.bosses.is_empty() {
        return;
    }
    let mm = snap
        .minimap_rect
        .unwrap_or(Rect::new(snap.screen_w - 160.0, 16.0, 140.0, 140.0));
    let killed = snap.dungeon.bosses.iter().filter(|b| b.down).count();
    let total = snap.dungeon.bosses.len();
    let size = 28.0;
    let r = Rect::new(mm.x - size - 8.0, mm.y + 36.0, size, size);
    let hid = crate::state::id::DUNGEON_PROGRESS;
    let hover = state.hover == Some(hid) || state.dungeon_progress_open;
    frame.border_box(
        r,
        Z_MM + 10,
        tokens::PANEL,
        if hover { tokens::HOVER } else { tokens::BORDER },
    );
    frame.label(
        r,
        Z_MM + 11,
        format!("{killed}/{total}"),
        11.0,
        tokens::TEXT,
        Align::Center,
    );
    frame.hits.push(crate::quad::Hit {
        id: hid,
        rect: r,
        z: Z_MM + 12,
    });
    if state.dungeon_progress_open || hover {
        let list_w = 200.0;
        let list_h = (snap.dungeon.bosses.len() as f32 * 18.0 + 36.0).min(220.0);
        let lr = Rect::new(r.x - list_w - 6.0, r.y, list_w, list_h);
        frame.border_box(lr, Z_MM + 20, tokens::PANEL, tokens::BORDER);
        frame.label(
            Rect::new(lr.x + 6.0, lr.y + 4.0, lr.w - 12.0, 16.0),
            Z_MM + 21,
            format!("{} · 通关 {}", snap.dungeon.wing_name, snap.dungeon.clears),
            11.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        let mut first_up = true;
        for (i, b) in snap.dungeon.bosses.iter().enumerate() {
            let mark = if b.down {
                "已"
            } else if first_up {
                first_up = false;
                ">>"
            } else {
                "  "
            };
            let color = if b.down {
                tokens::TEXT_DIM
            } else if mark == ">>" {
                [1.0, 0.84, 0.0, 1.0]
            } else {
                tokens::TEXT
            };
            frame.label(
                Rect::new(lr.x + 6.0, lr.y + 24.0 + i as f32 * 18.0, lr.w - 12.0, 16.0),
                Z_MM + 21,
                format!("{mark} {}. {}", i + 1, b.name),
                11.0,
                color,
                Align::Left,
            );
        }
    }
}

fn unit_frames(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let uf = Rect::new(12.0, 12.0, 180.0, 42.0);
    unit_frame(
        frame,
        state,
        uf,
        Z_HUD,
        &snap.player,
        "Player",
        id::UNIT_PLAYER,
        id::AURA_BASE.0,
    );
    if snap.pet.exists {
        unit_frame(
            frame,
            state,
            Rect::new(12.0, uf.bottom() + 4.0, 150.0, 34.0),
            Z_HUD,
            &snap.pet,
            "Pet",
            id::UNIT_PET,
            id::AURA_BASE.0 + 64,
        );
    }
    let mut py = if snap.pet.exists {
        uf.bottom() + 42.0
    } else {
        uf.bottom() + 6.0
    };
    for (i, p) in snap.party.iter().enumerate() {
        if p.exists {
            unit_frame(
                frame,
                state,
                Rect::new(12.0, py, 150.0, 34.0),
                Z_HUD,
                p,
                &format!("Party{}", i + 1),
                HitId(id::UNIT_PARTY_BASE.0 + i as u32),
                id::AURA_BASE.0 + 96 + (i as u32) * 8,
            );
            py += 38.0;
        }
    }
    if snap.target.exists {
        let mm = snap
            .minimap_rect
            .unwrap_or(Rect::new(snap.screen_w - 160.0, 16.0, 140.0, 140.0));
        let tr = Rect::new(mm.x - 188.0, 12.0, 180.0, 42.0);
        unit_frame(
            frame,
            state,
            tr,
            Z_HUD,
            &snap.target,
            "Target",
            id::UNIT_TARGET,
            id::AURA_BASE.0 + 32,
        );
        let is_player = snap.target.class_id != 0 || snap.target.race_id != 0;
        if is_player {
            let btn = Rect::new(tr.x, tr.bottom() + 2.0, 52.0, 18.0);
            frame.button(
                id::TARGET_INSPECT,
                btn,
                Z_HUD + 2,
                "观察",
                state.hover == Some(id::TARGET_INSPECT) || state.inspect_open,
            );
        }
    }
}

fn unit_frame(
    frame: &mut Frame,
    state: &UiState,
    rect: Rect,
    z: u32,
    u: &crate::snapshot::UnitSnap,
    fallback: &str,
    unit_hit: HitId,
    aura_base: u32,
) {
    let hover = state.hover == Some(unit_hit);
    frame.border_box(
        rect,
        z,
        tokens::PANEL,
        if hover { tokens::HOVER } else { tokens::BORDER },
    );
    let name = if u.name.is_empty() {
        fallback.to_string()
    } else if u.level > 0 {
        format!("{}  {}", u.name, u.level)
    } else {
        u.name.clone()
    };
    frame.label(
        Rect::new(rect.x + 4.0, rect.y + 2.0, rect.w - 8.0, 13.0),
        z + 2,
        name,
        11.0,
        tokens::TEXT,
        Align::Left,
    );
    let hp = if u.health_max > 0.0 {
        u.health / u.health_max
    } else {
        0.0
    };
    let pw = if u.power_max > 0.0 {
        u.power / u.power_max
    } else {
        0.0
    };
    let bar_w = rect.w - 8.0;
    let hp_r = Rect::new(rect.x + 4.0, rect.y + 17.0, bar_w, 9.0);
    frame.bar(hp_r, z + 3, hp, tokens::HEALTH);
    if u.health_max > 0.0 {
        frame.label(
            hp_r,
            z + 4,
            format!("{:.0}/{:.0}", u.health, u.health_max),
            9.0,
            tokens::TEXT,
            Align::Center,
        );
    }
    let pw_r = Rect::new(rect.x + 4.0, rect.y + 28.0, bar_w, 7.0);
    frame.bar(pw_r, z + 3, pw, tokens::power_color(u.power_type));
    if u.power_max > 0.0 {
        frame.label(
            pw_r,
            z + 4,
            format!("{:.0}/{:.0}", u.power, u.power_max),
            8.0,
            tokens::TEXT,
            Align::Center,
        );
    }
    frame.hits.push(crate::quad::Hit {
        id: unit_hit,
        rect,
        z: z + 8,
    });
    paint_unit_auras(frame, state, rect, z, u, aura_base);
}

fn paint_unit_auras(
    frame: &mut Frame,
    state: &UiState,
    frame_rect: Rect,
    z: u32,
    u: &crate::snapshot::UnitSnap,
    aura_base: u32,
) {
    let mut helpful: Vec<_> = u.auras.iter().filter(|a| a.helpful).collect();
    let mut harmful: Vec<_> = u.auras.iter().filter(|a| !a.helpful).collect();
    helpful.truncate(8);
    let room = 8usize.saturating_sub(helpful.len());
    harmful.truncate(room);
    let show: Vec<_> = helpful.into_iter().chain(harmful).take(8).collect();
    if show.is_empty() {
        return;
    }
    let sz = 18.0;
    let gap = 2.0;
    let y = frame_rect.bottom() + 2.0;
    for (i, a) in show.iter().enumerate() {
        let r = Rect::new(frame_rect.x + i as f32 * (sz + gap), y, sz, sz);
        let border = if a.helpful {
            [0.25, 0.55, 0.95, 1.0]
        } else {
            [0.85, 0.2, 0.2, 1.0]
        };
        let hid = HitId(aura_base + i as u32);
        let hov = state.hover == Some(hid);
        frame.border_box(
            r,
            z + 9,
            tokens::SLOT,
            if hov { tokens::HOVER } else { border },
        );
        if let Some(icon) = &a.icon {
            frame.quads.push(crate::quad::Quad {
                rect: r.inset(1.0),
                z: z + 10,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                text: None,
            });
        }
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: r,
            z: z + 11,
        });
    }
}

fn farm_bar(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let f = &snap.farm;
    if !f.active {
        return;
    }
    let w = 480.0;
    let h = 28.0;
    let r = Rect::new((snap.screen_w - w) * 0.5, 8.0, w, h);
    frame.border_box(r, Z_HUD + 40, tokens::PANEL, tokens::BORDER);
    let elapsed = format_clock(f.elapsed_secs);
    let mut parts = vec![f.mode.clone()];
    if f.radius > 0 {
        parts.push(format!("{}码", f.radius));
    }
    parts.push(elapsed);
    if f.kills > 0 {
        parts.push(format!("击杀 {}", f.kills));
    }
    if f.copper_delta != 0 {
        let sign = if f.copper_delta > 0 { "+" } else { "" };
        parts.push(format!(
            "{sign}{}",
            copper_farm(f.copper_delta.unsigned_abs() as u32)
        ));
    }
    let line = parts.join(" · ");
    frame.label(
        Rect::new(r.x + 10.0, r.y, r.w - 70.0, r.h),
        Z_HUD + 42,
        line,
        12.0,
        tokens::TEXT,
        Align::Left,
    );
    let stop = Rect::new(r.right() - 58.0, r.y + 4.0, 50.0, 20.0);
    frame.button(
        id::FARM_STOP,
        stop,
        Z_HUD + 43,
        "停止",
        state.hover == Some(id::FARM_STOP),
    );
}

fn format_clock(secs: u32) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

fn copper_farm(copper: u32) -> String {
    let g = copper / 10000;
    let s = (copper / 100) % 100;
    let c = copper % 100;
    if g > 0 {
        format!("{g}g{s:02}s")
    } else if s > 0 {
        format!("{s}s{c:02}c")
    } else {
        format!("{c}c")
    }
}

fn message_log(frame: &mut Frame, snap: &Snapshot) {
    let c = cell(snap);
    let w = 32.0 * c;
    let h = 7.0 * c;
    let strip = 18.0;
    let r = Rect::new(10.0, snap.screen_h - h - 10.0, w, h);
    frame.border_box(r, Z_LOG, tokens::PANEL, tokens::BORDER);

    let body = Rect::new(r.x, r.y, r.w, r.h - strip);
    let line_h = 13.0;
    let max_lines = ((body.h - 6.0) / line_h).floor().max(1.0) as usize;
    let start = snap.log.len().saturating_sub(max_lines);
    for (i, line) in snap.log[start..].iter().enumerate() {
        frame.label(
            Rect::new(body.x + 6.0, body.y + 4.0 + i as f32 * line_h, body.w - 12.0, line_h),
            Z_LOG + 3,
            line.text.clone(),
            11.0,
            tokens::TEXT,
            Align::Left,
        );
    }

    let strip_r = Rect::new(r.x + 1.0, r.bottom() - strip, r.w - 2.0, strip - 1.0);
    frame.fill(strip_r, Z_LOG + 4, [0.0, 0.0, 0.0, 0.55]);
    let bags = format!("{} ({}/{})", snap.bag_free, snap.bag_used, snap.bag_max);
    frame.label(
        Rect::new(strip_r.x + 6.0, strip_r.y, strip_r.w * 0.35, strip_r.h),
        Z_LOG + 5,
        bags,
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    frame.label(
        Rect::new(strip_r.x + strip_r.w * 0.35, strip_r.y, strip_r.w * 0.2, strip_r.h),
        Z_LOG + 5,
        snap.clock.clone(),
        11.0,
        tokens::TEXT,
        Align::Center,
    );
    paint_money(
        frame,
        Rect::new(strip_r.x + strip_r.w * 0.55, strip_r.y, strip_r.w * 0.45 - 6.0, strip_r.h),
        Z_LOG + 5,
        snap.gold,
    );
}

fn paint_money(frame: &mut Frame, rect: Rect, z: u32, copper: u32) {
    let g = copper / 10000;
    let s = (copper / 100) % 100;
    let c = copper % 100;
    // Three short runs right-aligned in the strip (host has no multi-color span).
    let third = rect.w / 3.0;
    frame.label(
        Rect::new(rect.x, rect.y, third, rect.h),
        z,
        format!("{g}g"),
        11.0,
        tokens::GOLD,
        Align::Right,
    );
    frame.label(
        Rect::new(rect.x + third, rect.y, third, rect.h),
        z,
        format!("{s}s"),
        11.0,
        tokens::SILVER,
        Align::Center,
    );
    frame.label(
        Rect::new(rect.x + third * 2.0, rect.y, third, rect.h),
        z,
        format!("{c}c"),
        11.0,
        tokens::COPPER,
        Align::Left,
    );
}

fn action_bar(frame: &mut Frame, state: &UiState, snap: &Snapshot) -> f32 {
    let slot = 36.0;
    let gap = 2.0;
    let n = 12.0;
    let bar_w = n * slot + (n - 1.0) * gap;
    let ax = (snap.screen_w - bar_w) * 0.5;
    let ay = snap.screen_h - 72.0;
    for i in 0..12 {
        let r = Rect::new(ax + i as f32 * (slot + gap), ay, slot, slot);
        let hid = HitId(id::ACTION_BASE.0 + i as u32);
        let hover = state.hover == Some(hid);
        let pressed = state.action_pressed == Some(i as u32)
            || snap.actions.get(i).is_some_and(|a| a.pressed);
        let out_of_range = snap
            .actions
            .get(i)
            .and_then(|a| a.in_range)
            .is_some_and(|ok| !ok);
        let border = if pressed {
            [1.0, 0.85, 0.35, 1.0]
        } else if out_of_range {
            [0.9, 0.15, 0.15, 1.0]
        } else if hover {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        let well = if pressed {
            [0.22, 0.18, 0.08, 0.95]
        } else {
            tokens::SLOT
        };
        frame.border_box_w(r, Z_BARS, well, border, if pressed { 3.0 } else { 2.0 });
        if let Some(a) = snap.actions.get(i) {
            if let Some(icon) = &a.icon {
                let alpha = if a.usable { 1.0 } else { 0.35 };
                frame.quads.push(crate::quad::Quad {
                    rect: r.inset(2.0),
                    z: Z_BARS + 2,
                    color: [1.0, 1.0, 1.0, alpha],
                    texture: Some(tokens::icon(icon)),
                    text: None,
                });
                if a.oom {
                    frame.fill(r.inset(2.0), Z_BARS + 2, [0.2, 0.35, 0.75, 0.35]);
                }
                if pressed {
                    frame.fill(r.inset(2.0), Z_BARS + 3, [1.0, 0.9, 0.4, 0.22]);
                }
                if a.cooldown > 0.05 {
                    // Dim overlay proportional to remaining cooldown (1 = full cover).
                    let cover = a.cooldown.clamp(0.0, 1.0);
                    let oh = (r.h - 4.0) * cover;
                    frame.fill(
                        Rect::new(r.x + 2.0, r.y + 2.0 + (r.h - 4.0 - oh), r.w - 4.0, oh),
                        Z_BARS + 4,
                        [0.0, 0.0, 0.0, 0.55],
                    );
                }
            } else {
                let hotkey = match i {
                    9 => "0".into(),
                    10 => "-".into(),
                    11 => "=".into(),
                    n => format!("{}", n + 1),
                };
                frame.label(r, Z_BARS + 3, hotkey, 10.0, tokens::TEXT_DIM, Align::Center);
            }
        }
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: r,
            z: Z_BARS + 5,
        });
    }
    ay + slot
}

fn xp_cast(frame: &mut Frame, snap: &Snapshot, bar_bottom: f32) {
    let xp_frac = if snap.xp_max > 0.0 {
        snap.xp / snap.xp_max
    } else {
        0.0
    };
    // Sit XP snug under the action bar (not a floating strip at the very bottom).
    frame.bar(
        Rect::new(snap.screen_w * 0.25, bar_bottom + 4.0, snap.screen_w * 0.5, 8.0),
        Z_BARS + 10,
        xp_frac,
        tokens::XP,
    );
    if let Some(name) = &snap.cast_name {
        let r = Rect::new(snap.screen_w * 0.5 - 120.0, snap.screen_h * 0.62, 240.0, 20.0);
        frame.bar(r, Z_BARS + 15, snap.cast_frac, tokens::CAST);
        frame.label(r, Z_BARS + 17, name.clone(), 12.0, tokens::TEXT, Align::Center);
    }
}

fn minimap_chrome(frame: &mut Frame, snap: &Snapshot) {
    let mm = snap
        .minimap_rect
        .unwrap_or(Rect::new(snap.screen_w - 160.0, 16.0, 140.0, 140.0));
    // Border only — tiles sit in the hole via MinimapWidget.
    frame.border_box_w(
        Rect::new(mm.x - 3.0, mm.y - 3.0, mm.w + 6.0, mm.h + 6.0),
        Z_MM,
        [0.0, 0.0, 0.0, 0.0],
        tokens::BORDER,
        3.0,
    );
    frame.label(
        Rect::new(mm.x - 4.0, mm.bottom() + 4.0, mm.w + 8.0, 14.0),
        Z_MM + 2,
        snap.zone.clone(),
        11.0,
        tokens::TEXT,
        Align::Center,
    );
}

fn paint_bags(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let cols = 8;
    let slot = 36.0;
    let gap = 2.0;
    let pages = if snap.bag_pages.is_empty() {
        // Fallback: treat flat bag as one page.
        None
    } else {
        Some(&snap.bag_pages)
    };
    let page_i = state
        .bag_page
        .min(pages.map(|p| p.len().saturating_sub(1)).unwrap_or(0));
    let slots: &[crate::snapshot::BagSlot] = pages
        .and_then(|p| p.get(page_i))
        .map(|p| p.slots.as_slice())
        .unwrap_or(&snap.bag);
    let title = pages
        .and_then(|p| p.get(page_i))
        .map(|p| p.title.as_str())
        .unwrap_or("背包");
    let n = slots.len().max(16);
    let rows = ((n + cols - 1) / cols).max(2);
    let tab_h = if pages.map(|p| p.len()).unwrap_or(0) > 1 {
        30.0
    } else {
        0.0
    };
    let filter_h = 26.0;
    let w = cols as f32 * (slot + gap) + 16.0;
    let h = rows as f32 * (slot + gap) + 36.0 + tab_h + filter_h;
    let r = Rect::new(snap.screen_w - w - 24.0, snap.screen_h * 0.22, w, h);
    frame.border_box(r, 200, tokens::PANEL, tokens::BORDER);
    frame.label(
        Rect::new(r.x + 8.0, r.y + 6.0, 80.0, 18.0),
        202,
        title,
        13.0,
        tokens::TEXT,
        Align::Left,
    );
    paint_money(
        frame,
        Rect::new(r.x + 70.0, r.y + 6.0, r.w - 110.0, 18.0),
        202,
        snap.gold,
    );
    frame.button(
        id::BAG_SORT,
        Rect::new(r.right() - 76.0, r.y + 4.0, 44.0, 20.0),
        203,
        "整理",
        state.hover == Some(id::BAG_SORT),
    );
    frame.button(
        id::PANEL_CLOSE,
        Rect::new(r.right() - 28.0, r.y + 4.0, 24.0, 20.0),
        203,
        "×",
        state.hover == Some(id::PANEL_CLOSE),
    );

    let filter_labels = ["全部", "装备", "消耗", "配方", "垃圾"];
    let fw = ((r.w - 16.0) / filter_labels.len() as f32).min(52.0);
    let fy = r.y + 28.0 + tab_h;
    for (i, label) in filter_labels.iter().enumerate() {
        let hid = HitId(id::BAG_FILTER_BASE.0 + i as u32);
        let fr = Rect::new(r.x + 8.0 + i as f32 * (fw + 2.0), fy, fw, 22.0);
        frame.button(
            hid,
            fr,
            204,
            label,
            state.bag_filter as usize == i || state.hover == Some(hid),
        );
    }

    if let Some(pages) = pages {
        if pages.len() > 1 {
            let tw = ((r.w - 16.0) / pages.len() as f32).min(56.0);
            for (i, p) in pages.iter().enumerate() {
                let hid = HitId(id::BAG_PAGE_BASE.0 + i as u32);
                let tr = Rect::new(r.x + 8.0 + i as f32 * (tw + 2.0), r.y + 28.0, tw, 24.0);
                let border = if i == page_i || state.hover == Some(hid) {
                    tokens::HOVER
                } else {
                    tokens::BORDER
                };
                frame.border_box(tr, 204, tokens::SLOT, border);
                if let Some(icon) = &p.icon {
                    frame.quads.push(crate::quad::Quad {
                        rect: Rect::new(tr.x + 2.0, tr.y + 2.0, 20.0, 20.0),
                        z: 205,
                        color: [1.0, 1.0, 1.0, 1.0],
                        texture: Some(tokens::icon(icon)),
                        text: None,
                    });
                    frame.label(
                        Rect::new(tr.x + 22.0, tr.y, tr.w - 24.0, tr.h),
                        205,
                        format!("{}", i),
                        10.0,
                        tokens::TEXT_DIM,
                        Align::Center,
                    );
                } else {
                    frame.label(tr, 205, p.title.clone(), 10.0, tokens::TEXT, Align::Center);
                }
                frame.hits.push(crate::quad::Hit {
                    id: hid,
                    rect: tr,
                    z: 206,
                });
            }
        }
    }

    let y0 = r.y + 28.0 + tab_h + filter_h;
    for i in 0..rows * cols {
        let c = i % cols;
        let row = i / cols;
        let sr = Rect::new(
            r.x + 8.0 + c as f32 * (slot + gap),
            y0 + row as f32 * (slot + gap),
            slot,
            slot,
        );
        let bag_match = slots
            .get(i)
            .map(|s| slot_matches_filter(s, state.bag_filter))
            .unwrap_or(true);
        frame.border_box_w(sr, 204, tokens::SLOT, tokens::BORDER, 2.0);
        if let Some(s) = slots.get(i) {
            let alpha = if bag_match { 1.0 } else { 0.35 };
            if let Some(icon) = &s.icon {
                frame.quads.push(crate::quad::Quad {
                    rect: sr.inset(2.0),
                    z: 205,
                    color: [1.0, 1.0, 1.0, alpha],
                    texture: Some(tokens::icon(icon)),
                    text: None,
                });
            }
            if s.count > 1 {
                frame.label(
                    Rect::new(sr.x, sr.bottom() - 12.0, sr.w - 2.0, 12.0),
                    206,
                    format!("{}", s.count),
                    10.0,
                    tokens::TEXT,
                    Align::Right,
                );
            }
            if state.hover == Some(HitId(id::BAG_BASE.0 + i as u32)) && !s.name.is_empty() {
                frame.label(
                    Rect::new(r.x + 8.0, r.bottom() - 16.0, r.w - 16.0, 14.0),
                    208,
                    s.name.clone(),
                    11.0,
                    tokens::HOVER,
                    Align::Left,
                );
            }
        }
        let skip_hit = slots
            .get(i)
            .is_some_and(|s| !s.empty && !bag_match);
        if !skip_hit {
            frame.hits.push(crate::quad::Hit {
                id: HitId(id::BAG_BASE.0 + i as u32),
                rect: sr,
                z: 207,
            });
        }
    }
}

fn slot_matches_filter(s: &crate::snapshot::BagSlot, filter: u8) -> bool {
    if s.empty {
        return true;
    }
    match filter {
        0 => true,
        1 => matches!(s.class, 2 | 4),
        2 => s.class == 0,
        3 => s.class == 9,
        4 => s.quality == 0,
        _ => true,
    }
}

fn paint_esc(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let w = 220.0;
    let h = 210.0;
    let r = Rect::new((snap.screen_w - w) * 0.5, (snap.screen_h - h) * 0.35, w, h);
    frame.border_box(r, 300, tokens::PANEL, tokens::BORDER);
    frame.label(
        Rect::new(r.x, r.y + 12.0, r.w, 22.0),
        302,
        "Soloroth",
        16.0,
        tokens::HOVER,
        Align::Center,
    );
    let items = [
        (id::ESC_OPTIONS, "选项"),
        (id::ESC_KEYBIND, "按键"),
        (id::ESC_LOGOUT, "返回角色"),
        (id::ESC_QUIT, "退出"),
        (id::ESC_RESUME, "继续"),
    ];
    for (i, (hid, label)) in items.iter().enumerate() {
        let br = Rect::new(r.x + 24.0, r.y + 44.0 + i as f32 * 30.0, r.w - 48.0, 26.0);
        frame.button(*hid, br, 304, label, state.hover == Some(*hid));
    }
}
