# Copyright 2026 Ryan Duguid
# SPDX-License-Identifier: Apache-2.0

param(
    [Parameter(Mandatory)][string]$RuntimeSource,
    [Parameter(Mandatory)][string]$OutputPath,
    [switch]$UI
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$runtime = (Resolve-Path -LiteralPath $RuntimeSource).Path
$head = git -C $runtime rev-parse HEAD
if ($LASTEXITCODE -ne 0 -or $head -cne 'd74cb072e791afa8c6b46d09de9bdb5a7a41e2f6') {
    throw 'Coverage requires the pinned AutoHotkey v2.0.33 source.'
}
$changes = git -C $runtime status --porcelain
if ($LASTEXITCODE -ne 0 -or $changes) { throw 'The AutoHotkey source checkout must be clean.' }
$patch = Join-Path $PSScriptRoot 'coverage/autohotkey-v2.patch'
# The patch has no copied source context and applies only to the exact pinned source.
git -C $runtime apply --index --unidiff-zero $patch
if ($LASTEXITCODE -ne 0) { throw 'The AutoHotkey coverage patch did not apply.' }
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'coverage/coverage_probe.h') -Destination (Join-Path $runtime 'source')

$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$builder = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -find 'MSBuild\Current\Bin\amd64\MSBuild.exe' | Select-Object -First 1
if ($LASTEXITCODE -ne 0 -or !$builder) { throw 'The x64 Visual Studio C++ build tools are required.' }
& $builder (Join-Path $runtime 'AutoHotkeyx.sln') /m:2 /nr:false /p:Configuration=Release /p:Platform=x64 /verbosity:minimal /nologo
if ($LASTEXITCODE -ne 0) { throw 'The instrumented AutoHotkey build failed.' }

$traceDirectory = Join-Path ([IO.Path]::GetTempPath()) ('au-hotkeys-coverage-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $traceDirectory | Out-Null
$previousDirectory = $env:AHK_COVERAGE_DIR
try {
    $env:AHK_COVERAGE_DIR = $traceDirectory
    & (Join-Path $PSScriptRoot 'run.ps1') -AutoHotkey (Join-Path $runtime 'bin/AutoHotkey64.exe') -UI:$UI
    if ($LASTEXITCODE -ne 0) { throw 'The measured AutoHotkey tests failed.' }
} finally {
    $env:AHK_COVERAGE_DIR = $previousDirectory
}

# The root contains the application scripts. The example hotstrings are declarations.
$sources = @(git -C $root ls-files -- ':(top,glob)*.ahk')
if ($LASTEXITCODE -ne 0 -or !$sources.Count) { throw 'Could not enumerate AutoHotkey application scripts.' }
$byPath = @{}
foreach ($source in $sources) {
    $byPath[[IO.Path]::GetFullPath($source, $root)] = @{}
}
foreach ($shard in Get-ChildItem -LiteralPath $traceDirectory -File -Filter '*.lcov') {
    $open = $false
    $points = $null
    foreach ($row in [IO.File]::ReadLines($shard.FullName)) {
        if (!$open -and $row -cmatch '^SF:(.+)$') {
            $points = $byPath[[IO.Path]::GetFullPath($Matches[1])]
            $open = $true
        } elseif ($open -and $row -cmatch '^DA:([1-9][0-9]*),([01])$') {
            if ($null -ne $points) {
                $number = [int]$Matches[1]
                $points[$number] = [Math]::Max([int]$points[$number], [int]$Matches[2])
            }
        } elseif ($open -and $row -ceq 'end_of_record') {
            $open = $false
        } else {
            throw "Invalid coverage record in $($shard.Name)."
        }
    }
    if ($open) { throw "Incomplete coverage record in $($shard.Name)." }
}

$report = [Collections.Generic.List[string]]::new()
foreach ($source in $sources) {
    $points = $byPath[[IO.Path]::GetFullPath($source, $root)]
    if (!$points.Count) { throw "No measured statements in $source." }
    $report.Add("SF:$source")
    foreach ($number in ($points.Keys | Sort-Object)) {
        $report.Add("DA:${number},$($points[$number])")
    }
    $report.Add("LF:$($points.Count)")
    $report.Add("LH:$(@($points.Values | Where-Object { $_ -eq 1 }).Count)")
    $report.Add('end_of_record')
}
[IO.File]::WriteAllLines([IO.Path]::GetFullPath($OutputPath), $report, [Text.UTF8Encoding]::new($false))
