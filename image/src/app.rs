use crate::loader::{self, LoadedImage, SUPPORTED_EXTENSIONS};
use eframe::egui;
use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};

pub struct FastImageApp {
    current: Option<LoadedImage>,
    texture: Option<egui::TextureHandle>,
    siblings: Vec<PathBuf>,
    sibling_idx: usize,
    fit_to_window: bool,
    zoom: f32,
    pan: egui::Vec2,
    fullscreen: bool,
    pinned: bool,
    show_info: bool,
    confirm_delete: bool,
    status_msg: Option<String>,
}

impl FastImageApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_file: Option<PathBuf>) -> Self {
        apply_dark_theme(&cc.egui_ctx);

        let mut app = Self {
            current: None,
            texture: None,
            siblings: Vec::new(),
            sibling_idx: 0,
            fit_to_window: true,
            zoom: 1.0,
            pan: egui::Vec2::ZERO,
            fullscreen: false,
            pinned: false,
            show_info: false,
            confirm_delete: false,
            status_msg: None,
        };

        if let Some(path) = initial_file {
            app.open_path(&cc.egui_ctx, &path, true);
        }
        app
    }

    fn open_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", SUPPORTED_EXTENSIONS)
            .add_filter("All Files", &["*"])
            .pick_file()
        {
            self.open_path(ctx, &path, true);
        }
    }

    fn open_path(&mut self, ctx: &egui::Context, path: &Path, rescan: bool) {
        match LoadedImage::load(path) {
            Ok(img) => {
                self.upload_texture(ctx, &img);
                self.current = Some(img);
                self.fit_to_window = true;
                self.zoom = 1.0;
                self.pan = egui::Vec2::ZERO;
                self.confirm_delete = false;
                self.status_msg = None;

                if rescan {
                    let (list, idx) = loader::scan_folder_siblings(path);
                    self.siblings = list;
                    self.sibling_idx = idx;
                }
            }
            Err(err) => {
                self.status_msg = Some(err);
            }
        }
    }

    fn upload_texture(&mut self, ctx: &egui::Context, img: &LoadedImage) {
        let (rgba, w, h) = img.rgba8();
        let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
        self.texture = Some(ctx.load_texture(
            "active_image",
            color_img,
            egui::TextureOptions::LINEAR,
        ));
    }

    fn step_sibling(&mut self, ctx: &egui::Context, delta: isize) {
        if self.siblings.len() <= 1 {
            return;
        }
        let len = self.siblings.len() as isize;
        let next = (self.sibling_idx as isize + delta).rem_euclid(len) as usize;
        self.sibling_idx = next;
        let path = self.siblings[next].clone();
        self.open_path(ctx, &path, false);
    }

    fn save_current(&mut self, save_as: bool) {
        let Some(img) = &mut self.current else {
            return;
        };
        if !save_as {
            let path = img.path.clone();
            match img.save_to(&path) {
                Ok(()) => self.status_msg = Some("Saved".to_string()),
                Err(e) => self.status_msg = Some(e),
            }
            return;
        }

        let default_name = img
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image.png")
            .to_string();
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("PNG", &["png"])
            .add_filter("JPEG", &["jpg", "jpeg"])
            .add_filter("WebP", &["webp"])
            .add_filter("BMP", &["bmp"])
            .save_file()
        {
            match img.save_to(&path) {
                Ok(()) => self.status_msg = Some("Saved".to_string()),
                Err(e) => self.status_msg = Some(e),
            }
        }
    }

    fn copy_to_clipboard(&mut self) {
        let Some(img) = &self.current else {
            return;
        };
        let (rgba, w, h) = img.rgba8();
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let img_data = arboard::ImageData {
                width: w as usize,
                height: h as usize,
                bytes: Cow::Owned(rgba),
            };
            match cb.set_image(img_data) {
                Ok(()) => self.status_msg = Some("Copied".to_string()),
                Err(e) => self.status_msg = Some(format!("Copy failed: {e}")),
            }
        }
    }

    fn delete_current(&mut self, ctx: &egui::Context) {
        let Some(img) = &self.current else {
            return;
        };
        let path = img.path.clone();
        if let Err(e) = fs::remove_file(&path) {
            self.status_msg = Some(format!("Delete failed: {e}"));
            self.confirm_delete = false;
            return;
        }
        self.siblings.retain(|p| p != &path);
        self.confirm_delete = false;
        if self.siblings.is_empty() {
            self.current = None;
            self.texture = None;
        } else {
            self.sibling_idx = self.sibling_idx.min(self.siblings.len() - 1);
            let next_path = self.siblings[self.sibling_idx].clone();
            self.open_path(ctx, &next_path, false);
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        let (ctrl, shift) = ctx.input(|i| (i.modifiers.ctrl || i.modifiers.command, i.modifiers.shift));

        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::O)) {
            self.open_dialog(ctx);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.save_current(false);
        }
        if ctrl && shift && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.save_current(true);
        }
        if ctrl && !shift && ctx.input(|i| i.key_pressed(egui::Key::C)) {
            self.copy_to_clipboard();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::D)) {
            self.step_sibling(ctx, 1);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::A)) {
            self.step_sibling(ctx, -1);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::R)) {
            if let Some(img) = &mut self.current {
                if shift {
                    img.rotate_ccw();
                } else {
                    img.rotate_cw();
                }
            }
            if let Some(img) = &self.current {
                let (rgba, w, h) = img.rgba8();
                let color_img =
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                self.texture = Some(ctx.load_texture(
                    "active_image",
                    color_img,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::H)) {
            if let Some(img) = &mut self.current {
                img.flip_horizontal();
            }
            if let Some(img) = &self.current {
                let (rgba, w, h) = img.rgba8();
                let color_img =
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                self.texture = Some(ctx.load_texture(
                    "active_image",
                    color_img,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::V)) && !ctrl {
            if let Some(img) = &mut self.current {
                img.flip_vertical();
            }
            if let Some(img) = &self.current {
                let (rgba, w, h) = img.rgba8();
                let color_img =
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                self.texture = Some(ctx.load_texture(
                    "active_image",
                    color_img,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Num0)) {
            self.fit_to_window = true;
            self.pan = egui::Vec2::ZERO;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Num1)) {
            self.fit_to_window = false;
            self.zoom = 1.0;
            self.pan = egui::Vec2::ZERO;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::I)) {
            self.show_info = !self.show_info;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F11) || i.key_pressed(egui::Key::F)) {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.confirm_delete {
                self.confirm_delete = false;
            } else if self.fullscreen {
                self.fullscreen = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Delete)) && self.current.is_some() {
            self.confirm_delete = true;
        }

        // Drag & drop
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(path) = dropped.first() {
            self.open_path(ctx, path, true);
        }
    }

    fn draw_top_bar(&mut self, ctx: &egui::Context) {
        if self.fullscreen {
            return;
        }
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(22, 25, 32))
                    .inner_margin(egui::Margin::symmetric(10, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.small_button("Open").on_hover_text("Ctrl+O").clicked() {
                        self.open_dialog(ctx);
                    }

                    if self.siblings.len() > 1 {
                        if ui.small_button("◀").on_hover_text("Left").clicked() {
                            self.step_sibling(ctx, -1);
                        }
                        ui.weak(format!("{}/{}", self.sibling_idx + 1, self.siblings.len()));
                        if ui.small_button("▶").on_hover_text("Right").clicked() {
                            self.step_sibling(ctx, 1);
                        }
                    }

                    if let Some(img) = &self.current {
                        let name = img
                            .path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Image");
                        let label = if img.modified {
                            format!("*{name}")
                        } else {
                            name.to_string()
                        };
                        ui.label(label);
                    }

                    if let Some(msg) = &self.status_msg {
                        ui.weak(msg);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("✕").on_hover_text("Close").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        if ui
                            .small_button(if is_max { "❐" } else { "□" })
                            .on_hover_text("Maximize / Restore")
                            .clicked()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                        }
                        if ui.small_button("─").on_hover_text("Minimize").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                        if ui
                            .selectable_label(self.pinned, "📌")
                            .on_hover_text("Always on Top")
                            .clicked()
                        {
                            self.pinned = !self.pinned;
                            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                                if self.pinned {
                                    egui::WindowLevel::AlwaysOnTop
                                } else {
                                    egui::WindowLevel::Normal
                                },
                            ));
                        }
                        ui.separator();
                        if ui.small_button("⛶").on_hover_text("Fullscreen (F11)").clicked() {
                            self.fullscreen = !self.fullscreen;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
                        }
                        if self.current.is_some() {
                            if ui.small_button("ⓘ").on_hover_text("Info (I)").clicked() {
                                self.show_info = !self.show_info;
                            }
                            if ui.small_button("🗑").on_hover_text("Delete (Del)").clicked() {
                                self.confirm_delete = true;
                            }
                            if ui.small_button("Save").on_hover_text("Ctrl+S / Ctrl+Shift+S").clicked() {
                                let modified = self.current.as_ref().is_some_and(|i| i.modified);
                                self.save_current(!modified);
                            }
                            if ui.small_button("Copy").on_hover_text("Ctrl+C").clicked() {
                                self.copy_to_clipboard();
                            }
                            if ui.small_button("⇄").on_hover_text("Flip Horizontal (H)").clicked() {
                                if let Some(img) = &mut self.current {
                                    img.flip_horizontal();
                                }
                                if let Some(img) = &self.current {
                                    let (rgba, w, h) = img.rgba8();
                                    let cimg = egui::ColorImage::from_rgba_unmultiplied(
                                        [w as usize, h as usize],
                                        &rgba,
                                    );
                                    self.texture = Some(ctx.load_texture(
                                        "active_image",
                                        cimg,
                                        egui::TextureOptions::LINEAR,
                                    ));
                                }
                            }
                            if ui.small_button("↻").on_hover_text("Rotate 90° (R)").clicked() {
                                if let Some(img) = &mut self.current {
                                    img.rotate_cw();
                                }
                                if let Some(img) = &self.current {
                                    let (rgba, w, h) = img.rgba8();
                                    let cimg = egui::ColorImage::from_rgba_unmultiplied(
                                        [w as usize, h as usize],
                                        &rgba,
                                    );
                                    self.texture = Some(ctx.load_texture(
                                        "active_image",
                                        cimg,
                                        egui::TextureOptions::LINEAR,
                                    ));
                                }
                            }

                            let zoom_label = if self.fit_to_window {
                                "Fit".to_string()
                            } else {
                                format!("{}%", (self.zoom * 100.0).round() as i32)
                            };
                            if ui
                                .small_button(zoom_label)
                                .on_hover_text("Toggle Fit / 100% (0 / 1)")
                                .clicked()
                            {
                                self.fit_to_window = !self.fit_to_window;
                                if !self.fit_to_window {
                                    self.zoom = 1.0;
                                }
                                self.pan = egui::Vec2::ZERO;
                            }

                            if let Some(img) = &self.current {
                                ui.weak(format!("{}×{}", img.width, img.height));
                            }
                        }

                        // Drag empty bar space to move frameless window
                        let drag_rect = ui.available_rect_before_wrap();
                        if drag_rect.width() > 8.0 {
                            let drag_resp =
                                ui.allocate_rect(drag_rect, egui::Sense::click_and_drag());
                            if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                            }
                            if drag_resp.double_clicked() {
                                let is_max =
                                    ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                            }
                        }
                    });
                });
            });
    }

    fn draw_canvas(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(16, 18, 24)))
            .show(ctx, |ui| {
                let rect = ui.max_rect();

                let Some(tex) = &self.texture else {
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
                        ui.centered_and_justified(|ui| {
                            if ui.button("Open Image...").clicked() {
                                self.open_dialog(ctx);
                            }
                        });
                    });
                    return;
                };

                let img_size = tex.size_vec2();
                let fit_scale = (rect.width() / img_size.x)
                    .min(rect.height() / img_size.y)
                    .min(1.0)
                    .max(0.05);

                let resp = ui.allocate_rect(rect, egui::Sense::click_and_drag());

                if resp.double_clicked() {
                    self.fit_to_window = !self.fit_to_window;
                    if !self.fit_to_window {
                        self.zoom = 1.0;
                    }
                    self.pan = egui::Vec2::ZERO;
                }

                if resp.dragged() {
                    if self.fit_to_window {
                        self.fit_to_window = false;
                        self.zoom = fit_scale;
                    }
                    self.pan += resp.drag_delta();
                }

                let scroll = ctx.input(|i| i.raw_scroll_delta.y);
                if scroll.abs() > 0.0 && resp.hovered() {
                    if self.fit_to_window {
                        self.fit_to_window = false;
                        self.zoom = fit_scale;
                    }
                    let factor = if scroll > 0.0 { 1.12 } else { 1.0 / 1.12 };
                    self.zoom = (self.zoom * factor).clamp(0.08, 16.0);
                }

                let active_scale = if self.fit_to_window {
                    fit_scale
                } else {
                    self.zoom
                };
                let draw_size = img_size * active_scale;
                let center = rect.center() + self.pan;
                let img_rect = egui::Rect::from_center_size(center, draw_size);

                ui.painter().image(
                    tex.id(),
                    img_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );

                // Minimal info overlay (toggled with `I`)
                if self.show_info {
                    if let Some(img) = &self.current {
                        egui::Area::new(egui::Id::new("info_overlay"))
                            .anchor(egui::Align2::LEFT_BOTTOM, [14.0, -14.0])
                            .show(ctx, |ui| {
                                egui::Frame::NONE
                                    .fill(egui::Color32::from_rgba_unmultiplied(16, 18, 24, 215))
                                    .stroke(egui::Stroke::new(
                                        1.0,
                                        egui::Color32::from_rgb(48, 54, 68),
                                    ))
                                    .corner_radius(6.0)
                                    .inner_margin(egui::Margin::same(10))
                                    .show(ui, |ui| {
                                        ui.label(format!(
                                            "{}  ·  {}×{}  ·  {}",
                                            img.format_label,
                                            img.width,
                                            img.height,
                                            loader::format_bytes(img.file_size)
                                        ));
                                        ui.weak(img.path.display().to_string());
                                    });
                            });
                    }
                }
            });
    }

    fn draw_modals(&mut self, ctx: &egui::Context) {
        if self.confirm_delete {
            egui::Window::new("Delete File")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Delete this image from disk?");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("Delete").clicked() {
                            self.delete_current(ctx);
                        }
                        if ui.button("Cancel").clicked() {
                            self.confirm_delete = false;
                        }
                    });
                });
        }
    }
}

impl eframe::App for FastImageApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let title = match &self.current {
            Some(img) => {
                let name = img
                    .path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Image");
                format!("{name} - fastImage")
            }
            None => "fastImage".to_string(),
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));

        self.handle_input(ctx);
        self.draw_top_bar(ctx);
        self.draw_canvas(ctx);
        self.draw_modals(ctx);
    }
}

fn apply_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = egui::Color32::from_rgb(22, 25, 32);
    visuals.extreme_bg_color = egui::Color32::from_rgb(16, 18, 24);
    ctx.set_visuals(visuals);
}
