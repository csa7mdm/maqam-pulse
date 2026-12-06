param(
    [string]$InstallDir = "$env:LOCALAPPDATA\ZenPulse"
)
$ErrorActionPreference = "SilentlyContinue"
Stop-Process -Name "zen-pulse" -Force -ErrorAction SilentlyContinue
Stop-Process -Name "zen-pulse-mcp" -Force -ErrorAction SilentlyContinue

Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "ZenPulse" -ErrorAction SilentlyContinue
Remove-Item "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Zen Pulse" -Recurse -Force -ErrorAction SilentlyContinue
$deskLnk = Join-Path ([Environment]::GetFolderPath("Desktop")) "Zen Pulse.lnk"
Remove-Item $deskLnk -Force -ErrorAction SilentlyContinue

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath) {
    $cleaned = ($userPath -split ';' | Where-Object { $_ -and $_ -ne $InstallDir }) -join ';'
    [Environment]::SetEnvironmentVariable("Path", $cleaned, "User")
}

Remove-Item $InstallDir -Recurse -Force -ErrorAction SilentlyContinue
Write-Output "Zen Pulse uninstalled cleanly from $InstallDir."
