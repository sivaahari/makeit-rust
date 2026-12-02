#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod chrome;
mod state;

use serde::Serialize;
use state::{Bookmark, BrowserConfig};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Fullscreen, Icon, WindowBuilder};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

const CHROME_HEIGHT: u32 = 74;

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    UrlChanged(u64, String),
    TitleChanged(u64, String),
    NewWindow(String),
}

struct Tab {
    id: u64,
    title: String,
    url: String,
    webview: WebView,
}

#[derive(Serialize)]
struct ChromeTab<'a> {
    id: u64,
    title: &'a str,
}

#[derive(Serialize)]
struct ChromeState<'a> {
    tabs: Vec<ChromeTab<'a>>,
    active_id: u64,
    active_url: &'a str,
    bookmarked: bool,
    shield: bool,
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
        .with_inner_size(LogicalSize::new(1180.0, 780.0));
    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = wb.build(&event_loop).expect("failed to create window");

    let mut config = BrowserConfig::load();
    let shield_flag = Arc::new(AtomicBool::new(config.shield_enabled));

    let mut web_context = WebContext::new(Some(BrowserConfig::data_dir()));

    let chrome_proxy = proxy.clone();
    let chrome_wv = WebViewBuilder::new()
        .with_html(chrome::CHROME_HTML)
        .with_initialization_script(chrome::KEY_BRIDGE_JS)
        .with_bounds(chrome_rect(&window))
        .with_ipc_handler(move |req| {
            let _ = chrome_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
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
        &mut web_context,
        &proxy,
        &shield_flag,
    )?;
    active_id = first_tab.id;
    next_id += 1;
    tabs.push(first_tab);

    sync_chrome(&chrome_wv, &tabs, active_id, &config);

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
                event: WindowEvent::Resized(_),
                ..
            } => {
                let c_rect = chrome_rect(&window);
                let _ = chrome_wv.set_bounds(c_rect);
                let t_rect = content_rect(&window);
                for tab in &tabs {
                    let _ = tab.webview.set_bounds(t_rect);
                }
            }
            Event::UserEvent(ev) => match ev {
                UserEvent::UrlChanged(id, url) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.url = url;
                        if id == active_id {
                            sync_chrome(&chrome_wv, &tabs, active_id, &config);
                        }
                    }
                }
                UserEvent::TitleChanged(id, title) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.title = title;
                        if id == active_id {
                            window.set_title(&format!("{} - fastBrowse", t.title));
                        }
                        sync_chrome(&chrome_wv, &tabs, active_id, &config);
                    }
                }
                UserEvent::NewWindow(url) => {
                    if let Ok(tab) = create_tab(
                        next_id,
                        &url,
                        true,
                        &window,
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
                        sync_chrome(&chrome_wv, &tabs, active_id, &config);
                    }
                }
                UserEvent::Ipc(msg) => {
                    if msg == "new_tab" {
                        if let Ok(tab) = create_tab(
                            next_id,
                            "https://duckduckgo.com",
                            true,
                            &window,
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
                            let _ = chrome_wv.evaluate_script("window.focusUrl();");
                        }
                    } else if let Some(id_str) = msg.strip_prefix("switch:") {
                        if let Ok(id) = id_str.parse::<u64>() {
                            active_id = id;
                            for t in &tabs {
                                let _ = t.webview.set_visible(t.id == active_id);
                            }
                        }
                    } else if msg == "next_tab" && tabs.len() > 1 {
                        if let Some(pos) = tabs.iter().position(|t| t.id == active_id) {
                            let next = (pos + 1) % tabs.len();
                            active_id = tabs[next].id;
                            for t in &tabs {
                                let _ = t.webview.set_visible(t.id == active_id);
                            }
                        }
                    } else if msg == "close_active" || msg.starts_with("close:") {
                        let target_id = if msg == "close_active" {
                            active_id
                        } else {
                            msg.strip_prefix("close:")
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
                    } else if let Some(raw_url) = msg.strip_prefix("navigate:") {
                        let url = state::normalize_url_or_search(raw_url);
                        if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                            t.url = url.clone();
                            let _ = t.webview.load_url(&url);
                            let _ = t.webview.focus();
                        }
                    } else if msg == "back" {
                        if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                            let _ = t.webview.evaluate_script("history.back();");
                        }
                    } else if msg == "forward" {
                        if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                            let _ = t.webview.evaluate_script("history.forward();");
                        }
                    } else if msg == "reload" {
                        if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                            let _ = t.webview.evaluate_script("location.reload();");
                        }
                    } else if msg == "focus_url" {
                        let _ = chrome_wv.focus();
                        let _ = chrome_wv.evaluate_script("window.focusUrl();");
                    } else if msg == "toggle_bookmark" {
                        if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                            config.toggle_bookmark(&t.title, &t.url);
                        }
                    } else if msg == "toggle_shield" {
                        config.shield_enabled = !config.shield_enabled;
                        shield_flag.store(config.shield_enabled, Ordering::SeqCst);
                        config.save();
                    } else if msg == "fullscreen" {
                        if window.fullscreen().is_some() {
                            window.set_fullscreen(None);
                        } else {
                            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                        }
                    }

                    sync_chrome(&chrome_wv, &tabs, active_id, &config);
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
    web_context: &mut WebContext,
    proxy: &tao::event_loop::EventLoopProxy<UserEvent>,
    shield_flag: &Arc<AtomicBool>,
) -> wry::Result<Tab> {
    let nav_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let ipc_proxy = proxy.clone();
    let new_win_proxy = proxy.clone();
    let nav_shield = Arc::clone(shield_flag);

    let wv = WebViewBuilder::with_web_context(web_context)
        .with_url(url)
        .with_visible(visible)
        .with_initialization_script(chrome::KEY_BRIDGE_JS)
        .with_bounds(content_rect(window))
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .with_navigation_handler(move |target_url: String| {
            if nav_shield.load(Ordering::SeqCst) && state::is_blocked_url(&target_url) {
                return false;
            }
            let _ = nav_proxy.send_event(UserEvent::UrlChanged(id, target_url));
            true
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
        webview: wv,
    })
}

fn sync_chrome(chrome_wv: &WebView, tabs: &[Tab], active_id: u64, config: &BrowserConfig) {
    let active_url = tabs
        .iter()
        .find(|t| t.id == active_id)
        .map(|t| t.url.as_str())
        .unwrap_or("");
    let state = ChromeState {
        tabs: tabs
            .iter()
            .map(|t| ChromeTab {
                id: t.id,
                title: &t.title,
            })
            .collect(),
        active_id,
        active_url,
        bookmarked: config.is_bookmarked(active_url),
        shield: config.shield_enabled,
        bookmarks: &config.bookmarks,
    };
    if let Ok(json) = serde_json::to_string(&state) {
        let _ = chrome_wv.evaluate_script(&format!("window.renderChrome({json});"));
    }
}

fn chrome_rect(window: &tao::window::Window) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<u32>(scale);
    Rect {
        position: LogicalPosition::new(0, 0).into(),
        size: LogicalSize::new(size.width.max(1), CHROME_HEIGHT).into(),
    }
}

fn content_rect(window: &tao::window::Window) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<u32>(scale);
    let h = size.height.saturating_sub(CHROME_HEIGHT).max(1);
    Rect {
        position: LogicalPosition::new(0, CHROME_HEIGHT as i32).into(),
        size: LogicalSize::new(size.width.max(1), h).into(),
    }
}
