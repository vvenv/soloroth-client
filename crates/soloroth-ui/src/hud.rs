//! Core HUD: unit frames, action bar, xp/cast, bags, message log, minimap chrome.

use crate::product::hit as phit;
use crate::quad::{Align, Frame, HitId, Rect};
use crate::snapshot::Snapshot;
use crate::state::{id, UiState, UnitMenuKind};
use crate::tokens;

const Z_HUD: u32 = 100;
const Z_LOG: u32 = 80;
const Z_BARS: u32 = 120;
const Z_MM: u32 = 90;

/// Content inset from screen edges for corner HUD (matches action-bar pad).
pub const CORNER_PAD: f32 = 8.0;
/// Backdrop border that expands outside corner-panel content (command strip).
pub const CORNER_BORDER: f32 = 2.0;
/// Black chrome drawn outside the minimap tile.
pub const MINIMAP_CHROME: f32 = 3.0;

/// Distance from screen edge to the visual outer of corner HUD panels
/// (message log, command strip, minimap chrome).
pub fn corner_outer_pad() -> f32 {
    CORNER_PAD - CORNER_BORDER
}

/// Grid cell = screen_w / 128 (pfUI seat unit).
fn cell(snap: &Snapshot) -> f32 {
    (snap.screen_w / 128.0).max(1.0)
}

/// Solo/pfUI CENTER seat: `xpos`/`ypos` in cells (WoW y-up → screen y-down).
fn center_seat(snap: &Snapshot, xpos: f32, ypos: f32, w_cells: f32, h_cells: f32) -> Rect {
    let c = cell(snap);
    let fw = w_cells * c;
    let fh = h_cells * c;
    let cx = snap.screen_w * 0.5 + xpos * c;
    let cy = snap.screen_h * 0.5 - ypos * c;
    Rect::new(cx - fw * 0.5, cy - fh * 0.5, fw, fh)
}

/// Adapta/Solo minimap tile: 14 cells, top-right; chrome outer matches
/// [`corner_outer_pad`] (same edge distance as the bottom-corner panels).
pub fn minimap_seat(screen_w: f32) -> Rect {
    let c = (screen_w / 128.0).max(1.0);
    let size = 14.0 * c;
    let inset = corner_outer_pad() + MINIMAP_CHROME;
    Rect::new(screen_w - size - inset, inset, size, size)
}

fn minimap_rect(snap: &Snapshot) -> Rect {
    snap.minimap_rect
        .unwrap_or_else(|| minimap_seat(snap.screen_w))
}

pub fn paint(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    sync_unit_menu(state, snap);
    target_overhead(frame, snap);
    unit_frames(frame, state, snap);
    farm_bar(frame, state, snap);
    ach_toast(frame, snap);
    new_spell_toasts(frame, state, snap);
    message_log(frame, state, snap);
    let bar_top = action_bar(frame, state, snap);
    paint_chat_box(frame, state, snap, bar_top);
    xp_cast(frame, snap, bar_top);
    mirror_timers(frame, snap);
    minimap_chrome(frame, state, snap);
    paint_minimap_tele(frame, state);
    let mm_left_y = track_buttons(frame, state, snap);
    dungeon_progress_chip(frame, state, snap, mm_left_y);
    paint_unit_menu(frame, state, snap);
    paint_loot_fx(frame, snap);

    if state.bags_open {
        paint_bags(frame, state, snap);
    }
    if state.esc_open {
        paint_esc(frame, state, snap);
    }
}

/// Screen centre of the command-strip「背包」button (top-left slot).
pub fn bags_button_center(screen_w: f32, screen_h: f32) -> (f32, f32) {
    let (_face, _bw, slot, _gap) = action_metrics();
    let inset = CORNER_BORDER;
    let pad = CORNER_PAD;
    let (outer_w, outer_h) = command_strip_outer();
    let strip_w = outer_w - inset * 2.0;
    let strip_h = outer_h - inset * 2.0;
    let strip_x = screen_w - strip_w - pad;
    let strip_y = screen_h - strip_h - pad;
    let x0 = strip_x + inset;
    let y0 = strip_y + inset;
    (x0 + slot * 0.5, y0 + slot * 0.5)
}

/// Icons arcing from mid-screen into the bag button.
///
/// One snap = one acquisition; `lane` fans concurrent icons so a burst does not read as
/// several copies of the same item on a single rail.
fn paint_loot_fx(frame: &mut Frame, snap: &Snapshot) {
    if snap.loot_fx.is_empty() {
        return;
    }
    let (ex, ey) = bags_button_center(snap.screen_w, snap.screen_h);
    let sx0 = snap.screen_w * 0.5;
    let sy0 = snap.screen_h * 0.38;
    const Z_FX: u32 = 420;
    const LANE_SPREAD: f32 = 42.0;
    for (i, fx) in snap.loot_fx.iter().enumerate() {
        let t = fx.t.clamp(0.0, 1.0);
        // Ease-in toward the bag; slight upward arc; lane offset fades as it nears the bag.
        let ease = t * t;
        let spread = (1.0 - ease) * LANE_SPREAD * f32::from(fx.lane);
        let arc = (1.0 - t) * t * 4.0 * (-40.0);
        let sx = sx0 + spread;
        let sy = sy0 + spread * 0.25;
        let x = sx + (ex - sx) * ease;
        let y = sy + (ey - sy) * ease + arc;
        let size = 36.0 * (1.0 - 0.55 * ease);
        let alpha = 1.0 - ease.powf(1.4);
        let r = Rect::new(x - size * 0.5, y - size * 0.5, size, size);
        let border = tokens::quality_border(fx.quality);
        let z = Z_FX + (i as u32) * 3;
        frame.fill(r.outset(2.0), z, [border[0], border[1], border[2], alpha]);
        frame.textured(
            r,
            z + 1,
            [1.0, 1.0, 1.0, alpha],
            &tokens::icon(&fx.icon),
            Some(tokens::ICON_CROP),
        );
        if fx.count > 1 && alpha > 0.2 {
            let dig = format!("{}", fx.count);
            let font = (11.0 * (1.0 - 0.35 * ease)).max(8.0);
            frame.label_outlined(
                Rect::new(r.x, r.bottom() - font - 1.0, r.w - 1.0, font + 1.0),
                z + 2,
                &dig,
                font,
                [1.0, 1.0, 1.0, alpha],
                Align::Right,
            );
        }
    }
}

/// Icon under the cursor while a spell / bag / action is held (call after panels).
pub fn paint_drag_ghost(frame: &mut Frame, state: &UiState) {
    let Some(icon) = state.drag_icon.as_ref() else {
        return;
    };
    if state.drag.is_none() {
        return;
    }
    let Some((x, y)) = state.pointer else {
        return;
    };
    let size = 28.0;
    // Center on the pointer tip (finger / cursor hotspot), not offset SE of it.
    let r = Rect::new(x - size * 0.5, y - size * 0.5, size, size);
    let z = crate::state::Z_DRAG_GHOST;
    frame.border_box(r, z, tokens::SLOT, tokens::HOVER);
    frame.quads.push(crate::quad::Quad {
        rect: r.inset(1.0),
        z: z + 1,
        color: [1.0, 1.0, 1.0, 0.92],
        texture: Some(tokens::icon(icon)),
        uv: Some(tokens::ICON_CROP),
        text: None,
        corners: None,
    });
}

/// Drop the context menu if the target it named is gone / swapped.
fn sync_unit_menu(state: &mut UiState, snap: &Snapshot) {
    let Some(menu) = state.unit_menu.as_ref() else {
        return;
    };
    if menu.kind == UnitMenuKind::Target && (!snap.target.exists || snap.target.guid != menu.guid) {
        state.unit_menu = None;
    }
}

fn ach_toast(frame: &mut Frame, snap: &Snapshot) {
    let Some(title) = snap.achievements.toasts.first() else {
        return;
    };
    let w = 360.0_f32.min(snap.screen_w - 40.0);
    let content = Rect::new((snap.screen_w - w) * 0.5, 48.0, w, 48.0);
    frame.backdrop_shadow(content, 379, tokens::UF_BORDER);
    frame.backdrop(
        content,
        380,
        tokens::PANEL,
        tokens::HOVER,
        tokens::UF_BORDER,
    );
    let icon_r = Rect::new(content.x + 8.0, content.y + 8.0, 32.0, 32.0);
    frame.border_box(icon_r, 381, tokens::SLOT, tokens::HOVER);
    frame.quads.push(crate::quad::Quad {
        rect: icon_r.inset(2.0),
        z: 382,
        color: [1.0, 1.0, 1.0, 1.0],
        texture: Some(tokens::icon("INV_Misc_Ribbon_01")),
        uv: Some(tokens::ICON_CROP),
        text: None,
        corners: None,
    });
    frame.label_outlined(
        Rect::new(content.x + 48.0, content.y + 4.0, content.w - 56.0, 16.0),
        383,
        "成就达成",
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    frame.label_outlined(
        Rect::new(content.x + 48.0, content.y + 20.0, content.w - 56.0, 22.0),
        383,
        title.clone(),
        15.0,
        tokens::HOVER,
        Align::Left,
    );
}

/// Top-center stack of newly learned class spells (auto-trained on level-up).
/// Each row: draggable icon (onto the action bar) + name + panel-chrome × to dismiss.
fn new_spell_toasts(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    if snap.new_spells.is_empty() {
        return;
    }
    let w = 360.0_f32.min(snap.screen_w - 40.0);
    let row_h = 48.0;
    let gap = 6.0;
    // Sit just under the achievement toast when it is up, else at the same seat.
    let base_y = if snap.achievements.toasts.is_empty() {
        48.0
    } else {
        48.0 + row_h + gap
    };
    for (i, sp) in snap.new_spells.iter().enumerate() {
        let content = Rect::new(
            (snap.screen_w - w) * 0.5,
            base_y + i as f32 * (row_h + gap),
            w,
            row_h,
        );
        let z = 379 + i as u32;
        frame.backdrop_shadow(content, z, tokens::UF_BORDER);
        frame.backdrop(
            content,
            z + 1,
            tokens::PANEL,
            tokens::HOVER,
            tokens::UF_BORDER,
        );

        // Icon (drag source) — same well as list rows / panel chrome, gold only on hover.
        let icon_r = Rect::new(content.x + 8.0, content.y + 8.0, 32.0, 32.0);
        let icon_id = HitId(id::NEW_SPELL_ICON_BASE.0 + i as u32);
        let icon_hover = state.hover == Some(icon_id);
        frame.border_box(
            icon_r,
            z + 2,
            tokens::SLOT,
            if icon_hover {
                tokens::HOVER
            } else {
                tokens::BORDER
            },
        );
        if let Some(icon) = &sp.icon {
            frame.quads.push(crate::quad::Quad {
                rect: icon_r.inset(1.0),
                z: z + 3,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                uv: Some(tokens::ICON_CROP),
                text: None,
                corners: None,
            });
        }
        frame.hits.push(crate::quad::Hit {
            id: icon_id,
            rect: icon_r,
            z: z + 4,
        });

        frame.label_outlined(
            Rect::new(content.x + 48.0, content.y + 4.0, content.w - 56.0, 16.0),
            z + 5,
            "新法术",
            11.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        frame.label_outlined(
            Rect::new(content.x + 48.0, content.y + 20.0, content.w - 56.0, 22.0),
            z + 5,
            sp.name.clone(),
            15.0,
            tokens::HOVER,
            Align::Left,
        );

        // Same geometric red × as stacked panel title chrome.
        let close = Rect::new(content.right() - 26.0, content.y + 6.0, 20.0, 20.0);
        let close_id = HitId(id::NEW_SPELL_X_BASE.0 + i as u32);
        crate::chrome::paint_close_button(
            frame,
            close_id,
            close,
            z + 5,
            state.hover == Some(close_id),
        );
    }
}

/// Left of the minimap: Find Herbs / Find Minerals. Active ones get a yellow inner border.
/// Returns the Y just below the last painted button (for stacking the dungeon chip).
fn track_buttons(frame: &mut Frame, state: &UiState, snap: &Snapshot) -> f32 {
    let mm = minimap_rect(snap);
    let size = 24.0;
    let gap = 4.0;
    let x = mm.x - size - 8.0;
    let mut y = mm.y;
    let entries = [
        (&snap.track_herbs, id::TRACK_HERBS),
        (&snap.track_minerals, id::TRACK_MINERALS),
    ];
    for (btn, hid) in entries {
        if !btn.known {
            continue;
        }
        let r = Rect::new(x, y, size, size);
        let hover = state.hover == Some(hid);
        let outer = if hover { tokens::HOVER } else { tokens::BORDER };
        // Black (or gold-on-hover) outer ring.
        frame.border_box_w(r, Z_MM + 10, tokens::SLOT, outer, 1.0);
        let face = if btn.active {
            // Yellow inner border marks the active tracking spell.
            let ring = r.inset(1.0);
            frame.border_box_w(ring, Z_MM + 11, tokens::SLOT, tokens::HOVER, 1.5);
            ring.inset(1.5)
        } else {
            r.inset(1.0)
        };
        if let Some(icon) = &btn.icon {
            frame.quads.push(crate::quad::Quad {
                rect: face,
                z: Z_MM + 13,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                uv: Some(tokens::ICON_CROP),
                text: None,
                corners: None,
            });
        }
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: r,
            z: Z_MM + 14,
        });
        y += size + gap;
    }
    if y > mm.y {
        y + 4.0
    } else {
        mm.y + 36.0
    }
}

/// Left of the minimap: killed/total bosses while inside an instance.
fn dungeon_progress_chip(frame: &mut Frame, state: &UiState, snap: &Snapshot, y: f32) {
    if !snap.dungeon.active || snap.dungeon.bosses.is_empty() {
        return;
    }
    let mm = minimap_rect(snap);
    let killed = snap.dungeon.bosses.iter().filter(|b| b.down).count();
    let total = snap.dungeon.bosses.len();
    let size = 28.0;
    let r = Rect::new(mm.x - size - 8.0, y, size, size);
    let hid = crate::state::id::DUNGEON_PROGRESS;
    let hover = state.hover == Some(hid) || state.dungeon_progress_open;
    frame.backdrop(
        r.inset(tokens::UF_BORDER),
        Z_MM + 10,
        tokens::PANEL,
        if hover { tokens::HOVER } else { tokens::BORDER },
        tokens::UF_BORDER,
    );
    frame.label_outlined(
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
        let content = lr.inset(tokens::UF_BORDER);
        frame.backdrop_shadow(content, Z_MM + 19, tokens::UF_BORDER);
        frame.backdrop(
            content,
            Z_MM + 20,
            tokens::PANEL,
            tokens::BORDER,
            tokens::UF_BORDER,
        );
        frame.label_outlined(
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
                tokens::HOVER
            } else {
                tokens::TEXT
            };
            frame.label_outlined(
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

/// Compact Adapta HP strip above the projected overhead point (no hit target).
///
/// Stock V-plates hang *down* from this point and replace the name; we keep the
/// floating name, so the bar sits *above* it (y-down: smaller y).
fn target_overhead(frame: &mut Frame, snap: &Snapshot) {
    let Some(oh) = &snap.target_overhead else {
        return;
    };
    if oh.health_max <= 0.0 {
        return;
    }
    let c = cell(snap);
    let w = (18.0 * c).clamp(120.0, 200.0);
    let h = (1.6 * c).clamp(12.0, 18.0);
    let gap = 4.0;
    let r = Rect::new(oh.x - w * 0.5, oh.y - h - gap, w, h);
    let z = Z_HUD + 40;
    let frac = (oh.health / oh.health_max).clamp(0.0, 1.0);
    frame.backdrop(r, z, tokens::UNIT_BG, tokens::BORDER, tokens::UF_BORDER);
    if frac > 0.0 {
        frame.textured(
            Rect::new(r.x, r.y, r.w * frac, r.h),
            z + 2,
            tokens::reaction_health(oh.reaction),
            tokens::BAR_TEX,
            None,
        );
    }
    frame.label_outlined(
        r.inset(2.0),
        z + 4,
        format!("{:.0}/{:.0}", oh.health, oh.health_max),
        (h * 0.7).clamp(9.0, 12.0),
        tokens::TEXT,
        Align::Center,
    );
}

fn unit_frames(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    // Solo Adapta seats: player/target flanking screen center; party row under player.
    let uf = center_seat(snap, -16.0, -15.0, 18.0, 2.8);
    unit_frame(
        frame,
        state,
        snap,
        uf,
        Z_HUD,
        &snap.player,
        "Player",
        id::UNIT_PLAYER,
        id::AURA_BASE.0,
    );
    if snap.pet.exists {
        let pet = center_seat(snap, 0.0, -14.0, 10.0, 2.0);
        unit_frame(
            frame,
            state,
            snap,
            pet,
            Z_HUD,
            &snap.pet,
            "Pet",
            id::UNIT_PET,
            id::AURA_BASE.0 + 64,
        );
    }
    // Party: compact frames in one horizontal row under the player (below aura strip);
    // each member's target sits in a thinner row directly underneath.
    let c = cell(snap);
    let party_h = 2.0 * c;
    let party_tgt_h = 1.5 * c;
    let party_gap = 0.3 * c;
    let party_y = uf.bottom() + 4.0 * c;
    let present: Vec<(usize, _)> = snap
        .party
        .iter()
        .enumerate()
        .filter(|(_, p)| p.exists)
        .collect();
    if !present.is_empty() {
        let n = present.len() as f32;
        let party_w = ((uf.w - party_gap * (n - 1.0)) / n).max(6.0 * c);
        let mut px = uf.x;
        for (i, p) in present {
            unit_frame(
                frame,
                state,
                snap,
                Rect::new(px, party_y, party_w, party_h),
                Z_HUD,
                p,
                &format!("Party{}", i + 1),
                HitId(id::UNIT_PARTY_BASE.0 + i as u32),
                id::AURA_BASE.0 + 96 + (i as u32) * 8,
            );
            if let Some(t) = snap.party_targets.get(i).filter(|t| t.exists) {
                unit_frame(
                    frame,
                    state,
                    snap,
                    Rect::new(px, party_y + party_h + 0.25 * c, party_w, party_tgt_h),
                    Z_HUD,
                    t,
                    "?",
                    HitId(id::UNIT_PARTY_TARGET_BASE.0 + i as u32),
                    // Display-only; CancelAura map does not cover these.
                    id::AURA_BASE.0 + 200,
                );
            }
            px += party_w + party_gap;
        }
    }
    if snap.target.exists {
        let tr = center_seat(snap, 16.0, -15.0, 18.0, 2.8);
        unit_frame(
            frame,
            state,
            snap,
            tr,
            Z_HUD,
            &snap.target,
            "Target",
            id::UNIT_TARGET,
            id::AURA_BASE.0 + 32,
        );
        if snap.targettarget.exists {
            let tot_w = 12.0 * c;
            let tot_h = 2.2 * c;
            let tot = Rect::new(
                tr.right() + 0.4 * c,
                tr.y + (tr.h - tot_h) * 0.5,
                tot_w,
                tot_h,
            );
            unit_frame(
                frame,
                state,
                snap,
                tot,
                Z_HUD,
                &snap.targettarget,
                "ToT",
                id::UNIT_TARGETTARGET,
                id::AURA_BASE.0 + 160,
            );
        }
    }
}

/// Classic UnitPopup stand-in: right-click a unit frame → Adapta dropdown.
fn paint_unit_menu(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let Some(menu) = state.unit_menu.as_ref() else {
        return;
    };
    let rows: &[(HitId, &str)] = match menu.kind {
        UnitMenuKind::Player => &[
            (id::UNIT_MENU_BOTS_FILL2, "两人"),
            (id::UNIT_MENU_BOTS_FILL3, "三人"),
            (id::UNIT_MENU_BOTS_DISMISS, "解散"),
            (id::UNIT_MENU_RESET, "重置副本"),
            (id::UNIT_MENU_CANCEL, "取消"),
        ],
        UnitMenuKind::Target => &[
            (id::UNIT_MENU_INSPECT, "观察"),
            (id::UNIT_MENU_INVITE, "邀请"),
            (id::UNIT_MENU_FOLLOW, "跟随"),
            (id::UNIT_MENU_CANCEL, "取消"),
        ],
    };
    let row_h = 22.0;
    let pad = 6.0;
    let title_h = 20.0;
    let w = menu.anchor.w.clamp(140.0, 180.0);
    let h = pad + title_h + rows.len() as f32 * row_h + pad;
    let mut x = menu.anchor.x;
    let mut y = menu.anchor.bottom() + 4.0;
    if x + w > snap.screen_w - 4.0 {
        x = (snap.screen_w - w - 4.0).max(0.0);
    }
    if y + h > snap.screen_h - 4.0 {
        y = (menu.anchor.y - h - 4.0).max(0.0);
    }
    let r = Rect::new(x, y, w, h);
    let z = crate::state::Z_POPUP;
    let content = r.inset(tokens::UF_BORDER);
    frame.backdrop_shadow(content, z, tokens::UF_BORDER);
    frame.backdrop(
        content,
        z + 1,
        tokens::PANEL,
        tokens::BORDER,
        tokens::UF_BORDER,
    );
    frame.label_outlined(
        Rect::new(r.x + 8.0, r.y + pad, r.w - 16.0, title_h),
        z + 3,
        &menu.title,
        12.0,
        tokens::HOVER,
        Align::Center,
    );
    for (i, (hid, label)) in rows.iter().enumerate() {
        let br = Rect::new(
            r.x + 8.0,
            r.y + pad + title_h + i as f32 * row_h,
            r.w - 16.0,
            row_h - 2.0,
        );
        let hover = state.hovering(*hid, br);
        frame.button(*hid, br, z + 4, label, hover);
    }
}

fn unit_frame(
    frame: &mut Frame,
    state: &UiState,
    snap: &Snapshot,
    rect: Rect,
    z: u32,
    u: &crate::snapshot::UnitSnap,
    fallback: &str,
    unit_hit: HitId,
    aura_base: u32,
) {
    let c = cell(snap);
    let hover = state.hover == Some(unit_hit);
    let bw = tokens::UF_BORDER;
    // Adapta: no outer panel — hp + power each have their own CreateBackdrop.
    // pspace = -1 → power tucked under hp with one border of gap.
    let power_h = (0.48 * c).max(4.0);
    let gap = bw; // ~ -1 * pixel spacing after both borders
    let hp_h = (rect.h - power_h - gap).max(6.0);
    let hp_r = Rect::new(rect.x, rect.y, rect.w, hp_h);
    let pw_r = Rect::new(rect.x, hp_r.bottom() + gap, rect.w, power_h);

    let border = if hover {
        tokens::HOVER
    } else if u.in_combat {
        tokens::COMBAT_BORDER
    } else {
        tokens::BORDER
    };
    let hp_frac = if u.health_max > 0.0 {
        u.health / u.health_max
    } else {
        0.0
    };
    let pw_frac = if u.power_max > 0.0 {
        u.power / u.power_max
    } else {
        0.0
    };

    // Health: custom bg well + textured fill.
    frame.backdrop(hp_r, z, tokens::UNIT_BG, border, bw);
    if hp_frac > 0.0 {
        frame.textured(
            Rect::new(hp_r.x, hp_r.y, hp_r.w * hp_frac, hp_r.h),
            z + 2,
            tokens::HEALTH,
            tokens::BAR_TEX,
            None,
        );
    }
    let name = if u.name.is_empty() {
        fallback.to_string()
    } else if u.level > 0 {
        format!("{}  {}", u.name, u.level)
    } else {
        u.name.clone()
    };
    let name_color = tokens::class_color(u.class_id);
    let font = (hp_r.h * 0.55).clamp(9.0, 12.0);
    frame.label_outlined(
        Rect::new(hp_r.x + 3.0, hp_r.y, hp_r.w * 0.55 - 4.0, hp_r.h),
        z + 4,
        name,
        font,
        name_color,
        Align::Left,
    );
    if u.health_max > 0.0 {
        frame.label_outlined(
            Rect::new(hp_r.x + hp_r.w * 0.45, hp_r.y, hp_r.w * 0.55 - 3.0, hp_r.h),
            z + 4,
            format!("{:.0}/{:.0}", u.health, u.health_max),
            font,
            tokens::TEXT,
            Align::Right,
        );
    }

    frame.backdrop(pw_r, z, tokens::UNIT_BG, border, bw);
    if pw_frac > 0.0 {
        frame.textured(
            Rect::new(pw_r.x, pw_r.y, pw_r.w * pw_frac, pw_r.h),
            z + 2,
            tokens::power_color(u.power_type),
            tokens::BAR_TEX,
            None,
        );
    }
    if u.power_max > 0.0 {
        frame.label_outlined(
            pw_r,
            z + 4,
            format!("{:.0}/{:.0}", u.power, u.power_max),
            (power_h * 0.9).clamp(7.0, 10.0),
            tokens::TEXT,
            Align::Center,
        );
    }

    let hit_r = Rect::new(
        rect.x - bw,
        rect.y - bw,
        rect.w + 2.0 * bw,
        rect.h + 2.0 * bw,
    );
    frame.hits.push(crate::quad::Hit {
        id: unit_hit,
        rect: hit_r,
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
    harmful.truncate(8);
    if helpful.is_empty() && harmful.is_empty() {
        return;
    }
    let sz = 18.0;
    let gap = 2.0;
    // Adapta: one strip under the power bar, same z-band as the unit frame
    // (not elevated above peer HUD / later party frames). Buffs left→right,
    // debuffs right→left on the same row; a second row only when both sides
    // would collide in the middle.
    let y0 = frame_rect.bottom() + tokens::UF_BORDER;
    let helpful_w = if helpful.is_empty() {
        0.0
    } else {
        let n = helpful.len() as f32;
        n * sz + (n - 1.0) * gap
    };
    let harmful_w = if harmful.is_empty() {
        0.0
    } else {
        let n = harmful.len() as f32;
        n * sz + (n - 1.0) * gap
    };
    let same_row =
        helpful.is_empty() || harmful.is_empty() || helpful_w + harmful_w + gap <= frame_rect.w;
    let mut idx = 0u32;
    for (list, border, right_align, row) in [
        (&helpful, [0.25, 0.55, 0.95, 1.0], false, 0u8),
        (
            &harmful,
            [0.85, 0.2, 0.2, 1.0],
            true,
            if same_row { 0u8 } else { 1u8 },
        ),
    ] {
        if list.is_empty() {
            continue;
        }
        let y = y0 + row as f32 * (sz + gap);
        let n = list.len() as f32;
        let row_w = n * sz + (n - 1.0) * gap;
        let x0 = if right_align {
            (frame_rect.right() - row_w).max(frame_rect.x)
        } else {
            frame_rect.x
        };
        for (i, a) in list.iter().enumerate() {
            let r = Rect::new(x0 + i as f32 * (sz + gap), y, sz, sz);
            let hid = HitId(aura_base + idx);
            idx += 1;
            let hov = state.hover == Some(hid);
            // Same band as unit_frame content (z..z+8); stay under later peer frames.
            frame.border_box(
                r,
                z + 5,
                tokens::SLOT,
                if hov { tokens::HOVER } else { border },
            );
            if let Some(icon) = &a.icon {
                frame.quads.push(crate::quad::Quad {
                    rect: r.inset(1.0),
                    z: z + 6,
                    color: [1.0, 1.0, 1.0, 1.0],
                    texture: Some(tokens::icon(icon)),
                    uv: Some(tokens::ICON_CROP),
                    text: None,
                    corners: None,
                });
            }
            // Duration pie: darken from the top as time runs out.
            if a.remaining_frac > 0.02 && a.remaining_frac < 0.98 {
                let cover = (1.0 - a.remaining_frac).clamp(0.0, 1.0);
                let oh = r.h * cover;
                frame.fill(Rect::new(r.x, r.y, r.w, oh), z + 7, [0.0, 0.0, 0.0, 0.45]);
            }
            if a.stacks > 1 {
                frame.label_outlined(
                    Rect::new(r.x, r.bottom() - 11.0, r.w - 1.0, 11.0),
                    z + 7,
                    format!("{}", a.stacks),
                    9.0,
                    tokens::TEXT,
                    Align::Right,
                );
            }
            // Adaptive unit: hours → minutes → seconds (h / m / s).
            if let Some(secs) = a.remaining_secs {
                frame.label_outlined(
                    Rect::new(r.x - 4.0, r.bottom() - 1.0, r.w + 8.0, 10.0),
                    z + 7,
                    format_aura_remaining(secs),
                    8.0,
                    tokens::TEXT,
                    Align::Center,
                );
            }
            frame.hits.push(crate::quad::Hit {
                id: hid,
                rect: r,
                z: z + 7,
            });
        }
    }
}

/// Buff/debuff countdown: hour / minute / second by magnitude (`12s`, `3m`, `2h`).
pub fn format_aura_remaining(secs: u32) -> String {
    if secs >= 3600 {
        format!("{}h", secs / 3600)
    } else if secs >= 60 {
        format!("{}m", secs / 60)
    } else {
        format!("{}s", secs)
    }
}

#[cfg(test)]
mod aura_remaining_tests {
    use super::format_aura_remaining;

    #[test]
    fn adaptive_units() {
        assert_eq!(format_aura_remaining(0), "0s");
        assert_eq!(format_aura_remaining(59), "59s");
        assert_eq!(format_aura_remaining(60), "1m");
        assert_eq!(format_aura_remaining(3599), "59m");
        assert_eq!(format_aura_remaining(3600), "1h");
        assert_eq!(format_aura_remaining(10 * 3600), "10h");
    }
}

/// Top-center farm dropdown: compact icon trigger (always visible) + option list when open.
/// Hover tooltip shows stats only while a session is active; idle shows nothing
/// (see [`crate::lib::farm_active_tooltip`]).
fn farm_bar(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let f = &snap.farm;
    // Small square trigger; the old 28px block crowded the top-center edge.
    let size = 20.0;
    let r = Rect::new((snap.screen_w - size) * 0.5, 8.0, size, size);
    let content = r.inset(tokens::UF_BORDER);
    frame.backdrop_shadow(content, Z_HUD + 39, tokens::UF_BORDER);
    frame.backdrop(
        content,
        Z_HUD + 40,
        tokens::PANEL,
        tokens::BORDER,
        tokens::UF_BORDER,
    );

    // Icon: same `Ability_Rogue_Sprint` glyph used by the old strip button.
    let icon_rect = r.inset(1.5);
    frame.quads.push(crate::quad::Quad {
        rect: icon_rect,
        z: Z_HUD + 41,
        color: [1.0, 1.0, 1.0, if f.active { 1.0 } else { 0.75 }],
        texture: Some(tokens::icon("Ability_Rogue_Sprint")),
        uv: Some(tokens::ICON_CROP),
        text: None,
        corners: None,
    });
    // Tiny chevron under the icon keeps the dropdown discoverable.
    let open = state.farm_open;
    let chevron = if open { "▴" } else { "▾" };
    frame.label_outlined(
        Rect::new(r.x, r.bottom() - 9.0, r.w, 9.0),
        Z_HUD + 42,
        chevron,
        7.5,
        tokens::TEXT_DIM,
        Align::Center,
    );
    // Whole trigger is the dropdown hit.
    frame.hits.push(crate::quad::Hit {
        id: id::FARM_DROPDOWN,
        rect: r,
        z: Z_HUD + 43,
    });

    if open {
        paint_farm_dropdown(frame, state, snap, r);
    }
}

/// Option list below the farm trigger: mirrors [`crate::product::FARM_BTNS`].
/// Wide enough for CJK labels; centered under the (narrow) icon trigger.
fn paint_farm_dropdown(frame: &mut Frame, state: &UiState, snap: &Snapshot, anchor: Rect) {
    const ROW_H: f32 = 26.0;
    const PAD: f32 = 6.0;
    let gap = crate::chrome::GAP_TIGHT;
    let items = crate::product::FARM_BTNS;
    // ~4 CJK glyphs at 12px + side pad. Wider than the icon trigger.
    let w = 120.0;
    let h = PAD * 2.0 + items.len() as f32 * ROW_H + (items.len() as f32 - 1.0) * gap;
    // Center horizontally on the trigger; flip if it would run off-screen.
    let mut x = anchor.x + (anchor.w - w) * 0.5;
    let mut y = anchor.bottom() + 4.0;
    if x < 4.0 {
        x = 4.0;
    }
    if x + w > snap.screen_w - 4.0 {
        x = (snap.screen_w - w - 4.0).max(0.0);
    }
    if y + h > snap.screen_h - 4.0 {
        y = (anchor.y - h - 4.0).max(0.0);
    }
    let r = Rect::new(x, y, w, h);
    let z = crate::state::Z_POPUP;
    let content = r.inset(tokens::UF_BORDER);
    frame.backdrop_shadow(content, z, tokens::UF_BORDER);
    frame.backdrop(
        content,
        z + 1,
        tokens::PANEL,
        tokens::BORDER,
        tokens::UF_BORDER,
    );
    for (i, b) in items.iter().enumerate() {
        let br = Rect::new(
            r.x + PAD,
            r.y + PAD + i as f32 * (ROW_H + gap),
            r.w - PAD * 2.0,
            ROW_H,
        );
        let hid = HitId(crate::product::hit::FARM.0 + i as u32);
        let hover = state.hovering(hid, br);
        frame.button(hid, br, z + 4, b.zh, hover);
    }
}

fn message_log(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    let (w, h) = message_log_outer();
    // Same screen-edge inset as the command strip's visual outer.
    let edge = corner_outer_pad();
    let r = Rect::new(edge, snap.screen_h - h - edge, w, h);
    let content = r.inset(tokens::UF_BORDER);
    frame.backdrop(
        content,
        Z_LOG,
        tokens::CHAT,
        tokens::BORDER,
        tokens::UF_BORDER,
    );
    // Full panel hit so wheel / hover work even with few lines.
    frame.hits.push(crate::quad::Hit {
        id: id::MESSAGE_LOG,
        rect: content,
        z: Z_LOG + 1,
    });

    const FONT: f32 = 11.0;
    const LINE_H: f32 = 15.0;
    const PAD_X: f32 = 8.0;
    const PAD_Y: f32 = 5.0;
    // Reserve a right gutter so text does not jump when arrows appear.
    const GUTTER: f32 = 16.0;

    let max_lines = ((content.h - PAD_Y * 2.0) / LINE_H).floor().max(1.0) as usize;
    state.log_page = max_lines;
    sync_log_scroll(state, snap.log.len(), max_lines);
    let max_scroll = snap.log.len().saturating_sub(max_lines);
    let scroll = state.log_scroll.min(max_scroll);
    state.log_scroll = scroll;
    let end = snap.log.len().saturating_sub(scroll);
    let start = end.saturating_sub(max_lines);

    let text_w = (content.w - PAD_X * 2.0 - GUTTER).max(24.0);
    // One TextRun per log line; the host's real wrap kernel lays it into `wrap_rows` stacked rows
    // inside a tall rect (top-aligned). soloroth-ui no longer guesses where to break.
    let mut painted_rows = 0;
    for line in &snap.log[start..end] {
        let rows = line.wrap_rows.max(1);
        frame.label_outlined_top(
            Rect::new(
                content.x + PAD_X,
                content.y + PAD_Y + painted_rows as f32 * LINE_H,
                text_w,
                rows as f32 * LINE_H,
            ),
            Z_LOG + 3,
            line.text.clone(),
            FONT,
            tokens::TEXT,
            Align::Left,
        );
        painted_rows += rows;
        if painted_rows >= max_lines {
            break;
        }
    }

    let hovering = matches!(
        state.hover,
        Some(id::MESSAGE_LOG) | Some(id::LOG_SCROLL_UP) | Some(id::LOG_SCROLL_DOWN)
    );
    if hovering && max_scroll > 0 {
        let aw = 14.0;
        let ah = 14.0;
        let ax = content.right() - aw - 2.0;
        let up = Rect::new(ax, content.y + PAD_Y, aw, ah);
        let down = Rect::new(ax, content.bottom() - ah - PAD_Y, aw, ah);
        let can_up = scroll < max_scroll;
        let can_down = scroll > 0;
        frame.button_enabled(
            id::LOG_SCROLL_UP,
            up,
            Z_LOG + 6,
            "▲",
            state.hover == Some(id::LOG_SCROLL_UP),
            can_up,
        );
        frame.button_enabled(
            id::LOG_SCROLL_DOWN,
            down,
            Z_LOG + 6,
            "▼",
            state.hover == Some(id::LOG_SCROLL_DOWN),
            can_down,
        );
    }
}

/// New messages pin the view to the bottom (scroll into view); only explicit
/// wheel / arrow scrolling lifts the view up, and `log_scroll` keeps the
/// absolute window stable on later messages while scrolled up.
fn sync_log_scroll(state: &mut UiState, len: usize, page: usize) {
    if len > state.log_len_seen {
        let added = len - state.log_len_seen;
        if state.log_scroll > 0 {
            state.log_scroll = state.log_scroll.saturating_add(added);
            // Reached the newest line? New messages push the window back down.
            if state.log_scroll >= len.saturating_sub(page.max(1)) {
                state.log_scroll = 0;
            }
        }
    }
    state.log_len_seen = len;
    let max_scroll = len.saturating_sub(page.max(1));
    state.log_scroll = state.log_scroll.min(max_scroll);
}

/// Shared action-slot metrics (Adapta icon 17 + border 4).
/// Also used by the bottom-right command strip so its icons match MultiBarRight.
pub(crate) fn action_metrics() -> (f32, f32, f32, f32) {
    let face = 17.0;
    let border_w = 3.0;
    let slot = face + border_w * 2.0;
    let gap = 1.0;
    (face, border_w, slot, gap)
}

/// Visual outer W×H of the bottom-right 6×2 command strip
/// (icon grid + inner pad + pfUI backdrop border).
pub(crate) fn command_strip_outer() -> (f32, f32) {
    let (_face, _bw, slot, gap) = action_metrics();
    let pad = 2.0;
    let border = 2.0;
    let cols = 6.0;
    let grid_w = cols * slot + (cols - 1.0) * gap;
    let grid_h = slot * 2.0 + gap;
    (grid_w + (pad + border) * 2.0, grid_h + (pad + border) * 2.0)
}

/// Bottom-left message log outer size: wider than the command strip so shout /
/// system lines fit on one row; height is tuned for readability (≈5 lines).
pub fn message_log_outer() -> (f32, f32) {
    // ~28 CJK glyphs at 11px + pad + scroll gutter.
    // 5 lines × 15px line height + 2×5px Y pad + 2×1px backdrop inset + 2×1px UF border ≈ 92px.
    (320.0, 92.0)
}

/// Bottom action cluster: left 6×3 + main + 主上 + right 6×3.
/// Returns the top y of **主上** (XP / Enter chat seat above it — not the taller side bars).
fn action_bar(frame: &mut Frame, state: &UiState, snap: &Snapshot) -> f32 {
    let (_face, border_w, slot, gap) = action_metrics();
    let main_w = 12.0 * slot + 11.0 * gap;
    // Side bars: 6 columns × 3 rows (flanking MultiBar).
    // 6 格 + 5 个内部间隙（与 paint_action_grid 的 cols=6 一致）。
    let side_w = 6.0 * slot + 5.0 * gap;
    let side_h = 3.0 * slot + 2.0 * gap;
    let cluster_gap = 6.0;
    let pad = CORNER_PAD;
    let bar_gap = 3.0;
    let total_w = side_w + cluster_gap + main_w + cluster_gap + side_w;
    let left_x = (snap.screen_w - total_w) * 0.5;
    let main_x = left_x + side_w + cluster_gap;
    let right_x = main_x + main_w + cluster_gap;
    let ay_main = snap.screen_h - slot - pad;
    let ay_up = ay_main - slot - bar_gap;
    let ay_side = snap.screen_h - side_h - pad;

    // Left MultiBarLeft → UI 24..42 as 6×3.
    paint_action_grid(
        frame, state, snap, left_x, ay_side, 6, 3, 24, border_w, slot, gap, false,
    );
    // 主上 MultiBarBottomLeft → UI 12..24.
    for i in 0..12u32 {
        let r = Rect::new(main_x + i as f32 * (slot + gap), ay_up, slot, slot);
        paint_action_slot(frame, state, snap, r, 12 + i, border_w, false);
    }
    // Main bar UI 0..12.
    for i in 0..12u32 {
        let r = Rect::new(main_x + i as f32 * (slot + gap), ay_main, slot, slot);
        paint_action_slot(frame, state, snap, r, i, border_w, true);
    }
    // Right MultiBarRight → UI 42..60 as 6×3.
    paint_action_grid(
        frame, state, snap, right_x, ay_side, 6, 3, 42, border_w, slot, gap, false,
    );

    ay_up
}

fn paint_action_grid(
    frame: &mut Frame,
    state: &UiState,
    snap: &Snapshot,
    x0: f32,
    y0: f32,
    cols: u32,
    rows: u32,
    ui_base: u32,
    border_w: f32,
    slot: f32,
    gap: f32,
    hotkeys: bool,
) {
    for row in 0..rows {
        for col in 0..cols {
            let i = ui_base + row * cols + col;
            let r = Rect::new(
                x0 + col as f32 * (slot + gap),
                y0 + row as f32 * (slot + gap),
                slot,
                slot,
            );
            paint_action_slot(frame, state, snap, r, i, border_w, hotkeys);
        }
    }
}

fn paint_action_slot(
    frame: &mut Frame,
    state: &UiState,
    snap: &Snapshot,
    r: Rect,
    ui_i: u32,
    border_w: f32,
    hotkeys: bool,
) {
    let hid = HitId(id::ACTION_BASE.0 + ui_i);
    let hover = state.hover == Some(hid);
    let pressed = state.action_pressed == Some(ui_i)
        || snap.actions.get(ui_i as usize).is_some_and(|a| a.pressed);
    let out_of_range = snap
        .actions
        .get(ui_i as usize)
        .and_then(|a| a.in_range)
        .is_some_and(|ok| !ok);
    let empty = snap
        .actions
        .get(ui_i as usize)
        .map(|a| a.icon.is_none())
        .unwrap_or(true);
    // Ghost empty wells while a payload is held (classic ShowGrid).
    let drop_target = state.drag.is_some() && (hover || empty);
    let border = if pressed {
        [1.0, 0.85, 0.35, 1.0]
    } else if out_of_range {
        [0.9, 0.15, 0.15, 1.0]
    } else if hover || drop_target {
        tokens::HOVER
    } else {
        tokens::BORDER
    };
    let well = if pressed {
        [0.22, 0.18, 0.08, 0.95]
    } else {
        tokens::SLOT
    };
    let bw = if pressed { border_w + 1.0 } else { border_w };
    frame.border_box_w(r, Z_BARS, well, border, bw);
    if let Some(a) = snap.actions.get(ui_i as usize) {
        if let Some(icon) = &a.icon {
            let alpha = if a.usable { 1.0 } else { 0.35 };
            let face_r = r.inset(border_w);
            frame.quads.push(crate::quad::Quad {
                rect: face_r,
                z: Z_BARS + 2,
                color: [1.0, 1.0, 1.0, alpha],
                texture: Some(tokens::icon(icon)),
                uv: Some(tokens::ICON_CROP),
                text: None,
                corners: None,
            });
            if a.oom {
                frame.fill(face_r, Z_BARS + 2, [0.2, 0.35, 0.75, 0.35]);
            }
            if pressed {
                frame.fill(face_r, Z_BARS + 3, [1.0, 0.9, 0.4, 0.22]);
            }
            if a.cooldown > 0.05 {
                let cover = a.cooldown.clamp(0.0, 1.0);
                let oh = face_r.h * cover;
                frame.fill(
                    Rect::new(face_r.x, face_r.y + (face_r.h - oh), face_r.w, oh),
                    Z_BARS + 4,
                    [0.0, 0.0, 0.0, 0.55],
                );
            }
            // Consumable / ammo / spell-reagent count (bottom-right); hotkeys stay top-left.
            if a.show_count {
                frame.label_outlined(
                    Rect::new(r.x, r.bottom() - 12.0, r.w - 2.0, 12.0),
                    Z_BARS + 5,
                    format!("{}", a.count),
                    10.0,
                    tokens::TEXT,
                    Align::Right,
                );
            }
        }
        if hotkeys {
            let hotkey = match ui_i {
                9 => "0".into(),
                10 => "-".into(),
                11 => "=".into(),
                n if n < 9 => format!("{}", n + 1),
                _ => String::new(),
            };
            if !hotkey.is_empty() {
                frame.label_outlined(
                    Rect::new(r.x + 2.0, r.y + 1.0, r.w * 0.5, 11.0),
                    Z_BARS + 5,
                    hotkey,
                    9.0,
                    tokens::TEXT_DIM,
                    Align::Left,
                );
            }
        }
    }
    frame.hits.push(crate::quad::Hit {
        id: hid,
        rect: r,
        z: Z_BARS + 6,
    });
}

/// Breath / fatigue / feign bars — stock MirrorTimer seat near the top centre.
fn mirror_timers(frame: &mut Frame, snap: &Snapshot) {
    if snap.mirror_timers.is_empty() {
        return;
    }
    let bar_w = 220.0;
    let bar_h = 16.0;
    let gap = 4.0;
    let cx = snap.screen_w * 0.5;
    let mut y = snap.screen_h * 0.08;
    let font = 12.0;
    let pad = 4.0;
    for timer in &snap.mirror_timers {
        let bar_r = Rect::new(cx - bar_w * 0.5, y, bar_w, bar_h);
        let tint = tokens::mirror_timer_color(timer.kind);
        frame.bar(bar_r, Z_BARS + 20, timer.frac, tint);
        frame.label_outlined(
            Rect::new(bar_r.x + pad, bar_r.y, bar_r.w * 0.55 - pad, bar_r.h),
            Z_BARS + 21,
            timer.caption.clone(),
            font,
            tokens::TEXT,
            Align::Left,
        );
        // Countdown in whole seconds (stock MirrorTimer is a depleting bar only).
        frame.label_outlined(
            Rect::new(
                bar_r.x + bar_r.w * 0.45,
                bar_r.y,
                bar_r.w * 0.55 - pad,
                bar_r.h,
            ),
            Z_BARS + 21,
            format!("{:.0}", timer.remaining_s.max(0.0)),
            font,
            tokens::TEXT,
            Align::Right,
        );
        y += bar_h + gap;
    }
}

fn xp_cast(frame: &mut Frame, snap: &Snapshot, cluster_top: f32) {
    let xp_frac = if snap.xp_max > 0.0 {
        snap.xp / snap.xp_max
    } else {
        0.0
    };
    let (_face, _bw, slot, gap) = action_metrics();
    let main_w = 12.0 * slot + 11.0 * gap;
    let ax = (snap.screen_w - main_w) * 0.5;
    let xp_h = 4.0;
    let bar = Rect::new(ax, cluster_top - xp_h - 2.0, main_w, xp_h);
    // Thin green line across main + 主上 width.
    frame.bar(bar, Z_BARS + 10, xp_frac, tokens::XP);
    // 4px strip is hard to aim — pad the hit upward only (chat/action stay clear below).
    let hit_pad = 4.0;
    frame.hits.push(crate::quad::Hit {
        id: id::XP_BAR,
        rect: Rect::new(bar.x, bar.y - hit_pad, bar.w, bar.h + hit_pad),
        z: Z_BARS + 10,
    });
    if let Some(name) = &snap.cast_name {
        // Same face size as panel list rows (merchant / craft / spellbook).
        let icon_sz = crate::chrome::list_row::ICON;
        let cast_w = 260.0;
        let cx = snap.screen_w * 0.5;
        let cy = snap.screen_h * 0.58;
        // `bar` draws its 1px border *outside* the rect (backdrop law); the icon well draws
        // its border *inside* (border_box). Shrink the bar by UF_BORDER on every side so the
        // painted *outer* edge equals the icon's 28×28 — otherwise the bar pokes 1px past the
        // icon top/bottom and its 28px content sits 1px inside the icon's outer edge.
        let bw = tokens::UF_BORDER;
        let bar_r = Rect::new(
            cx - cast_w * 0.5 + icon_sz * 0.5 + bw,
            cy + bw,
            cast_w - icon_sz - 2.0 * bw,
            icon_sz - 2.0 * bw,
        );
        let tint = if snap.cast_interruptible {
            tokens::CAST_INTERRUPT
        } else {
            tokens::CAST
        };
        // Above every stacked panel so craft / bags never hide cast progress; below popup tip.
        let z = crate::state::Z_CAST;
        // Fill width = cast_frac of the track (thumb / leading edge tracks real progress).
        frame.bar(bar_r, z, snap.cast_frac, tint);
        if let Some(icon) = &snap.cast_icon {
            // Icon well shares the bar's outer edge (top = cy, height = icon_sz) — its
            // border_box border is *inside*, so its outer edge already matches.
            let ir = Rect::new(bar_r.x - icon_sz - 2.0 - bw, cy, icon_sz, icon_sz);
            frame.border_box(ir, z + 1, tokens::SLOT, tokens::BORDER);
            frame.quads.push(crate::quad::Quad {
                rect: ir.inset(1.0),
                z: z + 2,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                uv: Some(tokens::ICON_CROP),
                text: None,
                corners: None,
            });
        }
        let pad = 4.0;
        let font = 12.0;
        frame.label_outlined(
            Rect::new(bar_r.x + pad, bar_r.y, bar_r.w * 0.55 - pad, bar_r.h),
            z + 3,
            name.clone(),
            font,
            tokens::TEXT,
            Align::Left,
        );
        if snap.cast_total > 0.0 {
            frame.label_outlined(
                Rect::new(
                    bar_r.x + bar_r.w * 0.45,
                    bar_r.y,
                    bar_r.w * 0.55 - pad,
                    bar_r.h,
                ),
                z + 3,
                format!("{:.1} / {:.1}", snap.cast_elapsed, snap.cast_total),
                font,
                tokens::TEXT,
                Align::Right,
            );
        }
    }
}

fn zone_coord_label(snap: &Snapshot) -> Option<String> {
    let (l, r, t, b) = snap.map_continent_rect;
    if (l - r).abs() < 1.0 || (t - b).abs() < 1.0 {
        return None;
    }
    // Same axis law as panels::player_map_uv / benilla zone_uv.
    let u = 1.0 - (snap.pos_y - r) / (l - r);
    let v = 1.0 - (snap.pos_x - b) / (t - b);
    if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
        Some(format!("{:.1}, {:.1}", u * 100.0, v * 100.0))
    } else {
        None
    }
}

fn minimap_chrome(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    let mm = minimap_rect(snap);
    // Geometry for wheel zoom (wheel reads this rect, not the hit below).
    state.minimap_rect = Some(mm);
    // Capture left-clicks on the tile: they place a teleport marker (paint_minimap_tele)
    // instead of falling through to the world / FrameXML ping.
    frame.hits.push(crate::quad::Hit {
        id: phit::MAP_MINIMAP,
        rect: mm,
        z: Z_MM,
    });
    let chrome = MINIMAP_CHROME;
    // Border only — tiles sit in the hole via MinimapWidget.
    frame.border_box_w(
        Rect::new(
            mm.x - chrome,
            mm.y - chrome,
            mm.w + chrome * 2.0,
            mm.h + chrome * 2.0,
        ),
        Z_MM,
        [0.0, 0.0, 0.0, 0.0],
        tokens::BORDER,
        chrome,
    );
    // Zone above the square (clamped so a tight corner pad does not clip it);
    // coords under it (README world.jpg).
    let zone_h = 14.0;
    let zone_y = (mm.y - zone_h - 2.0).max(1.0);
    frame.label_outlined(
        Rect::new(mm.x - 4.0, zone_y, mm.w + 8.0, zone_h),
        Z_MM + 2,
        snap.zone.clone(),
        11.0,
        tokens::TEXT,
        Align::Center,
    );
    if let Some(coords) = zone_coord_label(snap) {
        frame.label_outlined(
            Rect::new(mm.x - 4.0, mm.bottom() + 4.0, mm.w + 8.0, 14.0),
            Z_MM + 2,
            coords,
            10.0,
            tokens::TEXT_DIM,
            Align::Center,
        );
    }
}

/// Confirm icon for the minimap teleport marker: the host fills `state.minimap_tele` (world
/// point + screen anchor) on a minimap click; clicking the icon fires `.go xy` there.
fn paint_minimap_tele(frame: &mut Frame, state: &UiState) {
    let Some(marker) = state.minimap_tele.as_ref() else {
        return;
    };
    const SZ: f32 = 24.0;
    let x = (marker.anchor.0 - SZ * 0.5).max(0.0);
    let y = (marker.anchor.1 - SZ * 0.5).max(0.0);
    let r = Rect::new(x, y, SZ, SZ);
    frame.icon_button(
        phit::MAP_MINIMAP_TELE,
        r,
        crate::state::Z_POPUP,
        "Spell_Arcane_TeleportStormWind",
        state.hover == Some(phit::MAP_MINIMAP_TELE),
    );
}

fn paint_chat_box(frame: &mut Frame, state: &mut UiState, snap: &Snapshot, bar_top: f32) {
    if !state.chat_open {
        return;
    }
    let (_face, _bw, slot, gap) = action_metrics();
    let main_w = 12.0 * slot + 11.0 * gap;
    let x = (snap.screen_w - main_w) * 0.5;
    let h = 26.0;
    let y = bar_top - h - 6.0;
    let r = Rect::new(x, y, main_w, h);
    let focus = state.chat_focus || state.hover == Some(id::CHAT_BOX);
    frame.border_box(
        r,
        Z_BARS + 20,
        [0.05, 0.06, 0.07, 0.92],
        if focus { tokens::HOVER } else { tokens::BORDER },
    );
    let shown = crate::input::field_display(
        &state.chat_text,
        &state.ime_preedit,
        state.chat_focus,
        state.text_all_selected,
        "说点什么…（/ 或 . 命令）",
    );
    if state.chat_focus {
        crate::input::note_ime_anchor(state, r);
    }
    frame.label(
        Rect::new(r.x + 8.0, r.y, r.w - 16.0, r.h),
        Z_BARS + 21,
        shown,
        12.0,
        if state.chat_text.is_empty() && state.ime_preedit.is_empty() {
            tokens::TEXT_DIM
        } else {
            tokens::TEXT
        },
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: id::CHAT_BOX,
        rect: r,
        z: Z_BARS + 22,
    });
}

fn paint_bags(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // One unified grid: flat snap.bag (backpack + equipped bags concatenated).
    // Band rhythm matches talents: PAD around title / tabs / canvas well / footer;
    // the icon grid sits inside a bordered canvas with PAD inset (talent canvas).
    let cols = 8usize;
    let slot = 36.0;
    let gap = 6.0;
    let pad = crate::chrome::PAD;
    let slots = &snap.bag;
    let filter = state.bag_filter;
    // 「全部」keeps empty seats (capacity + drag targets). Other tabs pack matches only
    // so essentials aren't lost under a sea of dimmed cloth / ore.
    let paint_idx: Vec<usize> = if filter == 0 {
        let n = slots.len().clamp(16, id::BAG_SLOT_COUNT as usize);
        (0..n).collect()
    } else {
        slots
            .iter()
            .enumerate()
            .take(id::BAG_SLOT_COUNT as usize)
            .filter(|(_, s)| !s.empty && slot_matches_filter(s, filter))
            .map(|(i, _)| i)
            .collect()
    };
    // Paint only real seats — do not pad the last row out to `cols` (that inflated capacity).
    let n = paint_idx.len().max(if filter == 0 { 16 } else { 1 });
    let rows = ((n + cols - 1) / cols).max(1);
    let filter_h = crate::chrome::TOOL_H;
    let face_slot: f32 = 24.0;
    let footer_h = face_slot.max(crate::chrome::FOOTER_H);
    // Grid without a trailing slot-gap; canvas adds PAD on every side (talent well).
    let grid_w = cols as f32 * slot + cols.saturating_sub(1) as f32 * gap;
    let grid_h = rows as f32 * slot + rows.saturating_sub(1) as f32 * gap;
    let canvas_w = grid_w + pad * 2.0;
    let canvas_h = grid_h + pad * 2.0;
    let w = pad * 2.0 + canvas_w;
    let h = crate::chrome::TITLE_H + pad + filter_h + pad + canvas_h + pad + footer_h + pad;
    let r = crate::chrome::panel_rect(
        state,
        snap,
        "bags",
        snap.screen_w - w - 24.0,
        snap.screen_h * 0.18,
        w,
        h,
    );
    crate::chrome::paint_chrome(frame, state, "bags", "背包", r);
    let z = state.panel_paint_z;
    // Sort: square icon button in the title strip (stack 1, left of close).
    let sort = crate::chrome::title_btn_rect(r, 1.0, crate::chrome::TOOL_H);
    frame.icon_button(
        id::BAG_SORT,
        sort,
        z + 3,
        "Ability_Whirlwind",
        state.hover == Some(id::BAG_SORT),
    );

    let filter_labels = ["全部", "装备", "消耗", "配方", "垃圾"];
    // Full-width row: tabs evenly distribute across the content column.
    let cx = crate::chrome::content_x(r);
    let cw = crate::chrome::content_w(r);
    let fw = cw / filter_labels.len() as f32;
    let tool_y = crate::chrome::after_title(r);
    for (i, label) in filter_labels.iter().enumerate() {
        let hid = HitId(id::BAG_FILTER_BASE.0 + i as u32);
        let fr = Rect::new(cx + i as f32 * fw, tool_y, fw, filter_h);
        frame.button(
            hid,
            fr,
            z + 4,
            label,
            state.bag_filter as usize == i || state.hover == Some(hid),
        );
    }

    let canvas = Rect::new(cx, tool_y + filter_h + pad, cw, canvas_h);
    frame.border_box(canvas, z + 3, tokens::SLOT, tokens::BORDER);
    let gx = canvas.x + pad;
    let gy = canvas.y + pad;
    for paint_i in 0..n {
        let c = paint_i % cols;
        let row = paint_i / cols;
        let sr = Rect::new(
            gx + c as f32 * (slot + gap),
            gy + row as f32 * (slot + gap),
            slot,
            slot,
        );
        let orig = paint_idx.get(paint_i).copied();
        let slot_s = orig.and_then(|i| slots.get(i));
        let qborder = slot_s
            .filter(|s| !s.empty)
            .map(|s| tokens::quality_border(s.quality))
            .unwrap_or(tokens::BORDER);
        let hid = orig.map(|i| HitId(id::BAG_BASE.0 + i as u32));
        let border = if hid.is_some_and(|h| state.hover == Some(h)) {
            tokens::HOVER
        } else {
            qborder
        };
        frame.border_box_w(sr, z + 4, tokens::SLOT, border, 2.0);
        if let Some(s) = slot_s {
            if let Some(icon) = &s.icon {
                // Stock unusable tint (`SetItemButtonTextureVertexColor` 1 / 0.1 / 0.1).
                let tint = if s.unusable {
                    [1.0, 0.1, 0.1, 1.0]
                } else {
                    [1.0, 1.0, 1.0, 1.0]
                };
                frame.quads.push(crate::quad::Quad {
                    rect: sr.inset(2.0),
                    z: z + 5,
                    color: tint,
                    texture: Some(tokens::icon(icon)),
                    uv: Some(tokens::ICON_CROP),
                    text: None,
                    corners: None,
                });
            }
            if s.count > 1 {
                frame.label_outlined(
                    Rect::new(sr.x, sr.bottom() - 12.0, sr.w - 2.0, 12.0),
                    z + 6,
                    format!("{}", s.count),
                    10.0,
                    tokens::TEXT,
                    Align::Right,
                );
            }
        }
        if let Some(h) = hid {
            frame.hits.push(crate::quad::Hit {
                id: h,
                rect: sr,
                z: z + 7,
            });
        }
    }

    // Footer: equipped bag faces (left) + purse (right). Same PAD inset as talents.
    let footer = crate::chrome::footer_band(r, footer_h);
    let face_y = footer.y + (footer.h - face_slot) * 0.5;
    let face_gap = 4.0;
    crate::chrome::paint_bag_face_row(
        frame,
        state,
        &snap.bag_faces,
        id::BAG_FACE_BASE,
        Rect::new(footer.x, face_y, 0.0, 0.0),
        face_slot,
        face_gap,
        z + 8,
    );
    let money_w = 140.0;
    crate::money::paint(
        frame,
        Rect::new(footer.right() - money_w, footer.y, money_w, footer.h),
        z + 8,
        snap.gold,
        crate::money::MoneyStyle::Full,
    );
}

fn slot_matches_filter(s: &crate::snapshot::BagSlot, filter: u8) -> bool {
    if s.empty {
        return filter == 0;
    }
    match filter {
        0 => true,
        // Weapons / armor, plus 炉石 and profession tools (often Misc class).
        1 => matches!(s.class, 2 | 4) || crate::bag_sort::is_essential(s.entry),
        2 => s.class == 0,
        3 => s.class == 9,
        4 => s.quality == 0,
        _ => true,
    }
}

fn paint_esc(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    // Above the panel stack band; below modal (450).
    const Z: u32 = 420;
    let w = 220.0;
    // Last button ends at r.y + 222; keep a 14px bottom inset like the title's top inset.
    let h = 236.0;
    let r = Rect::new((snap.screen_w - w) * 0.5, (snap.screen_h - h) * 0.35, w, h);
    let content = r.inset(tokens::UF_BORDER);
    frame.backdrop_shadow(content, Z - 1, tokens::UF_BORDER);
    frame.backdrop(content, Z, tokens::PANEL, tokens::BORDER, tokens::UF_BORDER);
    frame.label_outlined(
        Rect::new(r.x, r.y + 14.0, r.w, 22.0),
        Z + 2,
        "Soloroth",
        16.0,
        tokens::TITLE,
        Align::Center,
    );
    let items = [
        (id::ESC_OPTIONS, "选项"),
        (id::ESC_KEYBIND, "按键"),
        (id::ESC_LOGOUT, "返回角色"),
        (id::ESC_QUIT, "退出"),
        (id::ESC_RESTART, "重开游戏"),
        (id::ESC_RESUME, "继续"),
    ];
    // pfUI GameMenu: even rung spacing, gap before resume.
    for (i, (hid, label)) in items.iter().enumerate() {
        let extra = if i >= 4 { 10.0 } else { 0.0 };
        let br = Rect::new(
            r.x + 24.0,
            r.y + 48.0 + i as f32 * 28.0 + extra,
            r.w - 48.0,
            24.0,
        );
        frame.button(*hid, br, Z + 4, label, state.hover == Some(*hid));
    }
}
