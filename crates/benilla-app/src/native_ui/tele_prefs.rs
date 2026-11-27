//! Persist teleport favourites / recent into `benilla-config/tele-ui.txt`.

use std::fs;
use std::path::PathBuf;

use soloroth_ui::state::UiState;

use crate::config_dir;

#[derive(Clone, Debug, Default)]
pub(super) struct TelePrefs {
    pub fav: Vec<String>,
    pub recent: Vec<String>,
}

impl TelePrefs {
    pub(super) fn apply(self, state: &mut UiState) {
        if !self.fav.is_empty() {
            state.tele_fav = self.fav;
        }
        if !self.recent.is_empty() {
            state.tele_recent = self.recent;
        }
    }

    pub(super) fn from_state(state: &UiState) -> Self {
        Self {
            fav: state.tele_fav.clone(),
            recent: state.tele_recent.clone(),
        }
    }
}

fn prefs_path() -> Option<PathBuf> {
    Some(config_dir()?.join("tele-ui.txt"))
}

fn legacy_tele_lua() -> Option<PathBuf> {
    Some(config_dir()?.join("saved").join("Teleport.lua"))
}

pub(super) fn load() -> TelePrefs {
    if let Some(path) = prefs_path() {
        if let Ok(text) = fs::read_to_string(&path) {
            return parse_prefs(&text);
        }
    }
    if let Some(path) = legacy_tele_lua() {
        if let Ok(text) = fs::read_to_string(&path) {
            let prefs = parse_tele_lua(&text);
            save(&prefs);
            return prefs;
        }
    }
    TelePrefs::default()
}

pub(super) fn save(prefs: &TelePrefs) {
    let Some(path) = prefs_path() else {
        return;
    };
    let mut out = String::new();
    out.push_str("fav=");
    out.push_str(&prefs.fav.join(","));
    out.push('\n');
    out.push_str("recent=");
    out.push_str(&prefs.recent.join(","));
    out.push('\n');
    let _ = fs::write(path, out);
}

fn parse_prefs(text: &str) -> TelePrefs {
    let mut prefs = TelePrefs::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        match k.trim() {
            "fav" => prefs.fav = parse_str_list(v),
            "recent" => prefs.recent = parse_str_list(v),
            _ => {}
        }
    }
    prefs
}

fn parse_str_list(v: &str) -> Vec<String> {
    v.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Best-effort read of `TeleportDB = { … }` from the old addon.
fn parse_tele_lua(text: &str) -> TelePrefs {
    let mut prefs = TelePrefs::default();
    prefs.fav = lua_str_array(text, "fav");
    prefs.recent = lua_str_array(text, "recent");
    prefs
}

fn lua_str_array(text: &str, key: &str) -> Vec<String> {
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
        let trimmed = tok.trim();
        if let Some((_, rhs)) = trimmed.split_once('=') {
            let s = rhs.trim().trim_matches('"');
            if !s.is_empty() {
                out.push(s.to_string());
            }
        }
    }
    out
}