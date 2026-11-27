//! World interaction panels: spellbook, character, talents, map, options, loot, merchant, trainer, gossip.

use crate::product::hit as phit;
use crate::quad::{Align, Frame, HitId, Rect};
use crate::snapshot::{CraftRow, ItemRow, Snapshot};
use crate::state::{id, UiState};
use crate::tokens;

const Z: u32 = 250;

pub fn paint(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    if !state.map_open {
        state.map_canvas_rect = None;
    }
    if state.spellbook_open {
        paint_spellbook(frame, state, snap);
    }
    if state.character_open {
        paint_character(frame, state, snap);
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
        item_list(frame, state, snap, "拾取", &snap.loot, id::LOOT_BASE);
    }
    if state.merchant_open {
        item_list(frame, state, snap, "商人", &snap.merchant, id::MERCHANT_BASE);
    }
    if state.trainer_open {
        item_list(frame, state, snap, "训练师", &snap.trainer, id::TRAINER_BASE);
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
    let tip = state.hover_tip.as_ref().or(snap.tooltip.as_ref());
    if let Some(tip) = tip {
        let lines: Vec<&str> = tip.lines().filter(|l| !l.is_empty()).collect();
        let line_h = 14.0;
        let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(8);
        let w = (longest as f32 * 8.0 + 28.0).clamp(180.0, 440.0);
        let h = (lines.len().max(1) as f32 * line_h + 16.0).min(280.0);
        let r = Rect::new(snap.screen_w * 0.5 - w * 0.5, 56.0, w, h);
        frame.border_box(r, 400, tokens::PANEL, tokens::HOVER);
        for (i, line) in lines.iter().take(18).enumerate() {
            frame.label(
                Rect::new(r.x + 10.0, r.y + 8.0 + i as f32 * line_h, r.w - 20.0, line_h),
                402,
                (*line).to_string(),
                12.0,
                if i == 0 { tokens::HOVER } else { tokens::TEXT },
                Align::Left,
            );
        }
    }
}

fn panel_shell_size(
    frame: &mut Frame,
    state: &UiState,
    snap: &Snapshot,
    title: &str,
    w: f32,
    h: f32,
) -> Rect {
    let r = Rect::new((snap.screen_w - w) * 0.5, (snap.screen_h - h) * 0.28, w, h);
    frame.border_box(r, Z, tokens::PANEL, tokens::BORDER);
    frame.fill(
        Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, 28.0),
        Z + 1,
        [0.0, 0.0, 0.0, 0.45],
    );
    frame.label(
        Rect::new(r.x + 12.0, r.y + 6.0, r.w - 48.0, 20.0),
        Z + 2,
        title,
        14.0,
        tokens::TEXT,
        Align::Left,
    );
    frame.button(
        id::PANEL_CLOSE,
        Rect::new(r.right() - 28.0, r.y + 5.0, 22.0, 20.0),
        Z + 3,
        "×",
        state.hover == Some(id::PANEL_CLOSE),
    );
    r
}

fn paint_bank(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let cols = 8usize;
    let rows = (snap.bank.len() + cols - 1) / cols;
    let r = panel_shell_size(
        frame,
        state,
        snap,
        "银行",
        8.0 + cols as f32 * 40.0 + 16.0,
        48.0 + rows as f32 * 40.0 + 16.0,
    );
    frame.button(
        id::BANK_SORT,
        Rect::new(r.right() - 76.0, r.y + 4.0, 44.0, 20.0),
        Z + 3,
        "整理",
        state.hover == Some(id::BANK_SORT),
    );
    if snap.bank.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 24.0),
            Z + 4,
            "银行没有物品。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }
    for (i, slot) in snap.bank.iter().enumerate() {
        let c = i % cols;
        let row = i / cols;
        let sr = Rect::new(
            r.x + 12.0 + c as f32 * 40.0,
            r.y + 40.0 + row as f32 * 40.0,
            36.0,
            36.0,
        );
        let hid = HitId(id::BANK_BASE.0 + i as u32);
        frame.border_box(
            sr,
            Z + 4,
            tokens::SLOT,
            if state.hover == Some(hid) {
                tokens::HOVER
            } else {
                tokens::BORDER
            },
        );
        if let Some(icon) = &slot.icon {
            frame.quads.push(crate::quad::Quad {
                rect: sr.inset(2.0),
                z: Z + 5,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(icon.clone()),
                text: None,
            });
        }
        if slot.count > 1 {
            frame.label(
                sr.inset(2.0),
                Z + 6,
                format!("{}", slot.count),
                10.0,
                tokens::TEXT,
                Align::Right,
            );
        }
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: sr,
            z: Z + 7,
        });
    }
}

fn paint_craft(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    const VIS: usize = 12;
    let title = if snap.craft_title.is_empty() {
        "专业"
    } else {
        &snap.craft_title
    };
    let r = panel_shell_size(frame, state, snap, title, 420.0, 520.0);
    let total = snap.craft.len();
    let off = state.list_offset.min(total.saturating_sub(VIS));
    if total == 0 {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 40.0),
            Z + 4,
            "打开专业技能后配方会出现在这里。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }
    list_pager(frame, state, r);
    for (j, row) in snap.craft.iter().skip(off).take(VIS).enumerate() {
        paint_craft_row(frame, state, r, j, row);
    }
}

fn paint_craft_row(frame: &mut Frame, state: &UiState, panel: Rect, j: usize, row: &CraftRow) {
    let row_h = 44.0;
    let yr = panel.y + 40.0 + j as f32 * row_h;
    let rr = Rect::new(panel.x + 12.0, yr, panel.w - 24.0, row_h - 4.0);
    let hid = HitId(id::CRAFT_BASE.0 + j as u32);
    let all_hid = HitId(id::CRAFT_ALL_BASE.0 + j as u32);
    let dim = if row.available { 1.0 } else { 0.45 };
    frame.border_box(rr, Z + 4, tokens::SLOT, tokens::BORDER);
    if let Some(icon) = &row.icon {
        frame.quads.push(crate::quad::Quad {
            rect: Rect::new(rr.x + 2.0, rr.y + 2.0, 20.0, 20.0),
            z: Z + 5,
            color: [1.0, 1.0, 1.0, dim],
            texture: Some(icon.clone()),
            text: None,
        });
    }
    frame.label(
        Rect::new(rr.x + 28.0, rr.y + 2.0, rr.w - 200.0, 16.0),
        Z + 5,
        row.name.clone(),
        12.0,
        if row.available {
            tokens::TEXT
        } else {
            tokens::TEXT_DIM
        },
        Align::Left,
    );
    if !row.reagents.is_empty() {
        frame.label(
            Rect::new(rr.x + 28.0, rr.y + 18.0, rr.w - 200.0, 14.0),
            Z + 5,
            row.reagents.clone(),
            10.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }
    let btn1 = Rect::new(rr.right() - 156.0, rr.y + 10.0, 72.0, 22.0);
    let btn_all = Rect::new(rr.right() - 78.0, rr.y + 10.0, 72.0, 22.0);
    frame.button(hid, btn1, Z + 6, "制造×1", state.hover == Some(hid));
    frame.button(all_hid, btn_all, Z + 6, "全部制造", state.hover == Some(all_hid));
}

fn paint_character(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let r = panel_shell_size(frame, state, snap, "角色", 520.0, 420.0);
    frame.button(
        id::CHAR_TAB_CHAR,
        Rect::new(r.x + 12.0, r.y + 32.0, 72.0, 24.0),
        Z + 4,
        "角色",
        state.char_tab == 0 || state.hover == Some(id::CHAR_TAB_CHAR),
    );
    frame.button(
        id::CHAR_TAB_SKILLS,
        Rect::new(r.x + 88.0, r.y + 32.0, 72.0, 24.0),
        Z + 4,
        "技能",
        state.char_tab == 1 || state.hover == Some(id::CHAR_TAB_SKILLS),
    );
    if state.char_tab == 1 {
        paint_character_skills(frame, state, snap, r);
        return;
    }
    frame.label(
        Rect::new(r.x + 16.0, r.y + 36.0, 280.0, 20.0),
        Z + 4,
        format!("{}  等级 {}", snap.player.name, snap.player.level),
        14.0,
        tokens::TEXT,
        Align::Left,
    );
    frame.label(
        Rect::new(r.x + 16.0, r.y + 56.0, 280.0, 16.0),
        Z + 4,
        format!(
            "生命 {:.0}/{:.0} · 资源 {:.0}/{:.0} · {}g{}s{}c",
            snap.player.health,
            snap.player.health_max,
            snap.player.power,
            snap.player.power_max,
            snap.gold / 10000,
            (snap.gold / 100) % 100,
            snap.gold % 100
        ),
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );

    // Left / right column paperdoll (classic layout simplified).
    let left = [0usize, 1, 2, 4, 5, 6, 7, 8, 9];
    let right = [14usize, 3, 18, 15, 16, 17, 10, 11, 12, 13];
    let slot_sz = 30.0;
    for (col, indices) in [(0.0_f32, &left[..]), (1.0, &right[..])] {
        for (row, &si) in indices.iter().enumerate() {
            let Some(eq) = snap.equipment.get(si) else {
                continue;
            };
            let x = r.x + 16.0 + col * 200.0;
            let y = r.y + 84.0 + row as f32 * (slot_sz + 4.0);
            let sr = Rect::new(x, y, slot_sz, slot_sz);
            let hid = HitId(id::EQUIP_BASE.0 + si as u32);
            let hov = state.hover == Some(hid);
            frame.border_box(
                sr,
                Z + 4,
                tokens::SLOT,
                if hov { tokens::HOVER } else { tokens::BORDER },
            );
            if let Some(icon) = &eq.icon {
                frame.quads.push(crate::quad::Quad {
                    rect: sr.inset(2.0),
                    z: Z + 5,
                    color: [1.0, 1.0, 1.0, 1.0],
                    texture: Some(icon.clone()),
                    text: None,
                });
            } else {
                frame.label(sr, Z + 5, eq.label, 9.0, tokens::TEXT_DIM, Align::Center);
            }
            if eq.empty {
                frame.label(
                    Rect::new(x + slot_sz + 4.0, y + slot_sz * 0.5 - 6.0, 150.0, 14.0),
                    Z + 5,
                    eq.label.to_string(),
                    9.0,
                    tokens::TEXT_DIM,
                    Align::Left,
                );
            }
            if !eq.empty {
                frame.label(
                    Rect::new(x + slot_sz + 4.0, y, 150.0, slot_sz),
                    Z + 5,
                    eq.name.clone(),
                    11.0,
                    quality_color(eq.quality),
                    Align::Left,
                );
            }
            frame.hits.push(crate::quad::Hit {
                id: hid,
                rect: sr,
                z: Z + 8,
            });
        }
    }

    let st = &snap.char_stats;
    let stats = [
        ("力量", st.strength),
        ("敏捷", st.agility),
        ("耐力", st.stamina),
        ("智力", st.intellect),
        ("精神", st.spirit),
        ("护甲", st.armor),
    ];
    let sx = r.x + 360.0;
    frame.label(
        Rect::new(sx, r.y + 84.0, 140.0, 18.0),
        Z + 4,
        "属性",
        13.0,
        tokens::TEXT,
        Align::Left,
    );
    for (i, (name, val)) in stats.iter().enumerate() {
        frame.label(
            Rect::new(sx, r.y + 108.0 + i as f32 * 22.0, 140.0, 20.0),
            Z + 4,
            format!("{name}  {val}"),
            13.0,
            tokens::TEXT,
            Align::Left,
        );
    }
}

fn paint_character_skills(frame: &mut Frame, state: &UiState, snap: &Snapshot, r: Rect) {
    const ROW_H: f32 = 22.0;
    const VIS: usize = 14;
    frame.button(
        id::SKILLS_PREV,
        Rect::new(r.right() - 84.0, r.y + 58.0, 26.0, 20.0),
        Z + 4,
        "‹",
        state.hover == Some(id::SKILLS_PREV),
    );
    frame.button(
        id::SKILLS_NEXT,
        Rect::new(r.right() - 56.0, r.y + 58.0, 26.0, 20.0),
        Z + 4,
        "›",
        state.hover == Some(id::SKILLS_NEXT),
    );
    if snap.skills.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 88.0, r.w - 32.0, 24.0),
            Z + 4,
            "（暂无技能数据）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }
    let max_off = snap.skills.len().saturating_sub(VIS);
    let off = state.skills_offset.min(max_off);
    let mut y = r.y + 84.0;
    let mut last_cat = String::new();
    for sk in snap.skills.iter().skip(off).take(VIS) {
        if sk.category != last_cat {
            last_cat = sk.category.clone();
            frame.label(
                Rect::new(r.x + 16.0, y, r.w - 32.0, 18.0),
                Z + 4,
                last_cat.clone(),
                12.0,
                tokens::HOVER,
                Align::Left,
            );
            y += ROW_H;
        }
        let bar_w = r.w - 200.0;
        let frac = if sk.max > 0 {
            sk.value as f32 / sk.max as f32
        } else {
            0.0
        };
        frame.label(
            Rect::new(r.x + 20.0, y, 120.0, 18.0),
            Z + 4,
            sk.name.clone(),
            11.0,
            tokens::TEXT,
            Align::Left,
        );
        let br = Rect::new(r.x + 140.0, y + 4.0, bar_w, 10.0);
        frame.bar(br, Z + 4, frac.clamp(0.0, 1.0), tokens::XP);
        frame.label(
            Rect::new(br.right() + 8.0, y, 60.0, 18.0),
            Z + 4,
            format!("{}/{}", sk.value, sk.max),
            11.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        y += ROW_H;
    }
}

fn paint_inspect(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let Some(ins) = snap.inspect.as_ref() else {
        let r = panel_shell_size(frame, state, snap, "观察", 400.0, 200.0);
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 24.0),
            Z + 4,
            "（暂无目标装备）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    };
    let r = panel_shell_size(frame, state, snap, "观察", 480.0, 420.0);
    frame.label(
        Rect::new(r.x + 16.0, r.y + 36.0, r.w - 32.0, 20.0),
        Z + 4,
        format!("{}  等级 {}  {}", ins.name, ins.level, ins.class_name),
        14.0,
        tokens::TEXT,
        Align::Left,
    );
    let left = [0usize, 1, 2, 4, 5, 6, 7, 8, 9];
    let right = [14usize, 3, 18, 15, 16, 17, 10, 11, 12, 13];
    let slot_sz = 30.0;
    for (col, indices) in [(0.0_f32, &left[..]), (1.0, &right[..])] {
        for (row, &si) in indices.iter().enumerate() {
            let Some(eq) = ins.equipment.get(si) else {
                continue;
            };
            let x = r.x + 16.0 + col * 200.0;
            let y = r.y + 64.0 + row as f32 * (slot_sz + 4.0);
            let sr = Rect::new(x, y, slot_sz, slot_sz);
            frame.border_box(sr, Z + 4, tokens::SLOT, tokens::BORDER);
            if let Some(icon) = &eq.icon {
                frame.quads.push(crate::quad::Quad {
                    rect: sr.inset(2.0),
                    z: Z + 5,
                    color: [1.0, 1.0, 1.0, 1.0],
                    texture: Some(icon.clone()),
                    text: None,
                });
            } else if eq.empty {
                frame.label(sr, Z + 5, eq.label, 9.0, tokens::TEXT_DIM, Align::Center);
            }
            if !eq.empty {
                frame.label(
                    Rect::new(x + slot_sz + 4.0, y, 170.0, slot_sz),
                    Z + 5,
                    eq.name.clone(),
                    11.0,
                    quality_color(eq.quality),
                    Align::Left,
                );
            }
        }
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
        _ => tokens::TEXT,
    }
}

fn paint_talents(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let r = panel_shell_size(frame, state, snap, "天赋", 520.0, 420.0);
    frame.label(
        Rect::new(r.x + 12.0, r.y + 6.0, 200.0, 20.0),
        Z + 2,
        format!("未用点数 {}", snap.talent_points),
        12.0,
        tokens::HOVER,
        Align::Left,
    );

    if snap.talent_tabs.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 24.0),
            Z + 4,
            "（暂无天赋数据）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }

    let tab = state.talent_tab.min(snap.talent_tabs.len().saturating_sub(1));
    let tab_w = ((r.w - 24.0) / snap.talent_tabs.len().max(1) as f32).min(140.0);
    for (i, t) in snap.talent_tabs.iter().enumerate() {
        let hid = HitId(id::TALENT_TAB_BASE.0 + i as u32);
        let tr = Rect::new(r.x + 12.0 + i as f32 * (tab_w + 4.0), r.y + 36.0, tab_w, 28.0);
        let border = if i == tab || state.hover == Some(hid) {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(tr, Z + 4, tokens::SLOT, border);
        if let Some(icon) = &t.icon {
            frame.quads.push(crate::quad::Quad {
                rect: Rect::new(tr.x + 4.0, tr.y + 4.0, 20.0, 20.0),
                z: Z + 5,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                text: None,
            });
        }
        frame.label(
            Rect::new(tr.x + 28.0, tr.y, tr.w - 32.0, tr.h),
            Z + 5,
            format!("{} ({})", t.name, t.spent),
            11.0,
            tokens::TEXT,
            Align::Left,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: tr,
            z: Z + 6,
        });
    }

    // Nodes for selected tab only (host filters talent_nodes to that tab).
    let cell = 48.0;
    let gap = 6.0;
    let grid_x = r.x + 24.0;
    let grid_y = r.y + 78.0;
    for (i, n) in snap.talent_nodes.iter().enumerate() {
        let x = grid_x + (n.column.saturating_sub(1) as f32) * (cell + gap);
        let y = grid_y + (n.tier.saturating_sub(1) as f32) * (cell + gap);
        if n.rank > 0 && n.tier > 1 {
            let cx = x + cell * 0.5;
            let y_top = grid_y + (n.tier.saturating_sub(2) as f32) * (cell + gap) + cell;
            frame.fill(
                Rect::new(cx - 1.0, y_top, 2.0, (y - y_top).max(0.0)),
                Z + 7,
                [0.45, 0.45, 0.45, 0.35],
            );
        }
        let nr = Rect::new(x, y, cell, cell);
        let hid = HitId(id::TALENT_NODE_BASE.0 + i as u32);
        let border = if n.learnable || state.hover == Some(hid) {
            tokens::HOVER
        } else if n.rank > 0 {
            [0.3, 0.7, 0.3, 1.0]
        } else {
            tokens::BORDER
        };
        frame.border_box_w(nr, Z + 8, tokens::SLOT, border, 2.0);
        if let Some(icon) = &n.icon {
            let dim = if n.rank > 0 || n.learnable { 1.0 } else { 0.45 };
            frame.quads.push(crate::quad::Quad {
                rect: nr.inset(2.0),
                z: Z + 9,
                color: [1.0, 1.0, 1.0, dim],
                texture: Some(tokens::icon(icon)),
                text: None,
            });
        }
        frame.label(
            Rect::new(nr.x, nr.bottom() - 12.0, nr.w - 2.0, 11.0),
            Z + 10,
            format!("{}/{}", n.rank, n.max_rank),
            10.0,
            tokens::TEXT,
            Align::Right,
        );
        if n.learnable || n.rank > 0 {
            frame.hits.push(crate::quad::Hit {
                id: hid,
                rect: nr,
                z: Z + 11,
            });
        }
        if state.hover == Some(hid) {
            let tip = if n.detail.is_empty() {
                format!("{} {}/{}", n.name, n.rank, n.max_rank)
            } else {
                format!("{} {}/{} — {}", n.name, n.rank, n.max_rank, n.detail)
            };
            frame.label(
                Rect::new(r.x + 16.0, r.bottom() - 28.0, r.w - 32.0, 18.0),
                Z + 12,
                tip,
                11.0,
                tokens::HOVER,
                Align::Left,
            );
        }
    }
}

fn paint_map(frame: &mut Frame, state: &mut UiState, snap: &Snapshot) {
    const VIS: usize = 10;
    let r = panel_shell_size(frame, state, snap, "地图", 720.0, 520.0);
    frame.label(
        Rect::new(r.x + 12.0, r.y + 32.0, r.w - 240.0, 18.0),
        Z + 4,
        format!(
            "{} · {:.0},{:.0} · map {}",
            if snap.zone.is_empty() {
                "未知区域"
            } else {
                &snap.zone
            },
            snap.pos_x,
            snap.pos_y,
            snap.map_id
        ),
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    frame.button(
        phit::MAP_HERE,
        Rect::new(r.right() - 228.0, r.y + 30.0, 100.0, 22.0),
        Z + 4,
        "传当前位置",
        state.hover == Some(phit::MAP_HERE),
    );
    frame.button(
        phit::MAP_ZOOM_OUT,
        Rect::new(r.right() - 120.0, r.y + 30.0, 108.0, 22.0),
        Z + 4,
        "大陆总览",
        state.hover == Some(phit::MAP_ZOOM_OUT),
    );

    let mut x = r.x + 12.0;
    for (i, name) in snap.map_continents.iter().enumerate().take(6) {
        let w = 88.0;
        let hid = HitId(phit::MAP_CONT_BASE.0 + i as u32);
        frame.button(
            hid,
            Rect::new(x, r.y + 58.0, w, 22.0),
            Z + 4,
            name,
            state.map_continent == i || state.hover == Some(hid),
        );
        x += w + 4.0;
    }

    let list_w = 168.0;
    let canvas = Rect::new(r.x + 12.0, r.y + 88.0, r.w - list_w - 28.0, r.h - 108.0);
    let list_x = canvas.right() + 8.0;
    state.map_canvas_rect = Some(canvas);

    // 4×3 world-map tiles (classic WorldMapFrame).
    let (file, _rect) = map_art(state, snap);
    frame.border_box(canvas, Z + 3, tokens::SLOT, tokens::BORDER);
    if file.is_empty() {
        frame.label(
            canvas.inset(12.0),
            Z + 4,
            "地图目录尚未就绪（进世界后加载）。",
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    } else {
        let cols = 4.0_f32;
        let rows = 3.0_f32;
        let tw = canvas.w / cols;
        let th = canvas.h / rows;
        for i in 0..12u32 {
            let col = (i % 4) as f32;
            let row = (i / 4) as f32;
            let tr = Rect::new(canvas.x + col * tw, canvas.y + row * th, tw, th);
            let path = format!("Interface\\WorldMap\\{file}\\{file}{}", i + 1);
            frame.quads.push(crate::quad::Quad {
                rect: tr,
                z: Z + 4,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(path),
                text: None,
            });
        }
        // Player pip when on this map.
        if let Some((u, v)) = player_map_uv(state, snap) {
            let pr = Rect::new(
                canvas.x + u * canvas.w - 4.0,
                canvas.y + v * canvas.h - 4.0,
                8.0,
                8.0,
            );
            frame.border_box(pr, Z + 8, [0.2, 0.85, 0.3, 1.0], tokens::BORDER);
        }
        frame.hits.push(crate::quad::Hit {
            id: phit::MAP_CANVAS,
            rect: canvas,
            z: Z + 9,
        });
        let tip = if state.map_zone.is_some() {
            "点地图传送（GM）· 「大陆总览」返回"
        } else {
            "点右侧区域缩放 · 缩放后再点地图精确传送（GM）"
        };
        frame.label(
            Rect::new(canvas.x + 6.0, canvas.bottom() - 18.0, canvas.w - 12.0, 16.0),
            Z + 10,
            tip,
            10.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }

    let total = snap.map_zones.len();
    let max_off = total.saturating_sub(VIS);
    let off = state.list_offset.min(max_off);
    frame.label(
        Rect::new(list_x, r.y + 88.0, list_w, 16.0),
        Z + 4,
        format!("区域 {total}"),
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    for (j, z) in snap.map_zones.iter().skip(off).take(VIS).enumerate() {
        let i = off + j;
        let hid = HitId(phit::MAP_ZONE_BASE.0 + j as u32);
        let yr = r.y + 108.0 + j as f32 * 26.0;
        let row = Rect::new(list_x, yr, list_w, 24.0);
        let sel = state.map_zone == Some(i);
        frame.border_box(
            row,
            Z + 4,
            tokens::SLOT,
            if sel || state.hover == Some(hid) {
                tokens::HOVER
            } else {
                tokens::BORDER
            },
        );
        frame.label(
            Rect::new(row.x + 6.0, row.y, row.w - 12.0, row.h),
            Z + 5,
            z.name.clone(),
            12.0,
            tokens::TEXT,
            Align::Left,
        );
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: row,
            z: Z + 6,
        });
    }
}

fn map_art(state: &UiState, snap: &Snapshot) -> (String, (f32, f32, f32, f32)) {
    if let Some(i) = state.map_zone {
        if let Some(z) = snap.map_zones.get(i) {
            return (z.map_file.clone(), z.loc_rect);
        }
    }
    (
        snap.map_continent_file.clone(),
        snap.map_continent_rect,
    )
}

fn player_map_uv(state: &UiState, snap: &Snapshot) -> Option<(f32, f32)> {
    let (_file, (l, r, t, b)) = map_art(state, snap);
    if (l - r).abs() < 1.0 || (t - b).abs() < 1.0 {
        return None;
    }
    // Same axis law as benilla_world::map_proj::zone_uv (wy→u, wx→v).
    let u = 1.0 - (snap.pos_y - r) / (l - r);
    let v = 1.0 - (snap.pos_x - b) / (t - b);
    if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
        Some((u, v))
    } else {
        None
    }
}

fn paint_options(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    let r = panel_shell_size(frame, state, snap, "选项", 400.0, 420.0);
    let o = &snap.options;

    toggle_row(
        frame,
        state,
        Rect::new(r.x + 20.0, r.y + 48.0, r.w - 40.0, 32.0),
        id::OPT_AUTOLOOT,
        "自动拾取",
        "掉落直接进背包（Shift 临时取消）",
        o.autoloot,
    );
    toggle_row(
        frame,
        state,
        Rect::new(r.x + 20.0, r.y + 92.0, r.w - 40.0, 32.0),
        id::OPT_LOOT_SPAM,
        "详细拾取信息",
        "聊天里显示每件掉落",
        o.loot_spam,
    );
    toggle_row(
        frame,
        state,
        Rect::new(r.x + 20.0, r.y + 136.0, r.w - 40.0, 32.0),
        id::OPT_COMBAT_TEXT,
        "战斗伤害数字",
        "屏幕上显示近战/法术伤害",
        o.combat_damage,
    );
    toggle_row(
        frame,
        state,
        Rect::new(r.x + 20.0, r.y + 180.0, r.w - 40.0, 32.0),
        id::OPT_GUILD_NAME,
        "显示公会铭牌",
        "玩家姓名旁显示公会名",
        o.player_guild_name,
    );

    volume_row(
        frame,
        state,
        Rect::new(r.x + 20.0, r.y + 228.0, r.w - 40.0, 36.0),
        "主音量",
        o.master_volume,
        id::OPT_VOL_DOWN,
        id::OPT_VOL_UP,
    );
    volume_row(
        frame,
        state,
        Rect::new(r.x + 20.0, r.y + 274.0, r.w - 40.0, 36.0),
        "音乐",
        o.music_volume,
        id::OPT_MUSIC_DOWN,
        id::OPT_MUSIC_UP,
    );
    volume_row(
        frame,
        state,
        Rect::new(r.x + 20.0, r.y + 320.0, r.w - 40.0, 36.0),
        "音效",
        o.sound_volume,
        id::OPT_SOUND_DOWN,
        id::OPT_SOUND_UP,
    );

    frame.label(
        Rect::new(r.x + 20.0, r.y + 364.0, r.w - 40.0, 36.0),
        Z + 4,
        "界面：Rust 原生（Adapta 固定座位）".to_string(),
        11.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
}

fn toggle_row(
    frame: &mut Frame,
    state: &UiState,
    rect: Rect,
    hid: HitId,
    title: &str,
    hint: &str,
    on: bool,
) {
    let border = if state.hover == Some(hid) {
        tokens::HOVER
    } else {
        tokens::BORDER
    };
    frame.border_box(rect, Z + 4, tokens::SLOT, border);
    let box_r = Rect::new(rect.x + 8.0, rect.y + 6.0, 20.0, 20.0);
    frame.border_box(
        box_r,
        Z + 5,
        if on {
            [0.2, 0.55, 0.2, 1.0]
        } else {
            tokens::PANEL
        },
        tokens::BORDER,
    );
    if on {
        frame.label(box_r, Z + 6, "✓", 14.0, tokens::TEXT, Align::Center);
    }
    frame.label(
        Rect::new(rect.x + 36.0, rect.y + 2.0, rect.w - 44.0, 16.0),
        Z + 5,
        title,
        13.0,
        tokens::TEXT,
        Align::Left,
    );
    frame.label(
        Rect::new(rect.x + 36.0, rect.y + 16.0, rect.w - 44.0, 14.0),
        Z + 5,
        hint,
        10.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    frame.hits.push(crate::quad::Hit {
        id: hid,
        rect,
        z: Z + 7,
    });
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
    frame.label(
        Rect::new(rect.x, rect.y, 80.0, 18.0),
        Z + 4,
        title,
        13.0,
        tokens::TEXT,
        Align::Left,
    );
    let bar = Rect::new(rect.x + 90.0, rect.y + 6.0, rect.w - 180.0, 12.0);
    frame.bar(bar, Z + 4, value.clamp(0.0, 1.0), tokens::HOVER);
    frame.label(
        Rect::new(bar.right() + 8.0, rect.y, 40.0, 18.0),
        Z + 5,
        format!("{:.0}%", value.clamp(0.0, 1.0) * 100.0),
        12.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
    let br = Rect::new(rect.right() - 64.0, rect.y, 28.0, 28.0);
    frame.button(down, br, Z + 5, "−", state.hover == Some(down));
    frame.button(
        up,
        Rect::new(rect.right() - 32.0, rect.y, 28.0, 28.0),
        Z + 5,
        "+",
        state.hover == Some(up),
    );
}

fn paint_spellbook(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    const VIS: usize = 12;
    const ROW_H: f32 = 34.0;
    let total = snap.spells.len();
    let max_off = total.saturating_sub(VIS);
    let off = state.list_offset.min(max_off);
    let h = 48.0 + VIS as f32 * ROW_H + 8.0;
    let r = panel_shell_size(frame, state, snap, "法术书", 400.0, h.max(280.0));
    list_pager(frame, state, r);
    if snap.spells.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 24.0),
            Z + 4,
            "（空）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }
    for (j, row) in snap.spells.iter().skip(off).take(VIS).enumerate() {
        let yr = r.y + 40.0 + j as f32 * ROW_H;
        let hr = Rect::new(r.x + 10.0, yr, r.w - 20.0, ROW_H - 4.0);
        let hid = HitId(phit::SPELL_CAST.0 + j as u32);
        let border = if state.hover == Some(hid) {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(hr, Z + 4, tokens::SLOT, border);
        if let Some(icon) = &row.icon {
            frame.quads.push(crate::quad::Quad {
                rect: Rect::new(hr.x + 3.0, hr.y + 4.0, 24.0, 24.0),
                z: Z + 5,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                text: None,
            });
        }
        frame.label(
            Rect::new(hr.x + 32.0, hr.y + 2.0, hr.w - 40.0, 16.0),
            Z + 5,
            row.name.clone(),
            12.0,
            tokens::TEXT,
            Align::Left,
        );
        if !row.detail.is_empty() {
            frame.label(
                Rect::new(hr.x + 32.0, hr.y + 16.0, hr.w - 40.0, 14.0),
                Z + 5,
                row.detail.clone(),
                10.0,
                tokens::TEXT_DIM,
                Align::Left,
            );
        }
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: hr,
            z: Z + 6,
        });
    }
    frame.label(
        Rect::new(r.x + 12.0, r.bottom() - 18.0, r.w - 24.0, 14.0),
        Z + 4,
        "Shift+点击 放到动作条",
        10.0,
        tokens::TEXT_DIM,
        Align::Left,
    );
}

fn paint_keybinds(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    const VIS: usize = 12;
    const ROW_H: f32 = 24.0;
    let rows = &snap.keybinds;
    let total = rows.len();
    let max_off = total.saturating_sub(VIS);
    let off = state.list_offset.min(max_off);
    let h = 48.0 + VIS as f32 * ROW_H + 56.0;
    let r = panel_shell_size(frame, state, snap, "按键绑定", 440.0, h.max(300.0));
    list_pager(frame, state, r);
    if rows.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 24.0),
            Z + 4,
            "（主机尚未填充绑定表）".to_string(),
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    } else {
        for (j, kb) in rows.iter().skip(off).take(VIS).enumerate() {
            let yr = r.y + 40.0 + j as f32 * ROW_H;
            let hr = Rect::new(r.x + 12.0, yr, r.w - 24.0, ROW_H - 2.0);
            let hid = HitId(id::KEYBIND_ROW_BASE.0 + j as u32);
            let listening = state.keybind_listen == Some(off + j);
            frame.border_box(
                hr,
                Z + 4,
                tokens::SLOT,
                if listening || state.hover == Some(hid) {
                    tokens::HOVER
                } else {
                    tokens::BORDER
                },
            );
            let zh = keybind_command_zh(&kb.command);
            let cmd_show = if zh.is_empty() {
                kb.command.clone()
            } else {
                format!("{}  ({})", zh, kb.command)
            };
            frame.label(
                Rect::new(hr.x + 8.0, hr.y, hr.w * 0.55, hr.h),
                Z + 5,
                cmd_show,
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
                Z + 5,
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
                z: Z + 6,
            });
        }
    }
    let footer = [
        "B 背包 · P 法术书 · C 角色 · Esc 菜单",
        "右键绑定行可清除（主机处理 KeybindClear）",
    ];
    for (i, line) in footer.iter().enumerate() {
        frame.label(
            Rect::new(r.x + 12.0, r.bottom() - 44.0 + i as f32 * 18.0, r.w - 24.0, 16.0),
            Z + 4,
            (*line).to_string(),
            10.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
    }
}

fn list_pager(frame: &mut Frame, state: &UiState, r: Rect) {
    frame.button(
        id::LIST_PREV,
        Rect::new(r.right() - 84.0, r.y + 5.0, 26.0, 20.0),
        Z + 3,
        "‹",
        state.hover == Some(id::LIST_PREV),
    );
    frame.button(
        id::LIST_NEXT,
        Rect::new(r.right() - 56.0, r.y + 5.0, 26.0, 20.0),
        Z + 3,
        "›",
        state.hover == Some(id::LIST_NEXT),
    );
}

fn item_list(
    frame: &mut Frame,
    state: &UiState,
    snap: &Snapshot,
    title: &str,
    rows: &[ItemRow],
    base: HitId,
) {
    const VIS: usize = 12;
    let total = rows.len();
    let max_off = total.saturating_sub(VIS);
    let off = state.list_offset.min(max_off);
    let show = total.saturating_sub(off).min(VIS);
    let h = 48.0 + show as f32 * 28.0 + 12.0;
    let r = panel_shell_size(frame, state, snap, title, 400.0, h.max(200.0));
    list_pager(frame, state, r);
    if rows.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, r.y + 48.0, r.w - 32.0, 24.0),
            Z + 4,
            "（空）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }
    for (i, row) in rows.iter().skip(off).take(VIS).enumerate() {
        let has_detail = !row.detail.is_empty();
        let row_h = if has_detail { 36.0 } else { 26.0 };
        let yr = r.y + 36.0 + i as f32 * (row_h + 2.0);
        let hr = Rect::new(r.x + 10.0, yr, r.w - 20.0, row_h);
        let hid = HitId(base.0 + i as u32);
        let border = if state.hover == Some(hid) {
            tokens::HOVER
        } else {
            tokens::BORDER
        };
        frame.border_box(hr, Z + 4, tokens::SLOT, border);
        if let Some(icon) = &row.icon {
            frame.quads.push(crate::quad::Quad {
                rect: Rect::new(hr.x + 3.0, hr.y + 3.0, 20.0, 20.0),
                z: Z + 5,
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Some(tokens::icon(icon)),
                text: None,
            });
        }
        let name_w = if row.price > 0 {
            hr.w - 120.0
        } else {
            hr.w - 36.0
        };
        let name_y = if has_detail { hr.y } else { hr.y };
        frame.label(
            Rect::new(hr.x + 28.0, name_y, name_w, if has_detail { 16.0 } else { hr.h }),
            Z + 5,
            row.name.clone(),
            12.0,
            tokens::TEXT,
            Align::Left,
        );
        if has_detail {
            frame.label(
                Rect::new(hr.x + 28.0, hr.y + 16.0, name_w, 16.0),
                Z + 5,
                row.detail.clone(),
                10.0,
                tokens::TEXT_DIM,
                Align::Left,
            );
        }
        if row.price > 0 {
            paint_copper_price_for(
                frame,
                Rect::new(hr.right() - 108.0, hr.y, 100.0, hr.h),
                row.price,
            );
        }
        frame.hits.push(crate::quad::Hit {
            id: hid,
            rect: hr,
            z: Z + 6,
        });
    }
}

fn copper_short(copper: u32) -> String {
    let g = copper / 10000;
    let s = (copper / 100) % 100;
    let c = copper % 100;
    if g > 0 {
        format!("{g}金{s}银{c}铜")
    } else if s > 0 {
        format!("{s}银{c}铜")
    } else {
        format!("{c}铜")
    }
}

fn paint_copper_price_for(frame: &mut Frame, r: Rect, copper: u32) {
    let g = copper / 10000;
    let color = if g > 0 {
        tokens::GOLD
    } else if (copper / 100) % 100 > 0 {
        [0.82, 0.82, 0.82, 1.0]
    } else {
        [0.72, 0.45, 0.20, 1.0]
    };
    frame.label(r, Z + 5, copper_short(copper), 11.0, color, Align::Right);
}

fn keybind_command_zh(command: &str) -> &'static str {
    let upper = command.to_ascii_uppercase();
    match upper.as_str() {
        "MOVEFORWARD" => "前进",
        "MOVEBACKWARD" => "后退",
        "TURNLEFT" => "左转",
        "TURNRIGHT" => "右转",
        "STRAFELEFT" => "左平移",
        "STRAFERIGHT" => "右平移",
        "JUMP" => "跳跃",
        "SITORSTAND" => "坐下/站立",
        "TOGGLESHEATH" => "拔剑/收剑",
        "TOGGLEAUTORUN" | "TOGGLERUN" => "自动奔跑",
        "TARGETNEARESTENEMY" => "选中最近敌人",
        "TARGETPREVIOUSENEMY" => "选中上一个敌人",
        "TARGETNEARESTFRIEND" => "选中最近友方",
        "ASSISTTARGET" => "协助目标",
        "INTERACTTARGET" => "与目标互动",
        "OPENALLBAGS" => "打开所有背包",
        "TOGGLECHARACTER0" => "角色界面",
        "TOGGLESPELLBOOK" => "法术书",
        "TOGGLEBAG" | "TOGGLEBACKPACK" => "背包",
        "TOGGLEWORLDMAP" => "世界地图",
        "TOGGLEMINIMAP" => "小地图",
        "TOGGLEQUESTLOG" => "任务日志",
        "TOGGLESOCIAL" => "社交",
        cmd if cmd.starts_with("ACTIONBUTTON") => "动作条",
        cmd if cmd.starts_with("SHAPESHIFTBUTTON") => "形态/姿态",
        _ => "",
    }
}

fn gossip(frame: &mut Frame, state: &UiState, snap: &Snapshot) {
    const VIS: usize = 16;
    let total = snap.gossip.len();
    let max_off = total.saturating_sub(VIS);
    let off = state.list_offset.min(max_off);
    let n = total.saturating_sub(off).min(VIS);
    let greet_h = if snap.gossip_text.is_empty() {
        0.0
    } else {
        56.0
    };
    let h = 48.0 + greet_h + n as f32 * 30.0 + 16.0;
    let r = panel_shell_size(frame, state, snap, "对话", 420.0, h.max(180.0));
    list_pager(frame, state, r);
    let mut y = r.y + 36.0;
    if !snap.gossip_text.is_empty() {
        frame.label(
            Rect::new(r.x + 14.0, y, r.w - 28.0, greet_h - 8.0),
            Z + 4,
            snap.gossip_text.clone(),
            12.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        y += greet_h;
    }
    if snap.gossip.is_empty() {
        frame.label(
            Rect::new(r.x + 16.0, y, r.w - 32.0, 24.0),
            Z + 4,
            "（无选项）".to_string(),
            13.0,
            tokens::TEXT_DIM,
            Align::Left,
        );
        return;
    }
    for (i, line) in snap.gossip.iter().skip(off).take(n).enumerate() {
        let hr = Rect::new(r.x + 12.0, y + i as f32 * 30.0, r.w - 24.0, 26.0);
        let hid = HitId(id::GOSSIP_BASE.0 + i as u32);
        frame.button(hid, hr, Z + 4, line, state.hover == Some(hid));
    }
}
