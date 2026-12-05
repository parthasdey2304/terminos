use crate::config::{config_dir, ensure_private_dir, home_dir};
use crate::memory::{EccCounts, EccItemRow, MemoryStore};
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

const MAX_FRONTMATTER_LINES: usize = 50;
const MAX_PROGRESSIVE_CHARS: usize = 1600;
const MAX_LOADED_BODY_CHARS: usize = 8192;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrontmatterMeta {
    pub name: String,
    pub description: String,
    pub trigger: String,
    pub globs: String,
}

pub fn terminos_plugins_dir() -> PathBuf {
    config_dir().join("plugins")
}

pub fn terminos_custom_dir(kind: &str) -> PathBuf {
    let sub = match kind {
        "skill" => "skills",
        "rule" => "rules",
        "agent" => "agents",
        "workflow" => "workflows",
        _ => "misc",
    };
    config_dir().join(sub)
}

pub fn parse_frontmatter_header(path: &Path, fallback_name: &str) -> FrontmatterMeta {
    let mut meta = FrontmatterMeta {
        name: fallback_name.to_string(),
        description: String::new(),
        trigger: "on_demand".to_string(),
        globs: String::new(),
    };
    let Ok(file) = File::open(path) else {
        return meta;
    };
    let reader = BufReader::new(file);
    let mut lines_iter = reader.lines().take(MAX_FRONTMATTER_LINES).flatten();
    let Some(first) = lines_iter.next() else {
        return meta;
    };

    if first.trim() == "---" {
        let mut current_key: Option<String> = None;
        for line in lines_iter {
            let trimmed = line.trim();
            if trimmed == "---" {
                break;
            }
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some(key) = current_key.as_ref() {
                if (line.starts_with(' ') || line.starts_with('\t')) && key == "description" {
                    if !meta.description.is_empty() {
                        meta.description.push(' ');
                    }
                    meta.description.push_str(trimmed);
                    continue;
                }
            }
            if let Some((k, v)) = trimmed.split_once(':') {
                let key = k.trim().to_ascii_lowercase();
                let val = v.trim().trim_matches('"').trim_matches('\'').trim();
                current_key = Some(key.clone());
                match key.as_str() {
                    "name" if !val.is_empty() => meta.name = val.to_string(),
                    "description" if val != ">-" && val != "|" && !val.is_empty() => {
                        meta.description = val.to_string();
                    }
                    "trigger" if !val.is_empty() => meta.trigger = val.to_string(),
                    "alwaysapply" if val.eq_ignore_ascii_case("true") => {
                        meta.trigger = "always_on".to_string();
                    }
                    "globs" if !val.is_empty() => meta.globs = val.to_string(),
                    _ => {}
                }
            }
        }
    } else {
        let mut fallback_desc = String::new();
        if !first.trim().is_empty() && !first.trim().starts_with('#') {
            fallback_desc = first.trim().to_string();
        } else {
            for line in lines_iter {
                let t = line.trim();
                if !t.is_empty() && !t.starts_with('#') {
                    fallback_desc = t.to_string();
                    break;
                }
            }
        }
        meta.description = fallback_desc.chars().take(180).collect();
    }

    if meta.description.len() > 220 {
        meta.description = meta.description.chars().take(217).collect::<String>() + "...";
    }
    meta
}

fn file_mtime_secs(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn sync_ecc_index(store: &mut MemoryStore, cwd: &Path) -> EccCounts {
    let home = home_dir();

    // 1. Project-local instruction files
    for fname in ["AGENTS.md", "CLAUDE.md", "GEMINI.md"] {
        let p = cwd.join(fname);
        if p.is_file() {
            index_single_file(store, "rule", &p, "project", "workspace", Some("always_on"));
        }
    }

    // 2. Project-local directories (.agents, .claude, .gemini, .terminos)
    for dir_name in [".agents", ".claude", ".gemini", ".terminos"] {
        let root = cwd.join(dir_name);
        if root.is_dir() {
            index_root_dir(store, &root, "project", dir_name);
        }
    }

    // 3. TerminOS native user config & plugins
    let term_cfg = config_dir();
    if term_cfg.is_dir() {
        index_root_dir(store, &term_cfg, "terminos", "terminos");
    }
    let term_plugins = terminos_plugins_dir();
    if term_plugins.is_dir() {
        index_plugins_dir(store, &term_plugins, "terminos");
    }

    // 4. Global Antigravity / Gemini / Claude ECC installations
    let gemini_cfg = home.join(".gemini").join("config");
    let gemini_plugins = gemini_cfg.join("plugins");
    if gemini_plugins.is_dir() {
        index_plugins_dir(store, &gemini_plugins, "global");
    }
    let gemini_workflows = gemini_cfg.join("workflows");
    if gemini_workflows.is_dir() {
        index_kind_dir(
            store,
            "workflow",
            &gemini_workflows,
            "global",
            "antigravity",
        );
    }
    let claude_dir = home.join(".claude");
    if claude_dir.is_dir() {
        index_root_dir(store, &claude_dir, "global", "claude");
    }

    store.ecc_counts()
}

fn index_plugins_dir(store: &mut MemoryStore, plugins_dir: &Path, scope: &str) {
    let Ok(entries) = fs::read_dir(plugins_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let plugin_name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("plugin")
            .to_string();
        let enabled = !p.join(".disabled").exists();
        let _ = store.upsert_ecc_plugin(&plugin_name, &p.display().to_string(), "", enabled);
        index_root_dir(store, &p, scope, &plugin_name);
    }
}

fn index_root_dir(store: &mut MemoryStore, root: &Path, scope: &str, plugin_name: &str) {
    index_kind_dir(store, "skill", &root.join("skills"), scope, plugin_name);
    index_kind_dir(store, "rule", &root.join("rules"), scope, plugin_name);
    index_kind_dir(store, "agent", &root.join("agents"), scope, plugin_name);
    index_kind_dir(
        store,
        "workflow",
        &root.join("workflows"),
        scope,
        plugin_name,
    );
    index_kind_dir(
        store,
        "workflow",
        &root.join("commands"),
        scope,
        plugin_name,
    );
}

fn index_kind_dir(store: &mut MemoryStore, kind: &str, dir: &Path, scope: &str, plugin_name: &str) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if kind == "skill" {
                let skill_md = p.join("SKILL.md");
                if skill_md.is_file() {
                    index_single_file(store, kind, &skill_md, scope, plugin_name, None);
                }
            } else {
                index_kind_dir(store, kind, &p, scope, plugin_name);
            }
        } else if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("md") {
            index_single_file(store, kind, &p, scope, plugin_name, None);
        }
    }
}

fn index_single_file(
    store: &mut MemoryStore,
    kind: &str,
    path: &Path,
    scope: &str,
    plugin_name: &str,
    override_trigger: Option<&str>,
) {
    let fallback_name = if path.file_name().and_then(|s| s.to_str()) == Some("SKILL.md") {
        path.parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("skill")
    } else {
        path.file_stem().and_then(|s| s.to_str()).unwrap_or("item")
    };
    let meta = parse_frontmatter_header(path, fallback_name);
    let trigger = override_trigger.unwrap_or(&meta.trigger).to_string();
    let _ = store.upsert_ecc_item(&EccItemRow {
        kind: kind.to_string(),
        name: meta.name,
        description: meta.description,
        trigger_type: trigger,
        globs: meta.globs,
        source_scope: scope.to_string(),
        plugin_name: plugin_name.to_string(),
        file_path: path.display().to_string(),
        mtime: file_mtime_secs(path),
        enabled: true,
    });
}

pub fn load_ecc_item_body(store: &MemoryStore, kind: &str, name: &str) -> Result<String, String> {
    let row = store
        .get_ecc_item(kind, name)
        .ok_or_else(|| format!("ECC {kind} '{name}' not found or disabled."))?;
    let raw = fs::read_to_string(&row.file_path)
        .map_err(|e| format!("Failed to read {}: {e}", row.file_path))?;
    let count = raw.chars().count();
    if count <= MAX_LOADED_BODY_CHARS {
        Ok(raw)
    } else {
        let head: String = raw.chars().take(MAX_LOADED_BODY_CHARS - 32).collect();
        Ok(format!("{head}\n...[truncated for RAM]"))
    }
}

pub fn build_progressive_ecc_context(store: &MemoryStore, prompt: &str) -> String {
    let mut out = String::new();
    let keywords: Vec<String> = prompt
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
        .map(|w| w.trim().to_ascii_lowercase())
        .filter(|w| w.len() >= 3)
        .take(5)
        .collect();

    // Always-on project rules (metadata + short summary)
    let rules = store.list_ecc_items(Some("rule"), 40);
    let mut added_rules = 0usize;
    for r in rules {
        if (r.trigger_type == "always_on" || r.source_scope == "project") && r.enabled {
            out.push_str(&format!("- [rule:{}] {}\n", r.name, r.description));
            added_rules += 1;
            if added_rules >= 4 || out.len() >= MAX_PROGRESSIVE_CHARS / 2 {
                break;
            }
        }
    }

    // Relevant skills / agents / workflows by prompt keyword
    let mut seen = Vec::new();
    for kw in &keywords {
        for item in store.search_ecc_items(None, kw, 4) {
            if seen.iter().any(|s| s == &item.name) {
                continue;
            }
            seen.push(item.name.clone());
            let line = format!("- [{}:{}] {}\n", item.kind, item.name, item.description);
            if out.len() + line.len() > MAX_PROGRESSIVE_CHARS {
                break;
            }
            out.push_str(&line);
        }
    }

    if !out.is_empty() {
        out.push_str("Use `load_skill` to read the full instructions of any relevant skill/rule/workflow before following it.\n");
    }
    out
}

pub fn add_plugin_from_source(store: &mut MemoryStore, source: &str) -> Result<String, String> {
    let src = source.trim();
    if src.is_empty() {
        return Err("Provide a local directory path or Git repository URL.".to_string());
    }
    let plugins_dir = terminos_plugins_dir();
    ensure_private_dir(&plugins_dir).map_err(|e| format!("Cannot create plugins dir: {e}"))?;

    let derived_name = Path::new(src.trim_end_matches('/').trim_end_matches(".git"))
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("custom-plugin")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect::<String>();
    let dest = plugins_dir.join(&derived_name);

    let local = Path::new(src);
    if local.is_dir() {
        copy_dir_recursive(local, &dest).map_err(|e| format!("Failed copying plugin: {e}"))?;
    } else if src.starts_with("https://") || src.starts_with("git@") {
        if dest.exists() {
            return Err(format!(
                "Plugin '{}' already exists at {}",
                derived_name,
                dest.display()
            ));
        }
        let status = Command::new("git")
            .args(["clone", "--depth", "1", src])
            .arg(&dest)
            .status()
            .map_err(|e| format!("Failed to invoke git: {e}"))?;
        if !status.success() {
            return Err("git clone failed for plugin source.".to_string());
        }
    } else {
        return Err(format!(
            "Source '{src}' is neither an existing directory nor an https/git URL."
        ));
    }

    store
        .upsert_ecc_plugin(&derived_name, &dest.display().to_string(), src, true)
        .map_err(|e| format!("Failed indexing plugin: {e}"))?;
    index_root_dir(store, &dest, "terminos", &derived_name);
    Ok(format!(
        "Installed plugin '{}' into {} and indexed its components.",
        derived_name,
        dest.display()
    ))
}

pub fn add_custom_item(
    store: &mut MemoryStore,
    kind: &str,
    name: &str,
    source_path_opt: Option<&str>,
) -> Result<String, String> {
    let clean_name: String = name
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if clean_name.is_empty() {
        return Err("Item name cannot be empty.".to_string());
    }
    let dir = terminos_custom_dir(kind);
    ensure_private_dir(&dir).map_err(|e| format!("Failed creating directory: {e}"))?;

    let target_file = if kind == "skill" {
        let sub = dir.join(&clean_name);
        ensure_private_dir(&sub).map_err(|e| format!("Failed creating skill dir: {e}"))?;
        sub.join("SKILL.md")
    } else {
        dir.join(format!("{clean_name}.md"))
    };

    if let Some(src_str) = source_path_opt.filter(|s| !s.trim().is_empty()) {
        let src = Path::new(src_str.trim());
        if !src.is_file() {
            return Err(format!("Source file '{}' does not exist.", src.display()));
        }
        fs::copy(src, &target_file).map_err(|e| format!("Copy failed: {e}"))?;
    } else if !target_file.exists() {
        let template = format!(
            "---\nname: {clean_name}\ndescription: Custom terminOS {kind} for {clean_name}\n---\n\n# {clean_name}\n\nDescribe the instructions and verification steps here.\n"
        );
        fs::write(&target_file, template).map_err(|e| format!("Write failed: {e}"))?;
    }

    index_single_file(store, kind, &target_file, "terminos", "terminos", None);
    Ok(format!(
        "Added {kind} '{clean_name}' at {}",
        target_file.display()
    ))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".git" || name == "node_modules" || name == "target" {
            continue;
        }
        let target = dst.join(name);
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_yaml_frontmatter_and_indexes_project_ecc_without_full_body_load() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("terminos_ecc_{nanos}"));
        let skill_dir = root.join(".agents").join("skills").join("rust-low-ram");
        fs::create_dir_all(&skill_dir).unwrap();
        let skill_file = skill_dir.join("SKILL.md");
        fs::write(
            &skill_file,
            "---\nname: rust-low-ram\ndescription: Keep Rust binaries under 50 MB RAM\n---\n\n# Details\nBody content here.\n",
        )
        .unwrap();

        let rule_file = root.join("AGENTS.md");
        fs::write(
            &rule_file,
            "# Project Rules\nAlways run cargo test before commit.\n",
        )
        .unwrap();

        let mut store = MemoryStore::open_in_memory().unwrap();
        let counts = sync_ecc_index(&mut store, &root);
        assert!(counts.skills >= 1);
        assert!(counts.rules >= 1);

        let ctx = build_progressive_ecc_context(&store, "optimize rust binary RAM");
        assert!(ctx.contains("rust-low-ram"));
        assert!(ctx.contains("Keep Rust binaries under 50 MB RAM"));

        let body = load_ecc_item_body(&store, "skill", "rust-low-ram").unwrap();
        assert!(body.contains("Body content here."));

        let _ = fs::remove_dir_all(&root);
    }
}
