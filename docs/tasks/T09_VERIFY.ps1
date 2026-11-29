# T09 acceptance (run by the reviewer)
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T09_VERIFY.ps1"
#
# Encoding note: this file is ASCII-only and UTF-8 without BOM. Windows
# PowerShell 5.1 decodes a BOM-less script with the ANSI code page, so every
# message below is plain ASCII (no Cyrillic literals, no non-ASCII punctuation).
#
# Process note (verified on T08): Start-Process -PassThru in PS 5.1 only exposes
# .ExitCode after EnableRaisingEvents is set; the code is always checked for
# $null before use. A fast process can exit before EnableRaisingEvents is set,
# so Invoke-App reruns the read-only CLI mode through the call operator when the
# code is not readable. All paths are absolute through Join-Path $root.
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

# Redirected output file -> non-empty trimmed lines.
function Get-OutputLines {
    param([string]$Text)
    if ($null -eq $Text) { return @() }
    return @($Text -split '\r?\n' | ForEach-Object { $_.Trim() } | Where-Object { $_.Length -gt 0 })
}

# Run target/debug/elite_app.exe with stdout/stderr redirected into target/tmp.
# Returns Code, Out, Err, Error. Code is -1 when the process could not be run,
# timed out or its exit code was unreadable.
function Invoke-App {
    param([string[]]$AppArgs, [int]$TimeoutMs = 20000)
    $exe = Join-Path $root 'target\debug\elite_app.exe'
    if (-not (Test-Path $exe)) {
        return [pscustomobject]@{ Code = -1; Out = ''; Err = ''; Error = 'target/debug/elite_app.exe not found' }
    }
    $tmp = Join-Path $root 'target\tmp'
    if (-not (Test-Path $tmp)) { New-Item -ItemType Directory -Path $tmp -Force | Out-Null }
    $outFile = Join-Path $tmp 't09_app_out.txt'
    $errFile = Join-Path $tmp 't09_app_err.txt'
    Remove-Item $outFile, $errFile -ErrorAction SilentlyContinue
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList $AppArgs -WorkingDirectory $root `
            -RedirectStandardOutput $outFile -RedirectStandardError $errFile -PassThru -NoNewWindow
        try { $proc.EnableRaisingEvents = $true } catch { }
        if (-not $proc.WaitForExit($TimeoutMs)) {
            try { $proc.Kill() } catch { }
            return [pscustomobject]@{ Code = -1; Out = ''; Err = ''; Error = "elite_app $($AppArgs -join ' ') did not exit within $TimeoutMs ms" }
        }
        $code = $null
        try { $code = $proc.ExitCode } catch { }
        $out = ''
        $err = ''
        if (Test-Path $outFile) { $out = [string](Get-Content $outFile -Raw -Encoding UTF8) }
        if (Test-Path $errFile) { $err = [string](Get-Content $errFile -Raw -Encoding UTF8) }
        if ($null -eq $code) {
            # PS 5.1 race: the process exited before EnableRaisingEvents was set,
            # so Start-Process no longer exposes .ExitCode. The CLI modes used here
            # are read-only, so rerun once through the call operator for the code.
            $combined = (& $exe @AppArgs 2>&1 | Out-String)
            $fallback = $LASTEXITCODE
            if ($null -eq $fallback) {
                return [pscustomobject]@{ Code = -1; Out = $out; Err = $err; Error = 'elite_app exit code is not readable' }
            }
            return [pscustomobject]@{ Code = [int]$fallback; Out = $combined; Err = ''; Error = '' }
        }
        return [pscustomobject]@{ Code = [int]$code; Out = $out; Err = $err; Error = '' }
    }
    catch {
        return [pscustomobject]@{ Code = -1; Out = ''; Err = ''; Error = $_.Exception.Message }
    }
    finally {
        if ($proc) { try { if (-not $proc.HasExited) { $proc.Kill() } } catch { } }
    }
}

Step 'files-present' {
    $expect = @(
        'docs/tasks/T09_station.md',
        'docs/tasks/T09_VERIFY.ps1',
        'docs/tasks/T09_gen_station.py',
        'crates/elite_core/src/station.rs',
        'crates/elite_core/tests/station_geometry.rs',
        'crates/elite_core/tests/data/coriolis_projection_expected.rs',
        'crates/elite_app/src/render.rs',
        'crates/elite_app/src/main.rs',
        'docs/STATUS.md'
    )
    $missing = @($expect | Where-Object { -not (Test-Path (Join-Path $root $_)) })
    if ($missing.Count -gt 0) {
        Write-Host "MISSING: $($missing -join ', ')" -ForegroundColor Red
        $global:LASTEXITCODE = 1
    }
    else {
        Write-Host 'all expected files exist'
        $global:LASTEXITCODE = 0
    }
}

Step 'clean' {
    # T08 core-clean and app-clean folded into one step: no float spelling and
    # no unsafe in either crate, no external crates in any Cargo.toml.
    $bad = 0
    foreach ($dir in @('crates/elite_core/src', 'crates/elite_app/src')) {
        foreach ($f in Get-ChildItem (Join-Path $root $dir) -Filter *.rs) {
            $t = Get-Content $f.FullName -Raw
            if ($t -match '\bf32\b|\bf64\b') { Write-Host "FLOAT in $($f.FullName)" -ForegroundColor Red; $bad = 1 }
            if ($t -match '\bunsafe\b') { Write-Host "UNSAFE in $($f.FullName)" -ForegroundColor Red; $bad = 1 }
        }
    }
    $deps = Select-String -Path (Join-Path $root 'crates/*/Cargo.toml') -Pattern '^\s*[a-z0-9_-]+\s*=\s*"' -ErrorAction SilentlyContinue |
            Where-Object { $_.Line -notmatch 'version|edition|name|path' }
    if ($deps) { Write-Host "EXTERNAL DEPS: $($deps.Line -join '; ')" -ForegroundColor Red; $bad = 1 }
    if ($bad -eq 0) {
        Write-Host 'elite_core and elite_app: integer-only, no unsafe, no external crates'
    }
    $global:LASTEXITCODE = $bad
}

Step 'cargo-fmt-check'   { cargo fmt --check }
Step 'cargo-check'       { cargo check --all-targets }
Step 'cargo-clippy'      { cargo clippy --all-targets --all-features -- -D warnings }

Step 'build' {
    $out = (cargo build -q -p elite_app 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host 'cargo build -p elite_app failed' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $exe = Join-Path $root 'target\debug\elite_app.exe'
    if (-not (Test-Path $exe)) {
        Write-Host 'target/debug/elite_app.exe not found after build' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'elite_app built'
    $global:LASTEXITCODE = 0
}

Step 'station-tests' {
    $out = (cargo test -p elite_core --test station_geometry 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host "cargo test -p elite_core --test station_geometry failed (exit $code)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $match = [regex]::Match($out, 'test result: ok\.\s+(\d+) passed')
    if (-not $match.Success) {
        Write-Host $out
        Write-Host "station_geometry: no 'test result: ok. N passed' line" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $passed = [int]$match.Groups[1].Value
    if ($passed -lt 8) {
        Write-Host "station_geometry: $passed passed, need >= 8" -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host "station_geometry: $passed passed (need >= 8)"
    $global:LASTEXITCODE = 0
}

Step 'fixture-independent' {
    $script = Join-Path $root 'docs\tasks\T09_gen_station.py'
    if (-not (Test-Path $script)) {
        Write-Host 'docs/tasks/T09_gen_station.py not found' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $py = Get-Command python -ErrorAction SilentlyContinue
    if (-not $py) {
        Write-Host 'python not found in PATH' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $out = (& python $script --check 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host 'committed fixture differs from the independent Python model' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'fixture matches the independent Python model'
    $global:LASTEXITCODE = 0
}

Step 'station-meaning' {
    $checks = @(
        [pscustomobject]@{ Name = 'front'; Line = 'station front: visible, faces 0,1,2,3,4, edges 16/28' },
        [pscustomobject]@{ Name = 'side';  Line = 'station side: visible, faces 7,9,10,11,12,13, edges 14/28' },
        [pscustomobject]@{ Name = 'far';   Line = 'station far: hidden(far), faces none, edges 0/28' }
    )
    $bad = 0
    foreach ($check in $checks) {
        $res = Invoke-App @('--station', $check.Name)
        if ($res.Error) {
            Write-Host "station $($check.Name): $($res.Error)" -ForegroundColor Red
            $bad = 1
            continue
        }
        if ($res.Code -ne 0) {
            Write-Host "station $($check.Name): exit $($res.Code), expected 0" -ForegroundColor Red
            if ($res.Err) { Write-Host $res.Err }
            $bad = 1
            continue
        }
        $lines = @(Get-OutputLines $res.Out)
        if ($lines.Count -ne 1) {
            Write-Host "station $($check.Name): $($lines.Count) output lines, expected exactly 1" -ForegroundColor Red
            Write-Host $res.Out
            $bad = 1
            continue
        }
        # Anchored ASCII regex over the single report line (no substring match).
        $pattern = '^' + [regex]::Escape($check.Line) + '$'
        if ($lines[0] -cnotmatch $pattern) {
            Write-Host ("station {0}: expected [{1}] got [{2}]" -f $check.Name, $check.Line, $lines[0]) -ForegroundColor Red
            $bad = 1
            continue
        }
        Write-Host "station $($check.Name): $($lines[0])"
    }
    if ($bad -eq 0) { Write-Host 'front/side/far match the fixture values' }
    $global:LASTEXITCODE = $bad
}

Step 'station-all' {
    $bad = 0
    $res = Invoke-App @('--station')
    if ($res.Error) {
        Write-Host "--station: $($res.Error)" -ForegroundColor Red
        $bad = 1
    }
    elseif ($res.Code -ne 0) {
        Write-Host "--station: exit $($res.Code), expected 0" -ForegroundColor Red
        if ($res.Err) { Write-Host $res.Err }
        $bad = 1
    }
    else {
        $lines = @(Get-OutputLines $res.Out)
        if ($lines.Count -ne 10) {
            Write-Host "--station: $($lines.Count) lines, expected exactly 10" -ForegroundColor Red
            Write-Host $res.Out
            $bad = 1
        }
        else {
            if ($lines[0] -notmatch '^station front: ') {
                Write-Host "--station: first line must start with 'station front: '" -ForegroundColor Red
                Write-Host $lines[0]
                $bad = 1
            }
            for ($i = 1; $i -le 8; $i++) {
                if ($lines[$i] -notmatch '^station [a-z0-9_]+: ') {
                    Write-Host "--station: line $($i + 1) is not a station report: $($lines[$i])" -ForegroundColor Red
                    $bad = 1
                }
            }
            if ($lines[9] -cne 'STATUS: t09-station-ok') {
                Write-Host "--station: last line must be 'STATUS: t09-station-ok', got [$($lines[9])]" -ForegroundColor Red
                $bad = 1
            }
            if ($bad -eq 0) { Write-Host '--station: 9 scene reports + STATUS, first front, exit 0' }
        }
    }

    $unknown = Invoke-App @('--station', 'nope')
    if ($unknown.Error) {
        Write-Host "--station nope: $($unknown.Error)" -ForegroundColor Red
        $bad = 1
    }
    elseif ($unknown.Code -ne 2) {
        Write-Host "--station nope: exit $($unknown.Code), expected 2" -ForegroundColor Red
        if ($unknown.Err) { Write-Host $unknown.Err }
        $bad = 1
    }
    else {
        Write-Host '--station nope: exit 2'
    }
    $global:LASTEXITCODE = $bad
}

Step 'viper-not-changed' {
    $res = Invoke-App @('--scene', 'front')
    if ($res.Error) {
        Write-Host "elite_app --scene front: $($res.Error)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    if ($res.Code -ne 0) {
        Write-Host "elite_app --scene front: exit $($res.Code), expected 0" -ForegroundColor Red
        if ($res.Err) { Write-Host $res.Err }
        $global:LASTEXITCODE = 1
        return
    }
    $lines = @(Get-OutputLines $res.Out)
    if ($lines.Count -ne 1) {
        Write-Host "elite_app --scene front: $($lines.Count) output lines, expected exactly 1" -ForegroundColor Red
        Write-Host $res.Out
        $global:LASTEXITCODE = 1
        return
    }
    $line = $lines[0]
    if ($line -notmatch '^scene front: ') {
        Write-Host "elite_app --scene front: missing 'scene front:' prefix, got [$line]" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    if ($line -notmatch '/20$') {
        Write-Host "elite_app --scene front: missing Viper edge denominator /20, got [$line]" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    if ($line -notmatch 'edges 12/20$') {
        Write-Host "elite_app --scene front: expected 'edges 12/20', got [$line]" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host "Viper scene front unchanged: $line"
    $global:LASTEXITCODE = 0
}

Step 't05-regression' {
    $script = Join-Path $root 'docs\tasks\T05_VERIFY.ps1'
    $out = (& powershell -NoProfile -ExecutionPolicy Bypass -File $script 2>&1 | Out-String)
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host "T05 regression failed (exit $code)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'T05 still ACCEPT'
    $global:LASTEXITCODE = 0
}

Step 't06-regression' {
    $script = Join-Path $root 'docs\tasks\T06_VERIFY.ps1'
    $out = (& powershell -NoProfile -ExecutionPolicy Bypass -File $script 2>&1 | Out-String)
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host "T06 regression failed (exit $code)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'T06 still ACCEPT'
    $global:LASTEXITCODE = 0
}

Step 't07-regression' {
    $script = Join-Path $root 'docs\tasks\T07_VERIFY.ps1'
    $out = (& powershell -NoProfile -ExecutionPolicy Bypass -File $script 2>&1 | Out-String)
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host "T07 regression failed (exit $code)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'T07 still ACCEPT'
    $global:LASTEXITCODE = 0
}

Step 't08-regression' {
    $script = Join-Path $root 'docs\tasks\T08_VERIFY.ps1'
    $out = (& powershell -NoProfile -ExecutionPolicy Bypass -File $script 2>&1 | Out-String)
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host "T08 regression failed (exit $code)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'T08 still ACCEPT'
    $global:LASTEXITCODE = 0
}

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T09 ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T09 REJECT: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }
