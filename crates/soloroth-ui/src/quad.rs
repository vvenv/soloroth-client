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
    /// Optional label drawn as text on top of this rect (host lays out glyphs).
    pub text: Option<TextRun>,
}

/// A short text run for the host font atlas.
#[derive(Clone, Debug)]
pub struct TextRun {
    pub text: String,
    pub size: f32,
    pub color: [f32; 4],
    pub align: Align,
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
            text: None,
        });
    }

    pub fn border_box(&mut self, rect: Rect, z: u32, fill: [f32; 4], border: [f32; 4]) {
        self.border_box_w(rect, z, fill, border, 1.0);
    }

    pub fn border_box_w(&mut self, rect: Rect, z: u32, fill: [f32; 4], border: [f32; 4], width: f32) {
        self.fill(rect, z, border);
        self.fill(rect.inset(width), z + 1, fill);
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
        self.quads.push(Quad {
            rect,
            z,
            color: [0.0, 0.0, 0.0, 0.0],
            texture: None,
            text: Some(TextRun {
                text: text.into(),
                size,
                color,
                align,
            }),
        });
    }

    pub fn button(&mut self, id: HitId, rect: Rect, z: u32, label: &str, hover: bool) {
        let border = if hover { tokens::HOVER } else { tokens::BORDER };
        self.border_box(rect, z, tokens::PANEL, border);
        self.label(rect, z + 2, label, 13.0, tokens::TEXT, Align::Center);
        self.hits.push(Hit {
            id,
            rect,
            z: z + 3,
        });
    }

    /// pfUI-style action square: border + icon face (or empty well).
    pub fn icon_button(&mut self, id: HitId, rect: Rect, z: u32, icon: &str, hover: bool) {
        let border = if hover { tokens::HOVER } else { tokens::BORDER };
        self.border_box_w(rect, z, tokens::SLOT, border, 2.0);
        self.quads.push(Quad {
            rect: rect.inset(2.0),
            z: z + 2,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(tokens::icon(icon)),
            text: None,
        });
        self.hits.push(Hit {
            id,
            rect,
            z: z + 3,
        });
    }

    pub fn bar(&mut self, rect: Rect, z: u32, frac: f32, fill: [f32; 4]) {
        self.border_box(rect, z, [0.05, 0.05, 0.05, 0.9], tokens::BORDER);
        let f = frac.clamp(0.0, 1.0);
        if f > 0.0 {
            let inner = rect.inset(1.0);
            self.fill(
                Rect::new(inner.x, inner.y, inner.w * f, inner.h),
                z + 2,
                fill,
            );
        }
    }
}
