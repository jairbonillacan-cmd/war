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

    Write-Host "[1/6] cargo fmt --all -- --check" -ForegroundColor Cyan
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[2/6] Architecture gates (Crate DAG walls + forbidden imports)" -ForegroundColor Cyan
    $metaJson = cargo metadata --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $meta = $metaJson | ConvertFrom-Json

    $violations = New-Object System.Collections.Generic.List[string]
    $forbiddenGodotDeps = @("kuro-core", "kuro-map", "kuro-ai", "kuro-data", "kuro-script", "kuro-save")
    $simCrates = @("kuro-types", "kuro-map", "kuro-core", "kuro-ai", "kuro-script", "kuro-runtime")

    foreach ($pkg in $meta.packages) {
        if ($pkg.name -eq "kuro-godot") {
            foreach ($dep in $pkg.dependencies) {
                if ($forbiddenGodotDeps -contains $dep.name) {
                    $violations.Add("DAG violation: 'kuro-godot' MUST NOT depend directly on '$($dep.name)'")
                }
            }
        } else {
            foreach ($dep in $pkg.dependencies) {
                if ($dep.name -eq "godot") {
                    $violations.Add("DAG violation: non-adapter crate '$($pkg.name)' MUST NOT depend on 'godot'")
                }
            }
        }
    }

    foreach ($crate in $simCrates) {
        $crateDir = Join-Path $RepoRoot "crates\$crate"
        if (-not (Test-Path $crateDir)) { continue }
        $rsFiles = Get-ChildItem -Path $crateDir -Recurse -Filter *.rs
        foreach ($file in $rsFiles) {
            $raw = Get-Content -Raw -Path $file.FullName -Encoding UTF8
            $noBlockComments = [regex]::Replace($raw, '(?s)/\*.*?\*/', { param($m) "`n" * ([regex]::Matches($m.Value, "`n").Count) })
            $lines = $noBlockComments -split "`r?`n"
            for ($i = 0; $i -lt $lines.Count; $i++) {
                $codeLine = $lines[$i] -replace '//.*$', ''
                if ($codeLine -match 'std::collections::.*HashMap|\buse\b.*\bHashMap\b|\bHashMap\s*[<(:]') {
                    $relPath = $file.FullName.Replace($RepoRoot + '\', '')
                    $violations.Add("Forbidden import in '$crate': ${relPath}:$($i + 1) references HashMap")
                }
            }
        }
    }

    if ($violations.Count -gt 0) {
        foreach ($v in $violations) {
            Write-Host "  FAIL: $v" -ForegroundColor Red
        }
        exit 1
    }
    Write-Host "  OK: Crate DAG walls, zero godot leakage, zero HashMap in simulation crates" -ForegroundColor DarkGreen

    Write-Host "[3/6] cargo clippy --workspace --all-targets -- -D warnings" -ForegroundColor Cyan
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[4/6] cargo test --workspace" -ForegroundColor Cyan
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[5/6] cargo run -p kuro-headless -- --days 3650" -ForegroundColor Cyan
    cargo run -p kuro-headless -- --days 3650
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[6/6] cargo run -p kuro-headless -- --bench-module step_day" -ForegroundColor Cyan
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
