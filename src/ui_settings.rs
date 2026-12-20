use crate::settings;
use crate::store::Store;
use crate::theme::{AccentTheme, AppearanceMode, Palette};
use crate::{apply_dock_icon_setting, SharedRef};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsTab {
    General,
    Appearance,
    Shortcuts,
    Privacy,
}

impl SettingsTab {
    const ALL: [SettingsTab; 4] = [
        Self::General,
        Self::Appearance,
        Self::Shortcuts,
        Self::Privacy,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::General => "通用",
            Self::Appearance => "外观",
            Self::Shortcuts => "快捷键",
            Self::Privacy => "隐私",
        }
    }
}

pub struct SettingsView {
    shared: SharedRef,
    focus_handle: FocusHandle,
    active_tab: SettingsTab,
    pub(crate) recording: bool,
    max_input: Entity<InputState>,
    ignore_input: Entity<InputState>,
    status_msg: Option<String>,
}

impl SettingsView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>, shared: SharedRef) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let max_text = shared.borrow().settings.max_items.to_string();
        let max_input = cx.new(|cx| InputState::new(window, cx).placeholder("1000"));
        max_input.update(cx, |state, cx| state.replace_all(max_text, window, cx));
        let ignore_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("例如 com.apple.Terminal"));
        Self {
            shared,
            focus_handle,
            active_tab: SettingsTab::Appearance,
            recording: false,
            max_input,
            ignore_input,
            status_msg: None,
        }
    }

    fn persist(&mut self, cx: &mut Context<Self>) {
        let (settings, path, paused, plain) = {
            let mut s = self.shared.borrow_mut();
            s.reload_pending = true;
            (
                s.settings.clone(),
                s.settings_path.clone(),
                s.settings.paused,
                s.settings.plain_text_mode,
            )
        };
        if let Err(e) = settings.save(&path) {
            self.status_msg = Some(format!("保存设置失败：{e}"));
        }
        if let Some(bar) = &self.shared.borrow().status_bar {
            bar.sync_state(paused, plain);
        }
        cx.notify();
    }

    pub(crate) fn update_setting(
        &mut self,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut settings::Settings),
    ) {
        {
            let mut s = self.shared.borrow_mut();
            f(&mut s.settings);
        }
        self.persist(cx);
    }

    fn toggle_login(&mut self, cx: &mut Context<Self>) {
        let enabled = !self.shared.borrow().settings.launch_at_login;
        let exe = std::env::current_exe().unwrap_or_default();
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        match settings::apply_login_item(enabled, &exe, &home) {
            Ok(()) => {
                self.status_msg = Some(if enabled {
                    "开机自启已开启".into()
                } else {
                    "开机自启已关闭".into()
                });
                self.update_setting(cx, |s| s.launch_at_login = enabled);
            }
            Err(e) => {
                self.status_msg = Some(e);
                cx.notify();
            }
        }
    }

    fn toggle_status_bar(&mut self, cx: &mut Context<Self>) {
        let enabled = !self.shared.borrow().settings.show_status_bar;
        self.update_setting(cx, |s| s.show_status_bar = enabled);
        let (paused, plain) = {
            let s = self.shared.borrow();
            (s.settings.paused, s.settings.plain_text_mode)
        };
        if let Some(bar) = &self.shared.borrow().status_bar {
            bar.set_visible(enabled);
        } else if enabled {
            self.shared.borrow_mut().status_bar = crate::statusbar::install(paused, plain);
        }
    }

    fn toggle_dock(&mut self, cx: &mut Context<Self>) {
        let enabled = !self.shared.borrow().settings.show_dock_icon;
        self.update_setting(cx, |s| s.show_dock_icon = enabled);
        apply_dock_icon_setting(enabled);
    }

    fn save_max(&mut self, cx: &mut Context<Self>) {
        let text = self.max_input.read(cx).value().to_string();
        let Ok(parsed) = text.trim().parse::<u64>() else {
            self.status_msg = Some("条数无效，请输入整数".to_string());
            cx.notify();
            return;
        };
        let clamped = parsed.clamp(50, 100000);
        self.update_setting(cx, |s| s.max_items = clamped);
        let (db_path, images_dir) = {
            let s = self.shared.borrow();
            (s.db_path.clone(), s.images_dir.clone())
        };
        if let Ok(mut store) = Store::open_with_max(&db_path, images_dir, clamped as i64) {
            let _ = store.prune_now();
        }
        self.status_msg = Some(format!("历史上限已设为 {clamped} 条"));
        cx.notify();
    }

    fn clear_history(&mut self, cx: &mut Context<Self>) {
        let (db_path, images_dir) = {
            let s = self.shared.borrow();
            (s.db_path.clone(), s.images_dir.clone())
        };
        if let Ok(store) = Store::open(&db_path, images_dir) {
            let _ = store.clear_unpinned();
        }
        self.shared.borrow_mut().reload_pending = true;
        self.status_msg = Some("已清空未置顶历史".to_string());
        cx.notify();
    }

    fn add_ignore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.ignore_input.read(cx).value().trim().to_string();
        if text.is_empty() || text.contains(char::is_whitespace) {
            self.status_msg = Some("包标识不能为空，也不能带空格".to_string());
            cx.notify();
            return;
        }
        let mut added = false;
        self.update_setting(cx, |s| {
            if !s.ignored_apps.iter().any(|a| a == &text) {
                s.ignored_apps.push(text.clone());
                added = true;
            }
        });
        if added {
            let input = self.ignore_input.clone();
            input.update(cx, |state, cx| state.replace_all("", window, cx));
            self.status_msg = Some("已加入忽略名单".to_string());
            cx.notify();
        }
    }

    fn remove_ignore(&mut self, cx: &mut Context<Self>, idx: usize) {
        self.update_setting(cx, |s| {
            if idx < s.ignored_apps.len() {
                s.ignored_apps.remove(idx);
            }
        });
    }
}

fn switch_el(on: bool, pal: Palette) -> Div {
    let track = if on { pal.accent } else { pal.switch_off_bg };
    div()
        .w(px(42.0))
        .h(px(24.0))
        .flex()
        .flex_row()
        .items_center()
        .when(on, |d| d.justify_end())
        .when(!on, |d| d.justify_start())
        .rounded_full()
        .bg(track)
        .px(px(3.0))
        .child(div().size(px(18.0)).rounded_full().bg(rgb(0xffffff)))
}

fn card_box(pal: Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(px(12.0))
        .bg(pal.card_bg)
        .border_1()
        .border_color(pal.glass_border)
        .shadow_sm()
}

fn preview_mini_card(title: &str, dark: bool, accent: AccentTheme) -> Div {
    let p = Palette::for_mode(dark, accent);
    div()
        .flex_1()
        .flex()
        .flex_col()
        .rounded(px(12.0))
        .bg(p.sidebar_bg)
        .border_1()
        .border_color(p.glass_border)
        .shadow_sm()
        .overflow_hidden()
        .child(div().h(px(1.0)).w_full().bg(p.glass_highlight))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(div().text_xs().text_color(p.text_primary).child(title.to_string()))
                        .child(
                            div()
                                .px_2()
                                .py(px(1.0))
                                .rounded_full()
                                .bg(p.accent_soft)
                                .text_xs()
                                .text_color(p.accent)
                                .child(accent.label()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py(px(5.0))
                        .rounded(px(8.0))
                        .bg(p.card_selected)
                        .border_1()
                        .border_color(p.card_selected_border)
                        .child(
                            div()
                                .w(px(16.0))
                                .h(px(16.0))
                                .rounded(px(4.0))
                                .bg(p.accent)
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .text_color(p.accent_fg)
                                .child("1"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(p.text_primary)
                                .child("Liquid Glass 实时预览"),
                        ),
                )
                .child(
                    div()
                        .px_2()
                        .py(px(4.0))
                        .rounded(px(8.0))
                        .bg(p.card_bg)
                        .border_1()
                        .border_color(p.glass_border)
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child("https://puddle.app/docs"),
                ),
        )
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (settings, hotkey_status) = {
            let s = self.shared.borrow();
            (s.settings.clone(), s.hotkey_status.clone())
        };
        let pal = Palette::resolve(
            &settings.appearance_mode,
            &settings.accent_theme,
            window.appearance(),
        );
        let active_accent = AccentTheme::from_str(&settings.accent_theme);

        // Left sidebar (separated from content with one quiet tinted-glass rail)
        let mut nav = div()
            .w(px(176.0))
            .h_full()
            .flex()
            .flex_col()
            .pt(px(44.0))
            .px_3()
            .pb_3()
            .gap_1()
            .bg(pal.sidebar_bg)
            .border_r_1()
            .border_color(pal.divider)
            ;

        for tab in SettingsTab::ALL {
            let active = self.active_tab == tab;
            nav = nav.child(
                div()
                    .id(("settings-tab", tab as usize))
                    .px_3()
                    .py(px(8.0))
                    .rounded(px(9.0))
                    .cursor_pointer()
                    .bg(if active {
                        pal.card_selected
                    } else {
                        rgba(0x00000000)
                    })
                    .hover(move |s| s.bg(if active { pal.card_selected } else { pal.card_hover }))
                    .text_sm()
                    .text_color(if active { pal.accent } else { pal.text_primary })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_tab = tab;
                        cx.notify();
                    }))
                    .child(tab.label()),
            );
        }

        // Right content by tab
        let mut content = div()
            .id("settings-content-scroll")
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .pt(px(28.0))
            .px_5()
            .pb_5()
            .gap_4()
            .overflow_y_scroll();

        if let Some(msg) = &self.status_msg {
            content = content.child(
                div()
                    .px_3()
                    .py_2()
                    .rounded(px(9.0))
                    .bg(pal.accent_soft)
                    .text_xs()
                    .text_color(pal.accent)
                    .child(msg.clone()),
            );
        }

        match self.active_tab {
            SettingsTab::Appearance => {
                // Appearance mode 3-card selector
                let modes = [
                    (AppearanceMode::Light, "浅色晶透", "明亮通透玻璃感"),
                    (AppearanceMode::Dark, "深色曜石", "低眩光深色玻璃"),
                    (AppearanceMode::System, "跟随系统", "随 macOS 自动切换"),
                ];
                let mut mode_row = div().flex().flex_row().gap_2();
                for (m, title, desc) in modes {
                    let active = settings.appearance_mode == m.as_str();
                    let val = m.as_str().to_string();
                    mode_row = mode_row.child(
                        div()
                            .id(("mode-card", m as usize))
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .p_3()
                            .rounded(px(10.0))
                            .cursor_pointer()
                            .bg(if active {
                                pal.card_selected
                            } else {
                                pal.panel_bg
                            })
                            .border_1()
                            .border_color(if active {
                                pal.accent
                            } else {
                                pal.glass_border
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let v = val.clone();
                                this.update_setting(cx, |s| s.appearance_mode = v);
                            }))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(if active { pal.accent } else { pal.text_primary })
                                    .child(title),
                            )
                            .child(div().text_xs().text_color(pal.text_muted).child(desc)),
                    );
                }

                // 6 Accent themes
                let mut accent_row = div().flex().flex_row().flex_wrap().gap_3();
                for theme in AccentTheme::ALL {
                    let active = active_accent == theme;
                    let key = theme.as_str().to_string();
                    accent_row = accent_row.child(
                        div()
                            .id(("accent-dot", theme as usize))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let v = key.clone();
                                this.update_setting(cx, |s| s.accent_theme = v);
                            }))
                            .child(
                                div()
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .border_2()
                                    .border_color(if active {
                                        pal.text_primary
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .child(
                                        div()
                                            .w(px(22.0))
                                            .h(px(22.0))
                                            .rounded_full()
                                            .bg(rgb(theme.hex_rgb())),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if active {
                                        pal.text_primary
                                    } else {
                                        pal.text_muted
                                    })
                                    .child(theme.label()),
                            ),
                    );
                }

                content = content
                    .child(div().text_base().text_color(pal.text_primary).child("外观与液态玻璃"))
                    .child(
                        card_box(pal)
                            .child(div().text_sm().text_color(pal.text_primary).child("外观模式"))
                            .child(mode_row),
                    )
                    .child(
                        card_box(pal)
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(pal.text_primary)
                                    .child("主题色（所有窗口统一生效）"),
                            )
                            .child(accent_row),
                    )
                    .child(
                        card_box(pal)
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(pal.text_primary)
                                            .child("快速选单弹出位置"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(2.0))
                                            .p(px(3.0))
                                            .rounded(px(10.0))
                                            .bg(pal.segment_bg)
                                            .border_1()
                                            .border_color(pal.divider)
                                            .child(
                                                div()
                                                    .id("pos-cursor")
                                                    .h(px(26.0))
                                                    .px_3()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(7.0))
                                                    .cursor_pointer()
                                                    .bg(if settings.window_position == "cursor" {
                                                        pal.segment_active_bg
                                                    } else {
                                                        rgba(0x00000000)
                                                    })
                                                    .when(settings.window_position == "cursor", |d| {
                                                        d.border_1().border_color(pal.glass_border)
                                                    })
                                                    .when(settings.window_position != "cursor", |d| {
                                                        d.hover(move |s| s.bg(pal.card_hover))
                                                    })
                                                    .text_xs()
                                                    .text_color(
                                                        if settings.window_position == "cursor" {
                                                            pal.segment_active_fg
                                                        } else {
                                                            pal.text_secondary
                                                        },
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.update_setting(cx, |s| {
                                                            s.window_position =
                                                                "cursor".to_string();
                                                        });
                                                    }))
                                                    .child("跟随光标"),
                                            )
                                            .child(
                                                div()
                                                    .id("pos-center")
                                                    .h(px(26.0))
                                                    .px_3()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(7.0))
                                                    .cursor_pointer()
                                                    .bg(if settings.window_position == "center" {
                                                        pal.segment_active_bg
                                                    } else {
                                                        rgba(0x00000000)
                                                    })
                                                    .when(settings.window_position == "center", |d| {
                                                        d.border_1().border_color(pal.glass_border)
                                                    })
                                                    .when(settings.window_position != "center", |d| {
                                                        d.hover(move |s| s.bg(pal.card_hover))
                                                    })
                                                    .text_xs()
                                                    .text_color(
                                                        if settings.window_position == "center" {
                                                            pal.segment_active_fg
                                                        } else {
                                                            pal.text_secondary
                                                        },
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.update_setting(cx, |s| {
                                                            s.window_position =
                                                                "center".to_string();
                                                        });
                                                    }))
                                                    .child("屏幕居中"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(pal.text_primary)
                                            .child("快速选单宽度"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(2.0))
                                            .p(px(3.0))
                                            .rounded(px(10.0))
                                            .bg(pal.segment_bg)
                                            .border_1()
                                            .border_color(pal.divider)
                                            .child(
                                                div()
                                                    .id("size-compact")
                                                    .h(px(26.0))
                                                    .px_3()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(7.0))
                                                    .cursor_pointer()
                                                    .bg(if settings.picker_size == "compact" {
                                                        pal.segment_active_bg
                                                    } else {
                                                        rgba(0x00000000)
                                                    })
                                                    .when(settings.picker_size == "compact", |d| {
                                                        d.border_1().border_color(pal.glass_border)
                                                    })
                                                    .when(settings.picker_size != "compact", |d| {
                                                        d.hover(move |s| s.bg(pal.card_hover))
                                                    })
                                                    .text_xs()
                                                    .text_color(
                                                        if settings.picker_size == "compact" {
                                                            pal.segment_active_fg
                                                        } else {
                                                            pal.text_secondary
                                                        },
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.update_setting(cx, |s| {
                                                            s.picker_size = "compact".to_string();
                                                        });
                                                    }))
                                                    .child("紧凑 320px"),
                                            )
                                            .child(
                                                div()
                                                    .id("size-standard")
                                                    .h(px(26.0))
                                                    .px_3()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(7.0))
                                                    .cursor_pointer()
                                                    .bg(if settings.picker_size != "compact" {
                                                        pal.segment_active_bg
                                                    } else {
                                                        rgba(0x00000000)
                                                    })
                                                    .when(settings.picker_size != "compact", |d| {
                                                        d.border_1().border_color(pal.glass_border)
                                                    })
                                                    .when(settings.picker_size == "compact", |d| {
                                                        d.hover(move |s| s.bg(pal.card_hover))
                                                    })
                                                    .text_xs()
                                                    .text_color(
                                                        if settings.picker_size != "compact" {
                                                            pal.segment_active_fg
                                                        } else {
                                                            pal.text_secondary
                                                        },
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.update_setting(cx, |s| {
                                                            s.picker_size = "standard".to_string();
                                                        });
                                                    }))
                                                    .child("标准 360px"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(pal.text_primary)
                                                    .child("按 Space 侧边展开预览"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(pal.text_muted)
                                                    .child("快速选单搜索为空时按空格展开右侧预览气泡"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("toggle-space-preview")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let next = !this
                                                    .shared
                                                    .borrow()
                                                    .settings
                                                    .space_preview_enabled;
                                                this.update_setting(cx, |s| {
                                                    s.space_preview_enabled = next;
                                                });
                                            }))
                                            .child(switch_el(settings.space_preview_enabled, pal)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_3()
                            .child(preview_mini_card("浅色晶透预览", false, active_accent))
                            .child(preview_mini_card("深色曜石预览", true, active_accent)),
                    );
            }
            SettingsTab::General => {
                content = content
                    .child(div().text_base().text_color(pal.text_primary).child("通用设置"))
                    .child(
                        card_box(pal)
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(pal.text_primary)
                                                    .child("开机自启动"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(pal.text_muted)
                                                    .child("开机时自动启动"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("toggle-login")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.toggle_login(cx)
                                            }))
                                            .child(switch_el(settings.launch_at_login, pal)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(pal.text_primary)
                                                    .child("菜单栏图标"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(pal.text_muted)
                                                    .child("在菜单栏显示常驻图标"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("toggle-status")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.toggle_status_bar(cx)
                                            }))
                                            .child(switch_el(settings.show_status_bar, pal)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(pal.text_primary)
                                                    .child("在程序坞显示图标"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(pal.text_muted)
                                                    .child("隐藏后仅保留菜单栏图标"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("toggle-dock")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.toggle_dock(cx)
                                            }))
                                            .child(switch_el(settings.show_dock_icon, pal)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(pal.text_primary)
                                                    .child("默认纯文本粘贴模式"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(pal.text_muted)
                                                    .child("回车默认粘贴无格式纯文本"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("toggle-plain-default")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let next = !this
                                                    .shared
                                                    .borrow()
                                                    .settings
                                                    .plain_text_mode;
                                                this.update_setting(cx, |s| {
                                                    s.plain_text_mode = next;
                                                });
                                            }))
                                            .child(switch_el(settings.plain_text_mode, pal)),
                                    ),
                            ),
                    )
                    .child(
                        card_box(pal)
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .w(px(120.0))
                                            .text_sm()
                                            .text_color(pal.text_primary)
                                            .child("最多保留条数"),
                                    )
                                    .child({
                                        let focused = self.max_input.read(cx).focus_handle(cx).is_focused(window);
                                        div()
                                            .flex_1()
                                            .h(px(32.0))
                                            .px_2()
                                            .flex()
                                            .items_center()
                                            .rounded(px(8.0))
                                            .bg(if focused {
                                                pal.input_focus_bg
                                            } else {
                                                pal.input_bg
                                            })
                                            .border_1()
                                            .border_color(if focused {
                                                pal.input_focus_border
                                            } else {
                                                pal.input_border
                                            })
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .child(Input::new(&self.max_input).appearance(false)),
                                            )
                                    })
                                    .child(
                                        div()
                                            .id("save-max")
                                            .h(px(32.0))
                                            .px_4()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(8.0))
                                            .cursor_pointer()
                                            .bg(pal.accent)
                                            .hover(move |s| s.bg(pal.accent_hover))
                                            .active(move |s| s.bg(pal.accent_active))
                                            .text_xs()
                                            .text_color(pal.accent_fg)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.save_max(cx)
                                            }))
                                            .child("保存"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(pal.text_muted)
                                            .child("清空未置顶记录（保留置顶）"),
                                    )
                                    .child(
                                        div()
                                            .id("clear-history")
                                            .h(px(30.0))
                                            .px_3()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(8.0))
                                            .cursor_pointer()
                                            .bg(pal.danger_soft)
                                            .border_1()
                                            .border_color(pal.danger_border)
                                            .hover(move |s| s.bg(pal.danger_hover))
                                            .text_xs()
                                            .text_color(pal.danger)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.clear_history(cx)
                                            }))
                                            .child("清空历史"),
                                    ),
                            ),
                    );
            }
            SettingsTab::Shortcuts => {
                content = content
                    .child(div().text_base().text_color(pal.text_primary).child("快捷键"))
                    .child(
                        card_box(pal)
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(pal.text_primary)
                                                    .child("全局唤出快速选单"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(pal.text_muted)
                                                    .child(hotkey_status),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("recorder")
                                            .h(px(30.0))
                                            .px_3()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(8.0))
                                            .cursor_pointer()
                                            .bg(if self.recording {
                                                pal.accent
                                            } else {
                                                pal.keycap_bg
                                            })
                                            .border_1()
                                            .border_color(if self.recording {
                                                pal.accent
                                            } else {
                                                pal.keycap_border
                                            })
                                            .when(self.recording, |d| {
                                                d.hover(move |s| s.bg(pal.accent_hover))
                                            })
                                            .when(!self.recording, |d| {
                                                d.hover(move |s| s.bg(pal.card_hover))
                                            })
                                            .text_xs()
                                            .text_color(if self.recording {
                                                pal.accent_fg
                                            } else {
                                                pal.text_primary
                                            })
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.recording = true;
                                                cx.notify();
                                            }))
                                            .child(if self.recording {
                                                "按下组合键…（Esc 取消）".to_string()
                                            } else {
                                                settings::pretty_combo(&settings.hotkey)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(pal.text_primary)
                                            .child("打开三栏主窗口"),
                                    )
                                    .child(
                                        div()
                                            .h(px(30.0))
                                            .px_3()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(8.0))
                                            .bg(pal.keycap_bg)
                                            .border_1()
                                            .border_color(pal.keycap_border)
                                            .text_xs()
                                            .text_color(pal.text_secondary)
                                            .child(settings::pretty_combo(
                                                &settings.main_window_hotkey,
                                            )),
                                    ),
                            ),
                    )
                    .child(
                        card_box(pal)
                            .child(div().text_sm().text_color(pal.text_primary).child("内置操作"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.text_secondary)
                                    .child("↑ / ↓ 选择条目 · ↵ 粘贴 · ⇧↵ 纯文本粘贴 · 点击外部关闭"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.text_secondary)
                                    .child("⌘1–⌘7 瞬时选择 · Tab 循环筛选 · Space / ⌘Y 展开预览"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.text_secondary)
                                    .child("⌘P 置顶/取消置顶 · ⌘⌫ 删除选中 · ⌘, 打开设置"),
                            ),
                    );
            }
            SettingsTab::Privacy => {
                let mut ignored_rows = div().flex().flex_col().gap_2();
                for (idx, app) in settings.ignored_apps.iter().enumerate() {
                    ignored_rows = ignored_rows.child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px_3()
                            .py(px(6.0))
                            .rounded(px(8.0))
                            .bg(pal.panel_bg)
                            .border_1()
                            .border_color(pal.divider)
                            .child(div().text_xs().text_color(pal.text_primary).child(app.clone()))
                            .child(
                                div()
                                    .id(("ignore-remove", idx))
                                    .h(px(24.0))
                                    .px_2()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(6.0))
                                    .cursor_pointer()
                                    .bg(pal.danger_soft)
                                    .border_1()
                                    .border_color(pal.danger_border)
                                    .hover(move |s| s.bg(pal.danger_hover))
                                    .text_xs()
                                    .text_color(pal.danger)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.remove_ignore(cx, idx)
                                    }))
                                    .child("移除"),
                            ),
                    );
                }

                content = content
                    .child(div().text_base().text_color(pal.text_primary).child("隐私与过滤"))
                    .child(
                        card_box(pal)
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(pal.text_primary)
                                                    .child("暂停剪贴板监听"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(pal.text_muted)
                                                    .child("开启后暂停记录任何新复制的内容"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("toggle-pause-privacy")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let next = !this.shared.borrow().settings.paused;
                                                this.update_setting(cx, |s| s.paused = next);
                                            }))
                                            .child(switch_el(settings.paused, pal)),
                                    ),
                            ),
                    )
                    .child(
                        card_box(pal)
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(pal.text_primary)
                                    .child("忽略应用名单（Bundle ID）"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.text_muted)
                                    .child("名单内应用复制的内容不会进入历史。密码管理器敏感项与临时剪贴板默认自动跳过。"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap_2()
                                    .items_center()
                                    .child({
                                        let focused = self.ignore_input.read(cx).focus_handle(cx).is_focused(window);
                                        div()
                                            .flex_1()
                                            .h(px(32.0))
                                            .px_2()
                                            .flex()
                                            .items_center()
                                            .rounded(px(8.0))
                                            .bg(if focused {
                                                pal.input_focus_bg
                                            } else {
                                                pal.input_bg
                                            })
                                            .border_1()
                                            .border_color(if focused {
                                                pal.input_focus_border
                                            } else {
                                                pal.input_border
                                            })
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .child(Input::new(&self.ignore_input).appearance(false)),
                                            )
                                    })
                                    .child(
                                        div()
                                            .id("add-ignore")
                                            .h(px(32.0))
                                            .px_4()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(8.0))
                                            .cursor_pointer()
                                            .bg(pal.accent)
                                            .hover(move |s| s.bg(pal.accent_hover))
                                            .active(move |s| s.bg(pal.accent_active))
                                            .text_xs()
                                            .text_color(pal.accent_fg)
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.add_ignore(window, cx)
                                            }))
                                            .child("添加"),
                                    ),
                            )
                            .child(ignored_rows),
                    );
            }
        }

        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _w, cx| {
                if !this.recording {
                    return;
                }
                let ks = &ev.keystroke;
                if ks.key == "escape" {
                    this.recording = false;
                    cx.notify();
                    return;
                }
                if settings::is_modifier_only_key(&ks.key) {
                    return;
                }
                let combo = settings::combo_from_parts(
                    settings::Mods {
                        ctrl: ks.modifiers.control,
                        alt: ks.modifiers.alt,
                        shift: ks.modifiers.shift,
                        cmd: ks.modifiers.platform,
                    },
                    &ks.key,
                );
                this.recording = false;
                this.status_msg = Some(format!("唤出快捷键已设为 {}", settings::pretty_combo(&combo)));
                this.update_setting(cx, |s| s.hotkey = combo);
            }))
            .flex()
            .flex_col()
            .size_full()
            .bg(pal.window_bg)
            .child(div().h(px(1.0)).w_full().bg(pal.glass_highlight))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .child(nav)
                    .child(content),
            )
    }
}
