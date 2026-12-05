use crate::executor;
use crate::memory::MemoryStore;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EvalJudge {
    Command { command: String },
    Grep { pattern: String, file: String },
    FileExists { path: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalSuite {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_trials")]
    pub trials: usize,
    #[serde(default)]
    pub judges: Vec<EvalJudge>,
}

fn default_trials() -> usize {
    3
}

#[derive(Debug, Clone)]
pub struct EvalReport {
    pub suite_name: String,
    pub trials: usize,
    pub passed_trials: usize,
    pub pass_at_1: f64,
    pub pass_at_k: f64,
    pub pass_pow_k: f64,
    pub avg_ms: i64,
    pub details: Vec<String>,
}

#[allow(dead_code)]
pub fn evals_dir(cwd: &Path) -> PathBuf {
    let dot = cwd.join(".terminos").join("evals");
    if dot.is_dir() {
        dot
    } else {
        cwd.join("evals")
    }
}

pub fn scaffold_eval_suite(cwd: &Path, name: &str) -> Result<PathBuf, String> {
    let clean: String = name
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let suite_name = if clean.is_empty() {
        "baseline".to_string()
    } else {
        clean
    };
    let dir = cwd.join(".terminos").join("evals");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating evals dir: {e}"))?;
    let path = dir.join(format!("{suite_name}.json"));
    let default_cmd = if cwd.join("Cargo.toml").is_file() {
        "cargo test --bin terminos-core --quiet"
    } else {
        "echo ok"
    };
    let existing_target = if cwd.join("Cargo.toml").is_file() {
        "Cargo.toml".to_string()
    } else if cwd.join("README.md").is_file() {
        "README.md".to_string()
    } else {
        fs::read_dir(cwd)
            .ok()
            .and_then(|rd| {
                rd.flatten()
                    .find(|e| e.path().is_file())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| ".".to_string())
    };
    let suite = EvalSuite {
        name: suite_name,
        description: "Deterministic capability & regression eval suite".to_string(),
        trials: 3,
        judges: vec![
            EvalJudge::FileExists {
                path: existing_target,
            },
            EvalJudge::Command {
                command: default_cmd.to_string(),
            },
        ],
    };
    let json =
        serde_json::to_string_pretty(&suite).map_err(|e| format!("Serialization failed: {e}"))?;
    fs::write(&path, format!("{json}\n")).map_err(|e| format!("Write failed: {e}"))?;
    Ok(path)
}

pub fn load_eval_suite(cwd: &Path, name: &str) -> Result<EvalSuite, String> {
    let candidates = [
        cwd.join(".terminos")
            .join("evals")
            .join(format!("{name}.json")),
        cwd.join("evals").join(format!("{name}.json")),
        PathBuf::from(name),
    ];
    for p in candidates {
        if p.is_file() {
            let raw = fs::read_to_string(&p)
                .map_err(|e| format!("Failed reading {}: {e}", p.display()))?;
            return serde_json::from_str::<EvalSuite>(&raw)
                .map_err(|e| format!("Invalid eval JSON in {}: {e}", p.display()));
        }
    }
    Err(format!(
        "Eval suite '{name}' not found. Run `/eval init {name}` to scaffold one."
    ))
}

pub fn run_eval_suite(
    suite: &EvalSuite,
    model_id: &str,
    cwd: &Path,
    store: &mut MemoryStore,
) -> EvalReport {
    let trials = suite.trials.max(1);
    let mut trial_results = Vec::with_capacity(trials);
    let mut total_ms: i64 = 0;
    let mut details = Vec::new();

    for t in 0..trials {
        let start = Instant::now();
        let mut all_ok = true;
        for judge in &suite.judges {
            match evaluate_judge(judge, cwd) {
                Ok(()) => {}
                Err(reason) => {
                    all_ok = false;
                    details.push(format!("  trial {}: FAIL — {reason}", t + 1));
                }
            }
        }
        if all_ok {
            details.push(format!("  trial {}: PASS", t + 1));
        }
        total_ms += start.elapsed().as_millis() as i64;
        trial_results.push(all_ok);
    }

    let passed_trials = trial_results.iter().filter(|&&b| b).count();
    let pass_at_1 = if trial_results.first().copied().unwrap_or(false) {
        1.0
    } else {
        0.0
    };
    let pass_at_k = if passed_trials > 0 { 1.0 } else { 0.0 };
    let pass_pow_k = if passed_trials == trials { 1.0 } else { 0.0 };
    let avg_ms = total_ms / (trials as i64);

    let _ = store.record_eval_run(
        &suite.name,
        model_id,
        trials,
        pass_at_1,
        pass_at_k,
        pass_pow_k,
        avg_ms,
        0,
    );

    EvalReport {
        suite_name: suite.name.clone(),
        trials,
        passed_trials,
        pass_at_1,
        pass_at_k,
        pass_pow_k,
        avg_ms,
        details,
    }
}

fn evaluate_judge(judge: &EvalJudge, cwd: &Path) -> Result<(), String> {
    match judge {
        EvalJudge::FileExists { path } => {
            if cwd.join(path).exists() {
                Ok(())
            } else {
                Err(format!("missing file '{path}'"))
            }
        }
        EvalJudge::Grep { pattern, file } => {
            let p = cwd.join(file);
            let raw = fs::read_to_string(&p).map_err(|e| format!("cannot read '{file}': {e}"))?;
            if raw.contains(pattern) {
                Ok(())
            } else {
                Err(format!("pattern '{pattern}' not found in '{file}'"))
            }
        }
        EvalJudge::Command { command } => {
            let res = executor::run_command(command, cwd)
                .map_err(|e| format!("command '{command}' failed to spawn: {e}"))?;
            if res.exit_code == 0 {
                Ok(())
            } else {
                Err(format!("command '{command}' exited {}", res.exit_code))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("terminos_eval_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("hello.rs"),
            "pub fn greet() -> &'static str { \"hi\" }\n",
        )
        .unwrap();

        let suite = EvalSuite {
            name: "greet-check".to_string(),
            description: "Check greet function".to_string(),
            trials: 3,
            judges: vec![
                EvalJudge::FileExists {
                    path: "hello.rs".to_string(),
                },
                EvalJudge::Grep {
                    pattern: "fn greet".to_string(),
                    file: "hello.rs".to_string(),
                },
            ],
        };

        let mut store = MemoryStore::open_in_memory().unwrap();
        let rep = run_eval_suite(&suite, "gemini-3.5-flash-lite", &dir, &mut store);
        assert_eq!(rep.passed_trials, 3);
        assert_eq!(rep.pass_at_1, 1.0);
        assert_eq!(rep.pass_at_k, 1.0);
        assert_eq!(rep.pass_pow_k, 1.0);
        assert_eq!(store.list_recent_eval_runs(5).len(), 1);

        let _ = fs::remove_dir_all(&dir);
    }
}
