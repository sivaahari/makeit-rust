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
    pub shield_enabled: bool,
    pub sidebar_dock: SidebarDock,
    pub bookmarks: Vec<Bookmark>,
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            shield_enabled: true,
            sidebar_dock: SidebarDock::Left,
            bookmarks: vec![
                Bookmark {
                    title: "GitHub".into(),
                    url: "https://github.com".into(),
                },
                Bookmark {
                    title: "crates.io".into(),
                    url: "https://crates.io".into(),
                },
                Bookmark {
                    title: "DuckDuckGo".into(),
                    url: "https://duckduckgo.com".into(),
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
}

pub fn normalize_url_or_search(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "about:blank".to_string();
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
    format!("https://duckduckgo.com/?q={}", url_encode(trimmed))
}

const BLOCKED_HOSTS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "google-analytics.com",
    "googletagmanager.com",
    "adnxs.com",
    "scorecardresearch.com",
    "outbrain.com",
    "taboola.com",
    "criteo.com",
    "pubmatic.com",
];

pub fn is_blocked_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let Some(after_scheme) = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
    else {
        return false;
    };
    let host = after_scheme.split(['/', ':', '?']).next().unwrap_or("");
    BLOCKED_HOSTS
        .iter()
        .any(|b| host == *b || host.ends_with(&format!(".{b}")))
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
    fn omnibar_resolution() {
        assert_eq!(normalize_url_or_search("rust-lang.org"), "https://rust-lang.org");
        assert_eq!(normalize_url_or_search("localhost:3000"), "http://localhost:3000");
        assert_eq!(
            normalize_url_or_search("hello world"),
            "https://duckduckgo.com/?q=hello+world"
        );
    }

    #[test]
    fn tracker_block_check() {
        assert!(is_blocked_url("https://pagead2.googlesyndication.com/foo"));
        assert!(!is_blocked_url("https://github.com/sivaahari/makeit-rust"));
    }

    #[test]
    fn dock_cycles_cleanly() {
        assert_eq!(SidebarDock::Left.next(), SidebarDock::Right);
        assert_eq!(SidebarDock::Right.next(), SidebarDock::Collapsed);
        assert_eq!(SidebarDock::Collapsed.next(), SidebarDock::Left);
    }
}
