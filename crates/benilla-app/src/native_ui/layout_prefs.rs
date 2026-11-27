//! Persist native UI layout nudges into `benilla-config/ui-layout.json`.

use std::fs;
use std::path::PathBuf;

use soloroth_ui::state::{LayoutStore, UiState};

use crate::config_dir;

#[derive(Clone, Debug, Default)]
pub(super) struct LayoutPrefs {
    pub layout: LayoutStore,
}

impl LayoutPrefs {
    pub(super) fn apply(self, state: &mut UiState) {
        if self.layout.version != 0 || !self.layout.offsets.is_empty() {
            state.layout = self.layout;
        }
    }

    pub(super) fn from_state(state: &UiState) -> Self {
        Self {
            layout: state.layout.clone(),
        }
    }
}

fn prefs_path() -> Option<PathBuf> {
    Some(config_dir()?.join("ui-layout.json"))
}

pub(super) fn load() -> LayoutPrefs {
    let Some(path) = prefs_path() else {
        return LayoutPrefs::default();
    };
    let Ok(text) = fs::read_to_string(&path) else {
        return LayoutPrefs::default();
    };
    match serde_json::from_str::<LayoutStore>(&text) {
        Ok(layout) => LayoutPrefs { layout },
        Err(_) => LayoutPrefs::default(),
    }
}

pub(super) fn save(prefs: &LayoutPrefs) {
    let Some(path) = prefs_path() else {
        return;
    };
    if let Ok(text) = serde_json::to_string_pretty(&prefs.layout) {
        let _ = fs::write(path, text);
    }
}