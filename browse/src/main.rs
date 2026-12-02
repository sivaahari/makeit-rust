#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock;
mod chrome;
mod state;

use serde::{Deserialize, Serialize};
use state::{Bookmark, BrowserConfig, SidebarDock};
use std::sync::{Arc, RwLock};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Fullscreen, Icon, WindowBuilder};
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const TOP_HEIGHT: u32 = 48;
const SIDEBAR_MINI_WIDTH: u32 = 46;

#[derive(Debug)]
enum UserEvent {
    Ipc(u64, String),
    UrlChanged(u64, String),
    TitleChanged(u64, String),
    LoadState(u64, bool),
    TrackerBlocked(u64),
    NewWindow(String),
}

struct Tab {
    id: u64,
    title: String,
    url: String,
    loading: bool,
    blocked_count: u32,
    zoom: f64,
    is_settings: bool,
    webview: WebView,
}

#[derive(Serialize)]
struct UiTab<'a> {
    id: u64,
    title: &'a str,
    loading: bool,
}

#[derive(Serialize)]
struct TopBarState<'a> {
    active_url: &'a str,
    active_loading: bool,
    bookmarked: bool,
    shield: bool,
    blocked_count: u32,
    pinned: bool,
    zoom: f64,
    dock: &'static str,
    accent: &'a str,
    surface: &'a str,
    font_family: &'a str,
    font_size: u32,
    animations: &'a str,
}

#[derive(Serialize)]
struct SidebarState<'a> {
    tabs: Vec<UiTab<'a>>,
    active_id: u64,
    dock: &'static str,
    auto_hover: bool,
    hovered: bool,
    show_bookmarks: bool,
    bookmarks: &'a [Bookmark],
    accent: &'a str,
    surface: &'a str,
    font_family: &'a str,
    font_size: u32,
    animations: &'a str,
}

#[derive(Deserialize)]
struct SettingsPatch {
    accent_color: String,
    surface_theme: String,
    animations: String,
    font_size: u32,
    font_family: String,
    sidebar_dock: SidebarDock,
    sidebar_auto_hover: bool,
    sidebar_width: u32,
    show_bookmarks: bool,
    search_engine: String,
    home_url: String,
    shield_enabled: bool,
    cosmetic_filter: bool,
    custom_blocked_domains: Vec<String>,
}

fn load_window_icon() -> Option<Icon> {
    let bytes = include_bytes!("../../assets/icons/fastBrowse.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn main() -> wry::Result<()> {
    let config_arc = Arc::new(RwLock::new(BrowserConfig::load()));
    let initial_url = {
        let cfg = config_arc.read().unwrap();
        std::env::args()
            .nth(1)
            .map(|s| cfg.normalize_url_or_search(&s))
            .unwrap_or_else(|| cfg.home_url.clone())
    };

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("fastBrowse")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1280.0, 820.0));
    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = wb.build(&event_loop).expect("failed to create window");

    let mut pinned = false;
    let mut sidebar_hovered = false;
    let mut web_context = WebContext::new(Some(BrowserConfig::data_dir()));

    let top_proxy = proxy.clone();
    let top_wv = WebViewBuilder::new()
        .with_html(chrome::TOPBAR_HTML)
        .with_initialization_script(chrome::KEY_BRIDGE_JS)
        .with_bounds(top_rect(&window))
        .with_ipc_handler(move |req| {
            let _ = top_proxy.send_event(UserEvent::Ipc(0, req.body().to_string()));
        })
        .build_as_child(&window)?;

    let side_proxy = proxy.clone();
    let (init_dock, init_hover, init_sw) = {
        let c = config_arc.read().unwrap();
        (c.sidebar_dock, c.sidebar_auto_hover, c.sidebar_width)
    };
    let sidebar_wv = WebViewBuilder::new()
        .with_html(chrome::SIDEBAR_HTML)
        .with_initialization_script(chrome::KEY_BRIDGE_JS)
        .with_visible(init_dock != SidebarDock::Collapsed)
        .with_bounds(sidebar_rect(&window, init_dock, init_hover, false, init_sw))
        .with_ipc_handler(move |req| {
            let _ = side_proxy.send_event(UserEvent::Ipc(0, req.body().to_string()));
        })
        .build_as_child(&window)?;

    let mut next_id = 1u64;
    let mut tabs: Vec<Tab> = Vec::new();
    let first_tab = create_tab(
        next_id,
        Some(&initial_url),
        None,
        true,
        &window,
        &config_arc,
        false,
        &mut web_context,
        &proxy,
    )?;
    let mut active_id = first_tab.id;
    next_id += 1;
    tabs.push(first_tab);

    sync_ui(
        &top_wv,
        &sidebar_wv,
        &tabs,
        active_id,
        &config_arc.read().unwrap(),
        pinned,
        sidebar_hovered,
    );

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                let c = config_arc.read().unwrap();
                relayout(
                    &window,
                    &top_wv,
                    &sidebar_wv,
                    &tabs,
                    c.sidebar_dock,
                    c.sidebar_auto_hover,
                    sidebar_hovered,
                    c.sidebar_width,
                );
            }
            Event::UserEvent(ev) => match ev {
                UserEvent::UrlChanged(id, url) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.url = url;
                        if id == active_id {
                            let c = config_arc.read().unwrap();
                            sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &c, pinned, sidebar_hovered);
                        }
                    }
                }
                UserEvent::TitleChanged(id, title) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.title = title;
                        if id == active_id {
                            window.set_title(&format!("{} - fastBrowse", t.title));
                        }
                        let c = config_arc.read().unwrap();
                        sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &c, pinned, sidebar_hovered);
                    }
                }
                UserEvent::LoadState(id, loading) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.loading = loading;
                        if !loading && t.is_settings {
                            if let Ok(json) = serde_json::to_string(&*config_arc.read().unwrap()) {
                                let _ = t.webview.evaluate_script(&format!("window.loadSettings({json});"));
                            }
                        }
                        let c = config_arc.read().unwrap();
                        sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &c, pinned, sidebar_hovered);
                    }
                }
                UserEvent::TrackerBlocked(id) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.blocked_count += 1;
                    }
                    {
                        let mut c = config_arc.write().unwrap();
                        c.total_ads_blocked += 1;
                        c.save();
                    }
                    if id == active_id {
                        let c = config_arc.read().unwrap();
                        sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &c, pinned, sidebar_hovered);
                    }
                }
                UserEvent::NewWindow(url) => {
                    if let Ok(tab) = create_tab(
                        next_id,
                        Some(&url),
                        None,
                        true,
                        &window,
                        &config_arc,
                        sidebar_hovered,
                        &mut web_context,
                        &proxy,
                    ) {
                        for t in &tabs {
                            let _ = t.webview.set_visible(false);
                        }
                        active_id = tab.id;
                        next_id += 1;
                        tabs.push(tab);
                        let c = config_arc.read().unwrap();
                        sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &c, pinned, sidebar_hovered);
                    }
                }
                UserEvent::Ipc(tab_id, msg) => {
                    if msg == "ad_blocked" {
                        if let Some(t) = tabs.iter_mut().find(|t| t.id == tab_id) {
                            t.blocked_count += 1;
                        }
                        {
                            let mut c = config_arc.write().unwrap();
                            c.total_ads_blocked += 1;
                            c.save();
                        }
                        if tab_id == active_id {
                            let c = config_arc.read().unwrap();
                            sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &c, pinned, sidebar_hovered);
                        }
                        return;
                    }

                    match msg.as_str() {
                        "win_drag" => {
                            let _ = window.drag_window();
                            return;
                        }
                        "win_min" => {
                            window.set_minimized(true);
                            return;
                        }
                        "win_max" => {
                            window.set_maximized(!window.is_maximized());
                            return;
                        }
                        "win_close" => {
                            *control_flow = ControlFlow::Exit;
                            return;
                        }
                        "toggle_pin" => {
                            pinned = !pinned;
                            window.set_always_on_top(pinned);
                        }
                        "sidebar_hover:1" => {
                            sidebar_hovered = true;
                            let c = config_arc.read().unwrap();
                            relayout(
                                &window,
                                &top_wv,
                                &sidebar_wv,
                                &tabs,
                                c.sidebar_dock,
                                c.sidebar_auto_hover,
                                sidebar_hovered,
                                c.sidebar_width,
                            );
                        }
                        "sidebar_hover:0" => {
                            sidebar_hovered = false;
                            let c = config_arc.read().unwrap();
                            relayout(
                                &window,
                                &top_wv,
                                &sidebar_wv,
                                &tabs,
                                c.sidebar_dock,
                                c.sidebar_auto_hover,
                                sidebar_hovered,
                                c.sidebar_width,
                            );
                        }
                        "cycle_dock" => {
                            {
                                let mut c = config_arc.write().unwrap();
                                c.sidebar_dock = c.sidebar_dock.next();
                                c.save();
                            }
                            let c = config_arc.read().unwrap();
                            relayout(
                                &window,
                                &top_wv,
                                &sidebar_wv,
                                &tabs,
                                c.sidebar_dock,
                                c.sidebar_auto_hover,
                                sidebar_hovered,
                                c.sidebar_width,
                            );
                        }
                        "open_settings" => {
                            if let Some(existing) = tabs.iter().find(|t| t.is_settings) {
                                active_id = existing.id;
                                for t in &tabs {
                                    let _ = t.webview.set_visible(t.id == active_id);
                                }
                                if let Ok(json) = serde_json::to_string(&*config_arc.read().unwrap()) {
                                    let _ = existing.webview.evaluate_script(&format!("window.loadSettings({json});"));
                                }
                            } else if let Ok(mut tab) = create_tab(
                                next_id,
                                None,
                                Some(chrome::SETTINGS_HTML),
                                true,
                                &window,
                                &config_arc,
                                sidebar_hovered,
                                &mut web_context,
                                &proxy,
                            ) {
                                tab.title = "Settings".into();
                                tab.url = "fastbrowse://settings".into();
                                tab.is_settings = true;
                                tab.loading = false;
                                for t in &tabs {
                                    let _ = t.webview.set_visible(false);
                                }
                                active_id = tab.id;
                                next_id += 1;
                                tabs.push(tab);
                            }
                        }
                        "new_tab" => {
                            let home = config_arc.read().unwrap().home_url.clone();
                            if let Ok(tab) = create_tab(
                                next_id,
                                Some(&home),
                                None,
                                true,
                                &window,
                                &config_arc,
                                sidebar_hovered,
                                &mut web_context,
                                &proxy,
                            ) {
                                for t in &tabs {
                                    let _ = t.webview.set_visible(false);
                                }
                                active_id = tab.id;
                                next_id += 1;
                                tabs.push(tab);
                                let _ = top_wv.focus();
                                let _ = top_wv.evaluate_script("window.focusUrl();");
                            }
                        }
                        "next_tab" if tabs.len() > 1 => {
                            if let Some(pos) = tabs.iter().position(|t| t.id == active_id) {
                                let next = (pos + 1) % tabs.len();
                                active_id = tabs[next].id;
                                for t in &tabs {
                                    let _ = t.webview.set_visible(t.id == active_id);
                                }
                            }
                        }
                        "back" => {
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = t.webview.evaluate_script("history.back();");
                            }
                        }
                        "forward" => {
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = t.webview.evaluate_script("history.forward();");
                            }
                        }
                        "reload" => {
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                let _ = t.webview.evaluate_script("location.reload();");
                            }
                        }
                        "focus_url" => {
                            let _ = top_wv.focus();
                            let _ = top_wv.evaluate_script("window.focusUrl();");
                        }
                        "toggle_bookmark" => {
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                config_arc.write().unwrap().toggle_bookmark(&t.title, &t.url);
                            }
                        }
                        "toggle_shield" => {
                            let mut c = config_arc.write().unwrap();
                            c.shield_enabled = !c.shield_enabled;
                            c.save();
                        }
                        "zoom_in" => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                                t.zoom = (t.zoom + 0.1).min(3.0);
                                let _ = t.webview.zoom(t.zoom);
                            }
                        }
                        "zoom_out" => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                                t.zoom = (t.zoom - 0.1).max(0.4);
                                let _ = t.webview.zoom(t.zoom);
                            }
                        }
                        "zoom_reset" => {
                            if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                                t.zoom = 1.0;
                                let _ = t.webview.zoom(1.0);
                            }
                        }
                        "devtools" => {
                            if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                                t.webview.open_devtools();
                            }
                        }
                        "fullscreen" => {
                            if window.fullscreen().is_some() {
                                window.set_fullscreen(None);
                            } else {
                                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                            }
                        }
                        other => {
                            if let Some(json_str) = other.strip_prefix("apply_settings:") {
                                if let Ok(patch) = serde_json::from_str::<SettingsPatch>(json_str) {
                                    {
                                        let mut c = config_arc.write().unwrap();
                                        c.accent_color = patch.accent_color;
                                        c.surface_theme = patch.surface_theme;
                                        c.animations = patch.animations;
                                        c.font_size = patch.font_size.clamp(12, 22);
                                        c.font_family = patch.font_family;
                                        c.sidebar_dock = patch.sidebar_dock;
                                        c.sidebar_auto_hover = patch.sidebar_auto_hover;
                                        c.sidebar_width = patch.sidebar_width.clamp(180, 320);
                                        c.show_bookmarks = patch.show_bookmarks;
                                        c.search_engine = patch.search_engine;
                                        c.home_url = patch.home_url;
                                        c.shield_enabled = patch.shield_enabled;
                                        c.cosmetic_filter = patch.cosmetic_filter;
                                        c.custom_blocked_domains = patch.custom_blocked_domains;
                                        c.save();
                                    }
                                    let c = config_arc.read().unwrap();
                                    relayout(
                                        &window,
                                        &top_wv,
                                        &sidebar_wv,
                                        &tabs,
                                        c.sidebar_dock,
                                        c.sidebar_auto_hover,
                                        sidebar_hovered,
                                        c.sidebar_width,
                                    );
                                }
                            } else if let Some(id_str) = other.strip_prefix("switch:") {
                                if let Ok(id) = id_str.parse::<u64>() {
                                    active_id = id;
                                    for t in &tabs {
                                        let _ = t.webview.set_visible(t.id == active_id);
                                    }
                                }
                            } else if other == "close_active" || other.starts_with("close:") {
                                let target_id = if other == "close_active" {
                                    active_id
                                } else {
                                    other
                                        .strip_prefix("close:")
                                        .and_then(|s| s.parse::<u64>().ok())
                                        .unwrap_or(active_id)
                                };
                                if tabs.len() == 1 {
                                    *control_flow = ControlFlow::Exit;
                                    return;
                                }
                                if let Some(pos) = tabs.iter().position(|t| t.id == target_id) {
                                    let removed = tabs.remove(pos);
                                    let _ = removed.webview.set_visible(false);
                                    if active_id == target_id {
                                        let new_pos = pos.min(tabs.len() - 1);
                                        active_id = tabs[new_pos].id;
                                        let _ = tabs[new_pos].webview.set_visible(true);
                                    }
                                }
                            } else if let Some(raw_url) = other.strip_prefix("navigate:") {
                                let url = config_arc.read().unwrap().normalize_url_or_search(raw_url);
                                if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                                    t.url = url.clone();
                                    t.is_settings = false;
                                    t.blocked_count = 0;
                                    let _ = t.webview.load_url(&url);
                                    let _ = t.webview.focus();
                                }
                            }
                        }
                    }

                    let c = config_arc.read().unwrap();
                    sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &c, pinned, sidebar_hovered);
                }
            },
            _ => {}
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn create_tab(
    id: u64,
    url: Option<&str>,
    html: Option<&str>,
    visible: bool,
    window: &tao::window::Window,
    config_arc: &Arc<RwLock<BrowserConfig>>,
    sidebar_hovered: bool,
    web_context: &mut WebContext,
    proxy: &tao::event_loop::EventLoopProxy<UserEvent>,
) -> wry::Result<Tab> {
    let nav_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let ipc_proxy = proxy.clone();
    let load_proxy = proxy.clone();
    let new_win_proxy = proxy.clone();
    let nav_cfg = Arc::clone(config_arc);

    let (dock, auto_hover, sw, adblock_js) = {
        let c = config_arc.read().unwrap();
        (
            c.sidebar_dock,
            c.sidebar_auto_hover,
            c.sidebar_width,
            adblock::build_adblock_script(
                c.shield_enabled,
                c.cosmetic_filter,
                &c.custom_blocked_domains,
            ),
        )
    };

    let mut builder = WebViewBuilder::with_web_context(web_context)
        .with_visible(visible)
        .with_initialization_script(chrome::KEY_BRIDGE_JS)
        .with_initialization_script(&adblock_js)
        .with_bounds(content_rect(window, dock, auto_hover, sidebar_hovered, sw))
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(id, req.body().to_string()));
        })
        .with_navigation_handler(move |target_url: String| {
            if nav_cfg.read().unwrap().is_blocked(&target_url) {
                let _ = nav_proxy.send_event(UserEvent::TrackerBlocked(id));
                return false;
            }
            let _ = nav_proxy.send_event(UserEvent::UrlChanged(id, target_url));
            true
        })
        .with_on_page_load_handler(move |event, _url| {
            let loading = matches!(event, PageLoadEvent::Started);
            let _ = load_proxy.send_event(UserEvent::LoadState(id, loading));
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(UserEvent::TitleChanged(id, title));
        })
        .with_new_window_req_handler(move |new_url| {
            let _ = new_win_proxy.send_event(UserEvent::NewWindow(new_url));
            false
        });

    if let Some(u) = url {
        builder = builder.with_url(u);
    } else if let Some(h) = html {
        builder = builder.with_html(h);
    }

    let wv = builder.build_as_child(window)?;

    Ok(Tab {
        id,
        title: "Loading...".to_string(),
        url: url.unwrap_or("fastbrowse://settings").to_string(),
        loading: true,
        blocked_count: 0,
        zoom: 1.0,
        is_settings: html.is_some(),
        webview: wv,
    })
}

#[allow(clippy::too_many_arguments)]
fn relayout(
    window: &tao::window::Window,
    top_wv: &WebView,
    sidebar_wv: &WebView,
    tabs: &[Tab],
    dock: SidebarDock,
    auto_hover: bool,
    hovered: bool,
    sw: u32,
) {
    let _ = top_wv.set_bounds(top_rect(window));
    let show_side = dock != SidebarDock::Collapsed;
    let _ = sidebar_wv.set_visible(show_side);
    if show_side {
        let _ = sidebar_wv.set_bounds(sidebar_rect(window, dock, auto_hover, hovered, sw));
    }
    let c_rect = content_rect(window, dock, auto_hover, hovered, sw);
    for t in tabs {
        let _ = t.webview.set_bounds(c_rect);
    }
}

fn sync_ui(
    top_wv: &WebView,
    sidebar_wv: &WebView,
    tabs: &[Tab],
    active_id: u64,
    config: &BrowserConfig,
    pinned: bool,
    hovered: bool,
) {
    let active = tabs.iter().find(|t| t.id == active_id);
    let top_state = TopBarState {
        active_url: active.map(|t| t.url.as_str()).unwrap_or(""),
        active_loading: active.is_some_and(|t| t.loading),
        bookmarked: active.is_some_and(|t| config.is_bookmarked(&t.url)),
        shield: config.shield_enabled,
        blocked_count: active.map(|t| t.blocked_count).unwrap_or(0),
        pinned,
        zoom: active.map(|t| t.zoom).unwrap_or(1.0),
        dock: config.sidebar_dock.as_str(),
        accent: &config.accent_color,
        surface: &config.surface_theme,
        font_family: &config.font_family,
        font_size: config.font_size,
        animations: &config.animations,
    };
    if let Ok(json) = serde_json::to_string(&top_state) {
        let _ = top_wv.evaluate_script(&format!("window.renderTopBar({json});"));
    }

    let side_state = SidebarState {
        tabs: tabs
            .iter()
            .map(|t| UiTab {
                id: t.id,
                title: &t.title,
                loading: t.loading,
            })
            .collect(),
        active_id,
        dock: config.sidebar_dock.as_str(),
        auto_hover: config.sidebar_auto_hover,
        hovered,
        show_bookmarks: config.show_bookmarks,
        bookmarks: &config.bookmarks,
        accent: &config.accent_color,
        surface: &config.surface_theme,
        font_family: &config.font_family,
        font_size: config.font_size,
        animations: &config.animations,
    };
    if let Ok(json) = serde_json::to_string(&side_state) {
        let _ = sidebar_wv.evaluate_script(&format!("window.renderSidebar({json});"));
    }
}

fn effective_sidebar_width(dock: SidebarDock, auto_hover: bool, hovered: bool, sw: u32) -> u32 {
    if dock == SidebarDock::Collapsed {
        0
    } else if auto_hover && !hovered {
        SIDEBAR_MINI_WIDTH
    } else {
        sw
    }
}

fn top_rect(window: &tao::window::Window) -> Rect {
    let size = window.inner_size().to_logical::<u32>(window.scale_factor());
    Rect {
        position: LogicalPosition::new(0, 0).into(),
        size: LogicalSize::new(size.width.max(1), TOP_HEIGHT).into(),
    }
}

fn sidebar_rect(
    window: &tao::window::Window,
    dock: SidebarDock,
    auto_hover: bool,
    hovered: bool,
    sw: u32,
) -> Rect {
    let size = window.inner_size().to_logical::<u32>(window.scale_factor());
    let h = size.height.saturating_sub(TOP_HEIGHT).max(1);
    let w = effective_sidebar_width(dock, auto_hover, hovered, sw).max(1);
    let x = match dock {
        SidebarDock::Right => size.width.saturating_sub(w) as i32,
        _ => 0,
    };
    Rect {
        position: LogicalPosition::new(x, TOP_HEIGHT as i32).into(),
        size: LogicalSize::new(w, h).into(),
    }
}

fn content_rect(
    window: &tao::window::Window,
    dock: SidebarDock,
    auto_hover: bool,
    hovered: bool,
    sw: u32,
) -> Rect {
    let size = window.inner_size().to_logical::<u32>(window.scale_factor());
    let h = size.height.saturating_sub(TOP_HEIGHT).max(1);
    let ew = effective_sidebar_width(dock, auto_hover, hovered, sw);
    let x = if dock == SidebarDock::Left { ew as i32 } else { 0 };
    let w = size.width.saturating_sub(ew).max(1);
    Rect {
        position: LogicalPosition::new(x, TOP_HEIGHT as i32).into(),
        size: LogicalSize::new(w, h).into(),
    }
}
