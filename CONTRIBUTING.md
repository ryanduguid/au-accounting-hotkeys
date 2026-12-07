# Contribute

Add shortcuts that solve a repeated accounting task, and include a fabricated example of the expected text or action.

Describe the task, its inputs and its expected result in your pull request. Document any application or keyboard-layout requirement. Keep firm paths and personal settings in the ignored `config.ini`; examples and tests must use fabricated data.

Before submitting a change, run from the repository root:

```powershell
& .\tests\run.ps1
& .\tests\run.ps1 -UI
```

Pass `-AutoHotkey 'C:\path\to\AutoHotkey64.exe'` if your runtime is elsewhere. The trigger check needs [rustup](https://rustup.rs/), which installs the Rust release pinned in `tools/check-triggers/rust-toolchain.toml`; `cargo test` in that folder runs the check's own tests. The interactive command opens and closes a temporary test window. State any checks you could not run.

Both commands also run 1,000 generated-input cases against the native helpers,
using fixed seeds `1` and `24301`. These check amount round trips and integer
rounding, date parsing against Windows date arithmetic, malformed inputs and
control-character rejection across every input command. A failure reports its
seed and case number; rerun the same command to reproduce it. Keep a fixed
regression example when a generated case exposes a bug. The tests use fabricated
data and do not read the clipboard or send keystrokes unless `-UI` is selected.

Add tests for new date or configuration behaviour. Include historical periods and invalid inputs where they affect the command. Keep new shortcuts configurable and check for conflicts with existing mappings.

Add new picker commands to `BuiltinCommands()` in `commands.ahk`, with a fixed producer and explicit input limit. Keep input and output validation in `ProduceCommand`. Update the command catalogue and test an expected result, invalid input and the relevant limits. Add snippets as UTF-8 text with whitelisted date tokens; they must contain fields to complete wherever evidence or a judgement is required.

Keep clipboard reads and writes in `clipboard.ahk`. Opening, searching and selecting must not read the clipboard. Copy must use the stored preview. Test with the fake adapter, including formula confirmation and stale input. Preserve the copy-only picker boundary and the original four typing shortcuts. `tools/check-triggers`, a small Rust program that `tests/run.ps1` and `runtime-pin.yml` build and run, checks: source boundaries (`boundaries`, with positive controls in `cargo test`; `tests/check-boundaries.ps1` remains for PowerShell-only IT review), that the README's download steps (the tagged release link and file names), `docs/security.md` verification commands and `CITATION.cff` match and avoid retired quarterly super due dates (`readme`), that `check.yml`'s pinned AutoHotkey v2 runtime matches winget's latest v2 release (`runtime-pin`; move the URL, SHA-256 and README together), and that no duplicate hotstring abbreviation or immediate (`*`) prefix collision exists in `.ahk` files under `snippets` and `examples`, failing when it finds no file or no hotstring there (`triggers`).

Run checks for both supported architectures when available. CI covers x64 and x86; the interactive tests need a Windows desktop. State which accounting applications and keyboard layouts you tested, and which remain unverified. Third-party code requires a compatible licence and attribution; record resources used in `docs/resources.md`. Contributions are accepted under the [Apache License, Version 2.0](LICENSE).
