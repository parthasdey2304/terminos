# WinGet Packaging (`winget install terminos`)

## Install Once Published to `winget-pkgs`

```powershell
winget install terminos
```

Or install using the full package identifier:

```powershell
winget install Parthasdey.Terminos
```

## Validate & Test Manifest Locally

```powershell
winget validate --manifest packaging\winget
```

Before submitting a PR to [`microsoft/winget-pkgs`](https://github.com/microsoft/winget-pkgs), replace `InstallerSha256` in `Parthasdey.Terminos.installer.yaml` with the SHA-256 hash produced by the GitHub Release workflow (`terminos-setup-x64.exe`).
