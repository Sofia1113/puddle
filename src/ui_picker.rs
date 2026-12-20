use crate::model::{now_unix, relative_time, ClipKind, ContentCategory, HistoryItem};
use crate::pasteboard::Pasteboard;
use crate::store::Store;
use crate::theme::{chinese_carving_layer, Palette};
use crate::{
    close_own_window, ClearHistory, ConfirmPlainText, ConfirmSelection, CycleFilter,
    DeleteSelected, OpenMainWindow, OpenSettings, QuickPick1, QuickPick2, QuickPick3, QuickPick4,
    QuickPick5, QuickPick6, QuickPick7, SelectDown, SelectUp, SharedRef, TogglePinSelected,
    TogglePreview,
};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::*;

const MAX_RENDER_ROWS: usize = 100;
pub const MAX_VISIBLE_ROWS: usize = 20;
pub const PICKER_ROW_HEIGHT: f32 = 28.0;
pub const PICKER_ROW_GAP: f32 = 2.0;
pub const PICKER_HEADER_HEIGHT: f32 = 40.0;
pub const PICKER_FOOTER_HEIGHT: f32 = 30.0;
pub const PICKER_LIST_VPAD: f32 = 4.0;
pub const PICKER_EMPTY_HEIGHT: f32 = 72.0;
pub const PICKER_PREVIEW_MIN_HEIGHT: f32 = 240.0;
pub const PREVIEW_PANEL_WIDTH: f32 = 264.0;
pub const PREVIEW_GAP: f32 = 10.0;

pub fn compute_picker_height(item_count: usize, preview_open: bool) -> f32 {
    let chrome = PICKER_HEADER_HEIGHT + PICKER_FOOTER_HEIGHT + 2.0;
    let list_h = if item_count == 0 {
        PICKER_EMPTY_HEIGHT
    } else {
        let visible = item_count.min(MAX_VISIBLE_ROWS);
        (visible as f32) * PICKER_ROW_HEIGHT
            + (visible.saturating_sub(1) as f32) * PICKER_ROW_GAP
            + PICKER_LIST_VPAD * 2.0
    };
    let total = chrome + list_h;
    if preview_open {
        total.max(PICKER_PREVIEW_MIN_HEIGHT)
    } else {
        total
    }
}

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
    last_window_size: (f32, f32),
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
                    this.sync_window_size(window);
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
            last_window_size: (0.0, 0.0),
        };
        view.reload(cx);
        view.last_window_size = view.target_size();
        view
    }

    fn query(&self, cx: &Context<Self>) -> String {
        self.input.read(cx).value().to_string()
    }

    fn target_size(&self) -> (f32, f32) {
        let base_w = self.shared.borrow().settings.picker_width();
        let w = if self.preview_open {
            base_w + PREVIEW_GAP + PREVIEW_PANEL_WIDTH
        } else {
            base_w
        };
        let h = compute_picker_height(self.items.len(), self.preview_open);
        (w, h)
    }

    fn sync_window_size(&mut self, window: &mut Window) {
        let (w, h) = self.target_size();
        if (self.last_window_size.0 - w).abs() > 0.5 || (self.last_window_size.1 - h).abs() > 0.5 {
            self.last_window_size = (w, h);
            window.resize(size(px(w), px(h)));
        }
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
        self.sync_window_size(window);
        cx.notify();
    }

    fn cycle_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.category = self.category.next_in_picker();
        self.selected = 0;
        self.reload(cx);
        self.sync_window_size(window);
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
        let mut inner = div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .p_3()
            .gap_2()
            .overflow_hidden();

        let shell = div()
            .relative()
            .w(px(PREVIEW_PANEL_WIDTH))
            .h_full()
            .flex()
            .flex_col()
            .rounded(px(16.0))
            .bg(pal.picker_bg)
            .border_1()
            .border_color(pal.glass_border)
            .shadow_2xl()
            .overflow_hidden()
            .child(chinese_carving_layer(pal));

        let Some(item) = selected_item else {
            return shell.child(
                inner.child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(pal.text_muted)
                        .child("暂无可预览内容"),
                ),
            );
        };

        // Header
        inner = inner.child(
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
                        .text_color(pal.text_primary)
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

        inner = inner.child(body);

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
        inner = inner.child(
            div()
                .pt_2()
                .border_t_1()
                .border_color(pal.divider)
                .text_xs()
                .text_color(pal.text_muted)
                .child(stats),
        );

        shell.child(inner)
    }
}

impl Render for ClipboardView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_window_size(window);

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
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(PICKER_ROW_GAP))
            .px(px(6.0))
            .py(px(PICKER_LIST_VPAD))
            .overflow_y_scroll();

        if self.items.is_empty() {
            list = list.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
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
                .h(px(PICKER_ROW_HEIGHT))
                .flex_shrink_0()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .px_2()
                .rounded(px(7.0))
                .cursor_pointer()
                .border_1()
                .on_click(cx.listener(move |this, _ev, window, cx| {
                    this.copy_item(id, false, window, cx);
                }));

            row = if selected {
                row.bg(pal.picker_card_selected)
                    .border_color(pal.picker_card_selected_border)
            } else {
                row.bg(rgba(0x00000000))
                    .border_color(rgba(0x00000000))
                    .hover(move |s| s.bg(pal.picker_card_hover))
            };

            // Compact type / swatch / thumbnail visual (no leading index numbers)
            let leading: Option<AnyElement> = match item.kind {
                ClipKind::Image => {
                    let thumb = item
                        .thumb_rel_path
                        .as_ref()
                        .map(|rel| self.store.image_abs_path(rel));
                    Some(match thumb {
                        Some(path) => div()
                            .w(px(24.0))
                            .h(px(18.0))
                            .flex_shrink_0()
                            .rounded(px(4.0))
                            .overflow_hidden()
                            .border_1()
                            .border_color(pal.glass_border)
                            .child(
                                img(path)
                                    .w(px(24.0))
                                    .h(px(18.0))
                                    .object_fit(ObjectFit::Cover),
                            )
                            .into_any_element(),
                        None => div()
                            .px(px(4.0))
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
                        .px(px(4.0))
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
                                .w(px(13.0))
                                .h(px(13.0))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(rgb(hex))
                                .border_1()
                                .border_color(pal.glass_border)
                                .into_any_element(),
                        )
                    } else if item.is_code() {
                        Some(
                            div()
                                .px(px(4.0))
                                .rounded(px(4.0))
                                .bg(pal.keycap_bg)
                                .text_xs()
                                .text_color(pal.text_secondary)
                                .child("</>"),
                        )
                        .map(|d| d.into_any_element())
                    } else if item.is_link() {
                        Some(
                            div()
                                .px(px(4.0))
                                .rounded(px(4.0))
                                .bg(pal.keycap_bg)
                                .text_xs()
                                .text_color(pal.text_secondary)
                                .child("链")
                                .into_any_element(),
                        )
                    } else {
                        None
                    }
                }
            };

            let max_chars = if base_w <= 325.0 { 30 } else { 38 };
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
                .children(leading)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_xs()
                        .text_color(pal.text_primary)
                        .child(preview),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .text_size(px(11.0))
                        .text_color(if item.pinned {
                            pal.text_primary
                        } else {
                            pal.text_muted
                        })
                        .child(right_meta),
                );

            list = list.child(row);
        }

        let main_card = div()
            .relative()
            .w(px(base_w))
            .h_full()
            .flex()
            .flex_col()
            .rounded(px(16.0))
            .bg(pal.picker_bg)
            .border_1()
            .border_color(pal.glass_border)
            .shadow_2xl()
            .overflow_hidden()
            .child(chinese_carving_layer(pal))
            // Top minimal search bar + Tab filter pill
            .child(
                div()
                    .relative()
                    .h(px(PICKER_HEADER_HEIGHT))
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .border_b_1()
                    .border_color(pal.divider)
                    .child(div().flex_1().min_w_0().child(Input::new(&self.input).appearance(false)))
                    .child(
                        div()
                            .id("picker-filter-pill")
                            .h(px(24.0))
                            .px_2()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .bg(if self.category == ContentCategory::All {
                                pal.keycap_bg
                            } else {
                                pal.picker_card_selected
                            })
                            .border_1()
                            .border_color(if self.category == ContentCategory::All {
                                rgba(0x00000000)
                            } else {
                                pal.picker_card_selected_border
                            })
                            .hover(move |s| s.bg(pal.picker_card_hover))
                            .text_xs()
                            .text_color(if self.category == ContentCategory::All {
                                pal.text_secondary
                            } else {
                                pal.text_primary
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.cycle_filter(window, cx);
                            }))
                            .child(format!("Tab {}", self.category.short_label())),
                    ),
            )
            // Compact auto-sized list (up to 20 visible rows, then scrolls)
            .child(list)
            // Ultra-minimal hint bar
            .child(
                div()
                    .relative()
                    .h(px(PICKER_FOOTER_HEIGHT))
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .border_t_1()
                    .border_color(pal.divider)
                    .bg(pal.picker_footer_bg)
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(pal.text_muted)
                            .child("↵ 粘贴 · ⇧↵ 纯文本 · 点击外部关闭"),
                    )
                    .child(
                        div()
                            .id("picker-preview-toggle")
                            .h(px(20.0))
                            .px_2()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.0))
                            .cursor_pointer()
                            .bg(if self.preview_open {
                                pal.picker_card_selected
                            } else {
                                pal.keycap_bg
                            })
                            .border_1()
                            .border_color(if self.preview_open {
                                pal.picker_card_selected_border
                            } else {
                                pal.keycap_border
                            })
                            .hover(move |s| s.bg(pal.picker_card_hover))
                            .text_size(px(11.0))
                            .text_color(if self.preview_open {
                                pal.text_primary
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
            .on_action(cx.listener(|this, _: &DeleteSelected, window, cx| {
                if let Some(item) = this.items.get(this.selected) {
                    let id = item.id;
                    let _ = this.store.delete(id);
                    this.shared.borrow_mut().reload_pending = true;
                    this.reload(cx);
                    this.sync_window_size(window);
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
            .on_action(cx.listener(|this, _: &ClearHistory, window, cx| {
                let _ = this.store.clear_unpinned();
                this.selected = 0;
                this.shared.borrow_mut().reload_pending = true;
                this.reload(cx);
                this.sync_window_size(window);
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
            .on_action(cx.listener(|this, _: &CycleFilter, window, cx| {
                this.cycle_filter(window, cx);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn picker_height_scales_with_count_and_caps_at_20() {
        let h0 = compute_picker_height(0, false);
        let h1 = compute_picker_height(1, false);
        let h5 = compute_picker_height(5, false);
        let h20 = compute_picker_height(20, false);
        let h35 = compute_picker_height(35, false);

        assert!(h0 > 100.0);
        assert!(h1 < h5);
        assert!(h5 < h20);
        assert_eq!(h20, h35, "height must cap at 20 visible items");
        assert!(
            compute_picker_height(1, true) >= PICKER_PREVIEW_MIN_HEIGHT,
            "preview mode must enforce readable minimum height"
        );
    }
}
