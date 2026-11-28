# Приёмка T01 (запускает ПРОВЕРЯЮЩИЙ, не исполнитель)
# Использование: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T01_VERIFY.ps1"
# (в окружении нет pwsh, есть Windows PowerShell 5.1)
$ErrorActionPreference = 'Continue'
$root = 'C:\Users\Darlock\Desktop\Elit NEW\elite-rust'
Set-Location $root

$results = @()
function Step($name, $block) {
    Write-Host "`n=== $name ===" -ForegroundColor Cyan
    & $block
    $code = $LASTEXITCODE
    Write-Host "[exit: $code]" -ForegroundColor ($(if ($code -eq 0) { 'Green' } else { 'Red' }))
    $script:results += [pscustomobject]@{ Step = $name; Exit = $code }
}

Step 'files-present' {
    $expect = @(
        'Cargo.toml', 'crates/elite_core/Cargo.toml', 'crates/elite_core/src/lib.rs',
        'crates/elite_core/src/math.rs', 'crates/elite_core/src/rng.rs', 'crates/elite_core/src/universe.rs',
        'crates/elite_core/tests/numeric_fixtures.rs', 'crates/elite_app/src/main.rs',
        'crates/elite_core/tests/data/galaxy0_systems_expected.rs',
        'crates/elite_tools/src/main.rs', '.gitignore', 'README.md'
    )
    $missing = $expect | Where-Object { -not (Test-Path $_) }
    if ($missing) { Write-Host "MISSING: $($missing -join ', ')" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'all expected files exist'; $global:LASTEXITCODE = 0 }
}

Step 'no-float-no-unsafe-no-deps' {
    $bad = 0
    foreach ($f in Get-ChildItem crates/elite_core/src -Filter *.rs) {
        $t = Get-Content $f.FullName -Raw
        if ($t -match '\bf32\b|\bf64\b') { Write-Host "FLOAT in $($f.Name)" -ForegroundColor Red; $bad = 1 }
        if ($t -match '\bunsafe\b') { Write-Host "UNSAFE in $($f.Name)" -ForegroundColor Red; $bad = 1 }
    }
    $deps = Select-String -Path 'crates/*/Cargo.toml' -Pattern '^\s*[a-z0-9_-]+\s*=\s*"' -ErrorAction SilentlyContinue |
            Where-Object { $_.Line -notmatch 'version|edition|name|path' }
    if ($deps) { Write-Host "EXTERNAL DEPS: $($deps.Line -join '; ')" -ForegroundColor Red; $bad = 1 }
    if ($bad -eq 0) { Write-Host 'clean: integer-only, no unsafe, no external crates' }
    $global:LASTEXITCODE = $bad
}

Step 'cargo-fmt-check'   { cargo fmt --check }
Step 'cargo-check'       { cargo check --all-targets }
Step 'cargo-test'        { cargo test --workspace }
Step 'cargo-clippy'      { cargo clippy --all-targets --all-features -- -D warnings }

Step 'run-app' {
    $out = cargo run -q -p elite_app 2>&1
    $out | Write-Host
    $text = $out -join "`n"
    if ($text -notmatch 'STATUS: core-online') { Write-Host 'missing STATUS line' -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { $global:LASTEXITCODE = 0 }
}

Step 'run-tools' {
    $out = cargo run -q -p elite_tools -- dump-galaxy0 2>&1
    $lines = @($out | Where-Object { $_ -match '^\s*\d' })
    Write-Host "lines: $($lines.Count)"
    $lines | Select-Object -First 3 | Write-Host
    $lines | Select-Object -Last 1 | Write-Host
    if ($lines.Count -ne 256) { Write-Host "expected 256 systems, got $($lines.Count)" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    elseif ($lines[0] -notmatch '^0 2 90 2 1 8 36 11520$') { Write-Host "system 0 row is wrong (must be Tibedied 2,90)" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    elseif ($lines[1] -notmatch '^1 152 205 5 7 6 37 16280$') { Write-Host "system 1 row is wrong (must be 4 twists after system 0)" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { $global:LASTEXITCODE = 0 }
}

Step 'lave-data-check' {
    $out = (cargo run -q -p elite_app 2>&1) -join "`n"
    $ok = ($out -match 'Lave: system 7') -and ($out -match '7000') -and ($out -match 'economy\D{1,4}5') -and ($out -match 'government\D{1,4}3')
    if (-not $ok) { Write-Host 'Lave anchors (system 7 / 7000 / economy 5 / government 3) not found in app output' -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'Lave anchors present'; $global:LASTEXITCODE = 0 }
}

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T01 ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T01 REWORK: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }
