//! Select island (#3791): a command of its own, so the Actions list and the Keyboard shortcuts
//! panel offer it, and a key given to it selects the island of the selected point in edit mode.
//! The keys are the process's, so one test does it all and puts the command's keys back.

use egui::{Key, Modifiers};
use figcraft_engine::Session;
use figcraft_engine::keymap::primary;
use serde_json::json;

use crate::layers_drag_tests::Ui;
use crate::missing_fonts_tests::click_button;
use crate::shortcuts_tests::press;

const ID: &str = "vector.edit.selectIsland";
const ALT_SHIFT: Modifiers = Modifiers { alt: true, shift: true, ..Modifiers::NONE };

#[test]
fn select_island_is_offered_by_the_actions_list_and_the_shortcuts_panel_and_takes_a_key() {
    let _keys = crate::shortcuts_tests::user_keys();
    let mut u = Ui::new(Session::new());
    // The Actions list finds it.
    let rows: Vec<String> = crate::menus::palette_sections(&u.app, "island", crate::menus::PaletteTab::All)
        .into_iter()
        .flat_map(|(_, rows)| rows)
        .map(|r| r.key)
        .collect();
    assert!(rows.iter().any(|k| *k == format!("command:{ID}")), "the Actions list offers it: {rows:?}");
    // The Keyboard shortcuts panel lists it in a search, with no key, and records one for it.
    assert!(primary(ID, crate::shortcuts::platform()).is_none(), "no key by default");
    u.app.ui.shortcuts_panel = true;
    u.app.ui.shortcuts_query = "island".into();
    u.frame(vec![]);
    click_button(&mut u, "Select island, No shortcut");
    press(&mut u, Key::F8, ALT_SHIFT);
    assert_eq!(primary(ID, crate::shortcuts::platform()), Some("Alt+Shift+F8"));
    u.app.ui.shortcut_rebind = None;
    u.app.ui.shortcuts_panel = false;
    u.frame(vec![]);
    // In edit mode the key selects the island of the selected point: three of the six points.
    let r =
        u.app.session.execute("vector.create", &json!({"path": "M 0 0 L 100 0 L 100 100 Z M 200 0 L 300 0 L 300 100 Z", "x": 0, "y": 0})).unwrap();
    let id = figcraft_engine::params::id_of(&r["id"]).unwrap();
    u.app.run("vector.edit.begin", json!({"id": id}));
    u.app.run("vector.edit.select", json!({"vertices": [0]}));
    u.frame(vec![]);
    press(&mut u, Key::F8, ALT_SHIFT);
    let selected = u.app.session.ds().unwrap().vector_edit.as_ref().map(|ve| ve.vertices.len());
    u.app.run("pref.shortcut", json!({"id": ID, "reset": true}));
    assert_eq!(selected, Some(3), "the key selected the island");
    assert!(primary(ID, crate::shortcuts::platform()).is_none(), "the key is put back");
}
