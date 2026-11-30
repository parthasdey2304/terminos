<#
.SYNOPSIS
    Installs terminOS natively on Windows and optionally opens the GUI installer dialog.
#>
[CmdletBinding()]
param(
    [switch]$Silent,
    [string]$InstallDir = "$env:LOCALAPPDATA\Terminos\bin",
    [switch]$Autostart,
    [string]$ApiKey = ""
)

$ErrorActionPreference = "Stop"

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$setupExe = Join-Path $scriptDir "terminos-setup.exe"
$csPath = Join-Path $scriptDir "TerminosSetup.cs"

if (-not (Test-Path $setupExe)) {
    $csc = "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
    if (-not (Test-Path $csc)) {
        $csc = "$env:WINDIR\Microsoft.NET\Framework\v4.0.30319\csc.exe"
    }
    if (-not (Test-Path $csc)) {
        throw "Could not find .NET C# compiler (csc.exe) to build terminos-setup.exe."
    }
    Write-Host "Building terminOS GUI setup (terminos-setup.exe)..." -ForegroundColor Cyan
    & $csc /nologo /target:winexe /optimize+ /out:$setupExe `
        /r:System.Windows.Forms.dll /r:System.Drawing.dll $csPath
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to compile TerminosSetup.cs"
    }
}

$argList = @()
if ($Silent) {
    $argList += "/S"
    $argList += "/D=$InstallDir"
    if ($Autostart) { $argList += "--autostart" } else { $argList += "--no-autostart" }
    if (-not [string]::IsNullOrWhiteSpace($ApiKey)) { $argList += "--api-key=$ApiKey" }
}

if ($argList.Count -gt 0) {
    & $setupExe @argList
} else {
    Start-Process -FilePath $setupExe
}
