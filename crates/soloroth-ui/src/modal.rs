//! Exclusive confirm / death / invite dialogs (native stand-in for StaticPopup).

use crate::quad::{Align, Frame, Rect};
use crate::snapshot::{ConfirmDialogSnap, ConfirmKind, Snapshot};
use crate::state::{id, UiState};
use crate::tokens;

const Z: u32 = 450;

pub fn paint(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let Some(m) = snap.modal.as_ref() else {
        return;
    };
    // Dim the world so the dialog reads as modal.
    frame.fill(
        Rect::new(0.0, 0.0, snap.screen_w, snap.screen_h),
        Z,
        [0.0, 0.0, 0.0, 0.55],
    );
    // Swallow clicks outside the dialog.
    frame.hits.push(crate::quad::Hit {
        id: id::MODAL_SCRIM,
        rect: Rect::new(0.0, 0.0, snap.screen_w, snap.screen_h),
        z: Z + 1,
    });

    let w = crate::chrome::width::M;
    let has_alt = m.alt.is_some();
    let has_cancel = m.cancel.is_some();
    let body_lines = m.body.lines().count().max(1);
    const TITLE_ICON: f32 = crate::chrome::list_row::ICON;
    const TITLE_H: f32 = 36.0;
    let h = (TITLE_H + 10.0) + body_lines as f32 * 18.0 + if has_alt { 84.0 } else { 56.0 };
    let r = Rect::new(
        (snap.screen_w - w) * 0.5,
        (snap.screen_h - h) * 0.38,
        w,
        h,
    );
    let content = r.inset(tokens::UF_BORDER);
    frame.backdrop_shadow(content, Z + 1, tokens::UF_BORDER);
    frame.backdrop(content, Z + 2, tokens::PANEL, tokens::HOVER, tokens::UF_BORDER);
    frame.fill(
        Rect::new(content.x, content.y, content.w, TITLE_H),
        Z + 3,
        [0.0, 0.0, 0.0, 0.5],
    );
    let title_y = r.y + (TITLE_H - TITLE_ICON) * 0.5;
    if let Some(icon) = &m.icon {
        frame.quads.push(crate::quad::Quad {
            rect: Rect::new(r.x + 12.0, title_y, TITLE_ICON, TITLE_ICON),
            z: Z + 4,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(tokens::icon(icon)),
            uv: Some(tokens::ICON_CROP),
            text: None,
        });
        frame.label_outlined(
            Rect::new(r.x + 12.0 + TITLE_ICON + 8.0, r.y, r.w - 52.0, TITLE_H),
            Z + 4,
            m.title.clone(),
            14.0,
            tokens::TITLE,
            Align::Left,
        );
    } else {
        frame.label_outlined(
            Rect::new(r.x + 14.0, r.y, r.w - 28.0, TITLE_H),
            Z + 4,
            m.title.clone(),
            14.0,
            tokens::TITLE,
            Align::Left,
        );
    }
    let body_y0 = r.y + TITLE_H + 8.0;
    for (i, line) in m.body.lines().enumerate() {
        frame.label(
            Rect::new(r.x + 16.0, body_y0 + i as f32 * 18.0, r.w - 32.0, 17.0),
            Z + 4,
            line.to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }

    let btn_y = r.bottom() - 40.0;
    let btn_h = 28.0;
    let gap = 10.0;
    let buttons: Vec<(crate::quad::HitId, &str, bool)> = {
        let mut v = Vec::new();
        v.push((id::MODAL_ACCEPT, m.ok.as_str(), m.ok_enabled));
        if let Some(alt) = m.alt.as_deref() {
            v.push((id::MODAL_ALT, alt, true));
        }
        if let Some(cancel) = m.cancel.as_deref() {
            v.push((id::MODAL_DECLINE, cancel, true));
        }
        v
    };
    let n = buttons.len().max(1) as f32;
    let btn_w = ((r.w - 32.0 - gap * (n - 1.0)) / n).clamp(90.0, 160.0);
    let total_w = n * btn_w + (n - 1.0) * gap;
    let start_x = r.x + (r.w - total_w) * 0.5;
    for (i, (hid, label, enabled)) in buttons.into_iter().enumerate() {
        let br = Rect::new(start_x + i as f32 * (btn_w + gap), btn_y, btn_w, btn_h);
        frame.button_enabled(hid, br, Z + 5, label, state.hover == Some(hid), enabled);
    }

    let _ = (has_alt, has_cancel);
}

/// Whether ESC should decline the modal (death release cannot be dismissed).
pub fn esc_declines(snap: &Snapshot) -> bool {
    match snap.modal.as_ref().map(|m| &m.kind) {
        Some(ConfirmKind::DeathRelease) => false,
        Some(_) => true,
        None => false,
    }
}

/// True when a modal is up (clicks outside should not hit the world).
pub fn is_blocking(snap: &Snapshot) -> bool {
    snap.modal.is_some()
}

/// Build a default-shaped dialog (host fills strings).
pub fn sample_for_tests() -> ConfirmDialogSnap {
    ConfirmDialogSnap {
        kind: ConfirmKind::PartyInvite,
        title: "组队邀请".into(),
        body: "Alice 邀请你加入队伍。".into(),
        ok: "接受".into(),
        cancel: Some("拒绝".into()),
        alt: None,
        icon: None,
        ok_enabled: true,
    }
}
