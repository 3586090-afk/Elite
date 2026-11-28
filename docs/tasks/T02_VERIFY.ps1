# Приёмка T02 (запускает ПРОВЕРЯЮЩИЙ)
# Использование: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T02_VERIFY.ps1"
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
        'crates/elite_core/src/market.rs',
        'crates/elite_core/tests/market_fixtures.rs',
        'crates/elite_core/tests/data/market_expected.rs',
        'docs/tests/market_expected.json',
        'docs/tasks/T02_market.md'
    )
    $missing = $expect | Where-Object { -not (Test-Path $_) }
    if ($missing) { Write-Host "MISSING: $($missing -join ', ')" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'all expected files exist'; $global:LASTEXITCODE = 0 }
}

Step 'market-clean' {
    $bad = 0
    $text = Get-Content 'crates/elite_core/src/market.rs' -Raw
    if ($text -match '\bf32\b|\bf64\b') { Write-Host 'FLOAT in market.rs' -ForegroundColor Red; $bad = 1 }
    if ($text -match '\bunsafe\b') { Write-Host 'UNSAFE in market.rs' -ForegroundColor Red; $bad = 1 }
    if ($bad -eq 0) { Write-Host 'market.rs: integer-only, no unsafe' }
    $global:LASTEXITCODE = $bad
}

Step 'cargo-fmt-check'   { cargo fmt --check }
Step 'cargo-check'       { cargo check --all-targets }
Step 'cargo-test'        { cargo test --workspace }
Step 'cargo-clippy'      { cargo clippy --all-targets --all-features -- -D warnings }
Step 'market-tests'      { cargo test -p elite_core --test market_fixtures }

Step 't01-app-still-works' {
    $out = (cargo run -q -p elite_app 2>&1) -join "`n"
    $ok = ($out -match 'Lave: system 7') -and ($out -match 'STATUS: core-online')
    if (-not $ok) { Write-Host 'T01 app anchors lost' -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'T01 app anchors present'; $global:LASTEXITCODE = 0 }
}

Step 'tools-still-works' {
    $out = cargo run -q -p elite_tools -- dump-galaxy0 2>&1
    $lines = @($out | Where-Object { $_ -match '^\s*\d' })
    if ($lines.Count -ne 256) { Write-Host "expected 256, got $($lines.Count)" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    elseif ($lines[1] -notmatch '^1 152 205 ') { Write-Host 'system 1 row is wrong' -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'tools: 256 systems, correct system 1'; $global:LASTEXITCODE = 0 }
}

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T02 ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T02 REWORK: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }