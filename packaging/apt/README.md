# APT Packaging (`sudo apt install terminos -y`)

## Install via APT Repository

```bash
curl -fsSL https://raw.githubusercontent.com/parthasdey2304/terminos/main/packaging/apt/add-repo.sh | bash
sudo apt install terminos -y
```

## Install Local `.deb` Package

Build the `.deb` locally (requires Rust + `dpkg-deb`):

```bash
./packaging/apt/build-deb.sh
sudo apt install ./dist/terminos_*_amd64.deb -y
```
