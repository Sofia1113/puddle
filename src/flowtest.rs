use crate::model::{hash_text, ClipKind};
use crate::store::{Captured, Store};
use crate::{bind_clipboard_keys, ClipboardView, Shared, SharedRef};
use gpui_kit::TestAppContext;
use std::cell::RefCell;
use std::io::Write;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::Duration;

fn pbpaste() -> String {
    let out = Command::new("pbpaste").output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn pbcopy(s: &str) {
    let mut child = Command::new("pbcopy").stdin(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
    child.wait().unwrap();
}

#[test]
fn keyboard_flow_search_select_copy() {
    let mut cx = TestAppContext::single();
    let saved_clipboard = pbpaste();
    let dir = std::env::temp_dir().join(format!("clip-flow-test-{}", std::process::id()));
    let db_path = dir.join("history.sqlite3");
    let images_dir = dir.join("images");
    {
        let mut store = Store::open(&db_path, images_dir.clone()).unwrap();
        for text in ["flow-alpha", "flow-beta-unique", "flow-delta"] {
            let cap = Captured {
                kind: ClipKind::Text,
                text: Some(text.to_string()),
                files: Vec::new(),
                image_bytes: None,
                image_type: None,
                hash: hash_text(text),
            };
            store.insert_captured(&cap, Some("FlowTest"), None).unwrap();
            std::thread::sleep(Duration::from_millis(1100));
        }
    }
    let shared: SharedRef = Rc::new(RefCell::new(Shared::new(
        db_path,
        images_dir,
        dir.join("settings.json"),
        crate::settings::Settings::default(),
    )));
    cx.update(|app| {
        gpui_kit::init(app);
        bind_clipboard_keys(app);
    });
    let view_handle = cx.add_window(|window, cx| ClipboardView::new(window, cx, shared.clone()));
    let window = view_handle.into();

    cx.simulate_input(window, "beta");
    let filtered: Vec<String> = view_handle.read_with(&cx, |v, _| {
        v.items.iter().map(|i| i.preview()).collect()
    }).unwrap();
    assert_eq!(
        filtered,
        vec!["flow-beta-unique".to_string()],
        "typing beta must filter to the beta item"
    );

    cx.simulate_keystrokes(window, "backspace backspace backspace backspace");
    let (all, selected_before) = view_handle.read_with(&cx, |v, _| {
        (
            v.items.iter().map(|i| i.preview()).collect::<Vec<_>>(),
            v.selected,
        )
    }).unwrap();
    assert_eq!(all.len(), 3, "clearing the search must restore all items, got {all:?}");
    assert_eq!(selected_before, 0);

    cx.simulate_keystrokes(window, "down");
    let selected_after_down = view_handle.read_with(&cx, |v, _| v.selected).unwrap();
    assert_eq!(selected_after_down, 1, "Down must move selection to the second item");

    cx.simulate_keystrokes(window, "enter");
    let copied = pbpaste();
    pbcopy(&saved_clipboard);
    assert_eq!(
        copied, "flow-beta-unique",
        "Enter on the second item must write it to the system clipboard"
    );

    let still_open = view_handle.update(&mut cx, |_, _, _| ()).is_ok();
    assert!(!still_open, "window must close after Enter copies the selection");
    cx.quit();
}

#[test]
fn keyboard_flow_pin_delete_escape() {
    let mut cx = TestAppContext::single();
    let dir = std::env::temp_dir().join(format!("clip-flow2-test-{}", std::process::id()));
    let db_path = dir.join("history.sqlite3");
    let images_dir = dir.join("images");
    {
        let mut store = Store::open(&db_path, images_dir.clone()).unwrap();
        for text in ["flow2-alpha", "flow2-beta"] {
            let cap = Captured {
                kind: ClipKind::Text,
                text: Some(text.to_string()),
                files: Vec::new(),
                image_bytes: None,
                image_type: None,
                hash: hash_text(text),
            };
            store.insert_captured(&cap, Some("FlowTest"), None).unwrap();
            std::thread::sleep(Duration::from_millis(1100));
        }
    }
    let shared: SharedRef = Rc::new(RefCell::new(Shared::new(
        db_path.clone(),
        images_dir,
        dir.join("settings.json"),
        crate::settings::Settings::default(),
    )));
    cx.update(|app| {
        gpui_kit::init(app);
        bind_clipboard_keys(app);
    });
    let view_handle = cx.add_window(|window, cx| ClipboardView::new(window, cx, shared.clone()));
    let window = view_handle.into();

    cx.simulate_keystrokes(window, "cmd-p");
    let top = view_handle
        .read_with(&cx, |v, _| (v.items[0].preview(), v.items[0].pinned))
        .unwrap();
    assert_eq!(top, ("flow2-beta".to_string(), true), "Cmd+P must pin the selected (newest) item");

    cx.simulate_keystrokes(window, "cmd-backspace");
    let remaining: Vec<String> = view_handle
        .read_with(&cx, |v, _| v.items.iter().map(|i| i.preview()).collect())
        .unwrap();
    assert_eq!(remaining, vec!["flow2-alpha".to_string()], "Cmd+Backspace must delete the selected item");

    let store = Store::open(&db_path, dir.join("images")).unwrap();
    let persisted = store.list("").unwrap();
    assert_eq!(persisted.len(), 1, "delete must persist to the database");
    assert_eq!(persisted[0].preview(), "flow2-alpha");

    cx.simulate_keystrokes(window, "escape");
    let still_open = view_handle.update(&mut cx, |_, _, _| ()).is_ok();
    assert!(still_open, "Escape must not close the quick picker window");
    cx.quit();
}

#[test]
fn settings_hotkey_recorder_and_position() {
    assert_eq!(
        crate::window_origin_at_cursor(900.0, 500.0, 680.0, 560.0, (0.0, 0.0, 1000.0, 800.0)),
        (320.0, 0.0),
        "window must clamp inside the screen at the right and top edges"
    );
    assert_eq!(
        crate::window_origin_at_cursor(100.0, 700.0, 680.0, 560.0, (0.0, 0.0, 1000.0, 800.0)),
        (100.0, 140.0),
        "window top-left must sit at the cursor when there is room"
    );

    let mut cx = TestAppContext::single();
    let dir = std::env::temp_dir().join(format!("clip-flow3-test-{}", std::process::id()));
    let settings_path = dir.join("settings.json");
    let shared: SharedRef = Rc::new(RefCell::new(Shared::new(
        dir.join("history.sqlite3"),
        dir.join("images"),
        settings_path.clone(),
        crate::settings::Settings::default(),
    )));
    cx.update(|app| {
        gpui_kit::init(app);
        bind_clipboard_keys(app);
    });
    let view_handle = cx.add_window(|window, cx| crate::SettingsView::new(window, cx, shared.clone()));
    let window = view_handle.into();

    view_handle.update(&mut cx, |this, _, _| this.recording = true).unwrap();
    cx.simulate_keystrokes(window, "ctrl+alt+shift+cmd+k");
    assert_eq!(shared.borrow().settings.hotkey, "ctrl+alt+shift+cmd+k");
    let saved = crate::settings::Settings::load(&settings_path);
    assert_eq!(saved.hotkey, "ctrl+alt+shift+cmd+k", "recorded hotkey must persist to settings.json");

    view_handle
        .update(&mut cx, |this, _, cx| {
            this.update_setting(cx, |s| s.window_position = "center".to_string())
        })
        .unwrap();
    assert_eq!(shared.borrow().settings.window_position, "center");
    cx.quit();
}
