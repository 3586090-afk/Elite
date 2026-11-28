# T04 acceptance (run by the reviewer)
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T04_VERIFY.ps1"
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
        'crates/elite_app/src/lib.rs',
        'crates/elite_app/src/main.rs',
        'crates/elite_app/src/nav.rs',
        'crates/elite_app/src/game.rs',
        'crates/elite_app/src/commands.rs',
        'crates/elite_app/src/demo.rs',
        'crates/elite_app/src/report.rs',
        'crates/elite_app/tests/start_and_market.rs',
        'crates/elite_app/tests/navigation_and_jump.rs',
        'crates/elite_app/tests/trading.rs',
        'crates/elite_app/tests/save_load.rs',
        'crates/elite_app/tests/demo_and_cli.rs',
        'docs/tasks/T04_vertical_slice.md',
        'docs/tasks/T04_VERIFY.ps1',
        'docs/STATUS.md'
    )
    $missing = $expect | Where-Object { -not (Test-Path $_) }
    if ($missing) { Write-Host "MISSING: $($missing -join ', ')" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'all expected files exist'; $global:LASTEXITCODE = 0 }
}

Step 'app-clean' {
    $bad = 0
    foreach ($f in Get-ChildItem crates/elite_app/src -Filter *.rs) {
        $t = Get-Content $f.FullName -Raw
        if ($t -match '\bf32\b|\bf64\b') { Write-Host "FLOAT in $($f.Name)" -ForegroundColor Red; $bad = 1 }
        if ($t -match '\bunsafe\b') { Write-Host "UNSAFE in $($f.Name)" -ForegroundColor Red; $bad = 1 }
    }
    $deps = Select-String -Path 'crates/*/Cargo.toml' -Pattern '^\s*[a-z0-9_-]+\s*=\s*"' -ErrorAction SilentlyContinue |
            Where-Object { $_.Line -notmatch 'version|edition|name|path' }
    if ($deps) { Write-Host "EXTERNAL DEPS: $($deps.Line -join '; ')" -ForegroundColor Red; $bad = 1 }
    if ($bad -eq 0) { Write-Host 'elite_app: integer-only, no unsafe, no external crates' }
    $global:LASTEXITCODE = $bad
}

Step 'cargo-fmt-check'   { cargo fmt --check }
Step 'cargo-check'       { cargo check --all-targets }
Step 'cargo-test'        { cargo test --workspace }
Step 'cargo-clippy'      { cargo clippy --all-targets --all-features -- -D warnings }
Step 'elite-app-tests'   { cargo test -p elite_app }

Step 'app-report-anchors' {
    $out = (cargo run -q -p elite_app 2>&1) -join "`n"
    $ok = ($out -match 'Lave: system 7') -and ($out -match 'STATUS: core-online') -and ($out -match '7000')
    if (-not $ok) { Write-Host 'T01 report anchors lost' -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'default run keeps T01 report anchors'; $global:LASTEXITCODE = 0 }
}

Step 'app-help' {
    $out = (cargo run -q -p elite_app -- --help 2>&1) -join "`n"
    $code = $LASTEXITCODE
    $ok = ($code -eq 0) -and ($out -match '--play') -and ($out -match '--demo')
    if (-not $ok) { Write-Host 'help output is wrong' -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'help lists --play and --demo'; $global:LASTEXITCODE = 0 }
}

Step 'app-demo' {
    $out = (cargo run -q -p elite_app -- --demo 2>&1) -join "`n"
    $code = $LASTEXITCODE
    $checks = @(
        ($code -eq 0),
        ($out -match 'T04 demo'),
        ($out -match 'system 55: 3\.6 ly'),
        ($out -match 'STATUS: t04-demo-ok'),
        ($out -notmatch 't04-demo-failed')
    )
    if ($checks -contains $false) {
        Write-Host 'demo scenario failed' -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
    }
    else { Write-Host 'demo: Lave -> system 55, save/load, STATUS: t04-demo-ok'; $global:LASTEXITCODE = 0 }
}

Step 't01-regression' {
    & powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T01_VERIFY.ps1" | Out-Null
    $code = $LASTEXITCODE
    if ($code -eq 0) { Write-Host 'T01 still ACCEPT' } else { Write-Host 'T01 regression failed' -ForegroundColor Red }
    $global:LASTEXITCODE = $code
}

Step 't02-regression' {
    & powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T02_VERIFY.ps1" | Out-Null
    $code = $LASTEXITCODE
    if ($code -eq 0) { Write-Host 'T02 still ACCEPT' } else { Write-Host 'T02 regression failed' -ForegroundColor Red }
    $global:LASTEXITCODE = $code
}

Step 't03-regression' {
    & powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T03_VERIFY.ps1" | Out-Null
    $code = $LASTEXITCODE
    if ($code -eq 0) { Write-Host 'T03 still ACCEPT' } else { Write-Host 'T03 regression failed' -ForegroundColor Red }
    $global:LASTEXITCODE = $code
}

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T04 ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T04 REWORK: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }
