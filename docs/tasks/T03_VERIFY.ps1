# Приёмка T03 (запускает ПРОВЕРЯЮЩИЙ)
# Использование: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T03_VERIFY.ps1"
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
        'crates/elite_core/src/commander.rs',
        'crates/elite_core/src/save.rs',
        'crates/elite_core/tests/commander_save.rs',
        'docs/tasks/T03_commander_save.md'
    )
    $missing = $expect | Where-Object { -not (Test-Path $_) }
    if ($missing) { Write-Host "MISSING: $($missing -join ', ')" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'all expected files exist'; $global:LASTEXITCODE = 0 }
}

Step 'commander-save-clean' {
    $bad = 0
    foreach ($f in @('crates/elite_core/src/commander.rs','crates/elite_core/src/save.rs')) {
        $t = Get-Content $f -Raw
        if ($t -match '\bf32\b|\bf64\b') { Write-Host "FLOAT in $f" -ForegroundColor Red; $bad = 1 }
        if ($t -match '\bunsafe\b') { Write-Host "UNSAFE in $f" -ForegroundColor Red; $bad = 1 }
    }
    if ($bad -eq 0) { Write-Host 'commander/save: integer-only, no unsafe' }
    $global:LASTEXITCODE = $bad
}

Step 'cargo-fmt-check'   { cargo fmt --check }
Step 'cargo-check'       { cargo check --all-targets }
Step 'cargo-test'        { cargo test --workspace }
Step 'cargo-clippy'      { cargo clippy --all-targets --all-features -- -D warnings }
Step 'commander-tests'   { cargo test -p elite_core --test commander_save }

Step 't01-t02-anchors' {
    $app = (cargo run -q -p elite_app 2>&1) -join "`n"
    $tools = (cargo run -q -p elite_tools -- dump-galaxy0 2>&1) -join "`n"
    $ok = ($app -match 'Lave: system 7') -and ($app -match 'STATUS: core-online') -and ($tools -match '(?m)^1 152 205 ')
    if (-not $ok) { Write-Host 'T01/T02 anchors lost' -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'T01/T02 anchors present'; $global:LASTEXITCODE = 0 }
}

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T03 ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T03 REWORK: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }