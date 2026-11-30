<#
.SYNOPSIS
    Uninstalls terminOS from Windows (binary, PATH, autostart, and uninstall registry entry).
#>
[CmdletBinding()]
param(
    [switch]$Silent,
    [string]$InstallDir = "$env:LOCALAPPDATA\Terminos\bin"
)

$ErrorActionPreference = "Stop"
$setupExe = Join-Path $InstallDir "terminos-setup.exe"
if (-not (Test-Path $setupExe)) {
    $setupExe = Join-Path (Split-Path -Parent $MyInvocation.MyCommand.Path) "terminos-setup.exe"
}

if (Test-Path $setupExe) {
    $args = @("--uninstall", "--dir=$InstallDir")
    if ($Silent) { $args += "/S" }
    & $setupExe @args
} else {
    Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "terminOS" -ErrorAction SilentlyContinue
    Remove-Item -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\terminOS" -Recurse -Force -ErrorAction SilentlyContinue
    foreach ($f in @("terminos.exe", "terminos-core.exe")) {
        $p = Join-Path $InstallDir $f
        if (Test-Path $p) { Remove-Item $p -Force }
    }
    Write-Host "terminOS uninstalled." -ForegroundColor Green
}
