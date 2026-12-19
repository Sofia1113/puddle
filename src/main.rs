mod model;
mod pasteboard;
mod settings;
mod statusbar;
mod store;
mod theme;
mod ui_main;
mod ui_picker;
mod ui_settings;

#[cfg(test)]
mod flowtest;

use gpui_kit::*;
use pasteboard::Pasteboard;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use store::Store;
use ui_main::MainWindowView;
pub(crate) use ui_picker::ClipboardView;
pub(crate) use ui_settings::SettingsView;

actions!(
    clipboard,
    [
        SelectUp,
        SelectDown,
        ConfirmSelection,
        ConfirmPlainText,
        CloseWindow,
        DeleteSelected,
        TogglePinSelected,
        ClearHistory,
        OpenSettings,
        OpenMainWindow,
        TogglePreview,
        CycleFilter,
        FocusSearch,
        QuickPick1,
        QuickPick2,
        QuickPick3,
        QuickPick4,
        QuickPick5,
        QuickPick6,
        QuickPick7,
    ]
);

pub(crate) struct Shared {
    pub(crate) window: Option<AnyWindowHandle>,
    pub(crate) view: Option<WeakEntity<ClipboardView>>,
    pub(crate) main_window: Option<AnyWindowHandle>,
    pub(crate) main_view: Option<WeakEntity<MainWindowView>>,
    pub(crate) self_write_count: i64,
    hotkey_manager: Option<global_hotkey::GlobalHotKeyManager>,
    current_hotkey: Option<global_hotkey::hotkey::HotKey>,
    main_hotkey: Option<global_hotkey::hotkey::HotKey>,
    pub(crate) hotkey_status: String,
    applied_hotkey_combo: String,
    pub(crate) db_path: PathBuf,
    pub(crate) images_dir: PathBuf,
    pub(crate) settings: settings::Settings,
    pub(crate) settings_path: PathBuf,
    pub(crate) status_bar: Option<statusbar::StatusBar>,
    pub(crate) settings_window: Option<AnyWindowHandle>,
    pub(crate) reload_pending: bool,
}

impl Shared {
    pub(crate) fn new(
        db_path: PathBuf,
        images_dir: PathBuf,
        settings_path: PathBuf,
        settings: settings::Settings,
    ) -> Self {
        Self {
            window: None,
            view: None,
            main_window: None,
            main_view: None,
            self_write_count: -1,
            hotkey_manager: None,
            current_hotkey: None,
            main_hotkey: None,
            hotkey_status: String::new(),
            applied_hotkey_combo: String::new(),
            db_path,
            images_dir,
            settings,
            settings_path,
            status_bar: None,
            settings_window: None,
            reload_pending: false,
        }
    }
}

pub(crate) type SharedRef = Rc<RefCell<Shared>>;

fn data_dir() -> PathBuf {
    if let Ok(p) = std::env::var("PUDDLE_DATA_DIR").or_else(|_| std::env::var("CLIPBOARD_GPUI_DATA_DIR")) {
        return PathBuf::from(p);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let base = PathBuf::from(home).join("Library/Application Support");
    let new_dir = base.join("Puddle");
    let legacy_dir = base.join("clipboard-gpui");
    if !new_dir.exists() && legacy_dir.exists() {
        let _ = std::fs::rename(&legacy_dir, &new_dir);
    }
    new_dir
}

pub(crate) fn close_own_window(window: &mut Window, shared: &SharedRef) {
    let mut s = shared.borrow_mut();
    s.window = None;
    s.view = None;
    drop(s);
    window.remove_window();
}

pub(crate) fn window_origin_at_cursor(
    cursor_x: f64,
    cursor_y: f64,
    win_w: f64,
    win_h: f64,
    frame: (f64, f64, f64, f64),
) -> (f64, f64) {
    let (fx, fy, fw, fh) = frame;
    let x = cursor_x.clamp(fx, (fx + fw - win_w).max(fx));
    let y = (cursor_y - win_h).clamp(fy, (fy + fh - win_h).max(fy));
    (x, y)
}

fn visible_frame_containing(x: f64, y: f64) -> Option<(f64, f64, f64, f64)> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSScreen;
    let mtm = MainThreadMarker::new()?;
    let screens = NSScreen::screens(mtm);
    for screen in screens.iter() {
        let f = screen.frame();
        if x >= f.origin.x
            && x < f.origin.x + f.size.width
            && y >= f.origin.y
            && y < f.origin.y + f.size.height
        {
            let v = screen.visibleFrame();
            return Some((v.origin.x, v.origin.y, v.size.width, v.size.height));
        }
    }
    if let Some(main) = NSScreen::mainScreen(mtm) {
        let v = main.visibleFrame();
        return Some((v.origin.x, v.origin.y, v.size.width, v.size.height));
    }
    None
}

fn panel_bounds(cx: &mut App, shared: &SharedRef) -> Bounds<Pixels> {
    let w = shared.borrow().settings.picker_width();
    let h = ui_picker::PICKER_HEIGHT;
    let win_size = size(px(w), px(h));
    let mode = shared.borrow().settings.window_position.clone();
    if mode == "center" {
        return Bounds::centered(None, win_size, cx);
    }
    let pt = objc2_app_kit::NSEvent::mouseLocation();
    match visible_frame_containing(pt.x, pt.y) {
        Some(frame) => {
            let (ox, oy) = window_origin_at_cursor(pt.x, pt.y, w as f64, h as f64, frame);
            Bounds::new(Point::new(px(ox as f32), px(oy as f32)), win_size)
        }
        None => Bounds::centered(None, win_size, cx),
    }
}

pub(crate) fn apply_dock_icon_setting(show_dock: bool) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(if show_dock {
        NSApplicationActivationPolicy::Regular
    } else {
        NSApplicationActivationPolicy::Accessory
    });
}

fn key_to_code(key: &str) -> Option<global_hotkey::hotkey::Code> {
    use global_hotkey::hotkey::Code;
    Some(match key {
        "up" => Code::ArrowUp,
        "down" => Code::ArrowDown,
        "left" => Code::ArrowLeft,
        "right" => Code::ArrowRight,
        "home" => Code::Home,
        "end" => Code::End,
        "pageup" => Code::PageUp,
        "pagedown" => Code::PageDown,
        "escape" => Code::Escape,
        "enter" | "return" => Code::Enter,
        "space" => Code::Space,
        "tab" => Code::Tab,
        "backspace" => Code::Backspace,
        "delete" => Code::Delete,
        _ => {
            if let Some(rest) = key.strip_prefix('f') {
                return match rest {
                    "1" => Some(Code::F1),
                    "2" => Some(Code::F2),
                    "3" => Some(Code::F3),
                    "4" => Some(Code::F4),
                    "5" => Some(Code::F5),
                    "6" => Some(Code::F6),
                    "7" => Some(Code::F7),
                    "8" => Some(Code::F8),
                    "9" => Some(Code::F9),
                    "10" => Some(Code::F10),
                    "11" => Some(Code::F11),
                    "12" => Some(Code::F12),
                    _ => None,
                };
            }
            let mut chars = key.chars();
            let c = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            match c {
                'a' => Code::KeyA,
                'b' => Code::KeyB,
                'c' => Code::KeyC,
                'd' => Code::KeyD,
                'e' => Code::KeyE,
                'f' => Code::KeyF,
                'g' => Code::KeyG,
                'h' => Code::KeyH,
                'i' => Code::KeyI,
                'j' => Code::KeyJ,
                'k' => Code::KeyK,
                'l' => Code::KeyL,
                'm' => Code::KeyM,
                'n' => Code::KeyN,
                'o' => Code::KeyO,
                'p' => Code::KeyP,
                'q' => Code::KeyQ,
                'r' => Code::KeyR,
                's' => Code::KeyS,
                't' => Code::KeyT,
                'u' => Code::KeyU,
                'v' => Code::KeyV,
                'w' => Code::KeyW,
                'x' => Code::KeyX,
                'y' => Code::KeyY,
                'z' => Code::KeyZ,
                '0' => Code::Digit0,
                '1' => Code::Digit1,
                '2' => Code::Digit2,
                '3' => Code::Digit3,
                '4' => Code::Digit4,
                '5' => Code::Digit5,
                '6' => Code::Digit6,
                '7' => Code::Digit7,
                '8' => Code::Digit8,
                '9' => Code::Digit9,
                _ => return None,
            }
        }
    })
}

fn combo_to_hotkey(combo: &str) -> Option<global_hotkey::hotkey::HotKey> {
    use global_hotkey::hotkey::{HotKey, Modifiers};
    let (mods, key) = settings::parse_combo(combo)?;
    let mut m = Modifiers::empty();
    if mods.ctrl {
        m |= Modifiers::CONTROL;
    }
    if mods.alt {
        m |= Modifiers::ALT;
    }
    if mods.shift {
        m |= Modifiers::SHIFT;
    }
    if mods.cmd {
        m |= Modifiers::META;
    }
    Some(HotKey::new(Some(m), key_to_code(&key)?))
}

fn reregister_hotkey(shared: &SharedRef) {
    let (combo, main_combo) = {
        let s = shared.borrow();
        (
            s.settings.hotkey.clone(),
            s.settings.main_window_hotkey.clone(),
        )
    };
    let mut s = shared.borrow_mut();
    if s.applied_hotkey_combo == combo && s.current_hotkey.is_some() {
        return;
    }
    if s.hotkey_manager.is_none() {
        match global_hotkey::GlobalHotKeyManager::new() {
            Ok(m) => s.hotkey_manager = Some(m),
            Err(e) => {
                s.hotkey_status = format!("快捷键管理器初始化失败: {e:?}");
                s.applied_hotkey_combo = combo;
                return;
            }
        }
    }
    if let Some(old) = s.current_hotkey.take() {
        if let Some(m) = &s.hotkey_manager {
            let _ = m.unregister(old);
        }
    }
    if s.main_hotkey.is_none() {
        if let Some(hk) = combo_to_hotkey(&main_combo) {
            if let Some(m) = &s.hotkey_manager {
                if m.register(hk).is_ok() {
                    s.main_hotkey = Some(hk);
                }
            }
        }
    }
    match combo_to_hotkey(&combo) {
        Some(hk) => {
            let manager = s.hotkey_manager.as_ref().unwrap();
            match manager.register(hk) {
                Ok(()) => {
                    s.current_hotkey = Some(hk);
                    s.hotkey_status = format!("已注册 {}", settings::pretty_combo(&combo));
                }
                Err(e) => {
                    s.hotkey_status = format!("注册失败（可能被其他应用占用）: {e:?}");
                }
            }
        }
        None => {
            s.hotkey_status = "快捷键组合无效".to_string();
        }
    }
    s.applied_hotkey_combo = combo;
}

fn configure_popup_panel(position_mode: &str) {
    use objc2::runtime::{AnyObject, Bool};
    use objc2::{class, msg_send};
    use objc2_foundation::{NSPoint, NSRect};
    let pt = objc2_app_kit::NSEvent::mouseLocation();
    let frame_opt = visible_frame_containing(pt.x, pt.y);
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if app.is_null() {
            return;
        }
        let windows: *mut AnyObject = msg_send![app, windows];
        if windows.is_null() {
            return;
        }
        let count: usize = msg_send![windows, count];
        for i in 0..count {
            let win: *mut AnyObject = msg_send![windows, objectAtIndex: i];
            if win.is_null() {
                continue;
            }
            let is_panel: Bool = msg_send![win, isKindOfClass: class!(NSPanel)];
            if is_panel == Bool::YES {
                if let Some((fx, fy, fw, fh)) = frame_opt {
                    let cur: NSRect = msg_send![win, frame];
                    let (ox, oy) = if position_mode == "center" {
                        (
                            fx + ((fw - cur.size.width) / 2.0).max(0.0),
                            fy + ((fh - cur.size.height) / 2.0).max(0.0),
                        )
                    } else {
                        window_origin_at_cursor(
                            pt.x,
                            pt.y,
                            cur.size.width,
                            cur.size.height,
                            (fx, fy, fw, fh),
                        )
                    };
                    let _: () = msg_send![win, setFrameOrigin: NSPoint::new(ox, oy)];
                }
                let _: () = msg_send![win, setHidesOnDeactivate: Bool::NO];
                let _: () = msg_send![win, orderFrontRegardless];
                let _: () =
                    msg_send![win, makeKeyAndOrderFront: std::ptr::null_mut::<AnyObject>()];
            }
        }
    }
}

fn toggle_window(cx: &mut App, shared: SharedRef) {
    let existing = shared.borrow_mut().window.take();
    if let Some(handle) = existing {
        let updated = handle.update(cx, |_, window, _| {
            window.remove_window();
        });
        if updated.is_ok() {
            let mut s = shared.borrow_mut();
            s.view = None;
            return;
        }
    }
    let bounds = panel_bounds(cx, &shared);
    let position_mode = shared.borrow().settings.window_position.clone();
    let shared_for_view = shared.clone();
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            kind: WindowKind::PopUp,
            window_background: WindowBackgroundAppearance::Blurred,
            focus: true,
            show: true,
            titlebar: None,
            ..Default::default()
        },
        move |window, cx| {
            shared_for_view.borrow_mut().window = Some(window.window_handle());
            let view = cx.new(|cx| ClipboardView::new(window, cx, shared_for_view.clone()));
            window.focus(&view.read(cx).input.read(cx).focus_handle(cx), cx);
            shared_for_view.borrow_mut().view = Some(view.downgrade());
            configure_popup_panel(&position_mode);
            view
        },
    )
    .detach_and_log_err(cx);
}

fn toggle_main_window(cx: &mut App, shared: SharedRef) {
    let existing = shared.borrow_mut().main_window.take();
    if let Some(handle) = existing {
        if handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok()
        {
            shared.borrow_mut().main_window = Some(handle);
            cx.activate(true);
            return;
        }
    }
    let bounds = Bounds::centered(None, size(px(1080.0), px(700.0)), cx);
    let sh = shared.clone();
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_background: WindowBackgroundAppearance::Blurred,
            titlebar: Some(TitlebarOptions {
                title: Some("浮鸭 Puddle".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            ..Default::default()
        },
        move |window, cx| {
            let view = cx.new(|cx| MainWindowView::new(window, cx, sh.clone()));
            sh.borrow_mut().main_window = Some(window.window_handle());
            sh.borrow_mut().main_view = Some(view.downgrade());
            view
        },
    )
    .detach_and_log_err(cx);
    cx.activate(true);
}

fn open_settings_window(cx: &mut App, shared: SharedRef) {
    let existing = shared.borrow_mut().settings_window.take();
    if let Some(handle) = existing {
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            shared.borrow_mut().settings_window = Some(handle);
            cx.activate(true);
            return;
        }
    }
    let bounds = Bounds::centered(None, size(px(780.0), px(580.0)), cx);
    let sh = shared.clone();
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_background: WindowBackgroundAppearance::Blurred,
            titlebar: Some(TitlebarOptions {
                title: None,
                appears_transparent: true,
                traffic_light_position: None,
            }),
            ..Default::default()
        },
        move |window, cx| {
            let view = cx.new(|cx| SettingsView::new(window, cx, sh.clone()));
            sh.borrow_mut().settings_window = Some(window.window_handle());
            view
        },
    )
    .detach_and_log_err(cx);
    cx.activate(true);
}

pub(crate) fn bind_clipboard_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(
            "cmd-backspace",
            Unbind("input::DeleteToBeginningOfLine".into()),
            Some("Input"),
        ),
        KeyBinding::new("escape", Unbind("input::Escape".into()), Some("Input")),
        KeyBinding::new("tab", Unbind("input::Tab".into()), Some("Input")),
    ]);
    cx.bind_keys([
        KeyBinding::new("up", SelectUp, Some("ClipboardView")),
        KeyBinding::new("down", SelectDown, Some("ClipboardView")),
        KeyBinding::new("enter", ConfirmSelection, Some("ClipboardView")),
        KeyBinding::new("shift-enter", ConfirmPlainText, Some("ClipboardView")),
        KeyBinding::new("escape", CloseWindow, Some("ClipboardView")),
        KeyBinding::new("cmd-backspace", DeleteSelected, Some("ClipboardView")),
        KeyBinding::new("cmd-p", TogglePinSelected, Some("ClipboardView")),
        KeyBinding::new("cmd-shift-delete", ClearHistory, Some("ClipboardView")),
        KeyBinding::new("cmd-,", OpenSettings, Some("ClipboardView")),
        KeyBinding::new("cmd-shift-m", OpenMainWindow, Some("ClipboardView")),
        KeyBinding::new("cmd-y", TogglePreview, Some("ClipboardView")),
        KeyBinding::new("tab", CycleFilter, Some("ClipboardView")),
        KeyBinding::new("cmd-1", QuickPick1, Some("ClipboardView")),
        KeyBinding::new("cmd-2", QuickPick2, Some("ClipboardView")),
        KeyBinding::new("cmd-3", QuickPick3, Some("ClipboardView")),
        KeyBinding::new("cmd-4", QuickPick4, Some("ClipboardView")),
        KeyBinding::new("cmd-5", QuickPick5, Some("ClipboardView")),
        KeyBinding::new("cmd-6", QuickPick6, Some("ClipboardView")),
        KeyBinding::new("cmd-7", QuickPick7, Some("ClipboardView")),
        KeyBinding::new("up", SelectUp, Some("MainWindowView")),
        KeyBinding::new("down", SelectDown, Some("MainWindowView")),
        KeyBinding::new("enter", ConfirmSelection, Some("MainWindowView")),
        KeyBinding::new("shift-enter", ConfirmPlainText, Some("MainWindowView")),
        KeyBinding::new("cmd-backspace", DeleteSelected, Some("MainWindowView")),
        KeyBinding::new("cmd-p", TogglePinSelected, Some("MainWindowView")),
        KeyBinding::new("cmd-f", FocusSearch, Some("MainWindowView")),
        KeyBinding::new("cmd-,", OpenSettings, Some("MainWindowView")),
    ]);
}

fn acquire_single_instance_lock(dir: &std::path::Path) -> bool {
    let lock_path = dir.join("instance.pid");
    let _ = std::fs::create_dir_all(dir);
    for _attempt in 0..2 {
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(mut file) => {
                use std::io::Write;
                let _ = write!(file, "{}", std::process::id());
                return true;
            }
            Err(_) => {
                let alive = std::fs::read_to_string(&lock_path)
                    .ok()
                    .and_then(|text| text.trim().parse::<i32>().ok())
                    .map(|pid| {
                        pid != std::process::id() as i32
                            && std::process::Command::new("/bin/kill")
                                .args(["-0", &pid.to_string()])
                                .status()
                                .map(|s| s.success())
                                .unwrap_or(false)
                    })
                    .unwrap_or(false);
                if alive {
                    return false;
                }
                let _ = std::fs::remove_file(&lock_path);
            }
        }
    }
    false
}

fn notify_all_views(shared: &SharedRef, cx: &mut AsyncApp) {
    let (picker_weak, main_weak) = {
        let s = shared.borrow();
        (s.view.clone(), s.main_view.clone())
    };
    if let Some(weak) = picker_weak {
        let _ = weak.update(cx, |view, cx| view.reload(cx));
    }
    if let Some(weak) = main_weak {
        let _ = weak.update(cx, |view, cx| view.reload(cx));
    }
}

fn main() {
    let dir = data_dir();
    if !acquire_single_instance_lock(&dir) {
        eprintln!("another Puddle instance is already running, exiting");
        return;
    }
    let settings_path = dir.join("settings.json");
    let loaded_settings = settings::Settings::load(&settings_path);
    let shared: SharedRef = Rc::new(RefCell::new(Shared::new(
        dir.join("history.sqlite3"),
        dir.join("images"),
        settings_path,
        loaded_settings,
    )));

    let shared_run = shared.clone();
    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        bind_clipboard_keys(cx);
        {
            let s = shared_run.borrow();
            apply_dock_icon_setting(s.settings.show_dock_icon);
        }
        if shared_run.borrow().settings.show_status_bar {
            let (paused, plain) = {
                let s = shared_run.borrow();
                (s.settings.paused, s.settings.plain_text_mode)
            };
            shared_run.borrow_mut().status_bar = statusbar::install(paused, plain);
        }
        reregister_hotkey(&shared_run);
        eprintln!(
            "Puddle started, hotkey: {}",
            shared_run.borrow().hotkey_status
        );

        let watcher_shared = shared_run.clone();
        cx.spawn(|cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let mut last_seen = Pasteboard::change_count();
                let mut tick = 0u32;
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(250))
                        .await;
                    tick += 1;

                    if statusbar::take_toggle() {
                        let s = watcher_shared.clone();
                        cx.update(|app| toggle_window(app, s));
                    }
                    if statusbar::take_main_window() {
                        let s = watcher_shared.clone();
                        cx.update(|app| toggle_main_window(app, s));
                    }
                    if statusbar::take_settings() {
                        let s = watcher_shared.clone();
                        cx.update(|app| open_settings_window(app, s));
                    }
                    if statusbar::take_toggle_pause() {
                        let (paused, plain, settings_clone, path) = {
                            let mut s = watcher_shared.borrow_mut();
                            s.settings.paused = !s.settings.paused;
                            s.reload_pending = true;
                            (
                                s.settings.paused,
                                s.settings.plain_text_mode,
                                s.settings.clone(),
                                s.settings_path.clone(),
                            )
                        };
                        let _ = settings_clone.save(&path);
                        if let Some(bar) = &watcher_shared.borrow().status_bar {
                            bar.sync_state(paused, plain);
                        }
                    }
                    if statusbar::take_toggle_plain_text() {
                        let (paused, plain, settings_clone, path) = {
                            let mut s = watcher_shared.borrow_mut();
                            s.settings.plain_text_mode = !s.settings.plain_text_mode;
                            s.reload_pending = true;
                            (
                                s.settings.paused,
                                s.settings.plain_text_mode,
                                s.settings.clone(),
                                s.settings_path.clone(),
                            )
                        };
                        let _ = settings_clone.save(&path);
                        if let Some(bar) = &watcher_shared.borrow().status_bar {
                            bar.sync_state(paused, plain);
                        }
                    }
                    if statusbar::take_clear_history() {
                        let (db_path, images_dir) = {
                            let s = watcher_shared.borrow();
                            (s.db_path.clone(), s.images_dir.clone())
                        };
                        if let Ok(store) = Store::open(&db_path, images_dir) {
                            let _ = store.clear_unpinned();
                        }
                        watcher_shared.borrow_mut().reload_pending = true;
                    }

                    {
                        let combo_now = watcher_shared.borrow().settings.hotkey.clone();
                        let applied = watcher_shared.borrow().applied_hotkey_combo.clone();
                        if combo_now != applied {
                            let s = watcher_shared.clone();
                            cx.update(|_| reregister_hotkey(&s));
                        }
                    }

                    if watcher_shared.borrow().reload_pending {
                        watcher_shared.borrow_mut().reload_pending = false;
                        notify_all_views(&watcher_shared, &mut cx);
                    }

                    let (picker_id, main_id) = {
                        let s = watcher_shared.borrow();
                        (
                            s.current_hotkey.map(|h| h.id()),
                            s.main_hotkey.map(|h| h.id()),
                        )
                    };
                    let mut toggle_picker_req = false;
                    let mut toggle_main_req = false;
                    while let Ok(ev) = global_hotkey::GlobalHotKeyEvent::receiver().try_recv() {
                        if ev.state == global_hotkey::HotKeyState::Pressed {
                            if Some(ev.id) == main_id {
                                toggle_main_req = true;
                            } else if Some(ev.id) == picker_id || picker_id.is_none() {
                                toggle_picker_req = true;
                            }
                        }
                    }
                    if toggle_picker_req {
                        let s = watcher_shared.clone();
                        cx.update(|app| toggle_window(app, s));
                    }
                    if toggle_main_req {
                        let s = watcher_shared.clone();
                        cx.update(|app| toggle_main_window(app, s));
                    }

                    if tick % 2 != 0 {
                        continue;
                    }
                    if watcher_shared.borrow().settings.paused {
                        last_seen = Pasteboard::change_count();
                        continue;
                    }
                    let current = Pasteboard::change_count();
                    let self_write = watcher_shared.borrow().self_write_count;
                    if current == last_seen || current == self_write {
                        last_seen = current;
                        continue;
                    }
                    last_seen = current;
                    let Some(captured) = Pasteboard::capture() else {
                        continue;
                    };
                    let (src_app, src_bundle) = Pasteboard::frontmost_app();
                    let (db_path, images_dir, max_items, ignored_apps) = {
                        let s = watcher_shared.borrow();
                        (
                            s.db_path.clone(),
                            s.images_dir.clone(),
                            s.settings.max_items as i64,
                            s.settings.ignored_apps.clone(),
                        )
                    };
                    if let Some(bundle) = &src_bundle {
                        if ignored_apps.iter().any(|a| a == bundle) {
                            continue;
                        }
                    }
                    let mut store = match Store::open_with_max(&db_path, images_dir, max_items) {
                        Ok(s) => s,
                        Err(e) => {
                            eprintln!("capture store open failed: {e}");
                            continue;
                        }
                    };
                    if let Err(e) =
                        store.insert_captured(&captured, src_app.as_deref(), src_bundle.as_deref())
                    {
                        eprintln!("capture insert failed: {e}");
                        continue;
                    }
                    notify_all_views(&watcher_shared, &mut cx);
                }
            }
        })
        .detach();

        toggle_window(cx, shared_run.clone());
    });
}
