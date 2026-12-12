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

    Write-Host "[1/7] cargo fmt --all -- --check" -ForegroundColor Cyan
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[2/7] Architecture gates (Crate DAG walls + forbidden imports)" -ForegroundColor Cyan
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

    Write-Host "[3/7] cargo clippy --workspace --all-targets -- -D warnings" -ForegroundColor Cyan
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[4/7] cargo test --workspace" -ForegroundColor Cyan
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[5/7] Build kuro-headless (--release) + 10-year headless run" -ForegroundColor Cyan
    cargo build -p kuro-headless --release
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $RepoRoot "target" }
    $headlessRelease = Join-Path $targetDir "release\kuro-headless.exe"
    & $headlessRelease --world-size mvp --days 3650
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[6/7] Multi-core determinism gate (RAYON_NUM_THREADS=1 == 2 == 4 == 8, MVP 80 & World 15k)" -ForegroundColor Cyan
    $prevRayon = $env:RAYON_NUM_THREADS
    try {
        foreach ($cfg in @(
            @{ Size = "mvp"; Days = 365 },
            @{ Size = "world"; Days = 180 }
        )) {
            $expected = $null
            foreach ($threads in @(1, 2, 4, 8)) {
                $env:RAYON_NUM_THREADS = "$threads"
                $line = & $headlessRelease --world-size $cfg.Size --days $cfg.Days --active
                if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
                if ($line -notmatch 'checksum=([0-9a-f]+)') {
                    Write-Error "Failed to parse checksum from kuro-headless output: $line"
                    exit 1
                }
                $chk = $Matches[1]
                if ($null -eq $expected) {
                    $expected = $chk
                } elseif ($chk -ne $expected) {
                    Write-Error "DETERMINISM FAILURE ($($cfg.Size)): threads=$threads checksum=$chk != threads=1 checksum=$expected"
                    exit 1
                }
            }
            Write-Host "  OK: $($cfg.Size) ($($cfg.Days)d) bit-identical across 1/2/4/8 threads -> checksum=$expected" -ForegroundColor DarkGreen
        }
    }
    finally {
        if ($null -eq $prevRayon) {
            Remove-Item Env:RAYON_NUM_THREADS -ErrorAction SilentlyContinue
        } else {
            $env:RAYON_NUM_THREADS = $prevRayon
        }
    }

    Write-Host "[7/7] Release performance gates (step_day < 0.20 ms, step_day_world < 1.50 ms, pathfind < 0.20 ms)" -ForegroundColor Cyan
    $benchSpecs = @(
        @{ Module = "step_day"; MaxP99Ns = 200000 },
        @{ Module = "step_day_world"; MaxP99Ns = 1500000 },
        @{ Module = "pathfind"; MaxP99Ns = 200000 }
    )
    foreach ($spec in $benchSpecs) {
        $bOut = & $headlessRelease --bench-module $spec.Module
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        Write-Host "  $bOut"
        if ($bOut -match 'p99_ns=(\d+)') {
            $p99 = [int64]$Matches[1]
            if ($p99 -gt $spec.MaxP99Ns) {
                Write-Error "PERF GATE FAILED for $($spec.Module): p99_ns=$p99 exceeds limit $($spec.MaxP99Ns) ns"
                exit 1
            }
        }
    }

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
