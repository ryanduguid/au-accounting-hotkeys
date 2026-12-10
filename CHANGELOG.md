# Changelog

All notable changes to this repository are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions will follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Numbers in brackets are pull requests.

## [Unreleased]

## [1.4.1] - 2026-12-10

### Changed

- The hotstring trigger check is now a Rust program, `tools/check-triggers`, in place of `tests/check-triggers.ps1`. It applies the same rules and gives the same findings on the shipped scripts, and now rejects a file that is not valid UTF-8, as the picker does; its positive and negative controls are unit tests with full line coverage, uploaded to Codecov under the `check-triggers` flag. `tests/run.ps1` builds and runs it, so the local checks now need rustup. (#113)
- Source boundary (`boundaries`), README/release-metadata (`readme`) and AutoHotkey runtime pin (`runtime-pin`) checks are now subcommands of `tools/check-triggers`, replacing `tests/check-readme.ps1` and `tests/check-runtime-pin.ps1` in CI and `tests/run.ps1` whilst keeping `tests/check-boundaries.ps1` for PowerShell-only IT review. (#116)
- The README's Start steps link the tagged release declared in `CITATION.cff` instead of `releases/latest`, and `tools/check-triggers readme` checks that link alongside the ZIP and `SHA256SUMS` names. (#114)
- `accounting-hotkeys.ahk` derives its default empty Excel entries under `[Hotkeys]` from `ExcelCommands()`, and `tools/check-triggers` deduplicates shared helpers and drops the unused `boundaries --quiet` flag. `docs/it-review.md` removes its dated `Select-String` line count, whilst `check.yml` and `security.yml` remove redundant steps and permissions. (#117)
- The Windows coverage workflow fails if the measured native test run leaves any AutoHotkey statement unexecuted or produces an empty report. (#112)
- `check.yml` checks `llms.txt` with pinned `release-policy` v0.9.0. (#115)
- The README banners under `.github/assets` use platinum (`#E5E4E2`) instead of Ivory (`#FFFFF0`), and the desktop banners centre the wordmark's letters between the frame and the rule. (#110, #111)
- Pinned workflow actions updated to `github/codeql-action` v4.39.5 and `ryanduguid/release-policy` v0.7.0 (`attribution-policy.yml` and `secrets-scan`). (#118, #119)

## [1.4.0] - 2026-12-03

### Added

- `snippets/Fiscal-periods.ahk`: 5 bundled fiscal-period hotstrings (`zzbas1` to `zzbas4` for Australian BAS Q1 to Q4 periods and standard ATO due dates, and `zzfy` for the 1 July to 30 June financial year), covered by `tests/bundled-snippets.expected.txt` and cross-file trigger checks.

## [1.3.0] - 2026-12-01

### Added

- `examples/Accounting-hotstrings.ahk`: 6 example hotstrings, each beginning `zz`, that load in the picker when copied into `snippets.local`. (#89)
- A README section of questions and answers on installing, trigger changes, accidental firing, privacy and removal. (#89)
- `tests/bundled-snippets.expected.txt`: the text each of the 12 bundled snippets expands to for FY 2025-26 Q2, worked out by hand. The tests compare every expansion with it exactly and fail when a bundled snippet has no entry or an entry has no snippet. (#93)

### Changed

- CI tests against AutoHotkey 2.0.33, the release winget now offers. (#90)
- `docs/security.md` verifies the current release, v1.2.0, and `tests/check-readme.ps1` fails when its verification commands name another version or another signer workflow. (#86)
- A weekly `AutoHotkey pin` workflow fails when winget offers a newer AutoHotkey v2 release than CI's pinned runtime. (#90)
- A check fails when 2 hotstring triggers collide. (#85)
- The attribution and secret-scan workflows are pinned to release-policy v0.6.0, and `.githooks/commit-msg` matches the current shared copy. (#91, #92)
- Tests check how hotstring snippets read each escape sequence AutoHotkey documents against what the AutoHotkey running CI makes of the same text, and that a backtick before any other character is still refused. The README lists the escape sequences read. (#88)

### Fixed

- `tests/check-triggers.ps1` scanned 0 files, because `snippets` and `examples` held no `.ahk` file, so it passed whatever hotstrings a script contained. It now fails when it finds no `.ahk` file or no hotstring, tests those failures and the collision rules against temporary files, checks its file and hotstring counts against a separate walk of the folders, and prints the counts in CI. (#89)
- The picker checks a snippet file for a link on the handle it reads, so a file replaced by a symbolic link after the folder is listed is refused instead of read from the link's target. (#87)

## [1.2.0] - 2026-11-25

### Added

- Typo-tolerant picker search: when no command matches exactly, words of 4 or more characters also match with one typo, or 2 for words of 8 or more, closest first.
- `ABNFormatChecked` picker command: formats an ABN with its standard spacing only when its checksum passes. A failed checksum is shown as a notice, with nothing to copy, so the clipboard keeps the original.
- **Add snippet** in the picker: type a trigger and text, and the picker appends them to `snippets.local\Added.ahk` as an escaped AutoHotkey hotstring, reloads and selects the new snippet. A trigger already in use, ignoring case, is refused.
- 6 opt-in Excel formatting shortcuts, each off until given a key under `[Hotkeys]` and active only in `EXCEL.EXE`: accounting number formats with negatives in brackets, thousands, percentages, a date-format cycle starting with `dd/mm/yyyy`, blue inputs and black formulas, and Center Across Selection. They act on the active workbook window through COM; Excel cannot undo them.
- 8 more opt-in Excel shortcuts, each off until given a key: a blue, green and black font colour cycle; autofit column width and row height; increase and decrease indent and decimal places through Excel's own commands, which Ctrl + Z undoes; and a precedent panel that lists the active cell's precedents on any sheet or open workbook, goes to each with the arrow keys and returns to the starting cell on Escape.
- 5 opt-in Excel shortcuts that change values and formulas, each off until given a key: toggle the sign, divide by 1,000 and multiply by 1,000 (each reversed by a second press or the opposite shortcut), and copy formulas to paste them elsewhere without adjusting references.

### Changed

- Relicensed Ryan Duguid's original work under Apache-2.0. Earlier releases keep their original terms. (#71)
- `tests\run.ps1` stops a hung test run after 60 seconds instead of 20, with or without `-UI`, so a busy desktop no longer fails it. (#80, #81)
- `tests\check-readme.ps1` and `.github\workflows\release.yml` check that `CITATION.cff` `license-url` matches the declared `v<version>` tag. (#82, #83)

### Fixed

- `ExcelCopyFormulas` and `ExcelPasteFormulas` refuse multi-area selections and abort without changing anything when a copied formula or overwritten destination cell is a legacy array formula, and `ExcelPasteFormulas` validates destination block dimensions and sheet-edge bounds before writing. (#83)
- `PrecedentPanel` 'Stay here' focuses the navigated target workbook window instead of returning focus to the starting window, and `Close` clears `Window` before destroying the panel. (#83)
- **Add snippet** Edit limits (`Limit41` and `Limit32770` UTF-16 units for CRLF line breaks) keep oversize or 16,385-newline pastes intact so validation refuses them instead of silently truncating. (#83)

## [1.1.0] - 2026-11-18

### Added

- Shifted dates in snippets: `{{TODAY_AU+N}}` is N calendar days after today, and `{{DUE_AU+N}}` moves that date off a weekend or public holiday for the `[Holidays] State`, as `BusinessDueDate` does. N is 1 to 999.
- Existing AutoHotkey hotstrings in the picker: an `.ahk` file in `snippets.local` is read, never run, and each entry that types literal text becomes a snippet labelled with its abbreviation. Entries that run code or use key syntax are listed by line and not loaded. The library loads at most 1,000 snippets.
- Choice fields in snippets: `{{PICK:label|choice|choice}}` offers 2 to 10 choices, previews them and accepts only an answer that matches one exactly.

### Changed

- The README's Start steps download the latest release zip and check it against `SHA256SUMS`; Download ZIP of `main` is the route for unreleased features. A check fails when the README names a release zip other than the version in `CITATION.cff`.

## [1.0.0] - 2026-11-14

The first release. This section lists everything on `main` from the first commit on 6 October 2026.

### Added

- 4 typing shortcuts: Insert types the selected financial-year end, Ctrl + Alt + D today's date, Ctrl + Alt + Q the selected quarter end and Ctrl + Alt + Y the financial-year label. `config.ini`, copied from `config.example.ini` on the first run, sets the financial year, quarter, shortcut keys and the applications the shortcuts work in.
- A copy-only command picker, off until `Picker=` is set under `[Hotkeys]`. It searches commands by name, category, identifier and snippet text, previews each result and copies only the previewed text, asking first when a cell begins with `=`, `+`, `-` or `@` (#1, #6).
- Financial-year and quarter starts, ends, ranges, ISO dates and filename labels; ABN and ACN formatting with a format and checksum report; text clean-up, numbering, sorting and deduplication; CSV, tab-separated and quoted-list output (#1).
- 12 editable draft snippets for records requests, reconciliation workpapers, journal support notes and review queries, with whitelisted date tokens. Local snippets go in `snippets.local` (#1).
- Prompted fields in snippets: `{{ASK:label}}` asks for one line of text when the snippet is chosen, previewed in the picker with up to 10 fields of 200 characters each.
- Amount commands in whole cents: clean, format and total pasted amounts, and work out 10% GST on GST-inclusive or GST-exclusive amounts, rounding exact half cents away from zero (#7).
- Month-end lists, the financial year and quarter of a date, and the days between 2 dates (#7).
- `DateOffset`, `DueDate` and `AgeingBucket` for date arithmetic, payment terms and ageing; `DurationHours` for decimal hours between 2 times on one day; `DifferenceCheck` for divide-by-9 and half-amount hints on an out-of-balance difference (#45).
- `BusinessDueDate` moves a due date off a weekend or public holiday, using every day in the ATO's holiday tables for 1 July 2026 to 30 June 2027, including the part-State and part-day holidays it lists (#54) and the `[Holidays] State` setting. It replaces `NextWeekday`, which skipped weekends only.
- Library helpers that another script can include without starting the shortcuts or reading the clipboard. See [library helpers](docs/library.md).
- The [command catalogue](docs/commands.md), with each command's input rules and limits (#20).
- 1,000 reproducible generated-input cases against the native helpers, with fixed seeds (#14).
- Workflow checks: CodeQL and zizmor scan the workflows, and actionlint and shellcheck lint them (#12, #36, #43). A tag-triggered release workflow tests the tagged commit, packages its source and creates signed build provenance for a maintainer to verify and publish (#12, #38).
- OpenSSF Scorecard (#11), Dependabot for pinned actions (#2, #15, #30), a vulnerability reporting policy (#13), `CITATION.cff` and `llms.txt` (#5), and issue forms that refuse taxpayer identifiers and confidential files (#44).
- `winget` install command in the README, and [what the script reads, types and stores](docs/it-review.md) for a firm's IT reviewer.

### Changed

- This release uses the [Ryan Duguid Public Attribution Licence 1.0](https://github.com/ryanduguid/au-accounting-hotkeys/blob/v1.1.0/LICENSE): FSL-1.1-ALv2 with a public attribution condition (#42). `main` was MIT, then Apache-2.0 (#8), then FSL-1.1-ALv2 (#22); copies made available under an earlier licence keep it. Source files carry copyright and SPDX headers (#41), and `AGENTS.md` asks AI agents to keep the notices when reusing the code (#39, #40).
- The source-boundary check refuses every AutoHotkey input function outside the 4 typing shortcuts, in any call form, and scans every root `.ahk` file (#47).

### Fixed

- The picker reads the clipboard back after a copy and reports 'Copy not confirmed' when another program changed it (#37).
- Commands, snippets and clipboard text refuse U+0085, U+2028 or U+2029, which line-based commands would otherwise treat as part of a line.

### Known issues

- `BusinessDueDate` holds public holidays for 1 July 2026 to 30 June 2027 and refuses a date outside that range.
- Paste into individual accounting applications, alternate keyboard layouts and remote desktops has not been tested.

README badges, banners and house style (#3, #9, #10, #17, #18, #19, #21, #23, #26, #27, #28, #29, #33, #34, #35), action updates (#4, #16, #24, #31, #32, #46) and an easter egg (#25) complete the history.
