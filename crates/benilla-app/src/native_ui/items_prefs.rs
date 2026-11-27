//! Persist items-panel favourites / recent / count into `benilla-config/items-ui.txt`.

use std::fs;
use std::path::PathBuf;

use soloroth_ui::state::UiState;

use crate::config_dir;

#[derive(Clone, Debug, Default)]
pub(super) struct ItemsPrefs {
    pub count: u32,
    pub usable: bool,
    pub fav: Vec<u32>,
    pub recent: Vec<u32>,
}

impl ItemsPrefs {
    pub(super) fn apply(self, state: &mut UiState) {
        if self.count >= 1 {
            state.item_count = self.count;
        }
        state.item_usable = self.usable;
        if !self.fav.is_empty() {
            state.item_fav = self.fav;
        }
        if !self.recent.is_empty() {
            state.item_recent = self.recent;
        }
    }

    pub(super) fn from_state(state: &UiState) -> Self {
        Self {
            count: state.item_count.max(1),
            usable: state.item_usable,
            fav: state.item_fav.clone(),
            recent: state.item_recent.clone(),
        }
    }
}

fn prefs_path() -> Option<PathBuf> {
    Some(config_dir()?.join("items-ui.txt"))
}

fn legacy_items_lua() -> Option<PathBuf> {
    Some(config_dir()?.join("saved").join("Items.lua"))
}

pub(super) fn load() -> ItemsPrefs {
    if let Some(path) = prefs_path() {
        if let Ok(text) = fs::read_to_string(&path) {
            return parse_prefs(&text);
        }
    }
    // One-shot migrate from the old Lua Items addon saved vars.
    if let Some(path) = legacy_items_lua() {
        if let Ok(text) = fs::read_to_string(&path) {
            let prefs = parse_items_lua(&text);
            save(&prefs);
            return prefs;
        }
    }
    ItemsPrefs {
        count: 1,
        usable: true,
        ..Default::default()
    }
}

pub(super) fn save(prefs: &ItemsPrefs) {
    let Some(path) = prefs_path() else {
        return;
    };
    let mut out = String::new();
    out.push_str(&format!("count={}\n", prefs.count.max(1)));
    out.push_str(&format!("usable={}\n", if prefs.usable { 1 } else { 0 }));
    out.push_str("fav=");
    out.push_str(
        &prefs
            .fav
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');
    out.push_str("recent=");
    out.push_str(
        &prefs
            .recent
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');
    let _ = fs::write(path, out);
}

fn parse_prefs(text: &str) -> ItemsPrefs {
    let mut prefs = ItemsPrefs {
        count: 1,
        usable: true,
        ..Default::default()
    };
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        match k.trim() {
            "count" => prefs.count = v.trim().parse().unwrap_or(1).max(1),
            "usable" => prefs.usable = v.trim() != "0",
            "fav" => prefs.fav = parse_list(v),
            "recent" => prefs.recent = parse_list(v),
            _ => {}
        }
    }
    prefs
}

fn parse_list(v: &str) -> Vec<u32> {
    v.split(',')
        .filter_map(|s| s.trim().parse().ok())
        .filter(|&n| n != 0)
        .collect()
}

/// Best-effort read of `ItemsDB = { … }` from the old addon.
fn parse_items_lua(text: &str) -> ItemsPrefs {
    let mut prefs = ItemsPrefs {
        count: 1,
        usable: true,
        ..Default::default()
    };
    if let Some(v) = lua_num(text, "count") {
        prefs.count = v.max(1);
    }
    if text.contains("[\"usable\"] = false") || text.contains("[\"usable\"]=false") {
        prefs.usable = false;
    }
    prefs.fav = lua_array(text, "fav");
    prefs.recent = lua_array(text, "recent");
    prefs
}

fn lua_num(text: &str, key: &str) -> Option<u32> {
    let needle = format!("[\"{key}\"]");
    let i = text.find(&needle)?;
    let after = &text[i + needle.len()..];
    let eq = after.find('=')?;
    let rest = after[eq + 1..].trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

fn lua_array(text: &str, key: &str) -> Vec<u32> {
    let needle = format!("[\"{key}\"]");
    let Some(i) = text.find(&needle) else {
        return Vec::new();
    };
    let after = &text[i + needle.len()..];
    let Some(brace) = after.find('{') else {
        return Vec::new();
    };
    let body = &after[brace + 1..];
    let Some(end) = body.find('}') else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for tok in body[..end].split(',') {
        if let Some((_, rhs)) = tok.split_once('=') {
            if let Ok(n) = rhs.trim().parse::<u32>() {
                if n != 0 {
                    out.push(n);
                }
            }
        }
    }
    out
}
