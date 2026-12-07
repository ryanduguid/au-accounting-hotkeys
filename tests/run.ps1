# Copyright 2026 Ryan Duguid
# SPDX-License-Identifier: Apache-2.0

param(
    [string]$AutoHotkey = 'C:\Program Files\AutoHotkey\v2\AutoHotkey64.exe',
    [switch]$UI
)

$ErrorActionPreference = 'Stop'
# Repository checks are Rust; the crate's rust-toolchain.toml applies from its folder.
Push-Location (Join-Path $PSScriptRoot '../tools/check-triggers')
try {
    & cargo run --locked --release --quiet -- boundaries --quiet ../..
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo run --locked --release --quiet -- readme ../..
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo run --locked --release --quiet -- triggers ../..
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally { Pop-Location }
$runDirectory = Join-Path ([IO.Path]::GetTempPath()) ('au-accounting-hotkeys-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $runDirectory | Out-Null
$stdoutPath = Join-Path $runDirectory 'stdout.txt'
$stderrPath = Join-Path $runDirectory 'stderr.txt'
$testPath = Join-Path $PSScriptRoot 'test.ahk'
$arguments = @('/ErrorStdOut', ('"' + $testPath + '"'))
if ($UI) { $arguments += '--ui' }
# A loaded desktop slows the tests; the cap still kills a hung run.
$timeoutSeconds = 60

try {
    $process = Start-Process -FilePath $AutoHotkey -ArgumentList $arguments -WindowStyle Hidden -PassThru -RedirectStandardOutput $stdoutPath -RedirectStandardError $stderrPath
    $null = $process.Handle
    if (-not $process.WaitForExit($timeoutSeconds * 1000)) {
        Stop-Process -InputObject $process -ErrorAction SilentlyContinue
        $null = $process.WaitForExit(5000)
        Get-Content -LiteralPath $stdoutPath, $stderrPath -ErrorAction SilentlyContinue
        throw "AutoHotkey tests exceeded $timeoutSeconds seconds."
    }
    $process.WaitForExit()
    $stdout = Get-Content -LiteralPath $stdoutPath -Raw
    $stderr = Get-Content -LiteralPath $stderrPath -Raw
    if ($stdout) { Write-Output $stdout.TrimEnd() }
    if ($stderr) { Write-Output $stderr.TrimEnd() }
    if ($null -eq $process.ExitCode) { throw 'AutoHotkey exit status was unavailable.' }
    if ($process.ExitCode -ne 0) { exit $process.ExitCode }
    if ($stderr -or $stdout -notmatch '^PASS: \d+ checks\s*$') {
        throw 'AutoHotkey did not report a successful test run.'
    }
} finally {
    try {
        [IO.File]::Delete($stdoutPath)
        [IO.File]::Delete($stderrPath)
        [IO.Directory]::Delete($runDirectory)
    } catch {
        Write-Warning "Could not clean the AutoHotkey test directory: $($_.Exception.Message)"
    }
}
exit 0
