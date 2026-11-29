# T08 acceptance (run by the reviewer)
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T08_VERIFY.ps1"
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
        'docs/tasks/T08_voice.md',
        'docs/tasks/T08_VERIFY.ps1',
        'docs/tasks/voice_bridge.py',
        'docs/tasks/T08_phrases.txt',
        'crates/elite_app/src/voice.rs',
        'crates/elite_app/tests/voice.rs',
        'docs/STATUS.md'
    )
    $missing = @($expect | Where-Object { -not (Test-Path $_) })
    if ($missing.Count -gt 0) { Write-Host "MISSING: $($missing -join ', ')" -ForegroundColor Red; $global:LASTEXITCODE = 1 }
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
    # std::net / std::thread / std::sync / std::mpsc are allowed for the voice
    # server: they belong to std, not to external crates.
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
    if (-not (Test-Path 'target/debug/elite_app.exe')) {
        Write-Host 'target/debug/elite_app.exe not found after build' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'elite_app built'
    $global:LASTEXITCODE = 0
}

# ---- voice steps are inserted here ----
#
# Encoding note: this file is UTF-8 without BOM. Windows PowerShell 5.1 decodes a
# BOM-less script with the ANSI code page (cp1251 on this host), so a Cyrillic
# literal would arrive double-encoded. The only non-ASCII expected line of
# bridge-dry-run is therefore taken from docs/tasks/T08_phrases.txt, which is
# read explicitly as UTF-8.
#
# Process note: the exit code of a -PassThru process is only readable after
# EnableRaisingEvents is set; it is always checked for $null before use.

Step 'voice-tests' {
    $out = (cargo test -p elite_app --test voice 2>&1) -join "`n"
    $code = $LASTEXITCODE
    $match = [regex]::Match($out, 'test result: ok\.\s+(\d+) passed')
    if ($code -ne 0) {
        Write-Host $out
        Write-Host "cargo test -p elite_app --test voice failed (exit $code)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    if (-not $match.Success) {
        Write-Host $out
        Write-Host "voice tests: no 'test result: ok. N passed' line" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $passed = [int]$match.Groups[1].Value
    if ($passed -lt 5) {
        Write-Host "voice tests: $passed passed, need >= 5" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host "voice tests: $passed passed (need >= 5)"
    $global:LASTEXITCODE = 0
}

Step 'bridge-dry-run' {
    $tmp = Join-Path $root 'target\tmp'
    if (-not (Test-Path $tmp)) { New-Item -ItemType Directory -Path $tmp -Force | Out-Null }
    $python = 'C:\Users\Darlock\Desktop\Elit NEW\_setup\voice\venv\Scripts\python.exe'
    if (-not (Test-Path $python)) { $python = 'python' }
    $phrases = Join-Path $root 'docs\tasks\T08_phrases.txt'
    $outFile = Join-Path $tmp 't08_bridge_out.txt'
    $errFile = Join-Path $tmp 't08_bridge_err.txt'
    Remove-Item $outFile, $errFile -ErrorAction SilentlyContinue
    $proc = $null
    try {
        $proc = Start-Process -FilePath $python -ArgumentList 'docs\tasks\voice_bridge.py --dry-run' `
            -WorkingDirectory $root -RedirectStandardInput $phrases `
            -RedirectStandardOutput $outFile -RedirectStandardError $errFile -PassThru -NoNewWindow
    }
    catch {
        Write-Host "cannot start python ($python): $($_.Exception.Message)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    try { $proc.EnableRaisingEvents = $true } catch { }
    if (-not $proc.WaitForExit(60000)) {
        try { $proc.Kill() } catch { }
        Write-Host 'voice_bridge.py --dry-run timed out after 60s' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $code = $null
    try { $code = $proc.ExitCode } catch { }
    if ($null -eq $code) {
        Write-Host 'voice_bridge.py --dry-run: exit code is not readable' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    if ($code -ne 0) {
        if (Test-Path $errFile) { Write-Host (Get-Content $errFile -Raw -Encoding UTF8) }
        Write-Host "voice_bridge.py --dry-run failed (exit $code)" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $phraseLines = @(Get-Content $phrases -Encoding UTF8)
    if ($phraseLines.Count -ne 21) {
        Write-Host "T08_phrases.txt: $($phraseLines.Count) lines, expected 21" -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $unknown = $phraseLines[20].Trim()
    $expected = @(
        'ecm', 'missile', 'missile', 'fire', 'dock', 'dock', 'jump 7', 'jump 10',
        'buy 3 2', 'buy 1 4', 'repair', 'market', 'status', 'save elite.sav',
        'dock', 'fire', 'missile', 'jump 5', 'buy 3 2', 'repair'
    )
    $expected += ('voice: unknown phrase "' + $unknown + '"')
    $actual = @(Get-Content $outFile -Encoding UTF8)
    $bad = 0
    if ($actual.Count -ne $expected.Count) {
        Write-Host "bridge-dry-run: got $($actual.Count) lines, expected $($expected.Count)" -ForegroundColor Red
        $bad = 1
    }
    $limit = $actual.Count
    if ($expected.Count -lt $limit) { $limit = $expected.Count }
    for ($i = 0; $i -lt $limit; $i++) {
        if ($actual[$i] -cne $expected[$i]) {
            Write-Host ("bridge-dry-run: line {0}: expected [{1}] got [{2}]" -f ($i + 1), $expected[$i], $actual[$i]) -ForegroundColor Red
            $bad = 1
        }
    }
    if ($bad -ne 0) {
        $global:LASTEXITCODE = 1
        return
    }
    Write-Host 'bridge-dry-run: 21 lines match the expected command sequence'
    $global:LASTEXITCODE = 0
}

Step 'keyboard-smoke' {
    $tmp = Join-Path $root 'target\tmp'
    if (-not (Test-Path $tmp)) { New-Item -ItemType Directory -Path $tmp -Force | Out-Null }
    $exe = Join-Path $root 'target\debug\elite_app.exe'
    if (-not (Test-Path $exe)) {
        Write-Host 'target/debug/elite_app.exe not found' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $inFile = Join-Path $tmp 't08_keyboard_in.txt'
    $outFile = Join-Path $tmp 't08_keyboard_out.txt'
    $errFile = Join-Path $tmp 't08_keyboard_err.txt'
    [System.IO.File]::WriteAllText($inFile, "status`nquit`n", (New-Object System.Text.UTF8Encoding($false)))
    Remove-Item $outFile, $errFile -ErrorAction SilentlyContinue
    $code = 1
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--play' -WorkingDirectory $root `
            -RedirectStandardInput $inFile -RedirectStandardOutput $outFile `
            -RedirectStandardError $errFile -PassThru -NoNewWindow
        try { $proc.EnableRaisingEvents = $true } catch { }
        if (-not $proc.WaitForExit(15000)) {
            try { $proc.Kill() } catch { }
            Write-Host 'elite_app.exe --play did not exit within 15s (killed)' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        $code = $null
        try { $code = $proc.ExitCode } catch { }
        $text = ''
        if (Test-Path $outFile) { $text = [string](Get-Content $outFile -Raw -Encoding UTF8) }
        if ($null -eq $code) {
            Write-Host 'keyboard-smoke: exit code is not readable' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        if ($code -ne 0) {
            if (Test-Path $errFile) { Write-Host (Get-Content $errFile -Raw -Encoding UTF8) }
            Write-Host "elite_app.exe --play exited with $code" -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        if ($text -notmatch 'Lave') {
            Write-Host 'keyboard-smoke: no "Lave" in status output' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        if ($text -notmatch 'Cr') {
            Write-Host 'keyboard-smoke: no "Cr" (credits) in status output' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        Write-Host 'keyboard-smoke: status printed Lave + Cr, quit exited cleanly'
        $code = 0
    }
    catch {
        Write-Host "keyboard-smoke error: $($_.Exception.Message)" -ForegroundColor Red
        $code = 1
    }
    finally {
        if ($proc) { try { if (-not $proc.HasExited) { $proc.Kill() } } catch { } }
    }
    $global:LASTEXITCODE = $code
}

Step 'voice-degrade' {
    $tmp = Join-Path $root 'target\tmp'
    if (-not (Test-Path $tmp)) { New-Item -ItemType Directory -Path $tmp -Force | Out-Null }
    $exe = Join-Path $root 'target\debug\elite_app.exe'
    if (-not (Test-Path $exe)) {
        Write-Host 'target/debug/elite_app.exe not found' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $inFile = Join-Path $tmp 't08_degrade_in.txt'
    $outFile = Join-Path $tmp 't08_degrade_out.txt'
    $errFile = Join-Path $tmp 't08_degrade_err.txt'
    [System.IO.File]::WriteAllText($inFile, "quit`n", (New-Object System.Text.UTF8Encoding($false)))
    Remove-Item $outFile, $errFile -ErrorAction SilentlyContinue
    $code = 1
    $listener = $null
    $proc = $null
    try {
        $listener = New-Object System.Net.Sockets.TcpListener([System.Net.IPAddress]::Loopback, 47890)
        $listener.Start()
        Write-Host 'port 47890 is held by this step (degrade expected)'
        $proc = Start-Process -FilePath $exe -ArgumentList '--voice' -WorkingDirectory $root `
            -RedirectStandardInput $inFile -RedirectStandardOutput $outFile `
            -RedirectStandardError $errFile -PassThru -NoNewWindow
        try { $proc.EnableRaisingEvents = $true } catch { }
        if (-not $proc.WaitForExit(15000)) {
            try { $proc.Kill() } catch { }
            Write-Host 'elite_app.exe --voice did not exit within 15s (killed)' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        $code = $null
        try { $code = $proc.ExitCode } catch { }
        $text = ''
        if (Test-Path $outFile) { $text = [string](Get-Content $outFile -Raw -Encoding UTF8) }
        if ($null -eq $code) {
            Write-Host 'voice-degrade: exit code is not readable' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        if ($code -ne 0) {
            if (Test-Path $errFile) { Write-Host (Get-Content $errFile -Raw -Encoding UTF8) }
            Write-Host "elite_app.exe --voice (busy port) exited with $code" -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        if ($text -notmatch 'voice: unavailable') {
            Write-Host 'voice-degrade: output has no "voice: unavailable"' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        Write-Host 'voice-degrade: busy port -> voice: unavailable, stdin loop still works'
        $code = 0
    }
    catch {
        Write-Host "voice-degrade error: $($_.Exception.Message)" -ForegroundColor Red
        $code = 1
    }
    finally {
        if ($proc) { try { if (-not $proc.HasExited) { $proc.Kill() } } catch { } }
        if ($listener) { try { $listener.Stop() } catch { } }
    }
    $global:LASTEXITCODE = $code
}

Step 'voice-smoke' {
    $tmp = Join-Path $root 'target\tmp'
    if (-not (Test-Path $tmp)) { New-Item -ItemType Directory -Path $tmp -Force | Out-Null }
    $exe = Join-Path $root 'target\debug\elite_app.exe'
    if (-not (Test-Path $exe)) {
        Write-Host 'target/debug/elite_app.exe not found' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $inFile = Join-Path $tmp 't08_smoke_in.txt'
    $outFile = Join-Path $tmp 't08_smoke_out.txt'
    $errFile = Join-Path $tmp 't08_smoke_err.txt'
    [System.IO.File]::WriteAllText($inFile, '', (New-Object System.Text.UTF8Encoding($false)))
    Remove-Item $outFile, $errFile -ErrorAction SilentlyContinue
    $code = 1
    $probe = $null
    $busy = $false
    try {
        $probe = New-Object System.Net.Sockets.TcpListener([System.Net.IPAddress]::Loopback, 47890)
        $probe.Start()
    }
    catch { $busy = $true }
    finally { if ($probe) { try { $probe.Stop() } catch { } } }
    if ($busy) {
        Write-Host 'voice-smoke: port 47890 is already in use, cannot test the voice server' -ForegroundColor Red
        $global:LASTEXITCODE = 1
        return
    }
    $proc = $null
    $client = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--voice' -WorkingDirectory $root `
            -RedirectStandardInput $inFile -RedirectStandardOutput $outFile `
            -RedirectStandardError $errFile -PassThru -NoNewWindow
        try { $proc.EnableRaisingEvents = $true } catch { }
        $deadline = (Get-Date).AddSeconds(10)
        while (-not $client -and (Get-Date) -lt $deadline) {
            try { $client = New-Object System.Net.Sockets.TcpClient('127.0.0.1', 47890) }
            catch { Start-Sleep -Milliseconds 200 }
        }
        if (-not $client) {
            Write-Host 'voice-smoke: cannot connect to 127.0.0.1:47890 within 10s' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        $stream = $client.GetStream()
        $payload = [System.Text.Encoding]::UTF8.GetBytes("dock`n")
        $stream.Write($payload, 0, $payload.Length)
        $stream.Flush()
        Start-Sleep -Milliseconds 400
        $payload = [System.Text.Encoding]::UTF8.GetBytes("quit`n")
        $stream.Write($payload, 0, $payload.Length)
        $stream.Flush()
        try { $client.Close() } catch { }
        if (-not $proc.WaitForExit(15000)) {
            try { $proc.Kill() } catch { }
            Write-Host 'elite_app.exe --voice did not exit within 15s after TCP quit (killed)' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        $code = $null
        try { $code = $proc.ExitCode } catch { }
        $text = ''
        if (Test-Path $outFile) { $text = [string](Get-Content $outFile -Raw -Encoding UTF8) }
        if ($null -eq $code) {
            Write-Host 'voice-smoke: exit code is not readable' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        if ($code -ne 0) {
            if (Test-Path $errFile) { Write-Host (Get-Content $errFile -Raw -Encoding UTF8) }
            Write-Host "elite_app.exe --voice exited with $code" -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        if ($text -notmatch 'voice: listening on 127\.0\.0\.1:47890') {
            Write-Host 'voice-smoke: output has no "voice: listening on 127.0.0.1:47890"' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        if ($text -notmatch 'DOCKED') {
            Write-Host 'voice-smoke: TCP "dock" produced no DOCKED' -ForegroundColor Red
            $global:LASTEXITCODE = 1
            return
        }
        Write-Host 'voice-smoke: listening banner + TCP dock -> DOCKED + TCP quit exited cleanly'
        $code = 0
    }
    catch {
        Write-Host "voice-smoke error: $($_.Exception.Message)" -ForegroundColor Red
        $code = 1
    }
    finally {
        if ($client) { try { $client.Close() } catch { } }
        if ($proc) { try { if (-not $proc.HasExited) { $proc.Kill() } } catch { } }
    }
    $global:LASTEXITCODE = $code
}

Step 't05-regression' {
    $out = (powershell -NoProfile -ExecutionPolicy Bypass -File 'docs\tasks\T05_VERIFY.ps1' 2>&1 | Out-String)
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
    $out = (powershell -NoProfile -ExecutionPolicy Bypass -File 'docs\tasks\T06_VERIFY.ps1' 2>&1 | Out-String)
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
    $out = (powershell -NoProfile -ExecutionPolicy Bypass -File 'docs\tasks\T07_VERIFY.ps1' 2>&1 | Out-String)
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

Write-Host "`n===== SUMMARY =====" -ForegroundColor Cyan
$results | Format-Table -AutoSize
$failed = @($results | Where-Object { $_.Exit -ne 0 })
if ($failed.Count -eq 0) { Write-Host 'T08 ACCEPT' -ForegroundColor Green; exit 0 }
else { Write-Host "T08 REWORK: $($failed.Step -join ', ')" -ForegroundColor Red; exit 1 }
