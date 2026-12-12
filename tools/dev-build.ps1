param(
    [switch]$Release
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot

try {
    if ($env:SSL_CERT_FILE -and -not $env:CARGO_HTTP_CAINFO) {
        $env:CARGO_HTTP_CAINFO = $env:SSL_CERT_FILE
        $env:CARGO_HTTP_CHECK_REVOKE = "false"
    }

    $profileDir = if ($Release) { "release" } else { "debug" }
    $cargoArgs = @("build", "-p", "kuro-godot")
    if ($Release) { $cargoArgs += "--release" }

    Write-Host "[kuro dev-build] Building kuro-godot ($profileDir)..." -ForegroundColor Cyan
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $targetBase = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $RepoRoot "target" }
    $srcDll = Join-Path $targetBase "$profileDir\kuro_godot.dll"
    if (-not (Test-Path $srcDll)) {
        Write-Error "Compiled DLL not found at: $srcDll"
        exit 1
    }

    $destDir = Join-Path $RepoRoot "client-godot\bin"
    New-Item -ItemType Directory -Force -Path $destDir | Out-Null
    $destDll = Join-Path $destDir "kuro_godot.dll"
    Copy-Item -Force $srcDll $destDll
    (Get-Item $destDll).LastWriteTimeUtc = [DateTime]::UtcNow

    $sizeKb = [math]::Round((Get-Item $destDll).Length / 1KB, 1)
    Write-Host "[kuro dev-build] OK -> $destDll ($sizeKb KB)" -ForegroundColor Green
}
finally {
    Pop-Location
}
