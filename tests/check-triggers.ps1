# Copyright 2026 Ryan Duguid
# SPDX-License-Identifier: Apache-2.0

$ErrorActionPreference = 'Stop'

# Fails on 2 hotstring collisions in the .ahk files this repository ships under
# snippets and examples (https://www.autohotkey.com/docs/v2/Hotstrings.htm):
# - A duplicate abbreviation. A repeat that differs only by case, or that also
#   differs by the C or ? options, is a hotstring variant, and only the one
#   defined earliest fires when both are eligible. The picker refuses a repeat
#   ignoring case, so any repeat is an error here.
# - An immediate (*) abbreviation that is a prefix of a later one. It fires as
#   soon as its last character is typed, so the later, longer abbreviation can
#   never complete.
# An abbreviation without * waits for an ending character, so a shorter one
# before a longer one does not collide.

function ConvertTo-Triggers([string]$Source) {
    $order = 0
    foreach ($rawLine in ($Source -split "\r?\n")) {
        # The picker trims each line before reading it (snippets.ahk), and AutoHotkey accepts an indented hotstring.
        $line = $rawLine.TrimStart(" `t")
        # A form this check cannot judge fails loudly, so a later use extends the check instead of passing unread.
        if ($line -match '(?i)^#HotIf') { throw 'Trigger check cannot judge #HotIf: extend the check before using it.' }
        if ($line -notmatch '^:' -and $line -match '^[^;]*\bHotstring\s*\(') { throw 'Trigger check cannot judge a Hotstring() call: extend the check before using one.' }
        if ($line -match '^\(') { throw 'Trigger check cannot judge a continuation section: extend the check before using one.' }
        if ($line -match '^/\*') { throw 'Trigger check cannot judge a block comment: extend the check before using one.' }
        $match = [regex]::Match($line, '^:([^:]*):((?:[^`:]|`.|:(?!:))+?)::')
        if (-not $match.Success) { continue }
        $order++
        $options = $match.Groups[1].Value
        [pscustomobject]@{
            Order     = $order
            Name      = $match.Groups[2].Value
            Immediate = $options -match '(?i)\*(?!0)'
            Sensitive = $options -match '(?i)C(?!0)'
        }
    }
}

function Find-TriggerCollisions([string]$Source) {
    $triggers = @(ConvertTo-Triggers $Source)
    for ($later = 1; $later -lt $triggers.Count; $later++) {
        for ($earlier = 0; $earlier -lt $later; $earlier++) {
            $first = $triggers[$earlier]; $second = $triggers[$later]
            if ($first.Name -ieq $second.Name) {
                'duplicate abbreviation ' + $second.Name + ' (entry ' + $second.Order + ' repeats entry ' + $first.Order + ')'
            } elseif ($first.Immediate -and $second.Name.Length -gt $first.Name.Length) {
                $comparison = if ($first.Sensitive) { 'Ordinal' } else { 'OrdinalIgnoreCase' }
                if ($second.Name.StartsWith($first.Name, [StringComparison]::$comparison)) {
                    'immediate abbreviation ' + $first.Name + ' (entry ' + $first.Order + ') fires before ' + $second.Name + ' (entry ' + $second.Order + ') can complete'
                }
            }
        }
    }
}

# Positive controls show that each rule rejects what it claims to.
$bad = @(
    ":*:btw::by the way`n:*:btw::back to work",
    ":T:fye::30/06`n:T:FYE::30/06",
    ":*:gst::GST`n::gst::GST again",
    ":*:ab::x`n:*:abc::y",
    ":*:ab::x`n::ABC::y",
    ":*C:ab::x`n:T:abc::y"
)
foreach ($source in $bad) {
    if (@(Find-TriggerCollisions $source).Count -eq 0) { throw ('Trigger positive control failed: ' + $source) }
}
$good = @(
    ":T:ab::x`n:T:abc::y",
    ":*:abc::x`n:*:ab::y",
    ":*:ab::x`n:T:b::y",
    ":*C:ab::x`n:T:ABC::y",
    ":*0:ab::x`n:T:abc::y"
)
foreach ($source in $good) {
    if (@(Find-TriggerCollisions $source).Count -ne 0) { throw ('Trigger negative control failed: ' + $source) }
}

# A check that finds nothing proves nothing, so no files or no triggers is a failure.
function Test-TriggerFolders([string]$Root) {
    $files = @(foreach ($folder in 'snippets', 'examples') {
        $path = Join-Path $Root $folder
        if (Test-Path -LiteralPath $path) { Get-ChildItem -LiteralPath $path -Filter '*.ahk' -File }
    })
    if ($files.Count -eq 0) { throw 'Trigger check found no .ahk files under snippets or examples.' }
    $triggerCount = 0
    $sources = @()
    foreach ($file in $files) {
        $source = Get-Content -LiteralPath $file.FullName -Raw -Encoding utf8
        $collisions = @(Find-TriggerCollisions $source)
        if ($collisions.Count -gt 0) { throw ($file.Name + ': ' + ($collisions -join '; ')) }
        $triggerCount += @(ConvertTo-Triggers $source).Count
        $sources += $source
    }
    if ($triggerCount -eq 0) { throw 'Trigger check found no hotstrings in the .ahk files it scanned.' }
    if ($sources.Count -gt 1) {
        $cross = @(Find-TriggerCollisions ($sources -join "`n"))
        if ($cross.Count -gt 0) { throw ('cross-file triggers: ' + ($cross -join '; ')) }
    }
    [pscustomobject]@{ Files = $files.Count; Triggers = $triggerCount }
}

function Assert-TriggerCheckFails([string]$Description, [hashtable]$Files, [string]$Message) {
    $temp = Join-Path ([IO.Path]::GetTempPath()) ('au-triggers-' + [guid]::NewGuid())
    New-Item -ItemType Directory -Path (Join-Path $temp 'snippets') | Out-Null
    try {
        foreach ($name in $Files.Keys) { Set-Content -LiteralPath (Join-Path $temp ('snippets/' + $name)) -Value $Files[$name] -Encoding utf8 }
        $failure = $null
        try { $null = Test-TriggerFolders $temp } catch { $failure = $_.Exception.Message }
        if ($null -eq $failure) { throw ('Trigger check passed but should fail: ' + $Description) }
        if ($failure -notmatch $Message) { throw ('Trigger check failed for the wrong reason (' + $Description + '): ' + $failure) }
    } finally { Remove-Item -LiteralPath $temp -Recurse -Force }
}
Assert-TriggerCheckFails 'no .ahk files' @{ 'note.txt' = 'text' } 'no \.ahk files'
Assert-TriggerCheckFails 'an .ahk file with no hotstrings' @{ 'none.ahk' = '; nothing here' } 'no hotstrings'
Assert-TriggerCheckFails 'a duplicate in a scanned file' @{ 'dup.ahk' = ":T:a::x`n:T:A::y" } 'duplicate abbreviation'
Assert-TriggerCheckFails 'an indented duplicate' @{ 'indent.ahk' = ":T:zza::x`n  :T:zza::y" } 'duplicate abbreviation'
Assert-TriggerCheckFails 'a prefix collision in a scanned file' @{ 'prefix.ahk' = ":*:ab::x`n:*:abc::y" } 'immediate abbreviation'
Assert-TriggerCheckFails 'a #HotIf line' @{ 'hotif.ahk' = ":T:a::x`n#HotIf WinActive('a')`n:T:a::y" } '#HotIf'
Assert-TriggerCheckFails 'a Hotstring() call' @{ 'call.ahk' = ":T:a::x`nHotstring(':T:b', 'y')" } 'Hotstring\(\) call'
Assert-TriggerCheckFails 'a continuation section' @{ 'section.ahk' = ":T:a::x`n(`n:T:a::y`n)" } 'continuation section'
Assert-TriggerCheckFails 'a block comment' @{ 'block.ahk' = ":T:a::x`n/*`n:T:a::y`n*/" } 'block comment'
Assert-TriggerCheckFails 'a duplicate across files' @{ 'a.ahk' = ':T:dup::x'; 'b.ahk' = ':T:DUP::y' } 'duplicate abbreviation'

$root = Split-Path -Parent $PSScriptRoot
$result = Test-TriggerFolders $root
# The expected counts come from walking the folders and counting lines by a different test (trimmed
# text starts with ':' and holds '::'), not the parser's regex. tests/expanded.ahk separately counts
# the same file with the picker's own reader.
$walked = @('snippets', 'examples' | ForEach-Object { Join-Path $root $_ } | Where-Object { Test-Path -LiteralPath $_ } |
    ForEach-Object { [IO.Directory]::EnumerateFiles($_, '*.ahk') })
$walkedLines = @($walked | ForEach-Object { [IO.File]::ReadAllLines($_) } | Where-Object { $_.TrimStart(" `t").StartsWith(':') -and $_.Contains('::') })
if ($walked.Count -eq 0 -or $result.Files -ne $walked.Count) { throw ('Trigger check scanned ' + $result.Files + ' files; the folders hold ' + $walked.Count + '.') }
if ($walkedLines.Count -eq 0 -or $result.Triggers -ne $walkedLines.Count) { throw ('Trigger check read ' + $result.Triggers + ' hotstrings; the files hold ' + $walkedLines.Count + '.') }
Write-Output ('Hotstring triggers checked: ' + $result.Triggers + ' in ' + $result.Files + ' files; controls verified')
