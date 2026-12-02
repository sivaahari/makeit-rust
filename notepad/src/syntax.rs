use crate::search::MatchRange;
use eframe::egui;
use eframe::egui::text::LayoutJob;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    PlainText,
    Rust,
    Python,
    JavaScript,
    Json,
    Toml,
    Markdown,
    HtmlXml,
    CStyle,
    Sql,
    Shell,
}

impl Language {
    pub fn from_path(path: Option<&Path>) -> Self {
        let Some(ext) = path.and_then(|p| p.extension()).and_then(|e| e.to_str()) else {
            return Self::PlainText;
        };
        match ext.to_ascii_lowercase().as_str() {
            "rs" => Self::Rust,
            "py" | "pyw" => Self::Python,
            "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" => Self::JavaScript,
            "json" | "jsonc" => Self::Json,
            "toml" => Self::Toml,
            "md" | "markdown" => Self::Markdown,
            "html" | "htm" | "xml" | "svg" => Self::HtmlXml,
            "c" | "h" | "cpp" | "hpp" | "cc" | "cs" | "java" | "go" | "kt" => Self::CStyle,
            "sql" => Self::Sql,
            "sh" | "bash" | "zsh" | "ps1" | "bat" | "cmd" => Self::Shell,
            _ => Self::PlainText,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::PlainText => "Plain Text",
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::JavaScript => "JS/TS",
            Self::Json => "JSON",
            Self::Toml => "TOML",
            Self::Markdown => "Markdown",
            Self::HtmlXml => "HTML/XML",
            Self::CStyle => "C/C++/Go",
            Self::Sql => "SQL",
            Self::Shell => "Shell",
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::PlainText,
            Self::Rust,
            Self::Python,
            Self::JavaScript,
            Self::Json,
            Self::Toml,
            Self::Markdown,
            Self::HtmlXml,
            Self::CStyle,
            Self::Sql,
            Self::Shell,
        ]
    }

    fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Rust => &[
                "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
                "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop",
                "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static",
                "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while",
            ],
            Self::Python => &[
                "and", "as", "assert", "async", "await", "break", "class", "continue", "def",
                "del", "elif", "else", "except", "False", "finally", "for", "from", "global",
                "if", "import", "in", "is", "lambda", "None", "nonlocal", "not", "or", "pass",
                "raise", "return", "True", "try", "while", "with", "yield",
            ],
            Self::JavaScript => &[
                "async", "await", "break", "case", "catch", "class", "const", "continue",
                "default", "delete", "do", "else", "export", "extends", "false", "finally", "for",
                "function", "if", "import", "in", "instanceof", "interface", "let", "new", "null",
                "return", "static", "super", "switch", "this", "throw", "true", "try", "type",
                "typeof", "undefined", "var", "void", "while", "yield",
            ],
            Self::CStyle => &[
                "auto", "break", "case", "char", "class", "const", "continue", "default", "defer",
                "do", "double", "else", "enum", "extern", "false", "float", "for", "func", "go",
                "if", "impl", "import", "int", "interface", "long", "namespace", "new", "null",
                "package", "private", "public", "return", "short", "sizeof", "static", "struct",
                "switch", "this", "true", "typedef", "unsigned", "using", "var", "void", "while",
            ],
            Self::Sql => &[
                "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE",
                "CREATE", "TABLE", "DROP", "ALTER", "JOIN", "INNER", "LEFT", "RIGHT", "ON", "AND",
                "OR", "NOT", "NULL", "ORDER", "BY", "GROUP", "HAVING", "LIMIT", "AS", "DISTINCT",
                "select", "from", "where", "insert", "into", "values", "update", "set", "delete",
                "create", "table", "drop", "alter", "join", "inner", "left", "right", "on", "and",
                "or", "not", "null", "order", "by", "group", "having", "limit", "as", "distinct",
            ],
            Self::Shell => &[
                "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "case",
                "esac", "function", "return", "export", "local", "echo", "exit", "true", "false",
            ],
            Self::Json => &["true", "false", "null"],
            Self::Toml => &["true", "false"],
            Self::PlainText | Self::Markdown | Self::HtmlXml => &[],
        }
    }

    fn line_comment(self) -> Option<&'static str> {
        match self {
            Self::Rust | Self::JavaScript | Self::CStyle => Some("//"),
            Self::Python | Self::Toml | Self::Shell => Some("#"),
            Self::Sql => Some("--"),
            Self::PlainText | Self::Json | Self::Markdown | Self::HtmlXml => None,
        }
    }
}

struct Palette {
    text: egui::Color32,
    keyword: egui::Color32,
    string: egui::Color32,
    comment: egui::Color32,
    number: egui::Color32,
    heading: egui::Color32,
    match_bg: egui::Color32,
    active_match_bg: egui::Color32,
}

impl Palette {
    fn for_theme(dark: bool) -> Self {
        if dark {
            Self {
                text: egui::Color32::from_rgb(222, 226, 234),
                keyword: egui::Color32::from_rgb(138, 173, 244),
                string: egui::Color32::from_rgb(166, 218, 149),
                comment: egui::Color32::from_rgb(110, 118, 134),
                number: egui::Color32::from_rgb(245, 169, 127),
                heading: egui::Color32::from_rgb(198, 160, 246),
                match_bg: egui::Color32::from_rgba_unmultiplied(238, 212, 159, 55),
                active_match_bg: egui::Color32::from_rgba_unmultiplied(245, 169, 127, 115),
            }
        } else {
            Self {
                text: egui::Color32::from_rgb(36, 41, 51),
                keyword: egui::Color32::from_rgb(30, 102, 245),
                string: egui::Color32::from_rgb(64, 160, 43),
                comment: egui::Color32::from_rgb(140, 143, 161),
                number: egui::Color32::from_rgb(223, 102, 29),
                heading: egui::Color32::from_rgb(136, 57, 239),
                match_bg: egui::Color32::from_rgba_unmultiplied(223, 142, 29, 55),
                active_match_bg: egui::Color32::from_rgba_unmultiplied(254, 100, 11, 100),
            }
        }
    }
}

pub fn build_layout_job(
    text: &str,
    font_id: &egui::FontId,
    wrap_width: f32,
    dark_mode: bool,
    language: Language,
    syntax_enabled: bool,
    matches: &[MatchRange],
    active_match: Option<usize>,
) -> LayoutJob {
    let pal = Palette::for_theme(dark_mode);
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;

    // For very large files or disabled syntax, keep rendering fast
    let do_syntax = syntax_enabled && language != Language::PlainText && text.len() <= 250_000;

    if !do_syntax && matches.is_empty() {
        job.append(
            text,
            0.0,
            egui::TextFormat::simple(font_id.clone(), pal.text),
        );
        return job;
    }

    // Collect base color per byte range, or tokenize line-by-line
    if !do_syntax {
        append_with_matches(&mut job, text, 0, font_id, pal.text, &pal, matches, active_match);
        return job;
    }

    let mut offset = 0usize;
    for segment in text.split_inclusive('\n') {
        tokenize_line(
            &mut job,
            segment,
            offset,
            font_id,
            language,
            &pal,
            matches,
            active_match,
        );
        offset += segment.len();
    }
    if text.is_empty() {
        job.append("", 0.0, egui::TextFormat::simple(font_id.clone(), pal.text));
    }

    job
}

fn tokenize_line(
    job: &mut LayoutJob,
    line: &str,
    base_offset: usize,
    font_id: &egui::FontId,
    lang: Language,
    pal: &Palette,
    matches: &[MatchRange],
    active_match: Option<usize>,
) {
    if lang == Language::Markdown {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            append_with_matches(
                job,
                line,
                base_offset,
                font_id,
                pal.heading,
                pal,
                matches,
                active_match,
            );
            return;
        }
    }

    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let comment_prefix = lang.line_comment();
    let keywords = lang.keywords();

    while i < len {
        if let Some(prefix) = comment_prefix {
            if line[i..].starts_with(prefix) {
                append_with_matches(
                    job,
                    &line[i..],
                    base_offset + i,
                    font_id,
                    pal.comment,
                    pal,
                    matches,
                    active_match,
                );
                return;
            }
        }

        let b = bytes[i];
        // Strings
        if b == b'"' || b == b'\'' {
            let quote = b;
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            append_with_matches(
                job,
                &line[start..i],
                base_offset + start,
                font_id,
                pal.string,
                pal,
                matches,
                active_match,
            );
            continue;
        }

        // Numbers
        if b.is_ascii_digit() {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            append_with_matches(
                job,
                &line[start..i],
                base_offset + start,
                font_id,
                pal.number,
                pal,
                matches,
                active_match,
            );
            continue;
        }

        // Identifiers / Keywords
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let color = if keywords.contains(&word) {
                pal.keyword
            } else {
                pal.text
            };
            append_with_matches(
                job,
                word,
                base_offset + start,
                font_id,
                color,
                pal,
                matches,
                active_match,
            );
            continue;
        }

        // Non-ASCII or punctuation run
        let start = i;
        let ch = line[i..].chars().next().unwrap();
        i += ch.len_utf8();
        while i < len {
            let nb = bytes[i];
            if nb.is_ascii_alphanumeric()
                || nb == b'_'
                || nb == b'"'
                || nb == b'\''
                || comment_prefix.is_some_and(|p| line[i..].starts_with(p))
            {
                break;
            }
            let nch = line[i..].chars().next().unwrap();
            i += nch.len_utf8();
        }
        append_with_matches(
            job,
            &line[start..i],
            base_offset + start,
            font_id,
            pal.text,
            pal,
            matches,
            active_match,
        );
    }
}

fn append_with_matches(
    job: &mut LayoutJob,
    slice: &str,
    slice_start: usize,
    font_id: &egui::FontId,
    fg: egui::Color32,
    pal: &Palette,
    matches: &[MatchRange],
    active_match: Option<usize>,
) {
    if matches.is_empty() {
        job.append(slice, 0.0, egui::TextFormat::simple(font_id.clone(), fg));
        return;
    }

    let slice_end = slice_start + slice.len();
    // Binary search first match that could overlap [slice_start, slice_end)
    let first_idx = matches.partition_point(|m| m.byte_end <= slice_start);
    let mut cursor = slice_start;

    for idx in first_idx..matches.len() {
        let m = &matches[idx];
        if m.byte_start >= slice_end {
            break;
        }
        let ov_start = m.byte_start.max(cursor);
        let ov_end = m.byte_end.min(slice_end);
        if ov_start > cursor {
            let local = &slice[(cursor - slice_start)..(ov_start - slice_start)];
            job.append(local, 0.0, egui::TextFormat::simple(font_id.clone(), fg));
        }
        if ov_end > ov_start {
            let local = &slice[(ov_start - slice_start)..(ov_end - slice_start)];
            let mut fmt = egui::TextFormat::simple(font_id.clone(), fg);
            fmt.background = if active_match == Some(idx) {
                pal.active_match_bg
            } else {
                pal.match_bg
            };
            job.append(local, 0.0, fmt);
            cursor = ov_end;
        }
    }

    if cursor < slice_end {
        let local = &slice[(cursor - slice_start)..];
        job.append(local, 0.0, egui::TextFormat::simple(font_id.clone(), fg));
    }
}
