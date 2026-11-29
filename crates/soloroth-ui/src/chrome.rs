//! Shared panel chrome: title bar, close button, drag seat, and content bands.
//!
//! Panels share one column: header (title) → optional toolbar/tabs → body → footer.
//! Horizontal content uses [`PAD`] on both sides so tabs, body, and footer line up;
//! vertical gaps between those bands also use [`PAD`] (via [`after_title`] /
//! [`BAND_GAP`]).
//! Pager seat: with tabs, ‹ › share the tab/tool row ([`paint_content_pager`]);
//! without tabs, ‹ › sit in the title strip left of close ([`paint_title_pager`]).

use crate::quad::{Align, Frame, Hit, HitId, Rect};
use crate::snapshot::Snapshot;
use crate::state::{id, UiState};
use crate::tokens;

/// Title strip height (drag bar + close).
pub const TITLE_H: f32 = 28.0;

/// Inset from the panel edge for tabs / body / footer (content column).
pub const PAD: f32 = 12.0;

/// Default tab / toolbar control height under the title.
pub const TOOL_H: f32 = 22.0;

/// Default status footer height.
pub const FOOTER_H: f32 = 20.0;

/// Gap between stacked bands inside a panel (title → tabs → body → footer,
/// section → section). Same value as [`PAD`] so side inset and vertical band
/// gaps stay in lockstep — confirm dialogs and list panels share it so body
/// text never crowds the title strip.
pub const BAND_GAP: f32 = PAD;

/// Tight gap for control-internal spacing (‹ › pair, dense HUD menus, option
/// section guts). Panel band gaps (header / tabs / body) use [`PAD`] /
/// [`BAND_GAP`], not this.
pub const GAP_TIGHT: f32 = 4.0;

/// Width of one ‹ / › pager button (matches tab tool height rhythm).
pub const PAGER_BTN_W: f32 = 26.0;

/// Gap between ‹ and ›.
pub const PAGER_GAP: f32 = 4.0;

/// Horizontal space for the right-aligned pager pair.
pub fn pager_width() -> f32 {
    PAGER_BTN_W * 2.0 + PAGER_GAP
}

/// Left edge of the pager pair when content-aligned ([`PAD`] from the panel right).
pub fn pager_left(panel: Rect) -> f32 {
    panel.right() - PAD - pager_width()
}

/// Shared metrics for 44px-pitch item / spell list rows (merchant / trainer /
/// loot / craft / achievements / spellbook / item search). HUD chrome (action
/// bars, bag grid, micro menu, auras) and marker glyphs stay denser.
pub mod list_row {
    pub const H: f32 = 44.0;
    /// Gap between stacked row faces (leftover inside each pitch).
    pub const ROW_GAP: f32 = 4.0;
    /// Face height inside one pitch (`H - ROW_GAP`).
    pub const FACE: f32 = H - ROW_GAP;
    pub const ICON: f32 = 28.0;
    pub const ICON_PAD: f32 = 8.0;
    /// Gap between icon well and name / reagents.
    pub const TEXT_GAP: f32 = 8.0;

    /// Vertical span of `n` painted faces at pitch [`H`] (last face, no trailing gap).
    pub fn stack_h(n: usize) -> f32 {
        if n == 0 {
            0.0
        } else {
            (n - 1) as f32 * H + FACE
        }
    }
}

/// Fixed shell width tiers. Size each panel to its content, then pick the nearest
/// tier at or above that width so related windows share a rhythm.
pub mod width {
    /// Compact: 2-col button grids (组队 / 挂机), talent tree.
    pub const S: f32 = 360.0;
    /// Narrow lists / dialogs (商人、训练师、选项、对话、确认框).
    pub const M: f32 = 420.0;
    /// Standard content (角色、观察、技能、法术书、按键、宠物、专业).
    pub const L: f32 = 480.0;
    /// Wide lists / tools (传送、物品、GM、成就、副本).
    pub const XL: f32 = 560.0;
    /// World map canvas (aspect-driven; not a general tier).
    pub const MAP: f32 = 780.0;

    const TIERS: [f32; 4] = [S, M, L, XL];

    /// Smallest tier that fits `content_w`. Above [`XL`], returns `content_w` rounded up.
    pub fn fit(content_w: f32) -> f32 {
        let need = content_w.max(1.0);
        for &t in &TIERS {
            if t + 0.5 >= need {
                return t;
            }
        }
        need.ceil()
    }
}

/// Default seat + persisted nudge, clamped so the title bar stays reachable.
pub fn panel_rect(
    state: &UiState,
    snap: &Snapshot,
    key: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> Rect {
    let (dx, dy) = state.layout.offset(key);
    let mut r = Rect::new(x + dx, y + dy, w, h);
    let max_x = (snap.screen_w - 48.0).max(0.0);
    let max_y = (snap.screen_h - TITLE_H).max(0.0);
    r.x = r.x.clamp(-w + 48.0, max_x);
    r.y = r.y.clamp(0.0, max_y);
    r
}

/// Centered modal seat (fraction of screen height for the top edge).
pub fn centered_seat(snap: &Snapshot, w: f32, h: f32, top_frac: f32) -> (f32, f32, f32, f32) {
    (
        (snap.screen_w - w) * 0.5,
        (snap.screen_h - h) * top_frac,
        w,
        h,
    )
}

/// Draw border, title strip, close, a full-plate body hit, and a drag hit on the title bar
/// (close / controls win by z; body blocks click-through to covered panels).
pub fn paint_shell(
    frame: &mut Frame,
    state: &mut UiState,
    snap: &Snapshot,
    key: &str,
    title: &str,
    w: f32,
    h: f32,
    top_frac: f32,
) -> Rect {
    let (x, y, w, h) = centered_seat(snap, w, h, top_frac);
    let r = panel_rect(state, snap, key, x, y, w, h);
    paint_chrome(frame, state, key, title, r);
    r
}

/// Left edge of the content column.
pub fn content_x(panel: Rect) -> f32 {
    panel.x + PAD
}

/// Width of the content column.
pub fn content_w(panel: Rect) -> f32 {
    (panel.w - PAD * 2.0).max(0.0)
}

/// Full-width band inside the content column.
pub fn content_band(panel: Rect, y: f32, h: f32) -> Rect {
    Rect::new(content_x(panel), y, content_w(panel), h)
}

/// Y of the first row under the title strip (tabs / toolbar / body).
/// Uses [`PAD`] so the header→content gap matches the side inset.
pub fn after_title(panel: Rect) -> f32 {
    panel.y + TITLE_H + PAD
}

/// Footer strip along the bottom of the panel (content-aligned).
/// Bottom inset is [`PAD`], same as the side / top content inset.
pub fn footer_band(panel: Rect, h: f32) -> Rect {
    content_band(panel, panel.bottom() - h - PAD, h)
}

/// Body band between a top chrome row and the footer.
pub fn body_band(panel: Rect, top: f32, footer_h: f32, gap: f32) -> Rect {
    let foot = footer_band(panel, footer_h);
    let y = top;
    let h = (foot.y - gap - y).max(0.0);
    content_band(panel, y, h)
}

/// Title bar + close on an already-seated rect (bags keep a custom right-side seat).
/// Sets [`UiState::panel_paint_z`] so panel body quads/hits share this base.
pub fn paint_chrome(
    frame: &mut Frame,
    state: &mut UiState,
    key: &str,
    title: &str,
    r: Rect,
) {
    let z = state.panel_z(key);
    state.panel_paint_z = z;
    state.panel_seats.push((key.to_string(), r, z));
    // Plate at base z (PANEL_ALPHA may show the world / HUD through). Chrome / content use z+N.
    frame.hits.push(Hit {
        id: id::PANEL_BODY,
        rect: r,
        z,
    });
    let content = r.inset(tokens::UF_BORDER);
    frame.backdrop_shadow(content, z.saturating_sub(1), tokens::UF_BORDER);
    frame.backdrop(content, z, tokens::PANEL, tokens::BORDER, tokens::UF_BORDER);
    frame.fill(
        Rect::new(content.x, content.y, content.w, TITLE_H),
        z + 1,
        [0.0, 0.0, 0.0, 0.45],
    );
    frame.label_outlined(
        Rect::new(r.x + PAD, r.y + TITLE_BTN_Y, r.w - 48.0, TITLE_BTN_H),
        z + 2,
        title.to_string(),
        14.0,
        tokens::TITLE,
        Align::Left,
    );
    // Title strip minus the close button; close sits at higher z.
    let drag = Rect::new(
        r.x,
        r.y,
        (r.w - CLOSE_RIGHT_PAD - CLOSE_SIZE - 2.0).max(0.0),
        TITLE_H,
    );
    frame.hits.push(Hit {
        id: id::PANEL_DRAG,
        rect: drag,
        z: z + 2,
    });
    state.drag_bars.push((key.to_string(), drag, z + 2));
    let close = title_btn_rect(r, 0.0, CLOSE_SIZE);
    let close_hover = state.hovering(id::PANEL_CLOSE, close);
    paint_close_button(frame, id::PANEL_CLOSE, close, z + 3, close_hover);
}

/// SLOT well + geometric red × (same mark as panel title chrome). Used by stacked
/// panels and the new-spell toast so dismiss controls stay one shape.
pub fn paint_close_button(frame: &mut Frame, id: HitId, rect: Rect, z: u32, hover: bool) {
    let well = rect.inset(tokens::UF_BORDER);
    frame.backdrop(
        well,
        z,
        tokens::SLOT,
        if hover {
            tokens::CLOSE
        } else {
            tokens::BORDER
        },
        tokens::UF_BORDER,
    );
    // Glyph × seats by advance/ascent — ink looks off in a square. Draw the mark.
    paint_close_mark(frame, well, z + 1);
    frame.hits.push(Hit {
        id,
        rect,
        z: z + 2,
    });
}

/// Geometric × centred in `well` (axis-aligned stamps along both diagonals).
fn paint_close_mark(frame: &mut Frame, well: Rect, z: u32) {
    const PAD: f32 = 4.0;
    const THICK: f32 = 2.0;
    let ink = well.inset(PAD);
    // Black under-stroke, then face — same read as `label_outlined`.
    stroke_x(frame, ink.outset(0.5), z, THICK + 1.0, [0.0, 0.0, 0.0, 1.0]);
    stroke_x(frame, ink, z + 1, THICK, tokens::CLOSE);
}

fn stroke_x(frame: &mut Frame, r: Rect, z: u32, thick: f32, color: [f32; 4]) {
    if r.w <= thick || r.h <= thick {
        return;
    }
    let x0 = r.x;
    let y0 = r.y;
    let x1 = r.right() - thick;
    let y1 = r.bottom() - thick;
    let span = (x1 - x0).abs().max((y1 - y0).abs());
    let steps = (span / 0.5).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        frame.fill(
            Rect::new(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, thick, thick),
            z,
            color,
        );
        frame.fill(
            Rect::new(x1 + (x0 - x1) * t, y0 + (y1 - y0) * t, thick, thick),
            z,
            color,
        );
    }
}

/// Square close control (width == height).
const CLOSE_SIZE: f32 = 20.0;
const CLOSE_RIGHT_PAD: f32 = 6.0;
const TITLE_BTN_H: f32 = 20.0;
/// Vertically centre title-bar controls in [`TITLE_H`].
const TITLE_BTN_Y: f32 = (TITLE_H - TITLE_BTN_H) * 0.5;
const TITLE_BTN_GAP: f32 = 4.0;

/// Title-bar control to the left of close: `stack` = 0 for close itself, 1 for the neighbour, …
pub fn title_btn_rect(panel: Rect, stack: f32, width: f32) -> Rect {
    let close_x = panel.right() - CLOSE_RIGHT_PAD - CLOSE_SIZE;
    let x = close_x - stack * (width + TITLE_BTN_GAP);
    Rect::new(x, panel.y + TITLE_BTN_Y, width, TITLE_BTN_H)
}

/// Paint ‹ › right-aligned on a tab / toolbar row (`h` should match sibling tabs, usually [`TOOL_H`]).
pub fn paint_content_pager(
    frame: &mut Frame,
    state: &UiState,
    panel: Rect,
    y: f32,
    h: f32,
    z: u32,
) {
    paint_content_pager_ids(frame, state, panel, y, h, z, id::LIST_PREV, id::LIST_NEXT);
}

/// Like [`paint_content_pager`], with custom hit ids (skills / talents keep their own).
pub fn paint_content_pager_ids(
    frame: &mut Frame,
    state: &UiState,
    panel: Rect,
    y: f32,
    h: f32,
    z: u32,
    prev: HitId,
    next: HitId,
) {
    paint_pager_at(frame, state, panel.right() - PAD, y, h, z, prev, next);
}

/// Paint ‹ › in the title strip, clear of the close button (same seat as [`title_btn_rect`]).
pub fn paint_title_pager(frame: &mut Frame, state: &UiState, panel: Rect, z: u32) {
    paint_title_pager_ids(frame, state, panel, z, id::LIST_PREV, id::LIST_NEXT);
}

/// Like [`paint_title_pager`], with custom hit ids (craft / skills keep their own).
pub fn paint_title_pager_ids(
    frame: &mut Frame,
    state: &UiState,
    panel: Rect,
    z: u32,
    prev: HitId,
    next: HitId,
) {
    // Close is stack 0; the pager pair is the next title control to its left.
    let seat = title_btn_rect(panel, 1.0, pager_width());
    paint_pager_at(frame, state, seat.right(), seat.y, seat.h, z, prev, next);
}

fn paint_pager_at(
    frame: &mut Frame,
    state: &UiState,
    right: f32,
    y: f32,
    h: f32,
    z: u32,
    prev_id: HitId,
    next_id: HitId,
) {
    let next = Rect::new(right - PAGER_BTN_W, y, PAGER_BTN_W, h);
    let prev = Rect::new(next.x - PAGER_GAP - PAGER_BTN_W, y, PAGER_BTN_W, h);
    frame.button(prev_id, prev, z, "‹", state.hover == Some(prev_id));
    frame.button(next_id, next, z, "›", state.hover == Some(next_id));
}

/// Same chrome as the red ×: SLOT well + 1px border, for title-bar text buttons.
pub fn paint_title_btn(
    frame: &mut Frame,
    id: HitId,
    rect: Rect,
    z: u32,
    label: &str,
    hover: bool,
) {
    frame.backdrop(
        rect.inset(tokens::UF_BORDER),
        z,
        tokens::SLOT,
        if hover {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
        tokens::UF_BORDER,
    );
    frame.label_outlined(rect, z + 1, label, 13.0, tokens::TEXT, Align::Center);
    frame.hits.push(Hit {
        id,
        rect,
        z: z + 2,
    });
}

/// Row of bag / bank-bag faces under a panel grid (install · remove · replace · buy).
pub fn paint_bag_face_row(
    frame: &mut Frame,
    state: &UiState,
    faces: &[crate::snapshot::BagFaceSnap],
    hit_base: HitId,
    origin: Rect,
    slot: f32,
    gap: f32,
    z: u32,
) {
    for (i, face) in faces.iter().enumerate() {
        let hid = HitId(hit_base.0 + i as u32);
        let sr = Rect::new(
            origin.x + i as f32 * (slot + gap),
            origin.y,
            slot,
            slot,
        );
        let hover = state.hover == Some(hid);
        let (fill, border) = if !face.purchased {
            (
                tokens::SLOT,
                if hover {
                    tokens::HOVER
                } else {
                    tokens::BORDER
                },
            )
        } else if face.empty {
            (
                tokens::SLOT,
                if hover {
                    tokens::HOVER
                } else {
                    tokens::BORDER
                },
            )
        } else {
            (
                tokens::SLOT,
                if hover {
                    tokens::HOVER
                } else {
                    tokens::quality_border(face.quality)
                },
            )
        };
        let dim = if face.purchased { 1.0 } else { 0.45 };
        frame.border_box_w(sr, z, [fill[0], fill[1], fill[2], fill[3] * dim], border, 2.0);
        if let Some(icon) = &face.icon {
            frame.quads.push(crate::quad::Quad {
                rect: sr.inset(2.0),
                z: z + 1,
                color: [1.0, 1.0, 1.0, dim],
                texture: Some(tokens::icon(icon)),
                uv: Some(tokens::ICON_CROP),
                text: None,
                corners: None,
                });
        } else if !face.purchased {
            let label = if face.buy_cost > 0 { "+" } else { "·" };
            frame.label_outlined(sr, z + 1, label, 16.0, tokens::TEXT_DIM, Align::Center);
        }
        // Later locked bank slots: no hit. Next buyable / purchased faces stay clickable.
        let hit = face.purchased || face.buy_cost > 0;
        if hit {
            frame.hits.push(Hit {
                id: hid,
                rect: sr,
                z: z + 2,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        pager_width, title_btn_rect, width, CLOSE_RIGHT_PAD, CLOSE_SIZE, TITLE_BTN_GAP,
        TITLE_BTN_H, TITLE_H,
    };
    use crate::quad::Rect;

    #[test]
    fn fit_picks_smallest_tier() {
        assert_eq!(width::fit(200.0), width::S);
        assert_eq!(width::fit(360.0), width::S);
        assert_eq!(width::fit(361.0), width::M);
        assert_eq!(width::fit(420.0), width::M);
        assert_eq!(width::fit(434.0), width::L);
        assert_eq!(width::fit(480.0), width::L);
        assert_eq!(width::fit(520.0), width::XL);
        assert_eq!(width::fit(560.0), width::XL);
        assert_eq!(width::fit(780.0), 780.0);
    }

    #[test]
    fn close_control_is_square_and_vertically_centred() {
        assert_eq!(CLOSE_SIZE, TITLE_BTN_H);
        let panel = Rect::new(100.0, 50.0, 400.0, 300.0);
        let close = title_btn_rect(panel, 0.0, CLOSE_SIZE);
        assert_eq!(close.w, close.h);
        assert_eq!(close.w, CLOSE_SIZE);
        assert!((close.y - panel.y - (TITLE_H - CLOSE_SIZE) * 0.5).abs() < 0.01);
        assert!((panel.right() - close.right() - CLOSE_RIGHT_PAD).abs() < 0.01);
    }

    #[test]
    fn title_pager_seat_sits_left_of_close() {
        let panel = Rect::new(100.0, 50.0, 400.0, 300.0);
        let close = title_btn_rect(panel, 0.0, CLOSE_SIZE);
        let pager = title_btn_rect(panel, 1.0, pager_width());
        assert!((pager.right() + TITLE_BTN_GAP - close.x).abs() < 0.01);
        assert!((pager.y - close.y).abs() < 0.01);
        assert_eq!(pager.h, close.h);
    }

    #[test]
    fn close_mark_ink_is_centred_in_well() {
        use super::paint_close_mark;
        use crate::quad::Frame;
        use crate::tokens;

        let well = Rect::new(10.0, 20.0, 18.0, 18.0);
        let mut frame = Frame::default();
        paint_close_mark(&mut frame, well, 1);
        let face: Vec<_> = frame
            .quads
            .iter()
            .filter(|q| q.color == tokens::CLOSE)
            .collect();
        assert!(!face.is_empty());
        let (mut sx, mut sy) = (0.0f32, 0.0f32);
        for q in &face {
            sx += q.rect.x + q.rect.w * 0.5;
            sy += q.rect.y + q.rect.h * 0.5;
        }
        let n = face.len() as f32;
        let cx = well.x + well.w * 0.5;
        let cy = well.y + well.h * 0.5;
        assert!((sx / n - cx).abs() < 0.05, "x bias {}", sx / n - cx);
        assert!((sy / n - cy).abs() < 0.05, "y bias {}", sy / n - cy);
        assert!(frame.quads.iter().all(|q| q.text.is_none()), "no glyph ×");
    }
}
