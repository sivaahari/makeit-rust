use crate::indexer::{EntryKind, IndexEntry};

#[derive(Debug, Clone)]
pub struct ScoredMatch {
    pub entry_idx: usize,
    pub score: i32,
    pub matched_indices: Vec<usize>,
}

/// Fast fuzzy subsequence scorer optimized for interactive launcher queries.
pub fn fuzzy_score(query_lower: &[char], target: &str, target_lower: &str) -> Option<(i32, Vec<usize>)> {
    if query_lower.is_empty() {
        return Some((0, Vec::new()));
    }

    let t_chars: Vec<char> = target.chars().collect();
    let tl_chars: Vec<char> = target_lower.chars().collect();
    if tl_chars.len() < query_lower.len() {
        return None;
    }

    let mut indices = Vec::with_capacity(query_lower.len());
    let mut qi = 0usize;
    let mut score = 0i32;
    let mut prev_match: Option<usize> = None;

    for (ti, &ch) in tl_chars.iter().enumerate() {
        if qi < query_lower.len() && ch == query_lower[qi] {
            indices.push(ti);
            score += 10;

            if ti == 0 {
                score += 25;
            } else {
                let prev_orig = t_chars[ti - 1];
                let cur_orig = t_chars[ti];
                // Word boundary or CamelCase bonus
                if matches!(prev_orig, ' ' | '_' | '-' | '.' | '\\' | '/')
                    || (prev_orig.is_lowercase() && cur_orig.is_uppercase())
                {
                    score += 18;
                }
            }

            if let Some(pm) = prev_match {
                if ti == pm + 1 {
                    score += 14;
                } else {
                    score -= (ti - pm - 1).min(6) as i32;
                }
            }

            prev_match = Some(ti);
            qi += 1;
        }
    }

    if qi == query_lower.len() {
        // Prefer shorter, tighter matches
        score -= (tl_chars.len() as i32) / 3;
        Some((score, indices))
    } else {
        None
    }
}

pub fn search_entries(entries: &[IndexEntry], query: &str, limit: usize) -> Vec<ScoredMatch> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return entries
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e.kind, EntryKind::System | EntryKind::App))
            .take(limit)
            .map(|(idx, _)| ScoredMatch {
                entry_idx: idx,
                score: 0,
                matched_indices: Vec::new(),
            })
            .collect();
    }

    let query_lower: Vec<char> = trimmed.to_lowercase().chars().collect();
    let mut results = Vec::new();

    for (idx, entry) in entries.iter().enumerate() {
        if let Some((mut score, matched_indices)) =
            fuzzy_score(&query_lower, &entry.name, &entry.name_lower)
        {
            score += match entry.kind {
                EntryKind::App => 30,
                EntryKind::System => 22,
                EntryKind::Dir => 8,
                EntryKind::File => 0,
            };
            results.push(ScoredMatch {
                entry_idx: idx,
                score,
                matched_indices,
            });
        }
    }

    results.sort_by(|a, b| b.score.cmp(&a.score));
    results.truncate(limit);
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_prioritizes_prefix_and_boundaries() {
        let q: Vec<char> = "fn".chars().collect();
        let (s1, idx1) = fuzzy_score(&q, "fastNotepad", "fastnotepad").unwrap();
        let (s2, _) = fuzzy_score(&q, "configure_network", "configure_network").unwrap();
        assert!(s1 > s2);
        assert_eq!(idx1, vec![0, 4]);
    }
}
