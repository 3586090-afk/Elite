# T05 acceptance (run by the reviewer)
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T05_VERIFY.ps1"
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
        'crates/elite_core/src/universe.rs',
        'crates/elite_core/tests/names_fixtures.rs',
        'crates/elite_core/tests/data/names_expected.rs',
        'docs/tasks/T05_names_galactic.md',
        'docs/tasks/T05_VERIFY.ps1',
        'docs/tasks/T05_gen_names.py',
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

Step 'fixture-sanity' {
    $bad = 0
    $text = Get-Content 'crates/elite_core/tests/data/names_expected.rs' -Raw
    $names = [regex]::Matches($text, '^\s*"([^"]*)",\s*// system \d+', 'Multiline')
    if ($names.Count -ne 256) { Write-Host "NAMES: $($names.Count), expected 256" -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch '"LAVE",\s*// system 7') { Write-Host 'LAVE at system 7 missing' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch '"TIBEDIED",\s*// system 0') { Write-Host 'TIBEDIED at system 0 missing' -ForegroundColor Red; $bad = 1 }
    $seeds = [regex]::Matches($text, '^\s*\[0x[0-9A-F]{2}(, 0x[0-9A-F]{2}){5}\],\s*$', 'Multiline')
    if ($seeds.Count -ne 8) { Write-Host "GALAXY_SEEDS_BY_JUMPS rows: $($seeds.Count), expected 8" -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch 'GALAXY_ARRIVE_X: u8 = 96' -or $text -notmatch 'GALAXY_ARRIVE_Y: u8 = 96') {
        Write-Host 'arrival (96, 96) constants missing/wrong' -ForegroundColor Red; $bad = 1
    }
    if ($bad -eq 0) { Write-Host 'fixture: 256 names, LAVE=7, TIBEDIED=0, 8 seed rows, (96,96)' }
    $global:LASTEXITCODE = $bad
}

Step 'cargo-fmt-check'   { cargo fmt --check }
Step 'cargo-check'       { cargo check --all-targets }
Step 'cargo-test'        { cargo test --workspace }
Step 'cargo-clippy'      { cargo clippy --all-targets --all-features -- -D warnings }

Step 'names-tests' {
    $out = (cargo test -p elite_core --test names_fixtures 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($out -notmatch 'test result: ok\. (\d+) passed') {
        Write-Host 'names_fixtures did not report a test result' -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
        return
    }
    $passed = [int]$Matches[1]
    if ($code -ne 0 -or $passed -lt 13) {
        Write-Host "names_fixtures: passed=$passed, expected >= 13" -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
    }
    else {
        Write-Host "names_fixtures: $passed tests passed"
        $global:LASTEXITCODE = 0
    }
}

Step 'lave-anchor' {
    $out = (cargo test -p elite_core --test names_fixtures lave_system_seven_name_is_lave -- --exact 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0 -or $out -notmatch '1 passed') {
        Write-Host 'Lave anchor test failed' -ForegroundColor Red; $global:LASTEXITCODE = 1
    }
    else { Write-Host 'Lave = system 7 = LAVE'; $global:LASTEXITCODE = 0 }
}

Step 't04-regression' {
    & powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T04_VERIFY.ps1" | Out-Null
    $code = $LASTEXITCODE
    if ($code -eq 0) { Write-Host 'T04 still ACCEPT' } else { Write-Host 'T04 regression failed' -ForegroundColor Red }
    $global:LASTEXITCODE = $code
}

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T05 ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T05 REWORK: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }