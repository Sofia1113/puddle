use crate::model::{now_unix, relative_time, ClipKind, ContentCategory, HistoryItem};
use crate::pasteboard::Pasteboard;
use crate::store::Store;
use crate::theme::Palette;
use crate::{
    ConfirmPlainText, ConfirmSelection, DeleteSelected, FocusSearch, OpenSettings, SelectDown,
    SelectUp, SharedRef, TogglePinSelected,
};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const MAX_MAIN_ROWS: usize = 200;

pub struct MainWindowView {
    store: Store,
    shared: SharedRef,
    focus_handle: FocusHandle,
    input: Entity<InputState>,
    _input_sub: Subscription,
    all_items: Vec<HistoryItem>,
    filtered: Vec<HistoryItem>,
    selected: usize,
    category: ContentCategory,
    toast: Option<String>,
}

impl MainWindowView {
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
        let focus_handle = cx.focus_handle();
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("搜索全部剪贴板历史… (⌘F)"));
        window.focus(&focus_handle, cx);
        let input_sub = cx.subscribe(&input, |this, _state, event, cx| match event {
            InputEvent::Change => {
                this.selected = 0;
                this.reload(cx);
            }
            _ => {}
        });
        let mut view = Self {
            store,
            shared,
            focus_handle,
            input,
            _input_sub: input_sub,
            all_items: Vec::new(),
            filtered: Vec::new(),
            selected: 0,
            category: ContentCategory::All,
            toast: None,
        };
        view.reload(cx);
        view
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let q = self.input.read(cx).value().to_string();
        if let Ok(all) = self.store.list("") {
            self.all_items = all;
        }
        match self.store.list(&q) {
            Ok(list) => {
                self.filtered = list
                    .into_iter()
                    .filter(|it| it.matches_category(self.category))
                    .collect();
            }
            Err(e) => eprintln!("main window list failed: {e}"),
        }
        if self.selected >= self.filtered.len() {
            self.selected = self.filtered.len().saturating_sub(1);
        }
        cx.notify();
    }

    fn count_for(&self, cat: ContentCategory) -> usize {
        self.all_items
            .iter()
            .filter(|it| it.matches_category(cat))
            .count()
    }

    fn copy_item(&mut self, id: i64, plain_text: bool, cx: &mut Context<Self>) {
        let Some(item) = self.filtered.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        let new_count = match item.kind {
            ClipKind::Text => {
                let raw = item.text.as_deref().unwrap_or("");
                if plain_text {
                    Pasteboard::write_text(raw.trim())
                } else {
                    Pasteboard::write_text(raw)
                }
            }
            ClipKind::Files => {
                if plain_text {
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
                if plain_text {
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
        self.toast = Some(if plain_text {
            "已按纯文本写入剪贴板".to_string()
        } else {
            "已写入剪贴板，按 ⌘V 粘贴".to_string()
        });
        self.shared.borrow_mut().reload_pending = true;
        self.reload(cx);
    }

    fn toggle_pin(&mut self, id: i64, current_pinned: bool, cx: &mut Context<Self>) {
        let _ = self.store.set_pinned(id, !current_pinned);
        self.shared.borrow_mut().reload_pending = true;
        self.reload(cx);
    }

    fn delete_item(&mut self, id: i64, cx: &mut Context<Self>) {
        let _ = self.store.delete(id);
        self.shared.borrow_mut().reload_pending = true;
        self.reload(cx);
    }

    fn toggle_pause(&mut self, cx: &mut Context<Self>) {
        let (paused, plain, settings_clone, path) = {
            let mut s = self.shared.borrow_mut();
            s.settings.paused = !s.settings.paused;
            (
                s.settings.paused,
                s.settings.plain_text_mode,
                s.settings.clone(),
                s.settings_path.clone(),
            )
        };
        let _ = settings_clone.save(&path);
        if let Some(bar) = &self.shared.borrow().status_bar {
            bar.sync_state(paused, plain);
        }
        self.shared.borrow_mut().reload_pending = true;
        cx.notify();
    }

    fn render_sidebar(&self, pal: Palette, paused: bool, cx: &mut Context<Self>) -> Div {
        let mut primary = div().flex().flex_col().gap(px(2.0));
        for cat in ContentCategory::SIDEBAR_PRIMARY {
            let active = self.category == cat;
            let count = self.count_for(cat);
            primary = primary.child(
                div()
                    .id(("sidebar-cat", cat as usize))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py(px(7.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .bg(if active {
                        pal.card_selected
                    } else {
                        rgba(0x00000000)
                    })
                    .hover(move |s| s.bg(if active { pal.card_selected } else { pal.card_hover }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.category = cat;
                        this.selected = 0;
                        this.reload(cx);
                    }))
                    .child(
                        div()
                            .text_sm()
                            .text_color(if active { pal.accent_text } else { pal.text_primary })
                            .child(cat.label()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family("SF Mono")
                            .text_color(pal.text_muted)
                            .child(count.to_string()),
                    ),
            );
        }

        let mut types = div().flex().flex_col().gap(px(2.0));
        for cat in ContentCategory::SIDEBAR_TYPES {
            let active = self.category == cat;
            let count = self.count_for(cat);
            types = types.child(
                div()
                    .id(("sidebar-type", cat as usize))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py(px(6.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .bg(if active {
                        pal.card_selected
                    } else {
                        rgba(0x00000000)
                    })
                    .hover(move |s| s.bg(if active { pal.card_selected } else { pal.card_hover }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.category = cat;
                        this.selected = 0;
                        this.reload(cx);
                    }))
                    .child(
                        div()
                            .text_sm()
                            .text_color(if active { pal.accent_text } else { pal.text_secondary })
                            .child(cat.label()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family("SF Mono")
                            .text_color(pal.text_muted)
                            .child(count.to_string()),
                    ),
            );
        }

        div()
            .w(px(204.0))
            .h_full()
            .flex()
            .flex_col()
            .p_3()
            .gap_3()
            .bg(pal.sidebar_bg)
            .border_r_1()
            .border_color(pal.divider)
            .child(primary)
            .child(div().h(px(1.0)).w_full().bg(pal.divider))
            .child(
                div()
                    .px_3()
                    .text_xs()
                    .text_color(pal.text_muted)
                    .child("按类型筛选"),
            )
            .child(div().flex_1().child(types))
            .child(
                div()
                    .id("sidebar-pause-toggle")
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .rounded(px(10.0))
                    .cursor_pointer()
                    .bg(pal.card_bg)
                    .border_1()
                    .border_color(pal.glass_border)
                    .hover(move |s| s.bg(pal.card_hover))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx)))
                    .child(
                        div()
                            .w(px(8.0))
                            .h(px(8.0))
                            .rounded_full()
                            .bg(if paused { pal.text_muted } else { pal.success }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(pal.text_primary)
                            .child(if paused { "已暂停监听" } else { "暂停监听" }),
                    ),
            )
    }

    fn render_detail_pane(&self, pal: Palette, now: i64, cx: &mut Context<Self>) -> Div {
        let mut pane = div()
            .w(px(348.0))
            .h_full()
            .flex()
            .flex_col()
            .p_4()
            .gap_3()
            .bg(pal.panel_bg)
            .border_l_1()
            .border_color(pal.divider)
            .overflow_hidden();

        let Some(item) = self.filtered.get(self.selected) else {
            return pane.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(pal.text_muted)
                    .child("选择一条记录查看详情"),
            );
        };

        let id = item.id;
        let pinned = item.pinned;

        // Top badge row
        pane = pane.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .px_2()
                                .py(px(2.0))
                                .rounded_full()
                                .bg(pal.accent_soft)
                                .text_xs()
                                .text_color(pal.accent_text)
                                .child(item.category_label()),
                        )
                        .children(if pinned {
                            Some(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded_full()
                                    .bg(pal.keycap_bg)
                                    .text_xs()
                                    .text_color(pal.text_secondary)
                                    .child("已置顶"),
                            )
                        } else {
                            None
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(pal.text_muted)
                        .child(relative_time(item.last_used_at, now)),
                ),
        );

        // Content preview box
        let preview_box: AnyElement = match item.kind {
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
                        .p_3()
                        .rounded(px(12.0))
                        .bg(pal.card_bg)
                        .border_1()
                        .border_color(pal.glass_border)
                        .overflow_hidden()
                        .child(
                            img(path)
                                .max_w(px(300.0))
                                .max_h(px(320.0))
                                .object_fit(ObjectFit::Contain),
                        )
                        .into_any_element(),
                    None => div()
                        .flex_1()
                        .text_xs()
                        .text_color(pal.text_muted)
                        .child("图片不可用")
                        .into_any_element(),
                }
            }
            ClipKind::Files => {
                let mut col = div()
                    .id("detail-files-scroll")
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded(px(12.0))
                    .bg(pal.card_bg)
                    .border_1()
                    .border_color(pal.glass_border)
                    .overflow_y_scroll();
                for p in &item.files {
                    col = col.child(
                        div()
                            .text_xs()
                            .text_color(pal.text_primary)
                            .child(p.to_string_lossy().into_owned()),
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
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .p_4()
                        .rounded(px(12.0))
                        .bg(pal.card_bg)
                        .border_1()
                        .border_color(pal.glass_border)
                        .child(
                            div()
                                .w(px(180.0))
                                .h(px(120.0))
                                .rounded(px(14.0))
                                .bg(rgb(hex))
                                .border_1()
                                .border_color(pal.glass_border),
                        )
                        .child(
                            div()
                                .text_base()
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
                    let shown: String = if full.chars().count() > 2400 {
                        format!("{}…", full.chars().take(2400).collect::<String>())
                    } else {
                        full.to_string()
                    };
                    div()
                        .id("detail-text-scroll")
                        .flex_1()
                        .p_4()
                        .rounded(px(12.0))
                        .bg(pal.card_bg)
                        .overflow_y_scroll()
                        .text_sm()
                        .text_color(pal.text_primary)
                        .child(shown)
                        .into_any_element()
                }
            }
        };

        pane = pane.child(preview_box);

        // Metadata section
        let source_text = item
            .display_source()
            .unwrap_or_else(|| "未知应用".to_string());
        let size_text = match item.kind {
            ClipKind::Text => format!("{} 行 · {} 字符", item.line_count(), item.char_count()),
            ClipKind::Image => item
                .image_type
                .clone()
                .unwrap_or_else(|| "PNG 图片".to_string()),
            ClipKind::Files => format!("{} 个文件", item.files.len()),
        };

        let meta_row = |label: &str, value: String| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(div().text_xs().text_color(pal.text_muted).child(label.to_string()))
                .child(
                    div()
                        .text_xs()
                        .font_family("SF Mono")
                        .text_color(pal.text_secondary)
                        .child(value),
                )
        };

        pane = pane.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded(px(10.0))
                .bg(pal.card_bg)
                .border_1()
                .border_color(pal.glass_border)
                .shadow_sm()
                .child(meta_row("来源应用", source_text))
                .child(meta_row("首次收录", relative_time(item.created_at, now)))
                .child(meta_row("内容规格", size_text))
                .child(meta_row("使用次数", format!("{} 次", item.use_count))),
        );

        // Bottom actions
        pane = pane.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("detail-paste-btn")
                        .flex_1()
                        .h(px(34.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(10.0))
                        .cursor_pointer()
                        .bg(pal.accent)
                        .hover(move |s| s.bg(pal.accent_hover))
                        .active(move |s| s.bg(pal.accent_active))
                        .text_sm()
                        .text_color(pal.accent_fg)
                        .on_click(cx.listener(move |this, _, _, cx| this.copy_item(id, false, cx)))
                        .child("粘贴 ↵"),
                )
                .child(
                    div()
                        .id("detail-plain-btn")
                        .h(px(34.0))
                        .px_3()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(10.0))
                        .cursor_pointer()
                        .bg(pal.card_bg)
                        .border_1()
                        .border_color(pal.glass_border)
                        .hover(move |s| s.bg(pal.card_hover))
                        .text_sm()
                        .text_color(pal.text_primary)
                        .on_click(cx.listener(move |this, _, _, cx| this.copy_item(id, true, cx)))
                        .child("纯文本 ⇧↵"),
                )
                .child(
                    div()
                        .id("detail-pin-btn")
                        .h(px(34.0))
                        .px_3()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(10.0))
                        .cursor_pointer()
                        .bg(pal.card_bg)
                        .border_1()
                        .border_color(pal.glass_border)
                        .hover(move |s| s.bg(pal.card_hover))
                        .text_xs()
                        .text_color(if pinned { pal.accent_text } else { pal.text_secondary })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_pin(id, pinned, cx);
                        }))
                        .child(if pinned { "取消置顶" } else { "置顶" }),
                ),
        );

        pane
    }
}

impl Render for MainWindowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = now_unix();
        let (mode, accent, paused) = {
            let s = self.shared.borrow();
            (
                s.settings.appearance_mode.clone(),
                s.settings.accent_theme.clone(),
                s.settings.paused,
            )
        };
        let pal = Palette::resolve(&mode, &accent, window.appearance());

        // Middle stream
        let mut stream = div()
            .id("main-stream-scroll")
            .flex_1()
            .flex()
            .flex_col()
            .gap_2()
            .px_4()
            .pb_4()
            .overflow_y_scroll();

        if self.filtered.is_empty() {
            stream = stream.child(
                div()
                    .py_12()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(pal.text_muted)
                    .child("当前分组暂无剪贴板记录"),
            );
        }

        for (idx, item) in self.filtered.iter().take(MAX_MAIN_ROWS).enumerate() {
            let selected = idx == self.selected;
            let id = item.id;
            let pinned = item.pinned;

            let mut preview = item.preview();
            if preview.chars().count() > 86 {
                preview = format!("{}…", preview.chars().take(86).collect::<String>());
            }

            let mut card = div()
                .id(("main-card", idx))
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded(px(12.0))
                .cursor_pointer()
                .border_1()
                .bg(if selected {
                    pal.card_selected
                } else {
                    pal.card_bg
                })
                .border_color(if selected {
                    pal.card_selected_border
                } else {
                    pal.glass_border
                })
                .when(selected, |d| d.shadow_md())
                .when(!selected, |d| d.shadow_sm())
                .hover(move |s| s.bg(if selected { pal.card_selected } else { pal.card_hover }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected = idx;
                    cx.notify();
                }));

            // Card top row: category + source + hover/selected ghost actions
            let mut top_row = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded_full()
                                .bg(pal.keycap_bg)
                                .text_xs()
                                .text_color(pal.text_secondary)
                                .child(item.category_label()),
                        )
                        .children(item.display_source().map(|src| {
                            div()
                                .text_xs()
                                .text_color(pal.text_muted)
                                .child(src)
                        }))
                        .child(
                            div()
                                .text_xs()
                                .text_color(pal.text_muted)
                                .child(relative_time(item.last_used_at, now)),
                        ),
                );

            if selected {
                top_row = top_row.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .id(("card-pin", idx))
                                .h(px(24.0))
                                .px_2()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.0))
                                .bg(pal.card_bg)
                                .hover(move |s| s.bg(pal.card_hover))
                                .text_xs()
                                .text_color(if pinned { pal.accent_text } else { pal.text_secondary })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_pin(id, pinned, cx);
                                }))
                                .child(if pinned { "已置顶" } else { "置顶" }),
                        )
                        .child(
                            div()
                                .id(("card-copy", idx))
                                .h(px(24.0))
                                .px_2()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.0))
                                .bg(pal.card_bg)
                                .hover(move |s| s.bg(pal.card_hover))
                                .text_xs()
                                .text_color(pal.text_primary)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_item(id, false, cx);
                                }))
                                .child("复制"),
                        )
                        .child(
                            div()
                                .id(("card-del", idx))
                                .h(px(24.0))
                                .px_2()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.0))
                                .bg(pal.danger_soft)
                                .hover(move |s| s.bg(pal.danger_hover))
                                .text_xs()
                                .text_color(pal.danger)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.delete_item(id, cx);
                                }))
                                .child("删除"),
                        ),
                );
            } else if pinned {
                top_row = top_row.child(
                    div()
                        .text_xs()
                        .text_color(pal.accent_text)
                        .child("置顶"),
                );
            }

            // Card content row
            let content_row: AnyElement = match item.kind {
                ClipKind::Image => {
                    let thumb = item
                        .thumb_rel_path
                        .as_ref()
                        .map(|rel| self.store.image_abs_path(rel));
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .children(thumb.map(|path| {
                            div()
                                .w(px(64.0))
                                .h(px(44.0))
                                .rounded(px(8.0))
                                .overflow_hidden()
                                .border_1()
                                .border_color(pal.glass_border)
                                .child(
                                    img(path)
                                        .w(px(64.0))
                                        .h(px(44.0))
                                        .object_fit(ObjectFit::Cover),
                                )
                        }))
                        .child(
                            div()
                                .text_sm()
                                .text_color(pal.text_primary)
                                .child("剪贴板图片"),
                        )
                        .into_any_element()
                }
                _ => div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .children(item.color_rgb().map(|hex| {
                        div()
                            .w(px(18.0))
                            .h(px(18.0))
                            .rounded_full()
                            .bg(rgb(hex))
                            .border_1()
                            .border_color(pal.glass_border)
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .text_color(pal.text_primary)
                            .child(preview),
                    )
                    .into_any_element(),
            };

            card = card.child(top_row).child(content_row);
            stream = stream.child(card);
        }

        // Top minimal titlebar (no theme/appearance switches per Stitch restraint rule)
        let titlebar = div()
            .h(px(46.0))
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .pl(if window.is_fullscreen() {
                px(16.0)
            } else {
                px(84.0)
            })
            .pr_4()
            .border_b_1()
            .border_color(pal.divider)
            .bg(pal.sidebar_bg)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_0()
                    .child(
                        div()
                            .w(px(38.0))
                            .h(px(38.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(11.0))
                            .bg(pal.card_bg)
                            .border_1()
                            .border_color(pal.glass_border)
                            .child(
                                img(std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/AppIcon.png")))
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .object_fit(ObjectFit::Contain),
                            ),
                    )
                    .children(self.toast.clone().map(|msg| {
                        div()
                            .ml_2()
                            .px_2()
                            .py(px(2.0))
                            .rounded_full()
                            .bg(pal.accent_soft)
                            .text_xs()
                            .text_color(pal.accent_text)
                            .child(msg)
                    })),
            )
            .child({
                let focused = self.input.read(cx).focus_handle(cx).is_focused(window);
                div()
                    .w(px(360.0))
                    .h(px(30.0))
                    .px_2()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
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
                        rgba(0x00000000)
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.input).appearance(false)),
                    )
                    .children((!focused).then(|| {
                        div()
                            .px(px(5.0))
                            .py(px(1.0))
                            .rounded(px(4.0))
                            .bg(pal.keycap_bg)
                            .text_xs()
                            .font_family("SF Mono")
                            .text_color(pal.text_muted)
                            .child("⌘F")
                    }))
            })
            .child(
                div()
                    .id("main-open-settings")
                    .h(px(30.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .bg(pal.card_bg)
                    .border_1()
                    .border_color(pal.glass_border)
                    .hover(move |s| s.bg(pal.card_hover))
                    .text_xs()
                    .text_color(pal.text_primary)
                    .on_click(|_, _, _| crate::statusbar::request_settings())
                    .child("偏好设置 ⌘,"),
            );

        let middle_column = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_3()
                    .child(
                        div()
                            .text_sm()
                            .text_color(pal.text_primary)
                            .child(self.category.label()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(pal.text_muted)
                            .child(format!("{} 条", self.filtered.len())),
                    ),
            )
            .child(stream);

        div()
            .key_context("MainWindowView")
            .track_focus(&self.focus_handle)
            .flex()
            .flex_col()
            .size_full()
            .bg(pal.window_bg)
            .on_action(cx.listener(|this, _: &SelectUp, _w, cx| {
                if this.selected > 0 {
                    this.selected -= 1;
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SelectDown, _w, cx| {
                if this.selected + 1 < this.filtered.len() {
                    this.selected += 1;
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ConfirmSelection, _w, cx| {
                if let Some(item) = this.filtered.get(this.selected) {
                    let id = item.id;
                    this.copy_item(id, false, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ConfirmPlainText, _w, cx| {
                if let Some(item) = this.filtered.get(this.selected) {
                    let id = item.id;
                    this.copy_item(id, true, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &DeleteSelected, _w, cx| {
                if let Some(item) = this.filtered.get(this.selected) {
                    let id = item.id;
                    this.delete_item(id, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &TogglePinSelected, _w, cx| {
                if let Some(item) = this.filtered.get(this.selected) {
                    let (id, pinned) = (item.id, item.pinned);
                    this.toggle_pin(id, pinned, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| {
                window.focus(&this.input.read(cx).focus_handle(cx), cx);
            }))
            .on_action(cx.listener(|_this, _: &OpenSettings, _w, _cx| {
                crate::statusbar::request_settings();
            }))
            .child(div().h(px(1.0)).w_full().bg(pal.glass_highlight))
            .child(titlebar)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .child(self.render_sidebar(pal, paused, cx))
                    .child(middle_column)
                    .child(self.render_detail_pane(pal, now, cx)),
            )
    }
}
