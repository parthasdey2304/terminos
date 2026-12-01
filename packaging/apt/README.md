# APT Packaging (`sudo apt install terminos -y`)

## Install via APT Repository (Users)

```bash
curl -fsSL https://raw.githubusercontent.com/parthasdey2304/terminos/main/packaging/apt/add-repo.sh | bash
sudo apt install terminos -y
```

Or manually (when GPG signing is enabled on GitHub Pages):

```bash
curl -fsSL https://parthasdey2304.github.io/terminos/apt/terminos.gpg.key | sudo gpg --dearmor -o /usr/share/keyrings/terminos.gpg
echo "deb [signed-by=/usr/share/keyrings/terminos.gpg] https://parthasdey2304.github.io/terminos/apt ./" | sudo tee /etc/apt/sources.list.d/terminos.list
sudo apt update && sudo apt install terminos -y
```

## Build `.deb` Locally with `cargo-deb`

```bash
cargo install cargo-deb
./packaging/apt/build-deb.sh
sudo apt install ./dist/terminos_*.deb -y
```

## Publishing Globally via GitHub Pages (Maintainer Setup)

No separate "APT account" is required — GitHub Pages serves the static APT repository (`Packages`, `Packages.gz`, `Release`, `Release.gpg`, `InRelease`, `terminos.gpg.key`, and `*.deb`).

1. **Enable GitHub Pages**: In your GitHub repo **Settings → Pages**, set **Source** to **Deploy from a branch** and select `gh-pages` (`/ (root)`).
2. **(Recommended) Add GPG Signing Secrets**:
   - Generate a key locally: `gpg --full-generate-key` (RSA 4096, e.g., `Terminos Repo`).
   - Export private key: `gpg --armor --export-secret-keys "Terminos Repo"` and save it as a GitHub Actions secret named `APT_GPG_PRIVATE_KEY` (and `APT_GPG_PASSPHRASE` if you set a passphrase).
3. **Tag a Release**:
   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```
   The `.github/workflows/release.yml` workflow builds the `.deb` with `cargo deb`, signs the APT index, and publishes everything to `gh-pages`.
