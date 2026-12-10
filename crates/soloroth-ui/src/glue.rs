//! Character select / create (native; no GlueXML Lua skin).
//!
//! Layout leaves the center clear for the glue ModelFFX booth (3-D character preview).
//! Create uses stock CharacterCreate atlases (`UI-CharacterCreate-Races/Classes/Gender`)
//! and Glue arrow chrome for the appearance steppers.

use crate::quad::{Align, Frame, HitId, Rect};
use crate::snapshot::Snapshot;
use crate::state::{id, UiState};
use crate::tokens;

const Z: u32 = 50;

const RACES_ATLAS: &str = "Interface\\Glues\\CharacterCreate\\UI-CharacterCreate-Races";
const CLASSES_ATLAS: &str = "Interface\\Glues\\CharacterCreate\\UI-CharacterCreate-Classes";
const GENDER_ATLAS: &str = "Interface\\Glues\\CharacterCreate\\UI-CharacterCreate-Gender";
const FACTION_A: &str = "Interface\\TargetingFrame\\UI-PVP-Alliance";
const FACTION_H: &str = "Interface\\TargetingFrame\\UI-PVP-Horde";
// Stock faction crests are 64² PNGs with wide transparent margins; crop to the art (plus a
// pixel of glow) and keep the crest's aspect, so it reads as tall as a gender atlas glyph.
const FACTION_A_UV: [f32; 4] = [6.0 / 64.0, 34.0 / 64.0, 1.0 / 64.0, 42.0 / 64.0];
const FACTION_H_UV: [f32; 4] = [0.0, 40.0 / 64.0, 0.0, 40.0 / 64.0];
const FACTION_A_ASPECT: f32 = 28.0 / 41.0;
const FACTION_H_ASPECT: f32 = 1.0;
const ARROW_LEFT: &str = "Interface\\Glues\\Common\\Glue-LeftArrow-Button-Up";
const ARROW_RIGHT: &str = "Interface\\Glues\\Common\\Glue-RightArrow-Button-Up";

/// Create-rail faction filter: 0 Alliance, 1 Horde.
fn race_is_alliance(race: &crate::snapshot::CreateRaceSnap) -> bool {
    !race.faction.eq_ignore_ascii_case("Horde")
}

fn faction_label(alliance: bool) -> &'static str {
    if alliance {
        "联盟"
    } else {
        "部落"
    }
}

/// Stock `RACE_ICON_TCOORDS` from CharacterCreate.lua (fileString_SEX → TexCoords).
fn race_uv(file: &str, female: bool) -> [f32; 4] {
    let key = format!(
        "{}_{}",
        file.to_ascii_uppercase(),
        if female { "FEMALE" } else { "MALE" }
    );
    match key.as_str() {
        "HUMAN_MALE" => [0.0, 0.25, 0.0, 0.25],
        "DWARF_MALE" => [0.25, 0.5, 0.0, 0.25],
        "GNOME_MALE" => [0.5, 0.75, 0.0, 0.25],
        "NIGHTELF_MALE" => [0.75, 1.0, 0.0, 0.25],
        "TAUREN_MALE" => [0.0, 0.25, 0.25, 0.5],
        "SCOURGE_MALE" => [0.25, 0.5, 0.25, 0.5],
        "TROLL_MALE" => [0.5, 0.75, 0.25, 0.5],
        "ORC_MALE" => [0.75, 1.0, 0.25, 0.5],
        "HUMAN_FEMALE" => [0.0, 0.25, 0.5, 0.75],
        "DWARF_FEMALE" => [0.25, 0.5, 0.5, 0.75],
        "GNOME_FEMALE" => [0.5, 0.75, 0.5, 0.75],
        "NIGHTELF_FEMALE" => [0.75, 1.0, 0.5, 0.75],
        "TAUREN_FEMALE" => [0.0, 0.25, 0.75, 1.0],
        "SCOURGE_FEMALE" => [0.25, 0.5, 0.75, 1.0],
        "TROLL_FEMALE" => [0.5, 0.75, 0.75, 1.0],
        "ORC_FEMALE" => [0.75, 1.0, 0.75, 1.0],
        _ => [0.0, 0.25, 0.0, 0.25],
    }
}

/// Stock `CLASS_ICON_TCOORDS` from CharacterCreate.lua.
fn class_uv(file: &str) -> [f32; 4] {
    match file.to_ascii_uppercase().as_str() {
        "WARRIOR" => [0.0, 0.25, 0.0, 0.25],
        "MAGE" => [0.25, 0.49609375, 0.0, 0.25],
        "ROGUE" => [0.49609375, 0.7421875, 0.0, 0.25],
        "DRUID" => [0.7421875, 0.98828125, 0.0, 0.25],
        "HUNTER" => [0.0, 0.25, 0.25, 0.5],
        "SHAMAN" => [0.25, 0.49609375, 0.25, 0.5],
        "PRIEST" => [0.49609375, 0.7421875, 0.25, 0.5],
        "WARLOCK" => [0.7421875, 0.98828125, 0.25, 0.5],
        "PALADIN" => [0.0, 0.25, 0.5, 0.75],
        _ => [0.0, 0.25, 0.0, 0.25],
    }
}

pub fn paint(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // Soft left brand — keep most of the booth visible.
    frame.fill(
        Rect::new(0.0, 0.0, snap.screen_w * 0.22, snap.screen_h),
        Z,
        [0.0, 0.0, 0.0, 0.28],
    );
    frame.label_outlined(
        Rect::new(28.0, 36.0, 240.0, 36.0),
        Z + 2,
        "Soloroth",
        28.0,
        tokens::TITLE,
        Align::Left,
    );
    frame.label_outlined(
        Rect::new(28.0, 74.0, 260.0, 20.0),
        Z + 2,
        "单人经典",
        14.0,
        tokens::TEXT_DIM,
        Align::Left,
    );

    // Full-screen booth drag (low z so rails / footer win hits).
    frame.hits.push(crate::quad::Hit {
        id: id::GLUE_MODEL,
        rect: Rect::new(0.0, 0.0, snap.screen_w, snap.screen_h),
        z: Z,
    });

    if state.glue_create {
        paint_create(frame, state, snap);
    } else {
        paint_select(frame, state, snap);
    }
}

fn paint_select(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let rail_w = 280.0;
    let list_h = (snap.chars.len().max(1) as f32 * 52.0 + 90.0).min(snap.screen_h - 180.0);
    let rail = Rect::new(
        snap.screen_w - rail_w - 36.0,
        (snap.screen_h - list_h) * 0.5,
        rail_w,
        list_h,
    );
    let content = rail.inset(tokens::UF_BORDER);
    frame.backdrop_shadow(content, Z + 4, tokens::UF_BORDER);
    frame.backdrop(content, Z + 5, tokens::PANEL, tokens::BORDER, tokens::UF_BORDER);
    frame.fill(
        Rect::new(content.x, content.y, content.w, 30.0),
        Z + 6,
        [0.0, 0.0, 0.0, 0.45],
    );
    frame.label_outlined(
        Rect::new(rail.x + 12.0, rail.y + 8.0, rail.w - 24.0, 20.0),
        Z + 7,
        "角色",
        15.0,
        tokens::TITLE,
        Align::Left,
    );

    if snap.chars.is_empty() {
        frame.label(
            Rect::new(rail.x + 12.0, rail.y + 44.0, rail.w - 24.0, 40.0),
            Z + 8,
            "没有角色 — 点创建角色",
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }
    let selected = state.glue_selected.min(snap.chars.len().saturating_sub(1));
    for (i, c) in snap.chars.iter().enumerate() {
        let r = Rect::new(rail.x + 10.0, rail.y + 40.0 + i as f32 * 52.0, rail.w - 20.0, 48.0);
        let hid = HitId(id::GLUE_CHAR_BASE.0 + i as u32);
        let border = if i == selected || state.hover == Some(hid) {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        let row = r.inset(tokens::UF_BORDER);
        frame.backdrop(row, Z + 8, tokens::SLOT, border, tokens::UF_BORDER);
        frame.label_outlined(
            Rect::new(r.x + 8.0, r.y + 6.0, r.w - 16.0, 18.0),
            Z + 10,
            format!("{}  {}", c.name, c.level),
            14.0,
            tokens::TEXT,
            Align::Left,
        );
        frame.label(
            Rect::new(r.x + 8.0, r.y + 26.0, r.w - 16.0, 16.0),
            Z + 10,
            format!("{} · {}", c.class_name, c.zone),
            11.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: r,
            z: Z + 11,
        });
    }

    frame.button(
        id::GLUE_CREATE,
        Rect::new(rail.x + 10.0, rail.bottom() - 40.0, rail.w - 20.0, 30.0),
        Z + 20,
        "创建角色",
        state.hover == Some(id::GLUE_CREATE),
    );

    let by = snap.screen_h - 64.0;
    let bw = 110.0;
    frame.button(
        id::GLUE_BACK,
        Rect::new(40.0, by, bw, 36.0),
        Z + 20,
        "返回",
        state.hover == Some(id::GLUE_BACK),
    );
    frame.button(
        id::GLUE_ENTER,
        Rect::new(snap.screen_w * 0.5 - bw * 0.5, by, bw, 36.0),
        Z + 20,
        "进入",
        state.hover == Some(id::GLUE_ENTER),
    );
    frame.button(
        id::GLUE_DELETE,
        Rect::new(snap.screen_w - 40.0 - bw, by, bw, 36.0),
        Z + 20,
        "删除",
        state.hover == Some(id::GLUE_DELETE),
    );
}

/// Create controls on the right rail so the center booth stays visible.
fn paint_create(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    let rail_w = 320.0;
    let rail_h = (snap.screen_h - 100.0).min(680.0);
    let r = Rect::new(
        snap.screen_w - rail_w - 24.0,
        (snap.screen_h - rail_h) * 0.5,
        rail_w,
        rail_h,
    );
    let content = r.inset(tokens::UF_BORDER);
    frame.backdrop_shadow(content, Z + 4, tokens::UF_BORDER);
    frame.backdrop(content, Z + 5, tokens::PANEL, tokens::BORDER, tokens::UF_BORDER);
    frame.fill(
        Rect::new(content.x, content.y, content.w, 30.0),
        Z + 6,
        [0.0, 0.0, 0.0, 0.45],
    );
    frame.label_outlined(
        Rect::new(r.x + 12.0, r.y + 6.0, r.w - 24.0, 22.0),
        Z + 7,
        "创建角色",
        15.0,
        tokens::TITLE,
        Align::Left,
    );

    let pad = 12.0;
    let inner_w = r.w - pad * 2.0;
    let mut y = r.y + 38.0;

    // Name field.
    let name_r = Rect::new(r.x + pad, y, inner_w, 28.0);
    frame.backdrop(
        name_r.inset(tokens::UF_BORDER),
        Z + 8,
        tokens::SLOT,
        if state.glue_name_focus {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
        tokens::UF_BORDER,
    );
    let name_focus = state.glue_name_focus;
    let name_show = crate::input::field_display(
        &state.glue_name,
        &state.ime_preedit,
        name_focus,
        state.text_all_selected,
        "角色名",
    );
    if name_focus {
        crate::input::note_ime_anchor(state, name_r);
    }
    frame.label(
        Rect::new(name_r.x + 8.0, name_r.y, name_r.w - 12.0, name_r.h),
        Z + 9,
        name_show,
        14.0,
        if state.glue_name.is_empty() && state.ime_preedit.is_empty() && !name_focus {
            tokens::TEXT_DIM
        } else {
            tokens::TEXT
        },
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: id::GLUE_NAME,
        rect: name_r,
        z: Z + 10,
    });
    y += 36.0;

    // Gender + faction: two equal toggle rows. Gender atlas halves are square — draw them
    // as squares inside the cell so the Mars/Venus glyphs are not stretched wide.
    let pair_gap = 8.0;
    let pair_w = (inner_w - pair_gap) * 0.5;
    let pair_h = 36.0;
    for (i, (hid, uv, label)) in [
        (id::GLUE_SEX_M, [0.0_f32, 0.5, 0.0, 1.0], "男性"),
        (id::GLUE_SEX_F, [0.5, 1.0, 0.0, 1.0], "女性"),
    ]
    .into_iter()
    .enumerate()
    {
        let xr = r.x + pad + i as f32 * (pair_w + pair_gap);
        let on = state.glue_sex == i as u8 || state.hover == Some(hid);
        paint_square_atlas_toggle(
            frame,
            hid,
            Rect::new(xr, y, pair_w, pair_h),
            Z + 8,
            GENDER_ATLAS,
            Some(uv),
            1.0,
            on,
        );
        frame.label(
            Rect::new(xr, y + pair_h + 2.0, pair_w, 14.0),
            Z + 9,
            label,
            11.0,
            if state.glue_sex == i as u8 {
                tokens::TITLE
            } else {
                tokens::TEXT_DIM
            },
            Align::Center,
        );
    }
    y += pair_h + 18.0;

    // Faction — same cell as gender, glyph height-matched (PVP crest, cropped to its art).
    // Filters the race grid to a stable 4-slot row (Alliance / Horde each have 4).
    for (i, (hid, path, uv, aspect, alliance)) in [
        (id::GLUE_FACTION_A, FACTION_A, FACTION_A_UV, FACTION_A_ASPECT, true),
        (id::GLUE_FACTION_H, FACTION_H, FACTION_H_UV, FACTION_H_ASPECT, false),
    ]
    .into_iter()
    .enumerate()
    {
        let xr = r.x + pad + i as f32 * (pair_w + pair_gap);
        let selected = (state.glue_faction == 0) == alliance;
        let on = selected || state.hover == Some(hid);
        paint_square_atlas_toggle(
            frame,
            hid,
            Rect::new(xr, y, pair_w, pair_h),
            Z + 8,
            path,
            Some(uv),
            aspect,
            on,
        );
        frame.label(
            Rect::new(xr, y + pair_h + 2.0, pair_w, 14.0),
            Z + 9,
            faction_label(alliance),
            11.0,
            if selected {
                tokens::TITLE
            } else {
                tokens::TEXT_DIM
            },
            Align::Center,
        );
    }
    y += pair_h + 18.0;

    if snap.create_races.is_empty() {
        frame.label(
            Rect::new(r.x + pad, y, inner_w, 40.0),
            Z + 8,
            "创角目录尚未就绪（登录后加载）。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        paint_create_footer(frame, state, &r);
        return;
    }

    let want_alliance = state.glue_faction == 0;
    let faction_races: Vec<(usize, &crate::snapshot::CreateRaceSnap)> = snap
        .create_races
        .iter()
        .enumerate()
        .filter(|(_, race)| race_is_alliance(race) == want_alliance)
        .collect();
    // Keep selection inside the visible faction so the booth and class list stay coherent
    // (e.g. catalog just loaded, or faction flipped before the next input tick).
    if !faction_races.iter().any(|(i, _)| *i == state.glue_race_i) {
        if let Some(&(i, _)) = faction_races.first() {
            state.glue_race_i = i;
            state.glue_class_i = 0;
            state.glue_skin = 0;
            state.glue_face = 0;
            state.glue_hair = 0;
            state.glue_hair_color = 0;
            state.glue_facial = 0;
        }
    }

    let race_name = snap
        .create_races
        .get(state.glue_race_i)
        .map(|race| race.name.as_str())
        .unwrap_or("");
    let class_name = snap
        .create_classes
        .get(state.glue_class_i)
        .map(|c| c.name.as_str())
        .unwrap_or("");

    // Race icon grid — always one row of four for a stable rail height.
    frame.label(
        Rect::new(r.x + pad, y, inner_w * 0.55, 16.0),
        Z + 7,
        "种族",
        12.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    frame.label(
        Rect::new(r.x + pad + inner_w * 0.45, y, inner_w * 0.55, 16.0),
        Z + 7,
        race_name,
        12.0,
        tokens::TITLE,
        Align::Right,
    );
    y += 18.0;
    let cols = 4usize;
    let gap = 6.0;
    let cell = ((inner_w - gap * (cols as f32 - 1.0)) / cols as f32).min(48.0);
    let female = state.glue_sex == 1;
    for (slot, &(global_i, race)) in faction_races.iter().take(cols).enumerate() {
        let xr = r.x + pad + slot as f32 * (cell + gap);
        let hid = HitId(id::GLUE_RACE_BASE.0 + global_i as u32);
        let on = state.glue_race_i == global_i || state.hover == Some(hid);
        frame.atlas_button(
            hid,
            Rect::new(xr, y, cell, cell),
            Z + 8,
            RACES_ATLAS,
            race_uv(&race.file, female),
            on,
        );
    }
    // Reserve the full 4-slot row even if a side is short, so class/外观 do not jump.
    y += cell + gap + 6.0;

    // Class icon grid.
    frame.label(
        Rect::new(r.x + pad, y, inner_w * 0.55, 16.0),
        Z + 7,
        "职业",
        12.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    frame.label(
        Rect::new(r.x + pad + inner_w * 0.45, y, inner_w * 0.55, 16.0),
        Z + 7,
        class_name,
        12.0,
        tokens::TITLE,
        Align::Right,
    );
    y += 18.0;
    let class_n = snap.create_classes.len().min(10);
    for i in 0..class_n {
        let class = &snap.create_classes[i];
        let col = i % cols;
        let row = i / cols;
        let xr = r.x + pad + col as f32 * (cell + gap);
        let yr = y + row as f32 * (cell + gap);
        let hid = HitId(id::GLUE_CLASS_BASE.0 + i as u32);
        let on = state.glue_class_i == i || state.hover == Some(hid);
        frame.atlas_button(
            hid,
            Rect::new(xr, yr, cell, cell),
            Z + 8,
            CLASSES_ATLAS,
            class_uv(&class.file),
            on,
        );
    }
    let class_rows = class_n.div_ceil(cols).max(1);
    y += class_rows as f32 * (cell + gap) + 8.0;

    // Appearance steppers: label · ◀ · track · ▶ · index.
    frame.label(
        Rect::new(r.x + pad, y, inner_w, 16.0),
        Z + 7,
        "外观",
        12.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    y += 18.0;
    let look = &snap.create_look;
    let dials = [
        ("肤色", state.glue_skin, look.skin),
        ("脸型", state.glue_face, look.face),
        ("发型", state.glue_hair, look.hair_style),
        ("发色", state.glue_hair_color, look.hair_color),
        ("面部", state.glue_facial, look.facial_hair),
    ];
    let footer_top = r.bottom() - 48.0;
    let row_h = 28.0;
    let arrow = 22.0;
    for (i, (label, val, max)) in dials.iter().enumerate() {
        let yr = y + i as f32 * row_h;
        if yr + row_h > footer_top {
            break;
        }
        let max_i = max.saturating_sub(1);
        let frac = if max_i == 0 {
            1.0
        } else {
            (*val as f32 / max_i as f32).clamp(0.0, 1.0)
        };
        frame.label(
            Rect::new(r.x + pad, yr, 36.0, row_h),
            Z + 7,
            *label,
            11.0,
            tokens::TEXT,
            Align::Left,
        );
        let prev = HitId(id::GLUE_LOOK_BASE.0 + (i as u32) * 2);
        let next = HitId(id::GLUE_LOOK_BASE.0 + (i as u32) * 2 + 1);
        let ax = r.x + pad + 40.0;
        let ay = yr + (row_h - arrow) * 0.5;
        paint_arrow(frame, prev, Rect::new(ax, ay, arrow, arrow), Z + 8, true, state.hover == Some(prev));
        let track = Rect::new(
            ax + arrow + 4.0,
            yr + (row_h - 10.0) * 0.5,
            inner_w - 40.0 - arrow * 2.0 - 8.0 - 36.0,
            10.0,
        );
        frame.status_bar(track, Z + 8, frac, tokens::TITLE);
        paint_arrow(
            frame,
            next,
            Rect::new(track.right() + 4.0, ay, arrow, arrow),
            Z + 8,
            false,
            state.hover == Some(next),
        );
        frame.label(
            Rect::new(r.right() - pad - 34.0, yr, 34.0, row_h),
            Z + 9,
            format!("{val}/{max_i}"),
            11.0,
            tokens::TEXT_DIM,
            Align::Right,
        );
    }

    paint_create_footer(frame, state, &r);
}

/// Wide toggle cell with a centered glyph (gender atlas halves / faction crests). The glyph is
/// sized by cell height; `aspect` (width ÷ height) keeps non-square art from stretching.
fn paint_square_atlas_toggle(
    frame: &mut Frame,
    id: HitId,
    rect: Rect,
    z: u32,
    path: &str,
    uv: Option<[f32; 4]>,
    aspect: f32,
    hover: bool,
) {
    let border = if hover { tokens::HOVER } else { tokens::BORDER };
    let bw = (rect.h * 0.12).clamp(2.0, tokens::ACTION_BORDER);
    frame.border_box_w(rect, z, tokens::SLOT, border, bw);
    let icon_h = (rect.h - bw * 2.0 - 4.0).max(12.0);
    let icon_w = icon_h * aspect;
    let ix = rect.x + (rect.w - icon_w) * 0.5;
    let iy = rect.y + (rect.h - icon_h) * 0.5;
    frame.textured(
        Rect::new(ix, iy, icon_w, icon_h),
        z + 2,
        [1.0, 1.0, 1.0, 1.0],
        path,
        uv,
    );
    frame.hits.push(crate::quad::Hit {
        id,
        rect,
        z: z + 3,
    });
}

fn paint_arrow(frame: &mut Frame, id: HitId, rect: Rect, z: u32, left: bool, hover: bool) {
    let border = if hover { tokens::HOVER } else { tokens::BORDER };
    frame.border_box(rect, z, tokens::SLOT, border);
    let path = if left { ARROW_LEFT } else { ARROW_RIGHT };
    frame.textured(rect.inset(2.0), z + 2, [1.0, 1.0, 1.0, 1.0], path, None);
    frame.hits.push(crate::quad::Hit {
        id,
        rect,
        z: z + 3,
    });
}

fn paint_create_footer(frame: &mut Frame, state: &UiState, r: &Rect) {
    frame.button(
        id::GLUE_BACK,
        Rect::new(r.x + 12.0, r.bottom() - 44.0, (r.w - 32.0) * 0.5, 32.0),
        Z + 20,
        "返回",
        state.hover == Some(id::GLUE_BACK),
    );
    frame.button(
        id::GLUE_CREATE_OK,
        Rect::new(
            r.x + 20.0 + (r.w - 32.0) * 0.5,
            r.bottom() - 44.0,
            (r.w - 32.0) * 0.5,
            32.0,
        ),
        Z + 20,
        "创建",
        state.hover == Some(id::GLUE_CREATE_OK),
    );
}
