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

# Gracefully close any running older instance before upgrading files
Stop-Process -Name "zen-pulse" -Force -ErrorAction SilentlyContinue
Stop-Process -Name "zen-pulse-mcp" -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

New-Item -ItemType Directory -Force $InstallDir | Out-Null
Copy-Item "$src\zen-pulse.exe" "$InstallDir\zen-pulse.exe" -Force
if (Test-Path "$src\zen-pulse-mcp.exe") {
    Copy-Item "$src\zen-pulse-mcp.exe" "$InstallDir\zen-pulse-mcp.exe" -Force
}

$packsSrc = if (Test-Path "$src\packs") { "$src\packs" } else { "$repoRoot\packs" }
$studioSrc = if (Test-Path "$src\studio") { "$src\studio" } else { "$repoRoot\studio" }
$assetsSrc = if (Test-Path "$src\assets") { "$src\assets" } else { "$repoRoot\assets" }
if (Test-Path $packsSrc) { Copy-Item $packsSrc "$InstallDir\packs" -Recurse -Force }
if (Test-Path $studioSrc) { Copy-Item $studioSrc "$InstallDir\studio" -Recurse -Force }
if (Test-Path $assetsSrc) { Copy-Item $assetsSrc "$InstallDir\assets" -Recurse -Force }

# Start Menu + Desktop shortcuts with official Maqam Zen Pulse icon
$ico = "$InstallDir\assets\zen-pulse.ico"
$smDir = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Zen Pulse"
New-Item -ItemType Directory -Force $smDir | Out-Null
$ws = New-Object -ComObject WScript.Shell

$sc1 = $ws.CreateShortcut("$smDir\Zen Pulse.lnk")
$sc1.TargetPath = "$InstallDir\zen-pulse.exe"
$sc1.WorkingDirectory = $InstallDir
if (Test-Path $ico) { $sc1.IconLocation = $ico }
$sc1.Description = "Zen Pulse by Maqam — Calm System Health & Focus Overlay"
$sc1.Save()

$sc2 = $ws.CreateShortcut("$smDir\Zen Pulse Studio.lnk")
$sc2.TargetPath = "$InstallDir\studio\index.html"
$sc2.WorkingDirectory = $InstallDir
if (Test-Path $ico) { $sc2.IconLocation = $ico }
$sc2.Description = "Zen Pulse Theme & Magnetic Charm Studio"
$sc2.Save()

$deskPath = [Environment]::GetFolderPath("Desktop")
if ($deskPath) {
    $scDesk = $ws.CreateShortcut("$deskPath\Zen Pulse.lnk")
    $scDesk.TargetPath = "$InstallDir\zen-pulse.exe"
    $scDesk.WorkingDirectory = $InstallDir
    if (Test-Path $ico) { $scDesk.IconLocation = $ico }
    $scDesk.Description = "Zen Pulse by Maqam"
    $scDesk.Save()
}

# Add to user PATH (idempotent)
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$InstallDir", "User")
}

# Optional Run at Windows Startup
if ($Startup) {
    Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "ZenPulse" -Value "`"$InstallDir\zen-pulse.exe`""
}

Write-Output "=============================================="
Write-Output "  Zen Pulse installed cleanly to: $InstallDir"
Write-Output "=============================================="
Write-Output "Start Menu: Zen Pulse | Zen Pulse Studio"
Write-Output "System Tray: Right-click the tray icon anytime for Menu, Studio & Exit."
if ($Startup) { Write-Output "Auto-start on login: ENABLED" }
Write-Output ""
Write-Output "=== AI & MCP READY (Claude / Antigravity / Cursor / ChatGPT) ==="
Write-Output "MCP Binary: $InstallDir\zen-pulse-mcp.exe"
$clients = @()
if (Test-Path "$env:USERPROFILE\.claude") { $clients += "Claude Code/Desktop" }
if (Test-Path "$env:USERPROFILE\.gemini\antigravity") { $clients += "Antigravity" }
if (Test-Path "$env:USERPROFILE\.config\opencode") { $clients += "OpenCode" }
if (Test-Path "$env:USERPROFILE\.cursor") { $clients += "Cursor" }
if ($clients.Count -gt 0) {
    Write-Output "Detected AI clients on this PC: $($clients -join ', ')"
}
Write-Output "Opening Zen Pulse Studio & MCP Connect Guide..."
Start-Process "$InstallDir\studio\index.html"
Start-Process "$InstallDir\zen-pulse.exe"
