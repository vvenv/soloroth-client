//! Parse SoloAch / SoloDun addon whispers for the native HUD (no FrameXML handlers).

use bevy::prelude::*;
use std::collections::HashMap;

/// Achievement sync + live updates from prefix `SoloAch`.
#[derive(Resource, Default, Debug)]
pub(crate) struct AchievementUiState {
    pub earned: HashMap<u32, u32>,
    pub progress: HashMap<u32, u32>,
    /// Newly earned ids waiting for a toast (drained by HUD).
    pub toast_queue: VecDequeToast,
    syncing: bool,
}

#[derive(Default, Debug)]
pub(crate) struct VecDequeToast(pub std::collections::VecDeque<u32>);

impl AchievementUiState {
    pub(crate) fn ingest(&mut self, msg: &str) {
        let Some(tag) = msg.chars().next() else {
            return;
        };
        let body = msg.get(2..).unwrap_or("");
        match tag {
            'S' => {
                self.syncing = true;
                self.earned.clear();
                self.progress.clear();
            }
            'E' => {
                for part in body.split(',') {
                    if let Some((id, time)) = parse_pair(part) {
                        self.earned.insert(id, time);
                    }
                }
            }
            'P' => {
                for part in body.split(',') {
                    if let Some((id, counter)) = parse_pair(part) {
                        self.progress.insert(id, counter);
                    }
                }
            }
            'N' => {
                if let Some((id, time)) = parse_pair(body) {
                    self.earned.insert(id, time);
                    self.progress.retain(|_, _| true); // keep; server omits earned criteria
                    if !self.syncing {
                        self.toast_queue.0.push_back(id);
                    }
                }
            }
            'D' => {
                self.syncing = false;
            }
            _ => {}
        }
    }

    pub(crate) fn take_toasts(&mut self) -> Vec<u32> {
        self.toast_queue.0.drain(..).collect()
    }
}

/// One boss row from SoloDun `K` lines.
#[derive(Clone, Debug, Default)]
pub(crate) struct DungeonBossRow {
    pub down: bool,
    pub name: String,
    pub x: Option<f32>,
    pub y: Option<f32>,
}

/// Current-instance dungeon progress from prefix `SoloDun`.
#[derive(Resource, Default, Debug)]
pub(crate) struct DungeonProgressSnap {
    pub active: bool,
    pub wing_name: String,
    pub clears: u32,
    pub bosses: Vec<DungeonBossRow>,
    pub player_x: f32,
    pub player_y: f32,
    building: Option<Building>,
}

#[derive(Default, Debug)]
struct Building {
    clears: u32,
    name: String,
    bosses: Vec<DungeonBossRow>,
    player: Option<(f32, f32)>,
}

impl DungeonProgressSnap {
    pub(crate) fn ingest(&mut self, msg: &str) {
        let Some(tag) = msg.chars().next() else {
            return;
        };
        match tag {
            'S' => {
                self.building = Some(Building::default());
            }
            'X' => {
                self.building = None;
                self.active = false;
                self.wing_name.clear();
                self.clears = 0;
                self.bosses.clear();
            }
            'H' => {
                if let Some(b) = self.building.as_mut() {
                    // "H clears\tname"
                    let rest = msg.get(2..).unwrap_or("");
                    if let Some((c, name)) = rest.split_once('\t') {
                        b.clears = c.parse().unwrap_or(0);
                        b.name = name.to_string();
                    }
                }
            }
            'P' => {
                if let Some(b) = self.building.as_mut() {
                    let rest = msg.get(2..).unwrap_or("");
                    if let Some((xs, ys)) = rest.split_once('\t') {
                        if let (Ok(x), Ok(y)) = (xs.parse::<f32>(), ys.parse::<f32>()) {
                            b.player = Some((x, y));
                        }
                    }
                }
            }
            'K' => {
                if let Some(b) = self.building.as_mut() {
                    // "K 0|1\tname[\tx\ty]"
                    let rest = msg.get(2..).unwrap_or("");
                    if let Some((flag, name_rest)) = rest.split_once('\t') {
                        let down = flag.trim() == "1";
                        let mut parts = name_rest.split('\t');
                        let name = parts.next().unwrap_or("").to_string();
                        let x = parts.next().and_then(|s| s.parse().ok());
                        let y = parts.next().and_then(|s| s.parse().ok());
                        b.bosses.push(DungeonBossRow { down, name, x, y });
                    }
                }
            }
            'D' => {
                if let Some(b) = self.building.take() {
                    self.active = true;
                    self.clears = b.clears;
                    self.wing_name = b.name;
                    self.bosses = b.bosses;
                    if let Some((x, y)) = b.player {
                        self.player_x = x;
                        self.player_y = y;
                    }
                }
            }
            _ => {}
        }
    }

}

fn parse_pair(part: &str) -> Option<(u32, u32)> {
    let (a, b) = part.trim().split_once(':')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

/// Apply one teed addon line.
pub(crate) fn ingest_addon(
    ach: &mut AchievementUiState,
    dun: &mut DungeonProgressSnap,
    prefix: &str,
    message: &str,
) {
    match prefix {
        "SoloAch" => ach.ingest(message),
        "SoloDun" => dun.ingest(message),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ach_sync_and_earn() {
        let mut s = AchievementUiState::default();
        s.ingest("S");
        s.ingest("E 1001:1,1002:2");
        s.ingest("P 9:5");
        s.ingest("D");
        assert!(s.earned.contains_key(&1001));
        assert_eq!(s.progress.get(&9), Some(&5));
        assert!(s.toast_queue.0.is_empty());
        s.ingest("N 1003:99");
        assert!(s.earned.contains_key(&1003));
        assert_eq!(s.take_toasts(), vec![1003]);
    }

    #[test]
    fn dun_push() {
        let mut s = DungeonProgressSnap::default();
        s.ingest("S");
        s.ingest("H 2\t怒焰裂谷");
        s.ingest("P 1.5\t2.5");
        s.ingest("K 1\t奥格瑞姆");
        s.ingest("K 0\t塔罗\t10\t20");
        s.ingest("D");
        assert!(s.active);
        assert_eq!(s.clears, 2);
        assert_eq!(s.bosses.iter().filter(|b| b.down).count(), 1);
        assert_eq!(s.bosses.len(), 2);
        assert_eq!(s.bosses[1].x, Some(10.0));
    }
}
