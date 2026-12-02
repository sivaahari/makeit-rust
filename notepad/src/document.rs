use crate::config::AppConfig;
use crate::syntax::Language;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineEnding {
    Crlf,
    Lf,
}

impl LineEnding {
    pub fn label(self) -> &'static str {
        match self {
            LineEnding::Crlf => "CRLF",
            LineEnding::Lf => "LF",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
}

impl Encoding {
    pub fn label(self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => "UTF-8 BOM",
            Encoding::Utf16Le => "UTF-16 LE",
            Encoding::Utf16Be => "UTF-16 BE",
        }
    }
}

pub struct Document {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub text: String,
    pub dirty: bool,
    pub line_ending: LineEnding,
    pub encoding: Encoding,
    pub language: Language,
    pub cursor_char_idx: usize,
    pub selection_range: (usize, usize),
    pub pending_selection: Option<(usize, usize)>,
}

impl Document {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            path: None,
            text: String::new(),
            dirty: false,
            line_ending: LineEnding::Crlf,
            encoding: Encoding::Utf8,
            language: Language::PlainText,
            cursor_char_idx: 0,
            selection_range: (0, 0),
            pending_selection: None,
        }
    }

    pub fn from_file(id: u64, path: &Path) -> io::Result<Self> {
        let bytes = fs::read(path)?;
        let (decoded, encoding) = decode_bytes(&bytes);
        let line_ending = detect_line_ending(&decoded);
        let normalized = normalize_to_lf(&decoded);

        Ok(Self {
            id,
            path: Some(path.to_path_buf()),
            text: normalized,
            dirty: false,
            line_ending,
            encoding,
            language: Language::from_path(Some(path)),
            cursor_char_idx: 0,
            selection_range: (0, 0),
            pending_selection: None,
        })
    }

    pub fn save(&mut self) -> io::Result<()> {
        let Some(path) = self.path.clone() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Document has no file path",
            ));
        };
        self.save_to(&path)
    }

    pub fn save_to(&mut self, path: &Path) -> io::Result<()> {
        let output_text = match self.line_ending {
            LineEnding::Lf => self.text.clone(),
            LineEnding::Crlf => convert_lf_to_crlf(&self.text),
        };
        let bytes = encode_text(&output_text, self.encoding);
        fs::write(path, bytes)?;
        self.path = Some(path.to_path_buf());
        if self.language == Language::PlainText {
            self.language = Language::from_path(Some(path));
        }
        self.dirty = false;
        Ok(())
    }

    pub fn title(&self) -> String {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled");
        if self.dirty {
            format!("● {name}")
        } else {
            name.to_string()
        }
    }

    pub fn cursor_line_col(&self) -> (usize, usize) {
        let mut line = 1usize;
        let mut col = 1usize;
        for (i, ch) in self.text.chars().enumerate() {
            if i >= self.cursor_char_idx {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        (line, col)
    }

    pub fn line_count(&self) -> usize {
        if self.text.is_empty() {
            1
        } else {
            self.text.bytes().filter(|&b| b == b'\n').count() + 1
        }
    }

    pub fn word_count(&self) -> usize {
        self.text.split_whitespace().count()
    }

    pub fn char_count(&self) -> usize {
        self.text.chars().count()
    }

    pub fn char_idx_for_line(&self, target_line: usize) -> usize {
        if target_line <= 1 {
            return 0;
        }
        let mut current_line = 1usize;
        for (idx, ch) in self.text.chars().enumerate() {
            if ch == '\n' {
                current_line += 1;
                if current_line == target_line {
                    return idx + 1;
                }
            }
        }
        self.text.chars().count()
    }
}

#[derive(Serialize, Deserialize)]
pub struct SessionTab {
    pub path: Option<PathBuf>,
    pub text: Option<String>,
    pub dirty: bool,
    pub line_ending: LineEnding,
    pub encoding: Encoding,
    pub cursor_char_idx: usize,
}

#[derive(Serialize, Deserialize, Default)]
pub struct SessionData {
    pub tabs: Vec<SessionTab>,
    pub active_tab: usize,
}

impl SessionData {
    pub fn save_from_docs(docs: &[Document], active_tab: usize) {
        let Some(path) = AppConfig::session_path() else {
            return;
        };
        let tabs = docs
            .iter()
            .filter(|d| d.path.is_some() || !d.text.is_empty())
            .map(|d| SessionTab {
                path: d.path.clone(),
                // Store text for unsaved buffers or dirty files (hot exit)
                text: if d.dirty || d.path.is_none() {
                    Some(d.text.clone())
                } else {
                    None
                },
                dirty: d.dirty,
                line_ending: d.line_ending,
                encoding: d.encoding,
                cursor_char_idx: d.cursor_char_idx,
            })
            .collect();

        let data = Self { tabs, active_tab };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string(&data) {
            let _ = fs::write(path, json);
        }
    }

    pub fn load() -> Option<Self> {
        let path = AppConfig::session_path()?;
        let contents = fs::read_to_string(path).ok()?;
        serde_json::from_str(&contents).ok()
    }
}

pub fn decode_bytes(bytes: &[u8]) -> (String, Encoding) {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let s = String::from_utf8_lossy(&bytes[3..]).into_owned();
        return (s, Encoding::Utf8Bom);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return (String::from_utf16_lossy(&u16s), Encoding::Utf16Le);
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return (String::from_utf16_lossy(&u16s), Encoding::Utf16Be);
    }
    (String::from_utf8_lossy(bytes).into_owned(), Encoding::Utf8)
}

pub fn encode_text(text: &str, encoding: Encoding) -> Vec<u8> {
    match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => {
            let mut out = Vec::with_capacity(3 + text.len());
            out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            out.extend_from_slice(text.as_bytes());
            out
        }
        Encoding::Utf16Le => {
            let mut out = Vec::with_capacity(2 + text.len() * 2);
            out.extend_from_slice(&[0xFF, 0xFE]);
            for unit in text.encode_utf16() {
                out.extend_from_slice(&unit.to_le_bytes());
            }
            out
        }
        Encoding::Utf16Be => {
            let mut out = Vec::with_capacity(2 + text.len() * 2);
            out.extend_from_slice(&[0xFE, 0xFF]);
            for unit in text.encode_utf16() {
                out.extend_from_slice(&unit.to_be_bytes());
            }
            out
        }
    }
}

pub fn detect_line_ending(text: &str) -> LineEnding {
    if text.contains("\r\n") {
        LineEnding::Crlf
    } else if text.contains('\n') {
        LineEnding::Lf
    } else {
        LineEnding::Crlf
    }
}

pub fn normalize_to_lf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn convert_lf_to_crlf(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 16);
    for ch in text.chars() {
        if ch == '\n' {
            out.push_str("\r\n");
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_encodings() {
        let sample = "Hello, fastNotepad!\nLine 2 — Ω";
        for enc in [
            Encoding::Utf8,
            Encoding::Utf8Bom,
            Encoding::Utf16Le,
            Encoding::Utf16Be,
        ] {
            let bytes = encode_text(sample, enc);
            let (decoded, detected) = decode_bytes(&bytes);
            assert_eq!(detected, enc);
            assert_eq!(decoded, sample);
        }
    }

    #[test]
    fn line_ending_conversion() {
        assert_eq!(detect_line_ending("a\r\nb\r\n"), LineEnding::Crlf);
        assert_eq!(detect_line_ending("a\nb\n"), LineEnding::Lf);
        assert_eq!(normalize_to_lf("a\r\nb\rc\n"), "a\nb\nc\n");
        assert_eq!(convert_lf_to_crlf("a\nb\n"), "a\r\nb\r\n");
    }

    #[test]
    fn cursor_and_line_lookup() {
        let mut doc = Document::new(1);
        doc.text = "first\nsecond\nthird".to_string();
        assert_eq!(doc.line_count(), 3);
        assert_eq!(doc.char_idx_for_line(1), 0);
        assert_eq!(doc.char_idx_for_line(2), 6);
        assert_eq!(doc.char_idx_for_line(3), 13);
        doc.cursor_char_idx = 8;
        assert_eq!(doc.cursor_line_col(), (2, 3));
    }
}
