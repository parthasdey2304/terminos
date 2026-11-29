---
name: post-change-ship
description: Post-change verification, graphify + archify generation, feature branch PR creation, squash-merge, and branch cleanup workflow for terminos.
---

# Post-Change Ship Workflow

Follow this checklist after making any change in `terminos`:

1. **Ensure you are on a feature branch** (create one with `git checkout -b <type>/<topic>` if on `main`).
2. **Verify locally**:
   - Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.
   - Run `bash -n install.sh uninstall.sh terminos` (and `shellcheck` if installed).
3. **Run Graphify & Archify**:
   - Run `graphify` on `.` (AST extraction + report + HTML visualization in `graphify-out/`).
   - Run `archify` (from `tt-a1i/archify`) or fallback to `graphify export callflow-html` / architecture export so `graphify-out/` stays up to date.
4. **Commit & Push**:
   - Stage changes (`git status`, `git add ...`), commit with a clear message, and push (`git push -u origin HEAD`).
5. **Open PR, Squash-Merge, and Delete Branch**:
   - `gh pr create --base main --fill`
   - `gh pr merge --squash --delete-branch`
   - `git checkout main && git pull --ff-only origin main && git branch -D <feature-branch>`
