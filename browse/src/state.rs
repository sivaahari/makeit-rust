use crate::adblock;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SidebarDock {
    Left,
    Right,
    Collapsed,
}

impl SidebarDock {
    pub fn next(self) -> Self {
        match self {
            SidebarDock::Left => SidebarDock::Right,
            SidebarDock::Right => SidebarDock::Collapsed,
            SidebarDock::Collapsed => SidebarDock::Left,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            SidebarDock::Left => "left",
            SidebarDock::Right => "right",
            SidebarDock::Collapsed => "collapsed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserConfig {
    pub accent_color: String,
    pub surface_theme: String,
    pub animations: String,
    pub font_size: u32,
    pub font_family: String,
    pub sidebar_dock: SidebarDock,
    pub sidebar_auto_hover: bool,
    pub sidebar_width: u32,
    pub show_bookmarks: bool,
    pub search_engine: String,
    pub home_url: String,
    pub shield_enabled: bool,
    pub cosmetic_filter: bool,
    pub custom_blocked_domains: Vec<String>,
    pub total_ads_blocked: u64,
    pub bookmarks: Vec<Bookmark>,
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            accent_color: "#e0532c".into(),
            surface_theme: "obsidian".into(),
            animations: "smooth".into(),
            font_size: 15,
            font_family: "Segoe UI, system-ui, sans-serif".into(),
            sidebar_dock: SidebarDock::Left,
            sidebar_auto_hover: true,
            sidebar_width: 236,
            show_bookmarks: true,
            search_engine: "google".into(),
            home_url: "https://www.google.com".into(),
            shield_enabled: true,
            cosmetic_filter: true,
            custom_blocked_domains: Vec::new(),
            total_ads_blocked: 0,
            bookmarks: vec![
                Bookmark {
                    title: "Google".into(),
                    url: "https://www.google.com".into(),
                },
                Bookmark {
                    title: "GitHub".into(),
                    url: "https://github.com".into(),
                },
                Bookmark {
                    title: "crates.io".into(),
                    url: "https://crates.io".into(),
                },
            ],
        }
    }
}

impl BrowserConfig {
    fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("com", "sivaahari", "fastBrowse")
            .map(|dirs| dirs.config_dir().join("config.json"))
    }

    pub fn data_dir() -> PathBuf {
        ProjectDirs::from("com", "sivaahari", "fastBrowse")
            .map(|dirs| dirs.data_local_dir().to_path_buf())
            .unwrap_or_else(|| std::env::temp_dir().join("fastBrowse"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(s) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&s).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|b| b.url == url)
    }

    pub fn toggle_bookmark(&mut self, title: &str, url: &str) {
        if let Some(pos) = self.bookmarks.iter().position(|b| b.url == url) {
            self.bookmarks.remove(pos);
        } else if !url.is_empty() && !url.starts_with("about:") {
            self.bookmarks.push(Bookmark {
                title: if title.is_empty() {
                    url.to_string()
                } else {
                    title.to_string()
                },
                url: url.to_string(),
            });
        }
        self.save();
    }

    pub fn search_url(&self, query: &str) -> String {
        let q = url_encode(query);
        match self.search_engine.as_str() {
            "duckduckgo" => format!("https://duckduckgo.com/?q={q}"),
            "bing" => format!("https://www.bing.com/search?q={q}"),
            "brave" => format!("https://search.brave.com/search?q={q}"),
            _ => format!("https://www.google.com/search?q={q}"),
        }
    }

    pub fn normalize_url_or_search(&self, raw: &str) -> String {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return self.home_url.clone();
        }
        if trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("file://")
        {
            return trimmed.to_string();
        }
        if !trimmed.contains(' ') {
            if trimmed.starts_with("localhost") || trimmed.starts_with("127.0.0.1") {
                return format!("http://{trimmed}");
            }
            if trimmed.contains('.') {
                return format!("https://{trimmed}");
            }
        }
        self.search_url(trimmed)
    }

    pub fn is_blocked(&self, url: &str) -> bool {
        self.shield_enabled && adblock::is_blocked_url(url, &self.custom_blocked_domains)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omnibar_defaults_to_google() {
        let cfg = BrowserConfig::default();
        assert_eq!(cfg.normalize_url_or_search("rust-lang.org"), "https://rust-lang.org");
        assert_eq!(
            cfg.normalize_url_or_search("hello world"),
            "https://www.google.com/search?q=hello+world"
        );
    }

    #[test]
    fn tracker_block_check() {
        let cfg = BrowserConfig::default();
        assert!(cfg.is_blocked("https://pagead2.googlesyndication.com/foo"));
        assert!(!cfg.is_blocked("https://github.com/sivaahari/makeit-rust"));
    }

    #[test]
    fn dock_cycles_cleanly() {
        assert_eq!(SidebarDock::Left.next(), SidebarDock::Right);
        assert_eq!(SidebarDock::Right.next(), SidebarDock::Collapsed);
        assert_eq!(SidebarDock::Collapsed.next(), SidebarDock::Left);
    }
}
