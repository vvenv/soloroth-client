//! Stable hit-map fingerprint for layout golden tests (no GPU).

use serde::{Deserialize, Serialize};

use crate::quad::{Frame, HitId};

/// One hit quantized to 0.1px so float layout noise does not flake goldens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HitRecord {
    pub id: u32,
    pub x10: i32,
    pub y10: i32,
    pub w10: i32,
    pub h10: i32,
    pub z: u32,
}

fn q10(v: f32) -> i32 {
    (v * 10.0).round() as i32
}

/// Sorted, quantized hit list — the layout contract for clickability.
pub fn hitmap(frame: &Frame) -> Vec<HitRecord> {
    let mut rows: Vec<HitRecord> = frame
        .hits
        .iter()
        .map(|h| HitRecord {
            id: h.id.0,
            x10: q10(h.rect.x),
            y10: q10(h.rect.y),
            w10: q10(h.rect.w),
            h10: q10(h.rect.h),
            z: h.z,
        })
        .collect();
    rows.sort_by(|a, b| {
        a.id.cmp(&b.id)
            .then(a.z.cmp(&b.z))
            .then(a.x10.cmp(&b.x10))
            .then(a.y10.cmp(&b.y10))
            .then(a.w10.cmp(&b.w10))
            .then(a.h10.cmp(&b.h10))
    });
    rows
}

/// First hit with this id (highest-z wins when several share an id).
pub fn first_hit<'a>(frame: &'a Frame, id: HitId) -> Option<&'a crate::quad::Hit> {
    frame
        .hits
        .iter()
        .filter(|h| h.id == id)
        .max_by_key(|h| h.z)
}

/// Short human summary of how two hitmaps diverge (for assert messages).
pub fn diff_summary(expected: &[HitRecord], got: &[HitRecord]) -> String {
    let mut lines = Vec::new();
    if expected.len() != got.len() {
        lines.push(format!(
            "len expected={} got={}",
            expected.len(),
            got.len()
        ));
    }
    let n = expected.len().min(got.len());
    let mut shown = 0;
    for i in 0..n {
        if expected[i] != got[i] {
            lines.push(format!("#{i}: expected={:?} got={:?}", expected[i], got[i]));
            shown += 1;
            if shown >= 12 {
                lines.push("…".into());
                break;
            }
        }
    }
    if expected.len() > got.len() {
        lines.push(format!(
            "missing after: {:?}",
            &expected[got.len()..expected.len().min(got.len() + 4)]
        ));
    } else if got.len() > expected.len() {
        lines.push(format!(
            "extra after: {:?}",
            &got[expected.len()..got.len().min(expected.len() + 4)]
        ));
    }
    if lines.is_empty() {
        "identical".into()
    } else {
        lines.join("\n")
    }
}
