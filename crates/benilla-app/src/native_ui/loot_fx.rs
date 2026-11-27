//! Fly-to-bag loot animation for the Soloroth native HUD.
//!
//! One [`LootFxEvent`] → one flying icon (a stack of N is still one icon with an optional
//! count badge). Concurrent icons fan out by lane so a burst does not look like several
//! copies of the same item piled on one arc.

use bevy::prelude::*;
use soloroth_ui::snapshot::LootFxSnap;

use crate::ui_loot::LootFxTee;

const DURATION_SECS: f32 = 1.0;
const STAGGER_SECS: f32 = 0.1;

/// Active fly icons + product toggle (default on).
#[derive(Resource)]
pub(crate) struct NativeLootFx {
    pub enabled: bool,
    active: Vec<Flying>,
    /// Next spawn delay so a burst fans out in time.
    next_delay: f32,
    /// Next lateral lane so a burst fans out in space.
    next_lane: i8,
}

impl Default for NativeLootFx {
    fn default() -> Self {
        Self {
            enabled: true,
            active: Vec::new(),
            next_delay: 0.0,
            next_lane: 0,
        }
    }
}

struct Flying {
    icon: String,
    quality: u8,
    count: u32,
    lane: i8,
    /// Progress 0..1 after delay elapses.
    t: f32,
    delay: f32,
}

impl NativeLootFx {
    /// One acquisition → one icon. `count` is badge-only (stacks); never spawns N copies.
    pub(crate) fn push(&mut self, icon: String, quality: u8, count: u32) {
        if !self.enabled {
            return;
        }
        let lane = self.next_lane;
        // 0, +1, -1, +2, -2, … so the first icon stays centred.
        self.next_lane = if self.next_lane <= 0 {
            (-self.next_lane).saturating_add(1)
        } else {
            -self.next_lane
        };
        self.active.push(Flying {
            icon,
            quality,
            count: count.max(1),
            lane,
            t: 0.0,
            delay: self.next_delay,
        });
        self.next_delay += STAGGER_SECS;
        while self.active.len() > 16 {
            self.active.remove(0);
        }
    }

    pub(crate) fn push_test(&mut self) {
        self.enabled = true;
        self.push("INV_Misc_Bag_08".into(), 2, 1);
        self.push("INV_Misc_Coin_01".into(), 1, 1);
        self.push("INV_Sword_04".into(), 3, 1);
    }

    pub(crate) fn tick(&mut self, dt: f32) {
        self.next_delay = (self.next_delay - dt).max(0.0);
        if self.active.is_empty() {
            self.next_lane = 0;
        }
        for f in &mut self.active {
            if f.delay > 0.0 {
                f.delay -= dt;
                continue;
            }
            f.t = (f.t + dt / DURATION_SECS).min(1.0);
        }
        self.active.retain(|f| f.t < 1.0);
    }

    pub(crate) fn snaps(&self) -> Vec<LootFxSnap> {
        self.active
            .iter()
            .filter(|f| f.delay <= 0.0)
            .map(|f| LootFxSnap {
                icon: f.icon.clone(),
                quality: f.quality,
                count: f.count,
                lane: f.lane,
                t: f.t,
            })
            .collect()
    }
}

/// Drain [`LootFxTee`] into flying icons when the product option is on.
pub(super) fn drain_loot_fx_tee(
    mut tee: Option<ResMut<LootFxTee>>,
    mut fx: ResMut<NativeLootFx>,
    cvars: Option<Res<crate::cvars::Cvars>>,
) {
    if let Some(cvars) = cvars.as_ref() {
        fx.enabled = cvars
            .get("ShowLootFx")
            .map(|s| s != "0")
            .unwrap_or(true);
    }
    let Some(tee) = tee.as_mut() else {
        return;
    };
    if !fx.enabled {
        tee.0.clear();
        return;
    }
    while let Some(ev) = tee.0.pop_front() {
        // One event → one icon (never `for _ in 0..count`).
        fx.push(ev.icon, ev.quality, ev.count);
    }
}

pub(super) fn tick_loot_fx(time: Res<Time<Real>>, mut fx: ResMut<NativeLootFx>) {
    fx.tick(time.delta_secs());
}
