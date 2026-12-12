param(
    [switch]$SkipGodotSmoke
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot
$sw = [System.Diagnostics.Stopwatch]::StartNew()

try {
    if ($env:SSL_CERT_FILE -and -not $env:CARGO_HTTP_CAINFO) {
        $env:CARGO_HTTP_CAINFO = $env:SSL_CERT_FILE
        $env:CARGO_HTTP_CHECK_REVOKE = "false"
    }

    Write-Host "[1/5] cargo fmt --all -- --check" -ForegroundColor Cyan
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[2/5] cargo clippy --workspace --all-targets -- -D warnings" -ForegroundColor Cyan
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[3/5] cargo test --workspace" -ForegroundColor Cyan
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[4/5] cargo run -p kuro-headless -- --days 3650" -ForegroundColor Cyan
    cargo run -p kuro-headless -- --days 3650
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[5/5] cargo run -p kuro-headless -- --bench-module step_day" -ForegroundColor Cyan
    cargo run -p kuro-headless -- --bench-module step_day
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    if (-not $SkipGodotSmoke) {
        $godotExe = Get-Command "Godot_v4.7.2-stable_win64_console.exe","godot4","godot" -ErrorAction SilentlyContinue | Select-Object -First 1
        $smokeScript = Join-Path $RepoRoot "client-godot\scripts\tests\phase0_smoke.gd"
        $dllPath = Join-Path $RepoRoot "client-godot\bin\kuro_godot.dll"
        if ($godotExe -and (Test-Path $smokeScript) -and (Test-Path $dllPath)) {
            $clientDir = Join-Path $RepoRoot "client-godot"
            $extCfg = Join-Path $clientDir ".godot\extension_list.cfg"
            if (-not (Test-Path $extCfg)) {
                Write-Host "[godot 0/2] Registering GDExtension (--import)..." -ForegroundColor Cyan
                & $godotExe.Source --headless --path $clientDir --import
                if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            }
            Write-Host "[godot 1/2] Godot 4 headless smoke test (KuroBridge API)" -ForegroundColor Cyan
            & $godotExe.Source --headless --path $clientDir --script res://scripts/tests/phase0_smoke.gd
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

            Write-Host "[godot 2/2] Godot 4 main.tscn boot test (UiStore + HUD + DebugConsole, 10 frames)" -ForegroundColor Cyan
            $bootOut = & $godotExe.Source --headless --path $clientDir --quit-after 10 2>&1
            $bootCode = $LASTEXITCODE
            $bootOut | ForEach-Object { Write-Host $_ }
            if ($bootCode -ne 0) { exit $bootCode }
            if (($bootOut | Out-String) -match 'SCRIPT ERROR|Failed to load script') {
                Write-Error "GDScript errors detected while booting main.tscn"
                exit 1
            }
        }
    }

    $sw.Stop()
    Write-Host ("[kuro verify] ALL CHECKS PASSED in {0:N2}s" -f $sw.Elapsed.TotalSeconds) -ForegroundColor Green
}
finally {
    Pop-Location
}
