//! World interaction panels: spellbook, character, talents, map, options, loot, merchant, trainer, gossip.

use crate::product::hit as phit;
use crate::quad::{Align, Frame, HitId, Rect};
use crate::snapshot::{CraftRow, ItemRow, SkillSnap, Snapshot};
use crate::state::{id, UiState};
use crate::tokens;

pub fn paint(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    if !state.map_open {
        state.map_canvas_rect = None;
        state.map_menu = None;
        state.map_hover_uv = None;
    }
    if !state.character_open {
        state.char_model_rect = None;
    }
    if !state.inspect_open {
        state.inspect_model_rect = None;
    }
    if state.spellbook_open {
        paint_spellbook(frame, state, snap);
    }
    if state.character_open {
        paint_character(frame, state, snap);
    }
    if state.skills_open {
        paint_skills(frame, state, snap);
    }
    if state.reputation_open {
        paint_reputation(frame, state, snap);
    }
    if state.inspect_open {
        paint_inspect(frame, state, snap);
    }
    if state.talents_open {
        paint_talents(frame, state, snap);
    }
    if state.map_open {
        paint_map(frame, state, snap);
    }
    if state.options_open {
        paint_options(frame, state, snap);
    }
    if state.keybind_open {
        paint_keybinds(frame, state, snap);
    }
    if state.loot_open {
        item_list(
            frame,
            state,
            snap,
            "loot",
            "拾取",
            &snap.loot,
            id::LOOT_BASE,
            None,
        );
    }
    if state.merchant_open {
        item_list(
            frame,
            state,
            snap,
            "merchant",
            "商人",
            &snap.merchant,
            id::MERCHANT_BASE,
            None,
        );
    }
    if state.trainer_open {
        let view = crate::input::trainer_view_indices(&snap.trainer, state.trainer_only_learnable);
        let r = item_list(
            frame,
            state,
            snap,
            "trainer",
            "训练师",
            &snap.trainer,
            id::TRAINER_BASE,
            Some(&view),
        );
        // ☐只显示可学 left of ‹ › (title strip) — only for trainer, not merchant / loot.
        paint_trainer_only_learnable(frame, state, r);
    }
    if state.gossip_open {
        gossip(frame, state, snap);
    }
    if state.bank_open {
        paint_bank(frame, state, snap);
    }
    if state.craft_open {
        paint_craft(frame, state, snap);
    }
}

/// Hover tip plate — call after panels / modal so z alone is not the only topmost signal.
pub fn paint_tooltip(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let tip = state.hover_tip.as_ref().or(snap.tooltip.as_ref());
    if let Some(tip) = tip {
        paint_hover_tooltip(
            frame,
            tip,
            state.hover_rect,
            state.pointer,
            snap.screen_w,
            snap.screen_h,
        );
    }
}

/// One painted tip row: wrapped text,「售价」+ coins (`|m{copper}`), or a hairline (`|hr`).
#[derive(Debug)]
enum TipRow {
    Text(String, [f32; 4]),
    SellPrice(u32),
    Rule,
}

/// Short strip tips stay tight; item compare tips grow up to this before wrapping.
const TIP_MIN_W: f32 = 96.0;
const TIP_MAX_W: f32 = 440.0;
const TIP_MAX_LINES: usize = 40;
const TIP_SELL_PREFIX: &str = "售价 ";
const TIP_MONEY_ICON: f32 = 12.0;

fn tip_money_line_w(copper: u32, font: f32) -> f32 {
    tip_text_width(TIP_SELL_PREFIX, font)
        + crate::money::measure_width(
            copper,
            crate::money::MoneyStyle::Compact,
            11.0,
            TIP_MONEY_ICON,
        )
}

fn tip_row_width(row: &TipRow, font: f32) -> f32 {
    match row {
        TipRow::Text(l, _) => tip_text_width(l, font),
        TipRow::SellPrice(c) => tip_money_line_w(*c, font),
        TipRow::Rule => 0.0,
    }
}

/// Content-sized tip plate: measure → clamp wrap width → wrap → shrink to widest row.
fn layout_tip_rows(tip: &str, font: f32, pad_x: f32) -> Option<(f32, f32, Vec<TipRow>)> {
    let raw: Vec<&str> = tip.lines().filter(|l| !l.is_empty()).collect();
    if raw.is_empty() {
        return None;
    }

    let mut pending: Vec<TipRow> = Vec::new();
    for (i, line) in raw.iter().enumerate() {
        if *line == "|hr" {
            pending.push(TipRow::Rule);
            continue;
        }
        if let Some(copper) = parse_tip_money(line) {
            pending.push(TipRow::SellPrice(copper));
            continue;
        }
        let (plain, coded) = tip_line_style(line);
        let color = coded.unwrap_or(if i == 0 { tokens::HOVER } else { tokens::TEXT });
        pending.push(TipRow::Text(plain, color));
    }

    let natural = pending
        .iter()
        .map(|row| tip_row_width(row, font))
        .fold(0.0_f32, f32::max);
    // Derive inner from natural directly — `(natural+pad)-pad` loses ulps in f32 and
    // would wrap a line that already fits (last CJK glyph orphaned onto a new row).
    let max_inner = (TIP_MAX_W - pad_x * 2.0).max(32.0);
    let wrap_inner = natural.clamp(32.0, max_inner);

    let mut rows: Vec<TipRow> = Vec::new();
    for row in pending {
        match row {
            TipRow::SellPrice(c) => {
                rows.push(TipRow::SellPrice(c));
            }
            TipRow::Rule => {
                rows.push(TipRow::Rule);
            }
            TipRow::Text(line, color) => {
                for piece in wrap_tip_line(&line, wrap_inner, font) {
                    rows.push(TipRow::Text(piece, color));
                    if rows.len() >= TIP_MAX_LINES {
                        break;
                    }
                }
            }
        }
        if rows.len() >= TIP_MAX_LINES {
            break;
        }
    }
    // After wrap, shrink so a broken long line does not leave a fat empty plate.
    // Plate min width is applied on `w` below — do not force inner up past wrap_inner.
    let used = rows
        .iter()
        .map(|row| tip_row_width(row, font))
        .fold(0.0_f32, f32::max);
    let inner_w = used.clamp(32.0, wrap_inner);
    let w = (inner_w + pad_x * 2.0).clamp(TIP_MIN_W, TIP_MAX_W);
    Some((w, inner_w, rows))
}

/// Item / spell / buff / strip tips: width follows content within [TIP_MIN_W, TIP_MAX_W],
/// height grows with wrapped rows. With a UI hit, tip bottom-left meets the hover target's
/// top-right. With only a pointer (world mouseover), the tip sits near the cursor. Label
/// rect height equals the font size so the host cannot emit a second wrapped row inside one
/// slot (size-12 in a 14-tall box overlapped).
fn paint_hover_tooltip(
    frame: &mut Frame,
    tip: &str,
    hover: Option<Rect>,
    pointer: Option<(f32, f32)>,
    screen_w: f32,
    screen_h: f32,
) {
    const FONT: f32 = 12.0;
    const PAD_X: f32 = 10.0;
    const PAD_Y: f32 = 10.0;
    const GAP: f32 = 4.0;
    /// Keep the plate clear of the hover slot so the gold bottom edge stays readable.
    const ANCHOR_GAP: f32 = 6.0;
    // Reserved overlay band (above panels / modal / popups; below drag ghost).
    const Z_SHADOW: u32 = crate::state::Z_TOOLTIP;
    const Z_PLATE: u32 = crate::state::Z_TOOLTIP + 1;
    const Z_TEXT: u32 = crate::state::Z_TOOLTIP + 3;
    // Panel fill is 0.75 alpha; tips must hide chrome underneath or bag tabs bleed through.
    const TIP_FILL: [f32; 4] = [0.05, 0.15, 0.15, 0.94];

    let Some((w, inner_w, rows)) = layout_tip_rows(tip, FONT, PAD_X) else {
        return;
    };
    let n = rows.len().max(1);
    // One host render line per slot: label_h == FONT so lines_allowed stays 1.
    let h = PAD_Y * 2.0 + n as f32 * FONT + n.saturating_sub(1) as f32 * GAP;

    // UI hit: tip bottom-left ↔ target top-right (with a small gap). World mouseover: near cursor.
    // Flip / clamp so the plate stays on screen.
    let (tx, ty) = if let Some(hr) = hover {
        let mut x = hr.right();
        let mut y = hr.y - h - ANCHOR_GAP;
        if x + w > screen_w - 8.0 {
            x = (hr.x - w).max(8.0);
        }
        if y < 8.0 {
            y = (hr.bottom() + ANCHOR_GAP).min(screen_h - h - 8.0).max(8.0);
        }
        (x.max(8.0), y)
    } else if let Some((px, py)) = pointer {
        let mut x = px + 16.0;
        let mut y = py + 16.0;
        if x + w > screen_w - 8.0 {
            x = (px - w - 8.0).max(8.0);
        }
        if y + h > screen_h - 8.0 {
            y = (py - h - 8.0).max(8.0);
        }
        (x.max(8.0), y.max(8.0))
    } else {
        (screen_w * 0.5 - w * 0.5, 56.0)
    };

    let content = Rect::new(tx, ty, w, h).inset(tokens::UF_BORDER);
    frame.backdrop_shadow(content, Z_SHADOW, tokens::UF_BORDER);
    frame.backdrop(content, Z_PLATE, TIP_FILL, tokens::HOVER, tokens::UF_BORDER);
    let step = FONT + GAP;
    for (i, row) in rows.into_iter().enumerate() {
        let yr = ty + PAD_Y + i as f32 * step;
        match row {
            TipRow::Text(line, color) => {
                frame.label_outlined(
                    Rect::new(tx + PAD_X, yr, inner_w, FONT),
                    Z_TEXT,
                    line,
                    FONT,
                    color,
                    Align::Left,
                );
            }
            TipRow::SellPrice(copper) => {
                let prefix_w = tip_text_width(TIP_SELL_PREFIX, FONT);
                frame.label_outlined(
                    Rect::new(tx + PAD_X, yr, prefix_w, FONT),
                    Z_TEXT,
                    TIP_SELL_PREFIX,
                    FONT,
                    tokens::TEXT,
                    Align::Left,
                );
                let mw = tip_money_line_w(copper, FONT) - prefix_w;
                crate::money::paint(
                    frame,
                    Rect::new(tx + PAD_X + prefix_w, yr, mw.max(24.0), FONT),
                    Z_TEXT,
                    copper,
                    crate::money::MoneyStyle::Compact,
                );
            }
            TipRow::Rule => {
                // Hairline through the row slot (same cadence as text rows).
                frame.fill(
                    Rect::new(tx + PAD_X, yr + FONT * 0.5, inner_w, 1.0),
                    Z_TEXT,
                    [tokens::HOVER[0], tokens::HOVER[1], tokens::HOVER[2], 0.45],
                );
            }
        }
    }
}

/// Host tip line `|m{copper}` → sell-price row with coin icons.
fn parse_tip_money(line: &str) -> Option<u32> {
    let rest = line.strip_prefix("|m")?;
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

/// Leading `|cQ{n}` (quality) or `|cAARRGGBB` → plain text + optional colour.
fn tip_line_style(line: &str) -> (String, Option<[f32; 4]>) {
    let bytes = line.as_bytes();
    if bytes.len() >= 4 && bytes[0] == b'|' && bytes[1] == b'c' {
        if bytes[2] == b'Q' && bytes[3].is_ascii_digit() {
            let q = bytes[3] - b'0';
            return (line[4..].to_string(), Some(tokens::quality_text(q)));
        }
        if bytes.len() >= 10 && bytes[2..10].iter().all(|b| b.is_ascii_hexdigit()) {
            let hex = &line[2..10];
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&hex[2..4], 16),
                u8::from_str_radix(&hex[4..6], 16),
                u8::from_str_radix(&hex[6..8], 16),
            ) {
                let color = [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0];
                let mut text = line[10..].to_string();
                if let Some(plain) = text.strip_suffix("|r") {
                    text = plain.to_string();
                }
                return (text, Some(color));
            }
        }
    }
    (line.to_string(), None)
}

/// Approximate advance for layout / clip before the host paints.
///
/// The host steps `floor(advance) + 1` device px per glyph (`step_extra`). Bias for
/// dpi≈1 (1 device px = 1 logical) so a piece-tight label never wraps mid-CJK inside
/// a rect that still has height for a second row.
fn tip_char_width(c: char, size: f32) -> f32 {
    if c.is_ascii() {
        size * 0.55 + 1.0
    } else {
        size + 1.0
    }
}

fn tip_text_width(s: &str, size: f32) -> f32 {
    s.chars().map(|c| tip_char_width(c, size)).sum()
}

/// One line that fits `max_w`, with ASCII `...` when the source is longer.
fn clip_line(s: &str, max_w: f32, size: f32) -> String {
    if tip_text_width(s, size) <= max_w {
        return s.to_string();
    }
    const ELL: &str = "...";
    let ell_w = tip_text_width(ELL, size);
    let mut out = String::new();
    let mut w = 0.0;
    for c in s.chars() {
        let cw = tip_char_width(c, size);
        if w + cw + ell_w > max_w {
            break;
        }
        out.push(c);
        w += cw;
    }
    if out.is_empty() {
        ELL.to_string()
    } else {
        out.push_str(ELL);
        out
    }
}

pub(crate) fn wrap_tip_line(s: &str, max_w: f32, size: f32) -> Vec<String> {
    wrap_by_width(s, max_w, size, tip_char_width, false)
}

/// Plain (non-outline) advance: same host +1 device-px bias as [`tip_char_width`].
fn plain_char_width(c: char, size: f32) -> f32 {
    if c.is_ascii() {
        size * 0.55 + 1.0
    } else {
        size + 1.0
    }
}

#[cfg(test)]
fn plain_text_width(s: &str, size: f32) -> f32 {
    s.chars().map(|c| plain_char_width(c, size)).sum()
}

fn is_cjk_soft_break(c: char) -> bool {
    matches!(c, '。' | '！' | '？' | '；' | '…' | '、' | '，')
}

/// Last soft-break byte index in `cur` whose prefix is at least ~half of `max_w`.
fn soft_break_at(cur: &str, max_w: f32, size: f32, char_w: fn(char, f32) -> f32) -> Option<usize> {
    let min_w = max_w * 0.45;
    let mut best = None;
    let mut w = 0.0;
    for (i, c) in cur.char_indices() {
        w += char_w(c, size);
        if is_cjk_soft_break(c) && w >= min_w {
            let after = i + c.len_utf8();
            if after < cur.len() {
                best = Some(after);
            }
        }
    }
    best
}

fn wrap_by_width(
    s: &str,
    max_w: f32,
    size: f32,
    char_w: fn(char, f32) -> f32,
    prefer_soft: bool,
) -> Vec<String> {
    let measure = |t: &str| t.chars().map(|c| char_w(c, size)).sum::<f32>();
    // Epsilon: f32 measure round-trip can sit a hair under the plate inner width.
    if measure(s) <= max_w + 0.05 {
        return vec![s.to_string()];
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut cur_w = 0.0;
    for c in s.chars() {
        let cw = char_w(c, size);
        if !cur.is_empty() && cur_w + cw > max_w {
            let at = if prefer_soft {
                soft_break_at(&cur, max_w, size, char_w).unwrap_or(cur.len())
            } else {
                cur.len()
            };
            if at < cur.len() {
                let rest = cur[at..].to_string();
                out.push(cur[..at].to_string());
                cur = rest;
                cur_w = measure(&cur);
            } else {
                out.push(std::mem::take(&mut cur));
                cur_w = 0.0;
            }
        }
        cur.push(c);
        cur_w += cw;
    }
    if !cur.is_empty() || out.is_empty() {
        out.push(cur);
    }
    out
}

/// Gossip greeting: plain label measure + break after 。！？… when near the wrap point.
fn wrap_greet_line(s: &str, max_w: f32, size: f32) -> Vec<String> {
    wrap_by_width(s, max_w, size, plain_char_width, true)
}

#[cfg(test)]
mod tip_tests {
    use super::*;

    #[test]
    fn tip_line_parses_quality_and_hex() {
        let (plain, color) = tip_line_style("|cQ3精良之剑");
        assert_eq!(plain, "精良之剑");
        assert_eq!(color, Some(tokens::quality_text(3)));

        let (plain, color) = tip_line_style("|cff1eff00优秀披风");
        assert_eq!(plain, "优秀披风");
        assert_eq!(color, Some([0x1e as f32 / 255.0, 1.0, 0.0, 1.0]));

        let (plain, color) = tip_line_style("|cffb0b0b0银叶草|r");
        assert_eq!(plain, "银叶草");
        assert_eq!(
            color,
            Some([
                0xb0 as f32 / 255.0,
                0xb0 as f32 / 255.0,
                0xb0 as f32 / 255.0,
                1.0
            ])
        );

        let (plain, color) = tip_line_style("拾取后绑定");
        assert_eq!(plain, "拾取后绑定");
        assert_eq!(color, None);

        // Stock FACTION_BAR_COLORS[2] hostile → tip name prefix (hex round-trips).
        let hostile = tokens::faction_bar_color(2);
        let coded = format!("{}豺狼人", tokens::tip_rgb(hostile));
        assert!(coded.starts_with("|cff"), "{coded}");
        let (plain, color) = tip_line_style(&coded);
        assert_eq!(plain, "豺狼人");
        assert!(color.is_some());
        assert_eq!(tokens::faction_bar_color(4), [0.9, 0.7, 0.0, 1.0]);
        assert_eq!(tokens::faction_bar_color(5), [0.0, 0.6, 0.1, 1.0]);
    }

    #[test]
    fn wrap_splits_cjk_before_overflow() {
        let s = "在领口处写着“质检通过 艾尔”";
        let max_w = tip_char_width('中', 12.0) * 10.0;
        let rows = wrap_tip_line(s, max_w, 12.0);
        assert!(rows.len() >= 2, "{rows:?}");
        assert!(rows.iter().all(|r| tip_text_width(r, 12.0) <= max_w + 0.01));
        assert_eq!(rows.join(""), s);
    }

    #[test]
    fn short_line_stays_one_row() {
        assert_eq!(wrap_tip_line("拾取后绑定", 200.0, 12.0).len(), 1);
    }

    #[test]
    fn greet_wraps_after_ellipsis_not_mid_clause() {
        let s = "现在还不是让你长眠的时候。我会帮你起死回生……但你也要为此付出一些代价。";
        let max_w = crate::chrome::width::M - crate::chrome::PAD * 2.0;
        let rows = wrap_greet_line(s, max_w, 13.0);
        assert!(rows.len() >= 2, "{rows:?}");
        assert!(
            rows[0].ends_with('…') || rows[0].ends_with('。'),
            "greet should break on punctuation, got {:?}",
            rows[0]
        );
        assert!(
            !rows[0].ends_with("但你也要"),
            "must not orphan the price clause mid-phrase: {rows:?}"
        );
        assert_eq!(rows.join(""), s);
        assert!(rows
            .iter()
            .all(|r| plain_text_width(r, 13.0) <= max_w + 0.05));
    }

    #[test]
    fn tip_money_marker_parses() {
        assert_eq!(parse_tip_money("|m361"), Some(361));
        assert_eq!(parse_tip_money("|m"), None);
        assert_eq!(parse_tip_money("售价 3银"), None);
    }

    #[test]
    fn tip_hr_marker_is_a_rule_row() {
        let tip = "|cQ2测试剑\n装备后\n|cff20ff20力量 +4\n|hr\n|cQ1旧剑（当前）";
        let (_, _, rows) = layout_tip_rows(tip, 12.0, 10.0).expect("rows");
        assert!(
            rows.iter().any(|r| matches!(r, TipRow::Rule)),
            "expected |hr → Rule, got {rows:?}"
        );
        assert!(
            !rows
                .iter()
                .any(|r| matches!(r, TipRow::Text(t, _) if t == "|hr")),
            "|hr must not paint as literal text: {rows:?}"
        );
    }

    #[test]
    fn long_item_desc_fits_or_wraps_inside_max() {
        let tip = "|cQ0脏兮兮的东西\n你根本无法看出这个沾满污泥的东西到底是什么\n|m38";
        let (w, inner_w, rows) = layout_tip_rows(tip, 12.0, 10.0).expect("rows");
        assert!(w <= TIP_MAX_W + 0.01, "w={w}");
        assert!(rows.len() >= 3, "{rows:?}");
        for row in &rows {
            assert!(
                tip_row_width(row, 12.0) <= inner_w + 0.01,
                "row wider than plate: {row:?}"
            );
        }
    }

    #[test]
    fn clip_line_adds_ellipsis_when_too_wide() {
        let s = "将敌人变成绵羊，使其在周围到处闲逛";
        let max_w = tip_char_width('中', 12.0) * 6.0;
        let clipped = clip_line(s, max_w, 12.0);
        assert!(clipped.ends_with("..."), "{clipped}");
        assert!(tip_text_width(&clipped, 12.0) <= max_w + 0.5);
    }

    #[test]
    fn tip_width_clamps_to_min_and_max() {
        const PAD: f32 = 10.0;
        let (short_w, _, _) = layout_tip_rows("背包 (B)", 12.0, PAD).unwrap();
        assert!(
            (short_w - TIP_MIN_W).abs() < 0.01,
            "short tip should sit at MIN ({TIP_MIN_W}), got {short_w}"
        );

        // ~12 CJK → ~144+pad, between MIN and MAX so width tracks content.
        let mid = "精良之剑 · 双手剑";
        let mid_natural = tip_text_width(mid, 12.0) + PAD * 2.0;
        assert!(
            mid_natural > TIP_MIN_W && mid_natural < TIP_MAX_W,
            "{mid_natural}"
        );
        let (mid_w, _, mid_rows) = layout_tip_rows(mid, 12.0, PAD).unwrap();
        assert_eq!(
            mid_rows.len(),
            1,
            "medium tip must stay one row: {mid_rows:?}"
        );
        assert!(
            (mid_w - mid_natural).abs() < 0.5,
            "medium tip should track content ({mid_natural}), got {mid_w}"
        );

        let long = "甲".repeat(80);
        let (long_w, _, rows) = layout_tip_rows(&long, 12.0, PAD).unwrap();
        // Wrap then shrink to the widest piece — within one CJK of MAX, not a short strip.
        assert!(
            long_w > TIP_MAX_W - tip_char_width('甲', 12.0) - 1.0 && long_w <= TIP_MAX_W + 0.01,
            "long tip should hug MAX ({TIP_MAX_W}), got {long_w}"
        );
        assert!(rows.len() > 1, "long tip must wrap");
    }
}

fn panel_shell_size(
    frame: &mut Frame,
    state: &mut UiState,
    snap: &Snapshot,
    key: &str,
    title: &str,
    w: f32,
    h: f32,
) -> Rect {
    crate::chrome::paint_shell(frame, state, snap, key, title, w, h, 0.28)
}

fn paint_bank(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // One grid: vault ‖ bank-bag contents (same chrome rhythm as the B / talent panels).
    let cols = 8usize;
    let slot = 36.0;
    let gap = 6.0;
    let pad = crate::chrome::PAD;
    let slots = &snap.bank;
    // Paint only real seats — do not pad the last row out to `cols`.
    let n = slots.len().min(id::BANK_SLOT_COUNT as usize);
    let rows = ((n + cols - 1) / cols).max(1);
    let face_slot: f32 = 24.0;
    let footer_h = face_slot.max(crate::chrome::FOOTER_H);
    let grid_w = cols as f32 * slot + cols.saturating_sub(1) as f32 * gap;
    let grid_h = rows as f32 * slot + rows.saturating_sub(1) as f32 * gap;
    // Canvas well with PAD inset around the grid (matches bag / talent).
    let canvas_w = grid_w + pad * 2.0;
    let canvas_h = if slots.is_empty() {
        24.0 + pad * 2.0
    } else {
        grid_h + pad * 2.0
    };
    let content_w = pad * 2.0 + canvas_w;
    let h = crate::chrome::TITLE_H + pad + canvas_h + pad + footer_h + pad;
    let r = panel_shell_size(frame, state, snap, "bank", "银行", content_w, h);
    let z = state.panel_paint_z;
    // Sort: square icon button in the title strip (same seat as the bag panel).
    let sort = crate::chrome::title_btn_rect(r, 1.0, crate::chrome::TOOL_H);
    frame.icon_button(
        id::BANK_SORT,
        sort,
        z + 3,
        "Ability_Whirlwind",
        state.hover == Some(id::BANK_SORT),
    );
    let cx = crate::chrome::content_x(r);
    let cw = crate::chrome::content_w(r);
    let canvas = Rect::new(cx, crate::chrome::after_title(r), cw, canvas_h);
    frame.border_box(canvas, z + 3, tokens::SLOT, tokens::BORDER);
    if slots.is_empty() {
        frame.label(
            Rect::new(canvas.x + pad, canvas.y + pad, cw - pad * 2.0, 24.0),
            z + 4,
            "银行没有物品。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    } else {
        let gx = canvas.x + pad;
        let gy = canvas.y + pad;
        for (i, slot_s) in slots.iter().take(n).enumerate() {
            let c = i % cols;
            let row = i / cols;
            let sr = Rect::new(
                gx + c as f32 * (slot + gap),
                gy + row as f32 * (slot + gap),
                slot,
                slot,
            );
            let hid = HitId(id::BANK_BASE.0 + i as u32);
            let qborder = if slot_s.empty {
                tokens::BORDER
            } else {
                tokens::quality_border(slot_s.quality)
            };
            frame.border_box_w(
                sr,
                z + 4,
                tokens::SLOT,
                if state.hover == Some(hid) {
                    tokens::HOVER
                } else {
                    qborder
                },
                2.0,
            );
            if let Some(icon) = &slot_s.icon {
                let tint = if slot_s.unusable {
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
            if slot_s.count > 1 {
                // Bottom-right inside the icon, same as backpack slots.
                frame.label_outlined(
                    Rect::new(sr.x, sr.bottom() - 12.0, sr.w - 2.0, 12.0),
                    z + 6,
                    format!("{}", slot_s.count),
                    10.0,
                    tokens::TEXT,
                    Align::Right,
                );
            }
            frame.hits.push(crate::quad::Hit {
                id: hid,
                rect: sr,
                z: z + 7,
            });
        }
    }

    // Footer: bank-bag faces only (no「银行背包」label — same as the B panel).
    let footer = crate::chrome::footer_band(r, footer_h);
    let face_y = footer.y + (footer.h - face_slot) * 0.5;
    crate::chrome::paint_bag_face_row(
        frame,
        state,
        &snap.bank_bag_faces,
        id::BANK_BAG_FACE_BASE,
        Rect::new(footer.x, face_y, 0.0, 0.0),
        face_slot,
        4.0,
        z + 8,
    );
}

fn paint_craft(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    const VIS: usize = crate::input::CRAFT_VISIBLE;
    // Must match paint_craft_row / CRAFT_PREV·NEXT step in input.rs.
    const ROW_H: f32 = crate::chrome::list_row::H;
    const LIST_TOP: f32 = 40.0;
    let base = if snap.craft_title.is_empty() {
        "专业"
    } else {
        snap.craft_title.as_str()
    };
    // GetTradeSkillLine / GetCraftDisplaySkillLine: name then (rank/max).
    let title = if snap.craft_max > 0 || snap.craft_rank > 0 {
        format!("{base}（{}/{}）", snap.craft_rank, snap.craft_max)
    } else {
        base.to_string()
    };
    // Height from page size — face stack + bottom PAD (no trailing row gap).
    let h = LIST_TOP + crate::chrome::list_row::stack_h(VIS) + crate::chrome::PAD;
    let r = panel_shell_size(
        frame,
        state,
        snap,
        "craft",
        &title,
        crate::chrome::width::L,
        h,
    );
    // ☐材料齐备 left of ‹ › (title strip).
    paint_craft_have_mats(frame, state, r);
    // Own hit ids — must not share LIST_PREV/NEXT with an open spellbook.
    crate::chrome::paint_title_pager_ids(
        frame,
        state,
        r,
        state.panel_paint_z + 3,
        id::CRAFT_PREV,
        id::CRAFT_NEXT,
    );

    let view = crate::input::craft_view_indices(&snap.craft, state.craft_have_mats);
    let total = view.len();
    let off = crate::input::craft_list_offset(state, snap);
    if state.craft_offset != off {
        state.craft_offset = off;
    }
    if snap.craft.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 40.0),
            state.panel_paint_z + 4,
            "打开专业技能后配方会出现在这里。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }
    if total == 0 {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 40.0),
            state.panel_paint_z + 4,
            "没有材料齐备的配方。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }
    for (j, &idx) in view.iter().skip(off).take(VIS).enumerate() {
        paint_craft_row(frame, state, r, j, &snap.craft[idx], ROW_H, LIST_TOP);
    }
}

/// Title-bar「材料齐备」checkbox, seated left of the craft pager.
fn paint_craft_have_mats(frame: &mut Frame, state: &UiState, panel: Rect) {
    const W: f32 = 96.0;
    const GAP: f32 = 4.0;
    let pager = crate::chrome::title_btn_rect(panel, 1.0, crate::chrome::pager_width());
    let rect = Rect::new(pager.x - GAP - W, pager.y, W, pager.h);
    let hid = id::CRAFT_HAVE_MATS;
    let on = state.craft_have_mats;
    let hover = state.hover == Some(hid);
    let box_r = Rect::new(rect.x + 2.0, rect.y + (rect.h - 14.0) * 0.5, 14.0, 14.0);
    let rim = if on || hover {
        tokens::STAT_BUFF
    } else {
        tokens::BORDER
    };
    frame.border_box(box_r, state.panel_paint_z + 5, tokens::BAR_WELL, rim);
    if on {
        // Compact tick for the 14px well (options `paint_checkmark` is sized for 18px).
        let z = state.panel_paint_z + 7;
        let color = tokens::STAT_BUFF;
        let x0 = box_r.x + 2.5;
        let y0 = box_r.y + box_r.h * 0.52;
        for i in 0..3 {
            let t = i as f32;
            frame.fill(Rect::new(x0 + t * 1.6, y0 + t * 1.2, 2.2, 2.0), z, color);
        }
        let x1 = x0 + 4.5;
        let y1 = y0 + 3.5;
        for i in 0..4 {
            let t = i as f32;
            frame.fill(Rect::new(x1 + t * 1.5, y1 - t * 1.7, 2.2, 2.0), z, color);
        }
    }
    frame.label(
        Rect::new(
            box_r.right() + 6.0,
            rect.y,
            rect.right() - box_r.right() - 6.0,
            rect.h,
        ),
        state.panel_paint_z + 5,
        "材料齐备",
        12.0,
        tokens::TEXT,
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: hid,
        rect,
        z: state.panel_paint_z + 8,
    });
}

/// Title-bar「只显示可学」checkbox, seated left of the trainer pager.
/// Same chrome as the craft「材料齐备」filter.
fn paint_trainer_only_learnable(frame: &mut Frame, state: &UiState, panel: Rect) {
    const W: f32 = 96.0;
    const GAP: f32 = 4.0;
    let pager = crate::chrome::title_btn_rect(panel, 1.0, crate::chrome::pager_width());
    let rect = Rect::new(pager.x - GAP - W, pager.y, W, pager.h);
    let hid = id::TRAINER_ONLY_LEARNABLE;
    let on = state.trainer_only_learnable;
    let hover = state.hover == Some(hid);
    let box_r = Rect::new(rect.x + 2.0, rect.y + (rect.h - 14.0) * 0.5, 14.0, 14.0);
    let rim = if on || hover {
        tokens::STAT_BUFF
    } else {
        tokens::BORDER
    };
    frame.border_box(box_r, state.panel_paint_z + 5, tokens::BAR_WELL, rim);
    if on {
        // Compact tick for the 14px well (same as craft「材料齐备」).
        let z = state.panel_paint_z + 7;
        let color = tokens::STAT_BUFF;
        let x0 = box_r.x + 2.5;
        let y0 = box_r.y + box_r.h * 0.52;
        for i in 0..3 {
            let t = i as f32;
            frame.fill(Rect::new(x0 + t * 1.6, y0 + t * 1.2, 2.2, 2.0), z, color);
        }
        let x1 = x0 + 4.5;
        let y1 = y0 + 3.5;
        for i in 0..4 {
            let t = i as f32;
            frame.fill(Rect::new(x1 + t * 1.5, y1 - t * 1.7, 2.2, 2.0), z, color);
        }
    }
    frame.label(
        Rect::new(
            box_r.right() + 6.0,
            rect.y,
            rect.right() - box_r.right() - 6.0,
            rect.h,
        ),
        state.panel_paint_z + 5,
        "只显示可学",
        12.0,
        tokens::TEXT,
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: hid,
        rect,
        z: state.panel_paint_z + 8,
    });
}

fn paint_craft_row(
    frame: &mut Frame,
    state: &UiState,
    panel: Rect,
    j: usize,
    row: &CraftRow,
    row_h: f32,
    list_top: f32,
) {
    let yr = panel.y + list_top + j as f32 * row_h;
    let rr = Rect::new(panel.x + 12.0, yr, panel.w - 24.0, row_h - 4.0);
    let hid = HitId(id::CRAFT_BASE.0 + j as u32);
    let all_hid = HitId(id::CRAFT_ALL_BASE.0 + j as u32);
    let qty_down = HitId(id::CRAFT_QTY_DOWN_BASE.0 + j as u32);
    let qty_up = HitId(id::CRAFT_QTY_UP_BASE.0 + j as u32);
    let row_hid = HitId(id::CRAFT_ROW_BASE.0 + j as u32);
    let dim = if row.available { 1.0 } else { 0.55 };
    // ‹ n › · 制造 · 全部 — reserve before clipping name/reagents.
    const STEP_W: f32 = 22.0;
    const QTY_W: f32 = 28.0;
    const CRAFT_W: f32 = 42.0;
    const ALL_W: f32 = 42.0;
    const GAP: f32 = 3.0;
    const BTN_H: f32 = 22.0;
    // Same face size as merchant / trainer / loot (`chrome::list_row`).
    const ICON: f32 = crate::chrome::list_row::ICON;
    const ICON_PAD: f32 = crate::chrome::list_row::ICON_PAD;
    const TEXT_GAP: f32 = crate::chrome::list_row::TEXT_GAP;
    let btn_y = rr.y + (rr.h - BTN_H) * 0.5;
    let x_all = rr.right() - ALL_W - 8.0;
    let x_craft = x_all - GAP - CRAFT_W;
    let x_up = x_craft - GAP - STEP_W;
    let x_qty = x_up - GAP - QTY_W;
    let x_down = x_qty - GAP - STEP_W;
    let icon_r = Rect::new(rr.x + ICON_PAD, rr.y + (rr.h - ICON) * 0.5, ICON, ICON);
    let text_x = icon_r.right() + TEXT_GAP;
    let text_w = x_down - text_x - 6.0;
    let row_hov = state.hover == Some(row_hid);
    let border = if row_hov {
        tokens::HOVER
    } else {
        tokens::BORDER
    };

    frame.border_box(rr, state.panel_paint_z + 4, tokens::SLOT, border);
    // Body hit under the buttons: host enriches product tip from `product_entry`.
    frame.hits.push(crate::quad::Hit {
        id: row_hid,
        rect: Rect::new(rr.x, rr.y, (x_down - rr.x - GAP).max(24.0), rr.h),
        z: state.panel_paint_z + 5,
    });
    const NAME_H: f32 = 16.0;
    const REAG_H: f32 = 14.0;
    // Icon + (title · reagents) each centered in the row — not top-pinned.
    if let Some(icon) = &row.icon {
        frame.quads.push(crate::quad::Quad {
            rect: icon_r,
            z: state.panel_paint_z + 5,
            color: [1.0, 1.0, 1.0, dim],
            texture: Some(icon.clone()),
            uv: Some(tokens::ICON_CROP),
            text: None,
            corners: None,
        });
    }
    // Stock colours the name by skill-up band even when mats are short.
    let mut name_color = tokens::craft_difficulty(row.difficulty);
    if !row.available {
        name_color[3] *= 0.55;
    }
    let name_label = if row.num_available > 0 {
        format!("{}（{}）", row.name, row.num_available)
    } else {
        row.name.clone()
    };
    let has_reag = !row.reagents.is_empty();
    let text_block_h = if has_reag { NAME_H + REAG_H } else { NAME_H };
    let text_y0 = rr.y + (rr.h - text_block_h) * 0.5;
    frame.label(
        Rect::new(text_x, text_y0, text_w, NAME_H),
        state.panel_paint_z + 5,
        clip_line(&name_label, text_w, 12.0),
        12.0,
        name_color,
        Align::Left,
    );
    if has_reag {
        // Only short reagents go red; present mats stay dim even if tools / other mats fail.
        paint_craft_reagents(
            frame,
            Rect::new(text_x, text_y0 + NAME_H, text_w, REAG_H),
            state.panel_paint_z + 5,
            &row.reagents,
        );
    }
    let qty = state.craft_qty(row.spell_id, row.num_available);
    frame.button(
        qty_down,
        Rect::new(x_down, btn_y, STEP_W, BTN_H),
        state.panel_paint_z + 6,
        "‹",
        state.hover == Some(qty_down),
    );
    frame.label(
        Rect::new(x_qty, btn_y, QTY_W, BTN_H),
        state.panel_paint_z + 6,
        format!("{qty}"),
        12.0,
        tokens::TEXT,
        Align::Center,
    );
    frame.button(
        qty_up,
        Rect::new(x_up, btn_y, STEP_W, BTN_H),
        state.panel_paint_z + 6,
        "›",
        state.hover == Some(qty_up),
    );
    frame.button(
        hid,
        Rect::new(x_craft, btn_y, CRAFT_W, BTN_H),
        state.panel_paint_z + 6,
        "制造",
        state.hover == Some(hid),
    );
    frame.button(
        all_hid,
        Rect::new(x_all, btn_y, ALL_W, BTN_H),
        state.panel_paint_z + 6,
        "全部",
        state.hover == Some(all_hid),
    );
}

/// Recipe reagents on one line: `铜锭×4，锡锭×1`. Red only when that reagent is short.
fn paint_craft_reagents(
    frame: &mut Frame,
    rect: Rect,
    z: u32,
    reagents: &[crate::snapshot::CraftReagent],
) {
    const SIZE: f32 = 10.0;
    const SEP: &str = "，";
    const ELL: &str = "...";
    let sep_w = tip_text_width(SEP, SIZE);
    let ell_w = tip_text_width(ELL, SIZE);
    let mut x = rect.x;
    let mut first = true;
    for (i, re) in reagents.iter().enumerate() {
        let label = re.label();
        let color = if re.short() {
            tokens::COMBAT_BORDER
        } else {
            tokens::TEXT_DIM
        };
        let piece_w = tip_text_width(&label, SIZE);
        let lead = if first { 0.0 } else { sep_w };
        let more = i + 1 < reagents.len();
        // Leave room for "..." when later reagents won't fit.
        let reserve = if more { ell_w } else { 0.0 };
        if x + lead + piece_w + reserve > rect.right() + 0.5 {
            if !first {
                frame.label(
                    Rect::new(x, rect.y, (rect.right() - x).max(0.0), rect.h),
                    z,
                    ELL.to_string(),
                    SIZE,
                    tokens::TEXT_DIM,
                    Align::Left,
                );
            } else {
                frame.label(
                    rect,
                    z,
                    clip_line(&label, rect.w, SIZE),
                    SIZE,
                    color,
                    Align::Left,
                );
            }
            return;
        }
        if !first {
            // Seat in the remaining run so a hair-narrow sep box cannot wrap the comma.
            frame.label(
                Rect::new(x, rect.y, (rect.right() - x).max(0.0), rect.h),
                z,
                SEP.to_string(),
                SIZE,
                tokens::TEXT_DIM,
                Align::Left,
            );
            x += sep_w;
        }
        // Remaining width, not `piece_w`: a piece-tight box wraps CJK when the estimate
        // is still a hair short; left-aligned ink only occupies the glyph run.
        frame.label(
            Rect::new(x, rect.y, (rect.right() - x).max(0.0), rect.h),
            z,
            label,
            SIZE,
            color,
            Align::Left,
        );
        x += piece_w;
        first = false;
    }
}

/// Character panel outer size (host seats the 3D booth from the same layout).
/// Content group ≈ 452px with the wider stats column; [`chrome::width::L`] still fits.
pub const CHARACTER_PANEL_W: f32 = crate::chrome::width::L;
/// Title → well (8×36 + gaps) → weapon row → pad. No separate name row under the chrome.
pub const CHARACTER_PANEL_H: f32 = {
    const SLOT: f32 = 36.0;
    const GAP: f32 = 4.0;
    const ROWS: f32 = 8.0;
    const WELL_H: f32 = ROWS * SLOT + (ROWS - 1.0) * GAP;
    const WELL_TOP: f32 = crate::chrome::TITLE_H + crate::chrome::PAD;
    WELL_TOP + WELL_H + crate::chrome::BAND_GAP + SLOT + crate::chrome::PAD
};

/// Vanilla paperdoll columns (wire 0..18): sides + weapons under the model.
const CHAR_LEFT: [usize; 8] = [0, 1, 2, 14, 4, 3, 18, 8]; // head…wrist
const CHAR_RIGHT: [usize; 8] = [9, 5, 6, 7, 10, 11, 12, 13]; // hands…trinket
const CHAR_BOTTOM: [usize; 3] = [15, 16, 17]; // main / off / ranged

/// Empty-slot silhouettes from `PaperDollItemFrame.dbc` (`UI-PaperDoll-Slot-*`).
fn equip_slot_bg(si: usize) -> &'static str {
    match si {
        0 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Head",
        1 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Neck",
        2 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Shoulder",
        3 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Shirt",
        4 | 14 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Chest", // back reuses chest art
        5 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Waist",
        6 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Legs",
        7 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Feet",
        8 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Wrists",
        9 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Hands",
        10 | 11 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Finger",
        12 | 13 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Trinket",
        15 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-MainHand",
        16 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-SecondaryHand",
        17 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Ranged",
        18 => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Tabard",
        _ => "Interface\\PaperDoll\\UI-PaperDoll-Slot-Chest",
    }
}

/// Paperdoll well in screen space when the character panel is open.
pub fn character_model_rect(state: &UiState, snap: &Snapshot) -> Option<Rect> {
    paperdoll_model_rect(state, snap, "character", true)
}

/// Paperdoll well when the observe panel is open (no stats column).
pub fn inspect_model_rect(state: &UiState, snap: &Snapshot) -> Option<Rect> {
    if !state.inspect_open {
        return None;
    }
    paperdoll_model_rect(state, snap, "inspect", false)
}

fn paperdoll_model_rect(
    state: &UiState,
    snap: &Snapshot,
    key: &str,
    with_stats: bool,
) -> Option<Rect> {
    if key == "character" && !state.character_open {
        return None;
    }
    let (x, y, w, h) =
        crate::chrome::centered_seat(snap, CHARACTER_PANEL_W, CHARACTER_PANEL_H, 0.28);
    let r = crate::chrome::panel_rect(state, snap, key, x, y, w, h);
    Some(paperdoll_well_in(r, with_stats))
}

/// Stats column width: label + `base+bonus` + final value.
const CHAR_STATS_W: f32 = 148.0;

fn paperdoll_well_in(panel: Rect, with_stats: bool) -> Rect {
    let slot_sz = 36.0;
    let gap = 4.0;
    let well_w = 200.0;
    // Eight side rows (vanilla); weapons sit under the well.
    let rows = 8.0;
    let well_h = rows * slot_sz + (rows - 1.0) * gap;
    let well_y = panel.y + crate::chrome::TITLE_H + crate::chrome::PAD;
    // left slots | well | right slots [| stats] — centred as a group inside the panel.
    let stats_extra = if with_stats { 12.0 + CHAR_STATS_W } else { 0.0 };
    let group_w = slot_sz + 10.0 + well_w + 10.0 + slot_sz + stats_extra;
    let group_x = panel.x + (panel.w - group_w) * 0.5;
    let well_x = group_x + slot_sz + 10.0;
    Rect::new(well_x, well_y, well_w, well_h)
}

fn paint_character(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    paint_paperdoll(
        frame,
        state,
        snap,
        PaperdollOpts {
            key: "character",
            title: format!("{}  等级 {}", snap.player.name, snap.player.level),
            equipment: &snap.equipment,
            with_stats: true,
            equip_hit_base: id::EQUIP_BASE,
            model_hit: id::CHAR_MODEL,
        },
    );
}

struct PaperdollOpts<'a> {
    key: &'a str,
    title: String,
    equipment: &'a [crate::snapshot::EquipSlotSnap],
    with_stats: bool,
    equip_hit_base: HitId,
    model_hit: HitId,
}

/// Shared C / observe paperdoll: left | model | right [| stats]; weapons under the well.
fn paint_paperdoll(
    frame: &mut Frame,
    state: &mut UiState,
    snap: &Snapshot,
    opts: PaperdollOpts<'_>,
) {
    let r = panel_shell_size(
        frame,
        state,
        snap,
        opts.key,
        &opts.title,
        CHARACTER_PANEL_W,
        CHARACTER_PANEL_H,
    );

    let slot_sz = 36.0;
    let gap = 4.0;
    let well = paperdoll_well_in(r, opts.with_stats);
    if opts.key == "character" {
        state.char_model_rect = Some(well);
    } else {
        state.inspect_model_rect = Some(well);
    }
    // Edge ring only — host composites the PlayerModel booth into the open well.
    paint_well_ring(frame, well, state.panel_paint_z + 3);
    // Drag-rotate hit covers the open well (slots sit outside it).
    frame.hits.push(crate::quad::Hit {
        id: opts.model_hit,
        rect: well,
        z: state.panel_paint_z + 4,
    });

    let left_x = well.x - slot_sz - 10.0;
    let right_x = well.right() + 10.0;
    for (x, indices) in [(left_x, &CHAR_LEFT[..]), (right_x, &CHAR_RIGHT[..])] {
        for (row, &si) in indices.iter().enumerate() {
            let Some(eq) = opts.equipment.get(si) else {
                continue;
            };
            let y = well.y + row as f32 * (slot_sz + gap);
            let sr = Rect::new(x, y, slot_sz, slot_sz);
            paint_equip_slot(frame, state, eq, sr, si, opts.equip_hit_base);
        }
    }

    // Main / off / ranged centred under the model well.
    let bottom_y = well.bottom() + crate::chrome::BAND_GAP;
    let bottom_w = 3.0 * slot_sz + 2.0 * gap;
    let bottom_x = well.x + (well.w - bottom_w) * 0.5;
    for (col, &si) in CHAR_BOTTOM.iter().enumerate() {
        let Some(eq) = opts.equipment.get(si) else {
            continue;
        };
        let sr = Rect::new(
            bottom_x + col as f32 * (slot_sz + gap),
            bottom_y,
            slot_sz,
            slot_sz,
        );
        paint_equip_slot(frame, state, eq, sr, si, opts.equip_hit_base);
    }

    if !opts.with_stats {
        return;
    }

    let st = &snap.char_stats;
    let stats: [(&str, &crate::snapshot::StatParts); 6] = [
        ("力量", &st.strength),
        ("敏捷", &st.agility),
        ("耐力", &st.stamina),
        ("智力", &st.intellect),
        ("精神", &st.spirit),
        ("护甲", &st.armor),
    ];
    let stats_x = right_x + slot_sz + 12.0;
    for (i, (name, parts)) in stats.iter().enumerate() {
        let yr = well.y + i as f32 * 22.0;
        let row = Rect::new(stats_x, yr, CHAR_STATS_W, 20.0);
        paint_stat_row(frame, state, row, i, name, parts);
    }

    // Live combat rates under the primary column (same numbers the Agility hover lists).
    let rates: &[(&str, String)] = &[
        ("暴击", format!("{:.1}%", st.melee_crit)),
        ("远程暴击", format!("{:.1}%", st.ranged_crit)),
        ("闪躲", format!("{:.1}%", st.dodge)),
        ("招架", format!("{:.1}%", st.parry)),
        ("格挡", format!("{:.1}%", st.block)),
    ];
    let rates_y0 = well.y + 6.0 * 22.0 + crate::chrome::BAND_GAP;
    for (i, (name, val)) in rates.iter().enumerate() {
        let yr = rates_y0 + i as f32 * 18.0;
        if yr + 16.0 > well.bottom() + 4.0 {
            break;
        }
        frame.label_outlined(
            Rect::new(stats_x, yr, CHAR_STATS_W - 44.0, 16.0),
            state.panel_paint_z + 4,
            (*name).to_string(),
            11.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        frame.label_outlined(
            Rect::new(stats_x + CHAR_STATS_W - 44.0, yr, 44.0, 16.0),
            state.panel_paint_z + 4,
            val.clone(),
            11.0,
            tokens::TEXT,
            Align::Right,
        );
    }
}

/// One paperdoll stat row: `名  初值+加成` left, final right (green/red when buffed).
fn paint_stat_row(
    frame: &mut Frame,
    state: &UiState,
    row: Rect,
    index: usize,
    name: &str,
    parts: &crate::snapshot::StatParts,
) {
    let hid = HitId(id::CHAR_STAT_BASE.0 + index as u32);
    let hov = state.hover == Some(hid);
    if hov {
        frame.fill(row, state.panel_paint_z + 3, [1.0, 0.82, 0.0, 0.12]);
    }
    frame.hits.push(crate::quad::Hit {
        id: hid,
        rect: row,
        z: state.panel_paint_z + 8,
    });

    let mid = if parts.has_bonus() {
        format_stat_bonus(parts)
    } else {
        String::new()
    };
    let left = if mid.is_empty() {
        name.to_string()
    } else {
        format!("{name}  {mid}")
    };
    frame.label_outlined(
        Rect::new(row.x, row.y, row.w - 40.0, row.h),
        state.panel_paint_z + 4,
        left,
        12.0,
        tokens::TEXT,
        Align::Left,
    );

    let color = if parts.neg < 0 {
        tokens::STAT_DEBUFF
    } else if parts.pos > 0 {
        tokens::STAT_BUFF
    } else {
        tokens::TEXT
    };
    frame.label_outlined(
        Rect::new(row.right() - 44.0, row.y, 44.0, row.h),
        state.panel_paint_z + 4,
        parts.value.to_string(),
        12.0,
        color,
        Align::Right,
    );
}

/// Stock-style `base+pos` / `base+posneg` fragment for the middle column.
fn format_stat_bonus(parts: &crate::snapshot::StatParts) -> String {
    let mut s = parts.base.to_string();
    if parts.pos > 0 {
        s.push_str(&format!("+{}", parts.pos));
    }
    if parts.neg < 0 {
        s.push_str(&format!("{}", parts.neg));
    }
    s
}

fn paint_well_ring(frame: &mut Frame, well: Rect, z: u32) {
    const W: f32 = 1.0;
    let c = tokens::BORDER;
    frame.fill(Rect::new(well.x, well.y, well.w, W), z, c);
    frame.fill(Rect::new(well.x, well.bottom() - W, well.w, W), z, c);
    frame.fill(Rect::new(well.x, well.y, W, well.h), z, c);
    frame.fill(Rect::new(well.right() - W, well.y, W, well.h), z, c);
}

fn paint_equip_slot(
    frame: &mut Frame,
    state: &UiState,
    eq: &crate::snapshot::EquipSlotSnap,
    sr: Rect,
    si: usize,
    hit_base: HitId,
) {
    let hid = HitId(hit_base.0 + si as u32);
    let hov = state.hover == Some(hid);
    let qborder = if eq.empty {
        tokens::BORDER
    } else {
        tokens::quality_border(eq.quality)
    };
    frame.border_box(
        sr,
        state.panel_paint_z + 4,
        tokens::SLOT,
        if hov { tokens::HOVER } else { qborder },
    );
    // Item icon when worn; otherwise the stock PaperDoll slot silhouette (no Chinese label).
    let (tex, crop) = if let Some(icon) = &eq.icon {
        (icon.clone(), Some(tokens::ICON_CROP))
    } else {
        (equip_slot_bg(si).to_string(), None)
    };
    frame.quads.push(crate::quad::Quad {
        rect: sr.inset(2.0),
        z: state.panel_paint_z + 5,
        color: [1.0, 1.0, 1.0, 1.0],
        texture: Some(tex),
        uv: crop,
        text: None,
        corners: None,
    });
    frame.hits.push(crate::quad::Hit {
        id: hid,
        rect: sr,
        z: state.panel_paint_z + 8,
    });
}

fn paint_skills(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // Two columns of skill lines, so the whole table fits one page — no title pager,
    // no scroll offset. Height tracks content but never dips below the options panel
    // (「选项」) height: light characters read at the system-preference rhythm; a
    // maxed-out character (武器技能 + 护甲精通 + 语言) grows to fit all rows instead
    // of clipping the bottom category.
    const COLS: usize = 2;
    const ROW_H: f32 = 22.0;
    const SEC_H: f32 = 18.0;
    const COL_GAP: f32 = 24.0;
    const NAME_W: f32 = 104.0;
    const VAL_W: f32 = 56.0;
    const ROW_GAP: f32 = 8.0;
    // Options body_h (玩法 + 音量 rows), re-derived here so the floor matches
    // paint_options without sharing its consts.
    const OPT_BODY_H: f32 =
        18.0 + 3.0 * 36.0 + 2.0 * 6.0 + 14.0 + 18.0 + 3.0 * 36.0 + 2.0 * 6.0 + 16.0;
    const FLOOR_H: f32 = crate::chrome::TITLE_H + crate::chrome::BAND_GAP + OPT_BODY_H;

    if snap.skills.is_empty() {
        let r = panel_shell_size(
            frame,
            state,
            snap,
            "skills",
            "技能",
            crate::chrome::width::L,
            FLOOR_H,
        );
        let cx0 = crate::chrome::content_x(r);
        let cw = crate::chrome::content_w(r);
        let list_y0 = r.y + crate::chrome::TITLE_H + crate::chrome::BAND_GAP;
        frame.label(
            Rect::new(cx0, list_y0, cw, 24.0),
            state.panel_paint_z + 4,
            "（暂无技能数据）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }

    // A column's row count = skill rows it holds + category headers opened in it.
    // Split the ordered list at a category boundary (never mid-category) and balance
    // column heights, not item counts — so a dense tail category (语言) does not pile
    // alone in the short column.
    let n = snap.skills.len();
    let total_rows = n + snap
        .skills
        .iter()
        .enumerate()
        .filter(|(i, sk)| *i == 0 || sk.category != snap.skills[i - 1].category)
        .count();
    let target = total_rows.div_ceil(2);
    let rows_up_to = |cut: usize| -> usize {
        let mut rows = 0usize;
        for (i, sk) in snap.skills.iter().enumerate().take(cut) {
            if i == 0 || sk.category != snap.skills[i - 1].category {
                rows += 1; // header row
            }
            rows += 1; // skill row
        }
        rows
    };

    let mut split = n;
    let mut left_rows = total_rows;
    let mut right_rows = 0usize;
    if n > 1 {
        let mut best = 1usize;
        let mut best_diff = usize::MAX;
        let mut best_left = 0usize;
        for cut in 1..n {
            if snap.skills[cut].category == snap.skills[cut - 1].category {
                continue; // never cut a category in two
            }
            let lr = rows_up_to(cut);
            if lr > target + 1 {
                break; // left over-full; later cuts are worse
            }
            let rr = total_rows - lr;
            let diff = (lr as i64 - rr as i64).unsigned_abs() as usize;
            if diff < best_diff {
                best_diff = diff;
                best = cut;
                best_left = lr;
            }
        }
        split = best;
        left_rows = best_left;
        right_rows = total_rows - left_rows;
    }
    let max_col_rows = left_rows.max(right_rows).max(1);

    // Body height = tallest column's rows × pitch + bottom PAD. Shell height is
    // title + band gap above the body; take the options floor so light panels stay
    // aligned to 系统偏好.
    let body_h = max_col_rows as f32 * ROW_H + crate::chrome::PAD;
    let panel_h = (crate::chrome::TITLE_H + crate::chrome::BAND_GAP + body_h).max(FLOOR_H);
    let r = panel_shell_size(
        frame,
        state,
        snap,
        "skills",
        "技能",
        crate::chrome::width::L,
        panel_h,
    );
    let cx0 = crate::chrome::content_x(r);
    let cw = crate::chrome::content_w(r);
    let col_w = (cw - COL_GAP) / COLS as f32;
    let list_y0 = r.y + crate::chrome::TITLE_H + crate::chrome::BAND_GAP;

    let paint_col = |frame: &mut Frame, x: f32, items: &[&SkillSnap]| {
        let mut y = list_y0;
        let mut last_cat = String::new();
        for sk in items {
            if sk.category != last_cat {
                last_cat = sk.category.clone();
                frame.label(
                    Rect::new(x, y, col_w, SEC_H),
                    state.panel_paint_z + 4,
                    last_cat.clone(),
                    12.0,
                    tokens::HOVER,
                    Align::Left,
                );
                y += ROW_H;
            }
            let frac = if sk.max > 0 {
                sk.value as f32 / sk.max as f32
            } else {
                0.0
            };
            let bar_x = x + NAME_W + ROW_GAP;
            let val_x = x + col_w - VAL_W;
            let bar_w = (val_x - ROW_GAP - bar_x).max(32.0);
            frame.label(
                Rect::new(x, y, NAME_W, 18.0),
                state.panel_paint_z + 4,
                sk.name.clone(),
                11.0,
                tokens::TEXT,
                Align::Left,
            );
            let br = Rect::new(bar_x, y + 4.0, bar_w, 10.0);
            frame.bar(
                br,
                state.panel_paint_z + 4,
                frac.clamp(0.0, 1.0),
                tokens::XP,
            );
            frame.label(
                Rect::new(val_x, y, VAL_W, 18.0),
                state.panel_paint_z + 4,
                format!("{}/{}", sk.value, sk.max),
                11.0,
                tokens::TEXT_DIM,
                Align::Right,
            );
            y += ROW_H;
        }
    };

    let all: Vec<&SkillSnap> = snap.skills.iter().collect();
    let (left, right) = all.split_at(split);
    paint_col(frame, cx0, left);
    if !right.is_empty() {
        paint_col(frame, cx0 + col_w + COL_GAP, right);
    }
}

fn paint_reputation(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // Flat list with category headers (Alliance / Horde / …): standing bars coloured
    // like stock FACTION_BAR_COLORS; ‹ › / wheel page when the list is long.
    const ROW_H: f32 = 24.0;
    const NAME_W: f32 = 140.0;
    const RANK_W: f32 = 48.0;
    const VAL_W: f32 = 72.0;
    let vis = crate::input::REPUTATION_VISIBLE;
    let rows = &snap.reputations;
    let total = rows.len();
    let off = state
        .list_offset
        .min(crate::input::page_max_offset(total, vis));
    if state.list_offset != off {
        state.list_offset = off;
    }
    let h = crate::chrome::TITLE_H
        + crate::chrome::BAND_GAP
        + vis as f32 * ROW_H
        + crate::chrome::PAD;
    let r = panel_shell_size(
        frame,
        state,
        snap,
        "reputation",
        "声望",
        crate::chrome::width::L,
        h.max(300.0),
    );
    list_pager(frame, state, r);
    let list_y0 = r.y + crate::chrome::TITLE_H + crate::chrome::BAND_GAP;
    let cx0 = crate::chrome::content_x(r);
    let cw = crate::chrome::content_w(r);

    if rows.is_empty() {
        frame.label(
            Rect::new(cx0, list_y0, cw, 24.0),
            state.panel_paint_z + 4,
            "（暂无声望数据）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }

    for (j, row) in rows.iter().skip(off).take(vis).enumerate() {
        let yr = list_y0 + j as f32 * ROW_H;
        let hr = Rect::new(cx0, yr, cw, ROW_H - 2.0);
        if row.is_header {
            frame.label(
                Rect::new(hr.x, hr.y, hr.w, 18.0),
                state.panel_paint_z + 4,
                row.name.clone(),
                12.0,
                tokens::HOVER,
                Align::Left,
            );
            continue;
        }
        let hid = HitId(id::REP_ROW_BASE.0 + j as u32);
        let hover = state.hover == Some(hid);
        if hover {
            frame.fill(hr, state.panel_paint_z + 3, [1.0, 0.82, 0.0, 0.08]);
        }
        let bar_color = tokens::faction_bar_color(row.standing_id.max(1));
        let frac = if row.max > 0 {
            (row.value as f32 / row.max as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let name_w = NAME_W.min(hr.w * 0.35);
        frame.label(
            Rect::new(hr.x, hr.y, name_w, 18.0),
            state.panel_paint_z + 4,
            row.name.clone(),
            11.0,
            tokens::TEXT,
            Align::Left,
        );
        let rank_x = hr.x + name_w + 6.0;
        frame.label(
            Rect::new(rank_x, hr.y, RANK_W, 18.0),
            state.panel_paint_z + 4,
            row.rank_label.clone(),
            11.0,
            bar_color,
            Align::Left,
        );
        let val_x = hr.right() - VAL_W;
        let bar_x = rank_x + RANK_W + 6.0;
        let bar_w = (val_x - 6.0 - bar_x).max(32.0);
        let br = Rect::new(bar_x, hr.y + 6.0, bar_w, 10.0);
        frame.bar(br, state.panel_paint_z + 4, frac, bar_color);
        frame.label(
            Rect::new(val_x, hr.y, VAL_W, 18.0),
            state.panel_paint_z + 4,
            format!("{}/{}", row.value, row.max),
            11.0,
            tokens::TEXT_DIM,
            Align::Right,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: hr,
            z: state.panel_paint_z + 6,
        });
    }
}

fn paint_inspect(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // Same paperdoll as C (slots + 3D well); no stats column, slots are tip-only.
    let Some(ins) = snap.inspect.as_ref() else {
        let r = panel_shell_size(
            frame,
            state,
            snap,
            "inspect",
            "观察",
            CHARACTER_PANEL_W,
            CHARACTER_PANEL_H,
        );
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 24.0),
            state.panel_paint_z + 4,
            "（暂无目标装备）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    };
    let class_bit = if ins.class_name.is_empty() {
        String::new()
    } else {
        format!("  {}", ins.class_name)
    };
    paint_paperdoll(
        frame,
        state,
        snap,
        PaperdollOpts {
            key: "inspect",
            title: format!("{}  等级 {}{}", ins.name, ins.level, class_bit),
            equipment: &ins.equipment,
            with_stats: false,
            equip_hit_base: id::INSPECT_EQUIP_BASE,
            model_hit: id::INSPECT_MODEL,
        },
    );
}

fn paint_talents(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // Classic trees are 4 columns × ≤7 tiers; prefer a tall shell, pixel-scroll when clipped.
    const CELL: f32 = 48.0;
    const GAP: f32 = 14.0;
    const COLS: u32 = 4;
    const TAB_H: f32 = 36.0;
    const TAB_ICON: f32 = crate::chrome::list_row::ICON;
    const TAB_ICON_PAD: f32 = 4.0;
    const TAB_TEXT_GAP: f32 = crate::chrome::list_row::TEXT_GAP;
    // Title + tabs above the canvas, plus bottom PAD (no tool row).
    // Header→tabs and tabs→canvas both use PAD, same as the side / bottom inset.
    const CHROME_H: f32 = crate::chrome::TITLE_H + crate::chrome::PAD + TAB_H + crate::chrome::PAD;
    const CANVAS_PAD: f32 = 24.0;
    let pitch = CELL + GAP;
    let grid_w = COLS as f32 * CELL + (COLS - 1) as f32 * GAP;
    let panel_w = crate::chrome::width::fit(grid_w + 56.0);
    let max_tier = snap
        .talent_nodes
        .iter()
        .map(|n| n.tier)
        .max()
        .unwrap_or(7)
        .max(1);
    let want_h = CHROME_H + CANVAS_PAD + max_tier as f32 * pitch;
    let panel_h = want_h.min(snap.screen_h * 0.88).max(360.0);
    // Unused points in the title (same rhythm as craft「专业（rank/max）」).
    let title = format!("天赋（{}）", snap.talent_points);
    let r = panel_shell_size(frame, state, snap, "talents", &title, panel_w, panel_h);
    let cx = crate::chrome::content_x(r);
    let cw = crate::chrome::content_w(r);
    // Header→tabs gap equals PAD, same as the side / bottom inset.
    let tabs_y = crate::chrome::after_title(r);

    if snap.talent_tabs.is_empty() {
        frame.label(
            Rect::new(cx, tabs_y + 8.0, cw, 24.0),
            state.panel_paint_z + 4,
            "（暂无天赋数据）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Center,
        );
        return;
    }

    let tab = state
        .talent_tab
        .min(snap.talent_tabs.len().saturating_sub(1));
    let n_tabs = snap.talent_tabs.len().max(1);
    let tab_gap = 6.0;
    let tab_w = ((cw - tab_gap * (n_tabs - 1) as f32) / n_tabs as f32)
        .min(120.0)
        .max(88.0);
    let tabs_w = n_tabs as f32 * tab_w + (n_tabs - 1) as f32 * tab_gap;
    let tabs_x = cx + ((cw - tabs_w) * 0.5).max(0.0);
    for (i, t) in snap.talent_tabs.iter().enumerate() {
        let hid = HitId(id::TALENT_TAB_BASE.0 + i as u32);
        let tr = Rect::new(tabs_x + i as f32 * (tab_w + tab_gap), tabs_y, tab_w, TAB_H);
        let border = if i == tab || state.hover == Some(hid) {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(tr, state.panel_paint_z + 4, tokens::SLOT, border);
        let icon_r = Rect::new(
            tr.x + TAB_ICON_PAD,
            tr.y + (tr.h - TAB_ICON) * 0.5,
            TAB_ICON,
            TAB_ICON,
        );
        if let Some(icon) = &t.icon {
            frame.quads.push(crate::quad::Quad {
                rect: icon_r,
                z: state.panel_paint_z + 5,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                uv: Some(tokens::ICON_CROP),
                text: None,
                corners: None,
            });
        }
        let text_x = icon_r.right() + TAB_TEXT_GAP;
        frame.label(
            Rect::new(text_x, tr.y, (tr.right() - text_x - 4.0).max(24.0), tr.h),
            state.panel_paint_z + 5,
            format!("{} ({})", t.name, t.spent),
            11.0,
            tokens::TEXT,
            Align::Left,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: tr,
            z: state.panel_paint_z + 6,
        });
    }

    let canvas_y = tabs_y + TAB_H + crate::chrome::PAD;
    let canvas = Rect::new(
        cx,
        canvas_y,
        cw,
        (r.bottom() - crate::chrome::PAD - canvas_y).max(40.0),
    );
    frame.border_box(
        canvas,
        state.panel_paint_z + 6,
        tokens::SLOT,
        tokens::BORDER,
    );
    // Own the wheel even over empty canvas / dim nodes.
    frame.hits.push(crate::quad::Hit {
        id: id::TALENT_CANVAS,
        rect: canvas,
        z: state.panel_paint_z + 7,
    });

    let max_col = snap
        .talent_nodes
        .iter()
        .map(|n| n.column)
        .max()
        .unwrap_or(COLS)
        .max(1);
    let used_w = max_col as f32 * CELL + (max_col.saturating_sub(1) as f32) * GAP;
    let grid_x = canvas.x + ((canvas.w - used_w) * 0.5).max(10.0);
    let grid_top = canvas.y + 12.0;

    let content_h = CANVAS_PAD + max_tier as f32 * pitch;
    let max_scroll = (content_h - canvas.h).max(0.0);
    let scroll = state.talent_scroll.clamp(0.0, max_scroll);
    state.talent_scroll = scroll;

    let overlaps = |nr: Rect| -> bool {
        nr.right() > canvas.x
            && nr.x < canvas.right()
            && nr.bottom() > canvas.y
            && nr.y < canvas.bottom()
    };

    let node_xy = |tier: u32, column: u32| -> (f32, f32) {
        let x = grid_x + (column.saturating_sub(1) as f32) * pitch;
        let y = grid_top + (tier.saturating_sub(1) as f32) * pitch - scroll;
        (x, y)
    };

    for n in &snap.talent_nodes {
        let (x, y) = node_xy(n.tier, n.column);
        let nr = Rect::new(x, y, CELL, CELL);
        if !overlaps(nr) {
            continue;
        }
        for &(pt, pc) in &n.prereqs {
            let (px, py) = node_xy(pt, pc);
            let pr = Rect::new(px, py, CELL, CELL);
            if !overlaps(nr) && !overlaps(pr) {
                continue;
            }
            let x0 = px + CELL * 0.5;
            let y0 = py + CELL;
            let x1 = x + CELL * 0.5;
            let y1 = y;
            let branch = if n.rank > 0 || n.learnable {
                [0.85, 0.75, 0.2, 0.85]
            } else {
                [0.4, 0.4, 0.4, 0.45]
            };
            // L-bend: down from prereq, then horizontal, then into node.
            let mid_y = (y0 + y1) * 0.5;
            frame.fill(
                Rect::new(x0 - 1.0, y0, 2.0, (mid_y - y0).max(0.0)),
                state.panel_paint_z + 8,
                branch,
            );
            let left = x0.min(x1);
            let right = x0.max(x1);
            frame.fill(
                Rect::new(left, mid_y - 1.0, (right - left).max(2.0), 2.0),
                state.panel_paint_z + 8,
                branch,
            );
            frame.fill(
                Rect::new(x1 - 1.0, mid_y, 2.0, (y1 - mid_y).max(0.0)),
                state.panel_paint_z + 8,
                branch,
            );
            frame.fill(
                Rect::new(x1 - 4.0, y1 - 2.0, 8.0, 3.0),
                state.panel_paint_z + 8,
                branch,
            );
        }
    }

    for (i, n) in snap.talent_nodes.iter().enumerate() {
        let (x, y) = node_xy(n.tier, n.column);
        let nr = Rect::new(x, y, CELL, CELL);
        if !overlaps(nr) {
            continue;
        }
        let hid = HitId(id::TALENT_NODE_BASE.0 + i as u32);
        let border = if n.learnable || state.hover == Some(hid) {
            tokens::HOVER
        } else if n.rank > 0 {
            [0.3, 0.7, 0.3, 1.0]
        } else {
            tokens::BORDER
        };
        frame.border_box_w(nr, state.panel_paint_z + 9, tokens::SLOT, border, 2.0);
        if let Some(icon) = &n.icon {
            let dim = if n.rank > 0 || n.learnable { 1.0 } else { 0.45 };
            frame.quads.push(crate::quad::Quad {
                rect: nr.inset(2.0),
                z: state.panel_paint_z + 10,
                color: [1.0, 1.0, 1.0, dim],
                texture: Some(tokens::icon(icon)),
                uv: Some(tokens::ICON_CROP),
                text: None,
                corners: None,
            });
        }
        frame.label(
            Rect::new(nr.x, nr.bottom() - 12.0, nr.w - 2.0, 11.0),
            state.panel_paint_z + 11,
            format!("{}/{}", n.rank, n.max_rank),
            10.0,
            tokens::TEXT,
            Align::Right,
        );
        // Every node is hoverable (locked ones still show the tip); learn is gated in the host.
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: nr,
            z: state.panel_paint_z + 12,
        });
    }

    let hovering = matches!(
        state.hover,
        Some(id::TALENT_CANVAS) | Some(id::TALENT_SCROLL_UP) | Some(id::TALENT_SCROLL_DOWN)
    ) || state
        .hover
        .is_some_and(|h| (id::TALENT_NODE_BASE.0..id::TALENT_NODE_BASE.0 + 64).contains(&h.0));
    if hovering && max_scroll > 0.5 {
        let aw = 14.0;
        let ah = 14.0;
        let ax = canvas.right() - aw - 2.0;
        let up = Rect::new(ax, canvas.y + 2.0, aw, ah);
        let down = Rect::new(ax, canvas.bottom() - ah - 2.0, aw, ah);
        frame.button_enabled(
            id::TALENT_SCROLL_UP,
            up,
            state.panel_paint_z + 14,
            "▲",
            state.hover == Some(id::TALENT_SCROLL_UP),
            scroll > 0.5,
        );
        frame.button_enabled(
            id::TALENT_SCROLL_DOWN,
            down,
            state.panel_paint_z + 14,
            "▼",
            state.hover == Some(id::TALENT_SCROLL_DOWN),
            scroll < max_scroll - 0.5,
        );
    }
}

/// Stock `WorldMapDetailFrame`: 4×3 of 256² tiles (1024×768) cropped to 1002×668.
const MAP_DETAIL_W: f32 = 1002.0;
const MAP_DETAIL_H: f32 = 668.0;
const MAP_TILE: f32 = 256.0;
const MAP_DETAIL_ASPECT: f32 = MAP_DETAIL_W / MAP_DETAIL_H;

fn paint_map(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // No tab row / footer: the 1002:668 canvas sits below the title strip with the SAME PAD on
    // all four sides (left/right = PAD; top gap under the title and bottom gap below the canvas
    // are also PAD). Height follows the detail aspect so the letterbox never has to grow.
    const P: f32 = crate::chrome::PAD;
    let content_w = crate::chrome::width::MAP - P * 2.0;
    let body_h = content_w * MAP_DETAIL_H / MAP_DETAIL_W;
    let h = crate::chrome::TITLE_H + P + body_h + P;
    let r = panel_shell_size(
        frame,
        state,
        snap,
        "map",
        "地图",
        crate::chrome::width::MAP,
        h,
    );

    // Body band: PAD gap under the title, PAD gap to the bottom edge.
    let top = r.y + crate::chrome::TITLE_H + P;
    let avail = crate::chrome::content_band(r, top, (r.bottom() - P - top).max(0.0));
    let canvas = map_fit_detail(avail);
    state.map_canvas_rect = Some(canvas);

    frame.border_box(
        canvas,
        state.panel_paint_z + 3,
        tokens::SLOT,
        tokens::BORDER,
    );
    if state.map_world {
        paint_map_world_sheet(frame, state, snap, canvas);
    } else {
        let (file, _rect) = map_art(state, snap);
        if file.is_empty() {
            frame.label(
                canvas.inset(12.0),
                state.panel_paint_z + 4,
                "地图目录尚未就绪（进世界后加载）。",
                12.0,
                tokens::TEXT_DIM,
                Align::Left,
            );
        } else {
            paint_map_tiles(frame, canvas, &file, state.panel_paint_z);
            // Zone fog: dark base tiles + bright WorldMapOverlay pieces for explored bits.
            if let Some(i) = state.map_zone {
                if let Some(z) = snap.map_zones.get(i) {
                    paint_map_overlays(frame, z, &snap.map_explored, canvas, state.panel_paint_z);
                    paint_map_landmarks(frame, z, canvas, state.panel_paint_z);
                }
            }
            paint_map_hover_fusion(frame, state, snap, canvas);
            if let Some((u, v)) = poi_map_uv(state, snap) {
                paint_map_poi(frame, canvas, u, v, state.panel_paint_z);
            }
            if let Some((u, v)) = corpse_map_uv(state, snap) {
                paint_map_corpse(frame, canvas, u, v, state.panel_paint_z);
            }
            if let Some((u, v)) = player_map_uv(state, snap) {
                paint_map_pip(frame, canvas, u, v, state.panel_paint_z);
                paint_map_player_arrow(frame, canvas, u, v, snap.facing, state.panel_paint_z);
            }
        }
    }
    // Hit even without art so zoom / menu still respond.
    frame.hits.push(crate::quad::Hit {
        id: phit::MAP_CANVAS,
        rect: canvas,
        z: state.panel_paint_z + 9,
    });

    if let Some(menu) = state.map_menu.clone() {
        paint_map_menu(frame, state, &menu);
    }
}

/// Letterbox `avail` to stock WorldMapDetailFrame aspect (1002×668).
/// Prefer width-fill (vertical letterbox) so left/right stay on the content column;
/// when height-bound, left-align instead of centering so the canvas hugs the content edge.
fn map_fit_detail(avail: Rect) -> Rect {
    if avail.w <= 0.0 || avail.h <= 0.0 {
        return avail;
    }
    if avail.w / avail.h > MAP_DETAIL_ASPECT {
        let w = avail.h * MAP_DETAIL_ASPECT;
        Rect::new(avail.x, avail.y, w, avail.h)
    } else {
        let h = avail.w / MAP_DETAIL_ASPECT;
        Rect::new(avail.x, avail.y + (avail.h - h) * 0.5, avail.w, h)
    }
}

/// Stock tile law: 256² cells in a 1024×768 grid, cropped to the 1002×668 detail frame
/// (`WorldMapFrame.xml` DetailTile1..12). Edge tiles get UV trimmed to the crop.
fn paint_map_tiles(frame: &mut Frame, canvas: Rect, file: &str, z: u32) {
    for i in 0..12u32 {
        let col = (i % 4) as f32;
        let row = (i / 4) as f32;
        let x0 = col * MAP_TILE;
        let y0 = row * MAP_TILE;
        if x0 >= MAP_DETAIL_W || y0 >= MAP_DETAIL_H {
            continue;
        }
        let x1 = (x0 + MAP_TILE).min(MAP_DETAIL_W);
        let y1 = (y0 + MAP_TILE).min(MAP_DETAIL_H);
        let vw = x1 - x0;
        let vh = y1 - y0;
        let tr = Rect::new(
            canvas.x + x0 / MAP_DETAIL_W * canvas.w,
            canvas.y + y0 / MAP_DETAIL_H * canvas.h,
            vw / MAP_DETAIL_W * canvas.w,
            vh / MAP_DETAIL_H * canvas.h,
        );
        let u1 = vw / MAP_TILE;
        let v1 = vh / MAP_TILE;
        let uv = if (u1 - 1.0).abs() < 1e-4 && (v1 - 1.0).abs() < 1e-4 {
            None
        } else {
            // [left, right, top, bottom] — stock SetTexCoord(0, u1, 0, v1).
            Some([0.0, u1, 0.0, v1])
        };
        let path = format!("Interface\\WorldMap\\{file}\\{file}{}", i + 1);
        frame.quads.push(crate::quad::Quad {
            rect: tr,
            z: z + 4,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(path),
            uv,
            text: None,
            corners: None,
        });
    }
}

fn map_explored_bit(explored: &[u32], bit: u32) -> bool {
    explored
        .get((bit / 32) as usize)
        .is_some_and(|w| w & (1 << (bit % 32)) != 0)
}

/// Stock `WorldMapFrame.lua` overlay walk: 256² pieces over the detail frame for each revealed
/// `WorldMapOverlay` (fog of war — base tiles stay the dark parchment).
fn paint_map_overlays(
    frame: &mut Frame,
    zone: &crate::snapshot::MapZoneSnap,
    explored: &[u32],
    canvas: Rect,
    z: u32,
) {
    for o in &zone.overlays {
        if o.explore_bits.is_empty()
            || !o
                .explore_bits
                .iter()
                .any(|&b| map_explored_bit(explored, b))
        {
            continue;
        }
        let num_wide = o.width.div_ceil(256).max(1);
        let num_tall = o.height.div_ceil(256).max(1);
        for j in 0..num_tall {
            let (pixel_h, file_h) = if j + 1 < num_tall {
                (256u32, 256u32)
            } else {
                let mut pixel_h = o.height % 256;
                if pixel_h == 0 {
                    pixel_h = 256;
                }
                let mut file_h = 16u32;
                while file_h < pixel_h {
                    file_h *= 2;
                }
                (pixel_h, file_h)
            };
            for k in 0..num_wide {
                let (pixel_w, file_w) = if k + 1 < num_wide {
                    (256u32, 256u32)
                } else {
                    let mut pixel_w = o.width % 256;
                    if pixel_w == 0 {
                        pixel_w = 256;
                    }
                    let mut file_w = 16u32;
                    while file_w < pixel_w {
                        file_w *= 2;
                    }
                    (pixel_w, file_w)
                };
                let ox = o.offset_x + 256 * k;
                let oy = o.offset_y + 256 * j;
                let tr = Rect::new(
                    canvas.x + ox as f32 / MAP_DETAIL_W * canvas.w,
                    canvas.y + oy as f32 / MAP_DETAIL_H * canvas.h,
                    pixel_w as f32 / MAP_DETAIL_W * canvas.w,
                    pixel_h as f32 / MAP_DETAIL_H * canvas.h,
                );
                if tr.w < 0.5 || tr.h < 0.5 {
                    continue;
                }
                let piece = j * num_wide + k + 1;
                let path = format!("{}{piece}", o.texture);
                let u1 = pixel_w as f32 / file_w as f32;
                let v1 = pixel_h as f32 / file_h as f32;
                let uv = if (u1 - 1.0).abs() < 1e-4 && (v1 - 1.0).abs() < 1e-4 {
                    None
                } else {
                    Some([0.0, u1, 0.0, v1])
                };
                frame.quads.push(crate::quad::Quad {
                    rect: tr,
                    z: z + 5,
                    color: [1.0, 1.0, 1.0, 1.0],
                    texture: Some(path),
                    uv,
                    text: None,
                    corners: None,
                });
            }
        }
    }
}

/// World level: stock uses `Interface\WorldMap\World\World1..12` (GetMapInfo nil → "World").
fn paint_map_world_sheet(frame: &mut Frame, state: &UiState, snap: &Snapshot, canvas: Rect) {
    if snap.map_world_sheets.is_empty() {
        frame.label(
            canvas.inset(12.0),
            state.panel_paint_z + 4,
            "地图目录尚未就绪（进世界后加载）。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }
    paint_map_tiles(frame, canvas, "World", state.panel_paint_z);
    paint_map_hover_fusion(frame, state, snap, canvas);
    if let Some((u, v)) = poi_world_sheet_uv(snap) {
        paint_map_poi(frame, canvas, u, v, state.panel_paint_z);
    }
    if let Some((u, v)) = corpse_world_sheet_uv(snap) {
        paint_map_corpse(frame, canvas, u, v, state.panel_paint_z);
    }
    if let Some((u, v)) = player_world_sheet_uv(snap) {
        paint_map_pip(frame, canvas, u, v, state.panel_paint_z);
        paint_map_player_arrow(frame, canvas, u, v, snap.facing, state.panel_paint_z);
    }
}

/// Zone-level AreaPOI: stock `POIIcons` cell only; name is the top AreaLabel on hover.
fn paint_map_landmarks(
    frame: &mut Frame,
    zone: &crate::snapshot::MapZoneSnap,
    canvas: Rect,
    z: u32,
) {
    const POI: &str = "Interface\\Minimap\\POIIcons";
    let icon_s = (canvas.w.min(canvas.h) * 0.028).clamp(12.0, 18.0);
    for lm in &zone.landmarks {
        if !(0.0..=1.0).contains(&lm.u) || !(0.0..=1.0).contains(&lm.v) {
            continue;
        }
        let cx = canvas.x + lm.u * canvas.w;
        let cy = canvas.y + lm.v * canvas.h;
        let cell = lm.icon.min(63);
        let col = (cell % 8) as f32;
        let row = (cell / 8) as f32;
        let uv = [col / 8.0, (col + 1.0) / 8.0, row / 8.0, (row + 1.0) / 8.0];
        frame.quads.push(crate::quad::Quad {
            rect: Rect::new(cx - icon_s * 0.5, cy - icon_s * 0.5, icon_s, icon_s),
            z: z + 7,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(POI.into()),
            uv: Some(uv),
            text: None,
            corners: None,
        });
    }
}

/// Stock `WorldMapCorpse`: POIIcons cell 7 (same as the minimap corpse landmark).
fn paint_map_corpse(frame: &mut Frame, canvas: Rect, u: f32, v: f32, z: u32) {
    const POI: &str = "Interface\\Minimap\\POIIcons";
    // Cell 7 = col 7, row 0 of the 8×8 atlas (`corpse_landmark` icon).
    const UV: [f32; 4] = [7.0 / 8.0, 1.0, 0.0, 1.0 / 8.0];
    let icon_s = (canvas.w.min(canvas.h) * 0.032).clamp(14.0, 20.0);
    let cx = canvas.x + u * canvas.w;
    let cy = canvas.y + v * canvas.h;
    frame.quads.push(crate::quad::Quad {
        rect: Rect::new(cx - icon_s * 0.5, cy - icon_s * 0.5, icon_s, icon_s),
        z: z + 8,
        color: [1.0, 1.0, 1.0, 1.0],
        texture: Some(POI.into()),
        uv: Some(UV),
        text: None,
        corners: None,
    });
}

/// Guard-directions flag (`SMSG_GOSSIP_POI`): POIIcons red-flag cell (6 in 5875-era rows).
/// Drawn one z above the DBC landmarks (z+7) so the freshly-dropped flag reads over an inn.
fn paint_map_poi(frame: &mut Frame, canvas: Rect, u: f32, v: f32, z: u32) {
    const POI: &str = "Interface\\Minimap\\POIIcons";
    // Cell 6 = col 6, row 0 of the 8×8 atlas (`GossipDef.h:113` ICON_POI_REDFLAG).
    const UV: [f32; 4] = [6.0 / 8.0, 7.0 / 8.0, 0.0, 1.0 / 8.0];
    let icon_s = (canvas.w.min(canvas.h) * 0.032).clamp(14.0, 20.0);
    let cx = canvas.x + u * canvas.w;
    let cy = canvas.y + v * canvas.h;
    frame.quads.push(crate::quad::Quad {
        rect: Rect::new(cx - icon_s * 0.5, cy - icon_s * 0.5, icon_s, icon_s),
        z: z + 8,
        color: [1.0, 1.0, 1.0, 1.0],
        texture: Some(POI.into()),
        uv: Some(UV),
        text: None,
        corners: None,
    });
}

/// Zone/continent UV of the live guard-directions flag, only when its map matches the viewed
/// continent. Mirrors [`corpse_map_uv`]: the flag is world XY on its own `map_id`.
fn poi_map_uv(state: &UiState, snap: &Snapshot) -> Option<(f32, f32)> {
    let poi = snap.map_poi.as_ref()?;
    if state.map_world {
        return poi_world_sheet_uv(snap);
    }
    let viewed = viewed_continent_map_id(state, snap)?;
    if poi.map_id != viewed {
        return None;
    }
    let (_file, (l, r, t, b)) = map_art(state, snap);
    wow_xy_to_map_uv(l, r, t, b, poi.x, poi.y)
}

/// Flag on the Azeroth world sheet, same projection law as the player pip.
fn poi_world_sheet_uv(snap: &Snapshot) -> Option<(f32, f32)> {
    let poi = snap.map_poi.as_ref()?;
    world_sheet_uv(snap, poi.map_id, poi.x, poi.y)
}

fn paint_map_pip(frame: &mut Frame, canvas: Rect, u: f32, v: f32, z: u32) {
    let cx = canvas.x + u * canvas.w;
    let cy = canvas.y + v * canvas.h;
    let s = 5.0;
    frame.fill(
        Rect::new(cx - s * 0.5, cy - s, s, s * 2.0),
        z + 8,
        [0.15, 0.9, 0.25, 1.0],
    );
    frame.fill(
        Rect::new(cx - s, cy - s * 0.5, s * 2.0, s),
        z + 8,
        [0.15, 0.9, 0.25, 1.0],
    );
    frame.border_box(
        Rect::new(cx - 2.0, cy - 2.0, 4.0, 4.0),
        z + 9,
        [1.0, 1.0, 1.0, 1.0],
        tokens::BORDER,
    );
}

/// Player marker on the world map: the stock `Interface\Minimap\MinimapArrow.blp` teardrop
/// (silver cone + navy bullseye) rotated to face `facing`. We ship the BLP itself rather than
/// code-painting a chevron, because the reference client renders this exact art. `facing` is WoW
/// radians — 0 = north, +π/2 = west — so north points up on screen (−Y) and west left (−X).
fn paint_map_player_arrow(frame: &mut Frame, canvas: Rect, u: f32, v: f32, facing: f32, z: u32) {
    let cx = canvas.x + u * canvas.w;
    let cy = canvas.y + v * canvas.h;
    // BLP art: 32×32-ish pointer, tip pointing up (north) by default.
    let size = 24.0;
    // Rotation: facing 0 (north) → tip up; +π/2 (west) → tip left.
    // Screen-space: up = −Y, left = −X.
    let tip_dir = (-(facing.sin()), -(facing.cos()));
    let perp = (-tip_dir.1, tip_dir.0);
    // Map the BLP's 4 corners (top-left, top-right, bottom-right, bottom-left) into screen space.
    // The art's tip edge is its top row (sy = -0.5); `tip_dir` is the screen-space unit vector
    // toward facing, so the art's top edge must land at `center + tip_dir * 0.5`. Negating `sy`
    // here is what does that — forgetting it flips the arrow to face backward.
    let local = |sx: f32, sy: f32| -> (f32, f32) {
        (
            cx + perp.0 * sx - tip_dir.0 * sy,
            cy + perp.1 * sx - tip_dir.1 * sy,
        )
    };
    // Art corners in TL, TR, BR, BL order; `sy = -0.5` is the tip edge.
    let corners = [
        local(-size * 0.5, -size * 0.5),
        local(size * 0.5, -size * 0.5),
        local(size * 0.5, size * 0.5),
        local(-size * 0.5, size * 0.5),
    ];
    let bounds = Rect::new(cx - size * 0.7, cy - size * 0.7, size * 1.4, size * 1.4);
    frame.quads.push(crate::quad::Quad {
        rect: bounds,
        z: z + 10,
        color: [1.0, 1.0, 1.0, 1.0],
        texture: Some("Interface\\Minimap\\MinimapArrow".into()),
        uv: None,
        text: None,
        corners: Some(corners),
    });
}

/// Stock place UX: ADD `*Highlight` over the hovered region + cream AreaLabel (no stamped names).
fn paint_map_hover_fusion(frame: &mut Frame, state: &UiState, snap: &Snapshot, canvas: Rect) {
    let Some(hov) = map_hover_fusion(state, snap) else {
        return;
    };
    if let Some(hl) = &hov.highlight {
        let tr = Rect::new(
            canvas.x + hl.scroll.0 * canvas.w,
            canvas.y + hl.scroll.1 * canvas.h,
            hl.size.0 * canvas.w,
            hl.size.1 * canvas.h,
        );
        if tr.w > 1.0 && tr.h > 1.0 {
            let path = format!("Interface\\WorldMap\\{}\\{}Highlight", hl.file, hl.file);
            frame.quads.push(crate::quad::Quad {
                rect: tr,
                z: state.panel_paint_z + 6,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(path),
                // Stock SetTexCoord(0, texPctX, 0, texPctY).
                uv: Some([0.0, hl.tex_pct.0, 0.0, hl.tex_pct.1]),
                text: None,
                corners: None,
            });
        }
    }
    // WorldMapTextFont: cream + thick outline, seated near the top of the detail frame.
    const AREA_LABEL: [f32; 4] = [1.0, 0.9294, 0.7607, 1.0];
    frame.label_outlined(
        Rect::new(canvas.x + 8.0, canvas.y + 10.0, canvas.w - 16.0, 28.0),
        state.panel_paint_z + 11,
        hov.name,
        22.0,
        AREA_LABEL,
        Align::Center,
    );
}

struct MapHoverFusion {
    name: String,
    highlight: Option<MapHighlightSeat>,
}

struct MapHighlightSeat {
    file: String,
    /// Fractions of the detail frame (scroll = TOPLEFT, size = width/height).
    scroll: (f32, f32),
    size: (f32, f32),
    tex_pct: (f32, f32),
}

fn map_hover_fusion(state: &UiState, snap: &Snapshot) -> Option<MapHoverFusion> {
    let (u, v) = state.map_hover_uv?;
    if state.map_world {
        let i = continent_index_at_world_uv(snap, u, v)?;
        let sheet = snap.map_world_sheets.get(i)?;
        let (u0, v0, u1, v1) = sheet.world_rect;
        return Some(MapHoverFusion {
            name: sheet.name.clone(),
            highlight: Some(MapHighlightSeat {
                file: sheet.map_file.clone(),
                scroll: (u0.min(u1), v0.min(v1)),
                size: ((u1 - u0).abs(), (v1 - v0).abs()),
                tex_pct: sheet.highlight_tex_pct,
            }),
        });
    }
    if let Some(zi) = state.map_zone {
        let z = snap.map_zones.get(zi)?;
        // Prefer AreaPOI (Brill…) then overlay sub-area under the cursor.
        let mut best: Option<(f32, String)> = None;
        let consider = |best: &mut Option<(f32, String)>, name: &str, pu: f32, pv: f32| {
            let du = pu - u;
            let dv = pv - v;
            let d2 = du * du + dv * dv;
            if d2 > 0.022 * 0.022 {
                return;
            }
            if best.as_ref().map_or(true, |(bd, _)| d2 < *bd) {
                *best = Some((d2, name.to_string()));
            }
        };
        for lm in &z.landmarks {
            consider(&mut best, &lm.name, lm.u, lm.v);
        }
        for p in &z.places {
            consider(&mut best, &p.name, p.u, p.v);
        }
        // Guard-directions flag: stock `GetMapLandmarkInfo` also answers its name on hover.
        if let Some((pu, pv)) = poi_map_uv(state, snap) {
            if let Some(poi) = snap.map_poi.as_ref() {
                consider(&mut best, &poi.name, pu, pv);
            }
        }
        if let Some((cu, cv)) = corpse_map_uv(state, snap) {
            if let Some(c) = snap.map_corpse.as_ref() {
                consider(&mut best, &c.name, cu, cv);
            }
        }
        let name = best.map(|(_, n)| n).unwrap_or_else(|| z.name.clone());
        return Some(MapHoverFusion {
            name,
            highlight: None,
        });
    }
    // Continent level: zone under cursor → `\<zone>\*Highlight` seated on its loc rect.
    let i = zone_index_at_uv(snap, u, v)?;
    let z = snap.map_zones.get(i)?;
    let seat = continent_zone_highlight(snap.map_continent_rect, z.loc_rect, &z.map_file)?;
    Some(MapHoverFusion {
        name: z.name.clone(),
        highlight: Some(seat),
    })
}

/// Stock continent-level highlight seat (`0x4a822a` / WorldMapFrame.lua UpdateMapHighlight).
fn continent_zone_highlight(
    cont: (f32, f32, f32, f32),
    zone: (f32, f32, f32, f32),
    map_file: &str,
) -> Option<MapHighlightSeat> {
    let (cl, cr, ct, cb) = cont;
    let (zl, zr, zt, zb) = zone;
    let (w, h) = (zl - zr, zt - zb);
    let (cont_w, cont_h) = (cl - cr, ct - cb);
    if w == 0.0 || h == 0.0 || cont_w == 0.0 || cont_h == 0.0 {
        return None;
    }
    let recip_x = 1.0 / cont_w;
    let texture_x = recip_x * w;
    let texture_y = (1.0 / cont_h) * h;
    let scroll_x = recip_x * (cl - zl);
    let scroll_y = (1.0 / cont_h) * (ct - zt);
    // texPctY = dim / potdim, dim = ftol(h·128 / w); texPctX = 1.
    let dim = ((h * 128.0) / w) as i64;
    let potdim = next_pow2_i64(dim);
    let tex_pct_y = if potdim > 0 {
        dim as f32 / potdim as f32
    } else {
        0.0
    };
    Some(MapHighlightSeat {
        file: map_file.to_string(),
        scroll: (scroll_x, scroll_y),
        size: (texture_x, texture_y),
        tex_pct: (1.0, tex_pct_y),
    })
}

fn next_pow2_i64(n: i64) -> i64 {
    let mut p = 1i64;
    while p < n {
        p <<= 1;
    }
    p
}

fn paint_map_menu(frame: &mut Frame, state: &UiState, menu: &crate::state::MapMenu) {
    if menu.uv.is_none() {
        return;
    }
    let rows: Vec<(HitId, &str)> = vec![(phit::MAP_MENU_TELE, "传送")];
    // Symmetric 4px pad on all four sides: box border → 4px → button → label.
    const PAD: f32 = 4.0;
    const ROW_H: f32 = 24.0;
    // Two 12px CJK glyphs ≈ 24px wide; give it a square-ish 56px box so hover reads even.
    const W: f32 = 56.0;
    let h = PAD * 2.0 + rows.len() as f32 * ROW_H;
    let x = menu.anchor.x;
    let mut y = menu.anchor.bottom() + PAD;
    // Anchor is the click point; flip above if it would hang far below.
    if y + h > menu.anchor.y + 120.0 {
        y = menu.anchor.y - h - PAD;
    }
    let box_r = Rect::new(x, y, W, h);
    let z = crate::state::Z_POPUP;
    frame.backdrop(box_r.inset(1.0), z, tokens::PANEL, tokens::BORDER, 1.0);
    for (i, (hid, label)) in rows.iter().enumerate() {
        let rr = Rect::new(x + PAD, y + PAD + i as f32 * ROW_H, W - PAD * 2.0, ROW_H);
        let hov = state.hover == Some(*hid);
        frame.border_box(
            rr,
            z + 1,
            if hov {
                [0.2, 0.25, 0.2, 1.0]
            } else {
                tokens::SLOT
            },
            if hov { tokens::HOVER } else { tokens::BORDER },
        );
        frame.label(
            rr,
            z + 2,
            (*label).to_string(),
            12.0,
            tokens::TEXT,
            Align::Center,
        );
        frame.hits.push(crate::quad::Hit {
            id: *hid,
            rect: rr,
            z: z + 3,
        });
    }
}

fn map_art(state: &UiState, snap: &Snapshot) -> (String, (f32, f32, f32, f32)) {
    if state.map_world {
        return (String::new(), (0.0, 0.0, 0.0, 0.0));
    }
    if let Some(i) = state.map_zone {
        if let Some(z) = snap.map_zones.get(i) {
            return (z.map_file.clone(), z.loc_rect);
        }
    }
    (snap.map_continent_file.clone(), snap.map_continent_rect)
}

fn player_map_uv(state: &UiState, snap: &Snapshot) -> Option<(f32, f32)> {
    if state.map_world {
        return player_world_sheet_uv(snap);
    }
    // Stock `project_on_displayed` requires the position's own map to match the displayed map
    // (`0x4a73e0` / `0x4a7437`): a player on another continent/zone must not project onto this
    // view. Without this guard, a player in Tanaris (map 1) shows a pip on the Burning Steppes
    // sheet (map 0) whenever the rect happens to straddle their raw world coords.
    if snap.map_id != viewed_continent_map_id(state, snap)? {
        return None;
    }
    let (_file, (l, r, t, b)) = map_art(state, snap);
    wow_xy_to_map_uv(l, r, t, b, snap.pos_x, snap.pos_y)
}

/// Corpse pip when its display map matches the viewed continent / world sheet.
fn corpse_map_uv(state: &UiState, snap: &Snapshot) -> Option<(f32, f32)> {
    let corpse = snap.map_corpse.as_ref()?;
    if state.map_world {
        return corpse_world_sheet_uv(snap);
    }
    let viewed = viewed_continent_map_id(state, snap)?;
    if corpse.map_id != viewed {
        return None;
    }
    let (_file, (l, r, t, b)) = map_art(state, snap);
    wow_xy_to_map_uv(l, r, t, b, corpse.x, corpse.y)
}

fn wow_xy_to_map_uv(l: f32, r: f32, t: f32, b: f32, wx: f32, wy: f32) -> Option<(f32, f32)> {
    if (l - r).abs() < 1.0 || (t - b).abs() < 1.0 {
        return None;
    }
    // Same axis law as benilla_world::map_proj::zone_uv (wy→u, wx→v).
    let u = 1.0 - (wy - r) / (l - r);
    let v = 1.0 - (wx - b) / (t - b);
    if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
        Some((u, v))
    } else {
        None
    }
}

/// Continent map id for the current map panel view (zones share it).
fn viewed_continent_map_id(state: &UiState, snap: &Snapshot) -> Option<u32> {
    if let Some(i) = state.map_zone {
        return snap.map_zones.get(i).map(|z| z.map_id);
    }
    snap.map_zones.first().map(|z| z.map_id).or_else(|| {
        snap.map_world_sheets
            .get(state.map_continent)
            .map(|s| s.map_id)
    })
}

/// Player pip on the Azeroth sheet: stock `world_uv` (`0x4a7360` world mode).
fn player_world_sheet_uv(snap: &Snapshot) -> Option<(f32, f32)> {
    world_sheet_uv(snap, snap.map_id, snap.pos_x, snap.pos_y)
}

fn corpse_world_sheet_uv(snap: &Snapshot) -> Option<(f32, f32)> {
    let corpse = snap.map_corpse.as_ref()?;
    world_sheet_uv(snap, corpse.map_id, corpse.x, corpse.y)
}

fn world_sheet_uv(snap: &Snapshot, map_id: u32, wx: f32, wy: f32) -> Option<(f32, f32)> {
    let sheet = snap.map_world_sheets.iter().find(|s| s.map_id == map_id)?;
    if sheet.scale <= 0.0 {
        return None;
    }
    // Same constants as benilla_world::map_proj (62.625×41.75 tile sheet, 533.3333 yd/tile).
    const SPAN_U: f32 = 62.625;
    const SPAN_V: f32 = 41.75;
    const TILE_YARDS: f32 = 533.333_3;
    let k_u = 1.0 / (SPAN_U * TILE_YARDS);
    let k_v = 1.0 / (SPAN_V * TILE_YARDS);
    let u = (sheet.offset_u * (1.0 / SPAN_U) + 0.5) - wy * k_u * sheet.scale;
    let v = (sheet.offset_v * (1.0 / SPAN_V) + 0.5) - wx * k_v * sheet.scale;
    if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
        Some((u, v))
    } else {
        None
    }
}

pub(crate) fn continent_index_at_world_uv(snap: &Snapshot, u: f32, v: f32) -> Option<usize> {
    snap.map_world_sheets.iter().position(|s| {
        let (u0, v0, u1, v1) = s.world_rect;
        u >= u0.min(u1) && u <= u0.max(u1) && v >= v0.min(v1) && v <= v0.max(v1)
    })
}

/// Smallest continent zone whose WorldMapArea rect contains the canvas UV.
///
/// Prefers the continent's zone bitmap (`<Continent>.zmp` via `snap.map_zone_grid`), the same
/// law the reference's `UpdateMapHighlight` / `ProcessMapClick` share (`0x4a6ec0`): its cells
/// are the real coastlines, so hovering a coast strip (e.g. 贫瘠之地 beside 莫高雷 / 无尽之海)
/// names the right zone. The loc-rect boxes are only a fallback when no bitmap ships; their
/// overlaps at coasts are exactly what made the hover name the neighbor a cell away.
pub(crate) fn zone_index_at_uv(snap: &Snapshot, u: f32, v: f32) -> Option<usize> {
    let (cl, cr, ct, cb) = snap.map_continent_rect;
    if (cl - cr).abs() < 1.0 || (ct - cb).abs() < 1.0 {
        return None;
    }
    if !snap.map_zone_grid.is_empty() {
        let cell = area_grid_cell((cl, cr, ct, cb), u, v)?;
        let zi = snap.map_zone_grid.get(cell).copied().unwrap_or(0);
        if zi == 0 {
            return None;
        }
        let i = zi as usize - 1;
        return (i < snap.map_zones.len()).then_some(i);
    }
    let wy = cl - (cl - cr) * u;
    let wx = ct - (ct - cb) * v;
    let mut best: Option<(usize, f32)> = None;
    for (i, z) in snap.map_zones.iter().enumerate() {
        let (l, r, t, b) = z.loc_rect;
        let in_y = (wy - r) * (l - wy) >= 0.0;
        let in_x = (wx - b) * (t - wx) >= 0.0;
        if !(in_y && in_x) {
            continue;
        }
        let area = (l - r).abs() * (t - b).abs();
        if area <= 0.0 {
            continue;
        }
        if best.map_or(true, |(_, a)| area < a) {
            best = Some((i, area));
        }
    }
    best.map(|(i, _)| i)
}

/// The reference's `0x4a6ec0` cell law, copied from the script side (`area_grid_cell`): clamp
/// the UV, un-lerp through the continent's loc rect to world coordinates, scale by
/// `1/(64·533.33)` (K below), range-check, and index `col - row·128`. The grid the hover or
/// click then reads is the continent's own (`snap.map_zone_grid`).
fn area_grid_cell(loc: (f32, f32, f32, f32), u: f32, v: f32) -> Option<usize> {
    const K: f32 = 2.929_687_6e-5;
    let (left, right, top, bottom) = loc;
    let clamp01 = |p: f32| {
        if p >= 1.0 {
            1.0
        } else if p >= 0.0 {
            p
        } else {
            0.0
        }
    };
    let (u, v) = (clamp01(u), clamp01(v));
    let span_u = left - right;
    let span_v = top - bottom;
    if span_u == 0.0 || span_v == 0.0 {
        return None;
    }
    let f1 = 0.5 - ((1.0 - u) * span_u + right) * K;
    let f2 = 0.5 - ((1.0 - v) * span_v + bottom) * K;
    if !(0.0..=1.0).contains(&f1) || !(0.0..=1.0).contains(&f2) {
        return None;
    }
    let col = (f1 * 128.0) as i32; // __ftol: truncate toward zero
    let row = (f2 * -128.0) as i32;
    usize::try_from(col - row * 128)
        .ok()
        .filter(|&i| i < 128 * 128)
}

fn paint_options(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // Row rhythm: [label | detail/value | control]; sections share one column.
    const ROW_H: f32 = 36.0;
    const ROW_GAP: f32 = 6.0;
    const SEC_GAP: f32 = 14.0;
    const SEC_H: f32 = 18.0;
    let body_h =
        SEC_H + 3.0 * ROW_H + 2.0 * ROW_GAP + SEC_GAP + SEC_H + 3.0 * ROW_H + 2.0 * ROW_GAP + 16.0;
    let r = panel_shell_size(
        frame,
        state,
        snap,
        "options",
        "选项",
        crate::chrome::width::M,
        crate::chrome::TITLE_H + crate::chrome::BAND_GAP + body_h,
    );
    let o = &snap.options;
    let cx = crate::chrome::content_x(r);
    let cw = crate::chrome::content_w(r);
    let mut y = r.y + crate::chrome::TITLE_H + crate::chrome::BAND_GAP;

    options_section(frame, state, cx, y, cw, "玩法");
    y += SEC_H + crate::chrome::GAP_TIGHT;
    toggle_row(
        frame,
        state,
        Rect::new(cx, y, cw, ROW_H),
        id::OPT_SPELL_TIPS,
        "技能说明",
        "悬停动作条与增益/减益时显示说明",
        o.spell_tips,
    );
    y += ROW_H + ROW_GAP;
    toggle_row(
        frame,
        state,
        Rect::new(cx, y, cw, ROW_H),
        id::OPT_TARGET_OVERHEAD,
        "目标头顶血量",
        "敌对目标在附近时在其头顶显示生命值",
        o.target_overhead_hp,
    );
    y += ROW_H + ROW_GAP;
    toggle_row(
        frame,
        state,
        Rect::new(cx, y, cw, ROW_H),
        id::OPT_LOOT_FX,
        "拾取特效",
        "获得物品时图标飞入右下角背包",
        o.loot_fx,
    );

    y += ROW_H + SEC_GAP;
    options_section(frame, state, cx, y, cw, "音量");
    y += SEC_H + 4.0;
    volume_row(
        frame,
        state,
        Rect::new(cx, y, cw, ROW_H),
        "主音量",
        o.master_volume,
        id::OPT_VOL_DOWN,
        id::OPT_VOL_UP,
    );
    y += ROW_H + ROW_GAP;
    volume_row(
        frame,
        state,
        Rect::new(cx, y, cw, ROW_H),
        "音乐",
        o.music_volume,
        id::OPT_MUSIC_DOWN,
        id::OPT_MUSIC_UP,
    );
    y += ROW_H + ROW_GAP;
    volume_row(
        frame,
        state,
        Rect::new(cx, y, cw, ROW_H),
        "音效",
        o.sound_volume,
        id::OPT_SOUND_DOWN,
        id::OPT_SOUND_UP,
    );
}

/// Gold section title + hairline rule under the content column.
fn options_section(frame: &mut Frame, state: &UiState, x: f32, y: f32, w: f32, title: &str) {
    let z = state.panel_paint_z;
    frame.label_outlined(
        Rect::new(x, y, w, 16.0),
        z + 4,
        title,
        12.0,
        tokens::TITLE,
        Align::Left,
    );
    // Rule sits under the glyph baseline so the title reads as a band header.
    frame.fill(
        Rect::new(x, y + 16.0, w, 1.0),
        z + 4,
        [tokens::TITLE[0], tokens::TITLE[1], tokens::TITLE[2], 0.35],
    );
}

/// Shared label column width so toggle and volume rows share one vertical edge.
const OPT_LABEL_W: f32 = 108.0;
const OPT_CTRL_PAD: f32 = 10.0;

fn toggle_row(
    frame: &mut Frame,
    state: &UiState,
    rect: Rect,
    hid: HitId,
    title: &str,
    hint: &str,
    on: bool,
) {
    let z = state.panel_paint_z;
    let hover = state.hover == Some(hid);
    let border = if hover { tokens::HOVER } else { tokens::BORDER };
    frame.border_box(rect, z + 4, tokens::SLOT, border);

    // [label | hint | checkbox]
    frame.label(
        Rect::new(rect.x + 12.0, rect.y, OPT_LABEL_W, rect.h),
        z + 5,
        title,
        13.0,
        tokens::TEXT,
        Align::Left,
    );
    let box_sz = 18.0;
    let box_r = Rect::new(
        rect.right() - OPT_CTRL_PAD - box_sz,
        rect.y + ((rect.h - box_sz) * 0.5).floor(),
        box_sz,
        box_sz,
    );
    let mid_x = rect.x + 12.0 + OPT_LABEL_W + 8.0;
    let mid_w = (box_r.x - 10.0 - mid_x).max(0.0);
    frame.label(
        Rect::new(mid_x, rect.y, mid_w, rect.h),
        z + 5,
        hint,
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );

    let rim = if on {
        tokens::STAT_BUFF
    } else if hover {
        tokens::HOVER
    } else {
        tokens::BORDER
    };
    frame.border_box(box_r, z + 5, tokens::BAR_WELL, rim);
    if on {
        paint_checkmark(frame, box_r, z + 7, tokens::STAT_BUFF);
    }
    frame.hits.push(crate::quad::Hit {
        id: hid,
        rect,
        z: z + 8,
    });
}

/// Stepped ✓ inside `box_r` so the mark doesn't depend on glyph coverage.
fn paint_checkmark(frame: &mut Frame, box_r: Rect, z: u32, color: [f32; 4]) {
    let x0 = box_r.x + 3.5;
    let y0 = box_r.y + box_r.h * 0.52;
    for i in 0..3 {
        let t = i as f32;
        frame.fill(Rect::new(x0 + t * 1.8, y0 + t * 1.4, 2.6, 2.2), z, color);
    }
    let x1 = x0 + 5.0;
    let y1 = y0 + 4.0;
    for i in 0..5 {
        let t = i as f32;
        frame.fill(Rect::new(x1 + t * 1.7, y1 - t * 1.9, 2.6, 2.2), z, color);
    }
}

fn volume_row(
    frame: &mut Frame,
    state: &UiState,
    rect: Rect,
    title: &str,
    value: f32,
    down: HitId,
    up: HitId,
) {
    // [label | bar + % | − +]
    const BTN: f32 = 26.0;
    const GAP: f32 = 4.0;
    const PCT_W: f32 = 40.0;
    let z = state.panel_paint_z;
    let hover_row = state.hover == Some(down) || state.hover == Some(up);
    frame.border_box(
        rect,
        z + 4,
        tokens::SLOT,
        if hover_row {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
    );

    frame.label(
        Rect::new(rect.x + 12.0, rect.y, OPT_LABEL_W, rect.h),
        z + 5,
        title,
        13.0,
        tokens::TEXT,
        Align::Left,
    );

    let up_r = Rect::new(
        rect.right() - OPT_CTRL_PAD - BTN,
        rect.y + ((rect.h - BTN) * 0.5).floor(),
        BTN,
        BTN,
    );
    let down_r = Rect::new(up_r.x - GAP - BTN, up_r.y, BTN, BTN);

    let mid_x = rect.x + 12.0 + OPT_LABEL_W + 8.0;
    let mid_right = down_r.x - 10.0;
    let mid_w = (mid_right - mid_x).max(48.0);
    let pct = Rect::new(mid_x + mid_w - PCT_W, rect.y, PCT_W, rect.h);
    let bar_h = 10.0;
    let bar = Rect::new(
        mid_x,
        rect.y + ((rect.h - bar_h) * 0.5).floor(),
        (pct.x - 8.0 - mid_x).max(36.0),
        bar_h,
    );
    let v = value.clamp(0.0, 1.0);
    frame.bar(bar, z + 5, v, tokens::HOVER);
    frame.label(
        pct,
        z + 6,
        format!("{:.0}%", v * 100.0),
        12.0,
        tokens::TITLE,
        Align::Right,
    );
    frame.button(down, down_r, z + 5, "−", state.hover == Some(down));
    frame.button(up, up_r, z + 5, "+", state.hover == Some(up));
}

fn paint_spellbook(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    use crate::input::{spellbook_list_offset, SPELLBOOK_VISIBLE};
    const VIS: usize = SPELLBOOK_VISIBLE;
    const COLS: usize = 2;
    const ROW_H: f32 = crate::chrome::list_row::H;
    const ICON: f32 = crate::chrome::list_row::ICON;
    const ICON_PAD: f32 = crate::chrome::list_row::ICON_PAD;
    const TEXT_GAP: f32 = crate::chrome::list_row::TEXT_GAP;
    const NAME_SIZE: f32 = 12.0;
    let rows_n = VIS.div_ceil(COLS);
    let tab_h = crate::chrome::TOOL_H;
    // Header→tabs / tabs→body / body→bottom all use PAD. List height is face
    // stack (no trailing ROW_GAP) so the bottom inset equals PAD exactly.
    let list_h = crate::chrome::list_row::stack_h(rows_n);
    let h = crate::chrome::TITLE_H
        + crate::chrome::PAD
        + tab_h
        + crate::chrome::PAD
        + list_h
        + crate::chrome::PAD;
    let r = panel_shell_size(
        frame,
        state,
        snap,
        "spellbook",
        "法术书",
        crate::chrome::width::L,
        h.max(280.0),
    );

    let tab = state.spell_tab.min(snap.spell_tabs.len().saturating_sub(1));
    let (slice_off, slice_len) = if let Some(t) = snap.spell_tabs.get(tab) {
        (t.offset, t.count)
    } else {
        (0, snap.spells.len())
    };
    // Heal overshot pager state so hover/cast stay aligned with the painted cells.
    let off = spellbook_list_offset(state, snap);
    if state.list_offset != off {
        state.list_offset = off;
    }

    // Tabs + pager share one tool row; pager is content-right-aligned.
    let tab_y = crate::chrome::after_title(r);
    let pager_x = crate::chrome::pager_left(r);
    let mut x = crate::chrome::content_x(r);
    for (i, t) in snap.spell_tabs.iter().enumerate().take(8) {
        let hid = HitId(id::SPELL_TAB_BASE.0 + i as u32);
        let tw = (t.name.chars().count() as f32 * 12.0 + 16.0).clamp(56.0, 100.0);
        if x + tw > pager_x - 4.0 {
            break;
        }
        frame.button(
            hid,
            Rect::new(x, tab_y, tw, tab_h),
            state.panel_paint_z + 4,
            &t.name,
            i == tab || state.hover == Some(hid),
        );
        x += tw + 4.0;
    }
    crate::chrome::paint_content_pager(frame, state, r, tab_y, tab_h, state.panel_paint_z + 4);

    let list_y0 = tab_y + tab_h + crate::chrome::PAD;
    if snap.spells.is_empty() {
        frame.label(
            Rect::new(
                crate::chrome::content_x(r),
                list_y0,
                crate::chrome::content_w(r),
                24.0,
            ),
            state.panel_paint_z + 4,
            "（空）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }

    let col_gap = 4.0;
    let col_w = ((crate::chrome::content_w(r) - col_gap) / COLS as f32).max(40.0);
    let cx0 = crate::chrome::content_x(r);
    for (j, row) in snap
        .spells
        .iter()
        .skip(slice_off + off)
        .take(VIS.min(slice_len.saturating_sub(off)))
        .enumerate()
    {
        let c = j % COLS;
        let row_i = j / COLS;
        let hr = Rect::new(
            cx0 + c as f32 * (col_w + col_gap),
            list_y0 + row_i as f32 * ROW_H,
            col_w,
            crate::chrome::list_row::FACE,
        );
        let hid = HitId(phit::SPELL_CAST.0 + j as u32);
        let border = if state.hover == Some(hid) {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(hr, state.panel_paint_z + 4, tokens::SLOT, border);
        let icon_r = Rect::new(hr.x + ICON_PAD, hr.y + (hr.h - ICON) * 0.5, ICON, ICON);
        if let Some(icon) = &row.icon {
            frame.quads.push(crate::quad::Quad {
                rect: icon_r,
                z: state.panel_paint_z + 5,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                uv: Some(tokens::ICON_CROP),
                text: None,
                corners: None,
            });
        }
        // Name only — detail lives in the hover tip.
        let text_x = icon_r.right() + TEXT_GAP;
        let text_w = (hr.right() - text_x - 2.0).max(24.0);
        frame.label(
            Rect::new(text_x, hr.y, text_w, hr.h),
            state.panel_paint_z + 5,
            clip_line(&row.name, text_w, NAME_SIZE),
            NAME_SIZE,
            tokens::TEXT,
            Align::Left,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: hr,
            z: state.panel_paint_z + 6,
        });
    }
}

fn paint_keybinds(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    const ROW_H: f32 = 24.0;
    let vis = crate::input::KEYBIND_VISIBLE;
    let rows = &snap.keybinds;
    let off = crate::input::keybind_list_offset(state, snap);
    if state.list_offset != off {
        state.list_offset = off;
    }
    let h = 48.0 + vis as f32 * ROW_H + 12.0;
    let r = panel_shell_size(
        frame,
        state,
        snap,
        "keybind",
        "按键绑定",
        crate::chrome::width::L,
        h.max(300.0),
    );
    list_pager(frame, state, r);
    if rows.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 24.0),
            state.panel_paint_z + 4,
            "（主机尚未填充绑定表）".to_string(),
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    } else {
        for (j, kb) in rows.iter().skip(off).take(vis).enumerate() {
            let yr = r.y + 40.0 + j as f32 * ROW_H;
            let hr = Rect::new(r.x + 12.0, yr, r.w - 24.0, ROW_H - 2.0);
            let hid = HitId(id::KEYBIND_ROW_BASE.0 + j as u32);
            let abs = off + j;
            let listening = state.keybind_listen == Some(abs);
            frame.border_box(
                hr,
                state.panel_paint_z + 4,
                tokens::SLOT,
                if listening || state.hover == Some(hid) {
                    tokens::HOVER
                } else {
                    tokens::BORDER
                },
            );
            frame.label(
                Rect::new(hr.x + 8.0, hr.y, hr.w * 0.55, hr.h),
                state.panel_paint_z + 5,
                keybind_command_zh(&kb.command),
                12.0,
                tokens::TEXT,
                Align::Left,
            );
            let keys = if listening {
                "请按键…".to_string()
            } else if kb.keys.is_empty() {
                "（未绑定）".to_string()
            } else {
                kb.keys.clone()
            };
            frame.label(
                Rect::new(hr.x + hr.w * 0.55, hr.y, hr.w * 0.45 - 8.0, hr.h),
                state.panel_paint_z + 5,
                keys,
                12.0,
                if listening {
                    [1.0, 0.84, 0.0, 1.0]
                } else {
                    tokens::TEXT_DIM
                },
                Align::Right,
            );
            frame.hits.push(crate::quad::Hit {
                id: hid,
                rect: hr,
                z: state.panel_paint_z + 6,
            });
        }
    }
}

fn list_pager(frame: &mut Frame, state: &UiState, r: Rect) {
    crate::chrome::paint_title_pager(frame, state, r, state.panel_paint_z + 3);
}

fn item_list(
    frame: &mut Frame,
    state: &mut UiState,
    snap: &Snapshot,
    key: &str,
    title: &str,
    rows: &[ItemRow],
    base: HitId,
    // Optional filtered view into `rows` (trainer「只显示可学」). `None` = show all rows.
    view: Option<&[usize]>,
) -> Rect {
    const VIS: usize = crate::input::NPC_ITEM_LIST_VISIBLE;
    const COLS: usize = 2;
    // Same pitch / icon as craft + achievements (`chrome::list_row`).
    const ROW_H: f32 = crate::chrome::list_row::H;
    const ICON: f32 = crate::chrome::list_row::ICON;
    const ICON_PAD: f32 = crate::chrome::list_row::ICON_PAD;
    const TEXT_GAP: f32 = crate::chrome::list_row::TEXT_GAP;
    const NAME_SIZE: f32 = 12.0;
    let total = view.map(|v| v.len()).unwrap_or(rows.len());
    // Same clamp as hover tip / click — shared list_offset can overshoot from another window.
    let off = crate::input::npc_item_list_offset(state, total);
    if state.list_offset != off {
        state.list_offset = off;
    }
    let rows_n = VIS.div_ceil(COLS);
    // Title + body faces + bottom. Header→body and body→bottom both use PAD.
    let list_h = crate::chrome::list_row::stack_h(rows_n);
    let h = crate::chrome::TITLE_H + crate::chrome::PAD + list_h + crate::chrome::PAD;
    let r = panel_shell_size(
        frame,
        state,
        snap,
        key,
        title,
        crate::chrome::width::L,
        h.max(200.0),
    );
    list_pager(frame, state, r);
    let list_y0 = r.y + crate::chrome::TITLE_H + crate::chrome::PAD;
    if total == 0 {
        let msg = if rows.is_empty() {
            "（空）".to_string()
        } else {
            "没有可学的技能。".to_string()
        };
        frame.label(
            Rect::new(
                crate::chrome::content_x(r),
                list_y0,
                crate::chrome::content_w(r),
                24.0,
            ),
            state.panel_paint_z + 4,
            msg,
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return r;
    }
    let col_gap = 4.0;
    let col_w = ((crate::chrome::content_w(r) - col_gap) / COLS as f32).max(40.0);
    let cx0 = crate::chrome::content_x(r);
    // Resolve a unified index list for the painted page: either the raw rows or the view.
    let indices: Vec<usize> = view
        .map(|v| v.to_vec())
        .unwrap_or_else(|| (0..rows.len()).collect());
    for (i, row) in indices
        .iter()
        .skip(off)
        .take(VIS)
        .map(|&idx| &rows[idx])
        .enumerate()
    {
        let c = i % COLS;
        let row_i = i / COLS;
        let hr = Rect::new(
            cx0 + c as f32 * (col_w + col_gap),
            list_y0 + row_i as f32 * ROW_H,
            col_w,
            crate::chrome::list_row::FACE,
        );
        let hid = HitId(base.0 + i as u32);
        let border = if state.hover == Some(hid) {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(hr, state.panel_paint_z + 4, tokens::SLOT, border);
        let icon_r = Rect::new(hr.x + ICON_PAD, hr.y + (hr.h - ICON) * 0.5, ICON, ICON);
        if let Some(icon) = &row.icon {
            frame.quads.push(crate::quad::Quad {
                rect: icon_r,
                z: state.panel_paint_z + 5,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                uv: Some(tokens::ICON_CROP),
                text: None,
                corners: None,
            });
        }
        // Digits + 13px coin icons (compact); room for ~4-digit gold.
        let price_w = if row.price > 0 { 88.0 } else { 0.0 };
        let text_x = icon_r.right() + TEXT_GAP;
        let name_w = (hr.right() - text_x - price_w - 2.0).max(24.0);
        // Trainer / merchant: stock green / red / grey by learnability (skill short → 红).
        let unavailable = row.detail.contains("不可") || row.detail.contains("不够");
        let known = row.detail.contains("已学");
        let name_color = if unavailable {
            tokens::STAT_DEBUFF
        } else if known {
            tokens::TEXT_DIM
        } else {
            tokens::TEXT
        };
        // Known recipes / trainer rows: show「已学会」in the list (tip still carries it too).
        let label = if known {
            format!("{}（已学会）", row.name)
        } else {
            row.name.clone()
        };
        frame.label(
            Rect::new(text_x, hr.y, name_w, hr.h),
            state.panel_paint_z + 5,
            clip_line(&label, name_w, NAME_SIZE),
            NAME_SIZE,
            name_color,
            Align::Left,
        );
        if unavailable {
            // Same red wash as craft rows when materials / skill gate fails.
            frame.fill(hr, state.panel_paint_z + 7, [0.85, 0.12, 0.1, 0.18]);
        }
        if row.price > 0 {
            crate::money::paint(
                frame,
                Rect::new(hr.right() - price_w - 2.0, hr.y, price_w, hr.h),
                state.panel_paint_z + 5,
                row.price,
                crate::money::MoneyStyle::Compact,
            );
        }
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: hr,
            z: state.panel_paint_z + 6,
        });
    }
    r
}

fn keybind_command_zh(command: &str) -> String {
    let upper = command.to_ascii_uppercase();
    if let Some(n) = upper.strip_prefix("ACTIONBUTTON") {
        if let Ok(i) = n.parse::<u32>() {
            return format!("动作条 {i}");
        }
    }
    if let Some(n) = upper.strip_prefix("SHAPESHIFTBUTTON") {
        if let Ok(i) = n.parse::<u32>() {
            return format!("姿态栏 {i}");
        }
    }
    let zh = match upper.as_str() {
        "MOVEFORWARD" => "前进",
        "MOVEBACKWARD" => "后退",
        "TURNLEFT" => "左转",
        "TURNRIGHT" => "右转",
        "STRAFELEFT" => "左平移",
        "STRAFERIGHT" => "右平移",
        "JUMP" => "跳跃",
        "SITORSTAND" => "坐下/站立",
        "TOGGLESHEATH" => "拔剑/收剑",
        "TOGGLEAUTORUN" => "自动奔跑",
        "TOGGLERUN" => "走跑切换",
        "TARGETNEARESTENEMY" => "选中最近敌人",
        "TARGETPREVIOUSENEMY" => "选中上一个敌人",
        "TARGETNEARESTFRIEND" => "选中最近友方",
        "ASSISTTARGET" => "协助目标",
        "INTERACTTARGET" => "与目标互动",
        "OPENALLBAGS" => "打开所有背包",
        "TOGGLECHARACTER0" => "角色界面",
        "TOGGLECHARACTER1" => "声望",
        "TOGGLECHARACTER2" => "技能",
        "TOGGLECHARACTER3" => "荣誉",
        "TOGGLECHARACTER4" => "宠物",
        "TOGGLESPELLBOOK" => "法术书",
        "TOGGLEBAG" => "背包",
        "TOGGLEBACKPACK" => "主背包",
        "TOGGLEWORLDMAP" => "世界地图",
        "TOGGLEMINIMAP" => "小地图",
        "TOGGLEQUESTLOG" => "任务日志",
        "TOGGLESOCIAL" => "社交",
        "TOGGLELFGPARENT" => "寻求组队",
        "TOGGLECHANNELTAB" => "频道",
        "TOGGLEKEYRING" => "钥匙链",
        _ => command,
    };
    zh.to_string()
}

fn gossip(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    const VIS: usize = 16;
    const GREET_FONT: f32 = 13.0;
    const GREET_LINE: f32 = 18.0;
    const ROW_H: f32 = 34.0;
    const ICON: f32 = 18.0;
    // Body sits a full PAD under the title strip (same as after_title / other panels).
    const GREET_TOP: f32 = crate::chrome::PAD;
    let total = snap.gossip.len();
    // Keep list_offset aligned with the painted page (leftover › from another panel
    // used to make every option click look up past the end and do nothing).
    let off = state
        .list_offset
        .min(crate::input::page_max_offset(total, VIS));
    if state.list_offset != off {
        state.list_offset = off;
    }
    let n = total.saturating_sub(off).min(VIS);

    let panel_w = crate::chrome::width::M;
    let text_w = panel_w - crate::chrome::PAD * 2.0;
    let greet_lines: Vec<String> = if snap.gossip_text.is_empty() {
        Vec::new()
    } else {
        snap.gossip_text
            .lines()
            .flat_map(|line| {
                if line.is_empty() {
                    vec![String::new()]
                } else {
                    wrap_greet_line(line, text_w, GREET_FONT)
                }
            })
            .collect()
    };
    let greet_h = if greet_lines.is_empty() {
        0.0
    } else {
        greet_lines.len() as f32 * GREET_LINE + 6.0
    };
    let options_h = if total == 0 { 0.0 } else { n as f32 * ROW_H };
    let gap = if greet_h > 0.0 && total > 0 {
        crate::chrome::BAND_GAP
    } else {
        0.0
    };
    // Height follows content — no forced empty plate (spirit healer is one short option).
    let h = crate::chrome::TITLE_H + GREET_TOP + greet_h + gap + options_h + crate::chrome::PAD;
    let r = panel_shell_size(frame, state, snap, "gossip", "对话", panel_w, h);
    // ‹ › only when options actually spill past one page.
    if total > VIS {
        list_pager(frame, state, r);
    }

    let cx = crate::chrome::content_x(r);
    let cw = crate::chrome::content_w(r);
    let mut y = r.y + crate::chrome::TITLE_H + GREET_TOP;
    for (i, line) in greet_lines.iter().enumerate() {
        frame.label(
            Rect::new(cx, y + i as f32 * GREET_LINE, cw, GREET_LINE - 1.0),
            state.panel_paint_z + 4,
            line.clone(),
            GREET_FONT,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }
    if snap.gossip.is_empty() {
        return;
    }
    if !greet_lines.is_empty() {
        y += greet_h + gap;
    }
    for (i, opt) in snap.gossip.iter().skip(off).take(n).enumerate() {
        let hr = Rect::new(cx, y + i as f32 * ROW_H, cw, ROW_H - 4.0);
        let hid = HitId(id::GOSSIP_BASE.0 + i as u32);
        let hover = state.hover == Some(hid);
        // Classic gossip: pip + text; highlight only on hover (no always-on thin bar).
        if hover {
            frame.border_box(hr, state.panel_paint_z + 4, tokens::SLOT, tokens::HOVER);
        }
        let pip = Rect::new(hr.x + 4.0, hr.y + (hr.h - ICON) * 0.5, ICON, ICON);
        frame.quads.push(crate::quad::Quad {
            rect: pip,
            z: state.panel_paint_z + 6,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(tokens::gossip_icon(&opt.icon_type)),
            // GossipFrame pips are full-bleed art (no item-icon border to crop).
            uv: Some([0.0, 1.0, 0.0, 1.0]),
            text: None,
            corners: None,
        });
        let label_r = Rect::new(
            pip.right() + 8.0,
            hr.y,
            hr.right() - pip.right() - 12.0,
            hr.h,
        );
        frame.label_outlined(
            label_r,
            state.panel_paint_z + 7,
            opt.label.clone(),
            13.0,
            tokens::TEXT,
            Align::Left,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: hr,
            z: state.panel_paint_z + 8,
        });
    }
}
