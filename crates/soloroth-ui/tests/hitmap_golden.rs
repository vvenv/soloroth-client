//! Hit-map golden: locks clickable layout without GPU.
//!
//! Intentional layout change: rewrite goldens with
//! `SOLOROTH_UI_UPDATE_GOLDEN=1 cargo test -p soloroth-ui --test hitmap_golden`.

use soloroth_ui::hitmap::{diff_summary, hitmap, HitRecord};
use soloroth_ui::snapshot::{ActionSlot, BagPage, BagSlot, ItemRow, Snapshot, UnitSnap};
use soloroth_ui::state::UiState;
use soloroth_ui::{paint, Mode};

fn goldens_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/goldens")
}

fn filled_snap() -> Snapshot {
    let mut snap = Snapshot::default();
    snap.screen_w = 1280.0;
    snap.screen_h = 800.0;
    snap.player = UnitSnap {
        name: "Probe".into(),
        level: 60,
        class_id: 1,
        exists: true,
        health: 100.0,
        health_max: 100.0,
        power: 100.0,
        power_max: 100.0,
        select_token: "player".into(),
        ..Default::default()
    };
    snap.actions = (0..12)
        .map(|i| ActionSlot {
            icon: Some(format!("Ability_{i}")),
            name: format!("Spell {i}"),
            usable: true,
            ..Default::default()
        })
        .collect();
    snap.bag = (0..16)
        .map(|i| BagSlot {
            icon: if i < 3 {
                Some("INV_Misc_Bag".into())
            } else {
                None
            },
            name: if i < 3 {
                format!("Item {i}")
            } else {
                String::new()
            },
            count: if i < 3 { 1 } else { 0 },
            empty: i >= 3,
            ..Default::default()
        })
        .collect();
    snap.bag_pages = vec![BagPage {
        title: "背包".into(),
        slots: snap.bag.clone(),
        ..Default::default()
    }];
    snap.spells = vec![ItemRow {
        name: "Fireball".into(),
        spell_id: 133,
        icon: Some("Spell_Fire".into()),
        ..Default::default()
    }];
    snap.bag_free = 13;
    snap.bag_used = 3;
    snap.bag_max = 16;
    snap.clock = "12:00".into();
    snap.zone = "Elwynn".into();
    snap
}

fn paint_named(name: &str) -> Vec<HitRecord> {
    let snap = filled_snap();
    let mut state = UiState::default();
    match name {
        "world_1280x800" => {}
        "bags_1280x800" => state.bags_open = true,
        "tele_1280x800" => state.teleport_open = true,
        "items_1280x800" => state.items_open = true,
        "dungeon_1280x800" => state.dungeon_open = true,
        other => panic!("unknown golden stem {other}"),
    }
    let frame = paint(Mode::World, &mut state, &snap);
    hitmap(&frame)
}

fn assert_golden(stem: &str) {
    let got = paint_named(stem);
    let path = goldens_dir().join(format!("{stem}.json"));
    let update = std::env::var_os("SOLOROTH_UI_UPDATE_GOLDEN").is_some();
    if update {
        std::fs::create_dir_all(goldens_dir()).expect("create goldens dir");
        let json = serde_json::to_string_pretty(&got).expect("serialize hitmap");
        std::fs::write(&path, format!("{json}\n")).unwrap_or_else(|e| {
            panic!("write {}: {e}", path.display());
        });
        eprintln!("updated golden {}", path.display());
        return;
    }
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "missing golden {} ({e}); create with SOLOROTH_UI_UPDATE_GOLDEN=1 cargo test -p soloroth-ui --test hitmap_golden",
            path.display()
        );
    });
    let expected: Vec<HitRecord> = serde_json::from_str(&raw).expect("parse golden");
    assert_eq!(
        expected,
        got,
        "hitmap golden mismatch for {stem}:\n{}\n(rewrite with SOLOROTH_UI_UPDATE_GOLDEN=1)",
        diff_summary(&expected, &got)
    );
}

#[test]
fn golden_world_1280x800() {
    assert_golden("world_1280x800");
}

#[test]
fn golden_bags_1280x800() {
    assert_golden("bags_1280x800");
}

#[test]
fn golden_tele_1280x800() {
    assert_golden("tele_1280x800");
}

#[test]
fn golden_items_1280x800() {
    assert_golden("items_1280x800");
}

#[test]
fn golden_dungeon_1280x800() {
    assert_golden("dungeon_1280x800");
}
