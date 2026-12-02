use crate::actions;
use crate::calc::{self, CalcResult};
use crate::hotkey;
use crate::indexer::{self, EntryKind, IndexEntry, IndexState};
use crate::matcher::{self, ScoredMatch};
use eframe::egui;
use eframe::egui::text::LayoutJob;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Instant;

const BG_OBSIDIAN: egui::Color32 = egui::Color32::from_rgb(11, 14, 20);
const BG_PANEL: egui::Color32 = egui::Color32::from_rgb(16, 20, 29);
const BG_CARD: egui::Color32 = egui::Color32::from_rgb(22, 28, 40);
const NEON_CYAN: egui::Color32 = egui::Color32::from_rgb(0, 245, 212);
const NEON_BLUE: egui::Color32 = egui::Color32::from_rgb(56, 189, 248);
const NEON_PURPLE: egui::Color32 = egui::Color32::from_rgb(192, 132, 252);
const NEON_AMBER: egui::Color32 = egui::Color32::from_rgb(251, 191, 36);
const TEXT_MAIN: egui::Color32 = egui::Color32::from_rgb(226, 232, 240);
const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(120, 134, 155);

pub struct FastSearchApp {
    query: String,
    index: Arc<RwLock<IndexState>>,
    results: Vec<ScoredMatch>,
    selected: usize,
    calc_result: Option<CalcResult>,
    last_latency_us: u128,
    focus_input: bool,
    visible: bool,
    hotkey_toggle: Arc<AtomicBool>,
    status_toast: Option<(String, Instant)>,
    preview_cache_path: Option<String>,
    preview_cache_text: String,
}

impl FastSearchApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_hacker_theme(&cc.egui_ctx);

        let index = Arc::new(RwLock::new(IndexState::default()));
        indexer::start_indexing(Arc::clone(&index));

        let hotkey_toggle = Arc::new(AtomicBool::new(false));
        hotkey::start_hotkey_listener(cc.egui_ctx.clone(), Arc::clone(&hotkey_toggle));

        let mut app = Self {
            query: String::new(),
            index,
            results: Vec::new(),
            selected: 0,
            calc_result: None,
            last_latency_us: 0,
            focus_input: true,
            visible: true,
            hotkey_toggle,
            status_toast: None,
            preview_cache_path: None,
            preview_cache_text: String::new(),
        };
        app.recompute_results();
        app
    }

    fn set_toast(&mut self, msg: String) {
        self.status_toast = Some((msg, Instant::now()));
    }

    fn hide_window(&mut self, ctx: &egui::Context) {
        self.visible = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        self.visible = true;
        self.focus_input = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn recompute_results(&mut self) {
        let start = Instant::now();
        self.calc_result = calc::try_eval(&self.query);

        if let Ok(guard) = self.index.read() {
            self.results = matcher::search_entries(&guard.entries, &self.query, 40);
        }
        self.last_latency_us = start.elapsed().as_micros();
        if self.selected >= self.results.len() {
            self.selected = 0;
        }
        self.refresh_preview();
    }

    fn refresh_preview(&mut self) {
        let Some(entry) = self.selected_entry() else {
            self.preview_cache_path = None;
            self.preview_cache_text.clear();
            return;
        };
        let key = entry.path_display.clone();
        if self.preview_cache_path.as_ref() == Some(&key) {
            return;
        }
        self.preview_cache_path = Some(key);
        self.preview_cache_text = read_file_preview(&entry.path, entry.kind);
    }

    fn selected_entry(&self) -> Option<IndexEntry> {
        let m = self.results.get(self.selected)?;
        let guard = self.index.read().ok()?;
        guard.entries.get(m.entry_idx).cloned()
    }

    fn execute_primary(&mut self, ctx: &egui::Context) {
        let trimmed = self.query.trim();

        // 1. Shell command mode: `> cmd`
        if let Some(cmd) = trimmed.strip_prefix('>') {
            let cmd = cmd.trim();
            if !cmd.is_empty() {
                match actions::run_powershell_command(cmd) {
                    Ok(_) => self.hide_window(ctx),
                    Err(e) => self.set_toast(e),
                }
            }
            return;
        }

        // 2. Web search shortcuts: `g ...` or `gh ...`
        if let Some(q) = trimmed.strip_prefix("gh ") {
            let url = format!("https://github.com/search?q={}", url_encode(q.trim()));
            let _ = actions::open_url(&url);
            self.hide_window(ctx);
            return;
        }
        if let Some(q) = trimmed.strip_prefix("g ") {
            let url = format!("https://www.google.com/search?q={}", url_encode(q.trim()));
            let _ = actions::open_url(&url);
            self.hide_window(ctx);
            return;
        }

        // 3. Calculator result copy
        if let Some(calc) = &self.calc_result {
            let val = calc.display.clone();
            ctx.copy_text(val.clone());
            self.set_toast(format!("Copied {val} to clipboard"));
            return;
        }

        // 4. Launch selected entry
        if let Some(entry) = self.selected_entry() {
            if entry.sys_cmd == Some("sys:reindex") {
                indexer::start_indexing(Arc::clone(&self.index));
                self.set_toast("Reindexing started...".to_string());
                return;
            }
            match actions::launch_entry(&entry) {
                Ok(_) => self.hide_window(ctx),
                Err(e) => self.set_toast(e),
            }
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        if self.hotkey_toggle.swap(false, Ordering::SeqCst) {
            if self.visible {
                self.hide_window(ctx);
            } else {
                self.show_window(ctx);
            }
        }

        let ctrl = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if !self.query.is_empty() {
                self.query.clear();
                self.recompute_results();
                self.focus_input = true;
            } else {
                self.hide_window(ctx);
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) && !self.results.is_empty() {
            self.selected = (self.selected + 1) % self.results.len();
            self.refresh_preview();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) && !self.results.is_empty() {
            self.selected = if self.selected == 0 {
                self.results.len() - 1
            } else {
                self.selected - 1
            };
            self.refresh_preview();
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            if ctrl {
                if let Some(entry) = self.selected_entry() {
                    if entry.sys_cmd.is_none() {
                        match actions::reveal_in_explorer(&entry.path) {
                            Ok(_) => self.hide_window(ctx),
                            Err(e) => self.set_toast(e),
                        }
                    }
                }
            } else {
                self.execute_primary(ctx);
            }
        }

        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::C)) {
            if let Some(entry) = self.selected_entry() {
                ctx.copy_text(entry.path_display.clone());
                self.set_toast("Path copied to clipboard".to_string());
            }
        }
    }
}

impl eframe::App for FastSearchApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_keys(ctx);

        let (total_indexed, is_indexing) = self
            .index
            .read()
            .map(|g| (g.entries.len(), g.indexing))
            .unwrap_or((0, false));

        if is_indexing {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(BG_OBSIDIAN)
                    .stroke(egui::Stroke::new(1.2, NEON_CYAN.gamma_multiply(0.55)))
                    .corner_radius(10.0)
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| {
                // Top Search Input Bar
                egui::Frame::NONE
                    .fill(BG_PANEL)
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 48, 66)))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(">_")
                                    .monospace()
                                    .strong()
                                    .size(18.0)
                                    .color(NEON_CYAN),
                            );
                            ui.add_space(6.0);

                            let input_w = (ui.available_width() - 210.0).max(200.0);
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut self.query)
                                    .desired_width(input_w)
                                    .frame(false)
                                    .font(egui::FontId::monospace(17.0))
                                    .hint_text("Search apps, files, =calc, >shell, g web..."),
                            );
                            if self.focus_input {
                                resp.request_focus();
                                self.focus_input = false;
                            }
                            if resp.changed() {
                                self.selected = 0;
                                self.recompute_results();
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .small_button("×")
                                        .on_hover_text("Hide (Esc)")
                                        .clicked()
                                    {
                                        self.hide_window(ctx);
                                    }
                                    let lat_ms = self.last_latency_us as f64 / 1000.0;
                                    let status_text = if is_indexing {
                                        format!("SCANNING {total_indexed}")
                                    } else {
                                        format!("{total_indexed} ITEMS · {lat_ms:.2}ms")
                                    };
                                    ui.label(
                                        egui::RichText::new(status_text)
                                            .monospace()
                                            .size(11.0)
                                            .color(if is_indexing {
                                                NEON_AMBER
                                            } else {
                                                TEXT_MUTED
                                            }),
                                    );
                                },
                            );
                        });
                    });

                ui.add_space(10.0);

                // Special Inline Cards (=calc or >shell)
                if let Some(calc) = &self.calc_result {
                    egui::Frame::NONE
                        .fill(BG_CARD)
                        .stroke(egui::Stroke::new(1.0, NEON_CYAN.gamma_multiply(0.5)))
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                badge(ui, "CALC", NEON_CYAN);
                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new(&calc.display)
                                        .monospace()
                                        .strong()
                                        .size(20.0)
                                        .color(NEON_CYAN),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(&calc.details)
                                                .monospace()
                                                .size(12.0)
                                                .color(TEXT_MUTED),
                                        );
                                    },
                                );
                            });
                        });
                    ui.add_space(8.0);
                } else if let Some(cmd) = self.query.trim().strip_prefix('>') {
                    egui::Frame::NONE
                        .fill(BG_CARD)
                        .stroke(egui::Stroke::new(1.0, NEON_PURPLE.gamma_multiply(0.5)))
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                badge(ui, "SHELL", NEON_PURPLE);
                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new(format!("powershell -Command {}", cmd.trim()))
                                        .monospace()
                                        .color(TEXT_MAIN),
                                );
                            });
                        });
                    ui.add_space(8.0);
                }

                // Split Body: Results (left) + Live Inspector (right)
                let body_h = (ui.available_height() - 32.0).max(120.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), body_h),
                    egui::Layout::left_to_right(egui::Align::Min),
                    |ui| {
                        let total_w = ui.available_width();
                        let left_w = total_w * 0.56;
                        let right_w = total_w - left_w - 10.0;

                        // Left: Results List
                        ui.allocate_ui_with_layout(
                            egui::vec2(left_w, body_h),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                egui::ScrollArea::vertical()
                                    .id_salt("results_scroll")
                                    .show(ui, |ui| {
                                        let mut single_clicked_idx = None;
                                        let mut double_clicked_idx = None;
                                        if let Some(guard) = self.index.read().ok() {
                                            if self.results.is_empty() {
                                                ui.add_space(20.0);
                                                ui.label(
                                                    egui::RichText::new("No matching entries.")
                                                        .monospace()
                                                        .color(TEXT_MUTED),
                                                );
                                            }
                                            for (row_idx, m) in self.results.iter().enumerate() {
                                                let Some(entry) = guard.entries.get(m.entry_idx)
                                                else {
                                                    continue;
                                                };
                                                let is_sel = row_idx == self.selected;
                                                let row_bg = if is_sel {
                                                    BG_CARD
                                                } else {
                                                    egui::Color32::TRANSPARENT
                                                };
                                                let border = if is_sel {
                                                    egui::Stroke::new(
                                                        1.0,
                                                        NEON_CYAN.gamma_multiply(0.45),
                                                    )
                                                } else {
                                                    egui::Stroke::NONE
                                                };

                                                let resp = egui::Frame::NONE
                                                    .fill(row_bg)
                                                    .stroke(border)
                                                    .corner_radius(6.0)
                                                    .inner_margin(egui::Margin::symmetric(10, 6))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.horizontal(|ui| {
                                                            let col = kind_color(entry.kind);
                                                            badge(ui, entry.kind.badge(), col);
                                                            ui.add_space(8.0);
                                                            let job = highlight_name(
                                                                &entry.name,
                                                                &m.matched_indices,
                                                            );
                                                            ui.label(job);
                                                        });
                                                    })
                                                    .response
                                                    .interact(egui::Sense::click());

                                                if resp.clicked() {
                                                    single_clicked_idx = Some(row_idx);
                                                }
                                                if resp.double_clicked() {
                                                    double_clicked_idx = Some(row_idx);
                                                }
                                            }
                                        }
                                        if let Some(idx) = single_clicked_idx {
                                            self.selected = idx;
                                            self.refresh_preview();
                                        }
                                        if let Some(idx) = double_clicked_idx {
                                            self.selected = idx;
                                            self.execute_primary(ctx);
                                        }
                                    });
                            },
                        );

                        ui.add_space(10.0);

                        // Right: Live Inspector / Preview Pane
                        egui::Frame::NONE
                            .fill(BG_PANEL)
                            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(32, 40, 56)))
                            .corner_radius(8.0)
                            .inner_margin(egui::Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_width(right_w);
                                ui.set_height(body_h);

                                if let Some(entry) = self.selected_entry() {
                                    ui.label(
                                        egui::RichText::new(&entry.name)
                                            .strong()
                                            .size(16.0)
                                            .color(NEON_CYAN),
                                    );
                                    ui.label(
                                        egui::RichText::new(&entry.path_display)
                                            .monospace()
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                    );
                                    ui.separator();
                                    egui::ScrollArea::vertical()
                                        .id_salt("preview_scroll")
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new(&self.preview_cache_text)
                                                    .monospace()
                                                    .size(12.0)
                                                    .color(TEXT_MAIN),
                                            );
                                        });
                                } else {
                                    ui.label(
                                        egui::RichText::new("INSPECTOR")
                                            .monospace()
                                            .color(TEXT_MUTED),
                                    );
                                }
                            });
                    },
                );

                // Bottom Footer Hints
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(
                            "Enter: Open   ·   Ctrl+Enter: Explorer   ·   Ctrl+C: Copy Path   ·   Alt+Space: Toggle   ·   Esc: Hide",
                        )
                        .monospace()
                        .size(11.0)
                        .color(TEXT_MUTED),
                    );
                    if let Some((msg, ts)) = &self.status_toast {
                        if ts.elapsed().as_secs() < 3 {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(msg)
                                            .monospace()
                                            .size(11.0)
                                            .color(NEON_CYAN),
                                    );
                                },
                            );
                        }
                    }
                });
            });
    }
}

fn kind_color(kind: EntryKind) -> egui::Color32 {
    match kind {
        EntryKind::App => NEON_CYAN,
        EntryKind::System => NEON_PURPLE,
        EntryKind::Dir => NEON_AMBER,
        EntryKind::File => NEON_BLUE,
    }
}

fn badge(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    egui::Frame::NONE
        .fill(color.gamma_multiply(0.16))
        .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.5)))
        .corner_radius(4.0)
        .inner_margin(egui::Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .monospace()
                    .strong()
                    .size(10.5)
                    .color(color),
            );
        });
}

fn highlight_name(name: &str, matched: &[usize]) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font = egui::FontId::proportional(14.0);
    for (idx, ch) in name.chars().enumerate() {
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        let is_hit = matched.binary_search(&idx).is_ok();
        let color = if is_hit { NEON_CYAN } else { TEXT_MAIN };
        job.append(s, 0.0, egui::TextFormat::simple(font.clone(), color));
    }
    job
}

fn read_file_preview(path: &Path, kind: EntryKind) -> String {
    match kind {
        EntryKind::System => "Built-in Windows / fastSearch command.\nPress Enter to execute.".into(),
        EntryKind::App => format!("Application shortcut / executable.\n\nPath:\n{}", path.display()),
        EntryKind::Dir => {
            let mut items = Vec::new();
            if let Ok(rd) = fs::read_dir(path) {
                for entry in rd.filter_map(Result::ok).take(20) {
                    items.push(format!("  • {}", entry.file_name().to_string_lossy()));
                }
            }
            if items.is_empty() {
                "Empty directory.".into()
            } else {
                format!("Directory contents:\n\n{}", items.join("\n"))
            }
        }
        EntryKind::File => {
            let meta = fs::metadata(path).ok();
            let size = meta.map(|m| m.len()).unwrap_or(0);
            let mut buf = Vec::with_capacity(2048);
            if let Ok(mut f) = fs::File::open(path) {
                let _ = f.by_ref().take(2048).read_to_end(&mut buf);
            }
            if buf.contains(&0) {
                format!("Binary file ({size} bytes)")
            } else {
                let text = String::from_utf8_lossy(&buf);
                format!("Size: {size} bytes\n\n{text}")
            }
        }
    }
}

fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b' ' => "+".to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn apply_hacker_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_OBSIDIAN;
    visuals.extreme_bg_color = BG_PANEL;
    visuals.window_fill = BG_PANEL;
    visuals.selection.bg_fill = NEON_CYAN.gamma_multiply(0.25);
    ctx.set_visuals(visuals);
}
