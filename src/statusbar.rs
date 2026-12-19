use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, Sel};
use objc2::{define_class, extern_methods, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem};
use objc2_foundation::{NSData, NSSize, NSString};
use std::sync::atomic::{AtomicBool, Ordering};

static PENDING_TOGGLE: AtomicBool = AtomicBool::new(false);
static PENDING_MAIN_WINDOW: AtomicBool = AtomicBool::new(false);
static PENDING_SETTINGS: AtomicBool = AtomicBool::new(false);
static PENDING_TOGGLE_PAUSE: AtomicBool = AtomicBool::new(false);
static PENDING_TOGGLE_PLAIN_TEXT: AtomicBool = AtomicBool::new(false);
static PENDING_CLEAR_HISTORY: AtomicBool = AtomicBool::new(false);

pub fn request_toggle() {
    PENDING_TOGGLE.store(true, Ordering::SeqCst);
}

pub fn request_main_window() {
    PENDING_MAIN_WINDOW.store(true, Ordering::SeqCst);
}

pub fn request_settings() {
    PENDING_SETTINGS.store(true, Ordering::SeqCst);
}

pub fn request_toggle_pause() {
    PENDING_TOGGLE_PAUSE.store(true, Ordering::SeqCst);
}

pub fn request_toggle_plain_text() {
    PENDING_TOGGLE_PLAIN_TEXT.store(true, Ordering::SeqCst);
}

pub fn request_clear_history() {
    PENDING_CLEAR_HISTORY.store(true, Ordering::SeqCst);
}

pub fn take_toggle() -> bool {
    PENDING_TOGGLE.swap(false, Ordering::SeqCst)
}

pub fn take_main_window() -> bool {
    PENDING_MAIN_WINDOW.swap(false, Ordering::SeqCst)
}

pub fn take_settings() -> bool {
    PENDING_SETTINGS.swap(false, Ordering::SeqCst)
}

pub fn take_toggle_pause() -> bool {
    PENDING_TOGGLE_PAUSE.swap(false, Ordering::SeqCst)
}

pub fn take_toggle_plain_text() -> bool {
    PENDING_TOGGLE_PLAIN_TEXT.swap(false, Ordering::SeqCst)
}

pub fn take_clear_history() -> bool {
    PENDING_CLEAR_HISTORY.swap(false, Ordering::SeqCst)
}

define_class!(
    #[unsafe(super(NSObject))]
    struct StatusTarget;

    impl StatusTarget {
        #[unsafe(method(showPanel:))]
        fn show_panel(&self, _sender: Option<&AnyObject>) {
            request_toggle();
        }

        #[unsafe(method(showMainWindow:))]
        fn show_main_window(&self, _sender: Option<&AnyObject>) {
            request_main_window();
        }

        #[unsafe(method(togglePause:))]
        fn toggle_pause(&self, _sender: Option<&AnyObject>) {
            request_toggle_pause();
        }

        #[unsafe(method(togglePlainText:))]
        fn toggle_plain_text(&self, _sender: Option<&AnyObject>) {
            request_toggle_plain_text();
        }

        #[unsafe(method(clearHistory:))]
        fn clear_history(&self, _sender: Option<&AnyObject>) {
            request_clear_history();
        }

        #[unsafe(method(showSettings:))]
        fn show_settings(&self, _sender: Option<&AnyObject>) {
            request_settings();
        }

        #[unsafe(method(quitApp:))]
        fn quit_app(&self, _sender: Option<&AnyObject>) {
            std::process::exit(0);
        }
    }
);

impl StatusTarget {
    extern_methods! {
        #[unsafe(method(new))]
        fn new() -> Retained<Self>;
    }
}

pub struct StatusBar {
    item: Retained<NSStatusItem>,
    _target: Retained<StatusTarget>,
    _menu: Retained<NSMenu>,
    pause_item: Retained<NSMenuItem>,
    plain_item: Retained<NSMenuItem>,
}

impl StatusBar {
    pub fn set_visible(&self, visible: bool) {
        self.item.setVisible(visible);
    }

    pub fn sync_state(&self, paused: bool, plain_text_mode: bool) {
        let pause_title = if paused {
            "恢复监听（已暂停）"
        } else {
            "暂停监听（监听中）"
        };
        self.pause_item
            .setTitle(&NSString::from_str(pause_title));
        let plain_title = if plain_text_mode {
            "✓ 纯文本粘贴模式"
        } else {
            "纯文本粘贴模式"
        };
        self.plain_item
            .setTitle(&NSString::from_str(plain_title));
    }
}

fn menu_item(
    mtm: MainThreadMarker,
    title: &str,
    action_name: &str,
    target: &StatusTarget,
) -> Retained<NSMenuItem> {
    let cname = std::ffi::CString::new(action_name).unwrap();
    let sel = Sel::register(&cname);
    unsafe {
        let item = NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            Some(sel),
            &NSString::from_str(""),
        );
        item.setTarget(Some(target));
        item
    }
}

pub fn install(paused: bool, plain_text_mode: bool) -> Option<StatusBar> {
    let mtm = MainThreadMarker::new()?;
    let bar = NSStatusBar::systemStatusBar();
    let item = bar.statusItemWithLength(-1.0);
    if let Some(button) = item.button(mtm) {
        let data = NSData::from_vec(include_bytes!("../assets/menubar-duck@2x.png").to_vec());
        if let Some(img) = NSImage::initWithData(NSImage::alloc(), &data) {
            img.setTemplate(true);
            img.setSize(NSSize::new(18.0, 18.0));
            button.setImage(Some(&img));
        }
    }
    let target = StatusTarget::new();
    let menu = NSMenu::init(NSMenu::alloc(mtm));
    menu.addItem(&menu_item(
        mtm,
        "打开快速选单 (⇧⌘V)",
        "showPanel:",
        &target,
    ));
    menu.addItem(&menu_item(
        mtm,
        "打开主窗口 (⇧⌘M)",
        "showMainWindow:",
        &target,
    ));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    let pause_item = menu_item(mtm, "暂停监听（监听中）", "togglePause:", &target);
    let plain_item = menu_item(mtm, "纯文本粘贴模式", "togglePlainText:", &target);
    menu.addItem(&pause_item);
    menu.addItem(&plain_item);
    menu.addItem(&menu_item(mtm, "清空最近历史", "clearHistory:", &target));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&menu_item(mtm, "偏好设置… (⌘,)", "showSettings:", &target));
    menu.addItem(&menu_item(mtm, "退出 Puddle (⌘Q)", "quitApp:", &target));
    item.setMenu(Some(&menu));
    let status = StatusBar {
        item,
        _target: target,
        _menu: menu,
        pause_item,
        plain_item,
    };
    status.sync_state(paused, plain_text_mode);
    Some(status)
}
