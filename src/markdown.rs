use crate::ui::Palette;

/// Render Markdown text into terminal-ready styled lines wrapped cleanly to `max_width`.
pub fn render_markdown_lines(p: &Palette, input: &str, max_width: usize) -> Vec<String> {
    let width = max_width.max(24);
    let mut out = Vec::new();
    let lines: Vec<&str> = input.lines().collect();
    let mut i = 0usize;

    while i < lines.len() {
        let raw = lines[i].trim_end_matches('\r');
        let trimmed = raw.trim_start();

        // Fenced code block: ```lang or ~~~lang
        if let Some((fence_char, fence_len, lang)) = parse_fence_open(trimmed) {
            let mut code_lines = Vec::new();
            i += 1;
            while i < lines.len() {
                let candidate = lines[i].trim_end_matches('\r');
                if is_fence_close(candidate.trim_start(), fence_char, fence_len) {
                    i += 1;
                    break;
                }
                code_lines.push(candidate);
                i += 1;
            }
            render_code_block(p, lang, &code_lines, width, &mut out);
            continue;
        }

        // Blank line -> preserve single vertical spacer
        if trimmed.is_empty() {
            if !out.last().map(|s| s.is_empty()).unwrap_or(true) {
                out.push(String::new());
            }
            i += 1;
            continue;
        }

        // Horizontal rule: ---, ***, ___
        if is_horizontal_rule(trimmed) {
            let rule_w = width.saturating_sub(2).clamp(12, 60);
            let rule = "─".repeat(rule_w);
            if p.enabled {
                out.push(format!("\x1b[38;5;240m{rule}\x1b[0m"));
            } else {
                out.push(rule);
            }
            i += 1;
            continue;
        }

        // Headings: # .. ####
        if let Some((level, heading_text)) = parse_heading(trimmed) {
            let prefix = match level {
                1 => "▌ ",
                _ => "",
            };
            let base_ansi = match level {
                1 => "\x1b[1;4;38;5;51m",
                2 => "\x1b[1;38;5;45m",
                _ => "\x1b[1;38;5;117m",
            };
            let rendered = render_inline(p, heading_text, base_ansi);
            let full = if p.enabled {
                format!("{base_ansi}{prefix}{rendered}\x1b[0m")
            } else {
                format!("{prefix}{rendered}")
            };
            wrap_with_hanging_indent(&full, "", width, &mut out);
            i += 1;
            continue;
        }

        // Blockquotes: > text
        if let Some(quote_text) = trimmed.strip_prefix('>') {
            let body = quote_text.strip_prefix(' ').unwrap_or(quote_text);
            let bar = if p.enabled {
                "\x1b[38;5;44m┃\x1b[0m "
            } else {
                "┃ "
            };
            let base = if p.enabled { "\x1b[3;38;5;249m" } else { "" };
            let rendered = render_inline(p, body, base);
            let full = if p.enabled {
                format!("{bar}{base}{rendered}\x1b[0m")
            } else {
                format!("{bar}{rendered}")
            };
            wrap_with_hanging_indent(&full, bar, width, &mut out);
            i += 1;
            continue;
        }

        // Unordered list items: +, -, * (followed by space)
        if let Some((indent_lvl, item_text)) = parse_unordered_item(raw) {
            let pad = "  ".repeat(indent_lvl.min(4) + 1);
            let bullet = if p.enabled {
                format!("{pad}\x1b[1;38;5;44m•\x1b[0m ")
            } else {
                format!("{pad}• ")
            };
            let cont_indent = format!("{pad}  ");
            let base = if p.enabled { "\x1b[38;5;252m" } else { "" };
            let rendered = render_inline(p, item_text, base);
            let full = if p.enabled {
                format!("{bullet}{base}{rendered}\x1b[0m")
            } else {
                format!("{bullet}{rendered}")
            };
            wrap_with_hanging_indent(&full, &cont_indent, width, &mut out);
            i += 1;
            continue;
        }

        // Ordered list items: 1. item / 1) item
        if let Some((indent_lvl, num_prefix, item_text)) = parse_ordered_item(raw) {
            let pad = "  ".repeat(indent_lvl.min(4) + 1);
            let marker = if p.enabled {
                format!("{pad}\x1b[1;38;5;81m{num_prefix}\x1b[0m ")
            } else {
                format!("{pad}{num_prefix} ")
            };
            let cont_indent = " ".repeat(pad.chars().count() + num_prefix.chars().count() + 1);
            let base = if p.enabled { "\x1b[38;5;252m" } else { "" };
            let rendered = render_inline(p, item_text, base);
            let full = if p.enabled {
                format!("{marker}{base}{rendered}\x1b[0m")
            } else {
                format!("{marker}{rendered}")
            };
            wrap_with_hanging_indent(&full, &cont_indent, width, &mut out);
            i += 1;
            continue;
        }

        // Regular prose paragraph line
        let base = if p.enabled { "\x1b[38;5;252m" } else { "" };
        let rendered = render_inline(p, raw, base);
        let full = if p.enabled {
            format!("{base}{rendered}\x1b[0m")
        } else {
            rendered
        };
        wrap_with_hanging_indent(&full, "", width, &mut out);
        i += 1;
    }

    while out.last().map(|s| s.is_empty()).unwrap_or(false) {
        out.pop();
    }
    if out.is_empty() && !input.is_empty() {
        out.push(String::new());
    }
    out
}

/// Render Markdown text into a single newline-joined terminal string.
pub fn render_markdown(p: &Palette, input: &str, max_width: usize) -> String {
    render_markdown_lines(p, input, max_width).join("\n")
}

/// Wrap a single line (potentially containing ANSI SGR `\x1b[...m` escapes) on word
/// boundaries so its visible width never exceeds `max_width`, preserving active ANSI styles
/// across wrapped continuation lines.
pub fn wrap_ansi_line(line: &str, max_width: usize) -> Vec<String> {
    let width = max_width.max(8);
    if visible_width(line) <= width {
        return vec![line.to_string()];
    }

    let tokens = tokenize_ansi_words(line);
    let mut result = Vec::new();
    let mut cur = String::new();
    let mut cur_vis = 0usize;
    let mut active_sgr = String::new();
    let mut pending_space_sgr = String::new();
    let mut has_pending_space = false;

    for tok in tokens {
        match tok {
            AnsiToken::Space(raw_space, sgr_after) => {
                if cur_vis > 0 {
                    has_pending_space = true;
                    pending_space_sgr = raw_space;
                }
                active_sgr = sgr_after;
            }
            AnsiToken::Word(word_raw, word_vis, sgr_after) => {
                if cur_vis == 0 {
                    if !active_sgr.is_empty() && !word_raw.starts_with("\x1b[") {
                        cur.push_str(&active_sgr);
                    }
                    if word_vis <= width {
                        cur.push_str(&word_raw);
                        cur_vis = word_vis;
                    } else {
                        push_hard_wrapped_word(
                            &word_raw,
                            width,
                            &active_sgr,
                            &mut cur,
                            &mut cur_vis,
                            &mut result,
                        );
                    }
                    has_pending_space = false;
                    active_sgr = sgr_after;
                } else {
                    let space_w = if has_pending_space { 1 } else { 0 };
                    if cur_vis + space_w + word_vis <= width {
                        if has_pending_space {
                            cur.push_str(&pending_space_sgr);
                            cur_vis += 1;
                        }
                        cur.push_str(&word_raw);
                        cur_vis += word_vis;
                        has_pending_space = false;
                        active_sgr = sgr_after;
                    } else {
                        if !active_sgr.is_empty() {
                            cur.push_str("\x1b[0m");
                        }
                        result.push(cur);
                        cur = String::new();
                        cur_vis = 0;
                        has_pending_space = false;
                        if !active_sgr.is_empty() {
                            cur.push_str(&active_sgr);
                        }
                        if word_vis <= width {
                            cur.push_str(&word_raw);
                            cur_vis = word_vis;
                        } else {
                            push_hard_wrapped_word(
                                &word_raw,
                                width,
                                &active_sgr,
                                &mut cur,
                                &mut cur_vis,
                                &mut result,
                            );
                        }
                        active_sgr = sgr_after;
                    }
                }
            }
        }
    }

    if !cur.is_empty() {
        if !active_sgr.is_empty() && !cur.ends_with("\x1b[0m") {
            cur.push_str("\x1b[0m");
        }
        result.push(cur);
    }
    if result.is_empty() {
        result.push(String::new());
    }
    result
}

fn wrap_with_hanging_indent(
    rendered_line: &str,
    cont_indent: &str,
    max_width: usize,
    out: &mut Vec<String>,
) {
    let indent_w = visible_width(cont_indent);
    if cont_indent.is_empty() || indent_w + 8 >= max_width {
        out.extend(wrap_ansi_line(rendered_line, max_width));
        return;
    }

    let first_wrapped = wrap_ansi_line(rendered_line, max_width);
    if first_wrapped.len() <= 1 {
        out.extend(first_wrapped);
        return;
    }

    // Re-wrap everything after the first line with `cont_indent` prepended.
    out.push(first_wrapped[0].clone());
    let rest_joined = first_wrapped[1..].join(" ");
    let cont_max = max_width.saturating_sub(indent_w).max(8);
    for seg in wrap_ansi_line(&rest_joined, cont_max) {
        out.push(format!("{cont_indent}{seg}"));
    }
}

fn parse_fence_open(trimmed: &str) -> Option<(char, usize, &str)> {
    let first = trimmed.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let len = trimmed.chars().take_while(|&c| c == first).count();
    if len < 3 {
        return None;
    }
    let rest = trimmed[len..].trim();
    // Backtick info strings cannot contain backticks in CommonMark
    if first == '`' && rest.contains('`') {
        return None;
    }
    let lang = rest.split_whitespace().next().unwrap_or("");
    Some((first, len, lang))
}

fn is_fence_close(trimmed: &str, fence_char: char, min_len: usize) -> bool {
    let len = trimmed.chars().take_while(|&c| c == fence_char).count();
    len >= min_len && trimmed[len..].trim().is_empty()
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() < 3 {
        return false;
    }
    let first = compact.chars().next().unwrap_or(' ');
    (first == '-' || first == '*' || first == '_') && compact.chars().all(|c| c == first)
}

fn parse_heading(trimmed: &str) -> Option<(usize, &str)> {
    let hashes = trimmed.chars().take_while(|&c| c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    if !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    Some((hashes, rest.trim()))
}

fn parse_unordered_item(raw: &str) -> Option<(usize, &str)> {
    let leading_spaces = raw.chars().take_while(|&c| c == ' ').count();
    let trimmed = &raw[leading_spaces..];
    let mut chars = trimmed.chars();
    let marker = chars.next()?;
    if marker != '+' && marker != '-' && marker != '*' {
        return None;
    }
    let rest = chars.as_str();
    if !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    Some((leading_spaces / 2, rest.trim_start()))
}

fn parse_ordered_item(raw: &str) -> Option<(usize, &str, &str)> {
    let leading_spaces = raw.chars().take_while(|&c| c == ' ').count();
    let trimmed = &raw[leading_spaces..];
    let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 || digits > 4 {
        return None;
    }
    let after_digits = &trimmed[digits..];
    let delim = after_digits.chars().next()?;
    if delim != '.' && delim != ')' {
        return None;
    }
    let rest = &after_digits[1..];
    if !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    let num_prefix = &trimmed[..digits + 1];
    Some((leading_spaces / 2, num_prefix, rest.trim_start()))
}

/// Render inline Markdown (`[label](url)`, `` `code` ``, `**bold**`, `*italic*`) while
/// stripping raw syntax markers and returning to `base_ansi` after styled spans.
fn render_inline(p: &Palette, text: &str, base_ansi: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len() + 32);
    let mut i = 0usize;

    while i < bytes.len() {
        // 1) Inline code: `...`
        if bytes[i] == b'`' {
            if let Some(rel_end) = text[i + 1..].find('`') {
                let code = &text[i + 1..i + 1 + rel_end];
                if p.enabled {
                    out.push_str("\x1b[0m\x1b[48;5;236;38;5;159m");
                    out.push_str(code);
                    out.push_str("\x1b[0m");
                    out.push_str(base_ansi);
                } else {
                    out.push_str(code);
                }
                i += 1 + rel_end + 1;
                continue;
            }
        }

        // 2) Link: [label](url)
        if bytes[i] == b'[' {
            if let Some(close_bracket) = text[i + 1..].find(']') {
                let after_bracket = i + 1 + close_bracket + 1;
                if bytes.get(after_bracket) == Some(&b'(') {
                    if let Some(close_paren) = text[after_bracket + 1..].find(')') {
                        let label = &text[i + 1..i + 1 + close_bracket];
                        let url = &text[after_bracket + 1..after_bracket + 1 + close_paren];
                        if p.enabled {
                            out.push_str("\x1b[0m\x1b[4;38;5;81m");
                            out.push_str(label);
                            out.push_str("\x1b[0m");
                            if !url.is_empty() && url != label {
                                out.push_str("\x1b[38;5;244m (");
                                out.push_str(url);
                                out.push_str(")\x1b[0m");
                            }
                            out.push_str(base_ansi);
                        } else if !url.is_empty() && url != label {
                            out.push_str(label);
                            out.push_str(" (");
                            out.push_str(url);
                            out.push(')');
                        } else {
                            out.push_str(label);
                        }
                        i = after_bracket + 1 + close_paren + 1;
                        continue;
                    }
                }
            }
        }

        // 3) Bold: **...** or __...__
        if (text[i..].starts_with("**") || text[i..].starts_with("__")) && i + 2 < text.len() {
            let marker = &text[i..i + 2];
            if let Some(rel_end) = text[i + 2..].find(marker) {
                let inner = &text[i + 2..i + 2 + rel_end];
                if !inner.is_empty() {
                    if p.enabled {
                        let inner_rendered = render_inline(p, inner, "\x1b[1;38;5;255m");
                        out.push_str("\x1b[0m\x1b[1;38;5;255m");
                        out.push_str(&inner_rendered);
                        out.push_str("\x1b[0m");
                        out.push_str(base_ansi);
                    } else {
                        out.push_str(&render_inline(p, inner, ""));
                    }
                    i += 2 + rel_end + 2;
                    continue;
                }
            }
        }

        // 4) Italic: *...* or _..._ (avoid splitting snake_case like Sl_no)
        if (bytes[i] == b'*' || bytes[i] == b'_') && i + 1 < text.len() {
            let marker = bytes[i] as char;
            let prev_is_word = i > 0
                && text[..i]
                    .chars()
                    .next_back()
                    .map(|c| c.is_alphanumeric())
                    .unwrap_or(false);
            let next_is_space = text[i + 1..]
                .chars()
                .next()
                .map(|c| c.is_whitespace())
                .unwrap_or(true);
            if !(marker == '_' && prev_is_word) && !next_is_space {
                if let Some(rel_end) = find_closing_single_marker(&text[i + 1..], marker) {
                    let inner = &text[i + 1..i + 1 + rel_end];
                    if !inner.is_empty() {
                        if p.enabled {
                            let inner_rendered = render_inline(p, inner, "\x1b[3;38;5;250m");
                            out.push_str("\x1b[0m\x1b[3;38;5;250m");
                            out.push_str(&inner_rendered);
                            out.push_str("\x1b[0m");
                            out.push_str(base_ansi);
                        } else {
                            out.push_str(&render_inline(p, inner, ""));
                        }
                        i += 1 + rel_end + 1;
                        continue;
                    }
                }
            }
        }

        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn find_closing_single_marker(slice: &str, marker: char) -> Option<usize> {
    let mut i = 0usize;
    let bytes = slice.as_bytes();
    while i < bytes.len() {
        if bytes[i] == marker as u8 {
            if marker == '_' {
                let next_is_word = slice[i + 1..]
                    .chars()
                    .next()
                    .map(|c| c.is_alphanumeric())
                    .unwrap_or(false);
                if next_is_word {
                    i += 1;
                    continue;
                }
            }
            let prev_is_space = i == 0
                || slice[..i]
                    .chars()
                    .next_back()
                    .map(|c| c.is_whitespace())
                    .unwrap_or(true);
            if !prev_is_space {
                return Some(i);
            }
        }
        let ch = slice[i..].chars().next()?;
        i += ch.len_utf8();
    }
    None
}

fn render_code_block(
    p: &Palette,
    lang: &str,
    code_lines: &[&str],
    max_width: usize,
    out: &mut Vec<String>,
) {
    let lang_label = if lang.is_empty() { "code" } else { lang };
    let inner_max = max_width.saturating_sub(6).max(12);
    let mut in_block_comment = false;
    let mut rendered_rows: Vec<(usize, String)> = Vec::new();
    let mut max_vis = lang_label.chars().count() + 4;

    for raw_line in code_lines {
        let (highlighted, next_comment) =
            highlight_code_line(p, lang_label, raw_line, in_block_comment);
        in_block_comment = next_comment;
        let seg_max = inner_max.saturating_sub(2).max(8);
        let wrapped = wrap_ansi_line(&highlighted, inner_max);
        for (idx, seg) in wrapped.into_iter().enumerate() {
            if idx == 0 {
                max_vis = max_vis.max(visible_width(&seg));
                rendered_rows.push((0, seg));
            } else {
                // Re-wrap continuation cleanly if needed for 2-space indent
                for sub in wrap_ansi_line(&seg, seg_max) {
                    max_vis = max_vis.max(2 + visible_width(&sub));
                    rendered_rows.push((2, sub));
                }
            }
        }
    }

    let content_w = max_vis.min(inner_max).max(lang_label.chars().count() + 4);
    let border_inner = content_w + 2;

    if p.enabled {
        let dash_fill = border_inner.saturating_sub(3 + lang_label.chars().count());
        out.push(format!(
            "  \x1b[38;5;240m╭─ \x1b[1;38;5;81m{lang_label}\x1b[0m \x1b[38;5;240m{}╮\x1b[0m",
            "─".repeat(dash_fill)
        ));
    } else {
        out.push(format!("  [{lang_label}]"));
    }

    for (cont_indent, seg) in rendered_rows {
        let seg_vis = visible_width(&seg);
        let pad = content_w.saturating_sub(cont_indent + seg_vis);
        let indent_str = if cont_indent > 0 { "  " } else { "" };
        if p.enabled {
            out.push(format!(
                "  \x1b[38;5;240m│\x1b[0m {indent_str}{seg}{} \x1b[38;5;240m│\x1b[0m",
                " ".repeat(pad)
            ));
        } else {
            out.push(format!("    {indent_str}{seg}"));
        }
    }

    if p.enabled {
        out.push(format!(
            "  \x1b[38;5;240m╰{}╯\x1b[0m",
            "─".repeat(border_inner)
        ));
    }
}

fn highlight_code_line(
    p: &Palette,
    lang: &str,
    line: &str,
    mut in_block_comment: bool,
) -> (String, bool) {
    if !p.enabled {
        return (line.to_string(), in_block_comment);
    }

    let lang_lc = lang.to_ascii_lowercase();
    let is_sql = matches!(lang_lc.as_str(), "sql" | "sqlite" | "postgres" | "mysql");
    let is_hash_comment = matches!(
        lang_lc.as_str(),
        "py" | "python" | "sh" | "bash" | "zsh" | "yaml" | "yml" | "toml" | "rb" | "ruby"
    );

    // Interactive shell prompt like `sqlite> .tables` or `$ cargo test`
    let trimmed = line.trim_start();
    if trimmed.starts_with("sqlite>") || trimmed.starts_with("mysql>") || trimmed.starts_with(">>>")
    {
        if let Some(gt) = line.find('>') {
            let prompt_part = &line[..=gt];
            let rest = &line[gt + 1..];
            let (rest_hl, next_c) = highlight_code_line(p, lang, rest, in_block_comment);
            return (
                format!("\x1b[38;5;44m{prompt_part}\x1b[0m{rest_hl}"),
                next_c,
            );
        }
    }

    let mut out = String::with_capacity(line.len() * 2);
    let bytes = line.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if in_block_comment {
            if let Some(end_rel) = line[i..].find("*/") {
                let chunk = &line[i..i + end_rel + 2];
                out.push_str("\x1b[3;38;5;244m");
                out.push_str(chunk);
                out.push_str("\x1b[0m");
                i += end_rel + 2;
                in_block_comment = false;
                continue;
            } else {
                out.push_str("\x1b[3;38;5;244m");
                out.push_str(&line[i..]);
                out.push_str("\x1b[0m");
                return (out, true);
            }
        }

        // Line comments: //, -- (SQL), # (Python/Bash/etc.)
        if line[i..].starts_with("//")
            || (is_sql && line[i..].starts_with("--"))
            || (is_hash_comment && bytes[i] == b'#')
        {
            out.push_str("\x1b[3;38;5;244m");
            out.push_str(&line[i..]);
            out.push_str("\x1b[0m");
            return (out, false);
        }

        // Block comment start: /*
        if line[i..].starts_with("/*") {
            if let Some(end_rel) = line[i + 2..].find("*/") {
                let chunk = &line[i..i + 2 + end_rel + 2];
                out.push_str("\x1b[3;38;5;244m");
                out.push_str(chunk);
                out.push_str("\x1b[0m");
                i += 2 + end_rel + 2;
                continue;
            } else {
                out.push_str("\x1b[3;38;5;244m");
                out.push_str(&line[i..]);
                out.push_str("\x1b[0m");
                return (out, true);
            }
        }

        // String / char / template literals: "...", '...', `...`
        if bytes[i] == b'"' || bytes[i] == b'\'' || bytes[i] == b'`' {
            let quote = bytes[i];
            let mut j = i + 1;
            while j < bytes.len() {
                if bytes[j] == b'\\' && j + 1 < bytes.len() {
                    j += 2;
                    continue;
                }
                if bytes[j] == quote {
                    j += 1;
                    break;
                }
                let ch = line[j..].chars().next().unwrap();
                j += ch.len_utf8();
            }
            out.push_str("\x1b[38;5;114m");
            out.push_str(&line[i..j]);
            out.push_str("\x1b[0m");
            i = j;
            continue;
        }

        // Numbers (starting at non-identifier boundary)
        if bytes[i].is_ascii_digit() {
            let mut j = i + 1;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'.' || bytes[j] == b'_')
            {
                j += 1;
            }
            out.push_str("\x1b[38;5;209m");
            out.push_str(&line[i..j]);
            out.push_str("\x1b[0m");
            i = j;
            continue;
        }

        // Identifiers & Keywords (plus dot-commands like `.tables` in SQLite)
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' || bytes[i] == b'$' {
            let mut j = i + 1;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_' || bytes[j] == b'$')
            {
                j += 1;
            }
            let ident = &line[i..j];
            let next_non_ws = line[j..].trim_start().as_bytes().first().copied();

            if is_keyword(ident, is_sql) {
                out.push_str("\x1b[1;38;5;176m");
                out.push_str(ident);
                out.push_str("\x1b[0m");
            } else if is_type_or_builtin(ident)
                || ident
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_uppercase())
                    .unwrap_or(false)
            {
                out.push_str("\x1b[38;5;81m");
                out.push_str(ident);
                out.push_str("\x1b[0m");
            } else if next_non_ws == Some(b'(') {
                out.push_str("\x1b[38;5;221m");
                out.push_str(ident);
                out.push_str("\x1b[0m");
            } else {
                out.push_str("\x1b[38;5;252m");
                out.push_str(ident);
                out.push_str("\x1b[0m");
            }
            i = j;
            continue;
        }

        // Punctuation / operators / whitespace
        let ch = line[i..].chars().next().unwrap();
        if ch.is_whitespace() {
            out.push(ch);
        } else {
            out.push_str("\x1b[38;5;248m");
            out.push(ch);
            out.push_str("\x1b[0m");
        }
        i += ch.len_utf8();
    }

    (out, in_block_comment)
}

fn is_keyword(ident: &str, is_sql: bool) -> bool {
    if is_sql {
        let up = ident.to_ascii_uppercase();
        if matches!(
            up.as_str(),
            "SELECT"
                | "FROM"
                | "WHERE"
                | "INSERT"
                | "INTO"
                | "VALUES"
                | "UPDATE"
                | "SET"
                | "DELETE"
                | "CREATE"
                | "TABLE"
                | "DROP"
                | "ALTER"
                | "JOIN"
                | "LEFT"
                | "RIGHT"
                | "INNER"
                | "OUTER"
                | "ON"
                | "GROUP"
                | "BY"
                | "ORDER"
                | "LIMIT"
                | "HAVING"
                | "AS"
                | "DISTINCT"
                | "SHOW"
                | "TABLES"
                | "DATABASES"
                | "PRAGMA"
                | "PRIMARY"
                | "KEY"
                | "NOT"
                | "NULL"
                | "AND"
                | "OR"
                | "ASC"
                | "DESC"
        ) {
            return true;
        }
    }

    matches!(
        ident,
        "public"
            | "private"
            | "protected"
            | "static"
            | "void"
            | "class"
            | "interface"
            | "enum"
            | "extends"
            | "implements"
            | "abstract"
            | "final"
            | "override"
            | "new"
            | "return"
            | "if"
            | "else"
            | "elif"
            | "for"
            | "while"
            | "do"
            | "loop"
            | "switch"
            | "case"
            | "default"
            | "break"
            | "continue"
            | "try"
            | "catch"
            | "finally"
            | "throw"
            | "throws"
            | "import"
            | "export"
            | "from"
            | "package"
            | "function"
            | "const"
            | "let"
            | "var"
            | "async"
            | "await"
            | "yield"
            | "typeof"
            | "instanceof"
            | "this"
            | "super"
            | "null"
            | "undefined"
            | "true"
            | "false"
            | "fn"
            | "pub"
            | "mod"
            | "use"
            | "struct"
            | "impl"
            | "trait"
            | "match"
            | "mut"
            | "ref"
            | "where"
            | "crate"
            | "def"
            | "lambda"
            | "pass"
            | "with"
            | "as"
            | "in"
            | "is"
            | "not"
            | "and"
            | "or"
            | "None"
            | "True"
            | "False"
            | "func"
            | "type"
            | "defer"
            | "go"
    )
}

fn is_type_or_builtin(ident: &str) -> bool {
    matches!(
        ident,
        "int"
            | "long"
            | "double"
            | "float"
            | "boolean"
            | "char"
            | "byte"
            | "short"
            | "usize"
            | "isize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "f32"
            | "f64"
            | "str"
            | "bool"
            | "self"
            | "Self"
            | "console"
            | "document"
            | "window"
            | "math"
            | "json"
            | "print"
            | "println"
            | "args"
    )
}

enum AnsiToken {
    Space(String, String),
    Word(String, usize, String),
}

fn tokenize_ansi_words(line: &str) -> Vec<AnsiToken> {
    let mut tokens = Vec::new();
    let mut active_sgr = String::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;

    let mut cur_word = String::new();
    let mut cur_word_vis = 0usize;

    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            let start = i;
            i += 2;
            while i < bytes.len() && !(bytes[i] >= 0x40 && bytes[i] <= 0x7e) {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
            let seq = &line[start..i];
            if seq == "\x1b[0m" || seq == "\x1b[m" {
                active_sgr.clear();
            } else if seq.ends_with('m') {
                active_sgr.push_str(seq);
            }
            cur_word.push_str(seq);
            continue;
        }

        let ch = line[i..].chars().next().unwrap();
        i += ch.len_utf8();

        if ch == ' ' || ch == '\t' {
            if !cur_word.is_empty() {
                tokens.push(AnsiToken::Word(
                    std::mem::take(&mut cur_word),
                    cur_word_vis,
                    active_sgr.clone(),
                ));
                cur_word_vis = 0;
            }
            tokens.push(AnsiToken::Space(ch.to_string(), active_sgr.clone()));
        } else {
            cur_word.push(ch);
            cur_word_vis += 1;
        }
    }

    if !cur_word.is_empty() {
        tokens.push(AnsiToken::Word(cur_word, cur_word_vis, active_sgr));
    }

    tokens
}

fn push_hard_wrapped_word(
    word_raw: &str,
    width: usize,
    _starting_sgr: &str,
    cur: &mut String,
    cur_vis: &mut usize,
    result: &mut Vec<String>,
) {
    let bytes = word_raw.as_bytes();
    let mut i = 0usize;
    let mut local_sgr = String::new();

    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            let start = i;
            i += 2;
            while i < bytes.len() && !(bytes[i] >= 0x40 && bytes[i] <= 0x7e) {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
            let seq = &word_raw[start..i];
            if seq == "\x1b[0m" || seq == "\x1b[m" {
                local_sgr.clear();
            } else if seq.ends_with('m') {
                local_sgr.push_str(seq);
            }
            cur.push_str(seq);
            continue;
        }

        let ch = word_raw[i..].chars().next().unwrap();
        i += ch.len_utf8();
        if *cur_vis >= width {
            if !local_sgr.is_empty() {
                cur.push_str("\x1b[0m");
            }
            result.push(std::mem::take(cur));
            *cur_vis = 0;
            if !local_sgr.is_empty() {
                cur.push_str(&local_sgr);
            }
        }
        cur.push(ch);
        *cur_vis += 1;
    }
}

fn visible_width(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    let mut vis = 0usize;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() && !(bytes[i] >= 0x40 && bytes[i] <= 0x7e) {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
            continue;
        }
        let ch = s[i..].chars().next().unwrap();
        i += ch.len_utf8();
        vis += 1;
    }
    vis
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip_ansi(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let bytes = s.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
                i += 2;
                while i < bytes.len() && !(bytes[i] >= 0x40 && bytes[i] <= 0x7e) {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
                continue;
            }
            let ch = s[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
        out
    }

    #[test]
    fn renders_headings_plus_bullets_links_and_inline_without_raw_markdown() {
        let p = Palette { enabled: true };
        let md = "\
### Overview
+ First **bold** item with `SHOW TABLES;` and *italic* text
+ Visit [terminOS docs](https://example.com) for details";
        let rendered = render_markdown(&p, md, 90);
        let plain = strip_ansi(&rendered);
        assert!(!plain.contains("###"), "heading hashes leaked: {plain}");
        assert!(!plain.contains("**"), "bold markers leaked: {plain}");
        assert!(!plain.contains('`'), "inline backticks leaked: {plain}");
        assert!(
            !plain.contains("[terminOS docs]("),
            "raw link syntax leaked: {plain}"
        );
        assert!(plain.contains("Overview"));
        assert!(plain.contains("• First bold item with SHOW TABLES; and italic text"));
        assert!(plain.contains("terminOS docs (https://example.com)"));
    }

    #[test]
    fn highlights_triple_tilde_javascript_and_java_public_static_void() {
        let p = Palette { enabled: true };
        let md = "\
~~~javascript
function greet(name) {
  const msg = \"hello\";
  return msg;
}
~~~

```java
public static void main(String[] args) {
  System.out.println(42);
}
```";
        let rendered = render_markdown(&p, md, 90);
        assert!(rendered.contains("javascript"));
        assert!(rendered.contains("java"));
        assert!(rendered.contains("\x1b[1;38;5;176mfunction\x1b[0m"));
        assert!(rendered.contains("\x1b[1;38;5;176mconst\x1b[0m"));
        assert!(rendered.contains("\x1b[1;38;5;176mpublic\x1b[0m"));
        assert!(rendered.contains("\x1b[1;38;5;176mstatic\x1b[0m"));
        assert!(rendered.contains("\x1b[1;38;5;176mvoid\x1b[0m"));
        assert!(rendered.contains("\x1b[38;5;114m\"hello\"\x1b[0m"));
        assert!(rendered.contains("\x1b[38;5;209m42\x1b[0m"));
        assert!(!strip_ansi(&rendered).contains("~~~"));
        assert!(!strip_ansi(&rendered).contains("```"));
        let plain = strip_ansi(&rendered);
        let box_lines: Vec<&str> = plain
            .lines()
            .filter(|l| l.contains('╭') || l.contains('│') || l.contains('╰'))
            .collect();
        assert!(box_lines.iter().any(|l| l.contains('╮')));
        assert!(box_lines.iter().any(|l| l.contains('╯')));
        for l in &box_lines {
            assert!(
                l.ends_with('╮') || l.ends_with('│') || l.ends_with('╯'),
                "code box not closed on right: {l}"
            );
        }
    }

    #[test]
    fn wraps_cleanly_on_word_boundaries_for_phone_width_screens() {
        let p = Palette { enabled: true };
        let md = "Once you run those two commands, any `SELECT` query you run after will show the column names nicely formatted at the top!";
        let lines = render_markdown_lines(&p, md, 40);
        assert!(lines.len() >= 3);
        for l in &lines {
            let vis = visible_width(l);
            assert!(vis <= 40, "line exceeded phone width 40 ({vis}): {l}");
            // Ensure words like "nicely" or "will" are not split mid-word
            let plain = strip_ansi(l);
            assert!(
                !plain.ends_with("wil") && !plain.ends_with("nic"),
                "mid-word split: {plain}"
            );
        }
    }

    #[test]
    fn plain_no_color_mode_emits_no_ansi_sequences() {
        let p = Palette { enabled: false };
        let md = "# Title\n+ Item `code` and **bold**\n~~~js\nconst x = 1;\n~~~";
        let rendered = render_markdown(&p, md, 60);
        assert!(!rendered.contains('\x1b'));
        assert!(rendered.contains("Title"));
        assert!(rendered.contains("• Item code and bold"));
        assert!(rendered.contains("[js]"));
    }
}
