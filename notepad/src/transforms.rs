use chrono::Local;

pub fn char_to_byte(text: &str, char_idx: usize) -> usize {
    text.char_indices()
        .nth(char_idx)
        .map(|(b, _)| b)
        .unwrap_or(text.len())
}

pub fn byte_to_char(text: &str, byte_idx: usize) -> usize {
    text[..byte_idx.min(text.len())].chars().count()
}

/// Returns (line_byte_start, line_byte_end_excl_newline) for the line containing `char_idx`.
fn current_line_byte_bounds(text: &str, char_idx: usize) -> (usize, usize) {
    let b = char_to_byte(text, char_idx);
    let start = text[..b].rfind('\n').map(|p| p + 1).unwrap_or(0);
    let end = text[b..].find('\n').map(|p| b + p).unwrap_or(text.len());
    (start, end)
}

pub fn duplicate_line(text: &mut String, cursor_char: usize) -> usize {
    let (start, end) = current_line_byte_bounds(text, cursor_char);
    let line = text[start..end].to_string();
    let insert_pos = end;
    text.insert(insert_pos, '\n');
    text.insert_str(insert_pos + 1, &line);
    byte_to_char(text, insert_pos + 1 + line.len())
}

pub fn delete_line(text: &mut String, cursor_char: usize) -> usize {
    let (start, end) = current_line_byte_bounds(text, cursor_char);
    if end < text.len() {
        text.drain(start..=end);
    } else if start > 0 {
        text.drain((start - 1)..end);
        return byte_to_char(text, start - 1);
    } else {
        text.clear();
        return 0;
    }
    byte_to_char(text, start)
}

pub fn move_line_up(text: &mut String, cursor_char: usize) -> usize {
    let (start, end) = current_line_byte_bounds(text, cursor_char);
    if start == 0 {
        return cursor_char;
    }
    let prev_end = start - 1;
    let prev_start = text[..prev_end].rfind('\n').map(|p| p + 1).unwrap_or(0);
    let col_bytes = char_to_byte(text, cursor_char) - start;

    let cur_line = text[start..end].to_string();
    let prev_line = text[prev_start..prev_end].to_string();
    let replacement = format!("{cur_line}\n{prev_line}");
    text.replace_range(prev_start..end, &replacement);

    byte_to_char(text, prev_start + col_bytes.min(cur_line.len()))
}

pub fn move_line_down(text: &mut String, cursor_char: usize) -> usize {
    let (start, end) = current_line_byte_bounds(text, cursor_char);
    if end >= text.len() {
        return cursor_char;
    }
    let next_start = end + 1;
    let next_end = text[next_start..]
        .find('\n')
        .map(|p| next_start + p)
        .unwrap_or(text.len());
    let col_bytes = char_to_byte(text, cursor_char) - start;

    let cur_line = text[start..end].to_string();
    let next_line = text[next_start..next_end].to_string();
    let replacement = format!("{next_line}\n{cur_line}");
    text.replace_range(start..next_end, &replacement);

    let new_cur_start = start + next_line.len() + 1;
    byte_to_char(text, new_cur_start + col_bytes.min(cur_line.len()))
}

pub fn insert_timestamp(text: &mut String, cursor_char: usize) -> usize {
    let stamp = Local::now().format("%H:%M %Y-%m-%d").to_string();
    let b = char_to_byte(text, cursor_char);
    text.insert_str(b, &stamp);
    byte_to_char(text, b + stamp.len())
}

pub fn trim_trailing_whitespace(text: &mut String) -> bool {
    let new_text: String = text
        .split('\n')
        .map(|l| l.trim_end_matches([' ', '\t']))
        .collect::<Vec<_>>()
        .join("\n");
    if new_text != *text {
        *text = new_text;
        true
    } else {
        false
    }
}

pub fn sort_lines(text: &mut String, descending: bool) -> bool {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if descending {
        lines.sort_by(|a, b| b.cmp(a));
    } else {
        lines.sort();
    }
    let new_text = lines.join("\n");
    if new_text != *text {
        *text = new_text;
        true
    } else {
        false
    }
}

pub enum TextCase {
    Upper,
    Lower,
    Title,
}

pub fn transform_range_case(
    text: &mut String,
    start_char: usize,
    end_char: usize,
    mode: TextCase,
) -> bool {
    let (s, e) = if start_char <= end_char {
        (start_char, end_char)
    } else {
        (end_char, start_char)
    };
    let (bs, be) = if s == e {
        (0, text.len())
    } else {
        (char_to_byte(text, s), char_to_byte(text, e))
    };

    let slice = &text[bs..be];
    let converted = match mode {
        TextCase::Upper => slice.to_uppercase(),
        TextCase::Lower => slice.to_lowercase(),
        TextCase::Title => to_title_case(slice),
    };
    if converted != slice {
        text.replace_range(bs..be, &converted);
        true
    } else {
        false
    }
}

fn to_title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut new_word = true;
    for ch in s.chars() {
        if ch.is_whitespace() {
            new_word = true;
            out.push(ch);
        } else if new_word {
            out.extend(ch.to_uppercase());
            new_word = false;
        } else {
            out.extend(ch.to_lowercase());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_operations() {
        let mut t = "alpha\nbeta\ngamma".to_string();
        let c = duplicate_line(&mut t, 7); // on "beta"
        assert_eq!(t, "alpha\nbeta\nbeta\ngamma");
        let _ = move_line_up(&mut t, c);
        assert_eq!(t, "alpha\nbeta\nbeta\ngamma");
        let _ = delete_line(&mut t, 7);
        assert_eq!(t, "alpha\nbeta\ngamma");
    }

    #[test]
    fn sort_and_trim() {
        let mut t = "c  \na\tb\t\nb".to_string();
        assert!(trim_trailing_whitespace(&mut t));
        assert_eq!(t, "c\na\tb\nb");
        assert!(sort_lines(&mut t, false));
        assert_eq!(t, "a\tb\nb\nc");
    }
}
