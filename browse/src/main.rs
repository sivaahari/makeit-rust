#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod chrome;
mod state;

use serde::Serialize;
use state::{Bookmark, BrowserConfig, SidebarDock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Fullscreen, Icon, WindowBuilder};
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const TOP_HEIGHT: u32 = 46;
const SIDEBAR_WIDTH: u32 = 228;

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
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
}

#[derive(Serialize)]
struct SidebarState<'a> {
    tabs: Vec<UiTab<'a>>,
    active_id: u64,
    dock: &'static str,
    bookmarks: &'a [Bookmark],
}

fn load_window_icon() -> Option<Icon> {
    let bytes = include_bytes!("../../assets/icons/fastBrowse.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn main() -> wry::Result<()> {
    let initial_url = std::env::args()
        .nth(1)
        .map(|s| state::normalize_url_or_search(&s))
        .unwrap_or_else(|| "https://duckduckgo.com".to_string());

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("fastBrowse")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1240.0, 800.0));
    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = wb.build(&event_loop).expect("failed to create window");

    let mut config = BrowserConfig::load();
    let mut pinned = false;
    let shield_flag = Arc::new(AtomicBool::new(config.shield_enabled));

    let mut web_context = WebContext::new(Some(BrowserConfig::data_dir()));

    let top_proxy = proxy.clone();
    let top_wv = WebViewBuilder::new()
        .with_html(chrome::TOPBAR_HTML)
        .with_initialization_script(chrome::KEY_BRIDGE_JS)
        .with_bounds(top_rect(&window))
        .with_ipc_handler(move |req| {
            let _ = top_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .build_as_child(&window)?;

    let side_proxy = proxy.clone();
    let sidebar_wv = WebViewBuilder::new()
        .with_html(chrome::SIDEBAR_HTML)
        .with_initialization_script(chrome::KEY_BRIDGE_JS)
        .with_visible(config.sidebar_dock != SidebarDock::Collapsed)
        .with_bounds(sidebar_rect(&window, config.sidebar_dock))
        .with_ipc_handler(move |req| {
            let _ = side_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .build_as_child(&window)?;

    let mut next_id = 1u64;
    let mut tabs: Vec<Tab> = Vec::new();
    let mut active_id: u64;

    let first_tab = create_tab(
        next_id,
        &initial_url,
        true,
        &window,
        config.sidebar_dock,
        &mut web_context,
        &proxy,
        &shield_flag,
    )?;
    active_id = first_tab.id;
    next_id += 1;
    tabs.push(first_tab);

    sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &config, pinned);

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
                relayout(&window, &top_wv, &sidebar_wv, &tabs, config.sidebar_dock);
            }
            Event::UserEvent(ev) => match ev {
                UserEvent::UrlChanged(id, url) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.url = url;
                        if id == active_id {
                            sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &config, pinned);
                        }
                    }
                }
                UserEvent::TitleChanged(id, title) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.title = title;
                        if id == active_id {
                            window.set_title(&format!("{} - fastBrowse", t.title));
                        }
                        sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &config, pinned);
                    }
                }
                UserEvent::LoadState(id, loading) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.loading = loading;
                        sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &config, pinned);
                    }
                }
                UserEvent::TrackerBlocked(id) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.blocked_count += 1;
                        if id == active_id {
                            sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &config, pinned);
                        }
                    }
                }
                UserEvent::NewWindow(url) => {
                    if let Ok(tab) = create_tab(
                        next_id,
                        &url,
                        true,
                        &window,
                        config.sidebar_dock,
                        &mut web_context,
                        &proxy,
                        &shield_flag,
                    ) {
                        for t in &tabs {
                            let _ = t.webview.set_visible(false);
                        }
                        active_id = tab.id;
                        next_id += 1;
                        tabs.push(tab);
                        sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &config, pinned);
                    }
                }
                UserEvent::Ipc(msg) => {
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
                        "cycle_dock" => {
                            config.sidebar_dock = config.sidebar_dock.next();
                            config.save();
                            relayout(&window, &top_wv, &sidebar_wv, &tabs, config.sidebar_dock);
                        }
                        "new_tab" => {
                            if let Ok(tab) = create_tab(
                                next_id,
                                "https://duckduckgo.com",
                                true,
                                &window,
                                config.sidebar_dock,
                                &mut web_context,
                                &proxy,
                                &shield_flag,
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
                                config.toggle_bookmark(&t.title, &t.url);
                            }
                        }
                        "toggle_shield" => {
                            config.shield_enabled = !config.shield_enabled;
                            shield_flag.store(config.shield_enabled, Ordering::SeqCst);
                            config.save();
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
                            if let Some(id_str) = other.strip_prefix("switch:") {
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
                                let url = state::normalize_url_or_search(raw_url);
                                if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                                    t.url = url.clone();
                                    t.blocked_count = 0;
                                    let _ = t.webview.load_url(&url);
                                    let _ = t.webview.focus();
                                }
                            }
                        }
                    }

                    sync_ui(&top_wv, &sidebar_wv, &tabs, active_id, &config, pinned);
                }
            },
            _ => {}
        }
    });
}

fn create_tab(
    id: u64,
    url: &str,
    visible: bool,
    window: &tao::window::Window,
    dock: SidebarDock,
    web_context: &mut WebContext,
    proxy: &tao::event_loop::EventLoopProxy<UserEvent>,
    shield_flag: &Arc<AtomicBool>,
) -> wry::Result<Tab> {
    let nav_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let ipc_proxy = proxy.clone();
    let load_proxy = proxy.clone();
    let new_win_proxy = proxy.clone();
    let nav_shield = Arc::clone(shield_flag);

    let wv = WebViewBuilder::with_web_context(web_context)
        .with_url(url)
        .with_visible(visible)
        .with_initialization_script(chrome::KEY_BRIDGE_JS)
        .with_bounds(content_rect(window, dock))
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .with_navigation_handler(move |target_url: String| {
            if nav_shield.load(Ordering::SeqCst) && state::is_blocked_url(&target_url) {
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
        })
        .build_as_child(window)?;

    Ok(Tab {
        id,
        title: "Loading...".to_string(),
        url: url.to_string(),
        loading: true,
        blocked_count: 0,
        zoom: 1.0,
        webview: wv,
    })
}

fn relayout(
    window: &tao::window::Window,
    top_wv: &WebView,
    sidebar_wv: &WebView,
    tabs: &[Tab],
    dock: SidebarDock,
) {
    let _ = top_wv.set_bounds(top_rect(window));
    let show_side = dock != SidebarDock::Collapsed;
    let _ = sidebar_wv.set_visible(show_side);
    if show_side {
        let _ = sidebar_wv.set_bounds(sidebar_rect(window, dock));
    }
    let c_rect = content_rect(window, dock);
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
        bookmarks: &config.bookmarks,
    };
    if let Ok(json) = serde_json::to_string(&side_state) {
        let _ = sidebar_wv.evaluate_script(&format!("window.renderSidebar({json});"));
    }
}

fn top_rect(window: &tao::window::Window) -> Rect {
    let size = window.inner_size().to_logical::<u32>(window.scale_factor());
    Rect {
        position: LogicalPosition::new(0, 0).into(),
        size: LogicalSize::new(size.width.max(1), TOP_HEIGHT).into(),
    }
}

fn sidebar_rect(window: &tao::window::Window, dock: SidebarDock) -> Rect {
    let size = window.inner_size().to_logical::<u32>(window.scale_factor());
    let h = size.height.saturating_sub(TOP_HEIGHT).max(1);
    let x = match dock {
        SidebarDock::Right => size.width.saturating_sub(SIDEBAR_WIDTH) as i32,
        _ => 0,
    };
    Rect {
        position: LogicalPosition::new(x, TOP_HEIGHT as i32).into(),
        size: LogicalSize::new(SIDEBAR_WIDTH, h).into(),
    }
}

fn content_rect(window: &tao::window::Window, dock: SidebarDock) -> Rect {
    let size = window.inner_size().to_logical::<u32>(window.scale_factor());
    let h = size.height.saturating_sub(TOP_HEIGHT).max(1);
    let sw = if dock == SidebarDock::Collapsed {
        0
    } else {
        SIDEBAR_WIDTH
    };
    let x = if dock == SidebarDock::Left {
        sw as i32
    } else {
        0
    };
    let w = size.width.saturating_sub(sw).max(1);
    Rect {
        position: LogicalPosition::new(x, TOP_HEIGHT as i32).into(),
        size: LogicalSize::new(w, h).into(),
    }
}
