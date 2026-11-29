# T06 acceptance (run by the reviewer)
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T06_VERIFY.ps1"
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
        'crates/elite_core/src/ships.rs',
        'crates/elite_core/tests/ship_geometry.rs',
        'crates/elite_core/tests/data/viper_projection_expected.rs',
        'crates/elite_app/src/render.rs',
        'crates/elite_app/tests/render_scenes.rs',
        'docs/tasks/T06_geometry.md',
        'docs/tasks/T06_VERIFY.ps1',
        'docs/tasks/T06_gen_projection.py',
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
    $out = (python docs\tasks\T06_gen_projection.py --check 2>&1) -join "`n"
    $code = $LASTEXITCODE
    Write-Host $out
    if ($code -ne 0) {
        Write-Host 'committed fixture differs from the independent Python model' -ForegroundColor Red
    }
    $global:LASTEXITCODE = $code
}

Step 'fixture-sanity' {
    $bad = 0
    $path = 'crates/elite_core/tests/data/viper_projection_expected.rs'
    $text = Get-Content $path -Raw
    $scenes = [regex]::Matches($text, '(?m)^    ExpectedScene \{')
    if ($scenes.Count -ne 9) { Write-Host "SCENES: $($scenes.Count), expected 9" -ForegroundColor Red; $bad = 1 }
    foreach ($n in @('front','rear','near','side','outside_fov_x','far','behind','yaw_45','pitch_minus_45')) {
        if ($text -notmatch "name: `"$n`"") { Write-Host "scene $n missing" -ForegroundColor Red; $bad = 1 }
    }
    if ($text -notmatch 'name: "front",\s*visible: true,\s*cull: "visible",\s*faces: \[false, true, true, true, true, false, false\]') {
        Write-Host 'front must show exactly faces 1,2,3,4' -ForegroundColor Red; $bad = 1
    }
    if ($text -notmatch 'name: "rear",\s*visible: true,\s*cull: "visible",\s*faces: \[false, false, false, false, false, false, true\]') {
        Write-Host 'rear must show exactly face 6' -ForegroundColor Red; $bad = 1
    }
    if ($text -notmatch 'name: "far",\s*visible: false,\s*cull: "far"') { Write-Host 'far must be culled by z_hi' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch 'name: "behind",\s*visible: false,\s*cull: "behind"') { Write-Host 'behind must be culled' -ForegroundColor Red; $bad = 1 }
    if ($text -notmatch 'name: "outside_fov_x",\s*visible: false,\s*cull: "outside_fov_x"') { Write-Host 'outside_fov_x must be culled by |x| >= z' -ForegroundColor Red; $bad = 1 }
    if ($bad -eq 0) { Write-Host 'fixture: 9 scenes, front=faces 1-4, rear=face 6, 3 culled scenes, independent model' }
    $global:LASTEXITCODE = $bad
}

Step 'tests-use-fixture' {
    $bad = 0
    foreach ($f in @('crates/elite_core/tests/ship_geometry.rs','crates/elite_app/tests/render_scenes.rs')) {
        $t = Get-Content $f -Raw
        if ($t -notmatch 'viper_projection_expected\.rs') {
            Write-Host "$f does not include the independent fixture" -ForegroundColor Red; $bad = 1
        }
    }
    if ($bad -eq 0) { Write-Host 'tests take expected values from crates/elite_core/tests/data/viper_projection_expected.rs' }
    $global:LASTEXITCODE = $bad
}

Step 'cargo-fmt-check'   { cargo fmt --check }
Step 'cargo-check'       { cargo check --all-targets }
Step 'cargo-clippy'      { cargo clippy --all-targets --all-features -- -D warnings }

Step 'ship-geometry-tests' {
    $out = (cargo test -p elite_core --test ship_geometry 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($out -notmatch 'test result: ok\. (\d+) passed') {
        Write-Host 'ship_geometry did not report a test result' -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
        return
    }
    $passed = [int]$Matches[1]
    if ($code -ne 0 -or $passed -lt 12) {
        Write-Host "ship_geometry: passed=$passed, expected >= 12" -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
    }
    else { Write-Host "ship_geometry: $passed tests passed"; $global:LASTEXITCODE = 0 }
}

Step 'render-scenes-tests' {
    $out = (cargo test -p elite_app --test render_scenes 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($out -notmatch 'test result: ok\. (\d+) passed') {
        Write-Host 'render_scenes did not report a test result' -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
        return
    }
    $passed = [int]$Matches[1]
    if ($code -ne 0 -or $passed -lt 5) {
        Write-Host "render_scenes: passed=$passed, expected >= 5" -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
    }
    else { Write-Host "render_scenes: $passed tests passed"; $global:LASTEXITCODE = 0 }
}

Step 'scene-front-meaning' {
    $out = (cargo run -q -p elite_app -- --scene front 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) { Write-Host "elite_app --scene front exit $code" -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    if ($out -notmatch 'faces 1,2,3,4') { Write-Host 'front: expected faces 1,2,3,4' -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    if ($out -notmatch 'edges 12/20') { Write-Host 'front: expected 12 visible edges of 20' -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    Write-Host 'front: nose towards viewer, faces 1,2,3,4, 12/20 edges'
    $global:LASTEXITCODE = 0
}

Step 'scene-far-meaning' {
    $out = (cargo run -q -p elite_app -- --scene far 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) { Write-Host "elite_app --scene far exit $code" -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    if ($out -notmatch 'hidden\(far\)') { Write-Host 'far: expected hidden(far) from z_hi >= 192' -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    if ($out -notmatch 'edges 0/20') { Write-Host 'far: expected no visible edges' -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    Write-Host 'far: culled by z_hi >= 192, no edges'
    $global:LASTEXITCODE = 0
}

Step 'scene-rear-meaning' {
    $out = (cargo run -q -p elite_app -- --scene rear 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) { Write-Host "elite_app --scene rear exit $code" -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    if ($out -notmatch 'faces 6,') { Write-Host 'rear: expected face 6 only' -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    if ($out -notmatch 'edges 12/20') { Write-Host 'rear: expected 12 visible edges' -ForegroundColor Red; Write-Host $out; $global:LASTEXITCODE = 1; return }
    Write-Host 'rear: nose away, face 6, 12/20 edges'
    $global:LASTEXITCODE = 0
}

Step 't04-regression' {
    & powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T04_VERIFY.ps1" | Out-Null
    $code = $LASTEXITCODE
    if ($code -eq 0) { Write-Host 'T04 still ACCEPT' } else { Write-Host 'T04 regression failed' -ForegroundColor Red }
    $global:LASTEXITCODE = $code
}

Step 't05-regression' {
    & powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T05_VERIFY.ps1" | Out-Null
    $code = $LASTEXITCODE
    if ($code -eq 0) { Write-Host 'T05 still ACCEPT' } else { Write-Host 'T05 regression failed' -ForegroundColor Red }
    $global:LASTEXITCODE = $code
}

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T06 ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T06 REWORK: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }