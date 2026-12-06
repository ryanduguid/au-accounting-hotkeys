// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Fails on 2 hotstring collisions in the .ahk files this repository ships
//! under snippets and examples
//! (<https://www.autohotkey.com/docs/v2/Hotstrings.htm>):
//! - A duplicate abbreviation. A repeat that differs only by case, or that also
//!   differs by the C or ? options, is a hotstring variant, and only the one
//!   defined earliest fires when both are eligible. The picker refuses a repeat
//!   ignoring case, so any repeat is an error here.
//! - An immediate (*) abbreviation that is a prefix of a later one. It fires as
//!   soon as its last character is typed, so the later, longer abbreviation can
//!   never complete.
//!
//! An abbreviation without * waits for an ending character, so a shorter one
//! before a longer one does not collide.
//!
//! Usage: `check-triggers <repository root>`

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const FOLDERS: [&str; 2] = ["snippets", "examples"];

struct Trigger {
    order: usize,
    name: String,
    immediate: bool,
    sensitive: bool,
}

fn main() -> ExitCode {
    let root = std::env::args_os().nth(1).unwrap_or_else(|| ".".into());
    match run(Path::new(&root)) {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("check-triggers: {message}");
            ExitCode::FAILURE
        }
    }
}

/// A form this check cannot judge fails loudly, so a later use extends the
/// check instead of passing unread.
fn unjudged(line: &str) -> Option<&'static str> {
    if line
        .get(..6)
        .is_some_and(|start| start.eq_ignore_ascii_case("#hotif"))
    {
        Some("Trigger check cannot judge #HotIf: extend the check before using it.")
    } else if !line.starts_with(':') && calls_hotstring(line) {
        Some("Trigger check cannot judge a Hotstring() call: extend the check before using one.")
    } else if line.starts_with('(') {
        Some(
            "Trigger check cannot judge a continuation section: extend the check before using one.",
        )
    } else if line.starts_with("/*") {
        Some("Trigger check cannot judge a block comment: extend the check before using one.")
    } else {
        None
    }
}

/// `Hotstring` as a whole word, any case, followed by `(`, before any `;`.
fn calls_hotstring(line: &str) -> bool {
    let code = line.find(';').map_or(line, |end| &line[..end]);
    let lower = code.to_ascii_lowercase();
    lower.match_indices("hotstring").any(|(at, word)| {
        !code[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
            && lower[at + word.len()..].trim_start().starts_with('(')
    })
}

/// The options and abbreviation of a `:options:abbreviation::` line. The
/// abbreviation ends at the first `::`; a backtick escapes the next character.
fn hotstring(line: &str) -> Option<(&str, &str)> {
    let (options, rest) = line.strip_prefix(':')?.split_once(':')?;
    let mut chars = rest.char_indices();
    let mut end = 0;
    loop {
        if end > 0 && rest[end..].starts_with("::") {
            return Some((options, &rest[..end]));
        }
        match chars.next()?.1 {
            '`' => _ = chars.next()?,
            ':' if rest[end + 1..].starts_with(':') => return None,
            _ => {}
        }
        end = chars.offset();
    }
}

/// An option letter that is on: present and not followed by `0`.
fn option_on(options: &str, flag: char) -> bool {
    options
        .char_indices()
        .any(|(at, c)| c.eq_ignore_ascii_case(&flag) && !options[at + 1..].starts_with('0'))
}

fn triggers(source: &str) -> Result<Vec<Trigger>, &'static str> {
    let mut found = Vec::new();
    for raw in source.lines() {
        // The picker trims each line before reading it (snippets.ahk), and
        // AutoHotkey accepts an indented hotstring.
        let line = raw.trim_start_matches([' ', '\t']);
        if let Some(message) = unjudged(line) {
            return Err(message);
        }
        if let Some((options, name)) = hotstring(line) {
            found.push(Trigger {
                order: found.len() + 1,
                name: name.to_owned(),
                immediate: option_on(options, '*'),
                sensitive: option_on(options, 'c'),
            });
        }
    }
    Ok(found)
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn collisions(source: &str) -> Result<Vec<String>, &'static str> {
    let found = triggers(source)?;
    let mut messages = Vec::new();
    for (later, second) in found.iter().enumerate() {
        for first in &found[..later] {
            if first.name.to_lowercase() == second.name.to_lowercase() {
                messages.push(format!(
                    "duplicate abbreviation {} (entry {} repeats entry {})",
                    second.name, second.order, first.order
                ));
            } else if first.immediate
                && utf16_len(&second.name) > utf16_len(&first.name)
                && if first.sensitive {
                    second.name.starts_with(&first.name)
                } else {
                    second
                        .name
                        .to_lowercase()
                        .starts_with(&first.name.to_lowercase())
                }
            {
                messages.push(format!(
                    "immediate abbreviation {} (entry {}) fires before {} (entry {}) can complete",
                    first.name, first.order, second.name, second.order
                ));
            }
        }
    }
    Ok(messages)
}

fn read(path: &Path) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

/// The .ahk files directly in snippets and then examples, each folder sorted
/// by name ignoring case.
fn ahk_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for folder in FOLDERS {
        let Ok(entries) = fs::read_dir(root.join(folder)) else {
            continue;
        };
        let mut found: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_file()
                    && path
                        .extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("ahk"))
            })
            .collect();
        found.sort_by_key(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_uppercase())
        });
        files.extend(found);
    }
    files
}

/// Scans the folders and returns the file and hotstring counts. A check that
/// finds nothing proves nothing, so no files or no triggers is a failure.
fn check(root: &Path) -> Result<(usize, usize), String> {
    let files = ahk_files(root);
    if files.is_empty() {
        return Err("Trigger check found no .ahk files under snippets or examples.".into());
    }
    let mut trigger_count = 0;
    let mut sources = Vec::new();
    for file in &files {
        let source = read(file)?;
        let found = collisions(&source)?;
        if !found.is_empty() {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            return Err(format!("{name}: {}", found.join("; ")));
        }
        trigger_count += triggers(&source)?.len();
        sources.push(source);
    }
    if trigger_count == 0 {
        return Err("Trigger check found no hotstrings in the .ahk files it scanned.".into());
    }
    let cross = collisions(&sources.join("\n"))?;
    if !cross.is_empty() {
        return Err(format!("cross-file triggers: {}", cross.join("; ")));
    }
    Ok((files.len(), trigger_count))
}

/// Counts the folders' .ahk files and their hotstring lines by a different
/// test from the parser's (trimmed text starts with `:` and holds `::`).
fn walk(root: &Path) -> Result<(usize, usize), String> {
    let (mut files, mut lines) = (0, 0);
    for folder in FOLDERS {
        let Ok(entries) = fs::read_dir(root.join(folder)) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_file() && path.to_string_lossy().to_lowercase().ends_with(".ahk") {
                files += 1;
                lines += read(&path)?
                    .split(['\r', '\n'])
                    .map(|line| line.trim_start_matches([' ', '\t']))
                    .filter(|line| line.starts_with(':') && line.contains("::"))
                    .count();
            }
        }
    }
    Ok((files, lines))
}

fn run(root: &Path) -> Result<String, String> {
    let (files, triggers) = check(root)?;
    let (walked_files, walked_lines) = walk(root)?;
    if walked_files == 0 || files != walked_files {
        return Err(format!(
            "Trigger check scanned {files} files; the folders hold {walked_files}."
        ));
    }
    if walked_lines == 0 || triggers != walked_lines {
        return Err(format!(
            "Trigger check read {triggers} hotstrings; the files hold {walked_lines}."
        ));
    }
    Ok(format!(
        "Hotstring triggers checked: {triggers} in {files} files"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A fresh folder holding `snippets/<name>` for each file given.
    fn tree(files: &[(&str, &str)]) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "check-triggers-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("snippets")).unwrap();
        for (name, text) in files {
            fs::write(root.join("snippets").join(name), format!("{text}\n")).unwrap();
        }
        root
    }

    fn check_files(files: &[(&str, &str)]) -> Result<String, String> {
        let root = tree(files);
        let result = run(&root);
        fs::remove_dir_all(&root).unwrap();
        result
    }

    // Positive controls show that each rule rejects what it claims to.
    #[test]
    fn positive_controls_collide() {
        for source in [
            ":*:btw::by the way\n:*:btw::back to work",
            ":T:fye::30/06\n:T:FYE::30/06",
            ":*:gst::GST\n::gst::GST again",
            ":*:ab::x\n:*:abc::y",
            ":*:ab::x\n::ABC::y",
            ":*C:ab::x\n:T:abc::y",
        ] {
            assert!(!collisions(source).unwrap().is_empty(), "{source}");
        }
    }

    #[test]
    fn negative_controls_pass() {
        for source in [
            ":T:ab::x\n:T:abc::y",
            ":*:abc::x\n:*:ab::y",
            ":*:ab::x\n:T:b::y",
            ":*C:ab::x\n:T:ABC::y",
            ":*0:ab::x\n:T:abc::y",
        ] {
            assert_eq!(
                collisions(source).unwrap(),
                Vec::<String>::new(),
                "{source}"
            );
        }
    }

    #[test]
    fn messages_name_both_entries() {
        assert_eq!(
            collisions(":T:a::x\n; note\n:*:b::y\n:T:A::z\n:T:bc::w").unwrap(),
            [
                "duplicate abbreviation A (entry 3 repeats entry 1)",
                "immediate abbreviation b (entry 2) fires before bc (entry 4) can complete",
            ]
        );
    }

    #[test]
    fn reads_the_abbreviation_up_to_the_first_double_colon() {
        assert_eq!(hotstring(":*:a`::b::c"), Some(("*", "a`::b")));
        assert_eq!(hotstring("::a:b::c"), Some(("", "a:b")));
        assert_eq!(hotstring(":T:::x::"), None);
        assert_eq!(hotstring(":T:a`"), None);
        assert_eq!(hotstring(":T:abc"), None);
        assert_eq!(hotstring(":T"), None);
        assert_eq!(hotstring("x::y"), None);
    }

    #[test]
    fn reads_option_switches() {
        assert!(option_on("*C", 'c'));
        assert!(!option_on("*0", '*'));
        assert!(option_on("*0*", '*'));
        assert!(!option_on("T", 'c'));
    }

    #[test]
    fn finds_hotstring_calls_before_a_comment() {
        assert!(calls_hotstring("Hotstring(':T:b', 'y')"));
        assert!(calls_hotstring("x := HOTSTRING  ('a')"));
        assert!(!calls_hotstring("; Hotstring('a')"));
        assert!(!calls_hotstring("x := MyHotstring('a')"));
        assert!(!calls_hotstring("Hotstrings are listed here"));
    }

    #[test]
    fn refuses_forms_it_cannot_judge() {
        for (line, word) in [
            ("#hotif WinActive('a')", "#HotIf"),
            ("Hotstring(':T:b', 'y')", "Hotstring() call"),
            ("(", "continuation section"),
            ("/*", "block comment"),
        ] {
            assert!(unjudged(line).unwrap().contains(word), "{line}");
        }
        assert_eq!(unjudged(":T:a::Hotstring(1)"), None);
        assert_eq!(unjudged("#Hot"), None);
    }

    /// Each case fails with its expected reason, as the script's controls did.
    #[test]
    fn scans_fail_for_their_reasons() {
        for (files, reason) in [
            (&[("note.txt", "text")][..], "no .ahk files"),
            (&[("none.ahk", "; nothing here")], "no hotstrings"),
            (&[("dup.ahk", ":T:a::x\n:T:A::y")], "duplicate abbreviation"),
            (
                &[("indent.ahk", ":T:zza::x\n  :T:zza::y")],
                "duplicate abbreviation",
            ),
            (
                &[("prefix.ahk", ":*:ab::x\n:*:abc::y")],
                "immediate abbreviation",
            ),
            (
                &[("hotif.ahk", ":T:a::x\n#HotIf WinActive('a')\n:T:a::y")],
                "#HotIf",
            ),
            (
                &[("call.ahk", ":T:a::x\nHotstring(':T:b', 'y')")],
                "Hotstring() call",
            ),
            (
                &[("section.ahk", ":T:a::x\n(\n:T:a::y\n)")],
                "continuation section",
            ),
            (
                &[("block.ahk", ":T:a::x\n/*\n:T:a::y\n*/")],
                "block comment",
            ),
            (
                &[("a.ahk", ":T:dup::x"), ("b.ahk", ":T:DUP::y")],
                "cross-file triggers: duplicate abbreviation",
            ),
            (
                &[("bad.ahk", ":T:a::x\n:T:::y")],
                "read 1 hotstrings; the files hold 2.",
            ),
            (
                &[("a.ahk", ":T:a::x"), (".ahk", "")],
                "scanned 1 files; the folders hold 2.",
            ),
        ] {
            let failure = check_files(files).unwrap_err();
            assert!(failure.contains(reason), "{reason}: {failure}");
        }
    }

    #[test]
    fn passes_and_counts_clean_files() {
        assert_eq!(
            check_files(&[
                ("b.ahk", "\u{feff}:T:zzb::x"),
                ("A.AHK", "  :*:zza::y\r\n::zzc::z"),
                ("c.txt", ":T:zzb::x")
            ]),
            Ok("Hotstring triggers checked: 3 in 2 files".into())
        );
    }

    #[test]
    fn scans_snippets_then_examples() {
        let root = tree(&[("z.ahk", ":T:dup::x")]);
        fs::create_dir(root.join("examples")).unwrap();
        fs::write(root.join("examples/a.ahk"), ":T:DUP::y").unwrap();
        assert_eq!(
            check(&root),
            Err("cross-file triggers: duplicate abbreviation DUP (entry 2 repeats entry 1)".into())
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn skips_folders_named_ahk() {
        let root = tree(&[("a.ahk", ":T:a::x")]);
        assert_eq!(walk(&root), Ok((1, 1)));
        fs::create_dir(root.join("snippets/folder.ahk")).unwrap();
        assert_eq!(
            run(&root),
            Ok("Hotstring triggers checked: 1 in 1 files".into())
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn unreadable_file_fails() {
        let root = tree(&[]);
        fs::write(root.join("snippets/bad.ahk"), [0xff, 0xfe]).unwrap();
        assert!(check(&root).unwrap_err().contains("bad.ahk"));
        assert!(walk(&root).unwrap_err().contains("bad.ahk"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn shipped_scripts_pass() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(
            run(&root)
                .unwrap()
                .starts_with("Hotstring triggers checked: ")
        );
    }
}
