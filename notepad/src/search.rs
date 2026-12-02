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
    pub matches: Vec<MatchRange>,
    pub active_match: Option<usize>,
    pub focus_find_input: bool,
}

impl SearchState {
    pub fn recompute(&mut self, text: &str) {
        self.matches.clear();
        if self.query.is_empty() {
            self.active_match = None;
            return;
        }

        if self.case_sensitive {
            find_exact(text, &self.query, &mut self.matches);
        } else {
            find_case_insensitive(text, &self.query, &mut self.matches);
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
        // Replace from back to front so earlier byte offsets remain valid.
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

fn find_exact(text: &str, query: &str, out: &mut Vec<MatchRange>) {
    let mut ranges = Vec::new();
    let mut offset = 0usize;
    while let Some(pos) = text[offset..].find(query) {
        let start = offset + pos;
        let end = start + query.len();
        ranges.push((start, end));
        offset = end;
    }
    byte_to_char_offsets(text, ranges, out);
}

fn find_case_insensitive(text: &str, query: &str, out: &mut Vec<MatchRange>) {
    let lower_query: Vec<char> = query.to_lowercase().chars().collect();
    if lower_query.is_empty() {
        return;
    }
    // Map each char in `text` to its byte start and lowercased chars.
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let q_len = lower_query.len();
    if chars.len() < q_len {
        return;
    }

    let mut i = 0usize;
    while i + q_len <= chars.len() {
        let mut matched = true;
        for j in 0..q_len {
            let mut lc = chars[i + j].1.to_lowercase();
            // Fast path for 1-to-1 lowercase mapping (covers ASCII & most Unicode)
            if lc.next() != Some(lower_query[j]) || lc.next().is_some() {
                matched = false;
                break;
            }
        }
        if matched {
            let byte_start = chars[i].0;
            let byte_end = if i + q_len < chars.len() {
                chars[i + q_len].0
            } else {
                text.len()
            };
            out.push(MatchRange {
                byte_start,
                byte_end,
                char_start: i,
                char_end: i + q_len,
            });
            i += q_len;
        } else {
            i += 1;
        }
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
            replace_with: "RustPad".to_string(),
            case_sensitive: false,
            ..Default::default()
        };
        state.recompute(&text);
        assert_eq!(state.matches.len(), 3);
        let replaced = state.replace_all(&mut text);
        assert_eq!(replaced, 3);
        assert_eq!(text, "RustPad is fast. RustPad is safe. RustPad!");
    }

    #[test]
    fn case_sensitive_next_prev() {
        let text = "foo Foo foo";
        let mut state = SearchState {
            query: "foo".to_string(),
            case_sensitive: true,
            ..Default::default()
        };
        state.recompute(text);
        assert_eq!(state.matches.len(), 2);
        assert_eq!(state.active_match, Some(0));
        assert_eq!(state.next_match().unwrap().char_start, 8);
        assert_eq!(state.prev_match().unwrap().char_start, 0);
    }
}
