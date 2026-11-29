# T07 acceptance (run by the reviewer)
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T07_VERIFY.ps1"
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
        'docs/tasks/T07_flight.md',
        'docs/tasks/T07_VERIFY.ps1',
        'docs/tasks/T07_gen_flight.py',
        'crates/elite_core/src/flight.rs',
        'crates/elite_core/tests/flight_fixtures.rs',
        'crates/elite_core/tests/data/flight_expected.rs',
        'crates/elite_app/src/flight_demo.rs',
        'crates/elite_app/tests/flight_demo.rs',
        'docs/STATUS.md'
    )
    $missing = $expect | Where-Object { -not (Test-Path $_) }
    if ($missing) { Write-Host "MISSING: $($missing -join ', ')" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
    else { Write-Host 'all expected files exist'; $global:LASTEXITCODE = 0 }
}

Step 'core-clean' {
    $bad = 0
    foreach ($f in Get-ChildItem crates/elite_core/src -Filter *.rs) {
        $t = Get-Content $f.FullName -Raw
        if ($t -match '\bf32\b|\bf64\b') { Write-Host "FLOAT in $($f.Name)" -ForegroundColor Red; $bad = 1 }
        if ($t -match '\bunsafe\b') { Write-Host "UNSAFE in $($f.Name)" -ForegroundColor Red; $bad = 1 }
    }
    $deps = Select-String -Path 'crates/*/Cargo.toml' -Pattern '^\s*[a-z0-9_-]+\s*=\s*"' -ErrorAction SilentlyContinue |
            Where-Object { $_.Line -notmatch 'version|edition|name|path' }
    if ($deps) { Write-Host "EXTERNAL DEPS: $($deps.Line -join '; ')" -ForegroundColor Red; $bad = 1 }
    if ($bad -eq 0) { Write-Host 'elite_core: integer-only, no unsafe, no external crates' }
    $global:LASTEXITCODE = $bad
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

Step 'fixture-independent' {
    $out = (python docs\tasks\T07_gen_flight.py --check 2>&1) -join "`n"
    $code = $LASTEXITCODE
    Write-Host $out
    if ($code -ne 0) { Write-Host 'committed fixture differs from the independent Python model' -ForegroundColor Red }
    $global:LASTEXITCODE = $code
}

Step 'fixture-sanity' {
    $bad = 0
    $text = Get-Content 'crates/elite_core/tests/data/flight_expected.rs' -Raw
    $ticks = [regex]::Matches($text, '(?m)^    ExpectedTick \{')
    if ($ticks.Count -ne 8) { Write-Host "TICKS: $($ticks.Count), expected 8" -ForegroundColor Red; $bad = 1 }
    foreach ($n in @(0, 1, 2, 3)) {
        if ($text -notmatch "speed: \d+,\s+position:") { $bad = 1 }
    }
    if ($text -notmatch '\(40, 0, 0\),') { Write-Host 'SCRIPT: roll tick 4 missing' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch '\(0, 48, 0\),') { Write-Host 'SCRIPT: pitch tick 5 missing' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch '\(-40, 0, 0\),') { Write-Host 'SCRIPT: roll tick 6 missing' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch '\(0, -48, 0\),') { Write-Host 'SCRIPT: pitch tick 7 missing' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch 'alpha: -10,\s+beta: 0,') { Write-Host 'tick 4 must be alpha=-10 beta=0' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch 'alpha: 0,\s+beta: 3,') { Write-Host 'tick 5 must be alpha=0 beta=3' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch 'alpha: 10,\s+beta: 0,') { Write-Host 'tick 6 must be alpha=10 beta=0' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch 'alpha: 0,\s+beta: -3,') { Write-Host 'tick 7 must be alpha=0 beta=-3' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch 'position: \[0, 0, -30\]') { Write-Host 'tick 0 pos must be (0,0,-30)' -ForegroundColor Red; $bad = 1 }
    if ($bad -eq 0) { Write-Host 'fixture: 8 ticks, script and alpha/beta anchors match the model' }
    $global:LASTEXITCODE = $bad
}

Step 'tests-use-fixture' {
    $bad = 0
    foreach ($f in @('crates/elite_core/tests/flight_fixtures.rs')) {
        $t = Get-Content $f -Raw
        if ($t -notmatch 'flight_expected\.rs') {
            Write-Host "$f does not include the independent fixture" -ForegroundColor Red; $bad = 1
        }
    }
    if ($bad -eq 0) { Write-Host 'tests take expected values from crates/elite_core/tests/data/flight_expected.rs' }
    $global:LASTEXITCODE = $bad
}

Step 'cargo-fmt-check'   { cargo fmt --check }
Step 'cargo-check'       { cargo check --all-targets }
Step 'cargo-clippy'      { cargo clippy --all-targets --all-features -- -D warnings }

Step 'flight-core-tests' {
    $out = (cargo test -p elite_core --test flight_fixtures 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($out -notmatch 'test result: ok\. (\d+) passed') {
        Write-Host 'flight_fixtures did not report a test result' -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
        return
    }
    $passed = [int]$Matches[1]
    if ($code -ne 0 -or $passed -lt 8) {
        Write-Host "flight_fixtures: passed=$passed, expected >= 8" -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
    }
    else { Write-Host "flight_fixtures: $passed tests passed"; $global:LASTEXITCODE = 0 }
}

Step 'flight-demo-tests' {
    $out = (cargo test -p elite_app --test flight_demo 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($out -notmatch 'test result: ok\. (\d+) passed') {
        Write-Host 'flight_demo did not report a test result' -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
        return
    }
    $passed = [int]$Matches[1]
    if ($code -ne 0 -or $passed -lt 2) {
        Write-Host "flight_demo: passed=$passed, expected >= 2" -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
    }
    else { Write-Host "flight_demo: $passed tests passed"; $global:LASTEXITCODE = 0 }
}

Step 'flight-demo-meaning' {
    $out = (cargo run -q -p elite_app -- --flight 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) { Write-Host "--flight exit $code" -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    if ($out -notmatch 'STATUS: t07-flight-ok') { Write-Host 'missing STATUS: t07-flight-ok' -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    if ($out -notmatch 'tick 0: speed 20, x 0, y 0, z -30, alpha 0, beta 0') { Write-Host 'tick 0 mismatch' -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    if ($out -notmatch 'tick 7: speed 32, x 0, y 0, z -364, alpha 0, beta -3') { Write-Host 'tick 7 mismatch' -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    $lines = @($out -split "`n" | Where-Object { $_ -match '^tick \d+:' })
    if ($lines.Count -ne 8) { Write-Host "expected 8 tick lines, got $($lines.Count)" -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    Write-Host 'flight demo: tick 0 speed 20 / tick 7 speed 32, 8 ticks, STATUS ok'
    $global:LASTEXITCODE = 0
}

Step 't05-regression' {
    & powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T05_VERIFY.ps1" | Out-Null
    $code = $LASTEXITCODE
    if ($code -eq 0) { Write-Host 'T05 still ACCEPT (includes T01-T04)' } else { Write-Host 'T05 regression failed' -ForegroundColor Red }
    $global:LASTEXITCODE = $code
}

Step 't06-regression' {
    & powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T06_VERIFY.ps1" | Out-Null
    $code = $LASTEXITCODE
    if ($code -eq 0) { Write-Host 'T06 still ACCEPT' } else { Write-Host 'T06 regression failed' -ForegroundColor Red }
    $global:LASTEXITCODE = $code
}

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T07 ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T07 REWORK: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }
