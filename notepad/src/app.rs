use crate::config::AppConfig;
use crate::document::{Document, Encoding, LineEnding, SessionData};
use crate::search::SearchState;
use crate::syntax::{self, Language};
use crate::transforms::{self, TextCase};
use eframe::egui;
use eframe::egui::text::{CCursor, CCursorRange};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy)]
enum CommandId {
    NewTab,
    OpenFile,
    Save,
    SaveAs,
    CloseTab,
    Find,
    Replace,
    GoToLine,
    DuplicateLine,
    DeleteLine,
    MoveLineUp,
    MoveLineDown,
    InsertTimestamp,
    TrimWhitespace,
    SortAsc,
    SortDesc,
    CaseUpper,
    CaseLower,
    CaseTitle,
    ToggleZen,
    ToggleWordWrap,
    ToggleLineNumbers,
    ToggleSyntax,
    ToggleStatusBar,
    ToggleMonospace,
    ToggleDarkMode,
    ToggleAutoSave,
    ZoomIn,
    ZoomOut,
    ZoomReset,
}

struct PaletteCommand {
    id: CommandId,
    label: &'static str,
    shortcut: &'static str,
}

const COMMANDS: &[PaletteCommand] = &[
    PaletteCommand { id: CommandId::NewTab, label: "File: New Tab", shortcut: "Ctrl+N" },
    PaletteCommand { id: CommandId::OpenFile, label: "File: Open...", shortcut: "Ctrl+O" },
    PaletteCommand { id: CommandId::Save, label: "File: Save", shortcut: "Ctrl+S" },
    PaletteCommand { id: CommandId::SaveAs, label: "File: Save As...", shortcut: "Ctrl+Shift+S" },
    PaletteCommand { id: CommandId::CloseTab, label: "File: Close Tab", shortcut: "Ctrl+W" },
    PaletteCommand { id: CommandId::Find, label: "Edit: Find", shortcut: "Ctrl+F" },
    PaletteCommand { id: CommandId::Replace, label: "Edit: Replace", shortcut: "Ctrl+H" },
    PaletteCommand { id: CommandId::GoToLine, label: "Edit: Go to Line", shortcut: "Ctrl+G" },
    PaletteCommand { id: CommandId::DuplicateLine, label: "Edit: Duplicate Line", shortcut: "Ctrl+D" },
    PaletteCommand { id: CommandId::DeleteLine, label: "Edit: Delete Line", shortcut: "Ctrl+Shift+K" },
    PaletteCommand { id: CommandId::MoveLineUp, label: "Edit: Move Line Up", shortcut: "Alt+Up" },
    PaletteCommand { id: CommandId::MoveLineDown, label: "Edit: Move Line Down", shortcut: "Alt+Down" },
    PaletteCommand { id: CommandId::InsertTimestamp, label: "Edit: Insert Date/Time", shortcut: "F5" },
    PaletteCommand { id: CommandId::TrimWhitespace, label: "Transform: Trim Trailing Whitespace", shortcut: "" },
    PaletteCommand { id: CommandId::SortAsc, label: "Transform: Sort Lines (A -> Z)", shortcut: "" },
    PaletteCommand { id: CommandId::SortDesc, label: "Transform: Sort Lines (Z -> A)", shortcut: "" },
    PaletteCommand { id: CommandId::CaseUpper, label: "Transform: UPPERCASE", shortcut: "" },
    PaletteCommand { id: CommandId::CaseLower, label: "Transform: lowercase", shortcut: "" },
    PaletteCommand { id: CommandId::CaseTitle, label: "Transform: Title Case", shortcut: "" },
    PaletteCommand { id: CommandId::ToggleZen, label: "View: Toggle Zen Mode", shortcut: "F11" },
    PaletteCommand { id: CommandId::ToggleWordWrap, label: "View: Toggle Word Wrap", shortcut: "Alt+Z" },
    PaletteCommand { id: CommandId::ToggleLineNumbers, label: "View: Toggle Line Numbers", shortcut: "" },
    PaletteCommand { id: CommandId::ToggleSyntax, label: "View: Toggle Syntax Highlighting", shortcut: "" },
    PaletteCommand { id: CommandId::ToggleStatusBar, label: "View: Toggle Status Bar", shortcut: "" },
    PaletteCommand { id: CommandId::ToggleMonospace, label: "View: Toggle Monospace Font", shortcut: "" },
    PaletteCommand { id: CommandId::ToggleDarkMode, label: "View: Toggle Dark / Light Theme", shortcut: "" },
    PaletteCommand { id: CommandId::ToggleAutoSave, label: "File: Toggle Auto-Save", shortcut: "" },
    PaletteCommand { id: CommandId::ZoomIn, label: "View: Zoom In", shortcut: "Ctrl++" },
    PaletteCommand { id: CommandId::ZoomOut, label: "View: Zoom Out", shortcut: "Ctrl+-" },
    PaletteCommand { id: CommandId::ZoomReset, label: "View: Reset Zoom", shortcut: "Ctrl+0" },
];

pub struct NotepadApp {
    docs: Vec<Document>,
    active_tab: usize,
    next_id: u64,
    config: AppConfig,
    search: SearchState,
    zen_mode: bool,
    palette_open: bool,
    palette_query: String,
    palette_selected: usize,
    palette_focus: bool,
    goto_open: bool,
    goto_input: String,
    goto_focus: bool,
    pending_close_tab: Option<usize>,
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
            zen_mode: false,
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            palette_focus: false,
            goto_open: false,
            goto_input: String::new(),
            goto_focus: false,
            pending_close_tab: None,
            status_message: None,
            focus_editor: true,
        };

        // Restore previous session if no explicit CLI files were passed
        if initial_files.is_empty() {
            app.restore_session();
        } else {
            for path in initial_files {
                app.open_path(&path);
            }
        }

        if app.docs.is_empty() {
            app.new_tab();
        }
        app
    }

    fn restore_session(&mut self) {
        let Some(session) = SessionData::load() else {
            return;
        };
        for tab in session.tabs {
            let id = self.alloc_id();
            if let Some(text) = tab.text {
                let mut doc = Document::new(id);
                doc.path = tab.path.clone();
                doc.text = text;
                doc.dirty = tab.dirty;
                doc.line_ending = tab.line_ending;
                doc.encoding = tab.encoding;
                doc.language = Language::from_path(tab.path.as_deref());
                doc.cursor_char_idx = tab.cursor_char_idx;
                doc.pending_selection = Some((tab.cursor_char_idx, tab.cursor_char_idx));
                self.docs.push(doc);
            } else if let Some(path) = tab.path {
                if let Ok(mut doc) = Document::from_file(id, &path) {
                    doc.cursor_char_idx = tab.cursor_char_idx;
                    doc.pending_selection = Some((tab.cursor_char_idx, tab.cursor_char_idx));
                    self.docs.push(doc);
                }
            }
        }
        if !self.docs.is_empty() {
            self.active_tab = session.active_tab.min(self.docs.len() - 1);
        }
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
            .add_filter(
                "Text & Code",
                &[
                    "txt", "md", "rs", "py", "js", "ts", "json", "toml", "log", "csv", "xml",
                    "yaml", "yml", "html", "css", "sql",
                ],
            )
            .add_filter("All Files", &["*"])
            .pick_files()
        {
            for path in paths {
                self.open_path(&path);
            }
        }
    }

    fn open_path(&mut self, path: &Path) {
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
            self.pending_close_tab = Some(idx);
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

    fn zoom_by(&mut self, delta: f32) {
        self.config.font_size = (self.config.font_size + delta).clamp(8.0, 48.0);
        self.config.save();
    }

    fn reset_zoom(&mut self) {
        self.config.font_size = 13.5;
        self.config.save();
    }

    fn execute_command(&mut self, ctx: &egui::Context, cmd: CommandId) {
        match cmd {
            CommandId::NewTab => self.new_tab(),
            CommandId::OpenFile => self.open_dialog(),
            CommandId::Save => {
                self.save_tab(self.active_tab);
            }
            CommandId::SaveAs => {
                self.save_tab_as(self.active_tab);
            }
            CommandId::CloseTab => self.request_close_tab(self.active_tab),
            CommandId::Find => {
                self.search.open = true;
                self.search.show_replace = false;
                self.search.focus_find_input = true;
                let text = &self.docs[self.active_tab].text;
                self.search.recompute(text);
            }
            CommandId::Replace => {
                self.search.open = true;
                self.search.show_replace = true;
                self.search.focus_find_input = true;
                let text = &self.docs[self.active_tab].text;
                self.search.recompute(text);
            }
            CommandId::GoToLine => {
                self.goto_open = true;
                self.goto_focus = true;
                self.goto_input.clear();
            }
            CommandId::DuplicateLine => {
                let doc = self.current_doc_mut();
                let new_c = transforms::duplicate_line(&mut doc.text, doc.cursor_char_idx);
                doc.pending_selection = Some((new_c, new_c));
                doc.dirty = true;
            }
            CommandId::DeleteLine => {
                let doc = self.current_doc_mut();
                let new_c = transforms::delete_line(&mut doc.text, doc.cursor_char_idx);
                doc.pending_selection = Some((new_c, new_c));
                doc.dirty = true;
            }
            CommandId::MoveLineUp => {
                let doc = self.current_doc_mut();
                let new_c = transforms::move_line_up(&mut doc.text, doc.cursor_char_idx);
                doc.pending_selection = Some((new_c, new_c));
                doc.dirty = true;
            }
            CommandId::MoveLineDown => {
                let doc = self.current_doc_mut();
                let new_c = transforms::move_line_down(&mut doc.text, doc.cursor_char_idx);
                doc.pending_selection = Some((new_c, new_c));
                doc.dirty = true;
            }
            CommandId::InsertTimestamp => {
                let doc = self.current_doc_mut();
                let new_c = transforms::insert_timestamp(&mut doc.text, doc.cursor_char_idx);
                doc.pending_selection = Some((new_c, new_c));
                doc.dirty = true;
            }
            CommandId::TrimWhitespace => {
                let doc = self.current_doc_mut();
                if transforms::trim_trailing_whitespace(&mut doc.text) {
                    doc.dirty = true;
                }
            }
            CommandId::SortAsc => {
                let doc = self.current_doc_mut();
                if transforms::sort_lines(&mut doc.text, false) {
                    doc.dirty = true;
                }
            }
            CommandId::SortDesc => {
                let doc = self.current_doc_mut();
                if transforms::sort_lines(&mut doc.text, true) {
                    doc.dirty = true;
                }
            }
            CommandId::CaseUpper => {
                let doc = self.current_doc_mut();
                let (s, e) = doc.selection_range;
                if transforms::transform_range_case(&mut doc.text, s, e, TextCase::Upper) {
                    doc.dirty = true;
                }
            }
            CommandId::CaseLower => {
                let doc = self.current_doc_mut();
                let (s, e) = doc.selection_range;
                if transforms::transform_range_case(&mut doc.text, s, e, TextCase::Lower) {
                    doc.dirty = true;
                }
            }
            CommandId::CaseTitle => {
                let doc = self.current_doc_mut();
                let (s, e) = doc.selection_range;
                if transforms::transform_range_case(&mut doc.text, s, e, TextCase::Title) {
                    doc.dirty = true;
                }
            }
            CommandId::ToggleZen => {
                self.zen_mode = !self.zen_mode;
                self.focus_editor = true;
            }
            CommandId::ToggleWordWrap => {
                self.config.word_wrap = !self.config.word_wrap;
                self.config.save();
            }
            CommandId::ToggleLineNumbers => {
                self.config.show_line_numbers = !self.config.show_line_numbers;
                self.config.save();
            }
            CommandId::ToggleSyntax => {
                self.config.syntax_highlighting = !self.config.syntax_highlighting;
                self.config.save();
            }
            CommandId::ToggleStatusBar => {
                self.config.show_status_bar = !self.config.show_status_bar;
                self.config.save();
            }
            CommandId::ToggleMonospace => {
                self.config.monospace = !self.config.monospace;
                self.config.save();
            }
            CommandId::ToggleDarkMode => {
                self.config.dark_mode = !self.config.dark_mode;
                apply_theme(ctx, self.config.dark_mode);
                self.config.save();
            }
            CommandId::ToggleAutoSave => {
                self.config.auto_save = !self.config.auto_save;
                self.config.save();
            }
            CommandId::ZoomIn => self.zoom_by(1.5),
            CommandId::ZoomOut => self.zoom_by(-1.5),
            CommandId::ZoomReset => self.reset_zoom(),
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let (ctrl, shift, alt) = ctx.input(|i| {
            (
                i.modifiers.ctrl || i.modifiers.command,
                i.modifiers.shift,
                i.modifiers.alt,
            )
        });

        if (ctrl && shift && ctx.input(|i| i.key_pressed(egui::Key::P)))
            || ctx.input(|i| i.key_pressed(egui::Key::F1))
        {
            self.palette_open = !self.palette_open;
            if self.palette_open {
                self.palette_query.clear();
                self.palette_selected = 0;
                self.palette_focus = true;
            } else {
                self.focus_editor = true;
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.execute_command(ctx, CommandId::ToggleZen);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F5)) {
            self.execute_command(ctx, CommandId::InsertTimestamp);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::N)) {
            self.execute_command(ctx, CommandId::NewTab);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::T)) {
            self.execute_command(ctx, CommandId::NewTab);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::O)) {
            self.execute_command(ctx, CommandId::OpenFile);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.execute_command(ctx, CommandId::Save);
        }
        if ctrl && shift && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.execute_command(ctx, CommandId::SaveAs);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::W)) {
            self.execute_command(ctx, CommandId::CloseTab);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::F)) {
            self.execute_command(ctx, CommandId::Find);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::H)) {
            self.execute_command(ctx, CommandId::Replace);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::G)) {
            self.execute_command(ctx, CommandId::GoToLine);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::D)) {
            self.execute_command(ctx, CommandId::DuplicateLine);
        }
        if ctrl && shift && ctx.input(|i| i.key_pressed(egui::Key::K)) {
            self.execute_command(ctx, CommandId::DeleteLine);
        }
        if alt && ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            self.execute_command(ctx, CommandId::MoveLineUp);
        }
        if alt && ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            self.execute_command(ctx, CommandId::MoveLineDown);
        }
        if alt && ctx.input(|i| i.key_pressed(egui::Key::Z)) {
            self.execute_command(ctx, CommandId::ToggleWordWrap);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F3)) && self.search.open {
            let m = if shift {
                self.search.prev_match().cloned()
            } else {
                self.search.next_match().cloned()
            };
            if let Some(m) = m {
                self.current_doc_mut().pending_selection = Some((m.char_start, m.char_end));
            }
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus))
        {
            self.zoom_by(1.5);
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Minus)) {
            self.zoom_by(-1.5);
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Num0)) {
            self.reset_zoom();
        }
        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Tab)) && self.docs.len() > 1 {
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
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.palette_open {
                self.palette_open = false;
                self.focus_editor = true;
            } else if self.goto_open {
                self.goto_open = false;
                self.focus_editor = true;
            } else if self.search.open {
                self.search.open = false;
                self.focus_editor = true;
            } else if self.zen_mode {
                self.zen_mode = false;
                self.focus_editor = true;
            }
        }

        if ctrl {
            let scroll_y = ctx.input(|i| i.raw_scroll_delta.y);
            if scroll_y > 0.0 {
                self.zoom_by(1.0);
            } else if scroll_y < 0.0 {
                self.zoom_by(-1.0);
            }
        }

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

    fn draw_top_header(&mut self, ctx: &egui::Context) {
        if self.zen_mode {
            return;
        }
        let panel_bg = if self.config.dark_mode {
            egui::Color32::from_rgb(24, 27, 34)
        } else {
            egui::Color32::from_rgb(218, 215, 205)
        };

        egui::TopBottomPanel::top("header_bar")
            .frame(
                egui::Frame::NONE
                    .fill(panel_bg)
                    .inner_margin(egui::Margin::symmetric(8, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Compact Menu button
                    ui.menu_button("☰", |ui| {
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
                                        if ui.button(path.to_string_lossy().to_string()).clicked() {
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
                            if ui
                                .checkbox(&mut self.config.auto_save, "Auto-Save")
                                .changed()
                            {
                                self.config.save();
                            }
                            ui.separator();
                            if ui.button("Close Tab\tCtrl+W").clicked() {
                                self.request_close_tab(self.active_tab);
                                ui.close_menu();
                            }
                        });

                        ui.menu_button("Edit", |ui| {
                            if ui.button("Find...\tCtrl+F").clicked() {
                                self.execute_command(ctx, CommandId::Find);
                                ui.close_menu();
                            }
                            if ui.button("Replace...\tCtrl+H").clicked() {
                                self.execute_command(ctx, CommandId::Replace);
                                ui.close_menu();
                            }
                            if ui.button("Go to Line...\tCtrl+G").clicked() {
                                self.execute_command(ctx, CommandId::GoToLine);
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Duplicate Line\tCtrl+D").clicked() {
                                self.execute_command(ctx, CommandId::DuplicateLine);
                                ui.close_menu();
                            }
                            if ui.button("Delete Line\tCtrl+Shift+K").clicked() {
                                self.execute_command(ctx, CommandId::DeleteLine);
                                ui.close_menu();
                            }
                            if ui.button("Insert Date/Time\tF5").clicked() {
                                self.execute_command(ctx, CommandId::InsertTimestamp);
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Trim Trailing Whitespace").clicked() {
                                self.execute_command(ctx, CommandId::TrimWhitespace);
                                ui.close_menu();
                            }
                            if ui.button("Sort Lines (A -> Z)").clicked() {
                                self.execute_command(ctx, CommandId::SortAsc);
                                ui.close_menu();
                            }
                            if ui.button("UPPERCASE").clicked() {
                                self.execute_command(ctx, CommandId::CaseUpper);
                                ui.close_menu();
                            }
                            if ui.button("lowercase").clicked() {
                                self.execute_command(ctx, CommandId::CaseLower);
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
                                .checkbox(
                                    &mut self.config.syntax_highlighting,
                                    "Syntax Highlighting",
                                )
                                .changed()
                            {
                                self.config.save();
                            }
                            if ui
                                .checkbox(&mut self.config.show_status_bar, "Status Bar")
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
                            if ui.button("Zen Mode\tF11").clicked() {
                                self.execute_command(ctx, CommandId::ToggleZen);
                                ui.close_menu();
                            }
                        });

                        ui.separator();
                        if ui.button("Command Palette\tCtrl+Shift+P").clicked() {
                            self.palette_open = true;
                            self.palette_query.clear();
                            self.palette_selected = 0;
                            self.palette_focus = true;
                            ui.close_menu();
                        }
                    });

                    ui.separator();

                    // Right-side quick utility buttons
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let theme_icon = if self.config.dark_mode { "☀" } else { "🌙" };
                        if ui
                            .small_button(theme_icon)
                            .on_hover_text("Toggle Dark / Light Theme")
                            .clicked()
                        {
                            self.execute_command(ctx, CommandId::ToggleDarkMode);
                        }
                        if ui
                            .small_button("⛶")
                            .on_hover_text("Zen Mode (F11)")
                            .clicked()
                        {
                            self.execute_command(ctx, CommandId::ToggleZen);
                        }
                        if ui
                            .small_button("⌘")
                            .on_hover_text("Command Palette (Ctrl+Shift+P)")
                            .clicked()
                        {
                            self.palette_open = true;
                            self.palette_query.clear();
                            self.palette_selected = 0;
                            self.palette_focus = true;
                        }

                        // Scrollable tabs in remaining space
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            egui::ScrollArea::horizontal()
                                .id_salt("tabs_scroll")
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let mut switch_to = None;
                                        let mut close_idx = None;

                                        for (idx, doc) in self.docs.iter().enumerate() {
                                            let is_active = idx == self.active_tab;
                                            let title = doc.title();
                                            let pill_bg = if is_active {
                                                if self.config.dark_mode {
                                                    egui::Color32::from_rgb(38, 43, 54)
                                                } else {
                                                    egui::Color32::from_rgb(232, 230, 223)
                                                }
                                            } else {
                                                egui::Color32::TRANSPARENT
                                            };

                                            egui::Frame::NONE
                                                .fill(pill_bg)
                                                .corner_radius(6.0)
                                                .inner_margin(egui::Margin::symmetric(8, 3))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        let tab_resp =
                                                            ui.selectable_label(is_active, &title);
                                                        if let Some(p) = &doc.path {
                                                            tab_resp
                                                                .clone()
                                                                .on_hover_text(p.display().to_string());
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

                                        if ui
                                            .small_button("+")
                                            .on_hover_text("New tab (Ctrl+N)")
                                            .clicked()
                                        {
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
                    });
                });

                if let Some(msg) = &self.status_message {
                    ui.colored_label(egui::Color32::from_rgb(235, 95, 95), msg);
                }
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
                        .desired_width(210.0)
                        .hint_text("Search..."),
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

                let mut recompute = false;
                recompute |= ui
                    .toggle_value(&mut self.search.case_sensitive, "Aa")
                    .on_hover_text("Match Case")
                    .changed();
                recompute |= ui
                    .toggle_value(&mut self.search.whole_word, "W")
                    .on_hover_text("Whole Word")
                    .changed();
                recompute |= ui
                    .toggle_value(&mut self.search.use_regex, ".*")
                    .on_hover_text("Regular Expression")
                    .changed();
                if recompute {
                    let text = &self.docs[self.active_tab].text;
                    self.search.recompute(text);
                }

                if let Some(err) = &self.search.regex_error {
                    ui.colored_label(egui::Color32::from_rgb(235, 95, 95), "Invalid regex")
                        .on_hover_text(err);
                } else if !self.search.query.is_empty() {
                    let label = if self.search.matches.is_empty() {
                        "0 / 0".to_string()
                    } else {
                        let idx = self.search.active_match.unwrap_or(0) + 1;
                        format!("{idx} / {}", self.search.matches.len())
                    };
                    ui.label(label);
                }

                if ui.small_button("↑").on_hover_text("Previous (Shift+F3)").clicked() {
                    if let Some(m) = self.search.prev_match().cloned() {
                        self.current_doc_mut().pending_selection =
                            Some((m.char_start, m.char_end));
                    }
                }
                if ui.small_button("↓").on_hover_text("Next (F3)").clicked() {
                    if let Some(m) = self.search.next_match().cloned() {
                        self.current_doc_mut().pending_selection =
                            Some((m.char_start, m.char_end));
                    }
                }
                if ui.small_button("×").on_hover_text("Close (Esc)").clicked() {
                    self.search.open = false;
                    self.focus_editor = true;
                }
            });

            if self.search.show_replace {
                ui.horizontal(|ui| {
                    ui.label("Replace:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search.replace_with)
                            .desired_width(196.0)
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
                    if ui.button("All").clicked() {
                        let doc = &mut self.docs[self.active_tab];
                        if self.search.replace_all(&mut doc.text) > 0 {
                            doc.dirty = true;
                        }
                    }
                });
            }
        });
    }

    fn draw_status_bar(&mut self, ctx: &egui::Context) {
        if self.zen_mode || !self.config.show_status_bar {
            return;
        }
        let panel_bg = if self.config.dark_mode {
            egui::Color32::from_rgb(24, 27, 34)
        } else {
            egui::Color32::from_rgb(218, 215, 205)
        };

        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::NONE
                    .fill(panel_bg)
                    .inner_margin(egui::Margin::symmetric(10, 3)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let doc = self.current_doc();
                    let (ln, col) = doc.cursor_line_col();
                    let words = doc.word_count();
                    let chars = doc.char_count();
                    let mins = (words + 199) / 200;

                    ui.label(
                        egui::RichText::new(format!(
                            "Ln {ln}, Col {col}   ·   {words} words ({mins} min read)   ·   {chars} chars"
                        ))
                        .small(),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let zoom_pct = ((self.config.font_size / 13.5) * 100.0).round() as i32;
                        if ui
                            .small_button(format!("{zoom_pct}%"))
                            .on_hover_text("Click to reset zoom")
                            .clicked()
                        {
                            self.reset_zoom();
                        }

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

                        let lang_label = self.current_doc().language.label();
                        ui.menu_button(lang_label, |ui| {
                            for &lang in Language::all() {
                                if ui.button(lang.label()).clicked() {
                                    self.current_doc_mut().language = lang;
                                    ui.close_menu();
                                }
                            }
                        });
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
        let dark_mode = self.config.dark_mode;
        let syntax_enabled = self.config.syntax_highlighting;
        let search_matches = if self.search.open {
            self.search.matches.clone()
        } else {
            Vec::new()
        };
        let active_match = if self.search.open {
            self.search.active_match
        } else {
            None
        };

        let editor_bg = if dark_mode {
            egui::Color32::from_rgb(22, 24, 29)
        } else {
            egui::Color32::from_rgb(232, 230, 223)
        };

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(editor_bg)
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ctx, |ui| {
                let doc_id = self.docs[self.active_tab].id;
                let edit_id = egui::Id::new(("editor", doc_id));
                let avail_height = ui.available_height();
                let is_empty_untitled = self.docs[self.active_tab].path.is_none()
                    && self.docs[self.active_tab].text.is_empty();

                egui::ScrollArea::both()
                    .id_salt(("editor_scroll", doc_id))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            if show_gutter {
                                let line_count = self.docs[self.active_tab].line_count();
                                let digits = line_count.to_string().len().max(3);
                                let mut gutter_text =
                                    String::with_capacity(line_count * (digits + 1));
                                for n in 1..=line_count {
                                    use std::fmt::Write;
                                    let _ = writeln!(gutter_text, "{n:>width$}", width = digits);
                                }
                                let gutter_color = if dark_mode {
                                    egui::Color32::from_rgb(82, 89, 104)
                                } else {
                                    egui::Color32::from_rgb(160, 163, 175)
                                };
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(gutter_text)
                                            .font(font_id.clone())
                                            .color(gutter_color),
                                    )
                                    .selectable(false),
                                );
                                ui.add_space(6.0);
                            }

                            let doc = &mut self.docs[self.active_tab];
                            let language = doc.language;
                            let mut layouter =
                                |ui: &egui::Ui, string: &str, wrap_width: f32| {
                                    let job = syntax::build_layout_job(
                                        string,
                                        &font_id,
                                        wrap_width,
                                        dark_mode,
                                        language,
                                        syntax_enabled,
                                        &search_matches,
                                        active_match,
                                    );
                                    ui.fonts(|f| f.layout_job(job))
                                };

                            let mut edit = egui::TextEdit::multiline(&mut doc.text)
                                .id(edit_id)
                                .font(font_id.clone())
                                .frame(false)
                                .lock_focus(true)
                                .layouter(&mut layouter)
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
                                let range =
                                    CCursorRange::two(CCursor::new(start), CCursor::new(end));
                                output.state.cursor.set_char_range(Some(range));
                                output.state.store(ctx, edit_id);
                                output.response.request_focus();
                            }

                            if let Some(cursor_range) = output.cursor_range {
                                doc.cursor_char_idx = cursor_range.primary.ccursor.index;
                                let s = cursor_range.primary.ccursor.index;
                                let e = cursor_range.secondary.ccursor.index;
                                doc.selection_range = (s, e);
                            }

                            if output.response.changed() {
                                doc.dirty = true;
                                if self.config.auto_save && doc.path.is_some() {
                                    let _ = doc.save();
                                }
                                if self.search.open {
                                    self.search.recompute(&doc.text);
                                }
                            }
                        });
                    });

                // Subtle, non-blocking empty state watermark
                if is_empty_untitled {
                    let rect = ui.max_rect();
                    let hint_color = if dark_mode {
                        egui::Color32::from_rgba_unmultiplied(150, 160, 180, 75)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(110, 115, 128, 95)
                    };
                    ui.painter().text(
                        rect.center() - egui::vec2(0.0, 24.0),
                        egui::Align2::CENTER_CENTER,
                        "fastNotepad",
                        egui::FontId::proportional(26.0),
                        hint_color,
                    );
                    ui.painter().text(
                        rect.center() + egui::vec2(0.0, 12.0),
                        egui::Align2::CENTER_CENTER,
                        "Ctrl+O Open   ·   Ctrl+Shift+P Commands   ·   F11 Zen Mode",
                        egui::FontId::proportional(13.0),
                        hint_color,
                    );
                }
            });
    }

    fn draw_modals(&mut self, ctx: &egui::Context) {
        if self.palette_open {
            let query_lower = self.palette_query.to_lowercase();
            let filtered: Vec<&PaletteCommand> = COMMANDS
                .iter()
                .filter(|c| {
                    query_lower.is_empty() || c.label.to_lowercase().contains(&query_lower)
                })
                .collect();

            if !filtered.is_empty() && self.palette_selected >= filtered.len() {
                self.palette_selected = filtered.len() - 1;
            }

            let mut chosen_cmd: Option<CommandId> = None;

            egui::Window::new("Command Palette")
                .title_bar(false)
                .collapsible(false)
                .resizable(false)
                .default_width(440.0)
                .max_width(440.0)
                .anchor(egui::Align2::CENTER_TOP, [0.0, 64.0])
                .show(ctx, |ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.palette_query)
                            .desired_width(f32::INFINITY)
                            .hint_text("Type a command..."),
                    );
                    if self.palette_focus {
                        resp.request_focus();
                        self.palette_focus = false;
                    }
                    if resp.changed() {
                        self.palette_selected = 0;
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) && !filtered.is_empty() {
                        self.palette_selected = (self.palette_selected + 1) % filtered.len();
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) && !filtered.is_empty() {
                        self.palette_selected = if self.palette_selected == 0 {
                            filtered.len() - 1
                        } else {
                            self.palette_selected - 1
                        };
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        if let Some(cmd) = filtered.get(self.palette_selected) {
                            chosen_cmd = Some(cmd.id);
                        }
                    }

                    ui.separator();
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        for (idx, cmd) in filtered.iter().enumerate() {
                            let selected = idx == self.palette_selected;
                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(selected, cmd.label)
                                    .clicked()
                                {
                                    chosen_cmd = Some(cmd.id);
                                }
                                if !cmd.shortcut.is_empty() {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.weak(cmd.shortcut);
                                        },
                                    );
                                }
                            });
                        }
                        if filtered.is_empty() {
                            ui.weak("No matching commands");
                        }
                    });
                });

            if let Some(cmd) = chosen_cmd {
                self.palette_open = false;
                self.focus_editor = true;
                self.execute_command(ctx, cmd);
            }
        }

        if self.goto_open {
            egui::Window::new("Go to Line")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Line:");
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.goto_input).desired_width(100.0),
                        );
                        if self.goto_focus {
                            resp.request_focus();
                            self.goto_focus = false;
                        }
                        let enter =
                            resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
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

        if let Some(idx) = self.pending_close_tab {
            let title = self.docs[idx].title();
            egui::Window::new("Unsaved Changes")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(format!("Save changes to {title}?"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() && self.save_tab(idx) {
                            self.force_close_tab(idx);
                            self.pending_close_tab = None;
                        }
                        if ui.button("Don't Save").clicked() {
                            self.force_close_tab(idx);
                            self.pending_close_tab = None;
                        }
                        if ui.button("Cancel").clicked() {
                            self.pending_close_tab = None;
                        }
                    });
                });
        }
    }
}

impl eframe::App for NotepadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let title = format!("{} — fastNotepad", self.current_doc().title());
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));

        self.handle_shortcuts(ctx);
        self.draw_top_header(ctx);
        self.draw_search_bar(ctx);
        self.draw_status_bar(ctx);
        self.draw_editor(ctx);
        self.draw_modals(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        SessionData::save_from_docs(&self.docs, self.active_tab);
    }
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    if dark {
        visuals.panel_fill = egui::Color32::from_rgb(24, 27, 34);
        visuals.extreme_bg_color = egui::Color32::from_rgb(22, 24, 29);
        visuals.selection.bg_fill = egui::Color32::from_rgb(56, 86, 138);
    } else {
        visuals.panel_fill = egui::Color32::from_rgb(218, 215, 205);
        visuals.extreme_bg_color = egui::Color32::from_rgb(232, 230, 223);
        visuals.window_fill = egui::Color32::from_rgb(225, 222, 214);
        visuals.selection.bg_fill = egui::Color32::from_rgb(165, 192, 230);
    }
    ctx.set_visuals(visuals);
}
