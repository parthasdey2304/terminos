# terminOS Project Rules

## Post-Change Shipping Workflow (Mandatory)

After completing any code, script, or documentation change in this repository:

1. **Verify before shipping**: Run the relevant tests and checks (`cargo test`, `cargo clippy`, `bash -n`, `shellcheck` if installed, and smoke checks in WSL2).
2. **Run Graphify & Archify**:
   - Build/update the repository knowledge graph using `graphify` (`graphify-out/`).
   - Generate the architecture / call-flow artifact using `archify` (or `graphify export callflow-html` if `archify` is unavailable).
3. **Update Documentation, GitHub Releases & GitHub Pages**:
   - Update `README.md` with any new features, shortcuts, or installation/update instructions.
   - Bump `Cargo.toml` when shipping a new release, push the `vX.Y.Z` tag, and verify the release workflow succeeds.
   - Write proper **release notes directly in the GitHub Release** (`gh release edit vX.Y.Z --notes ...`) — **do NOT commit a standalone release-notes / changelog file into the repository**.
   - Keep **GitHub Pages** (`pages-site/index.html` and `pages-site/releases.html`) up to date so the Home view reflects `README.md` and the Releases navbar page lists every release with its release notes.
4. **Branch, PR, Squash-Merge, and Delete Branch**:
   - Ensure changes are on a dedicated feature branch (never commit directly to `main`).
   - Commit and push the branch to `origin`.
   - Open a GitHub Pull Request targeting `main` with `gh pr create`.
   - Squash-merge the PR and delete the newly formed branch (`gh pr merge --squash --delete-branch`), then sync local `main` and remove the local feature branch.
5. Repeat this workflow after every subsequent change.
