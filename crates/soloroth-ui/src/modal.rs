//! Exclusive confirm / death / invite dialogs (native stand-in for StaticPopup).

use crate::quad::{Align, Frame, Rect};
use crate::snapshot::{ConfirmDialogSnap, ConfirmKind, Snapshot};
use crate::state::{id, UiState, Z_MODAL};
use crate::tokens;

const Z: u32 = Z_MODAL;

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
    let body_lines = m.body.lines().count().max(1);
    const TITLE_ICON: f32 = crate::chrome::list_row::ICON;
    const TITLE_H: f32 = 36.0;
    // Same band rhythm as every panel: title strip → BAND_GAP → body → BAND_GAP → footer band.
    let h = TITLE_H
        + crate::chrome::BAND_GAP
        + body_lines as f32 * 18.0
        + crate::chrome::BAND_GAP
        + crate::chrome::FOOTER_H
        + crate::chrome::PAD;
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
    let title_rect = Rect::new(crate::chrome::content_x(r), r.y, crate::chrome::content_w(r), TITLE_H);
    let title_y = r.y + (TITLE_H - TITLE_ICON) * 0.5;
    if let Some(icon) = &m.icon {
        frame.quads.push(crate::quad::Quad {
            rect: Rect::new(title_rect.x, title_y, TITLE_ICON, TITLE_ICON),
            z: Z + 4,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(tokens::icon(icon)),
            uv: Some(tokens::ICON_CROP),
            text: None,
            corners: None,
            });
        frame.label_outlined(
            Rect::new(title_rect.x + TITLE_ICON + 8.0, r.y, title_rect.w - TITLE_ICON - 8.0, TITLE_H),
            Z + 4,
            m.title.clone(),
            14.0,
            tokens::TITLE,
            Align::Left,
        );
    } else {
        frame.label_outlined(
            title_rect,
            Z + 4,
            m.title.clone(),
            14.0,
            tokens::TITLE,
            Align::Left,
        );
    }
    // Align with the shared content column instead of the old 14/16 offsets.
    let body_y0 = r.y + TITLE_H + crate::chrome::BAND_GAP;
    for (i, line) in m.body.lines().enumerate() {
        frame.label(
            Rect::new(
                crate::chrome::content_x(r),
                body_y0 + i as f32 * 18.0,
                crate::chrome::content_w(r),
                17.0,
            ),
            Z + 4,
            line.to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }

    // Buttons ride the shared footer band ([`chrome::footer_band`]): BAND_GAP below the
    // body, FOOTER_H tall. The dialog's height budget keeps a bottom [`PAD`] margin,
    // but the shared band only leaves 4px — re-seat buttons so the bottom margin
    // matches the content column (12px) instead of crowding the dialog edge.
    let btn_h = crate::chrome::FOOTER_H;
    let btn_y = r.bottom() - crate::chrome::PAD - btn_h;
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
    let btn_w = ((crate::chrome::content_w(r) - gap * (n - 1.0)) / n).clamp(90.0, 160.0);
    let total_w = n * btn_w + (n - 1.0) * gap;
    let start_x = crate::chrome::content_x(r) + (crate::chrome::content_w(r) - total_w) * 0.5;
    for (i, (hid, label, enabled)) in buttons.into_iter().enumerate() {
        let br = Rect::new(start_x + i as f32 * (btn_w + gap), btn_y, btn_w, btn_h);
        frame.button_enabled(hid, br, Z + 5, label, state.hover == Some(hid), enabled);
    }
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
