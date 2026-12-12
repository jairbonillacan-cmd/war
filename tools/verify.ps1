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

    Write-Host "[2/7] Architecture gates (DAG allowlist, HashMap/HashSet, Box<dyn>, MiMalloc, #![deny], LOC < 450)" -ForegroundColor Cyan
    $metaJson = cargo metadata --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $meta = $metaJson | ConvertFrom-Json

    $violations = New-Object System.Collections.Generic.List[string]
    $simCrates = @("kuro-types", "kuro-map", "kuro-data", "kuro-core", "kuro-ai", "kuro-script", "kuro-save", "kuro-runtime")
    $dagAllowlist = @{
        "kuro-types"    = @()
        "kuro-map"      = @("kuro-types")
        "kuro-script"   = @("kuro-types")
        "kuro-data"     = @("kuro-types", "kuro-script")
        "kuro-core"     = @("kuro-types", "kuro-map", "kuro-data", "kuro-script")
        "kuro-ai"       = @("kuro-types", "kuro-map", "kuro-data", "kuro-core")
        "kuro-save"     = @("kuro-types", "kuro-core")
        "kuro-runtime"  = @("kuro-types", "kuro-map", "kuro-data", "kuro-core", "kuro-ai", "kuro-save")
        "kuro-godot"    = @("kuro-types", "kuro-runtime")
        "kuro-headless" = @("kuro-types", "kuro-map", "kuro-data", "kuro-core", "kuro-ai")
    }
    $forbiddenGodotDeps = @("kuro-core", "kuro-map", "kuro-ai", "kuro-data", "kuro-script", "kuro-save", "mimalloc")

    foreach ($pkg in $meta.packages) {
        $allowedInternal = $dagAllowlist[$pkg.name]
        foreach ($dep in $pkg.dependencies) {
            if ($pkg.name -eq "kuro-godot") {
                if ($forbiddenGodotDeps -contains $dep.name) {
                    $violations.Add("DAG/ABI violation: 'kuro-godot' MUST NOT depend on '$($dep.name)'")
                }
            } elseif ($dep.name -eq "godot") {
                $violations.Add("DAG violation: non-adapter crate '$($pkg.name)' MUST NOT depend on 'godot'")
            }

            if ($null -eq $dep.kind -and $dep.name -like "kuro-*" -and $null -ne $allowedInternal) {
                if ($allowedInternal -notcontains $dep.name) {
                    $violations.Add("DAG violation: '$($pkg.name)' MUST NOT depend on '$($dep.name)' (allowed: $($allowedInternal -join ', '))")
                }
            }
        }
    }

    # Check MiMalloc / #[global_allocator] forbidden inside reloadable cdylib kuro-godot (Windows 0xC0000005).
    $godotDir = Join-Path $RepoRoot "crates\kuro-godot"
    if (Test-Path $godotDir) {
        foreach ($file in (Get-ChildItem -Path $godotDir -Recurse -Filter *.rs)) {
            $raw = Get-Content -Raw -Path $file.FullName -Encoding UTF8
            $noBlock = [regex]::Replace($raw, '(?s)/\*.*?\*/', { param($m) "`n" * ([regex]::Matches($m.Value, "`n").Count) })
            $lines = $noBlock -split "`r?`n"
            for ($i = 0; $i -lt $lines.Count; $i++) {
                $codeLine = $lines[$i] -replace '//.*$', ''
                if ($codeLine -match '\bglobal_allocator\b|\bMiMalloc\b|\bmimalloc\b') {
                    $relPath = $file.FullName.Replace($RepoRoot + '\', '')
                    $violations.Add("Forbidden allocator in cdylib 'kuro-godot': ${relPath}:$($i + 1)")
                }
            }
        }
    }

    # Check simulation crates: required #![deny(...)], zero HashMap/HashSet, zero Box<dyn>.
    foreach ($crate in $simCrates) {
        $crateDir = Join-Path $RepoRoot "crates\$crate"
        if (-not (Test-Path $crateDir)) { continue }
        $libRs = Join-Path $crateDir "src\lib.rs"
        if (Test-Path $libRs) {
            $libRaw = Get-Content -Raw -Path $libRs -Encoding UTF8
            $hasDeny = ($libRaw -match '#!\[deny\([^\]]*clippy::unwrap_used') -and
                       ($libRaw -match '#!\[deny\([^\]]*clippy::expect_used') -and
                       ($libRaw -match '#!\[deny\([^\]]*clippy::float_arithmetic')
            if (-not $hasDeny) {
                $violations.Add("Missing required #![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)] in crates\$crate\src\lib.rs")
            }
        }

        $rsFiles = Get-ChildItem -Path $crateDir -Recurse -Filter *.rs
        foreach ($file in $rsFiles) {
            $raw = Get-Content -Raw -Path $file.FullName -Encoding UTF8
            $noBlockComments = [regex]::Replace($raw, '(?s)/\*.*?\*/', { param($m) "`n" * ([regex]::Matches($m.Value, "`n").Count) })
            $lines = $noBlockComments -split "`r?`n"
            for ($i = 0; $i -lt $lines.Count; $i++) {
                $codeLine = $lines[$i] -replace '//.*$', ''
                $relPath = $file.FullName.Replace($RepoRoot + '\', '')
                if ($codeLine -match 'std::collections::.*(HashMap|HashSet)|\buse\b.*\b(HashMap|HashSet)\b|\b(HashMap|HashSet)\s*[<(:]') {
                    $violations.Add("Forbidden non-deterministic collection in '$crate': ${relPath}:$($i + 1) references HashMap/HashSet")
                }
                if ($codeLine -match '\bBox\s*<\s*dyn\b') {
                    $violations.Add("Forbidden dynamic dispatch in '$crate': ${relPath}:$($i + 1) uses Box<dyn>")
                }
            }
        }
    }

    # Enforce < 450 LOC per .rs module across all workspace crates (AGENTS.md §2).
    foreach ($file in (Get-ChildItem -Path (Join-Path $RepoRoot "crates") -Recurse -Filter *.rs)) {
        $lineCount = (Get-Content -Path $file.FullName -Encoding UTF8).Count
        if ($lineCount -ge 450) {
            $relPath = $file.FullName.Replace($RepoRoot + '\', '')
            $violations.Add("Module size ceiling exceeded (< 450 LOC): $relPath has $lineCount LOC")
        }
    }

    if ($violations.Count -gt 0) {
        foreach ($v in $violations) {
            Write-Host "  FAIL: $v" -ForegroundColor Red
        }
        exit 1
    }
    Write-Host "  OK: DAG allowlist, zero godot/MiMalloc leakage, zero HashMap/HashSet/Box<dyn>, #![deny] headers, all .rs < 450 LOC" -ForegroundColor DarkGreen

    Write-Host "[3/7] cargo clippy --workspace --all-targets -- -D warnings" -ForegroundColor Cyan
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[4/7] cargo test --workspace" -ForegroundColor Cyan
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[5/7] Build kuro-headless (--release) + 10-year headless run + compiled Mexico run" -ForegroundColor Cyan
    cargo build -p kuro-headless --release
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $RepoRoot "target" }
    $headlessRelease = Join-Path $targetDir "release\kuro-headless.exe"
    $mvpOut = & $headlessRelease --world-size mvp --days 3650
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host "  $mvpOut"
    if ($mvpOut -notmatch 'checksum=241cd3b5ecc97dff') {
        Write-Error "GOLDEN CHECKSUM MISMATCH for mvp 3650d (expected checksum=241cd3b5ecc97dff): $mvpOut"
        exit 1
    }
    & $headlessRelease --world-size mexico --days 365 --active
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[6/7] Multi-core determinism gate (RAYON_NUM_THREADS=1 == 2 == 4 == 8, MVP 80, Mexico 84 & World 15k)" -ForegroundColor Cyan
    $prevRayon = $env:RAYON_NUM_THREADS
    try {
        foreach ($cfg in @(
            @{ Size = "mvp"; Days = 365 },
            @{ Size = "mexico"; Days = 365 },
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

    Write-Host "[7/7] Release performance gates (step_day < 0.20 ms, step_day_world < 1.50 ms, lut < 1.00 ms, pathfind < 0.20 ms)" -ForegroundColor Cyan
    $benchSpecs = @(
        @{ Module = "step_day"; MaxP99Ns = 200000 },
        @{ Module = "step_day_world"; MaxP99Ns = 1500000 },
        @{ Module = "lut"; MaxP99Ns = 1000000 },
        @{ Module = "pathfind"; MaxP99Ns = 200000 }
    )
    foreach ($spec in $benchSpecs) {
        $bOut = & $headlessRelease --bench-module $spec.Module
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        Write-Host "  $bOut"
        if ($bOut -notmatch 'p99_ns=(\d+)') {
            Write-Error "PERF GATE PARSE FAILURE for $($spec.Module): output missing 'p99_ns=<digits>': $bOut"
            exit 1
        }
        $p99 = [int64]$Matches[1]
        if ($spec.Module -eq "lut" -and $bOut -notmatch 'locs=280') {
            Write-Error "LUT BENCH GATE FAILED: expected unified 280-entry world overlay LUT (locs=280): $bOut"
            exit 1
        }
        if ($p99 -gt $spec.MaxP99Ns) {
            Write-Error "PERF GATE FAILED for $($spec.Module): p99_ns=$p99 exceeds limit $($spec.MaxP99Ns) ns"
            exit 1
        }
    }

    Write-Host "[lore] Historical lore, geopolitical graph & EN/ES parity (validate_lore.py)" -ForegroundColor Cyan
    $loreScript = Join-Path $RepoRoot "tools\lore-validator\validate_lore.py"
    if (-not (Test-Path $loreScript)) {
        Write-Error "Lore validator missing at '$loreScript'"
        exit 1
    }
    $loreOut = & python $loreScript 2>&1
    if ($LASTEXITCODE -ne 0) {
        $loreOut | ForEach-Object { Write-Host $_ }
        Write-Error "Lore validation failed"
        exit 1
    }
    $loreSummary = ($loreOut | Where-Object { $_ -match 'RESULT:|nodes \d+' }) -join " | "
    Write-Host "  OK: $loreSummary" -ForegroundColor DarkGreen

    if (-not $SkipGodotSmoke) {
        $godotExe = Get-Command "Godot_v4.7.2-stable_win64_console.exe","godot4","godot" -ErrorAction SilentlyContinue | Select-Object -First 1
        $smokeScript = Join-Path $RepoRoot "client-godot\scripts\tests\phase0_smoke.gd"
        $dllPath = Join-Path $RepoRoot "client-godot\bin\kuro_godot.dll"
        if (-not $godotExe) {
            Write-Error "Godot 4 executable not found in PATH (pass -SkipGodotSmoke only for Rust-only checks)"
            exit 1
        }
        if (-not (Test-Path $smokeScript)) {
            Write-Error "Godot smoke test script missing at '$smokeScript'"
            exit 1
        }
        if (-not (Test-Path $dllPath)) {
            Write-Error "GDExtension DLL missing at '$dllPath' (run tools/dev-build.ps1 first)"
            exit 1
        }
        $dllMtime = (Get-Item $dllPath).LastWriteTimeUtc
        $rustSources = @(Get-Item (Join-Path $RepoRoot "Cargo.toml")) +
            @(Get-ChildItem -Path (Join-Path $RepoRoot "crates") -Recurse -File | Where-Object { $_.Extension -eq ".rs" -or $_.Name -eq "Cargo.toml" })
        $newestSrc = $rustSources | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
        if ($newestSrc -and $dllMtime -lt $newestSrc.LastWriteTimeUtc) {
            $relSrc = $newestSrc.FullName.Replace($RepoRoot + '\', '')
            Write-Error "Stale GDExtension DLL '$dllPath' ($dllMtime) is older than '$relSrc' ($($newestSrc.LastWriteTimeUtc)) — run tools/dev-build.ps1 first"
            exit 1
        }

        # Explicit allowlist for known-benign Godot headless loader lines (empty unless proven benign).
        $benignGodotErrorPatterns = @()
        $checkGodotErrors = {
            param([object[]]$Lines, [string]$Stage)
            $bad = New-Object System.Collections.Generic.List[string]
            foreach ($entry in $Lines) {
                $s = "$entry"
                if ($s -match '(^|\s)(ERROR:|SHADER ERROR|SCRIPT ERROR)|Failed to load script') {
                    $ignored = $false
                    foreach ($pat in $benignGodotErrorPatterns) {
                        if ($s -match $pat) { $ignored = $true; break }
                    }
                    if (-not $ignored) { $bad.Add($s) }
                }
            }
            if ($bad.Count -gt 0) {
                Write-Host "  Godot error lines detected in ${Stage}:" -ForegroundColor Red
                foreach ($b in $bad) { Write-Host "    $b" -ForegroundColor Red }
                Write-Error "Godot errors detected during $Stage"
                exit 1
            }
        }

        $clientDir = Join-Path $RepoRoot "client-godot"
        $extCfg = Join-Path $clientDir ".godot\extension_list.cfg"
        if (-not (Test-Path $extCfg)) {
            Write-Host "[godot 0/2] Registering GDExtension (--import)..." -ForegroundColor Cyan
            & $godotExe.Source --headless --path $clientDir --import
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        }
        Write-Host "[godot 1/2] Godot 4 headless smoke test (KuroBridge API)" -ForegroundColor Cyan
        $smokeOut = & $godotExe.Source --headless --path $clientDir --script res://scripts/tests/phase0_smoke.gd 2>&1
        $smokeCode = $LASTEXITCODE
        $smokeOut | ForEach-Object { Write-Host $_ }
        if ($smokeCode -ne 0) { exit $smokeCode }
        & $checkGodotErrors $smokeOut "phase0_smoke.gd"

        Write-Host "[godot 2/2] Godot 4 main.tscn boot test (UiStore + HUD + DebugConsole, 10 frames)" -ForegroundColor Cyan
        $bootOut = & $godotExe.Source --headless --path $clientDir --quit-after 10 2>&1
        $bootCode = $LASTEXITCODE
        $bootOut | ForEach-Object { Write-Host $_ }
        if ($bootCode -ne 0) { exit $bootCode }
        & $checkGodotErrors $bootOut "main.tscn boot"
    }

    $sw.Stop()
    Write-Host ("[kuro verify] ALL CHECKS PASSED in {0:N2}s" -f $sw.Elapsed.TotalSeconds) -ForegroundColor Green
}
finally {
    Pop-Location
}
