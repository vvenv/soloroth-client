//! Screen-space quads the host converts into `UiQuad`s.

use crate::tokens;

/// Axis-aligned rect in window logical pixels, y-down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }

    pub fn inset(self, n: f32) -> Self {
        Self::new(
            self.x + n,
            self.y + n,
            (self.w - 2.0 * n).max(0.0),
            (self.h - 2.0 * n).max(0.0),
        )
    }

    /// Grow outward (pfUI CreateBackdrop: backdrop sits outside content).
    pub fn outset(self, n: f32) -> Self {
        Self::new(self.x - n, self.y - n, self.w + 2.0 * n, self.h + 2.0 * n)
    }

    pub fn right(self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
}

/// One paint primitive.
#[derive(Clone, Debug)]
pub struct Quad {
    pub rect: Rect,
    /// Higher draws on top.
    pub z: u32,
    pub color: [f32; 4],
    /// Optional texture path (`Interface\\…`); host resolves.
    pub texture: Option<String>,
    /// Optional UV `[left, right, top, bottom]` (normalized); `None` = full.
    pub uv: Option<[f32; 4]>,
    /// Optional label drawn as text on top of this rect (host lays out glyphs).
    pub text: Option<TextRun>,
    /// Explicit screen corners (y-down px) drawn as a 4-vertex fan, bypassing `rect` geometry.
    /// Used for the world-map player-facing chevron (same idiom as the minimap arrow).
    pub corners: Option<[(f32, f32); 4]>,
}

impl Default for Quad {
    fn default() -> Self {
        Self {
            rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            z: 0,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: None,
            uv: None,
            text: None,
            corners: None,
        }
    }
}

/// A short text run for the host font atlas.
#[derive(Clone, Debug)]
pub struct TextRun {
    pub text: String,
    pub size: f32,
    pub color: [f32; 4],
    pub align: Align,
    /// pfUI unit/default OUTLINE.
    pub outline: bool,
    /// Top-align the block in `rect` instead of the default vertical center. Tall log rects
    /// wrap into N rows; the first row must sit on the rect's top, not be vertically centered.
    pub top_align: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Hit target id for click routing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HitId(pub u32);

/// A clickable region emitted alongside quads.
#[derive(Clone, Debug)]
pub struct Hit {
    pub id: HitId,
    pub rect: Rect,
    pub z: u32,
}

/// One frame's paint + hit list.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub quads: Vec<Quad>,
    pub hits: Vec<Hit>,
}

impl Frame {
    pub fn fill(&mut self, rect: Rect, z: u32, color: [f32; 4]) {
        self.quads.push(Quad {
            rect,
            z,
            color,
            texture: None,
            uv: None,
            text: None,
            corners: None,
        });
    }

    pub fn textured(&mut self, rect: Rect, z: u32, color: [f32; 4], path: &str, uv: Option<[f32; 4]>) {
        self.quads.push(Quad {
            rect,
            z,
            color,
            texture: Some(path.to_string()),
            uv,
            text: None,
            corners: None,
        });
    }

    /// Outer-rect chrome: border ring inside `rect`, fill inset (panel shells).
    pub fn border_box(&mut self, rect: Rect, z: u32, fill: [f32; 4], border: [f32; 4]) {
        self.border_box_w(rect, z, fill, border, 1.0);
    }

    pub fn border_box_w(&mut self, rect: Rect, z: u32, fill: [f32; 4], border: [f32; 4], width: f32) {
        let inner = rect.inset(width);
        self.border_ring(rect, inner, z, border);
        self.fill(inner, z + 1, fill);
    }

    /// pfUI CreateBackdrop: content rect, border expands **outside**.
    /// Border is a ring only — a full opaque outer fill would bury `fill`'s alpha
    /// (PANEL_ALPHA would only tint against black, never the world / HUD).
    pub fn backdrop(
        &mut self,
        content: Rect,
        z: u32,
        fill: [f32; 4],
        border: [f32; 4],
        border_w: f32,
    ) {
        let outer = content.outset(border_w);
        self.border_ring(outer, content, z, border);
        self.fill(content, z + 1, fill);
    }

    /// Four edge strips between `outer` and `inner` (no fill of the hole).
    fn border_ring(&mut self, outer: Rect, inner: Rect, z: u32, color: [f32; 4]) {
        let top_h = (inner.y - outer.y).max(0.0);
        if top_h > 0.0 {
            self.fill(Rect::new(outer.x, outer.y, outer.w, top_h), z, color);
        }
        let bot_h = (outer.bottom() - inner.bottom()).max(0.0);
        if bot_h > 0.0 {
            self.fill(Rect::new(outer.x, inner.bottom(), outer.w, bot_h), z, color);
        }
        let side_h = inner.h.max(0.0);
        if side_h > 0.0 {
            let left_w = (inner.x - outer.x).max(0.0);
            if left_w > 0.0 {
                self.fill(Rect::new(outer.x, inner.y, left_w, side_h), z, color);
            }
            let right_w = (outer.right() - inner.right()).max(0.0);
            if right_w > 0.0 {
                self.fill(Rect::new(inner.right(), inner.y, right_w, side_h), z, color);
            }
        }
    }

    /// Soft drop under a panel (Adapta often has shadow off; keep subtle).
    ///
    /// `glow2` is a 128×16 strip whose alpha pattern repeats horizontally; stretching it over
    /// the whole plate paints periodic vertical bands (and a round blotch) through the header
    /// and body. Draw it only on the 3px ring between `content.outset(border_w)` and
    /// `content.outset(border_w + 3.0)` — outside the border, never over the content — so the
    /// pattern stays a soft edge and never tints the panel interior.
    pub fn backdrop_shadow(&mut self, content: Rect, z: u32, border_w: f32) {
        const SHADOW_W: f32 = 3.0;
        let edge = content.outset(border_w);
        let outer = edge.outset(SHADOW_W);
        let band = [0.0, 0.0, 0.0, 0.35];
        // Top / bottom strips span the full outer width so the ring corners close.
        self.textured(
            Rect::new(outer.x, outer.y, outer.w, SHADOW_W),
            z,
            band,
            tokens::GLOW_TEX,
            None,
        );
        self.textured(
            Rect::new(outer.x, edge.bottom(), outer.w, SHADOW_W),
            z,
            band,
            tokens::GLOW_TEX,
            None,
        );
        // Side strips run between the top and bottom edges (corners already covered above).
        self.textured(
            Rect::new(outer.x, edge.y, SHADOW_W, edge.h),
            z,
            band,
            tokens::GLOW_TEX,
            None,
        );
        self.textured(
            Rect::new(edge.right(), edge.y, SHADOW_W, edge.h),
            z,
            band,
            tokens::GLOW_TEX,
            None,
        );
    }

    pub fn label(
        &mut self,
        rect: Rect,
        z: u32,
        text: impl Into<String>,
        size: f32,
        color: [f32; 4],
        align: Align,
    ) {
        self.label_ex(rect, z, text, size, color, align, false, false);
    }

    pub fn label_outlined(
        &mut self,
        rect: Rect,
        z: u32,
        text: impl Into<String>,
        size: f32,
        color: [f32; 4],
        align: Align,
    ) {
        self.label_ex(rect, z, text, size, color, align, true, false);
    }

    /// Like [`Self::label_outlined`]; the block is top-aligned in `rect` so a tall rect holding
    /// N wrapped rows seats row 0 at the top instead of vertically centering the whole block.
    pub fn label_outlined_top(
        &mut self,
        rect: Rect,
        z: u32,
        text: impl Into<String>,
        size: f32,
        color: [f32; 4],
        align: Align,
    ) {
        self.label_ex(rect, z, text, size, color, align, true, true);
    }

    fn label_ex(
        &mut self,
        rect: Rect,
        z: u32,
        text: impl Into<String>,
        size: f32,
        color: [f32; 4],
        align: Align,
        outline: bool,
        top_align: bool,
    ) {
        self.quads.push(Quad {
            rect,
            z,
            color: [0.0, 0.0, 0.0, 0.0],
            texture: None,
            uv: None,
            text: Some(TextRun {
                text: text.into(),
                size,
                color,
                align,
                outline,
                top_align,
            }),
            corners: None,
        });
    }

    pub fn button(&mut self, id: HitId, rect: Rect, z: u32, label: &str, hover: bool) {
        self.button_enabled(id, rect, z, label, hover, true);
    }

    /// Like [`Self::button`]; when `enabled` is false the label dims (hit still registers so a
    /// disabled Accept does not fall through to the modal scrim / Cancel).
    pub fn button_enabled(
        &mut self,
        id: HitId,
        rect: Rect,
        z: u32,
        label: &str,
        hover: bool,
        enabled: bool,
    ) {
        let border = if hover && enabled {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        self.border_box(rect, z, tokens::PANEL, border);
        // Middle seats the em box; CJK ink sits high in that box (unused descender), so
        // +1 keeps「制造」/「全部」and the other short labels optically centered in the well.
        let label_r = Rect::new(rect.x, rect.y + 1.0, rect.w, rect.h);
        let color = if enabled {
            tokens::TEXT
        } else {
            tokens::TEXT_DIM
        };
        self.label_outlined(label_r, z + 2, label, 13.0, color, Align::Center);
        self.hits.push(Hit {
            id,
            rect,
            z: z + 3,
        });
    }

    /// pfUI-style action square: border + cropped icon face (or empty well).
    ///
    /// Border width matches `hud::action_metrics().1` (3.0) so the bottom-right command strip
    /// and panel sort buttons share the action-bar chrome — the old `clamp(2.0, ACTION_BORDER)`
    /// formula capped at 4.0, making the strip hover thicker than the action bar.
    pub fn icon_button(&mut self, id: HitId, rect: Rect, z: u32, icon: &str, hover: bool) {
        let border = if hover { tokens::HOVER } else { tokens::BORDER };
        const BW: f32 = 3.0;
        self.border_box_w(rect, z, tokens::SLOT, border, BW);
        self.quads.push(Quad {
            rect: rect.inset(BW),
            z: z + 2,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(tokens::icon(icon)),
            uv: Some(tokens::ICON_CROP),
            text: None,
            corners: None,
        });
        self.hits.push(Hit {
            id,
            rect,
            z: z + 3,
        });
    }

    /// Atlas cell button (CharacterCreate races/classes/gender): full path + exact TexCoords.
    pub fn atlas_button(
        &mut self,
        id: HitId,
        rect: Rect,
        z: u32,
        path: &str,
        uv: [f32; 4],
        hover: bool,
    ) {
        let border = if hover { tokens::HOVER } else { tokens::BORDER };
        let bw = (rect.w * 0.25).clamp(2.0, tokens::ACTION_BORDER);
        self.border_box_w(rect, z, tokens::SLOT, border, bw);
        self.quads.push(Quad {
            rect: rect.inset(bw),
            z: z + 2,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(path.to_string()),
            uv: Some(uv),
            text: None,
            corners: None,
        });
        self.hits.push(Hit {
            id,
            rect,
            z: z + 3,
        });
    }

    /// Status bar with pfUI bar texture tint (falls back to solid if media missing at host).
    pub fn status_bar(&mut self, rect: Rect, z: u32, frac: f32, tint: [f32; 4]) {
        self.backdrop(rect, z, tokens::BAR_WELL, tokens::BORDER, tokens::UF_BORDER);
        let f = frac.clamp(0.0, 1.0);
        if f > 0.0 {
            let fill = Rect::new(rect.x, rect.y, rect.w * f, rect.h);
            self.textured(fill, z + 2, tint, tokens::BAR_TEX, None);
        }
    }

    /// Legacy solid bar (XP/cast when texture optional); prefers textured fill.
    pub fn bar(&mut self, rect: Rect, z: u32, frac: f32, fill: [f32; 4]) {
        self.status_bar(rect, z, frac, fill);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backdrop_fill_alpha_is_not_buried_under_opaque_border() {
        let mut frame = Frame::default();
        let content = Rect::new(10.0, 20.0, 100.0, 80.0);
        let fill = [0.05, 0.15, 0.15, 0.75];
        let border = [0.0, 0.0, 0.0, 1.0];
        frame.backdrop(content, 10, fill, border, 2.0);

        // Centre of the content must only be covered by the translucent fill, not by border.
        let cx = content.x + content.w * 0.5;
        let cy = content.y + content.h * 0.5;
        let covering: Vec<_> = frame
            .quads
            .iter()
            .filter(|q| q.rect.contains(cx, cy))
            .collect();
        assert_eq!(covering.len(), 1, "only the fill covers the content centre");
        assert_eq!(covering[0].color, fill);
        assert_eq!(covering[0].z, 11);

        // Border ring still exists around the outside.
        assert!(frame.quads.iter().any(|q| {
            q.color == border && q.rect.contains(content.x - 1.0, content.y - 1.0)
        }));
    }
}
