use crate::config::AppConfig;
use crate::document::{Document, Encoding, LineEnding};
use crate::search::SearchState;
use eframe::egui;
use eframe::egui::text::{CCursor, CCursorRange};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
enum PendingAction {
    CloseTab(usize),
    ExitApp,
}

pub struct NotepadApp {
    docs: Vec<Document>,
    active_tab: usize,
    next_id: u64,
    config: AppConfig,
    search: SearchState,
    goto_open: bool,
    goto_input: String,
    goto_focus: bool,
    pending_action: Option<PendingAction>,
    allow_close: bool,
    status_message: Option<String>,
    focus_editor: bool,
}

impl NotepadApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_files: Vec<PathBuf>) -> Self {
        let config = AppConfig::load();
        apply_theme(&cc.egui_ctx, config.dark_mode);

        let mut app = Self {
            docs: Vec::new(),
            active_tab: 0,
            next_id: 1,
            config,
            search: SearchState::default(),
            goto_open: false,
            goto_input: String::new(),
            goto_focus: false,
            pending_action: None,
            allow_close: false,
            status_message: None,
            focus_editor: true,
        };

        for path in initial_files {
            app.open_path(&path);
        }
        if app.docs.is_empty() {
            app.new_tab();
        }
        app
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn new_tab(&mut self) {
        let id = self.alloc_id();
        self.docs.push(Document::new(id));
        self.active_tab = self.docs.len() - 1;
        self.focus_editor = true;
    }

    fn current_doc(&self) -> &Document {
        &self.docs[self.active_tab]
    }

    fn current_doc_mut(&mut self) -> &mut Document {
        &mut self.docs[self.active_tab]
    }

    fn open_dialog(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("Text & Code", &["txt", "md", "rs", "json", "toml", "log", "csv", "xml", "yaml", "yml"])
            .add_filter("All Files", &["*"])
            .pick_files()
        {
            for path in paths {
                self.open_path(&path);
            }
        }
    }

    fn open_path(&mut self, path: &Path) {
        // Focus existing tab if already open
        if let Some(idx) = self
            .docs
            .iter()
            .position(|d| d.path.as_deref() == Some(path))
        {
            self.active_tab = idx;
            self.focus_editor = true;
            return;
        }

        let id = self.alloc_id();
        match Document::from_file(id, path) {
            Ok(doc) => {
                // Reuse single clean untitled tab if it's empty
                if self.docs.len() == 1
                    && self.docs[0].path.is_none()
                    && !self.docs[0].dirty
                    && self.docs[0].text.is_empty()
                {
                    self.docs[0] = doc;
                    self.active_tab = 0;
                } else {
                    self.docs.push(doc);
                    self.active_tab = self.docs.len() - 1;
                }
                self.config.push_recent(path.to_path_buf());
                self.status_message = None;
                self.focus_editor = true;
                if self.search.open {
                    let text = &self.docs[self.active_tab].text;
                    self.search.recompute(text);
                }
            }
            Err(err) => {
                self.status_message = Some(format!("Failed to open {}: {err}", path.display()));
            }
        }
    }

    fn save_tab(&mut self, idx: usize) -> bool {
        if self.docs[idx].path.is_some() {
            match self.docs[idx].save() {
                Ok(()) => {
                    self.status_message = None;
                    true
                }
                Err(err) => {
                    self.status_message = Some(format!("Save failed: {err}"));
                    false
                }
            }
        } else {
            self.save_tab_as(idx)
        }
    }

    fn save_tab_as(&mut self, idx: usize) -> bool {
        let default_name = self.docs[idx]
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled.txt")
            .to_string();

        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("Text Files", &["txt", "md", "log"])
            .add_filter("All Files", &["*"])
            .save_file()
        {
            match self.docs[idx].save_to(&path) {
                Ok(()) => {
                    self.config.push_recent(path);
                    self.status_message = None;
                    true
                }
                Err(err) => {
                    self.status_message = Some(format!("Save failed: {err}"));
                    false
                }
            }
        } else {
            false
        }
    }

    fn request_close_tab(&mut self, idx: usize) {
        if self.docs[idx].dirty {
            self.pending_action = Some(PendingAction::CloseTab(idx));
        } else {
            self.force_close_tab(idx);
        }
    }

    fn force_close_tab(&mut self, idx: usize) {
        if self.docs.len() == 1 {
            let id = self.alloc_id();
            self.docs[0] = Document::new(id);
            self.active_tab = 0;
        } else {
            self.docs.remove(idx);
            if self.active_tab >= self.docs.len() {
                self.active_tab = self.docs.len() - 1;
            }
        }
        self.focus_editor = true;
    }

    fn has_dirty_tabs(&self) -> bool {
        self.docs.iter().any(|d| d.dirty)
    }

    fn zoom_by(&mut self, delta: f32) {
        self.config.font_size = (self.config.font_size + delta).clamp(8.0, 48.0);
        self.config.save();
    }

    fn reset_zoom(&mut self) {
        self.config.font_size = 15.0;
        self.config.save();
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // Handle close-window interception
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && self.has_dirty_tabs()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending_action = Some(PendingAction::ExitApp);
        }

        let (ctrl, shift, alt) = ctx.input(|i| {
            (
                i.modifiers.ctrl || i.modifiers.command,
                i.modifiers.shift,
                i.modifiers.alt,
            )
        });

        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::N)) {
            self.new_tab();
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::T)) {
            self.new_tab();
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::O)) {
            self.open_dialog();
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.save_tab(self.active_tab);
        }
        if ctrl && shift && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.save_tab_as(self.active_tab);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::W)) {
            self.request_close_tab(self.active_tab);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::F)) {
            self.search.open = true;
            self.search.show_replace = false;
            self.search.focus_find_input = true;
            let text = &self.docs[self.active_tab].text;
            self.search.recompute(text);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::H)) {
            self.search.open = true;
            self.search.show_replace = true;
            self.search.focus_find_input = true;
            let text = &self.docs[self.active_tab].text;
            self.search.recompute(text);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::G)) {
            self.goto_open = true;
            self.goto_focus = true;
            self.goto_input.clear();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F3)) {
            if self.search.open {
                let m = if shift {
                    self.search.prev_match().cloned()
                } else {
                    self.search.next_match().cloned()
                };
                if let Some(m) = m {
                    self.current_doc_mut().pending_selection = Some((m.char_start, m.char_end));
                }
            }
        }
        if alt && ctx.input(|i| i.key_pressed(egui::Key::Z)) {
            self.config.word_wrap = !self.config.word_wrap;
            self.config.save();
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus)) {
            self.zoom_by(1.5);
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Minus)) {
            self.zoom_by(-1.5);
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Num0)) {
            self.reset_zoom();
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Tab)) {
            if self.docs.len() > 1 {
                if shift {
                    self.active_tab = if self.active_tab == 0 {
                        self.docs.len() - 1
                    } else {
                        self.active_tab - 1
                    };
                } else {
                    self.active_tab = (self.active_tab + 1) % self.docs.len();
                }
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.goto_open {
                self.goto_open = false;
                self.focus_editor = true;
            } else if self.search.open {
                self.search.open = false;
                self.focus_editor = true;
            }
        }

        // Ctrl + Mouse Wheel zoom
        if ctrl {
            let scroll_y = ctx.input(|i| i.raw_scroll_delta.y);
            if scroll_y > 0.0 {
                self.zoom_by(1.0);
            } else if scroll_y < 0.0 {
                self.zoom_by(-1.0);
            }
        }

        // Drag & drop files
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        for path in dropped {
            self.open_path(&path);
        }
    }

    fn draw_menu_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Tab\tCtrl+N").clicked() {
                        self.new_tab();
                        ui.close_menu();
                    }
                    if ui.button("Open...\tCtrl+O").clicked() {
                        self.open_dialog();
                        ui.close_menu();
                    }
                    ui.menu_button("Recent Files", |ui| {
                        if self.config.recent_files.is_empty() {
                            ui.label("No recent files");
                        } else {
                            let recent = self.config.recent_files.clone();
                            for path in recent {
                                let label = path.to_string_lossy().to_string();
                                if ui.button(label).clicked() {
                                    self.open_path(&path);
                                    ui.close_menu();
                                }
                            }
                        }
                    });
                    ui.separator();
                    if ui.button("Save\tCtrl+S").clicked() {
                        self.save_tab(self.active_tab);
                        ui.close_menu();
                    }
                    if ui.button("Save As...\tCtrl+Shift+S").clicked() {
                        self.save_tab_as(self.active_tab);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Close Tab\tCtrl+W").clicked() {
                        self.request_close_tab(self.active_tab);
                        ui.close_menu();
                    }
                    if ui.button("Exit").clicked() {
                        if self.has_dirty_tabs() {
                            self.pending_action = Some(PendingAction::ExitApp);
                        } else {
                            self.allow_close = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        ui.close_menu();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui.button("Find...\tCtrl+F").clicked() {
                        self.search.open = true;
                        self.search.show_replace = false;
                        self.search.focus_find_input = true;
                        let text = &self.docs[self.active_tab].text;
                        self.search.recompute(text);
                        ui.close_menu();
                    }
                    if ui.button("Replace...\tCtrl+H").clicked() {
                        self.search.open = true;
                        self.search.show_replace = true;
                        self.search.focus_find_input = true;
                        let text = &self.docs[self.active_tab].text;
                        self.search.recompute(text);
                        ui.close_menu();
                    }
                    if ui.button("Go to Line...\tCtrl+G").clicked() {
                        self.goto_open = true;
                        self.goto_focus = true;
                        self.goto_input.clear();
                        ui.close_menu();
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui
                        .checkbox(&mut self.config.word_wrap, "Word Wrap (Alt+Z)")
                        .changed()
                    {
                        self.config.save();
                    }
                    if ui
                        .checkbox(&mut self.config.show_line_numbers, "Line Numbers")
                        .changed()
                    {
                        self.config.save();
                    }
                    if ui
                        .checkbox(&mut self.config.monospace, "Monospace Font")
                        .changed()
                    {
                        self.config.save();
                    }
                    ui.separator();
                    if ui.button("Zoom In\tCtrl++").clicked() {
                        self.zoom_by(1.5);
                    }
                    if ui.button("Zoom Out\tCtrl+-").clicked() {
                        self.zoom_by(-1.5);
                    }
                    if ui.button("Reset Zoom\tCtrl+0").clicked() {
                        self.reset_zoom();
                    }
                    ui.separator();
                    if ui
                        .checkbox(&mut self.config.dark_mode, "Dark Mode")
                        .changed()
                    {
                        apply_theme(ctx, self.config.dark_mode);
                        self.config.save();
                    }
                });

                if let Some(msg) = &self.status_message {
                    ui.separator();
                    ui.colored_label(egui::Color32::from_rgb(235, 95, 95), msg);
                }
            });
        });
    }

    fn draw_tab_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("tab_bar").show(ctx, |ui| {
            egui::ScrollArea::horizontal()
                .id_salt("tabs_scroll")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut switch_to = None;
                        let mut close_idx = None;

                        for (idx, doc) in self.docs.iter().enumerate() {
                            let is_active = idx == self.active_tab;
                            let title = doc.title();

                            let frame = egui::Frame::NONE
                                .fill(if is_active {
                                    ui.visuals().selection.bg_fill.gamma_multiply(0.45)
                                } else {
                                    egui::Color32::TRANSPARENT
                                })
                                .corner_radius(4.0)
                                .inner_margin(egui::Margin::symmetric(8, 4));

                            frame.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let tab_resp = ui.selectable_label(is_active, &title);
                                    if let Some(p) = &doc.path {
                                        tab_resp.clone().on_hover_text(p.display().to_string());
                                    }
                                    if tab_resp.clicked() {
                                        switch_to = Some(idx);
                                    }
                                    if tab_resp.middle_clicked() {
                                        close_idx = Some(idx);
                                    }
                                    if ui
                                        .small_button("×")
                                        .on_hover_text("Close tab (Ctrl+W)")
                                        .clicked()
                                    {
                                        close_idx = Some(idx);
                                    }
                                });
                            });
                        }

                        if ui.button("+").on_hover_text("New tab (Ctrl+N)").clicked() {
                            self.new_tab();
                        }

                        if let Some(idx) = switch_to {
                            self.active_tab = idx;
                            self.focus_editor = true;
                            if self.search.open {
                                let text = &self.docs[self.active_tab].text;
                                self.search.recompute(text);
                            }
                        }
                        if let Some(idx) = close_idx {
                            self.request_close_tab(idx);
                        }
                    });
                });
        });
    }

    fn draw_search_bar(&mut self, ctx: &egui::Context) {
        if !self.search.open {
            return;
        }
        egui::TopBottomPanel::top("search_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Find:");
                let find_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.search.query)
                        .desired_width(220.0)
                        .hint_text("Search text..."),
                );
                if self.search.focus_find_input {
                    find_resp.request_focus();
                    self.search.focus_find_input = false;
                }
                if find_resp.changed() {
                    let text = &self.docs[self.active_tab].text;
                    self.search.recompute(text);
                    if let Some(idx) = self.search.active_match {
                        if let Some(m) = self.search.matches.get(idx).cloned() {
                            self.current_doc_mut().pending_selection =
                                Some((m.char_start, m.char_end));
                        }
                    }
                }
                if find_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let shift = ui.input(|i| i.modifiers.shift);
                    let m = if shift {
                        self.search.prev_match().cloned()
                    } else {
                        self.search.next_match().cloned()
                    };
                    if let Some(m) = m {
                        self.current_doc_mut().pending_selection =
                            Some((m.char_start, m.char_end));
                    }
                    find_resp.request_focus();
                }

                if ui
                    .toggle_value(&mut self.search.case_sensitive, "Aa")
                    .on_hover_text("Match Case")
                    .changed()
                {
                    let text = &self.docs[self.active_tab].text;
                    self.search.recompute(text);
                }

                let count_label = if self.search.query.is_empty() {
                    String::new()
                } else if self.search.matches.is_empty() {
                    "No results".to_string()
                } else {
                    let idx = self.search.active_match.unwrap_or(0) + 1;
                    format!("{idx} / {}", self.search.matches.len())
                };
                ui.label(count_label);

                if ui.button("Prev").clicked() {
                    if let Some(m) = self.search.prev_match().cloned() {
                        self.current_doc_mut().pending_selection =
                            Some((m.char_start, m.char_end));
                    }
                }
                if ui.button("Next").clicked() {
                    if let Some(m) = self.search.next_match().cloned() {
                        self.current_doc_mut().pending_selection =
                            Some((m.char_start, m.char_end));
                    }
                }

                if ui.button("×").on_hover_text("Close (Esc)").clicked() {
                    self.search.open = false;
                    self.focus_editor = true;
                }
            });

            if self.search.show_replace {
                ui.horizontal(|ui| {
                    ui.label("Replace:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search.replace_with)
                            .desired_width(205.0)
                            .hint_text("Replacement..."),
                    );
                    if ui.button("Replace").clicked() {
                        let doc = &mut self.docs[self.active_tab];
                        if self.search.replace_current(&mut doc.text) {
                            doc.dirty = true;
                            if let Some(idx) = self.search.active_match {
                                if let Some(m) = self.search.matches.get(idx).cloned() {
                                    doc.pending_selection = Some((m.char_start, m.char_end));
                                }
                            }
                        }
                    }
                    if ui.button("Replace All").clicked() {
                        let doc = &mut self.docs[self.active_tab];
                        let n = self.search.replace_all(&mut doc.text);
                        if n > 0 {
                            doc.dirty = true;
                        }
                    }
                });
            }
        });
    }

    fn draw_status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let doc = self.current_doc();
                let (ln, col) = doc.cursor_line_col();
                let lines = doc.line_count();
                let words = doc.word_count();
                let chars = doc.char_count();

                ui.label(format!("Ln {ln}, Col {col}"));
                ui.separator();
                ui.label(format!("{lines} lines  |  {words} words  |  {chars} chars"));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let zoom_pct = ((self.config.font_size / 15.0) * 100.0).round() as i32;
                    if ui
                        .small_button(format!("{zoom_pct}%"))
                        .on_hover_text("Click to reset zoom")
                        .clicked()
                    {
                        self.reset_zoom();
                    }

                    ui.separator();
                    let enc_label = self.current_doc().encoding.label();
                    ui.menu_button(enc_label, |ui| {
                        for enc in [
                            Encoding::Utf8,
                            Encoding::Utf8Bom,
                            Encoding::Utf16Le,
                            Encoding::Utf16Be,
                        ] {
                            if ui.button(enc.label()).clicked() {
                                let d = self.current_doc_mut();
                                if d.encoding != enc {
                                    d.encoding = enc;
                                    d.dirty = true;
                                }
                                ui.close_menu();
                            }
                        }
                    });

                    ui.separator();
                    let le_label = self.current_doc().line_ending.label();
                    if ui
                        .small_button(le_label)
                        .on_hover_text("Click to toggle CRLF / LF")
                        .clicked()
                    {
                        let d = self.current_doc_mut();
                        d.line_ending = match d.line_ending {
                            LineEnding::Crlf => LineEnding::Lf,
                            LineEnding::Lf => LineEnding::Crlf,
                        };
                        d.dirty = true;
                    }
                });
            });
        });
    }

    fn draw_editor(&mut self, ctx: &egui::Context) {
        let font_family = if self.config.monospace {
            egui::FontFamily::Monospace
        } else {
            egui::FontFamily::Proportional
        };
        let font_id = egui::FontId::new(self.config.font_size, font_family);
        let word_wrap = self.config.word_wrap;
        let show_gutter = self.config.show_line_numbers && !word_wrap;

        egui::CentralPanel::default().show(ctx, |ui| {
            let doc_id = self.docs[self.active_tab].id;
            let edit_id = egui::Id::new(("editor", doc_id));
            let avail_height = ui.available_height();

            egui::ScrollArea::both()
                .id_salt(("editor_scroll", doc_id))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        if show_gutter {
                            let line_count = self.docs[self.active_tab].line_count();
                            let digits = line_count.to_string().len().max(3);
                            let mut gutter_text = String::with_capacity(line_count * (digits + 1));
                            for n in 1..=line_count {
                                use std::fmt::Write;
                                let _ = writeln!(gutter_text, "{n:>width$}", width = digits);
                            }
                            let gutter_color = if self.config.dark_mode {
                                egui::Color32::from_gray(115)
                            } else {
                                egui::Color32::from_gray(130)
                            };
                            ui.add_space(4.0);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(gutter_text)
                                        .font(font_id.clone())
                                        .color(gutter_color),
                                )
                                .selectable(false),
                            );
                            ui.separator();
                        }

                        let doc = &mut self.docs[self.active_tab];
                        let mut edit = egui::TextEdit::multiline(&mut doc.text)
                            .id(edit_id)
                            .font(font_id)
                            .frame(false)
                            .lock_focus(true)
                            .desired_rows(1)
                            .min_size(egui::vec2(ui.available_width(), avail_height));

                        if word_wrap {
                            edit = edit.desired_width(ui.available_width());
                        } else {
                            edit = edit.desired_width(f32::INFINITY);
                        }

                        let mut output = edit.show(ui);

                        if self.focus_editor {
                            output.response.request_focus();
                            self.focus_editor = false;
                        }

                        if let Some((start, end)) = doc.pending_selection.take() {
                            let range = CCursorRange::two(CCursor::new(start), CCursor::new(end));
                            output.state.cursor.set_char_range(Some(range));
                            output.state.store(ctx, edit_id);
                            output.response.request_focus();
                        }

                        if let Some(cursor_range) = output.cursor_range {
                            doc.cursor_char_idx = cursor_range.primary.ccursor.index;
                        }

                        if output.response.changed() {
                            doc.dirty = true;
                            if self.search.open {
                                self.search.recompute(&doc.text);
                            }
                        }
                    });
                });
        });
    }

    fn draw_modals(&mut self, ctx: &egui::Context) {
        if self.goto_open {
            egui::Window::new("Go to Line")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Line number:");
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.goto_input).desired_width(100.0),
                        );
                        if self.goto_focus {
                            resp.request_focus();
                            self.goto_focus = false;
                        }
                        let enter = resp.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if ui.button("Go").clicked() || enter {
                            if let Ok(line) = self.goto_input.trim().parse::<usize>() {
                                let doc = self.current_doc_mut();
                                let idx = doc.char_idx_for_line(line.max(1));
                                doc.pending_selection = Some((idx, idx));
                            }
                            self.goto_open = false;
                            self.focus_editor = true;
                        }
                        if ui.button("Cancel").clicked() {
                            self.goto_open = false;
                            self.focus_editor = true;
                        }
                    });
                });
        }

        if let Some(action) = self.pending_action.clone() {
            let prompt_text = match &action {
                PendingAction::CloseTab(idx) => {
                    format!("Save changes to {}?", self.docs[*idx].title())
                }
                PendingAction::ExitApp => {
                    "You have unsaved changes. Save before exiting?".to_string()
                }
            };

            egui::Window::new("Unsaved Changes")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(prompt_text);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            match action {
                                PendingAction::CloseTab(idx) => {
                                    if self.save_tab(idx) {
                                        self.force_close_tab(idx);
                                        self.pending_action = None;
                                    }
                                }
                                PendingAction::ExitApp => {
                                    let mut all_saved = true;
                                    for idx in 0..self.docs.len() {
                                        if self.docs[idx].dirty && !self.save_tab(idx) {
                                            all_saved = false;
                                            break;
                                        }
                                    }
                                    if all_saved {
                                        self.pending_action = None;
                                        self.allow_close = true;
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                }
                            }
                        }
                        if ui.button("Don't Save").clicked() {
                            match action {
                                PendingAction::CloseTab(idx) => {
                                    self.force_close_tab(idx);
                                    self.pending_action = None;
                                }
                                PendingAction::ExitApp => {
                                    self.pending_action = None;
                                    self.allow_close = true;
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            }
                        }
                        if ui.button("Cancel").clicked() {
                            self.pending_action = None;
                        }
                    });
                });
        }
    }
}

impl eframe::App for NotepadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let title = format!("{} - Rust Notepad", self.current_doc().title());
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));

        self.handle_shortcuts(ctx);
        self.draw_menu_bar(ctx);
        self.draw_tab_bar(ctx);
        self.draw_search_bar(ctx);
        self.draw_status_bar(ctx);
        self.draw_editor(ctx);
        self.draw_modals(ctx);
    }
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    if dark {
        ctx.set_visuals(egui::Visuals::dark());
    } else {
        ctx.set_visuals(egui::Visuals::light());
    }
}
