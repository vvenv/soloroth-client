//! Soloroth command strip (bottom-right) and interactive product panels.

use crate::hud;
use crate::product::{self, hit as phit};
use crate::quad::{Align, Frame, HitId, Rect};
use crate::snapshot::Snapshot;
use crate::state::{id, ItemFilterMenu, UiState};
use crate::tokens;

const Z: u32 = 180;

/// Two equal rows in the bottom-right — character/system, then solo tools.
/// Slot size matches MultiBarRight (`hud::action_metrics`).
pub fn paint(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    paint_gm_quickbar(frame, state, snap);
    // Esc still opens the game menu; 「菜单」left the strip for 「银行」.
    // Icons must stay distinct at action-bar size: no second coin next to 银行,
    // no second bag next to 背包, no literal seal for 宠物.
    let buttons: [(HitId, &str, &str); 12] = [
        (id::TOGGLE_BAGS, "INV_Misc_Bag_08", "背包"),
        (id::CMD_BANK, "INV_Misc_Coin_01", "银行"),
        (id::TOGGLE_CHARACTER, "INV_Chest_Chain", "角色"),
        (id::TOGGLE_SPELLBOOK, "INV_Misc_Book_09", "法术"),
        (id::TOGGLE_TALENTS, "Ability_Marksmanship", "天赋"),
        (id::TOGGLE_MAP, "INV_Misc_Map_01", "地图"),
        (id::CMD_ACHIEVE, "INV_Misc_Ribbon_01", "成就"),
        (id::CMD_TELEPORT, "Spell_Arcane_TeleportStormWind", "传送"),
        (id::CMD_ITEMS, "INV_Crate_01", "物品"),
        (id::CMD_COMPANIONS, "INV_Box_PetCarrier_01", "宠物"),
        (id::CMD_GM, "INV_Misc_Wrench_01", "GM"),
        (id::CMD_DUNGEON, "INV_Misc_Key_03", "副本"),
    ];
    let per_row = buttons.len() / 2;
    let (row0, row1) = buttons.split_at(per_row);

    let (_face, _bw, slot, gap) = hud::action_metrics();
    let inset = hud::CORNER_BORDER;
    let pad = hud::CORNER_PAD; // same bottom/side pad as the action cluster
    // Content rect; backdrop border expands outside → visual outer = command_strip_outer().
    let (outer_w, outer_h) = hud::command_strip_outer();
    let strip_w = outer_w - inset * 2.0;
    let strip_h = outer_h - inset * 2.0;
    let strip_x = snap.screen_w - strip_w - pad;
    let strip_y = snap.screen_h - strip_h - pad;
    let strip = Rect::new(strip_x, strip_y, strip_w, strip_h);
    frame.backdrop(strip, Z, tokens::PANEL, tokens::BORDER, inset.max(1.0));

    let x0 = strip_x + inset;
    let y0 = strip_y + inset;
    paint_row(frame, state, row0, x0, y0, slot, gap);
    // (bag button is row0[0] — see [`hud::bags_button_center`])
    paint_row(frame, state, row1, x0, y0 + slot + gap, slot, gap);

    if state.dungeon_open {
        paint_dungeon(frame, state, snap);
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

fn paint_gm_quickbar(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    // Common GM actions stay one click away in a compact right-edge icon column.
    const QUICK: [&str; 6] = [
        "INV_Misc_Wrench_01",
        "Spell_Shadow_DeathPact",
        "Ability_Druid_TravelForm",
        "Ability_Mage_FrostArmor",
        "Spell_Holy_Resurrection",
        "Ability_Rogue_FeignDeath",
    ];
    let size = hud::action_metrics().2;
    let gap = 2.0;
    let x = (snap.screen_w - size - 6.0).max(6.0);
    let total_h = QUICK.len() as f32 * size + (QUICK.len() - 1) as f32 * gap;
    let y = ((snap.screen_h - total_h) * 0.5).max(8.0);
    for (i, icon) in QUICK.iter().enumerate() {
        let rect = Rect::new(x, y + i as f32 * (size + gap), size, size);
        let hid = HitId(phit::GM_QUICK.0 + i as u32);
        let active = i < state.gm_quick_enabled.len() && state.gm_quick_enabled[i];
        frame.icon_button(hid, rect, Z + 2, icon, state.hover == Some(hid) || active);
    }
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
        let active = strip_open(state, *hid);
        frame.icon_button(
            *hid,
            r,
            Z + 2,
            icon,
            state.hover == Some(*hid) || active,
        );
    }
}

fn strip_open(state: &UiState, hid: HitId) -> bool {
    use crate::state::id;
    match hid {
        id::TOGGLE_BAGS => state.bags_open,
        id::CMD_BANK => state.bank_open,
        id::TOGGLE_CHARACTER => state.character_open,
        id::TOGGLE_SPELLBOOK => state.spellbook_open,
        id::TOGGLE_TALENTS => state.talents_open,
        id::TOGGLE_MAP => state.map_open,
        id::TOGGLE_MENU => state.esc_open,
        id::CMD_TELEPORT => state.teleport_open,
        id::CMD_ITEMS => state.items_open,
        id::CMD_COMPANIONS => state.companions_open,
        id::CMD_GM => state.gm_open,
        id::CMD_DUNGEON => state.dungeon_open,
        id::CMD_ACHIEVE => state.achievements_open,
        _ => false,
    }
}

fn shell(
    frame: &mut Frame,
    state: &mut UiState,
    snap: &Snapshot,
    key: &str,
    title: &str,
    w: f32,
    h: f32,
) -> Rect {
    crate::chrome::paint_shell(frame, state, snap, key, title, w, h, 0.22)
}

fn paint_gm(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    // All sections on one page; former tab labels are group titles.
    // Insets match craft / chrome::PAD (TITLE_H+PAD top, PAD sides, +8 bottom).
    const COLS: usize = 4;
    const HDR_H: f32 = 18.0;
    const ROW_H: f32 = 30.0;
    const BTN_H: f32 = 26.0;
    const SEC_GAP: f32 = 6.0;
    const COL_GAP: f32 = 4.0;
    let mut body = 0.0_f32;
    let n_sec = product::GM_SECTIONS.len();
    for (i, s) in product::GM_SECTIONS.iter().enumerate() {
        let count = s.end.saturating_sub(s.start).min(product::GM_BTNS.len().saturating_sub(s.start));
        let rows_n = (count + COLS - 1) / COLS;
        body += HDR_H * 1.5;
        if rows_n > 0 {
            body += (rows_n - 1) as f32 * ROW_H + BTN_H;
        }
        if i + 1 < n_sec {
            body += SEC_GAP;
        }
    }
    let h = (crate::chrome::TITLE_H + crate::chrome::BAND_GAP + body + crate::chrome::BAND_GAP)
        .min(snap.screen_h * 0.85);
    let r = shell(frame, state, snap, "gm", "GM 工具", crate::chrome::width::XL, h);

    let cx = crate::chrome::content_x(r);
    let cw = crate::chrome::content_w(r);
    let col_w = ((cw - (COLS - 1) as f32 * COL_GAP) / COLS as f32).max(40.0);
    let mut y = r.y + crate::chrome::TITLE_H + crate::chrome::BAND_GAP;
    for (i, s) in product::GM_SECTIONS.iter().enumerate() {
        let end = s.end.min(product::GM_BTNS.len());
        let start = s.start.min(end);
        frame.label(
            Rect::new(cx, y, cw, HDR_H),
            state.panel_paint_z + 3,
            s.zh.to_string(),
            12.0,
            tokens::TITLE,
            Align::Left,
        );
        y += HDR_H * 1.5;
        for (j, b) in product::GM_BTNS[start..end].iter().enumerate() {
            let c = j % COLS;
            let row = j / COLS;
            let br = Rect::new(
                cx + c as f32 * (col_w + COL_GAP),
                y + row as f32 * ROW_H,
                col_w,
                BTN_H,
            );
            let hid = HitId(phit::GM.0 + (start + j) as u32);
            frame.button(hid, br, state.panel_paint_z + 4, b.zh, state.hover == Some(hid));
        }
        let rows_n = ((end - start) + COLS - 1) / COLS;
        y += if rows_n > 0 {
            (rows_n - 1) as f32 * ROW_H + BTN_H
        } else {
            0.0
        };
        if i + 1 < n_sec {
            y += SEC_GAP;
        }
    }
}

fn paint_dungeon_map_body(frame: &mut Frame, state: &UiState, snap: &Snapshot, r: Rect) {
    let atlas = resolve_atlas(state, snap);
    // Clear the shared tab row (24px) then PAD — same header/tabs/body rhythm.
    const DUNGEON_TAB_H: f32 = 24.0;
    let tool_y = crate::chrome::after_title(r) + DUNGEON_TAB_H + crate::chrome::PAD;
    let legend_w = 240.0;
    // Tool row is TOOL_H tall; a half-band gap then opens to the map canvas.
    let map_top = tool_y + crate::chrome::TOOL_H + crate::chrome::BAND_GAP * 0.5;
    let map_h = (r.bottom() - map_top - crate::chrome::BAND_GAP).max(180.0);
    let plot = Rect::new(
        crate::chrome::content_x(r),
        map_top,
        crate::chrome::content_w(r) - legend_w - crate::chrome::BAND_GAP,
        map_h,
    );
    let legend = Rect::new(plot.right() + crate::chrome::BAND_GAP, map_top, legend_w, map_h);

    // Current wing name + 进 / 重置 for the selected Atlas map.
    if let Some(m) = atlas {
        frame.label(
            Rect::new(crate::chrome::content_x(r), tool_y, plot.w - 140.0, 22.0),
            state.panel_paint_z + 5,
            m.zh.to_string(),
            13.0,
            tokens::TITLE,
            Align::Left,
        );
        if let Some((di, _)) = dungeon_for_atlas(m.key) {
            let go = HitId(phit::DUNGEON_GO.0 + di as u32);
            let reset = HitId(phit::DUNGEON_RESET.0 + di as u32);
            let go_r = Rect::new(plot.right() - 128.0, tool_y, 56.0, 22.0);
            let reset_r = Rect::new(plot.right() - 64.0, tool_y, 56.0, 22.0);
            frame.button(go, go_r, state.panel_paint_z + 4, "进", state.hover == Some(go));
            frame.button(
                reset,
                reset_r,
                state.panel_paint_z + 4,
                "重置",
                state.hover == Some(reset),
            );
        }
    }

    frame.border_box(plot, state.panel_paint_z + 3, tokens::SLOT, tokens::BORDER);
    if let Some(m) = atlas {
        frame.quads.push(crate::quad::Quad {
            rect: plot.inset(2.0),
            z: state.panel_paint_z + 4,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(m.texture()),
            uv: None,
            text: None,
            corners: None,
            });
    } else {
        frame.label(
            plot.inset(10.0),
            state.panel_paint_z + 4,
            "‹ › 切换副本地图；进本后会自动对齐当前翼区。",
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
            frame.border_box(pr, state.panel_paint_z + 6, color, tokens::BORDER);
            frame.label(
                Rect::new(pr.x - 2.0, pr.y - 2.0, 18.0, 18.0),
                state.panel_paint_z + 7,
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
        frame.border_box(pr, state.panel_paint_z + 8, [0.2, 0.85, 0.3, 1.0], tokens::BORDER);
    }

    frame.border_box(legend, state.panel_paint_z + 3, tokens::PANEL, tokens::BORDER);
    paint_atlas_legend(frame, state, atlas, legend);
}

fn paint_atlas_legend(
    frame: &mut Frame,
    state: &UiState,
    atlas: Option<&product::AtlasMap>,
    legend: Rect,
) {
    let z = state.panel_paint_z;
    let Some(m) = atlas else {
        frame.label(
            Rect::new(legend.x + 6.0, legend.y + 8.0, legend.w - 12.0, 40.0),
            z + 4,
            "无地图",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    };

    if let Some(line_idx) = state.atlas_line {
        let line = m.lines.get(line_idx);
        let title = line.map(|l| l.label.trim()).unwrap_or("掉落");
        frame.label(
            Rect::new(legend.x + 6.0, legend.y + 4.0, legend.w - 70.0, 18.0),
            z + 4,
            title.to_string(),
            11.0,
            tokens::TITLE,
            Align::Left,
        );
        let back = Rect::new(legend.right() - 58.0, legend.y + 4.0, 52.0, 18.0);
        frame.button(
            phit::ATLAS_LOOT_BACK,
            back,
            z + 4,
            "返回",
            state.hover == Some(phit::ATLAS_LOOT_BACK),
        );

        match product::loot_for_line(m.key, line_idx) {
            Some(drops) if !drops.is_empty() => {
                const ICON: f32 = crate::chrome::list_row::ICON;
                const ICON_PAD: f32 = 6.0;
                const TEXT_GAP: f32 = crate::chrome::list_row::TEXT_GAP;
                // ≥36 so a 28 face fits with 4px vertical pad.
                let row_h = 36.0;
                let vis = (((legend.h - 28.0) / row_h).floor() as usize).max(1);
                for (i, drop) in drops.iter().take(vis).enumerate() {
                    let yr = legend.y + 26.0 + i as f32 * row_h;
                    let icon_r = Rect::new(
                        legend.x + ICON_PAD,
                        yr + (row_h - ICON) * 0.5,
                        ICON,
                        ICON,
                    );
                    frame.border_box(icon_r, z + 4, tokens::SLOT, tokens::BORDER);
                    frame.quads.push(crate::quad::Quad {
                        rect: icon_r.inset(1.0),
                        z: z + 5,
                        color: [1.0, 1.0, 1.0, 1.0],
                        texture: Some(tokens::icon(drop.icon)),
                        uv: Some(tokens::ICON_CROP),
                        text: None,
                        corners: None,
                        });
                    let name = product::items_catalog::get(drop.entry)
                        .map(|it| it.label().to_string())
                        .unwrap_or_else(|| format!("#{}", drop.entry));
                    let label = if drop.chance.is_empty() {
                        name
                    } else {
                        format!("{}  {}", name, drop.chance)
                    };
                    let text_x = icon_r.right() + TEXT_GAP;
                    frame.label(
                        Rect::new(text_x, yr, (legend.right() - text_x - 6.0).max(24.0), row_h),
                        z + 5,
                        label,
                        11.0,
                        tokens::quality_text(drop.quality),
                        Align::Left,
                    );
                }
            }
            _ => {
                frame.label(
                    Rect::new(legend.x + 6.0, legend.y + 32.0, legend.w - 12.0, 40.0),
                    z + 4,
                    "无记录的掉落",
                    11.0,
                    tokens::TEXT_DIM,
                    Align::Left,
                );
            }
        }
        return;
    }

    frame.label(
        Rect::new(legend.x + 6.0, legend.y + 4.0, legend.w - 12.0, 16.0),
        z + 4,
        "首领",
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    let row_h = 16.0;
    let vis = (((legend.h - 24.0) / row_h).floor() as usize).max(1);
    for (i, line) in m.lines.iter().take(vis).enumerate() {
        let yr = legend.y + 22.0 + i as f32 * row_h;
        let row = Rect::new(legend.x + 4.0, yr, legend.w - 8.0, row_h);
        let hid = HitId(phit::ATLAS_LINE_BASE.0 + i as u32);
        let hover = state.hover == Some(hid);
        let has_loot = product::loot_for_line(m.key, i).is_some_and(|d| !d.is_empty());
        if hover {
            frame.fill(row, z + 4, [1.0, 0.82, 0.0, 0.12]);
        }
        frame.label(
            Rect::new(row.x + 2.0, row.y, row.w - 4.0, row.h),
            z + 5,
            line.label.to_string(),
            10.0,
            if has_loot {
                tokens::TEXT
            } else {
                tokens::TEXT_DIM
            },
            Align::Left,
        );
        if has_loot || line.id > 0 {
            frame.hits.push(crate::quad::Hit {
                id: hid,
                rect: row,
                z: z + 6,
            });
        }
    }
}

fn dungeon_for_atlas(atlas_key: &str) -> Option<(usize, &'static product::Dungeon)> {
    product::DUNGEONS
        .iter()
        .enumerate()
        .find(|(_, d)| {
            product::atlas_for_dungeon_zh(d.zh).is_some_and(|m| m.key == atlas_key)
        })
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
    product::DUNGEONS
        .iter()
        .find_map(|d| product::atlas_for_dungeon_zh(d.zh))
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

fn paint_dungeon(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    const VIS: usize = 14;
    let total = product::DUNGEONS.len();
    let off = state
        .list_offset("dungeon")
        .min(crate::input::page_max_offset(total, VIS));
    if state.list_offset("dungeon") != off {
        state.set_list_offset("dungeon", off);
    }
    let r = shell(
        frame,
        state,
        snap,
        "dungeon",
        "副本",
        if state.dungeon_map_tab {
            720.0
        } else {
            crate::chrome::width::XL
        },
        if state.dungeon_map_tab { 560.0 } else { 460.0 },
    );
    const DUNGEON_TAB_H: f32 = 24.0;
    let tab_y = crate::chrome::after_title(r);
    let list_tab = Rect::new(crate::chrome::content_x(r), tab_y, 72.0, DUNGEON_TAB_H);
    let map_tab = Rect::new(crate::chrome::content_x(r) + 76.0, tab_y, 72.0, DUNGEON_TAB_H);
    frame.button(
        phit::DUNGEON_TAB_LIST,
        list_tab,
        state.panel_paint_z + 4,
        "列表",
        !state.dungeon_map_tab || state.hover == Some(phit::DUNGEON_TAB_LIST),
    );
    frame.button(
        phit::DUNGEON_TAB_MAP,
        map_tab,
        state.panel_paint_z + 4,
        "地图",
        state.dungeon_map_tab || state.hover == Some(phit::DUNGEON_TAB_MAP),
    );
    if !state.dungeon_map_tab {
        frame.label(
            Rect::new(r.x + 180.0, r.y + 6.0, 200.0, 20.0),
            state.panel_paint_z + 2,
            format!("{}/{}", off + 1, total),
            11.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }
    pager(frame, state, r);

    if state.dungeon_map_tab {
        paint_dungeon_map_body(frame, state, snap, r);
        return;
    }

    let lvl = snap.player.level;
    // Tabs→body gap uses PAD (tab row is DUNGEON_TAB_H).
    let list_y = tab_y + DUNGEON_TAB_H + crate::chrome::PAD;
    let row_h = 26.0;
    // Same face as craft「制造」/「全部」(`panels::paint_craft_row`).
    const BTN_W: f32 = 48.0;
    const BTN_H: f32 = 22.0;
    const BTN_GAP: f32 = 8.0;
    let list_bottom = r.bottom() - 8.0;
    let vis = (((list_bottom - list_y) / row_h).floor() as usize).clamp(1, VIS);
    for (j, d) in product::DUNGEONS.iter().skip(off).take(vis).enumerate() {
        let i = off + j;
        let yr = list_y + j as f32 * row_h;
        let go = HitId(phit::DUNGEON_GO.0 + i as u32);
        let reset = HitId(phit::DUNGEON_RESET.0 + i as u32);
        let btn_x = r.right() - 12.0 - BTN_W;
        let name_r = Rect::new(
            r.x + 12.0,
            yr,
            (btn_x - BTN_GAP - (r.x + 12.0)).max(80.0),
            row_h - 2.0,
        );
        let hover_row = state.hover == Some(go);
        if hover_row {
            frame.fill(name_r, state.panel_paint_z + 4, [1.0, 0.82, 0.0, 0.12]);
        }
        let tint = dungeon_tint(lvl, d.min_level, d.max_level);
        frame.label(
            Rect::new(name_r.x + 8.0, name_r.y, name_r.w - 88.0, name_r.h),
            state.panel_paint_z + 5,
            d.zh.to_string(),
            12.0,
            tint,
            Align::Left,
        );
        frame.label(
            Rect::new(name_r.right() - 80.0, name_r.y, 72.0, name_r.h),
            state.panel_paint_z + 5,
            format!("{}–{}", d.min_level, d.max_level),
            11.0,
            tokens::TITLE,
            Align::Right,
        );
        frame.hits.push(crate::quad::Hit {
            id: go,
            rect: name_r,
            z: state.panel_paint_z + 6,
        });
        let btn_y = yr + ((row_h - 2.0) - BTN_H) * 0.5;
        frame.button(
            reset,
            Rect::new(btn_x, btn_y, BTN_W, BTN_H),
            state.panel_paint_z + 6,
            "重置",
            state.hover == Some(reset),
        );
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

fn paint_tele(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    const VIS: usize = 14;
    let total = state.tele_hits.len();
    let off = crate::input::tele_list_offset(state);
    if state.list_offset("teleport") != off {
        state.set_list_offset("teleport", off);
    }
    let r = shell(frame, state, snap, "teleport", "传送", crate::chrome::width::XL, 520.0);

    let search_r = Rect::new(r.x + 12.0, r.y + 36.0, r.w - 100.0, 26.0);
    let focus = state.tele_search_focus;
    frame.backdrop(
        search_r.inset(tokens::UF_BORDER),
        state.panel_paint_z + 4,
        tokens::SLOT,
        if focus {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
        tokens::UF_BORDER,
    );
    let q_show = crate::input::field_display(
        &state.tele_query,
        &state.ime_preedit,
        focus,
        state.text_all_selected,
        "搜索",
    );
    if focus {
        crate::input::note_ime_anchor(state, search_r);
    }
    frame.label(
        Rect::new(search_r.x + 8.0, search_r.y, search_r.w - 12.0, search_r.h),
        state.panel_paint_z + 5,
        q_show,
        12.0,
        if state.tele_query.is_empty() && state.ime_preedit.is_empty() && !focus {
            tokens::TEXT_DIM
        } else {
            tokens::TEXT
        },
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: phit::TELE_SEARCH,
        rect: search_r,
        z: state.panel_paint_z + 6,
    });
    frame.button(
        phit::TELE_CLEAR,
        Rect::new(r.right() - 80.0, r.y + 36.0, 64.0, 26.0),
        state.panel_paint_z + 4,
        "清除",
        state.hover == Some(phit::TELE_CLEAR),
    );

    let y_f = r.y + 68.0;
    frame.button(
        phit::TELE_FAV_ONLY,
        Rect::new(r.x + 12.0, y_f, 72.0, 22.0),
        state.panel_paint_z + 4,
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
        state.panel_paint_z + 4,
        "回到上次",
        state.hover == Some(phit::TELE_BACK),
    );
    let coord_r = Rect::new(r.x + 186.0, y_f, r.w - 280.0, 22.0);
    frame.border_box(
        coord_r,
        state.panel_paint_z + 4,
        tokens::SLOT,
        if state.tele_coords_focus {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
    );
    let coord_focus = state.tele_coords_focus;
    let coord_show = crate::input::field_display(
        &state.tele_coords,
        &state.ime_preedit,
        coord_focus,
        state.text_all_selected,
        "map x y z",
    );
    if coord_focus {
        crate::input::note_ime_anchor(state, coord_r);
    }
    frame.label(
        Rect::new(coord_r.x + 6.0, coord_r.y, coord_r.w - 8.0, coord_r.h),
        state.panel_paint_z + 5,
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
        z: state.panel_paint_z + 6,
    });
    frame.button(
        phit::TELE_GO_COORDS,
        Rect::new(r.right() - 84.0, y_f, 72.0, 22.0),
        state.panel_paint_z + 4,
        "坐标传",
        state.hover == Some(phit::TELE_GO_COORDS),
    );
    pager(frame, state, r);

    let status = if total == 0 {
        if state.tele_query.trim().is_empty() {
            None
        } else {
            Some("没有匹配".to_string())
        }
    } else {
        let shown = (total - off).min(VIS);
        Some(format!(
            "{total} 个匹配，显示第 {}–{} 个",
            off + 1,
            off + shown
        ))
    };
    if let Some(status) = status {
        frame.label(
            Rect::new(r.x + 12.0, r.bottom() - 28.0, r.w - 24.0, 20.0),
            state.panel_paint_z + 2,
            status,
            11.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }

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
            state.panel_paint_z + 4,
            tokens::SLOT,
            if hover { tokens::HOVER } else { tokens::BORDER },
        );
        let fav = state
            .tele_fav
            .iter()
            .any(|n| n.eq_ignore_ascii_case(&t.name));
        let star = if fav { "★ " } else { "☆ " };
        frame.label(
            Rect::new(row_r.x + 6.0, row_r.y, row_r.w - 6.0, row_r.h),
            state.panel_paint_z + 5,
            format!("{star}{}", t.label()),
            12.0,
            if fav { tokens::HOVER } else { tokens::TEXT },
            Align::Left,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: row_r,
            z: state.panel_paint_z + 6,
        });
    }
    let _ = snap;
}

/// Visible item-search rows (list_row pitch in the fixed 520 shell, below two toolbar rows).
pub const ITEMS_VISIBLE: usize = 8;

fn paint_items(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    const VIS: usize = ITEMS_VISIBLE;
    const ROW_H: f32 = crate::chrome::list_row::H;
    const ICON: f32 = crate::chrome::list_row::ICON;
    const ICON_PAD: f32 = crate::chrome::list_row::ICON_PAD;
    const TEXT_GAP: f32 = crate::chrome::list_row::TEXT_GAP;
    let total = state.item_hits.len();
    let off = crate::input::items_list_offset(state);
    if state.list_offset("items") != off {
        state.set_list_offset("items", off);
    }
    let r = shell(frame, state, snap, "items", "物品", crate::chrome::width::XL, 520.0);

    // Search · 清除 · ☐我能用 · ☐收藏 (filters sit after clear on the toolbar row).
    const GAP: f32 = 8.0;
    const CLEAR_W: f32 = 64.0;
    const USABLE_W: f32 = 80.0;
    const FAV_W: f32 = 68.0;
    let y_bar = r.y + 36.0;
    let bar_h = 26.0;
    let right_tools = CLEAR_W + GAP + USABLE_W + GAP + FAV_W;
    let search_r = Rect::new(r.x + 12.0, y_bar, r.w - 24.0 - right_tools - GAP, bar_h);
    let clear_r = Rect::new(search_r.right() + GAP, y_bar, CLEAR_W, bar_h);
    let usable_r = Rect::new(clear_r.right() + GAP, y_bar, USABLE_W, bar_h);
    let fav_r = Rect::new(usable_r.right() + GAP, y_bar, FAV_W, bar_h);
    let focus = state.item_search_focus;
    frame.backdrop(
        search_r.inset(tokens::UF_BORDER),
        state.panel_paint_z + 4,
        tokens::SLOT,
        if focus {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
        tokens::UF_BORDER,
    );
    let q_show = crate::input::field_display(
        &state.item_query,
        &state.ime_preedit,
        focus,
        state.text_all_selected,
        "搜索",
    );
    if focus {
        crate::input::note_ime_anchor(state, search_r);
    }
    frame.label(
        Rect::new(search_r.x + 8.0, search_r.y, search_r.w - 12.0, search_r.h),
        state.panel_paint_z + 5,
        q_show,
        12.0,
        if state.item_query.is_empty() && state.ime_preedit.is_empty() && !focus {
            tokens::TEXT_DIM
        } else {
            tokens::TEXT
        },
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: phit::ITEM_SEARCH,
        rect: search_r,
        z: state.panel_paint_z + 6,
    });
    frame.button(
        phit::ITEM_CLEAR,
        clear_r,
        state.panel_paint_z + 4,
        "清除",
        state.hover == Some(phit::ITEM_CLEAR),
    );
    paint_filter_check(
        frame,
        state,
        usable_r,
        phit::ITEM_USABLE,
        "我能用",
        state.item_usable,
    );
    paint_filter_check(
        frame,
        state,
        fav_r,
        phit::ITEM_FAV_ONLY,
        "收藏",
        state.item_fav_only,
    );

    const FILTER_GAP: f32 = 6.0;
    let filter_y = y_bar + bar_h + 6.0;
    let filter_w = (r.w - 24.0 - FILTER_GAP * 3.0) / 4.0;
    let filter_rect = |i: usize| {
        Rect::new(
            r.x + 12.0 + i as f32 * (filter_w + FILTER_GAP),
            filter_y,
            filter_w,
            24.0,
        )
    };
    let subclass_options = product::items_catalog::subclass_options(state.item_filter.class);
    paint_item_filter(
        frame,
        state,
        snap,
        filter_rect(0),
        phit::ITEM_FILTER_QUALITY,
        ItemFilterMenu::Quality,
        &product::items_catalog::QUALITY_OPTIONS,
        state.item_filter.quality,
        true,
    );
    paint_item_filter(
        frame,
        state,
        snap,
        filter_rect(1),
        phit::ITEM_FILTER_CLASS,
        ItemFilterMenu::Class,
        &product::items_catalog::CLASS_OPTIONS,
        state.item_filter.class,
        true,
    );
    paint_item_filter(
        frame,
        state,
        snap,
        filter_rect(2),
        phit::ITEM_FILTER_SUBCLASS,
        ItemFilterMenu::Subclass,
        &subclass_options,
        state.item_filter.subclass,
        state.item_filter.class.is_some(),
    );
    paint_item_filter(
        frame,
        state,
        snap,
        filter_rect(3),
        phit::ITEM_FILTER_SLOT,
        ItemFilterMenu::Slot,
        &product::items_catalog::SLOT_OPTIONS,
        state.item_filter.slot,
        true,
    );
    pager(frame, state, r);

    let status = if total == 0 {
        if state.item_query.trim().is_empty() && !state.item_filter.is_active() {
            None
        } else {
            Some("没有匹配".to_string())
        }
    } else {
        let shown = (total - off).min(VIS);
        Some(format!(
            "{total} 个匹配，显示第 {}–{} 个",
            off + 1,
            off + shown
        ))
    };
    if let Some(status) = status {
        frame.label(
            Rect::new(r.x + 12.0, r.bottom() - 28.0, r.w - 24.0, 20.0),
            state.panel_paint_z + 2,
            status,
            11.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }

    for (j, &entry) in state.item_hits.iter().skip(off).take(VIS).enumerate() {
        let Some(it) = product::items_catalog::get(entry) else {
            continue;
        };
        let hid = HitId(phit::ITEM_RESULT.0 + j as u32);
        let yr = r.y + 100.0 + j as f32 * ROW_H;
        let row_r = Rect::new(r.x + 12.0, yr, r.w - 24.0, ROW_H - 4.0);
        let hover = state.hover == Some(hid);
        let border = if hover {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(row_r, state.panel_paint_z + 4, tokens::SLOT, border);
        let ir = Rect::new(
            row_r.x + ICON_PAD,
            row_r.y + (row_r.h - ICON) * 0.5,
            ICON,
            ICON,
        );
        frame.border_box(ir, state.panel_paint_z + 5, tokens::SLOT, tokens::BORDER);
        let icon = if it.icon.is_empty() {
            "INV_Misc_QuestionMark"
        } else {
            it.icon.as_str()
        };
        frame.quads.push(crate::quad::Quad {
            rect: ir.inset(1.0),
            z: state.panel_paint_z + 6,
            color: [1.0, 1.0, 1.0, 0.85],
            texture: Some(tokens::icon(icon)),
            uv: Some(tokens::ICON_CROP),
            text: None,
            corners: None,
            });
        let star = if state.item_fav.contains(&entry) {
            "★ "
        } else {
            ""
        };
        let text_x = ir.right() + TEXT_GAP;
        frame.label(
            Rect::new(text_x, row_r.y, (row_r.right() - text_x - 64.0).max(40.0), row_r.h),
            state.panel_paint_z + 5,
            format!("{star}{}", it.label()),
            12.0,
            tokens::quality_text(it.quality),
            Align::Left,
        );
        frame.label(
            Rect::new(row_r.right() - 64.0, row_r.y, 58.0, row_r.h),
            state.panel_paint_z + 5,
            format!("{}", it.entry),
            11.0,
            tokens::TEXT_DIM,
            Align::Right,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: row_r,
            z: state.panel_paint_z + 6,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_item_filter(
    frame: &mut Frame,
    state: &UiState,
    snap: &Snapshot,
    rect: Rect,
    hid: HitId,
    menu: ItemFilterMenu,
    options: &[product::FilterOption],
    selected: Option<u8>,
    enabled: bool,
) {
    let open = state.item_filter_menu == Some(menu);
    let hover = state.hovering(hid, rect);
    frame.backdrop(
        rect.inset(tokens::UF_BORDER),
        state.panel_paint_z + 4,
        tokens::SLOT,
        if open || hover {
            tokens::HOVER
        } else {
            tokens::BORDER
        },
        tokens::UF_BORDER,
    );
    let label = options
        .iter()
        .find(|o| o.id == selected)
        .or_else(|| options.first())
        .map_or("", |o| o.label);
    frame.label(
        Rect::new(rect.x + 6.0, rect.y, rect.w - 24.0, rect.h),
        state.panel_paint_z + 6,
        label,
        11.0,
        if enabled {
            tokens::TEXT
        } else {
            tokens::TEXT_DIM
        },
        Align::Left,
    );
    frame.label(
        Rect::new(rect.right() - 17.0, rect.y, 12.0, rect.h),
        state.panel_paint_z + 6,
        if open { "▴" } else { "▾" },
        10.0,
        tokens::TEXT_DIM,
        Align::Center,
    );
    frame.hits.push(crate::quad::Hit {
        id: hid,
        rect,
        z: state.panel_paint_z + 7,
    });

    if open {
        paint_item_filter_popup(frame, state, snap, rect, options, selected);
    }
}

fn paint_item_filter_popup(
    frame: &mut Frame,
    state: &UiState,
    snap: &Snapshot,
    anchor: Rect,
    options: &[product::FilterOption],
    selected: Option<u8>,
) {
    const ROW_H: f32 = 22.0;
    const PAD: f32 = 4.0;
    let w = anchor.w.max(128.0);
    let h = PAD * 2.0 + options.len() as f32 * ROW_H;
    let x = anchor.x.clamp(4.0, (snap.screen_w - w - 4.0).max(4.0));
    let mut y = anchor.bottom() + 4.0;
    if y + h > snap.screen_h - 4.0 {
        y = (anchor.y - h - 4.0).max(4.0);
    }
    let popup = Rect::new(x, y, w, h);
    let z = crate::state::Z_POPUP;
    frame.backdrop_shadow(popup, z, tokens::UF_BORDER);
    frame.backdrop(
        popup,
        z + 1,
        tokens::PANEL,
        tokens::BORDER,
        tokens::UF_BORDER,
    );
    for (i, option) in options.iter().enumerate() {
        let row = Rect::new(x + PAD, y + PAD + i as f32 * ROW_H, w - PAD * 2.0, ROW_H);
        let hid = HitId(phit::ITEM_FILTER_OPTION.0 + i as u32);
        let hover = state.hovering(hid, row);
        frame.button(hid, row, z + 3, option.label, hover || option.id == selected);
    }
}

fn paint_companions(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    const VIS: usize = 24;
    let mount = state.companion_mounts;
    let list: Vec<_> = product::COMPANIONS
        .iter()
        .enumerate()
        .filter(|(_, c)| c.mount == mount)
        .filter(|(_, c)| snap.companion_known.contains(&c.spell_id))
        .collect();
    let total = list.len().max(1);
    let off = state
        .list_offset("companions")
        .min(crate::input::page_max_offset(list.len(), VIS));
    if state.list_offset("companions") != off {
        state.set_list_offset("companions", off);
    }
    let r = shell(
        frame,
        state,
        snap,
        "companions",
        "宠物与坐骑",
        crate::chrome::width::L,
        420.0,
    );

    const COMP_TAB_H: f32 = 24.0;
    let tab_y = crate::chrome::after_title(r);
    let cx0 = crate::chrome::content_x(r);
    let pet_tab = Rect::new(cx0, tab_y, 80.0, COMP_TAB_H);
    let mount_tab = Rect::new(cx0 + 84.0, tab_y, 80.0, COMP_TAB_H);
    frame.button(
        id::COMP_TAB_PET,
        pet_tab,
        state.panel_paint_z + 4,
        "宠物",
        !mount || state.hover == Some(id::COMP_TAB_PET),
    );
    frame.button(
        id::COMP_TAB_MOUNT,
        mount_tab,
        state.panel_paint_z + 4,
        "坐骑",
        mount || state.hover == Some(id::COMP_TAB_MOUNT),
    );
    pager(frame, state, r);

    let body_y = tab_y + COMP_TAB_H + crate::chrome::PAD;
    if list.is_empty() {
        frame.label(
            Rect::new(cx0, body_y, crate::chrome::content_w(r), 24.0),
            state.panel_paint_z + 4,
            "（还没有学会的）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }

    // Spread across the panel so long mount names (≤10 CJK) stay one line. Label height
    // must equal the font size — a taller box lets the host wrap the last glyph onto a
    // second row (see paint_hover_tooltip).
    let cols = 4usize;
    let cell = 52.0;
    let name_size = 9.0;
    let pitch = crate::chrome::content_w(r) / cols as f32;
    let row_pitch = cell + 4.0 + name_size + 6.0;
    let label_w = (pitch - 4.0).max(cell);
    for (j, (idx, c)) in list.iter().skip(off).take(VIS).enumerate() {
        let col = j % cols;
        let row = j / cols;
        let cx = cx0 + col as f32 * pitch + pitch * 0.5;
        let cr = Rect::new(
            cx - cell * 0.5,
            body_y + row as f32 * row_pitch,
            cell,
            cell,
        );
        let hid = HitId(phit::COMP.0 + *idx as u32);
        let border = if state.hover == Some(hid) {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(cr, state.panel_paint_z + 4, tokens::SLOT, border);
        frame.quads.push(crate::quad::Quad {
            rect: cr.inset(2.0),
            z: state.panel_paint_z + 5,
            color: [1.0, 1.0, 1.0, 1.0],
            texture: Some(tokens::icon(c.icon)),
            uv: Some(tokens::ICON_CROP),
            text: None,
            corners: None,
            });
        frame.label(
            Rect::new(cx - label_w * 0.5, cr.bottom() + 2.0, label_w, name_size),
            state.panel_paint_z + 6,
            c.zh.to_string(),
            name_size,
            tokens::TEXT_DIM,
            Align::Center,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: cr,
            z: state.panel_paint_z + 7,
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

fn ach_crit_counter(snap: &Snapshot, crit_id: u32) -> u32 {
    snap.achievements
        .progress
        .iter()
        .find(|(id, _)| *id == crit_id)
        .map(|(_, cur)| *cur)
        .unwrap_or(0)
}

fn ach_crit_done(snap: &Snapshot, ach_id: u32, c: &product::AchCrit) -> bool {
    if snap.achievements.earned.contains(&ach_id) {
        return true;
    }
    ach_crit_counter(snap, c.id) >= c.value
}

pub(crate) fn ach_done_total(snap: &Snapshot, a: &product::AchRow) -> (u32, u32) {
    let total = a.criteria.len() as u32;
    if total == 0 {
        let earned = snap.achievements.earned.contains(&a.id);
        return (u32::from(earned), 1);
    }
    if snap.achievements.earned.contains(&a.id) {
        return (total, total);
    }
    let done = a
        .criteria
        .iter()
        .filter(|c| ach_crit_done(snap, a.id, c))
        .count() as u32;
    (done, total)
}

/// Visible achievement cells in a category page (2×6).
pub const ACH_LIST_VISIBLE: usize = 12;

/// Hover tip for an achievement (name, points, description, criteria).
pub(crate) fn achievement_hover_tip(snap: &Snapshot, ach_id: u32) -> Option<String> {
    let a = product::ACH_ROWS.iter().find(|row| row.id == ach_id)?;
    let earned = snap.achievements.earned.contains(&a.id);
    let mut lines = Vec::new();
    if earned {
        lines.push(format!("|cffffd100{} ✓", a.zh));
    } else {
        lines.push(a.zh.to_string());
    }
    lines.push(format!("|cffb0b0b0{}点", a.points));
    if !a.dzh.is_empty() {
        lines.push(a.dzh.to_string());
    }
    const MAX_CRIT: usize = 14;
    for c in a.criteria.iter().take(MAX_CRIT) {
        let done = ach_crit_done(snap, a.id, c);
        let cur = if earned {
            c.value
        } else {
            ach_crit_counter(snap, c.id).min(c.value)
        };
        let mark = if done { "✓" } else { "·" };
        let prefix = if done { "|cff20ff20" } else { "|cffb0b0b0" };
        let body = if c.value > 1 {
            format!("{mark} {} ({cur}/{})", c.zh, c.value)
        } else {
            format!("{mark} {}", c.zh)
        };
        lines.push(format!("{prefix}{body}"));
    }
    if a.criteria.len() > MAX_CRIT {
        lines.push(format!(
            "|cffb0b0b0…另有 {} 项条件",
            a.criteria.len() - MAX_CRIT
        ));
    }
    Some(lines.join("\n"))
}

fn paint_achievements(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    const RAIL_W: f32 = 118.0;
    const COLS: usize = 2;
    const ROW_H: f32 = crate::chrome::list_row::H;
    const ICON: f32 = crate::chrome::list_row::ICON;
    const ICON_PAD: f32 = crate::chrome::list_row::ICON_PAD;
    const TEXT_GAP: f32 = crate::chrome::list_row::TEXT_GAP;
    const PANEL_H: f32 = 560.0;
    const VIS: usize = ACH_LIST_VISIBLE;

    let r = shell(
        frame,
        state,
        snap,
        "achievements",
        "成就",
        crate::chrome::width::fit(680.0),
        PANEL_H,
    );
    let z = state.panel_paint_z;

    // Body starts a full band gap under the title strip (same as skills / options /
    // dungeon-map), so the top inset matches the side / bottom PAD.
    let after = r.y + crate::chrome::TITLE_H + crate::chrome::BAND_GAP;
    let tool_h = if state.ach_cat == 0 {
        0.0
    } else {
        crate::chrome::TOOL_H
    };
    let body_y = if tool_h > 0.0 {
        after + tool_h + crate::chrome::PAD
    } else {
        after
    };
    let body_h = (r.bottom() - crate::chrome::PAD - body_y).max(40.0);

    // Left category rail.
    let rail_x = crate::chrome::content_x(r);
    let rail = Rect::new(rail_x, body_y, RAIL_W, body_h);
    frame.border_box(rail, z + 3, tokens::SLOT, tokens::BORDER);
    let cat_h = 28.0;
    for (i, cat) in product::ACH_CATS.iter().enumerate() {
        let tr = Rect::new(
            rail.x + 4.0,
            rail.y + 6.0 + i as f32 * (cat_h + 4.0),
            rail.w - 8.0,
            cat_h,
        );
        let hid = HitId(phit::ACH_CAT_BASE.0 + i as u32);
        frame.button(
            hid,
            tr,
            z + 4,
            cat.zh,
            state.ach_cat == cat.id || state.hover == Some(hid),
        );
    }

    let main_x = rail.right() + 8.0;
    let main_w = (r.right() - crate::chrome::PAD - main_x).max(80.0);
    let main = Rect::new(main_x, body_y, main_w, body_h);

    if state.ach_cat == 0 {
        paint_ach_overview(frame, state, snap, main, z);
        return;
    }

    crate::chrome::paint_content_pager(frame, state, r, after, tool_h, z + 4);

    let rows: Vec<_> = product::ACH_ROWS
        .iter()
        .filter(|a| ach_matches_cat(a.category, state.ach_cat))
        .collect();
    let total = rows.len();
    let off = state
        .list_offset("achievements")
        .min(crate::input::page_max_offset(total, VIS));
    if state.list_offset("achievements") != off {
        state.set_list_offset("achievements", off);
    }

    let col_gap = 6.0;
    let col_w = ((main.w - col_gap) / COLS as f32).max(40.0);

    for (j, a) in rows.iter().skip(off).take(VIS).enumerate() {
        let c = j % COLS;
        let row_i = j / COLS;
        let yr = main.y + row_i as f32 * ROW_H;
        if yr + ROW_H - 4.0 > main.bottom() {
            break;
        }
        let hr = Rect::new(
            main.x + c as f32 * (col_w + col_gap),
            yr,
            col_w,
            ROW_H - 4.0,
        );
        let hid = HitId(phit::ACH_ROW_BASE.0 + j as u32);
        let earned = snap.achievements.earned.contains(&a.id);
        let hover = state.hover == Some(hid);
        let border = if hover {
            tokens::HOVER
        } else if earned {
            tokens::GOLD
        } else {
            tokens::BORDER
        };
        frame.border_box(hr, z + 4, tokens::SLOT, border);
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: hr,
            z: z + 7,
        });

        let icon_r = Rect::new(
            hr.x + ICON_PAD,
            hr.y + (hr.h - ICON) * 0.5,
            ICON,
            ICON,
        );
        frame.border_box(icon_r, z + 5, tokens::BAR_WELL, tokens::BORDER);
        frame.quads.push(crate::quad::Quad {
            rect: icon_r.inset(2.0),
            z: z + 6,
            color: if earned {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                [0.55, 0.55, 0.55, 1.0]
            },
            texture: Some(tokens::icon(a.icon)),
            uv: Some(tokens::ICON_CROP),
            text: None,
            corners: None,
            });

        let (done, need) = ach_done_total(snap, a);
        let prog = if earned {
            format!("{}点", a.points)
        } else if need > 1 {
            format!("{done}/{need}")
        } else {
            String::new()
        };
        let prog_w = if prog.is_empty() { 0.0 } else { 48.0 };
        let text_x = icon_r.right() + TEXT_GAP;
        let name_w = (hr.right() - text_x - prog_w - 6.0).max(24.0);
        let mark = if earned { "✓ " } else { "" };
        frame.label(
            Rect::new(text_x, hr.y, name_w, hr.h),
            z + 5,
            format!("{mark}{}", a.zh),
            13.0,
            if earned { tokens::GOLD } else { tokens::TEXT },
            Align::Left,
        );
        if !prog.is_empty() {
            frame.label(
                Rect::new(hr.right() - prog_w - 6.0, hr.y, prog_w, hr.h),
                z + 5,
                prog,
                11.0,
                tokens::TEXT_DIM,
                Align::Right,
            );
        }
    }

    if total == 0 {
        frame.label(
            Rect::new(main.x, main.y, main.w, 24.0),
            z + 4,
            "此分类暂无条目".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }
}

fn paint_ach_overview(frame: &mut Frame, state: &UiState, snap: &Snapshot, main: Rect, z: u32) {
    let earned_n = snap.achievements.earned.len() as u32;
    let total_n = product::ACH_ROWS.len() as u32;
    let mut pts = 0u32;
    let mut pts_total = 0u32;
    for a in product::ACH_ROWS {
        pts_total += a.points;
        if snap.achievements.earned.contains(&a.id) {
            pts += a.points;
        }
    }
    let pts_frac = if pts_total == 0 {
        0.0
    } else {
        pts as f32 / pts_total as f32
    };

    // Hero: points + overall completion.
    let hero = Rect::new(main.x, main.y, main.w, 78.0);
    frame.border_box(hero, z + 3, tokens::SLOT, tokens::BORDER);
    frame.fill(
        Rect::new(hero.x + 1.0, hero.y + 1.0, hero.w - 2.0, 22.0),
        z + 4,
        [0.0, 0.0, 0.0, 0.35],
    );
    frame.label(
        Rect::new(hero.x + 12.0, hero.y + 2.0, 120.0, 20.0),
        z + 5,
        "成就点数".to_string(),
        12.0,
        tokens::TITLE,
        Align::Left,
    );
    frame.label(
        Rect::new(hero.right() - 140.0, hero.y + 2.0, 128.0, 20.0),
        z + 5,
        format!("已完成  {earned_n} / {total_n}"),
        11.0,
        tokens::TEXT_DIM,
        Align::Right,
    );
    // Big score left, "/ total" right-aligned in the same band.
    frame.label(
        Rect::new(hero.x + 12.0, hero.y + 26.0, hero.w * 0.62, 28.0),
        z + 5,
        format!("{pts}"),
        26.0,
        tokens::GOLD,
        Align::Left,
    );
    frame.label(
        Rect::new(hero.right() - 140.0, hero.y + 34.0, 128.0, 18.0),
        z + 5,
        format!("/ {pts_total}"),
        13.0,
        tokens::TEXT_DIM,
        Align::Right,
    );
    let bar = Rect::new(hero.x + 12.0, hero.bottom() - 18.0, hero.w - 24.0, 8.0);
    frame.border_box(bar, z + 4, tokens::BAR_WELL, tokens::BORDER);
    if pts_frac > 0.0 {
        frame.fill(
            Rect::new(bar.x, bar.y, (bar.w * pts_frac).clamp(2.0, bar.w), bar.h),
            z + 5,
            tokens::GOLD,
        );
    }

    // Per-category progress.
    let mut y = hero.bottom() + crate::chrome::BAND_GAP;
    frame.label(
        Rect::new(main.x + 4.0, y, main.w - 8.0, 16.0),
        z + 4,
        "分类进度".to_string(),
        12.0,
        tokens::TITLE,
        Align::Left,
    );
    y += 20.0;
    let row_h = 26.0;
    for cat in product::ACH_CATS.iter().filter(|c| c.id != 0) {
        let mut cat_earned = 0u32;
        let mut cat_total = 0u32;
        for a in product::ACH_ROWS
            .iter()
            .filter(|a| ach_matches_cat(a.category, cat.id))
        {
            cat_total += 1;
            if snap.achievements.earned.contains(&a.id) {
                cat_earned += 1;
            }
        }
        if cat_total == 0 {
            continue;
        }
        let frac = cat_earned as f32 / cat_total as f32;
        let pct = (frac * 100.0).round() as u32;
        let row = Rect::new(main.x, y, main.w, row_h - 4.0);
        frame.border_box(row, z + 3, [0.03, 0.08, 0.08, 0.7], tokens::BORDER);
        frame.label(
            Rect::new(row.x + 8.0, row.y, 108.0, row.h),
            z + 4,
            cat.zh.to_string(),
            12.0,
            tokens::TEXT,
            Align::Left,
        );
        let well = Rect::new(
            row.x + 118.0,
            row.y + (row.h - 10.0) * 0.5,
            (row.w - 200.0).max(40.0),
            10.0,
        );
        frame.border_box(well, z + 4, tokens::BAR_WELL, tokens::BORDER);
        if frac > 0.0 {
            let fill_c = if frac >= 1.0 {
                tokens::GOLD
            } else {
                tokens::HEALTH
            };
            frame.fill(
                Rect::new(well.x, well.y, (well.w * frac).clamp(2.0, well.w), well.h),
                z + 5,
                fill_c,
            );
        }
        frame.label(
            Rect::new(well.right() + 8.0, row.y, 66.0, row.h),
            z + 4,
            format!("{cat_earned}/{cat_total}  {pct}%"),
            11.0,
            if frac >= 1.0 {
                tokens::GOLD
            } else {
                tokens::TEXT_DIM
            },
            Align::Left,
        );
        y += row_h;
    }

    // In-progress snapshot (incomplete with any criterion progress).
    y += 8.0;
    frame.label(
        Rect::new(main.x + 4.0, y, main.w - 8.0, 16.0),
        z + 4,
        "进行中".to_string(),
        12.0,
        tokens::TITLE,
        Align::Left,
    );
    y += 20.0;
    let in_prog = ach_overview_in_progress(snap);
    if in_prog.is_empty() {
        frame.label(
            Rect::new(main.x + 4.0, y, main.w - 8.0, 18.0),
            z + 4,
            "（暂无进行中的成就）".to_string(),
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        let _ = state;
        return;
    }

    const ICON: f32 = crate::chrome::list_row::ICON;
    const ICON_PAD: f32 = crate::chrome::list_row::ICON_PAD;
    const TEXT_GAP: f32 = crate::chrome::list_row::TEXT_GAP;
    for (j, (a, d, t)) in in_prog.into_iter().enumerate() {
        let card_h = crate::chrome::list_row::H;
        if y + card_h > main.bottom() {
            break;
        }
        let hr = Rect::new(main.x, y, main.w, card_h - 4.0);
        let hid = HitId(phit::ACH_ROW_BASE.0 + j as u32);
        let hover = state.hover == Some(hid);
        frame.border_box(
            hr,
            z + 3,
            tokens::SLOT,
            if hover { tokens::HOVER } else { tokens::BORDER },
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: hr,
            z: z + 7,
        });

        let icon_r = Rect::new(
            hr.x + ICON_PAD,
            hr.y + (hr.h - ICON) * 0.5,
            ICON,
            ICON,
        );
        frame.border_box(icon_r, z + 4, tokens::BAR_WELL, tokens::BORDER);
        frame.quads.push(crate::quad::Quad {
            rect: icon_r.inset(1.0),
            z: z + 5,
            color: [0.85, 0.85, 0.85, 1.0],
            texture: Some(tokens::icon(a.icon)),
            uv: Some(tokens::ICON_CROP),
            text: None,
            corners: None,
            });

        let frac = d as f32 / t.max(1) as f32;
        let text_x = icon_r.right() + TEXT_GAP;
        let bar_w = 72.0;
        let count_w = 40.0;
        let name_w = (hr.right() - text_x - bar_w - count_w - 16.0).max(40.0);
        frame.label(
            Rect::new(text_x, hr.y, name_w, hr.h),
            z + 4,
            a.zh.to_string(),
            12.0,
            tokens::TEXT,
            Align::Left,
        );
        let well = Rect::new(
            hr.right() - count_w - 8.0 - bar_w,
            hr.y + (hr.h - 8.0) * 0.5,
            bar_w,
            8.0,
        );
        frame.border_box(well, z + 4, tokens::BAR_WELL, tokens::BORDER);
        if frac > 0.0 {
            frame.fill(
                Rect::new(well.x, well.y, (well.w * frac).clamp(2.0, well.w), well.h),
                z + 5,
                tokens::HEALTH,
            );
        }
        frame.label(
            Rect::new(hr.right() - count_w - 6.0, hr.y, count_w, hr.h),
            z + 4,
            format!("{d}/{t}"),
            11.0,
            tokens::TEXT_DIM,
            Align::Right,
        );
        y += card_h;
    }
    let _ = state;
}

/// In-progress overview rows in paint order (closest to done first, capped).
pub(crate) fn ach_overview_in_progress<'a>(
    snap: &'a Snapshot,
) -> Vec<(&'a product::AchRow, u32, u32)> {
    let mut in_prog: Vec<(&product::AchRow, u32, u32)> = product::ACH_ROWS
        .iter()
        .filter(|a| !snap.achievements.earned.contains(&a.id))
        .map(|a| {
            let (d, t) = ach_done_total(snap, a);
            (a, d, t)
        })
        .filter(|(_, d, _)| *d > 0)
        .collect();
    in_prog.sort_by(|a, b| {
        let ra = a.1 as f32 / a.2.max(1) as f32;
        let rb = b.1 as f32 / b.2.max(1) as f32;
        rb.partial_cmp(&ra).unwrap_or(std::cmp::Ordering::Equal)
    });
    in_prog.into_iter().take(8).collect()
}

fn pager(frame: &mut Frame, state: &UiState, r: Rect) {
    crate::chrome::paint_title_pager(frame, state, r, state.panel_paint_z + 3);
}

/// Compact toolbar checkbox: dark well + geometry tick (font ✓ often missing).
fn paint_filter_check(
    frame: &mut Frame,
    state: &UiState,
    rect: Rect,
    hid: HitId,
    label: &str,
    on: bool,
) {
    let hover = state.hover == Some(hid);
    let box_r = Rect::new(
        rect.x + 2.0,
        rect.y + (rect.h - 14.0) * 0.5,
        14.0,
        14.0,
    );
    let rim = if on || hover {
        tokens::STAT_BUFF
    } else {
        tokens::BORDER
    };
    frame.border_box(box_r, state.panel_paint_z + 5, tokens::BAR_WELL, rim);
    if on {
        paint_filter_tick(frame, box_r, state.panel_paint_z + 7, tokens::STAT_BUFF);
    }
    frame.label(
        Rect::new(box_r.right() + 6.0, rect.y, rect.right() - box_r.right() - 6.0, rect.h),
        state.panel_paint_z + 5,
        label,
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

fn paint_filter_tick(frame: &mut Frame, box_r: Rect, z: u32, color: [f32; 4]) {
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
