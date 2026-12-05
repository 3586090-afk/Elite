# T09-B acceptance (run by the reviewer)
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T09B_VERIFY.ps1"
#
# Encoding note: this file is ASCII-only and UTF-8 without BOM. Windows
# PowerShell 5.1 decodes a BOM-less script with the ANSI code page, so every
# message below is plain ASCII (no Cyrillic literals, no non-ASCII punctuation).
#
# Process note (same as T08/T09): Start-Process -PassThru in PS 5.1 only exposes
# .ExitCode after EnableRaisingEvents is set; the code is always checked for
# $null before use. A fast process can exit before EnableRaisingEvents is set,
# so Invoke-App reruns the read-only CLI mode through the call operator when the
# code is not readable. All paths are absolute through Join-Path $root.
#
# Contract note: T09B_docking.md section 6 was written for an earlier 13-scenario
# draft; the accepted implementation prints 11 scenarios + STATUS (12 lines) with
# the "dock <name>: <outcome> (<reason>)" spelling. This script checks that
# accepted contract, not the stale table.
#
# T09-C note: a second scenario runner lives in `crates/elite_app/src/dock_test.rs`
# and is reachable as `elite_app --dock-test`. It prints three blocks tagged
# `aimed:` / `no-station:` / `hostile:` (3 + 3 + 4 lines) plus the final anchor
# `STATUS: t09c-dock-ok`, i.e. 11 non-empty output lines in total. The `clean`
# step below scans for `unsafe`/float words, so those tokens must not appear even
# inside doc comments of the new modules.
$ErrorActionPreference = 'Continue'
$root = 'C:\Users\Darlock\Desktop\Elit NEW\elite-rust'
Set-Location $root
$global:LASTEXITCODE = 0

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
    $outFile = Join-Path $tmp 't09b_app_out.txt'
    $errFile = Join-Path $tmp 't09b_app_err.txt'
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
        'docs/tasks/T09B_docking.md',
        'docs/tasks/T09B_VERIFY.ps1',
        'crates/elite_core/src/docking.rs',
        'crates/elite_core/tests/docking_math.rs',
        'crates/elite_app/src/dock_demo.rs',
        'crates/elite_app/src/main.rs',
        'crates/elite_app/src/lib.rs',
        'crates/elite_app/src/dock_test.rs',
        'crates/elite_app/tests/dock_integration.rs',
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
    # T09 core-clean and app-clean folded into one step: no float spelling and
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

Step 'cargo-fmt-check' {
    $out = (cargo fmt --check 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host 'cargo fmt --check failed' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'cargo fmt --check: OK'
    $global:LASTEXITCODE = 0
}

Step 'cargo-check' {
    $out = (cargo check --all-targets 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host 'cargo check --all-targets failed' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'cargo check --all-targets: OK'
    $global:LASTEXITCODE = 0
}

Step 'cargo-clippy' {
    $out = (cargo clippy --all-targets --all-features -- -D warnings 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host 'cargo clippy --all-targets --all-features -- -D warnings failed' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'cargo clippy: OK'
    $global:LASTEXITCODE = 0
}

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

Step 'docking-math-tests' {
    $out = (cargo test -p elite_core --test docking_math 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host "cargo test -p elite_core --test docking_math failed (exit $code)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $match = [regex]::Match($out, 'test result: ok\.\s+(\d+) passed')
    if (-not $match.Success) {
        Write-Host $out
        Write-Host "docking_math: no 'test result: ok. N passed' line" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $passed = [int]$match.Groups[1].Value
    if ($passed -lt 10) {
        Write-Host "docking_math: $passed passed, need >= 10" -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host "docking_math: $passed passed (need >= 10)"
    $global:LASTEXITCODE = 0
}

Step 'docking-lib-tests' {
    $out = (cargo test -p elite_core --lib docking 2>&1) -join "`n"
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host $out
        Write-Host "cargo test -p elite_core --lib docking failed (exit $code)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $match = [regex]::Match($out, 'test result: ok\.\s+(\d+) passed')
    if (-not $match.Success) {
        Write-Host $out
        Write-Host "core lib docking: no 'test result: ok. N passed' line" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $passed = [int]$match.Groups[1].Value
    if ($passed -lt 5) {
        Write-Host "core lib docking: $passed passed, need >= 5" -ForegroundColor Red
        Write-Host $out
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host "core lib docking: $passed passed (need >= 5)"
    $global:LASTEXITCODE = 0
}

Step 'dock-demo' {
    $res = Invoke-App @('--dock')
    if ($res.Error) {
        Write-Host "--dock: $($res.Error)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    if ($res.Code -ne 0) {
        Write-Host "--dock: exit $($res.Code), expected 0" -ForegroundColor Red
        if ($res.Err) { Write-Host $res.Err }
        $global:LASTEXITCODE = 1
        return
    }
    $lines = @(Get-OutputLines $res.Out)
    if ($lines.Count -ne 12) {
        Write-Host "--dock: $($lines.Count) lines, expected exactly 12" -ForegroundColor Red
        Write-Host $res.Out
        $global:LASTEXITCODE = 1
        return
    }
    $bad = 0
    if ($lines[0] -cne 'dock success: docked') {
        Write-Host "--dock: first line must be 'dock success: docked', got [$($lines[0])]" -ForegroundColor Red
        $bad = 1
    }
    if ($lines[11] -cne 'STATUS: t09b-dock-ok') {
        Write-Host "--dock: last line must be 'STATUS: t09b-dock-ok', got [$($lines[11])]" -ForegroundColor Red
        $bad = 1
    }
    # Anchored comparisons: each anchor must be a whole output line, exactly once.
    $anchors = @(
        'dock gate_hi: refused(out_of_range)',
        'dock nose_85: minor-damage 5 (delta 1)',
        'dock boundaries: docked',
        'dock heading: death (heading)'
    )
    foreach ($anchor in $anchors) {
        $hits = @($lines | Where-Object { $_ -ceq $anchor }).Count
        if ($hits -ne 1) {
            Write-Host "--dock: anchor [$anchor] found $hits times, expected exactly 1" -ForegroundColor Red
            $bad = 1
        }
    }
    if ($bad -eq 0) {
        Write-Host '--dock: 11 scenario lines + STATUS, first success, status anchors exact, exit 0'
    }
    $global:LASTEXITCODE = $bad
}

Step 'dock-test' {
    # T09-C: three scenario blocks printed by `elite_app --dock-test`, each
    # tagged with its own scenario name, ending with the T09-C status anchor.
    $res = Invoke-App @('--dock-test')
    if ($res.Error) {
        Write-Host "--dock-test: $($res.Error)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    if ($res.Code -ne 0) {
        Write-Host "--dock-test: exit $($res.Code), expected 0" -ForegroundColor Red
        if ($res.Err) { Write-Host $res.Err }
        $global:LASTEXITCODE = 1
        return
    }
    $lines = @(Get-OutputLines $res.Out)
    if ($lines.Count -ne 11) {
        Write-Host "--dock-test: $($lines.Count) lines, expected exactly 11 (3 + 3 + 4 + STATUS)" -ForegroundColor Red
        Write-Host $res.Out
        $global:LASTEXITCODE = 1
        return
    }
    $bad = 0
    if ($lines[$($lines.Count - 1)] -cne 'STATUS: t09c-dock-ok') {
        Write-Host "--dock-test: last line must be 'STATUS: t09c-dock-ok', got [$($lines[$($lines.Count - 1)])]" -ForegroundColor Red
        $bad = 1
    }
    $tagged = @($lines | Where-Object { $_ -cmatch '^(aimed|no-station|hostile):' })
    if ($tagged.Count -ne 10) {
        Write-Host "--dock-test: $($tagged.Count) tagged lines, expected exactly 10 (3 + 3 + 4)" -ForegroundColor Red
        Write-Host $res.Out
        $bad = 1
    }
    $aimed = @($tagged | Where-Object { $_.StartsWith('aimed:') })
    if ($aimed.Count -ne 3) {
        Write-Host "--dock-test: aimed block has $($aimed.Count) lines, expected exactly 3" -ForegroundColor Red
        $bad = 1
    }
    elseif ($aimed[2] -cnotmatch 'outcome docked') {
        Write-Host "--dock-test: aimed block must end with a docked outcome, got [$($aimed[2])]" -ForegroundColor Red
        $bad = 1
    }
    $noStation = @($tagged | Where-Object { $_.StartsWith('no-station:') })
    if ($noStation.Count -ne 3) {
        Write-Host "--dock-test: no-station block has $($noStation.Count) lines, expected exactly 3" -ForegroundColor Red
        $bad = 1
    }
    elseif ($noStation[2] -cnotmatch 'DOCKED flag = false') {
        Write-Host "--dock-test: no-station block must state the flag is unset, got [$($noStation[2])]" -ForegroundColor Red
        $bad = 1
    }
    $hostile = @($tagged | Where-Object { $_.StartsWith('hostile:') })
    if ($hostile.Count -ne 4) {
        Write-Host "--dock-test: hostile block has $($hostile.Count) lines, expected exactly 4" -ForegroundColor Red
        $bad = 1
    }
    elseif ($hostile[3] -cnotmatch 'outcome death') {
        Write-Host "--dock-test: hostile block must end with a death outcome, got [$($hostile[3])]" -ForegroundColor Red
        $bad = 1
    }
    if ($bad -eq 0) {
        Write-Host '--dock-test: 10 tagged lines (3 aimed + 3 no-station + 4 hostile), status anchor last, exit 0'
    }
    $global:LASTEXITCODE = $bad
}

Step 'dock-help' {
    $res = Invoke-App @('--help')
    if ($res.Error) {
        Write-Host "--help: $($res.Error)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    if ($res.Code -ne 0) {
        Write-Host "--help: exit $($res.Code), expected 0" -ForegroundColor Red
        if ($res.Err) { Write-Host $res.Err }
        $global:LASTEXITCODE = 1
        return
    }
    if ($res.Out -cnotmatch '--dock') {
        Write-Host "--help: usage does not mention --dock" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    if ($res.Out -cnotmatch '--dock-test') {
        Write-Host "--help: usage does not mention --dock-test" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host '--help: mentions --dock and --dock-test, exit 0'
    $global:LASTEXITCODE = 0
}

Step 'keyboard-unchanged' {
    $exe = Join-Path $root 'target\debug\elite_app.exe'
    if (-not (Test-Path $exe)) {
        Write-Host 'target/debug/elite_app.exe not found' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $tmp = Join-Path $root 'target\tmp'
    if (-not (Test-Path $tmp)) { New-Item -ItemType Directory -Path $tmp -Force | Out-Null }
    $inFile = Join-Path $tmp 't09b_keyboard_in.txt'
    $outFile = Join-Path $tmp 't09b_keyboard_out.txt'
    $errFile = Join-Path $tmp 't09b_keyboard_err.txt'
    [System.IO.File]::WriteAllText($inFile, "status`nquit`n", (New-Object System.Text.UTF8Encoding($false)))
    Remove-Item $outFile, $errFile -ErrorAction SilentlyContinue
    $code = 1
    $text = ''
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--play' -WorkingDirectory $root `
            -RedirectStandardInput $inFile -RedirectStandardOutput $outFile `
            -RedirectStandardError $errFile -PassThru -NoNewWindow
        try { $proc.EnableRaisingEvents = $true } catch { }
        if (-not $proc.WaitForExit(15000)) {
            try { $proc.Kill() } catch { }
            Write-Host 'elite_app --play did not exit within 15s (killed)' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        $code = $null
        try { $code = $proc.ExitCode } catch { }
        if (Test-Path $outFile) { $text = [string](Get-Content $outFile -Raw -Encoding UTF8) }
        if ($null -eq $code) {
            # PS 5.1 race, same read-only fallback as Invoke-App: feed the same
            # stdin lines through the pipe and read $LASTEXITCODE.
            $combined = (@('status', 'quit') | & $exe --play 2>&1 | Out-String)
            $fallback = $LASTEXITCODE
            if ($null -eq $fallback) {
                Write-Host 'keyboard-unchanged: exit code is not readable' -ForegroundColor Red
                $global:LASTEXITCODE = 1
                return
            }
            $code = [int]$fallback
            $text = $combined
        }
        if ([int]$code -ne 0) {
            if (Test-Path $errFile) { Write-Host ([string](Get-Content $errFile -Raw -Encoding UTF8)) }
            Write-Host "elite_app --play exited with $code" -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        if ($text -cnotmatch 'Lave') {
            Write-Host 'keyboard-unchanged: no "Lave" in status output' -ForegroundColor Red
            Write-Host $text
            $global:LASTEXITCODE = 1
            return
        }
        if ($text -cnotmatch 'Cr') {
            Write-Host 'keyboard-unchanged: no "Cr" (credits) in status output' -ForegroundColor Red
            Write-Host $text
            $global:LASTEXITCODE = 1
            return
        }
        Write-Host 'keyboard-unchanged: status printed Lave + Cr, quit exited cleanly'
    }
    catch {
        Write-Host "keyboard-unchanged error: $($_.Exception.Message)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    finally {
        if ($proc) { try { if (-not $proc.HasExited) { $proc.Kill() } } catch { } }
    }
    $global:LASTEXITCODE = 0
}

Step 'regressions' {
    # T05..T09-A are one step: the contract fixes the total at 12 steps. Each
    # script is run sequentially in its own powershell.exe; the first non-zero
    # exit fails the step and the output tail is printed for the reviewer.
    $names = @('T05_VERIFY.ps1', 'T06_VERIFY.ps1', 'T07_VERIFY.ps1', 'T08_VERIFY.ps1', 'T09_VERIFY.ps1')
    foreach ($name in $names) {
        $script = Join-Path $root (Join-Path 'docs\tasks' $name)
        if (-not (Test-Path $script)) {
            Write-Host "$name not found" -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        $out = (& powershell -NoProfile -ExecutionPolicy Bypass -File $script 2>&1 | Out-String)
        $code = $LASTEXITCODE
        if ($code -ne 0) {
            Write-Host $out
            Write-Host "$name regression failed (exit $code)" -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        Write-Host "$name still ACCEPT"
    }
    Write-Host 'T05, T06, T07, T08, T09-A regressions all ACCEPT'
    $global:LASTEXITCODE = 0
}

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T09B ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T09B REJECT: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }