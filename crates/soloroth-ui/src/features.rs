//! Soloroth command strip under the minimap and interactive product panels.

use crate::product::{self, hit as phit};
use crate::quad::{Align, Frame, HitId, Rect};
use crate::snapshot::Snapshot;
use crate::state::{id, UiState};
use crate::tokens;

const Z: u32 = 180;
const ZP: u32 = 260;

/// Micro row (system) then feature row — icons from old !Solo MicroBar / minimap buttons.
pub fn paint(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let mm = snap
        .minimap_rect
        .unwrap_or(Rect::new(snap.screen_w - 160.0, 16.0, 140.0, 140.0));

    let micro: [(HitId, &str, &str); 6] = [
        (id::TOGGLE_BAGS, "INV_Misc_Bag_08", "背包"),
        (id::TOGGLE_CHARACTER, "Ability_Warrior_DefensiveStance", "角色"),
        (id::TOGGLE_SPELLBOOK, "INV_Misc_Book_09", "法术"),
        (id::TOGGLE_TALENTS, "Ability_Marksmanship", "天赋"),
        (id::TOGGLE_MAP, "INV_Misc_Map_01", "地图"),
        (id::TOGGLE_MENU, "INV_Misc_Gear_01", "菜单"),
    ];
    let features: [(HitId, &str, &str); 8] = [
        (id::CMD_TELEPORT, "Spell_Arcane_TeleportStormWind", "传送"),
        (id::CMD_ITEMS, "INV_Misc_Bag_10", "物品"),
        (id::CMD_COMPANIONS, "Ability_Seal", "宠物"),
        (id::CMD_GM, "INV_Misc_Wrench_01", "GM"),
        (id::CMD_BOTS, "Spell_Holy_PrayerOfHealing", "组队"),
        (id::CMD_FARM, "Ability_Rogue_Sprint", "挂机"),
        (id::CMD_DUNGEON, "INV_Misc_Key_03", "副本"),
        (id::CMD_ACHIEVE, "INV_Misc_Coin_02", "成就"),
    ];

    let (size, gap, map_w, inset) = fit(micro.len().max(features.len()), mm.w);
    let strip_x = mm.x + (mm.w - map_w) * 0.5;
    let y0 = mm.bottom() + 22.0;
    let row_h = size;
    let strip_h = row_h * 2.0 + gap + inset * 2.0;
    frame.border_box(
        Rect::new(strip_x, y0 - inset, map_w, strip_h),
        Z,
        tokens::PANEL,
        tokens::BORDER,
    );

    paint_row(frame, state, &micro, strip_x + inset, y0, size, gap);
    paint_row(
        frame,
        state,
        &features,
        strip_x + inset,
        y0 + size + gap,
        size,
        gap,
    );

    if let Some(hid) = state.hover {
        for (id, _, tip) in micro.iter().chain(features.iter()) {
            if *id == hid {
                frame.label(
                    Rect::new(strip_x, y0 + strip_h + 2.0, map_w, 14.0),
                    Z + 20,
                    (*tip).to_string(),
                    11.0,
                    tokens::HOVER,
                    Align::Center,
                );
                break;
            }
        }
    }

    if state.dungeon_open {
        paint_dungeon(frame, state, snap);
    }
    if state.bots_open {
        paint_say_grid(frame, state, snap, "组队", product::BOTS_BTNS, phit::BOTS);
    }
    if state.farm_open {
        paint_say_grid(frame, state, snap, "挂机", product::FARM_BTNS, phit::FARM);
    }
    if state.teleport_open {
        paint_tele(frame, state, snap);
    }
    if state.items_open {
        paint_items(frame, state, snap);
    }
    if state.companions_open {
        paint_companions(frame, state, snap);
    }
    if state.achievements_open {
        paint_achievements(frame, state, snap);
    }
    if state.gm_open {
        paint_gm(frame, state, snap);
    }
}

fn fit(n: usize, map_w: f32) -> (f32, f32, f32, f32) {
    let border: f32 = 2.0;
    let inset = border.ceil();
    let mut gap = (border * 2.0 + 2.0).ceil();
    let n = n.max(1) as f32;
    let mut size = ((map_w - inset * 2.0 - (n - 1.0) * gap) / n).floor();
    if size < 14.0 {
        gap = (border * 2.0).ceil();
        size = ((map_w - inset * 2.0 - (n - 1.0) * gap) / n).floor();
    }
    if size < 12.0 {
        size = 12.0;
    }
    (size, gap, map_w, inset)
}

fn paint_row(
    frame: &mut Frame,
    state: &UiState,
    row: &[(HitId, &str, &str)],
    x0: f32,
    y: f32,
    size: f32,
    gap: f32,
) {
    for (i, (hid, icon, _)) in row.iter().enumerate() {
        let r = Rect::new(x0 + i as f32 * (size + gap), y, size, size);
        frame.icon_button(*hid, r, Z + 2, icon, state.hover == Some(*hid));
    }
}

fn shell(frame: &mut Frame, state: &UiState, snap: &Snapshot, title: &str, w: f32, h: f32) -> Rect {
    let r = Rect::new((snap.screen_w - w) * 0.5, (snap.screen_h - h) * 0.22, w, h);
    frame.border_box(r, ZP, tokens::PANEL, tokens::BORDER);
    frame.fill(
        Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, 28.0),
        ZP + 1,
        [0.0, 0.0, 0.0, 0.45],
    );
    frame.label(
        Rect::new(r.x + 12.0, r.y + 6.0, r.w - 48.0, 20.0),
        ZP + 2,
        title.to_string(),
        14.0,
        tokens::TEXT,
        Align::Left,
    );
    frame.button(
        id::PANEL_CLOSE,
        Rect::new(r.right() - 28.0, r.y + 5.0, 22.0, 20.0),
        ZP + 3,
        "×",
        state.hover == Some(id::PANEL_CLOSE),
    );
    r
}

fn paint_say_grid(
    frame: &mut Frame,
    state: &UiState,
    snap: &Snapshot,
    title: &str,
    rows: &[product::SayBtn],
    base: HitId,
) {
    let cols = 2usize;
    let rows_n = (rows.len() + cols - 1) / cols;
    let r = shell(
        frame,
        state,
        snap,
        title,
        360.0,
        40.0 + rows_n as f32 * 34.0 + 16.0,
    );
    let bw = (r.w - 36.0) / cols as f32;
    for (i, b) in rows.iter().enumerate() {
        let c = i % cols;
        let row = i / cols;
        let br = Rect::new(
            r.x + 12.0 + c as f32 * (bw + 4.0),
            r.y + 40.0 + row as f32 * 34.0,
            bw - 4.0,
            28.0,
        );
        let hid = HitId(base.0 + i as u32);
        frame.button(hid, br, ZP + 4, b.zh, state.hover == Some(hid));
    }
}

fn paint_gm(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let cols = 4usize;
    let rows_n = (product::GM_BTNS.len() + cols - 1) / cols;
    let r = shell(
        frame,
        state,
        snap,
        "GM 工具",
        520.0,
        40.0 + rows_n as f32 * 30.0 + 16.0,
    );
    let bw = (r.w - 28.0) / cols as f32;
    for (i, b) in product::GM_BTNS.iter().enumerate() {
        let c = i % cols;
        let row = i / cols;
        let br = Rect::new(
            r.x + 10.0 + c as f32 * bw,
            r.y + 38.0 + row as f32 * 30.0,
            bw - 4.0,
            26.0,
        );
        let hid = HitId(phit::GM.0 + i as u32);
        frame.button(hid, br, ZP + 4, b.zh, state.hover == Some(hid));
    }
}

fn paint_dungeon_map_body(frame: &mut Frame, state: &UiState, snap: &Snapshot, r: Rect) {
    let atlas = resolve_atlas(state, snap);
    let legend_w = 220.0;
    let plot = Rect::new(r.x + 12.0, r.y + 60.0, r.w - legend_w - 28.0, 200.0);
    let legend = Rect::new(plot.right() + 8.0, r.y + 60.0, legend_w, 200.0);
    frame.border_box(plot, ZP + 3, tokens::SLOT, tokens::BORDER);
    if let Some(m) = atlas {
        frame.quads.push(crate::quad::Quad {
            rect: plot.inset(2.0),
            z: ZP + 4,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(m.texture()),
            text: None,
        });
        frame.label(
            Rect::new(r.x + 12.0, r.y + 42.0, plot.w, 16.0),
            ZP + 5,
            format!("{} · Atlas", m.zh),
            11.0,
            tokens::TEXT,
            Align::Left,
        );
    } else {
        frame.label(
            plot.inset(10.0),
            ZP + 4,
            "点下方副本名选择 Atlas 地图；进本后也会自动对齐当前翼区。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }

    // Progress pins over the art when SoloDun is active.
    if snap.dungeon.active && !snap.dungeon.bosses.is_empty() {
        let xs: Vec<f32> = snap
            .dungeon
            .bosses
            .iter()
            .filter_map(|b| b.x)
            .chain(std::iter::once(snap.dungeon.player_x))
            .collect();
        let ys: Vec<f32> = snap
            .dungeon
            .bosses
            .iter()
            .filter_map(|b| b.y)
            .chain(std::iter::once(snap.dungeon.player_y))
            .collect();
        let (min_x, max_x) = min_max(&xs);
        let (min_y, max_y) = min_max(&ys);
        let mut first_up = true;
        for (i, b) in snap.dungeon.bosses.iter().enumerate() {
            let (px, py) = match (b.x, b.y) {
                (Some(x), Some(y)) => (x, y),
                _ => continue,
            };
            let nx = norm(px, min_x, max_x);
            let ny = 1.0 - norm(py, min_y, max_y);
            let pr = Rect::new(
                plot.x + 8.0 + nx * (plot.w - 24.0),
                plot.y + 8.0 + ny * (plot.h - 24.0),
                14.0,
                14.0,
            );
            let color = if b.down {
                tokens::TEXT_DIM
            } else if first_up {
                first_up = false;
                [1.0, 0.84, 0.0, 1.0]
            } else {
                tokens::HOVER
            };
            frame.border_box(pr, ZP + 6, color, tokens::BORDER);
            frame.label(
                Rect::new(pr.x - 2.0, pr.y - 2.0, 18.0, 18.0),
                ZP + 7,
                format!("{}", i + 1),
                10.0,
                tokens::TEXT,
                Align::Center,
            );
        }
        let nx = norm(snap.dungeon.player_x, min_x, max_x);
        let ny = 1.0 - norm(snap.dungeon.player_y, min_y, max_y);
        let pr = Rect::new(
            plot.x + 8.0 + nx * (plot.w - 24.0),
            plot.y + 8.0 + ny * (plot.h - 24.0),
            10.0,
            10.0,
        );
        frame.border_box(pr, ZP + 8, [0.2, 0.85, 0.3, 1.0], tokens::BORDER);
    }

    // Legend / loot-id list from AtlasMaps.
    frame.border_box(legend, ZP + 3, tokens::PANEL, tokens::BORDER);
    frame.label(
        Rect::new(legend.x + 6.0, legend.y + 4.0, legend.w - 12.0, 16.0),
        ZP + 4,
        "图例 / 掉落 id",
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    if let Some(m) = atlas {
        for (i, line) in m.lines.iter().take(10).enumerate() {
            let yr = legend.y + 24.0 + i as f32 * 16.0;
            let suffix = if line.id > 0 && !line.kind.is_empty() {
                format!(" · {} {}", line.kind, line.id)
            } else {
                String::new()
            };
            let text = format!("{}{}", line.label, suffix);
            frame.label(
                Rect::new(legend.x + 6.0, yr, legend.w - 12.0, 15.0),
                ZP + 4,
                text,
                10.0,
                tokens::TEXT,
                Align::Left,
            );
        }
    } else if snap.dungeon.active {
        frame.label(
            Rect::new(legend.x + 6.0, legend.y + 28.0, legend.w - 12.0, 60.0),
            ZP + 4,
            format!(
                "{} · 通关 {}\n{}/{} 首领",
                snap.dungeon.wing_name,
                snap.dungeon.clears,
                snap.dungeon.bosses.iter().filter(|b| b.down).count(),
                snap.dungeon.bosses.len()
            ),
            11.0,
            tokens::TEXT,
            Align::Left,
        );
    }
}

fn resolve_atlas<'a>(state: &UiState, snap: &Snapshot) -> Option<&'a product::AtlasMap> {
    if !state.atlas_key.is_empty() {
        if let Some(m) = product::atlas_by_key(&state.atlas_key) {
            return Some(m);
        }
    }
    if snap.dungeon.active && !snap.dungeon.wing_name.is_empty() {
        if let Some(m) = product::ATLAS_MAPS
            .iter()
            .find(|m| snap.dungeon.wing_name.contains(m.zh) || m.zh.contains(&snap.dungeon.wing_name))
        {
            return Some(m);
        }
    }
    // Fall back to first dungeon in the visible list range.
    product::DUNGEONS
        .get(state.list_offset)
        .and_then(|d| product::atlas_for_dungeon_zh(d.zh))
}

fn min_max(v: &[f32]) -> (f32, f32) {
    let mut min = v.first().copied().unwrap_or(0.0);
    let mut max = min;
    for &x in v {
        min = min.min(x);
        max = max.max(x);
    }
    if (max - min).abs() < 1.0 {
        (min - 10.0, max + 10.0)
    } else {
        (min, max)
    }
}

fn norm(v: f32, min: f32, max: f32) -> f32 {
    ((v - min) / (max - min)).clamp(0.0, 1.0)
}

fn paint_dungeon(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    const VIS: usize = 12;
    let total = product::DUNGEONS.len();
    let max_off = total.saturating_sub(VIS);
    let off = state.list_offset.min(max_off);
    let r = shell(
        frame,
        state,
        snap,
        "副本中心",
        560.0,
        if state.dungeon_map_tab { 480.0 } else { 420.0 },
    );
    let list_tab = Rect::new(r.x + 12.0, r.y + 32.0, 72.0, 24.0);
    let map_tab = Rect::new(r.x + 88.0, r.y + 32.0, 72.0, 24.0);
    frame.button(
        phit::DUNGEON_TAB_LIST,
        list_tab,
        ZP + 4,
        "列表",
        !state.dungeon_map_tab || state.hover == Some(phit::DUNGEON_TAB_LIST),
    );
    frame.button(
        phit::DUNGEON_TAB_MAP,
        map_tab,
        ZP + 4,
        "地图",
        state.dungeon_map_tab || state.hover == Some(phit::DUNGEON_TAB_MAP),
    );
    frame.label(
        Rect::new(r.x + 180.0, r.y + 6.0, 200.0, 20.0),
        ZP + 2,
        format!("{}/{}", off + 1, total),
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    pager(frame, state, r);

    if state.dungeon_map_tab {
        paint_dungeon_map_body(frame, state, snap, r);
    }

    let lvl = snap.player.level;
    let list_y = if state.dungeon_map_tab {
        r.y + 268.0
    } else {
        r.y + 64.0
    };
    let row_h = if state.dungeon_map_tab { 22.0 } else { 28.0 };
    let vis = if state.dungeon_map_tab { 5 } else { VIS };
    for (j, d) in product::DUNGEONS.iter().skip(off).take(vis).enumerate() {
        let i = off + j;
        let yr = list_y + j as f32 * row_h;
        let go = HitId(phit::DUNGEON_GO.0 + i as u32);
        let reset = HitId(phit::DUNGEON_RESET.0 + i as u32);
        let name_w = if state.dungeon_map_tab {
            r.w - 160.0
        } else {
            r.w - 100.0
        };
        let name_r = Rect::new(r.x + 12.0, yr, name_w, row_h - 2.0);
        let selected = state.dungeon_map_tab
            && product::atlas_for_dungeon_zh(d.zh)
                .is_some_and(|m| m.key == state.atlas_key);
        let border = if selected
            || state.hover == Some(go)
            || state.hover == Some(HitId(phit::ATLAS_SELECT_BASE.0 + i as u32))
        {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(name_r, ZP + 4, tokens::SLOT, border);
        let tint = dungeon_tint(lvl, d.min_level, d.max_level);
        frame.label(
            Rect::new(name_r.x + 8.0, name_r.y, name_r.w - 80.0, name_r.h),
            ZP + 5,
            d.zh.to_string(),
            12.0,
            tint,
            Align::Left,
        );
        frame.label(
            Rect::new(name_r.right() - 72.0, name_r.y, 64.0, name_r.h),
            ZP + 5,
            format!("{}–{}", d.min_level, d.max_level),
            11.0,
            tokens::TEXT_DIM,
            Align::Right,
        );
        if state.dungeon_map_tab {
            frame.hits.push(crate::quad::Hit {
                id: HitId(phit::ATLAS_SELECT_BASE.0 + i as u32),
                rect: name_r,
                z: ZP + 6,
            });
            let go_r = Rect::new(r.right() - 148.0, yr, 56.0, row_h - 2.0);
            frame.button(go, go_r, ZP + 4, "进", state.hover == Some(go));
        } else {
            frame.hits.push(crate::quad::Hit {
                id: go,
                rect: name_r,
                z: ZP + 6,
            });
        }
        let rr = Rect::new(r.right() - 80.0, yr, 64.0, row_h - 2.0);
        frame.button(reset, rr, ZP + 4, "重置", state.hover == Some(reset));
    }
}

fn dungeon_tint(lvl: u8, min: u8, max: u8) -> [f32; 4] {
    if lvl + 2 < min {
        [1.0, 0.25, 0.25, 1.0]
    } else if lvl < min {
        [1.0, 0.55, 0.25, 1.0]
    } else if lvl <= max.saturating_sub(3) {
        [1.0, 0.85, 0.2, 1.0]
    } else if lvl <= max.saturating_add(2) {
        [0.35, 0.85, 0.35, 1.0]
    } else {
        tokens::TEXT_DIM
    }
}

fn paint_tele(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    const VIS: usize = 14;
    let total = state.tele_hits.len();
    let max_off = total.saturating_sub(VIS);
    let off = state.list_offset.min(max_off);
    let r = shell(frame, state, snap, "传送", 520.0, 520.0);

    let search_r = Rect::new(r.x + 12.0, r.y + 36.0, r.w - 100.0, 26.0);
    let focus = state.tele_search_focus;
    frame.border_box(
        search_r,
        ZP + 4,
        tokens::SLOT,
        if focus {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
    );
    let q_show = if state.tele_query.is_empty() && !focus {
        "搜索：中文 / 拼音 / 英文名".to_string()
    } else if focus {
        format!("{}|", state.tele_query)
    } else {
        state.tele_query.clone()
    };
    frame.label(
        Rect::new(search_r.x + 8.0, search_r.y, search_r.w - 12.0, search_r.h),
        ZP + 5,
        q_show,
        12.0,
        if state.tele_query.is_empty() && !focus {
            tokens::TEXT_DIM
        } else {
            tokens::TEXT
        },
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: phit::TELE_SEARCH,
        rect: search_r,
        z: ZP + 6,
    });
    frame.button(
        phit::TELE_CLEAR,
        Rect::new(r.right() - 80.0, r.y + 36.0, 64.0, 26.0),
        ZP + 4,
        "清除",
        state.hover == Some(phit::TELE_CLEAR),
    );

    let y_f = r.y + 68.0;
    frame.button(
        phit::TELE_FAV_ONLY,
        Rect::new(r.x + 12.0, y_f, 72.0, 22.0),
        ZP + 4,
        if state.tele_fav_only {
            "✓ 收藏"
        } else {
            "收藏"
        },
        state.tele_fav_only || state.hover == Some(phit::TELE_FAV_ONLY),
    );
    frame.button(
        phit::TELE_BACK,
        Rect::new(r.x + 90.0, y_f, 88.0, 22.0),
        ZP + 4,
        "回到上次",
        state.hover == Some(phit::TELE_BACK),
    );
    let coord_r = Rect::new(r.x + 186.0, y_f, r.w - 280.0, 22.0);
    frame.border_box(
        coord_r,
        ZP + 4,
        tokens::SLOT,
        if state.tele_coords_focus {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
    );
    let coord_show = if state.tele_coords.is_empty() && !state.tele_coords_focus {
        "map x y z".to_string()
    } else if state.tele_coords_focus {
        format!("{}|", state.tele_coords)
    } else {
        state.tele_coords.clone()
    };
    frame.label(
        Rect::new(coord_r.x + 6.0, coord_r.y, coord_r.w - 8.0, coord_r.h),
        ZP + 5,
        coord_show,
        11.0,
        if state.tele_coords.is_empty() && !state.tele_coords_focus {
            tokens::TEXT_DIM
        } else {
            tokens::TEXT
        },
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: phit::TELE_COORDS,
        rect: coord_r,
        z: ZP + 6,
    });
    frame.button(
        phit::TELE_GO_COORDS,
        Rect::new(r.right() - 84.0, y_f, 72.0, 22.0),
        ZP + 4,
        "坐标传",
        state.hover == Some(phit::TELE_GO_COORDS),
    );
    pager(frame, state, r);

    let status = if total == 0 {
        if state.tele_query.trim().is_empty() {
            "收藏和最近传送会出现在这里；也可以直接搜索".to_string()
        } else {
            "没有匹配 — 试中文、拼音或英文名".to_string()
        }
    } else {
        let shown = (total - off).min(VIS);
        format!(
            "{total} 个匹配，显示第 {}–{} 个（←→ 翻页）· 左键.tele Shift×坐标 右键收藏",
            off + 1,
            off + shown
        )
    };
    frame.label(
        Rect::new(r.x + 12.0, r.bottom() - 28.0, r.w - 24.0, 20.0),
        ZP + 2,
        status,
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );

    for (j, &idx) in state.tele_hits.iter().skip(off).take(VIS).enumerate() {
        let Some(t) = product::tele_catalog::get(idx) else {
            continue;
        };
        let hid = HitId(phit::TELE_RESULT.0 + j as u32);
        let yr = r.y + 98.0 + j as f32 * 24.0;
        let row_r = Rect::new(r.x + 12.0, yr, r.w - 24.0, 22.0);
        let hover = state.hover == Some(hid);
        frame.border_box(
            row_r,
            ZP + 4,
            tokens::SLOT,
            if hover { tokens::HOVER } else { tokens::BORDER },
        );
        let star = if state
            .tele_fav
            .iter()
            .any(|n| n.eq_ignore_ascii_case(&t.name))
        {
            "* "
        } else {
            ""
        };
        frame.label(
            Rect::new(row_r.x + 6.0, row_r.y, row_r.w - 6.0, row_r.h),
            ZP + 5,
            format!("{star}{}", t.label()),
            12.0,
            tokens::TEXT,
            Align::Left,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: row_r,
            z: ZP + 6,
        });
    }
    let _ = snap;
}

fn paint_items(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    const VIS: usize = 16;
    let total = state.item_hits.len();
    let max_off = total.saturating_sub(VIS);
    let off = state.list_offset.min(max_off);
    let r = shell(frame, state, snap, "物品", 520.0, 520.0);

    // Search box
    let search_r = Rect::new(r.x + 12.0, r.y + 36.0, r.w - 100.0, 26.0);
    let focus = state.item_search_focus;
    frame.border_box(
        search_r,
        ZP + 4,
        tokens::SLOT,
        if focus { tokens::HOVER } else { tokens::BORDER },
    );
    let q_show = if state.item_query.is_empty() && !focus {
        "搜索：中文 / 拼音 / 英文 / id".to_string()
    } else if focus {
        format!("{}|", state.item_query)
    } else {
        state.item_query.clone()
    };
    frame.label(
        Rect::new(search_r.x + 8.0, search_r.y, search_r.w - 12.0, search_r.h),
        ZP + 5,
        q_show,
        12.0,
        if state.item_query.is_empty() && !focus {
            tokens::TEXT_DIM
        } else {
            tokens::TEXT
        },
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: phit::ITEM_SEARCH,
        rect: search_r,
        z: ZP + 6,
    });
    frame.button(
        phit::ITEM_CLEAR,
        Rect::new(r.right() - 80.0, r.y + 36.0, 64.0, 26.0),
        ZP + 4,
        "清除",
        state.hover == Some(phit::ITEM_CLEAR),
    );

    // Filters + qty
    let y_f = r.y + 68.0;
    frame.button(
        phit::ITEM_USABLE,
        Rect::new(r.x + 12.0, y_f, 88.0, 22.0),
        ZP + 4,
        if state.item_usable {
            "✓ 我能用"
        } else {
            "我能用"
        },
        state.item_usable || state.hover == Some(phit::ITEM_USABLE),
    );
    frame.button(
        phit::ITEM_FAV_ONLY,
        Rect::new(r.x + 106.0, y_f, 72.0, 22.0),
        ZP + 4,
        if state.item_fav_only { "✓ 收藏" } else { "收藏" },
        state.item_fav_only || state.hover == Some(phit::ITEM_FAV_ONLY),
    );
    frame.label(
        Rect::new(r.x + 190.0, y_f, 40.0, 22.0),
        ZP + 4,
        "数量",
        12.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    frame.button(
        phit::ITEM_QTY_DOWN,
        Rect::new(r.x + 230.0, y_f, 28.0, 22.0),
        ZP + 4,
        "−",
        state.hover == Some(phit::ITEM_QTY_DOWN),
    );
    frame.label(
        Rect::new(r.x + 262.0, y_f, 36.0, 22.0),
        ZP + 4,
        format!("{}", state.item_count.max(1)),
        13.0,
        tokens::TEXT,
        Align::Center,
    );
    frame.button(
        phit::ITEM_QTY_UP,
        Rect::new(r.x + 300.0, y_f, 28.0, 22.0),
        ZP + 4,
        "+",
        state.hover == Some(phit::ITEM_QTY_UP),
    );
    pager(frame, state, r);

    let status = if total == 0 {
        if state.item_query.trim().is_empty() {
            "收藏和最近添加的物品会出现在这里；也可以直接搜索".to_string()
        } else {
            "没有匹配 — 试中文名、拼音首字母/全拼、英文名或 id".to_string()
        }
    } else {
        let shown = (total - off).min(VIS);
        format!(
            "{total} 个匹配，显示第 {}–{} 个（←→ 翻页）· 左键放入 Shift×1 右键收藏",
            off + 1,
            off + shown
        )
    };
    frame.label(
        Rect::new(r.x + 12.0, r.bottom() - 28.0, r.w - 24.0, 20.0),
        ZP + 2,
        status,
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );

    for (j, &entry) in state.item_hits.iter().skip(off).take(VIS).enumerate() {
        let Some(it) = product::items_catalog::get(entry) else {
            continue;
        };
        let hid = HitId(phit::ITEM_RESULT.0 + j as u32);
        let yr = r.y + 98.0 + j as f32 * 24.0;
        let row_r = Rect::new(r.x + 12.0, yr, r.w - 24.0, 22.0);
        let hover = state.hover == Some(hid);
        frame.border_box(
            row_r,
            ZP + 4,
            tokens::SLOT,
            if hover { tokens::HOVER } else { tokens::BORDER },
        );
        let star = if state.item_fav.contains(&entry) {
            "* "
        } else {
            ""
        };
        frame.label(
            Rect::new(row_r.x + 6.0, row_r.y, row_r.w - 70.0, row_r.h),
            ZP + 5,
            format!("{star}{}", it.label()),
            12.0,
            quality_color(it.quality),
            Align::Left,
        );
        frame.label(
            Rect::new(row_r.right() - 64.0, row_r.y, 58.0, row_r.h),
            ZP + 5,
            format!("{}", it.entry),
            11.0,
            tokens::TEXT_DIM,
            Align::Right,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: row_r,
            z: ZP + 6,
        });
    }
}

fn quality_color(q: u8) -> [f32; 4] {
    match q {
        0 => [0.62, 0.62, 0.62, 1.0],
        1 => tokens::TEXT,
        2 => [0.12, 1.0, 0.0, 1.0],
        3 => [0.0, 0.44, 0.87, 1.0],
        4 => [0.64, 0.21, 0.93, 1.0],
        5 => [1.0, 0.5, 0.0, 1.0],
        _ => [0.9, 0.8, 0.5, 1.0],
    }
}

fn paint_companions(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    const VIS: usize = 24;
    let mount = state.companion_mounts;
    let list: Vec<_> = product::COMPANIONS
        .iter()
        .enumerate()
        .filter(|(_, c)| c.mount == mount)
        .filter(|(_, c)| snap.companion_known.contains(&c.spell_id))
        .collect();
    let total = list.len().max(1);
    let max_off = list.len().saturating_sub(VIS);
    let off = state.list_offset.min(max_off);
    let r = shell(frame, state, snap, "宠物与坐骑", 480.0, 420.0);

    let pet_tab = Rect::new(r.x + 12.0, r.y + 36.0, 80.0, 24.0);
    let mount_tab = Rect::new(r.x + 96.0, r.y + 36.0, 80.0, 24.0);
    frame.button(
        id::COMP_TAB_PET,
        pet_tab,
        ZP + 4,
        "小动物",
        !mount || state.hover == Some(id::COMP_TAB_PET),
    );
    frame.button(
        id::COMP_TAB_MOUNT,
        mount_tab,
        ZP + 4,
        "坐骑",
        mount || state.hover == Some(id::COMP_TAB_MOUNT),
    );
    pager(frame, state, r);

    if list.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 80.0, r.w - 32.0, 24.0),
            ZP + 4,
            "（还没有学会的）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }

    let cols = 4usize;
    let cell = 52.0;
    let gap = 6.0;
    for (j, (idx, c)) in list.iter().skip(off).take(VIS).enumerate() {
        let col = j % cols;
        let row = j / cols;
        let cr = Rect::new(
            r.x + 16.0 + col as f32 * (cell + gap),
            r.y + 72.0 + row as f32 * (cell + gap + 14.0),
            cell,
            cell,
        );
        let hid = HitId(phit::COMP.0 + *idx as u32);
        let border = if state.hover == Some(hid) {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(cr, ZP + 4, tokens::SLOT, border);
        frame.quads.push(crate::quad::Quad {
            rect: cr.inset(2.0),
            z: ZP + 5,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(tokens::icon(c.icon)),
            text: None,
        });
        frame.label(
            Rect::new(cr.x - 4.0, cr.bottom(), cell + 8.0, 14.0),
            ZP + 6,
            c.zh.to_string(),
            9.0,
            tokens::TEXT_DIM,
            Align::Center,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: cr,
            z: ZP + 7,
        });
        let _ = total;
    }
}

fn ach_matches_cat(row_cat: u32, sel: u32) -> bool {
    if row_cat == sel {
        return true;
    }
    match sel {
        3 => row_cat == 31 || row_cat == 32,
        4 => row_cat == 41 || row_cat == 42,
        _ => false,
    }
}

fn paint_achievements(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    const VIS: usize = 12;
    let tops: Vec<_> = product::ACH_CATS
        .iter()
        .filter(|c| c.parent == 0)
        .collect();
    let rows: Vec<_> = product::ACH_ROWS
        .iter()
        .filter(|a| ach_matches_cat(a.category, state.ach_cat))
        .collect();
    let total = rows.len();
    let max_off = total.saturating_sub(VIS);
    let off = state.list_offset.min(max_off);

    let r = shell(frame, state, snap, "成就", 480.0, 460.0);
    let unfinished = snap.achievements.progress.len();
    frame.label(
        Rect::new(r.x + 12.0, r.y + 6.0, 200.0, 18.0),
        ZP + 3,
        format!("进行中条件 {unfinished}"),
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    let sync = phit::ACH_SYNC;
    frame.button(
        sync,
        Rect::new(r.right() - 120.0, r.y + 32.0, 56.0, 22.0),
        ZP + 4,
        "同步",
        state.hover == Some(sync),
    );
    pager(frame, state, r);

    let mut x = r.x + 12.0;
    for (i, cat) in tops.iter().enumerate() {
        let w = 72.0;
        let tr = Rect::new(x, r.y + 32.0, w, 24.0);
        let hid = HitId(phit::ACH_CAT_BASE.0 + i as u32);
        frame.button(
            hid,
            tr,
            ZP + 4,
            cat.zh,
            state.ach_cat == cat.id || state.hover == Some(hid),
        );
        x += w + 4.0;
    }

    for (j, a) in rows.iter().skip(off).take(VIS).enumerate() {
        let yr = r.y + 68.0 + j as f32 * 28.0;
        let earned = snap.achievements.earned.contains(&a.id);
        frame.border_box(
            Rect::new(r.x + 12.0, yr, r.w - 24.0, 24.0),
            ZP + 4,
            tokens::SLOT,
            if earned {
                [0.55, 0.45, 0.15, 1.0]
            } else {
                tokens::BORDER
            },
        );
        frame.quads.push(crate::quad::Quad {
            rect: Rect::new(r.x + 16.0, yr + 2.0, 20.0, 20.0),
            z: ZP + 5,
            color: if earned {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                [0.55, 0.55, 0.55, 1.0]
            },
            texture: Some(tokens::icon(a.icon)),
            text: None,
        });
        let mark = if earned { "✓ " } else { "" };
        frame.label(
            Rect::new(r.x + 44.0, yr, r.w - 60.0, 18.0),
            ZP + 5,
            format!("{mark}{}", a.zh),
            13.0,
            if earned {
                [1.0, 0.84, 0.0, 1.0]
            } else {
                tokens::TEXT
            },
            Align::Left,
        );
        if !earned {
            if let Some((_, cur)) = snap
                .achievements
                .row_progress
                .iter()
                .find(|(id, _)| *id == a.id)
            {
                frame.label(
                    Rect::new(r.right() - 72.0, yr, 56.0, 24.0),
                    ZP + 5,
                    format!("{cur}"),
                    11.0,
                    tokens::TEXT_DIM,
                    Align::Right,
                );
            }
        }
    }

    if total == 0 {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 80.0, r.w - 32.0, 24.0),
            ZP + 4,
            "此分类暂无条目".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }
}

fn pager(frame: &mut Frame, state: &UiState, r: Rect) {
    frame.button(
        id::LIST_PREV,
        Rect::new(r.right() - 84.0, r.y + 5.0, 26.0, 20.0),
        ZP + 3,
        "‹",
        state.hover == Some(id::LIST_PREV),
    );
    frame.button(
        id::LIST_NEXT,
        Rect::new(r.right() - 56.0, r.y + 5.0, 26.0, 20.0),
        ZP + 3,
        "›",
        state.hover == Some(id::LIST_NEXT),
    );
}
