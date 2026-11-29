param(
    [string]$Exe,
    [string]$GameDir
)

$root = Split-Path -Parent $PSScriptRoot
if (-not $Exe) {
    if (-not $GameDir) {
        $toml = Join-Path $root 'victory.toml'
        if (Test-Path $toml) {
            $line = Select-String -Path $toml -Pattern '^\s*game_dir\s*=\s*''([^'']+)''' |
                Select-Object -First 1
            if ($line) { $GameDir = $line.Matches[0].Groups[1].Value }
        }
    }
    if (-not $GameDir) {
        throw "Pass -Exe or -GameDir, or set [paths].game_dir in victory.toml"
    }
    $Exe = Join-Path $GameDir 'game_scarlett_master.exe'
}
if (-not (Test-Path $Exe)) {
    throw "Title executable not found: $Exe"
}

$env:VICTORY_TEST_EXE = (Resolve-Path $Exe).Path
Push-Location $root
try {
    cargo test -p victory --test verify_target -- --nocapture
} finally {
    Remove-Item Env:VICTORY_TEST_EXE -ErrorAction SilentlyContinue
    Pop-Location
}
