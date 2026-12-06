param(
    [string]$Version = "v0.3.2"
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $root

cargo build --release --workspace
if ($LASTEXITCODE -ne 0) { throw "Release build failed" }

$dist = Join-Path $root "dist"
$portDir = Join-Path $dist "zen-pulse-$Version-windows-x64-portable"
$instDir = Join-Path $dist "zen-pulse-$Version-windows-x64-installer"
Remove-Item $portDir, $instDir -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $portDir, $instDir | Out-Null

# 1. Portable Edition
Copy-Item "target\release\zen-pulse.exe" "$portDir\" -Force
Copy-Item "target\release\zen-pulse-mcp.exe" "$portDir\" -Force
Copy-Item "packs" "$portDir\packs" -Recurse -Force
Copy-Item "studio" "$portDir\studio" -Recurse -Force
Copy-Item "assets" "$portDir\assets" -Recurse -Force
Copy-Item "LICENSE" "$portDir\LICENSE" -Force
[IO.File]::WriteAllText("$portDir\README-PORTABLE.txt", @"
Zen Pulse $Version (Portable Edition — Zero Install, Zero Electron)

1. Double-click zen-pulse.exe to launch.
2. Drag anywhere on screen. Right-click for Menu, Themes, Personas, Studio, and Exit.
3. Open studio\index.html in any browser to design & export custom themes.
4. AI Plug (Claude / Antigravity / Cursor / OpenCode): point MCP to zen-pulse-mcp.exe.
"@)

$portZip = Join-Path $dist "zen-pulse-$Version-windows-x64-portable.zip"
Remove-Item $portZip -Force -ErrorAction SilentlyContinue
Compress-Archive -Path "$portDir\*" -DestinationPath $portZip -CompressionLevel Optimal

# 2. Installer Edition
Copy-Item "$portDir\*" "$instDir\" -Recurse -Force
Copy-Item "scripts\install.ps1" "$instDir\install.ps1" -Force
Copy-Item "scripts\uninstall.ps1" "$instDir\uninstall.ps1" -Force
[IO.File]::WriteAllText("$instDir\INSTALL.cmd", "@echo off`r`npwsh -NoProfile -ExecutionPolicy Bypass -File `"%~dp0install.ps1`" -Startup`r`npause`r`n")
[IO.File]::WriteAllText("$instDir\UNINSTALL.cmd", "@echo off`r`npwsh -NoProfile -ExecutionPolicy Bypass -File `"%~dp0uninstall.ps1`"`r`npause`r`n")

$instZip = Join-Path $dist "zen-pulse-$Version-windows-x64-installer.zip"
Remove-Item $instZip -Force -ErrorAction SilentlyContinue
Compress-Archive -Path "$instDir\*" -DestinationPath $instZip -CompressionLevel Optimal

Get-ChildItem "$dist\*.zip" | Select-Object Name, @{N='SizeKB';E={[Math]::Round($_.Length/1KB,1)}} | Format-Table -AutoSize
