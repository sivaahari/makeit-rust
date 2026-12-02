use regex::RegexBuilder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchRange {
    pub byte_start: usize,
    pub byte_end: usize,
    pub char_start: usize,
    pub char_end: usize,
}

#[derive(Debug, Default)]
pub struct SearchState {
    pub open: bool,
    pub show_replace: bool,
    pub query: String,
    pub replace_with: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub use_regex: bool,
    pub regex_error: Option<String>,
    pub matches: Vec<MatchRange>,
    pub active_match: Option<usize>,
    pub focus_find_input: bool,
}

impl SearchState {
    pub fn recompute(&mut self, text: &str) {
        self.matches.clear();
        self.regex_error = None;
        if self.query.is_empty() {
            self.active_match = None;
            return;
        }

        let pattern = if self.use_regex {
            if self.whole_word {
                format!(r"\b(?:{})\b", self.query)
            } else {
                self.query.clone()
            }
        } else {
            let escaped = regex::escape(&self.query);
            if self.whole_word {
                format!(r"\b{escaped}\b")
            } else {
                escaped
            }
        };

        match RegexBuilder::new(&pattern)
            .case_insensitive(!self.case_sensitive)
            .multi_line(true)
            .build()
        {
            Ok(re) => {
                let ranges: Vec<(usize, usize)> = re
                    .find_iter(text)
                    .filter(|m| m.end() > m.start())
                    .map(|m| (m.start(), m.end()))
                    .collect();
                byte_to_char_offsets(text, ranges, &mut self.matches);
            }
            Err(err) => {
                self.regex_error = Some(err.to_string());
                self.active_match = None;
                return;
            }
        }

        if self.matches.is_empty() {
            self.active_match = None;
        } else if let Some(idx) = self.active_match {
            if idx >= self.matches.len() {
                self.active_match = Some(0);
            }
        } else {
            self.active_match = Some(0);
        }
    }

    pub fn next_match(&mut self) -> Option<&MatchRange> {
        if self.matches.is_empty() {
            return None;
        }
        let next = match self.active_match {
            Some(i) => (i + 1) % self.matches.len(),
            None => 0,
        };
        self.active_match = Some(next);
        self.matches.get(next)
    }

    pub fn prev_match(&mut self) -> Option<&MatchRange> {
        if self.matches.is_empty() {
            return None;
        }
        let prev = match self.active_match {
            Some(0) | None => self.matches.len() - 1,
            Some(i) => i - 1,
        };
        self.active_match = Some(prev);
        self.matches.get(prev)
    }

    pub fn replace_current(&mut self, text: &mut String) -> bool {
        let Some(idx) = self.active_match else {
            return false;
        };
        let Some(m) = self.matches.get(idx).cloned() else {
            return false;
        };
        text.replace_range(m.byte_start..m.byte_end, &self.replace_with);
        self.recompute(text);
        true
    }

    pub fn replace_all(&mut self, text: &mut String) -> usize {
        if self.matches.is_empty() {
            return 0;
        }
        let count = self.matches.len();
        for m in self.matches.iter().rev() {
            text.replace_range(m.byte_start..m.byte_end, &self.replace_with);
        }
        self.recompute(text);
        count
    }
}

fn byte_to_char_offsets(text: &str, byte_ranges: Vec<(usize, usize)>, out: &mut Vec<MatchRange>) {
    if byte_ranges.is_empty() {
        return;
    }
    let mut char_idx = 0usize;
    let mut iter = text.char_indices().peekable();

    for (b_start, b_end) in byte_ranges {
        while let Some(&(b, _)) = iter.peek() {
            if b >= b_start {
                break;
            }
            iter.next();
            char_idx += 1;
        }
        let char_start = char_idx;
        while let Some(&(b, _)) = iter.peek() {
            if b >= b_end {
                break;
            }
            iter.next();
            char_idx += 1;
        }
        out.push(MatchRange {
            byte_start: b_start,
            byte_end: b_end,
            char_start,
            char_end: char_idx,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_and_replace_all() {
        let mut text = "Rust is fast. rust is safe. RUST!".to_string();
        let mut state = SearchState {
            query: "rust".to_string(),
            replace_with: "fastNotepad".to_string(),
            case_sensitive: false,
            ..Default::default()
        };
        state.recompute(&text);
        assert_eq!(state.matches.len(), 3);
        let replaced = state.replace_all(&mut text);
        assert_eq!(replaced, 3);
        assert_eq!(
            text,
            "fastNotepad is fast. fastNotepad is safe. fastNotepad!"
        );
    }

    #[test]
    fn whole_word_and_regex() {
        let text = "foo foobar foo_1 foo";
        let mut state = SearchState {
            query: "foo".to_string(),
            whole_word: true,
            ..Default::default()
        };
        state.recompute(text);
        assert_eq!(state.matches.len(), 2);

        state.whole_word = false;
        state.use_regex = true;
        state.query = r"foo\w+".to_string();
        state.recompute(text);
        assert_eq!(state.matches.len(), 2);
    }
}
