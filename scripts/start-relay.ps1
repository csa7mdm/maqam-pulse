<#
.SYNOPSIS
    Maqam Pulse v1.1.0 — 2-Way Dual-Transport Live Relay (Default: $0 Cloudflare Relay | Pro: Tailscale Direct).
.EXAMPLE
    pwsh -File scripts\start-relay.ps1 -PairCode "mq_founder_pc_2026_live" -DeviceLabel "Founder-PC"
    pwsh -File scripts\start-relay.ps1 -PairCode "mq_founder_pc_2026_live" -AllowActions
    pwsh -File scripts\start-relay.ps1 -Mode tailscale
#>
param(
    [ValidateSet("cloudflare", "tailscale")]
    [string]$Mode = "cloudflare",
    [string]$RelayBase = "https://maqam-pulse-relay.safy-eg.workers.dev",
    [string]$PairCode = "",
    [string]$DeviceLabel = $env:COMPUTERNAME,
    [string]$AccountHandle = "",
    [string]$AccountPin = "",
    [string]$GroupName = "My Devices",
    [int]$HeartbeatSec = 30,
    [switch]$AllowActions,
    [switch]$Once
)

$ErrorActionPreference = "Stop"

if ($Mode -eq "tailscale") {
    $ts = "C:\Program Files\Tailscale\tailscale.exe"
    if (-not (Test-Path $ts)) { throw "Tailscale not found at $ts." }
    Write-Host "Pro Mode: Starting Tailscale Direct (WireGuard P2P)..." -ForegroundColor Cyan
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
    (Join-Path $PSScriptRoot "..\_scratch\release_target\release\zen-pulse-mcp.exe"),
    (Join-Path $PSScriptRoot "..\target\release\zen-pulse-mcp.exe")
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $mcpExe) { throw "Could not locate zen-pulse-mcp.exe" }

[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Write-Host "Maqam Pulse 2-Way Cloudflare Relay (v1.2.0, `$0/mo)" -ForegroundColor Cyan
Write-Host "  Device     : $DeviceLabel"
Write-Host "  Mobile URL : $RelayBase/m/$PairCode"
Write-Host "  Cloud Hub  : $RelayBase/app"
Write-Host "  Mobile MCP : $RelayBase/mcp (OAuth 2.1)"
Write-Host "  Actions    : $(if ($AllowActions) { 'Guarded Actions Enabled' } else { 'Read-Only Safe Mode' })"

if ($AccountHandle -and $AccountPin) {
    try {
        $linkBody = [ordered]@{
            handle       = $AccountHandle
            pin          = $AccountPin
            pair_code    = $PairCode
            device_label = $DeviceLabel
            group_name   = $GroupName
        } | ConvertTo-Json -Compress
        $linkBytes = [System.Text.Encoding]::UTF8.GetBytes($linkBody)
        $linkRes = Invoke-RestMethod -Method Post -Uri "$RelayBase/api/account/link-device" -ContentType "application/json; charset=utf-8" -Body $linkBytes -TimeoutSec 15
        Write-Host "  Account    : Linked to @$($linkRes.handle) ($($linkRes.total_devices) device(s))" -ForegroundColor Green
    } catch {
        Write-Host "  [WARN] Optional account link failed: $_" -ForegroundColor Yellow
    }
}

function Push-Snapshot {
    param([string]$CmdNote = "")
    $diagRaw = & $mcpExe --diagnose | Out-String
    $netRaw  = & $mcpExe --net-doctor | Out-String
    $btRaw   = & $mcpExe --bluetooth | Out-String
    $wanis   = (& $mcpExe --wanis | Out-String).Trim()
    $top10   = @(Get-Process -ErrorAction SilentlyContinue | Sort-Object WorkingSet64 -Descending | Select-Object -First 10 | ForEach-Object {
        [ordered]@{
            pid    = $_.Id
            name   = $_.ProcessName + ".exe"
            rss_mb = [math]::Round($_.WorkingSet64 / 1MB, 1)
            cpu_s  = if ($null -ne $_.CPU) { [math]::Round($_.CPU, 1) } else { 0 }
        }
    })
    $payload = [ordered]@{
        device_label    = $DeviceLabel
        pushed_at_label = (Get-Date -Format "HH:mm:ss")
        last_cmd_result = $CmdNote
        diag            = ($diagRaw | ConvertFrom-Json)
        top10           = $top10
        net             = ($netRaw  | ConvertFrom-Json)
        bt              = ($btRaw   | ConvertFrom-Json)
        wanis           = $wanis
    } | ConvertTo-Json -Depth 10 -Compress
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($payload)
    $null = Invoke-RestMethod -Method Post -Uri "$RelayBase/api/relay/push/$PairCode" -ContentType "application/json; charset=utf-8" -Body $bytes -TimeoutSec 15
    Write-Host ("  [OK {0}] Live snapshot pushed ({1})" -f (Get-Date -Format "HH:mm:ss"), $(if ($CmdNote) { $CmdNote } else { "heartbeat" })) -ForegroundColor Green
}

Push-Snapshot -CmdNote "connected"
if ($Once) { return }

$lastPush = Get-Date
while ($true) {
    Start-Sleep -Milliseconds 2200
    try {
        $cmd = Invoke-RestMethod -Uri "$RelayBase/api/relay/cmd/$PairCode" -TimeoutSec 10
        if ($cmd -and $cmd.action) {
            $note = "Refreshed live!"
            if ($cmd.action -eq "clean_temp_safe") {
                if ($AllowActions) {
                    $req = '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"clean_temp_safe","arguments":{"min_age_days":7,"dry_run":false}}}'
                    $null = $req | & $mcpExe --allow-actions
                    $note = "تم تنظيف الملفات المؤقتة بأمان ✓"
                } else {
                    $note = "معاينة آمنة فقط (فعّل -AllowActions للتنظيف)"
                }
            } elseif ($cmd.action -eq "kill_user_process") {
                $note = "معاينة إغلاق آمن (dry_run=true)"
            }
            Push-Snapshot -CmdNote $note
            $lastPush = Get-Date
            continue
        }
        if (((Get-Date) - $lastPush).TotalSeconds -ge $HeartbeatSec) {
            Push-Snapshot -CmdNote ""
            $lastPush = Get-Date
        }
    } catch {
        Write-Host "  [WARN] Poll retry: $_" -ForegroundColor Yellow
    }
}
