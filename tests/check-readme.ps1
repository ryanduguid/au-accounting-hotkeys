# Copyright 2026 Ryan Duguid
# SPDX-License-Identifier: Apache-2.0

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

# The README's Start steps name the release zip; it must be the version CITATION.cff declares,
# and CITATION.cff's license-url must match that tag, as release.yml checks.
$citation = Get-Content -LiteralPath (Join-Path $root 'CITATION.cff') -Raw
if ($citation -notmatch '(?m)^version:\s*[''"]?(\d+\.\d+\.\d+)[''"]?\s*$') { throw 'CITATION.cff declares no version.' }
$version = $Matches[1]
$expectedLicenseUrl = "https://github.com/ryanduguid/au-accounting-hotkeys/blob/v$version/LICENSE"
if ($citation -notmatch '(?m)^license-url:\s*[''"]?([^\s''"]+)[''"]?\s*$' -or $Matches[1] -cne $expectedLicenseUrl) {
    throw "CITATION.cff license-url must be $expectedLicenseUrl."
}
$expected = 'au-accounting-hotkeys-v' + $version + '.zip'
$readme = Get-Content -LiteralPath (Join-Path $root 'README.md') -Raw
$names = @([regex]::Matches($readme, 'au-accounting-hotkeys-v[^\s`]*\.zip') | ForEach-Object Value)
if ($names.Count -eq 0) { throw ('README.md does not name ' + $expected + '.') }
$wrong = @($names | Where-Object { $_ -cne $expected } | Sort-Object -Unique)
if ($wrong.Count -gt 0) { throw ('README.md names ' + ($wrong -join ', ') + '; CITATION.cff declares ' + $expected + '.') }

# The Start steps must link the release that holds that zip: a moving 'latest' link would pair the
# next release's page with this version's file names.
if ($readme -notmatch '(?ms)^## Start\r?\n(.*?)(?=^## )') { throw 'README.md has no Start section.' }
$start = $Matches[1]
$releaseUrl = 'https://github.com/ryanduguid/au-accounting-hotkeys/releases/'
$links = @([regex]::Matches($start, [regex]::Escape($releaseUrl) + '[^\s)]*') | ForEach-Object Value | Sort-Object -Unique)
if ($links.Count -ne 1 -or $links[0] -cne ($releaseUrl + 'tag/v' + $version)) {
    throw ('README.md Start links ' + ($links -join ', ') + '; CITATION.cff declares ' + $releaseUrl + 'tag/v' + $version + '.')
}
foreach ($asset in @($expected, 'SHA256SUMS')) {
    if (-not $start.Contains($asset)) { throw ('README.md Start does not name ' + $asset + '.') }
}

# docs/security.md's 'Verify a download' commands must verify that same release, from this
# repository's release workflow, so they can be pasted as they stand.
$security = Get-Content -LiteralPath (Join-Path $root 'docs/security.md') -Raw
if ($security -notmatch '(?ms)^## Verify a download\r?\n(.*?)(?=^## )') { throw 'docs/security.md has no Verify a download section.' }
$verify = $Matches[1]
$tags = @([regex]::Matches($verify, '\bv\d+\.\d+\.\d+\b') | ForEach-Object Value | Sort-Object -Unique)
if ($tags.Count -ne 1 -or $tags[0] -cne "v$version") {
    throw ('docs/security.md verifies ' + ($tags -join ', ') + '; CITATION.cff declares v' + $version + '.')
}
foreach ($required in @(
        ('.\' + $expected), ('.\au-accounting-hotkeys-v' + $version + '.sigstore.json'),
        '--repo ryanduguid/au-accounting-hotkeys',
        '--signer-workflow ryanduguid/au-accounting-hotkeys/.github/workflows/release.yml',
        ('--source-ref refs/tags/v' + $version))) {
    if (-not $verify.Contains($required)) { throw ('docs/security.md Verify a download lacks ' + $required + '.') }
}
if (-not (Test-Path -LiteralPath (Join-Path $root '.github/workflows/release.yml') -PathType Leaf)) {
    throw 'docs/security.md names .github/workflows/release.yml, which does not exist.'
}

# The example hotstrings are text an accountant may paste to a client, so they must not state the
# retired quarterly super due date (replaced by Payday Super from 1 July 2026).
function Test-NoQuarterEndSuperDate([string]$Text) { $Text -notmatch '(?i)28 days|after quarter[ -]end|quarter[ -]end.{0,40}\bdue\b|\bdue\b.{0,40}quarter[ -]end' }
if (Test-NoQuarterEndSuperDate 'Superannuation guarantee for [quarter] is due 28 days after quarter end.') { throw 'Quarter-end super control failed.' }
if (-not (Test-NoQuarterEndSuperDate 'Please confirm the date and amount of each super guarantee payment.')) { throw 'Quarter-end super negative control failed.' }
foreach ($hotstringRel in @('examples/Accounting-hotstrings.ahk', 'snippets/Fiscal-periods.ahk')) {
    if (-not (Test-NoQuarterEndSuperDate (Get-Content -LiteralPath (Join-Path $root $hotstringRel) -Raw))) {
        throw ($hotstringRel + ' states a quarter-end super due date; superannuation guarantee is due within 7 business days of payday from 1 July 2026.')
    }
}
