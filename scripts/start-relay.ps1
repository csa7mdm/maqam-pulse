<#
.SYNOPSIS
    Maqam Pulse Dual-Transport Mobile Relay (Default: Cloudflare Zero-Knowledge Relay | Pro: Tailscale Direct).
.EXAMPLE
    pwsh -File scripts\start-relay.ps1 -PairCode "mq_founder_pc_2026_live" -Once
    pwsh -File scripts\start-relay.ps1 -PairCode "mq_founder_pc_2026_live" -IntervalSec 20
    pwsh -File scripts\start-relay.ps1 -Mode tailscale
#>
param(
    [ValidateSet("cloudflare", "tailscale")]
    [string]$Mode = "cloudflare",
    [string]$RelayBase = "https://maqam-pulse-relay.safy-eg.workers.dev",
    [string]$PairCode = "",
    [string]$DeviceLabel = $env:COMPUTERNAME,
    [int]$IntervalSec = 20,
    [switch]$Once
)

$ErrorActionPreference = "Stop"

if ($Mode -eq "tailscale") {
    $ts = "C:\Program Files\Tailscale\tailscale.exe"
    if (-not (Test-Path $ts)) { throw "Tailscale not found at $ts. Install Tailscale or use default -Mode cloudflare." }
    Write-Host "Pro Mode: Starting Tailscale Direct (WireGuard P2P, zero third-party relay)..." -ForegroundColor Cyan
    & $ts funnel --bg 7422
    exit $LASTEXITCODE
}

if (-not $PairCode) {
    $bytes = New-Object byte[] 14
    [System.Security.Cryptography.RandomNumberGenerator]::Fill($bytes)
    $PairCode = "mq_" + ([Convert]::ToBase64String($bytes) -replace '[^a-zA-Z0-9]', '').Substring(0, 16)
}

$mcpExe = @(
    (Join-Path $env:LOCALAPPDATA "ZenPulse\zen-pulse-mcp.exe"),
    (Join-Path $PSScriptRoot "..\target\release\zen-pulse-mcp.exe"),
    (Join-Path $PSScriptRoot "..\_scratch\release_target\release\zen-pulse-mcp.exe")
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $mcpExe) { throw "Could not locate zen-pulse-mcp.exe" }

[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$mobileUrl = "$RelayBase/m/$PairCode"
Write-Host "Maqam Pulse Cloudflare Relay (Zero-Knowledge, `$0/mo)" -ForegroundColor Cyan
Write-Host "  Device     : $DeviceLabel"
Write-Host "  Mobile URL : $mobileUrl"

function Push-Once {
    $diagRaw = & $mcpExe --diagnose | Out-String
    $netRaw  = & $mcpExe --net-doctor | Out-String
    $btRaw   = & $mcpExe --bluetooth | Out-String
    $wanis   = (& $mcpExe --wanis | Out-String).Trim()
    $payload = [ordered]@{
        device_label    = $DeviceLabel
        pushed_at_label = (Get-Date -Format "HH:mm:ss")
        diag            = ($diagRaw | ConvertFrom-Json)
        net             = ($netRaw  | ConvertFrom-Json)
        bt              = ($btRaw   | ConvertFrom-Json)
        wanis           = $wanis
    } | ConvertTo-Json -Depth 10 -Compress
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($payload)
    $res = Invoke-RestMethod -Method Post -Uri "$RelayBase/api/relay/push/$PairCode" -ContentType "application/json; charset=utf-8" -Body $bytes -TimeoutSec 15
    Write-Host ("  [OK {0}] Pushed ephemeral snapshot (ttl={1}s)" -f (Get-Date -Format "HH:mm:ss"), $res.ephemeral_ttl_s) -ForegroundColor Green
}

Push-Once
if (-not $Once) {
    while ($true) {
        Start-Sleep -Seconds $IntervalSec
        try { Push-Once } catch { Write-Host "  [WARN] Push retry: $_" -ForegroundColor Yellow }
    }
}
