use crate::config::home_dir;
use crate::ui::Palette;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_DIR_ENTRIES: usize = 200;
const MAX_GRID_ROWS: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathMatch {
    pub display_name: String,
    pub insert_token: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathCompletionResult {
    pub token_start_char: usize,
    pub token_end_char: usize,
    pub active_token: String,
    pub matches: Vec<PathMatch>,
}

/// Extract the active whitespace-delimited token ending at or containing `cursor_chars`.
pub fn active_token_range(input: &str, cursor_chars: usize) -> (usize, usize, String) {
    let chars: Vec<char> = input.chars().collect();
    let cur = cursor_chars.min(chars.len());
    let mut start = cur;
    while start > 0 && !chars[start - 1].is_whitespace() {
        start -= 1;
    }
    let mut end = cur;
    while end < chars.len() && !chars[end].is_whitespace() {
        end += 1;
    }
    let tok: String = chars[start..cur].iter().collect();
    (start, end, tok)
}

/// Find case-insensitive file & directory completions for the token at `cursor_chars`.
pub fn complete_path_token(
    input: &str,
    cursor_chars: usize,
    cwd: &Path,
    allow_empty_after_space: bool,
) -> Option<PathCompletionResult> {
    if input.starts_with('/') && !input.contains(char::is_whitespace) {
        return None;
    }

    let (tok_start, tok_end, raw_tok) = active_token_range(input, cursor_chars);
    if raw_tok.is_empty() && !allow_empty_after_space {
        return None;
    }
    if raw_tok.starts_with('!') {
        return None;
    }

    let unquoted = raw_tok.trim_matches(|c| c == '"' || c == '\'');
    let (dir_prefix, name_prefix) = match unquoted.rfind(['/', '\\']) {
        Some(pos) => (&unquoted[..=pos], &unquoted[pos + 1..]),
        None => ("", unquoted),
    };

    let search_dir: PathBuf = if dir_prefix.is_empty() {
        cwd.to_path_buf()
    } else if let Some(rest) = dir_prefix
        .strip_prefix("~/")
        .or_else(|| dir_prefix.strip_prefix("~\\"))
    {
        home_dir().join(rest)
    } else if dir_prefix == "~" {
        home_dir()
    } else {
        let p = Path::new(dir_prefix);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            cwd.join(p)
        }
    };

    let entries = fs::read_dir(&search_dir).ok()?;
    let prefix_lower = name_prefix.to_ascii_lowercase();
    let show_hidden = name_prefix.starts_with('.');

    let mut matches: Vec<PathMatch> = Vec::new();
    for entry in entries.flatten().take(MAX_DIR_ENTRIES) {
        let file_name = entry.file_name();
        let Some(name_str) = file_name.to_str() else {
            continue;
        };
        if !show_hidden && name_str.starts_with('.') {
            continue;
        }
        if !name_str.to_ascii_lowercase().starts_with(&prefix_lower) {
            continue;
        }
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let display_name = if is_dir {
            format!("{name_str}/")
        } else {
            name_str.to_string()
        };
        let joined = format!("{dir_prefix}{display_name}");
        let insert_token = if joined.contains(' ') {
            format!("\"{joined}\"")
        } else {
            joined
        };
        matches.push(PathMatch {
            display_name,
            insert_token,
            is_dir,
        });
    }

    if matches.is_empty() {
        return None;
    }

    // Directories first, then alphabetical case-insensitive (like fish)
    matches.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then_with(|| {
            a.display_name
                .to_ascii_lowercase()
                .cmp(&b.display_name.to_ascii_lowercase())
        })
    });

    Some(PathCompletionResult {
        token_start_char: tok_start,
        token_end_char: tok_end,
        active_token: raw_tok,
        matches,
    })
}

/// Compute the longest case-insensitive common prefix among matches, using the casing
/// of the first match so `learning` -> `Learning` works smoothly.
pub fn longest_common_prefix(matches: &[PathMatch]) -> Option<String> {
    let first = &matches.first()?.insert_token;
    let first_chars: Vec<char> = first.chars().collect();
    let mut common_len = first_chars.len();

    for m in &matches[1..] {
        let other_chars: Vec<char> = m.insert_token.chars().collect();
        let mut i = 0;
        while i < common_len
            && i < other_chars.len()
            && first_chars[i].eq_ignore_ascii_case(&other_chars[i])
        {
            i += 1;
        }
        common_len = i;
    }

    if common_len == 0 {
        None
    } else {
        Some(first_chars[..common_len].iter().collect())
    }
}

/// Replace `[start_char..end_char]` in `buf` with `replacement` and return new cursor char index.
pub fn replace_token_in_buf(
    buf: &mut String,
    start_char: usize,
    end_char: usize,
    replacement: &str,
) -> usize {
    let start_byte = buf
        .char_indices()
        .nth(start_char)
        .map(|(i, _)| i)
        .unwrap_or(buf.len());
    let end_byte = buf
        .char_indices()
        .nth(end_char)
        .map(|(i, _)| i)
        .unwrap_or(buf.len());
    buf.replace_range(start_byte..end_byte, replacement);
    start_char + replacement.chars().count()
}

/// Render Fish-style multi-column file/directory grid lines below the prompt.
pub fn format_fish_grid_lines(
    p: &Palette,
    matches: &[PathMatch],
    selected_idx: Option<usize>,
    term_cols: usize,
) -> Vec<String> {
    if matches.is_empty() {
        return Vec::new();
    }
    let cols = term_cols.max(20);
    let max_name = matches
        .iter()
        .map(|m| m.display_name.chars().count())
        .max()
        .unwrap_or(8)
        .min(28);
    let cell_w = (max_name + 2).min(cols);
    let per_row = (cols / cell_w).max(1);
    let max_shown = per_row * MAX_GRID_ROWS;
    let shown_count = matches.len().min(max_shown);

    let mut lines = Vec::new();
    for row_chunk in matches[..shown_count].chunks(per_row) {
        let mut line = String::new();
        for (col_i, m) in row_chunk.iter().enumerate() {
            let abs_idx = lines.len() * per_row + col_i;
            let is_sel = selected_idx == Some(abs_idx);
            let mut label = m.display_name.clone();
            if label.chars().count() > max_name {
                label = label.chars().take(max_name.saturating_sub(3)).collect();
                label.push_str("...");
            }
            let pad = cell_w.saturating_sub(label.chars().count());
            let styled = if is_sel {
                p.cyan_cmd(&format!("▸{label}"))
            } else if m.is_dir {
                p.steel_bold(&label)
            } else {
                p.silver(&label)
            };
            line.push_str(&styled);
            if is_sel && pad > 0 {
                line.push_str(&" ".repeat(pad.saturating_sub(1)));
            } else {
                line.push_str(&" ".repeat(pad));
            }
        }
        lines.push(line.trim_end().to_string());
    }

    if matches.len() > shown_count {
        let more = matches.len() - shown_count;
        lines.push(p.slate(&format!("  ... (+{more} more files)")));
    }

    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn case_insensitive_completion_matches_learning_to_capital_learning() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("terminos_path_test_{nanos}"));
        fs::create_dir_all(dir.join("Learning")).unwrap();
        fs::write(dir.join("notes.txt"), "hi").unwrap();

        let res = complete_path_token("cd learning", 11, &dir, false).unwrap();
        assert_eq!(res.matches.len(), 1);
        assert_eq!(res.matches[0].display_name, "Learning/");
        assert_eq!(res.matches[0].insert_token, "Learning/");

        let res_bare = complete_path_token("learning", 8, &dir, false).unwrap();
        assert_eq!(res_bare.matches[0].insert_token, "Learning/");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn grid_layout_formats_multiple_files_compactly() {
        let p = Palette { enabled: false };
        let matches = vec![
            PathMatch {
                display_name: "Learning/".to_string(),
                insert_token: "Learning/".to_string(),
                is_dir: true,
            },
            PathMatch {
                display_name: "legacy.rs".to_string(),
                insert_token: "legacy.rs".to_string(),
                is_dir: false,
            },
        ];
        let lines = format_fish_grid_lines(&p, &matches, Some(0), 80);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("Learning/"));
        assert!(lines[0].contains("legacy.rs"));
    }
}
