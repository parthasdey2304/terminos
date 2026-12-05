use crate::hooks::contains_real_secret_literal;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Critical,
    High,
    Medium,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Severity::Critical => "CRITICAL",
            Severity::High => "HIGH",
            Severity::Medium => "MEDIUM",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditFinding {
    pub severity: Severity,
    pub rule: &'static str,
    pub location: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct AuditReport {
    pub files_scanned: usize,
    pub findings: Vec<AuditFinding>,
}

impl AuditReport {
    pub fn passed(&self) -> bool {
        !self
            .findings
            .iter()
            .any(|f| matches!(f.severity, Severity::Critical | Severity::High))
    }

    pub fn format_lines(&self, title: &str) -> Vec<String> {
        let mut out = vec![format!(
            "{title}: scanned {} file(s), {} finding(s)",
            self.files_scanned,
            self.findings.len()
        )];
        if self.findings.is_empty() {
            out.push("  [PASS] Zero critical/high/medium issues detected.".to_string());
            return out;
        }
        for f in self.findings.iter().take(40) {
            out.push(format!(
                "  [{}] {} ({}) — {}",
                f.severity.label(),
                f.location,
                f.rule,
                f.message
            ));
        }
        if self.findings.len() > 40 {
            out.push(format!(
                "  ... and {} additional finding(s).",
                self.findings.len() - 40
            ));
        }
        out
    }
}

fn should_skip_audit_dir(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | "target"
            | "node_modules"
            | ".next"
            | "dist"
            | "build"
            | "__pycache__"
            | "graphify-out"
    )
}

fn is_source_ext(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "sql" | "sh" | "ps1" | "env")
    )
}

fn collect_audit_files(dir: &Path, out: &mut Vec<PathBuf>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if out.len() >= limit {
            break;
        }
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if p.is_dir() {
            if !should_skip_audit_dir(name) {
                collect_audit_files(&p, out, limit);
            }
        } else if name.starts_with(".env") || is_source_ext(&p) {
            out.push(p);
        }
    }
}

pub fn run_zero_skip_security_scan(cwd: &Path) -> AuditReport {
    let mut report = AuditReport::default();

    // Check .gitignore coverage for .env files if .env exists
    let env_file = cwd.join(".env");
    if env_file.is_file() {
        let gi = fs::read_to_string(cwd.join(".gitignore")).unwrap_or_default();
        if !gi
            .lines()
            .any(|l| l.trim() == ".env" || l.trim() == ".env*")
        {
            report.findings.push(AuditFinding {
                severity: Severity::High,
                rule: "gitignore-env",
                location: ".env".to_string(),
                message: ".env exists but '.env' is missing from .gitignore".to_string(),
            });
        }
    }

    let mut files = Vec::new();
    collect_audit_files(cwd, &mut files, 1500);

    for file in files {
        let rel = file
            .strip_prefix(cwd)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| file.display().to_string());
        let Ok(bytes) = fs::read(&file) else {
            continue;
        };
        if bytes.iter().take(256).any(|&b| b == 0) {
            continue;
        }
        report.files_scanned += 1;
        let text = String::from_utf8_lossy(&bytes);
        let is_test_file = rel.contains("test") || rel.contains("spec");
        let mut in_rust_test_mod = false;

        for (idx, line) in text.lines().enumerate() {
            let ln = idx + 1;
            let trimmed = line.trim();
            if rel.ends_with(".rs") && trimmed.starts_with("#[cfg(test)]") {
                in_rust_test_mod = true;
                continue;
            }
            if is_test_file || in_rust_test_mod {
                continue;
            }
            if trimmed.starts_with("//") || trimmed.starts_with('#') {
                continue;
            }
            let is_detector_pattern =
                rel.ends_with("hooks.rs") && line.contains(".contains(\"-----BEGIN");
            if !is_detector_pattern && contains_real_secret_literal(line) {
                report.findings.push(AuditFinding {
                    severity: Severity::Critical,
                    rule: "hardcoded-secret",
                    location: format!("{rel}:{ln}"),
                    message: "Potential hardcoded API key or private key literal".to_string(),
                });
            }
            let lower = line.to_ascii_lowercase();
            if !is_test_file
                && (lower.contains("select ")
                    || lower.contains("delete from ")
                    || lower.contains("insert into "))
                && (line.contains("format!(") || line.contains("${") || line.contains("f\""))
                && !rel.ends_with("security_audit.rs")
            {
                report.findings.push(AuditFinding {
                    severity: Severity::High,
                    rule: "sql-interpolation",
                    location: format!("{rel}:{ln}"),
                    message: "Possible string-interpolated SQL query; use parameterized bindings"
                        .to_string(),
                });
            }
            if !is_test_file
                && (line.contains("dangerouslySetInnerHTML") || line.contains("eval("))
                && !rel.ends_with("security_audit.rs")
            {
                report.findings.push(AuditFinding {
                    severity: Severity::Medium,
                    rule: "unsafe-eval-or-html",
                    location: format!("{rel}:{ln}"),
                    message: "Usage of eval() or dangerouslySetInnerHTML; verify sanitization"
                        .to_string(),
                });
            }
        }
    }

    report
}

pub fn run_accessibility_audit(cwd: &Path) -> AuditReport {
    let mut report = AuditReport::default();
    let mut files = Vec::new();
    collect_audit_files(cwd, &mut files, 1500);

    for file in files {
        let rel = file
            .strip_prefix(cwd)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| file.display().to_string());
        if !(rel.ends_with(".tsx") || rel.ends_with(".jsx") || rel.ends_with(".rs")) {
            continue;
        }
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        report.files_scanned += 1;
        let is_test = rel.contains("test") || rel.ends_with("security_audit.rs");
        if is_test {
            continue;
        }

        for (idx, line) in text.lines().enumerate() {
            let ln = idx + 1;
            if (rel.ends_with(".tsx") || rel.ends_with(".jsx"))
                && line.contains("<div")
                && line.contains("onClick")
                && !line.contains("role=")
            {
                report.findings.push(AuditFinding {
                    severity: Severity::High,
                    rule: "wcag-div-button",
                    location: format!("{rel}:{ln}"),
                    message: "Clickable <div> without semantic role/button element (WCAG 4.1.2)"
                        .to_string(),
                });
            }
            if (rel.ends_with(".tsx") || rel.ends_with(".jsx"))
                && line.contains("<img")
                && !line.contains("alt=")
            {
                report.findings.push(AuditFinding {
                    severity: Severity::High,
                    rule: "wcag-img-alt",
                    location: format!("{rel}:{ln}"),
                    message: "<img> element missing alt attribute (WCAG 1.1.1)".to_string(),
                });
            }
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn security_scan_flags_hardcoded_secret_and_sql_interpolation() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("terminos_sec_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("app.rs"),
            "let k = \"AIzaSyAbCdEfGhIjKlMnOpQrStUvWxYz1234\";\nlet q = format!(\"SELECT * FROM users WHERE id = {}\", uid);\n",
        )
        .unwrap();

        let rep = run_zero_skip_security_scan(&dir);
        assert!(!rep.passed());
        assert!(rep.findings.iter().any(|f| f.rule == "hardcoded-secret"));
        assert!(rep.findings.iter().any(|f| f.rule == "sql-interpolation"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a11y_audit_flags_div_onclick_and_missing_alt() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("terminos_a11y_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("Button.tsx"),
            "<div onClick={go}>Go</div>\n<img src=\"x.png\" />\n",
        )
        .unwrap();

        let rep = run_accessibility_audit(&dir);
        assert!(!rep.passed());
        assert!(rep.findings.iter().any(|f| f.rule == "wcag-div-button"));
        assert!(rep.findings.iter().any(|f| f.rule == "wcag-img-alt"));

        let _ = fs::remove_dir_all(&dir);
    }
}
