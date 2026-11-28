<#
.SYNOPSIS
    Runs a matrix of game or replay experiments and compares them.
.DESCRIPTION
    game: each variant is run by scripts\diagnose.ps1 (scripted keys, the
    memory, VRAM and frame monitor, report.json); one title at a time, with
    the memory settled between variants.
    replay: each variant is a `victory replay` of the capture with its
    environment and arguments; the median ms and the PSNR are parsed.
    The table and summary.csv go under -Out.
.PARAMETER Variants
    One hashtable per variant. game: Name, More (VICTORY_* settings), and
    optionally Seconds, Keys, Build, Console. replay: Name, Env (VICTORY_*
    settings), Args (replay arguments).
.EXAMPLE
    .\scripts\bench.ps1 -Scenario game -Out C:\tmp\bench -Variants @(
        @{ Name = 'base' },
        @{ Name = 'window256'; More = @{ VICTORY_WINDOW_KB = '256' } })
.EXAMPLE
    .\scripts\bench.ps1 -Scenario replay -Capture C:\tmp\capture3 -Loops 5 -Variants @(
        @{ Name = 'base' },
        @{ Name = 'vram'; Args = @('--buffers', 'vram') })
#>
param(
    [ValidateSet('game', 'replay')][string]$Scenario = 'game',
    [string]$Exe,
    [string]$Capture = 'C:\tmp\capture3',
    [hashtable[]]$Variants = @(@{ Name = 'base' }),
    [int]$Seconds = 200,
    [int]$Loops = 5,
    [string]$Keys = '25:Enter,33:X,41:Enter,49:X,57:Enter',
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [ValidateSet('series-x', 'series-s')][string]$Console = 'series-s',
    [int]$SettleSeconds = 8,
    [string]$Out = (Join-Path $env:TEMP ("victory-bench-" + (Get-Date -Format 'yyyyMMdd-HHmmss'))),
    [switch]$DryRun
)
$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$diagnose = Join-Path $PSScriptRoot 'diagnose.ps1'
$victory = Join-Path $repoRoot "target\$Build\victory.exe"
$keepPaths = 'VICTORY_CONFIG', 'VICTORY_GAME_DIR', 'VICTORY_CACHE_DIR', 'VICTORY_DATA_DIR', 'VICTORY_FIDELITYFX_DIR'

if (-not (Test-Path $Out)) { New-Item -ItemType Directory -Path $Out -Force | Out-Null }
$rows = [System.Collections.Generic.List[object]]::new()

function Safe-Name([string]$name) { ($name -replace '[^\w.-]', '_') }

function Stop-Titles {
    Get-Process victory -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}

# Waits for the commit the variants leave behind to settle, up to `limit` s.
function Wait-Settled([int]$limit) {
    for ($i = 0; $i -lt $limit; $i++) {
        $os = Get-CimInstance Win32_OperatingSystem
        if ($os.FreeVirtualMemory / 1MB -ge 20000) { return }
        Start-Sleep -Seconds 1
    }
}

if ($Scenario -eq 'game') {
    if (-not (Test-Path $diagnose)) { throw "Missing $diagnose" }
    Write-Host "=== Bench: game, $($Variants.Count) variant(s) ===" -ForegroundColor Cyan
    foreach ($v in $Variants) {
        $name = if ($v.Name) { [string]$v.Name } else { "variant$($rows.Count + 1)" }
        $more = if ($v.More) { $v.More } else { @{} }
        $seconds = if ($v.ContainsKey('Seconds')) { [int]$v.Seconds } else { $Seconds }
        $keys = if ($v.ContainsKey('Keys')) { [string]$v.Keys } else { $Keys }
        $build = if ($v.ContainsKey('Build')) { [string]$v.Build } else { $Build }
        $console = if ($v.ContainsKey('Console')) { [string]$v.Console } else { $Console }
        $diagOut = Join-Path $Out (Safe-Name $name)
        Write-Host "`n[$name] diagnose -Seconds $seconds -Build $build -Console $console More=$($more.Keys -join ',')" -ForegroundColor Yellow
        if ($DryRun) { continue }
        Stop-Titles
        Wait-Settled $SettleSeconds
        $diag = @{ Seconds = $seconds; Build = $build; Console = $console; Keys = $keys; Out = $diagOut }
        if ($Exe) { $diag.Exe = $Exe }
        if ($more.Count) { $diag.More = $more }
        $err = $null
        try { & $diagnose @diag } catch { $err = "$_" }
        $report = Join-Path $diagOut 'report.json'
        if (Test-Path $report) {
            $rep = Get-Content $report -Raw | ConvertFrom-Json
            $row = [pscustomobject]@{
                variant = $name; verdict = $rep.verdict
                peak_private_mib = $rep.peak_private_mib; peak_ws_mib = $rep.peak_ws_mib
                min_free_ram_mib = $rep.min_free_ram_mib; min_free_commit_mib = $rep.min_free_commit_mib
                peak_vram_mib = $rep.peak_vram_mib; peak_gpu_util_pct = $rep.peak_gpu_util_pct
                peak_gpu_temp_c = $rep.peak_gpu_temp_c
                fps_median = $rep.fps_median; ms_median = $rep.ms_per_frame_median
                fps_last = $rep.fps_window_last; draws_last = $rep.draws_window_last
                pressure = $rep.memory_pressure_count; errors = $rep.error_count; refused = $rep.refused_count
                elapsed_s = $rep.elapsed_s; out = $diagOut
            }
        } else {
            $why = if ($err) { $err } else { 'no report.json' }
            $row = [pscustomobject]@{ variant = $name; verdict = 'ERROR'; error = $why; out = $diagOut }
        }
        $rows.Add($row)
        Stop-Titles
    }
} else {
    if (-not (Test-Path $victory)) { throw "Missing $victory" }
    if ($Loops -lt 1) { $Loops = 1 }
    Write-Host "=== Bench: replay, $($Variants.Count) variant(s), $Loops loop(s) ===" -ForegroundColor Cyan
    $saved = @{}
    foreach ($e in (Get-ChildItem Env:VICTORY_*)) { $saved[$e.Name] = $e.Value }
    try {
        foreach ($v in $Variants) {
            $name = if ($v.Name) { [string]$v.Name } else { "variant$($rows.Count + 1)" }
            $envs = if ($v.Env) { $v.Env } else { @{} }
            $replayArgs = if ($v.Args) { @($v.Args) } else { @() }
            $log = Join-Path $Out ("$(Safe-Name $name).log")
            Write-Host "`n[$name] victory replay $Capture --loops $Loops $($replayArgs -join ' ')" -ForegroundColor Yellow
            if ($DryRun) { continue }
            Stop-Titles
            Wait-Settled $SettleSeconds
            foreach ($e in (Get-ChildItem Env:VICTORY_*)) {
                if ($e.Name -notin $keepPaths) { Remove-Item "Env:$($e.Name)" }
            }
            foreach ($k in $envs.Keys) { Set-Item "Env:$k" ([string]$envs[$k]) }
            $code = 0
            $err = $null
            $prevEap = $ErrorActionPreference
            try {
                # A title's and a replay's stderr is logs, not failures: 5.1
                # would turn each line into a terminating error under Stop.
                $ErrorActionPreference = 'Continue'
                & $victory replay $Capture --loops $Loops --timing detailed @replayArgs *> $log
                $code = $LASTEXITCODE
            } catch {
                $err = "$_"
                $code = -1
            } finally {
                $ErrorActionPreference = $prevEap
            }
            $text = ''
            if (Test-Path $log) {
                $raw = Get-Content $log -Raw
                if ($null -ne $raw) { $text = [string]$raw }
            }
            $head = [regex]::Match($text, '(?m)^(unchanged|with the experiments):\s+(?:.*?,\s+)?([\d.]+)\s+ms on the card')
            $ms = if ($head.Success) { [double]$head.Groups[2].Value } else { $null }
            $psnr = $null
            $pm = [regex]::Match($text, 'PSNR\s+([\d.]+)\s+dB')
            if ($pm.Success) { $psnr = [double]$pm.Groups[1].Value }
            $row = [pscustomobject]@{ variant = $name; median_ms = $ms; psnr_db = $psnr; exit = $code; error = $err; log = $log }
            $rows.Add($row)
        }
    } finally {
        foreach ($e in (Get-ChildItem Env:VICTORY_*)) {
            if ($e.Name -notin $keepPaths) { Remove-Item "Env:$($e.Name)" }
        }
        foreach ($k in $saved.Keys) { Set-Item "Env:$k" $saved[$k] }
    }
}

# Differences from the first variant named `base`, when there is one.
$base = $rows | Where-Object { $_.variant -eq 'base' } | Select-Object -First 1
if ($base) {
    foreach ($row in $rows) {
        if ($Scenario -eq 'game' -and $row.PSObject.Properties['peak_private_mib'] -and $base.PSObject.Properties['peak_private_mib']) {
            $row | Add-Member -NotePropertyName 'private_vs_base' -NotePropertyValue ([int]$row.peak_private_mib - [int]$base.peak_private_mib) -Force
            if ($null -ne $row.fps_median -and $null -ne $base.fps_median) {
                $row | Add-Member -NotePropertyName 'fps_vs_base' -NotePropertyValue ([double]$row.fps_median - [double]$base.fps_median) -Force
            }
        }
        if ($Scenario -eq 'replay' -and $null -ne $row.median_ms -and $null -ne $base.median_ms) {
            $row | Add-Member -NotePropertyName 'ms_vs_base' -NotePropertyValue ([double]$row.median_ms - [double]$base.median_ms) -Force
            if ($null -ne $row.psnr_db -and $null -ne $base.psnr_db) {
                $row | Add-Member -NotePropertyName 'psnr_vs_base' -NotePropertyValue ([double]$row.psnr_db - [double]$base.psnr_db) -Force
            }
        }
    }
}

Write-Host "`n================ BENCH SUMMARY ================" -ForegroundColor Cyan
if ($rows.Count) {
    $table = $rows | Format-Table -AutoSize | Out-String -Width 400
    Write-Host $table
}
$csv = Join-Path $Out 'summary.csv'
$rows | Export-Csv -Path $csv -NoTypeInformation
Write-Host ("Summary        : {0}" -f $csv)
