use crate::model::{now_unix, relative_time, ClipKind, ContentCategory, HistoryItem};
use crate::pasteboard::Pasteboard;
use crate::store::Store;
use crate::theme::Palette;
use crate::{
    close_own_window, ClearHistory, ConfirmPlainText, ConfirmSelection, CycleFilter,
    DeleteSelected, OpenMainWindow, OpenSettings, QuickPick1, QuickPick2, QuickPick3, QuickPick4,
    QuickPick5, QuickPick6, QuickPick7, SelectDown, SelectUp, SharedRef, TogglePinSelected,
    TogglePreview,
};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::*;

const MAX_RENDER_ROWS: usize = 50;
pub const PICKER_HEIGHT: f32 = 388.0;
pub const PREVIEW_PANEL_WIDTH: f32 = 264.0;
pub const PREVIEW_GAP: f32 = 10.0;

pub struct ClipboardView {
    store: Store,
    shared: SharedRef,
    pub(crate) input: Entity<InputState>,
    _input_sub: Subscription,
    _activation_sub: Subscription,
    pub(crate) items: Vec<HistoryItem>,
    pub(crate) selected: usize,
    category: ContentCategory,
    preview_open: bool,
}

impl ClipboardView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>, shared: SharedRef) -> Self {
        let (db_path, images_dir, max_items) = {
            let s = shared.borrow();
            (
                s.db_path.clone(),
                s.images_dir.clone(),
                s.settings.max_items as i64,
            )
        };
        let store =
            Store::open_with_max(&db_path, images_dir, max_items).expect("open history store");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("搜索剪贴板..."));
        window.focus(&input.read(cx).focus_handle(cx), cx);
        let input_sub = cx.subscribe_in(&input, window, |this, state, event, window, cx| {
            match event {
                InputEvent::Change => {
                    let val = state.read(cx).value().to_string();
                    if val == " " && this.shared.borrow().settings.space_preview_enabled {
                        state.update(cx, |s, cx| s.replace_all("", window, cx));
                        this.toggle_preview(window, cx);
                        return;
                    }
                    this.selected = 0;
                    this.reload(cx);
                }
                InputEvent::PressEnter { .. } => {
                    this.selected = 0;
                }
                _ => {}
            }
        });
        let activation_sub = cx.observe_window_activation(window, |this, window, _cx| {
            if !window.is_window_active() {
                let shared = this.shared.clone();
                close_own_window(window, &shared);
            }
        });
        let mut view = Self {
            store,
            shared,
            input,
            _input_sub: input_sub,
            _activation_sub: activation_sub,
            items: Vec::new(),
            selected: 0,
            category: ContentCategory::All,
            preview_open: false,
        };
        view.reload(cx);
        view
    }

    fn query(&self, cx: &Context<Self>) -> String {
        self.input.read(cx).value().to_string()
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let q = self.query(cx);
        match self.store.list(&q) {
            Ok(all) => {
                self.items = all
                    .into_iter()
                    .filter(|it| it.matches_category(self.category))
                    .collect();
            }
            Err(e) => eprintln!("history list failed: {e}"),
        }
        if self.selected >= self.items.len() {
            self.selected = self.items.len().saturating_sub(1);
        }
        cx.notify();
    }

    fn toggle_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.shared.borrow().settings.space_preview_enabled {
            return;
        }
        self.preview_open = !self.preview_open;
        let base_w = self.shared.borrow().settings.picker_width();
        let target_w = if self.preview_open {
            base_w + PREVIEW_GAP + PREVIEW_PANEL_WIDTH
        } else {
            base_w
        };
        window.resize(size(px(target_w), px(PICKER_HEIGHT)));
        cx.notify();
    }

    fn cycle_filter(&mut self, cx: &mut Context<Self>) {
        self.category = self.category.next_in_picker();
        self.selected = 0;
        self.reload(cx);
    }

    fn copy_item(
        &mut self,
        id: i64,
        plain_text: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = self.items.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        let force_plain = plain_text || self.shared.borrow().settings.plain_text_mode;
        let new_count = match item.kind {
            ClipKind::Text => {
                let raw = item.text.as_deref().unwrap_or("");
                if force_plain {
                    Pasteboard::write_text(raw.trim())
                } else {
                    Pasteboard::write_text(raw)
                }
            }
            ClipKind::Files => {
                if force_plain {
                    let paths = item
                        .files
                        .iter()
                        .map(|p| p.to_string_lossy().into_owned())
                        .collect::<Vec<_>>()
                        .join("\n");
                    Pasteboard::write_text(&paths)
                } else {
                    match item.files.first() {
                        Some(p) => Pasteboard::write_file(p),
                        None => return,
                    }
                }
            }
            ClipKind::Image => {
                let Some(rel) = &item.image_rel_path else {
                    return;
                };
                let path = self.store.image_abs_path(rel);
                if force_plain {
                    Pasteboard::write_text(&path.to_string_lossy())
                } else {
                    match std::fs::read(&path) {
                        Ok(bytes) => Pasteboard::write_image(
                            &bytes,
                            item.image_type.as_deref().unwrap_or("public.png"),
                        ),
                        Err(_) => return,
                    }
                }
            }
        };
        self.shared.borrow_mut().self_write_count = new_count;
        let _ = self.store.touch_use(id);
        self.shared.borrow_mut().reload_pending = true;
        close_own_window(window, &self.shared);
        cx.notify();
    }

    fn copy_index(&mut self, idx: usize, plain_text: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(item) = self.items.get(idx) {
            let id = item.id;
            self.copy_item(id, plain_text, window, cx);
        }
    }

    fn copy_selected(&mut self, plain_text: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.copy_index(self.selected, plain_text, window, cx);
    }

    fn render_preview_pane(&self, pal: Palette, now: i64) -> Div {
        let selected_item = self.items.get(self.selected);
        let mut card = div()
            .w(px(PREVIEW_PANEL_WIDTH))
            .h_full()
            .flex()
            .flex_col()
            .rounded(px(16.0))
            .bg(pal.panel_bg)
            .border_1()
            .border_color(pal.glass_border)
            .shadow_2xl()
            .p_3()
            .gap_2()
            .overflow_hidden()
            .child(div().h(px(1.0)).w_full().bg(pal.glass_highlight));

        let Some(item) = selected_item else {
            return card.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(pal.text_muted)
                    .child("暂无可预览内容"),
            );
        };

        // Header
        card = card.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .pb_2()
                .border_b_1()
                .border_color(pal.divider)
                .child(
                    div()
                        .px_2()
                        .py(px(2.0))
                        .rounded_full()
                        .bg(pal.accent_soft)
                        .text_xs()
                        .text_color(pal.accent)
                        .child(item.category_label()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(pal.text_muted)
                        .child(item.display_source().unwrap_or_else(|| "未知来源".into())),
                ),
        );

        // Body
        let body: AnyElement = match item.kind {
            ClipKind::Image => {
                let img_path = item
                    .image_rel_path
                    .as_ref()
                    .or(item.thumb_rel_path.as_ref())
                    .map(|rel| self.store.image_abs_path(rel));
                match img_path {
                    Some(path) => div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_lg()
                        .overflow_hidden()
                        .bg(pal.card_bg)
                        .child(
                            img(path)
                                .max_w(px(PREVIEW_PANEL_WIDTH - 28.0))
                                .max_h(px(230.0))
                                .object_fit(ObjectFit::Contain),
                        )
                        .into_any_element(),
                    None => div()
                        .flex_1()
                        .text_xs()
                        .text_color(pal.text_muted)
                        .child("图片文件不可用")
                        .into_any_element(),
                }
            }
            ClipKind::Files => {
                let mut col = div().flex_1().flex().flex_col().gap_1().overflow_hidden();
                for path in item.files.iter().take(8) {
                    col = col.child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(pal.card_bg)
                            .text_xs()
                            .text_color(pal.text_primary)
                            .child(path.to_string_lossy().into_owned()),
                    );
                }
                col.into_any_element()
            }
            ClipKind::Text => {
                if let Some(hex) = item.color_rgb() {
                    let r = (hex >> 16) & 0xff;
                    let g = (hex >> 8) & 0xff;
                    let b = hex & 0xff;
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .w(px(140.0))
                                .h(px(96.0))
                                .rounded_xl()
                                .bg(rgb(hex))
                                .border_1()
                                .border_color(pal.glass_border),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(pal.text_primary)
                                .child(item.text.clone().unwrap_or_default().trim().to_string()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(pal.text_secondary)
                                .child(format!("RGB({r}, {g}, {b})")),
                        )
                        .into_any_element()
                } else {
                    let full = item.text.as_deref().unwrap_or("");
                    let truncated: String = if full.chars().count() > 600 {
                        format!("{}…", full.chars().take(600).collect::<String>())
                    } else {
                        full.to_string()
                    };
                    div()
                        .id("picker-preview-scroll")
                        .flex_1()
                        .overflow_y_scroll()
                        .p_2()
                        .rounded_lg()
                        .bg(pal.card_bg)
                        .text_xs()
                        .text_color(pal.text_primary)
                        .child(truncated)
                        .into_any_element()
                }
            }
        };

        card = card.child(body);

        // Footer stats
        let stats = match item.kind {
            ClipKind::Text => format!(
                "{} 行 · {} 字 · {}",
                item.line_count(),
                item.char_count(),
                relative_time(item.last_used_at, now)
            ),
            ClipKind::Image => format!("图片 · {}", relative_time(item.last_used_at, now)),
            ClipKind::Files => format!(
                "{} 个文件 · {}",
                item.files.len(),
                relative_time(item.last_used_at, now)
            ),
        };
        card.child(
            div()
                .pt_2()
                .border_t_1()
                .border_color(pal.divider)
                .text_xs()
                .text_color(pal.text_muted)
                .child(stats),
        )
    }
}

impl Render for ClipboardView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = now_unix();
        let (mode, accent, base_w, paused) = {
            let s = self.shared.borrow();
            (
                s.settings.appearance_mode.clone(),
                s.settings.accent_theme.clone(),
                s.settings.picker_width(),
                s.settings.paused,
            )
        };
        let pal = Palette::resolve(&mode, &accent, window.appearance());

        let mut list = div()
            .id("picker-list-scroll")
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .px_2()
            .py_1()
            .overflow_y_scroll();

        if self.items.is_empty() {
            list = list.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .py_8()
                    .text_xs()
                    .text_color(pal.text_muted)
                    .child(if paused {
                        "已暂停监听 · 菜单栏可恢复"
                    } else {
                        "暂无匹配记录 · 复制内容后自动收录"
                    }),
            );
        }

        for (idx, item) in self.items.iter().take(MAX_RENDER_ROWS).enumerate() {
            let selected = idx == self.selected;
            let id = item.id;
            let mut row = div()
                .id(("picker-row", idx))
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .px_2()
                .py_2()
                .rounded(px(10.0))
                .cursor_pointer()
                .border_1()
                .on_click(cx.listener(move |this, _ev, window, cx| {
                    this.copy_item(id, false, window, cx);
                }));

            row = if selected {
                row.bg(pal.card_selected)
                    .border_color(pal.card_selected_border)
            } else {
                row.bg(rgba(0x00000000))
                    .border_color(rgba(0x00000000))
                    .hover(move |s| s.bg(pal.card_hover))
            };

            // Keycap 1..7
            let badge: AnyElement = if idx < 7 {
                div()
                    .w(px(20.0))
                    .h(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .bg(if selected { pal.accent } else { pal.keycap_bg })
                    .border_1()
                    .border_color(if selected {
                        pal.accent
                    } else {
                        pal.keycap_border
                    })
                    .text_xs()
                    .text_color(if selected {
                        pal.accent_fg
                    } else {
                        pal.text_muted
                    })
                    .child(format!("{}", idx + 1))
                    .into_any_element()
            } else {
                div().w(px(20.0)).into_any_element()
            };

            // Compact type / swatch / thumbnail visual
            let leading: Option<AnyElement> = match item.kind {
                ClipKind::Image => {
                    let thumb = item
                        .thumb_rel_path
                        .as_ref()
                        .map(|rel| self.store.image_abs_path(rel));
                    Some(match thumb {
                        Some(path) => div()
                            .w(px(28.0))
                            .h(px(22.0))
                            .rounded(px(5.0))
                            .overflow_hidden()
                            .border_1()
                            .border_color(pal.glass_border)
                            .child(
                                img(path)
                                    .w(px(28.0))
                                    .h(px(22.0))
                                    .object_fit(ObjectFit::Cover),
                            )
                            .into_any_element(),
                        None => div()
                            .px(px(5.0))
                            .py(px(1.0))
                            .rounded(px(4.0))
                            .bg(pal.keycap_bg)
                            .text_xs()
                            .text_color(pal.text_secondary)
                            .child("图")
                            .into_any_element(),
                    })
                }
                ClipKind::Files => Some(
                    div()
                        .px(px(5.0))
                        .py(px(1.0))
                        .rounded(px(4.0))
                        .bg(pal.keycap_bg)
                        .text_xs()
                        .text_color(pal.text_secondary)
                        .child("文")
                        .into_any_element(),
                ),
                ClipKind::Text => {
                    if let Some(hex) = item.color_rgb() {
                        Some(
                            div()
                                .w(px(16.0))
                                .h(px(16.0))
                                .rounded_full()
                                .bg(rgb(hex))
                                .border_1()
                                .border_color(pal.glass_border)
                                .into_any_element(),
                        )
                    } else if item.is_code() {
                        Some(
                            div()
                                .px(px(5.0))
                                .py(px(1.0))
                                .rounded(px(4.0))
                                .bg(pal.keycap_bg)
                                .text_xs()
                                .text_color(pal.accent)
                                .child("</>")
                                .into_any_element(),
                        )
                    } else if item.is_link() {
                        Some(
                            div()
                                .px(px(5.0))
                                .py(px(1.0))
                                .rounded(px(4.0))
                                .bg(pal.keycap_bg)
                                .text_xs()
                                .text_color(pal.accent)
                                .child("链")
                                .into_any_element(),
                        )
                    } else {
                        None
                    }
                }
            };

            let max_chars = if base_w <= 325.0 { 26 } else { 34 };
            let mut preview = item.preview();
            if preview.chars().count() > max_chars {
                preview = format!(
                    "{}…",
                    preview.chars().take(max_chars).collect::<String>()
                );
            }

            let right_meta = if item.pinned {
                format!("置顶 · {}", relative_time(item.last_used_at, now))
            } else {
                relative_time(item.last_used_at, now)
            };

            row = row
                .child(badge)
                .children(leading)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_sm()
                        .text_color(pal.text_primary)
                        .child(preview),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(if item.pinned {
                            pal.accent
                        } else {
                            pal.text_muted
                        })
                        .child(right_meta),
                );

            list = list.child(row);
        }

        let main_card = div()
            .w(px(base_w))
            .h_full()
            .flex()
            .flex_col()
            .rounded(px(16.0))
            .bg(pal.window_bg)
            .border_1()
            .border_color(pal.glass_border)
            .shadow_2xl()
            .overflow_hidden()
            .child(div().h(px(1.0)).w_full().bg(pal.glass_highlight))
            // Top minimal search bar + Tab filter pill
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(pal.divider)
                    .child(div().flex_1().min_w_0().child(Input::new(&self.input).appearance(false)))
                    .child(
                        div()
                            .id("picker-filter-pill")
                            .h(px(26.0))
                            .px_3()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .bg(if self.category == ContentCategory::All {
                                pal.keycap_bg
                            } else {
                                pal.accent_soft
                            })
                            .border_1()
                            .border_color(if self.category == ContentCategory::All {
                                rgba(0x00000000)
                            } else {
                                pal.card_selected_border
                            })
                            .hover(move |s| s.bg(pal.card_hover))
                            .text_xs()
                            .text_color(if self.category == ContentCategory::All {
                                pal.text_secondary
                            } else {
                                pal.accent
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.cycle_filter(cx)))
                            .child(format!("Tab {}", self.category.short_label())),
                    ),
            )
            // Compact list
            .child(list)
            // Ultra-minimal hint bar
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py_2()
                    .border_t_1()
                    .border_color(pal.divider)
                    .bg(pal.sidebar_bg)
                    .child(
                        div()
                            .text_xs()
                            .text_color(pal.text_muted)
                            .child("↵ 粘贴 · ⇧↵ 纯文本 · 点击外部关闭"),
                    )
                    .child(
                        div()
                            .id("picker-preview-toggle")
                            .h(px(22.0))
                            .px_2()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .bg(if self.preview_open {
                                pal.accent_soft
                            } else {
                                pal.keycap_bg
                            })
                            .border_1()
                            .border_color(if self.preview_open {
                                pal.card_selected_border
                            } else {
                                pal.keycap_border
                            })
                            .hover(move |s| s.bg(pal.card_hover))
                            .text_xs()
                            .text_color(if self.preview_open {
                                pal.accent
                            } else {
                                pal.text_secondary
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_preview(window, cx);
                            }))
                            .child("Space 预览"),
                    ),
            );

        let mut root = div()
            .key_context("ClipboardView")
            .flex()
            .flex_row()
            .size_full()
            .gap(px(PREVIEW_GAP))
            .on_action(cx.listener(|this, _: &SelectUp, _w, cx| {
                if this.selected > 0 {
                    this.selected -= 1;
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SelectDown, _w, cx| {
                if this.selected + 1 < this.items.len() {
                    this.selected += 1;
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ConfirmSelection, window, cx| {
                this.copy_selected(false, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ConfirmPlainText, window, cx| {
                this.copy_selected(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &DeleteSelected, _w, cx| {
                if let Some(item) = this.items.get(this.selected) {
                    let id = item.id;
                    let _ = this.store.delete(id);
                    this.shared.borrow_mut().reload_pending = true;
                    this.reload(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &TogglePinSelected, _w, cx| {
                if let Some(item) = this.items.get(this.selected) {
                    let (id, pinned) = (item.id, !item.pinned);
                    let _ = this.store.set_pinned(id, pinned);
                    this.shared.borrow_mut().reload_pending = true;
                    this.reload(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ClearHistory, _w, cx| {
                let _ = this.store.clear_unpinned();
                this.selected = 0;
                this.shared.borrow_mut().reload_pending = true;
                this.reload(cx);
            }))
            .on_action(cx.listener(|_this, _: &OpenSettings, _w, _cx| {
                crate::statusbar::request_settings();
            }))
            .on_action(cx.listener(|_this, _: &OpenMainWindow, _w, _cx| {
                crate::statusbar::request_main_window();
            }))
            .on_action(cx.listener(|this, _: &TogglePreview, window, cx| {
                this.toggle_preview(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CycleFilter, _w, cx| {
                this.cycle_filter(cx);
            }))
            .on_action(cx.listener(|this, _: &QuickPick1, w, cx| this.copy_index(0, false, w, cx)))
            .on_action(cx.listener(|this, _: &QuickPick2, w, cx| this.copy_index(1, false, w, cx)))
            .on_action(cx.listener(|this, _: &QuickPick3, w, cx| this.copy_index(2, false, w, cx)))
            .on_action(cx.listener(|this, _: &QuickPick4, w, cx| this.copy_index(3, false, w, cx)))
            .on_action(cx.listener(|this, _: &QuickPick5, w, cx| this.copy_index(4, false, w, cx)))
            .on_action(cx.listener(|this, _: &QuickPick6, w, cx| this.copy_index(5, false, w, cx)))
            .on_action(cx.listener(|this, _: &QuickPick7, w, cx| this.copy_index(6, false, w, cx)))
            .child(main_card);

        if self.preview_open {
            root = root.child(self.render_preview_pane(pal, now));
        }

        root
    }
}
