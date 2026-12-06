<#
.SYNOPSIS
    Connect Zen Pulse MCP 2.0 (`zen-pulse-mcp.exe`) to your local AI clients safely.
.DESCRIPTION
    Detects installed AI clients (Claude Desktop, Cursor, Antigravity, OpenCode) on Windows,
    resolves the local `zen-pulse-mcp.exe` binary, and either previews the exact JSON snippet
    (default dry-run) or safely merges `zen-pulse` into existing MCP configs with `-Apply`
    (creating a `.bak` backup first and writing UTF-8 without BOM).
.EXAMPLE
    pwsh -File scripts\connect-mcp.ps1
    pwsh -File scripts\connect-mcp.ps1 -Apply
    pwsh -File scripts\connect-mcp.ps1 -Apply -AllowActions
#>
param(
    [switch]$Apply,
    [switch]$AllowActions,
    [string]$BinaryPath = ""
)

$ErrorActionPreference = "Stop"

function Resolve-McpBinary {
    param([string]$Override)
    if ($Override -and (Test-Path $Override)) {
        return (Resolve-Path $Override).Path
    }
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA "Programs\ZenPulse\zen-pulse-mcp.exe"),
        (Join-Path $PSScriptRoot "..\target\release\zen-pulse-mcp.exe"),
        (Join-Path $PSScriptRoot "..\target\debug\zen-pulse-mcp.exe")
    )
    foreach ($c in $candidates) {
        if (Test-Path $c) { return (Resolve-Path $c).Path }
    }
    throw "Could not find zen-pulse-mcp.exe. Run 'cargo build --release' or install Zen Pulse first."
}

$mcpExe = Resolve-McpBinary -Override $BinaryPath
$mcpArgs = @()
if ($AllowActions) { $mcpArgs += "--allow-actions" }

Write-Host ""
Write-Host "Zen Pulse MCP Connector (v0.6.0)" -ForegroundColor Cyan
Write-Host "  Binary : $mcpExe"
Write-Host "  Mode   : $(if ($AllowActions) { 'Read + Guarded Actions (--allow-actions, dry_run=true default)' } else { 'Read-Only Diagnostics (default safe)' })"
Write-Host "  Action : $(if ($Apply) { 'APPLY (safe merge + .bak backup)' } else { 'DRY-RUN preview (pass -Apply to write)' })"
Write-Host ""

$targets = @(
    @{ Name = "Claude Desktop"; Path = (Join-Path $env:APPDATA "Claude\claude_desktop_config.json"); RootKey = "mcpServers" },
    @{ Name = "Cursor";         Path = (Join-Path $env:USERPROFILE ".cursor\mcp.json");              RootKey = "mcpServers" },
    @{ Name = "Antigravity";    Path = (Join-Path $env:USERPROFILE ".gemini\antigravity\mcp_config.json"); RootKey = "mcpServers" }
)

$entry = [ordered]@{
    command = $mcpExe
    args    = $mcpArgs
}

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)

foreach ($t in $targets) {
    $parent = Split-Path -Parent $t.Path
    $exists = Test-Path $t.Path
    $dirExists = Test-Path $parent

    if (-not $dirExists) {
        Write-Host "  [SKIP] $($t.Name) — not detected ($parent)" -ForegroundColor DarkGray
        continue
    }

    if (-not $Apply) {
        $status = if ($exists) { "FOUND (ready to merge)" } else { "DIR FOUND (will create)" }
        Write-Host "  [PLAN] $($t.Name) — $status -> $($t.Path)" -ForegroundColor Yellow
        continue
    }

    $obj = [ordered]@{}
    if ($exists) {
        Copy-Item -Path $t.Path -Destination "$($t.Path).bak" -Force
        $raw = [System.IO.File]::ReadAllText($t.Path, $utf8NoBom)
        if ($raw.Trim().Length -gt 0) {
            $parsed = $raw | ConvertFrom-Json
            foreach ($p in $parsed.PSObject.Properties) {
                $obj[$p.Name] = $p.Value
            }
        }
    }

    $servers = [ordered]@{}
    if ($obj.Contains($t.RootKey) -and $null -ne $obj[$t.RootKey]) {
        foreach ($p in $obj[$t.RootKey].PSObject.Properties) {
            $servers[$p.Name] = $p.Value
        }
    }
    $servers["zen-pulse"] = $entry
    $obj[$t.RootKey] = $servers

    $jsonOut = $obj | ConvertTo-Json -Depth 10
    [System.IO.File]::WriteAllText($t.Path, $jsonOut, $utf8NoBom)
    Write-Host "  [OK]   $($t.Name) — wired 'zen-pulse' -> $($t.Path)" -ForegroundColor Green
}

Write-Host ""
Write-Host "Universal MCP JSON snippet (paste into any MCP 2.0 client):" -ForegroundColor Cyan
$snippet = [ordered]@{
    mcpServers = [ordered]@{
        "zen-pulse" = $entry
    }
} | ConvertTo-Json -Depth 6
Write-Host $snippet
Write-Host ""
Write-Host "Quick live test:" -ForegroundColor Cyan
Write-Host "  & `"$mcpExe`" --diagnose"
