//! Character select / create (native; no GlueXML Lua skin).

use crate::quad::{Align, Frame, HitId, Rect};
use crate::snapshot::Snapshot;
use crate::state::{id, UiState};
use crate::tokens;

const Z: u32 = 50;

pub fn paint(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    // Dim — world/booth shows through; keep a soft left brand plate.
    frame.fill(
        Rect::new(0.0, 0.0, snap.screen_w * 0.28, snap.screen_h),
        Z,
        [0.0, 0.0, 0.0, 0.35],
    );
    frame.label(
        Rect::new(36.0, 40.0, 280.0, 36.0),
        Z + 2,
        "Soloroth",
        28.0,
        tokens::HOVER,
        Align::Left,
    );
    frame.label(
        Rect::new(36.0, 78.0, 320.0, 20.0),
        Z + 2,
        "单人经典",
        14.0,
        tokens::TEXT_DIM,
        Align::Left,
    );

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
    frame.border_box(rail, Z + 5, tokens::PANEL, tokens::BORDER);
    frame.fill(
        Rect::new(rail.x + 1.0, rail.y + 1.0, rail.w - 2.0, 30.0),
        Z + 6,
        [0.0, 0.0, 0.0, 0.45],
    );
    frame.label(
        Rect::new(rail.x + 12.0, rail.y + 8.0, rail.w - 24.0, 20.0),
        Z + 7,
        "角色",
        15.0,
        tokens::TEXT,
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
        frame.border_box(r, Z + 8, tokens::SLOT, border);
        frame.label(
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

fn paint_create(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let r = Rect::new(snap.screen_w * 0.5 - 260.0, snap.screen_h * 0.06, 520.0, 620.0);
    frame.border_box(r, Z + 5, tokens::PANEL, tokens::BORDER);
    frame.label(
        Rect::new(r.x, r.y + 12.0, r.w, 24.0),
        Z + 7,
        "创建角色",
        18.0,
        tokens::TEXT,
        Align::Center,
    );

    // Name field.
    let name_r = Rect::new(r.x + 24.0, r.y + 48.0, r.w - 48.0, 28.0);
    frame.border_box(
        name_r,
        Z + 8,
        tokens::SLOT,
        if state.glue_name_focus {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
    );
    let name_show = if state.glue_name.is_empty() && !state.glue_name_focus {
        "角色名".to_string()
    } else if state.glue_name_focus {
        format!("{}|", state.glue_name)
    } else {
        state.glue_name.clone()
    };
    frame.label(
        Rect::new(name_r.x + 8.0, name_r.y, name_r.w - 12.0, name_r.h),
        Z + 9,
        name_show,
        14.0,
        if state.glue_name.is_empty() && !state.glue_name_focus {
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

    frame.button(
        id::GLUE_SEX_M,
        Rect::new(r.x + 24.0, r.y + 88.0, 80.0, 24.0),
        Z + 8,
        "男性",
        state.glue_sex == 0 || state.hover == Some(id::GLUE_SEX_M),
    );
    frame.button(
        id::GLUE_SEX_F,
        Rect::new(r.x + 112.0, r.y + 88.0, 80.0, 24.0),
        Z + 8,
        "女性",
        state.glue_sex == 1 || state.hover == Some(id::GLUE_SEX_F),
    );

    frame.label(
        Rect::new(r.x + 24.0, r.y + 124.0, 120.0, 18.0),
        Z + 7,
        "种族",
        13.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    if snap.create_races.is_empty() {
        frame.label(
            Rect::new(r.x + 24.0, r.y + 146.0, 150.0, 40.0),
            Z + 8,
            "创角目录尚未就绪",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }
    for (i, race) in snap.create_races.iter().enumerate().take(8) {
        let hid = HitId(id::GLUE_RACE_BASE.0 + i as u32);
        let yr = r.y + 146.0 + i as f32 * 22.0;
        let rr = Rect::new(r.x + 24.0, yr, 150.0, 20.0);
        frame.button(
            hid,
            rr,
            Z + 8,
            &race.name,
            state.glue_race_i == i || state.hover == Some(hid),
        );
    }

    frame.label(
        Rect::new(r.x + 190.0, r.y + 124.0, 120.0, 18.0),
        Z + 7,
        "职业",
        13.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    for (i, class) in snap.create_classes.iter().enumerate().take(10) {
        let hid = HitId(id::GLUE_CLASS_BASE.0 + i as u32);
        let yr = r.y + 146.0 + i as f32 * 22.0;
        let rr = Rect::new(r.x + 190.0, yr, 140.0, 20.0);
        frame.button(
            hid,
            rr,
            Z + 8,
            &class.name,
            state.glue_class_i == i || state.hover == Some(hid),
        );
    }

    // Appearance dials (right column).
    frame.label(
        Rect::new(r.x + 350.0, r.y + 124.0, 140.0, 18.0),
        Z + 7,
        "外观",
        13.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    let look = &snap.create_look;
    let dials = [
        ("肤色", state.glue_skin, look.skin),
        ("脸型", state.glue_face, look.face),
        ("发型", state.glue_hair, look.hair_style),
        ("发色", state.glue_hair_color, look.hair_color),
        ("面部", state.glue_facial, look.facial_hair),
    ];
    for (i, (label, val, max)) in dials.iter().enumerate() {
        let yr = r.y + 146.0 + i as f32 * 36.0;
        frame.label(
            Rect::new(r.x + 350.0, yr, 140.0, 14.0),
            Z + 7,
            format!("{label}  {val}/{}", max.saturating_sub(1)),
            11.0,
            tokens::TEXT,
            Align::Left,
        );
        let prev = HitId(id::GLUE_LOOK_BASE.0 + (i as u32) * 2);
        let next = HitId(id::GLUE_LOOK_BASE.0 + (i as u32) * 2 + 1);
        frame.button(
            prev,
            Rect::new(r.x + 350.0, yr + 14.0, 48.0, 18.0),
            Z + 8,
            "＜",
            state.hover == Some(prev),
        );
        frame.button(
            next,
            Rect::new(r.x + 404.0, yr + 14.0, 48.0, 18.0),
            Z + 8,
            "＞",
            state.hover == Some(next),
        );
    }

    if snap.create_races.is_empty() {
        frame.label(
            Rect::new(r.x + 24.0, r.y + 360.0, r.w - 48.0, 40.0),
            Z + 7,
            "创角目录尚未就绪（登录后加载）。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }

    frame.button(
        id::GLUE_BACK,
        Rect::new(r.x + 24.0, r.bottom() - 48.0, 120.0, 32.0),
        Z + 20,
        "返回",
        state.hover == Some(id::GLUE_BACK),
    );
    frame.button(
        id::GLUE_CREATE_OK,
        Rect::new(r.right() - 144.0, r.bottom() - 48.0, 120.0, 32.0),
        Z + 20,
        "创建",
        state.hover == Some(id::GLUE_CREATE_OK),
    );
}
