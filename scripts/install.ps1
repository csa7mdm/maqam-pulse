param(
    [switch]$Startup,
    [string]$InstallDir = "$env:LOCALAPPDATA\ZenPulse"
)
$ErrorActionPreference = "Stop"
$src = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not (Test-Path "$src\zen-pulse.exe")) {
    $src = Join-Path (Split-Path -Parent $src) "target\release"
}
$repoRoot = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)

New-Item -ItemType Directory -Force $InstallDir | Out-Null
Copy-Item "$src\zen-pulse.exe" "$InstallDir\zen-pulse.exe" -Force
if (Test-Path "$src\zen-pulse-mcp.exe") {
    Copy-Item "$src\zen-pulse-mcp.exe" "$InstallDir\zen-pulse-mcp.exe" -Force
}

$packsSrc = if (Test-Path "$src\packs") { "$src\packs" } else { "$repoRoot\packs" }
$studioSrc = if (Test-Path "$src\studio") { "$src\studio" } else { "$repoRoot\studio" }
if (Test-Path $packsSrc) { Copy-Item $packsSrc "$InstallDir\packs" -Recurse -Force }
if (Test-Path $studioSrc) { Copy-Item $studioSrc "$InstallDir\studio" -Recurse -Force }

# Start Menu shortcuts
$smDir = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Zen Pulse"
New-Item -ItemType Directory -Force $smDir | Out-Null
$ws = New-Object -ComObject WScript.Shell

$sc1 = $ws.CreateShortcut("$smDir\Zen Pulse.lnk")
$sc1.TargetPath = "$InstallDir\zen-pulse.exe"
$sc1.WorkingDirectory = $InstallDir
$sc1.Description = "Zen Pulse — Calm System Health & Focus Overlay"
$sc1.Save()

$sc2 = $ws.CreateShortcut("$smDir\Zen Pulse Studio.lnk")
$sc2.TargetPath = "$InstallDir\studio\index.html"
$sc2.WorkingDirectory = $InstallDir
$sc2.Description = "Zen Pulse Theme & Magnetic Charm Studio"
$sc2.Save()

# Add to user PATH (idempotent)
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$InstallDir", "User")
}

# Optional Run at Windows Startup
if ($Startup) {
    Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "ZenPulse" -Value "`"$InstallDir\zen-pulse.exe`""
}

Write-Output "Installed Zen Pulse cleanly to: $InstallDir"
Write-Output "Start Menu: Zen Pulse | Zen Pulse Studio"
Write-Output "MCP Binary: $InstallDir\zen-pulse-mcp.exe"
if ($Startup) { Write-Output "Auto-start on login: ENABLED" }
