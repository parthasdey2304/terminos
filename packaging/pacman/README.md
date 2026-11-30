# Pacman / Arch Linux Packaging (`sudo pacman -S terminos`)

## Install via Custom Arch Repository

```bash
curl -fsSL https://raw.githubusercontent.com/parthasdey2304/terminos/main/packaging/pacman/add-repo.sh | bash
```

Once `[terminos]` is configured in `/etc/pacman.conf`, run:

```bash
sudo pacman -S terminos
```

## Build Locally with `makepkg`

```bash
cd packaging/pacman
makepkg -si
```
