//! Stock money frame: digits + `UI-MoneyIcons` gold / silver / copper cells.

use crate::quad::{Align, Frame, Rect};
use crate::tokens;

/// `Interface\MoneyFrame\UI-MoneyIcons` (64×16 atlas; three 16×16 coins).
pub const MONEY_TEX: &str = r"Interface\MoneyFrame\UI-MoneyIcons";

/// Gold coin cell (`MoneyFrame.xml` TexCoords left=0 right=0.25).
pub const UV_GOLD: [f32; 4] = [0.0, 0.25, 0.0, 1.0];
/// Silver coin cell (left=0.25 right=0.5).
pub const UV_SILVER: [f32; 4] = [0.25, 0.5, 0.0, 1.0];
/// Copper coin cell (left=0.5 right=0.75).
pub const UV_COPPER: [f32; 4] = [0.5, 0.75, 0.0, 1.0];

/// Which denominations to paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoneyStyle {
    /// Backpack / player purse: always gold, silver, copper (incl. zeros).
    Full,
    /// Merchant / trainer price: drop leading zero coins (STATIC).
    Compact,
}

fn denominations(copper: u32, style: MoneyStyle) -> (u32, u32, u32, bool, bool, bool) {
    let g = copper / 10_000;
    let s = (copper / 100) % 100;
    let c = copper % 100;
    let (show_g, show_s, show_c) = match style {
        MoneyStyle::Full => (true, true, true),
        MoneyStyle::Compact => {
            let show_g = g > 0;
            let show_s = s > 0;
            let show_c = c > 0 || (!show_g && !show_s);
            (show_g, show_s, show_c)
        }
    };
    (g, s, c, show_g, show_s, show_c)
}

/// Width of a right-aligned money run (digits + coin icons + gaps).
pub fn measure_width(copper: u32, style: MoneyStyle, font: f32, icon: f32) -> f32 {
    let (g, s, c, show_g, show_s, show_c) = denominations(copper, style);
    let gap = 2.0;
    let mut w = 0.0;
    let mut add = |amount: u32| {
        if w > 0.0 {
            w += gap;
        }
        w += digit_width(&amount.to_string(), font) + icon;
    };
    if show_g {
        add(g);
    }
    if show_s {
        add(s);
    }
    if show_c {
        add(c);
    }
    w
}

/// Right-aligned money run inside `rect` (copper on the right), stock coin icons.
pub fn paint(frame: &mut Frame, rect: Rect, z: u32, copper: u32, style: MoneyStyle) {
    let (g, s, c, show_g, show_s, show_c) = denominations(copper, style);

    let font = 11.0;
    // SmallMoneyFrame uses 13px icons; clamp to the strip height.
    let icon = (rect.h - 2.0).clamp(10.0, 13.0);
    let gap = 2.0;
    let cy = rect.y + (rect.h - icon) * 0.5;
    let mut x_right = rect.right();

    if show_c {
        paint_coin(frame, &mut x_right, cy, rect.y, rect.h, z, font, icon, gap, c, UV_COPPER);
    }
    if show_s {
        paint_coin(frame, &mut x_right, cy, rect.y, rect.h, z, font, icon, gap, s, UV_SILVER);
    }
    if show_g {
        paint_coin(frame, &mut x_right, cy, rect.y, rect.h, z, font, icon, gap, g, UV_GOLD);
    }
}

fn paint_coin(
    frame: &mut Frame,
    x_right: &mut f32,
    icon_y: f32,
    text_y: f32,
    text_h: f32,
    z: u32,
    font: f32,
    icon: f32,
    gap: f32,
    amount: u32,
    uv: [f32; 4],
) {
    let text = amount.to_string();
    let tw = digit_width(&text, font);
    let icon_x = *x_right - icon;
    frame.textured(
        Rect::new(icon_x, icon_y, icon, icon),
        z,
        [1.0, 1.0, 1.0, 1.0],
        MONEY_TEX,
        Some(uv),
    );
    // One-em tall: a tight width must not stack a second wrapped row (bag footer / tip
    // strips are taller than the font, and the host allows 2 lines when box_h > pitch).
    let label_h = font;
    let label_y = text_y + (text_h - label_h) * 0.5;
    let text_x = icon_x - tw;
    frame.label(
        Rect::new(text_x, label_y, tw, label_h),
        z,
        text,
        font,
        tokens::TEXT,
        Align::Right,
    );
    *x_right = text_x - gap;
}

/// Digit slot width. Bias wide of real advances so the host never wraps mid-number
/// (a too-narrow rect stacks "26" as 2/6, and a single "0" that does not fit draws nothing).
fn digit_width(s: &str, size: f32) -> f32 {
    (s.len() as f32 * size * 0.7).max(size * 0.5) + 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_hides_leading_zeros() {
        let mut frame = Frame::default();
        paint(
            &mut frame,
            Rect::new(0.0, 0.0, 120.0, 16.0),
            1,
            7,
            MoneyStyle::Compact,
        );
        let icons: Vec<_> = frame
            .quads
            .iter()
            .filter_map(|q| q.uv)
            .collect();
        assert_eq!(icons, vec![UV_COPPER]);
    }

    #[test]
    fn full_always_draws_three_icons() {
        let mut frame = Frame::default();
        paint(
            &mut frame,
            Rect::new(0.0, 0.0, 120.0, 16.0),
            1,
            50_000,
            MoneyStyle::Full,
        );
        let icons: Vec<_> = frame
            .quads
            .iter()
            .filter_map(|q| q.texture.as_deref().filter(|p| p.contains("UI-MoneyIcons")).map(|_| q.uv))
            .collect();
        assert_eq!(icons.len(), 3);
        assert_eq!(icons[0], Some(UV_COPPER));
        assert_eq!(icons[1], Some(UV_SILVER));
        assert_eq!(icons[2], Some(UV_GOLD));
    }

    #[test]
    fn digit_labels_are_one_em_tall_and_wide_enough() {
        let mut frame = Frame::default();
        // 26 silver, 0 gold / copper — the bag-footer case that used to stack "2"/"6".
        paint(
            &mut frame,
            Rect::new(0.0, 0.0, 140.0, 22.0),
            1,
            2_600,
            MoneyStyle::Full,
        );
        let labels: Vec<_> = frame
            .quads
            .iter()
            .filter_map(|q| q.text.as_ref().map(|t| (t.text.as_str(), q.rect)))
            .collect();
        assert_eq!(labels.len(), 3);
        for (text, r) in &labels {
            assert!(
                (r.h - 11.0).abs() < 0.01,
                "{text:?} label height {} must be one em",
                r.h
            );
            assert!(
                r.w + 0.01 >= digit_width(text, 11.0),
                "{text:?} label width {} under digit_width",
                r.w
            );
        }
        let silver = labels.iter().find(|(t, _)| *t == "26").expect("silver 26");
        assert!(silver.1.w >= 11.0 * 0.7 * 2.0, "two-digit slot too tight");
    }
}
