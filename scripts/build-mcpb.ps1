<#
.SYNOPSIS
    Build the official 1-Click Claude Desktop Extension bundle (`dist\maqam-pulse-<version>.mcpb`).
#>
param(
    [string]$Version = "v0.8.0"
)
$ErrorActionPreference = "Stop"

$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$bin = Join-Path $root "target\release\zen-pulse-mcp.exe"
if (-not (Test-Path $bin)) {
    throw "Missing $bin — run 'cargo build --release -p zen-mcp' first."
}

$stage = Join-Path $root "dist\_mcpb_stage"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path (Join-Path $stage "server") | Out-Null

Copy-Item (Join-Path $root "packaging\mcpb\manifest.json") (Join-Path $stage "manifest.json") -Force
Copy-Item (Join-Path $root "assets\zen-pulse-icon.svg") (Join-Path $stage "icon.svg") -Force
Copy-Item $bin (Join-Path $stage "server\zen-pulse-mcp.exe") -Force

$zipTmp = Join-Path $root "dist\maqam-pulse-$Version.mcpb.zip"
$outMcpb = Join-Path $root "dist\maqam-pulse-$Version.mcpb"
if (Test-Path $zipTmp) { Remove-Item -Force $zipTmp }
if (Test-Path $outMcpb) { Remove-Item -Force $outMcpb }

Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zipTmp -CompressionLevel Optimal
Move-Item -Path $zipTmp -Destination $outMcpb -Force
Remove-Item -Recurse -Force $stage

$kb = [math]::Round((Get-Item $outMcpb).Length / 1KB, 1)
Write-Host "BUILT_MCPB=$outMcpb ($kb KB)"
