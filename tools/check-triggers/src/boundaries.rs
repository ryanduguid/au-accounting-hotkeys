// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Verifies the source boundaries of the root `.ahk` files:
//! - No clipboard monitoring (`OnClipboardChange`) or snapshots (`ClipboardAll`).
//! - `A_Clipboard` only in `clipboard.ahk`.
//! - Input/typing/window-message APIs and hotstrings forbidden outside immediate
//!   hotkeys (`SendText` permitted only in `accounting-hotkeys.ahk`).
//! - COM only in `excel.ahk`, restricted to `ComObjFromPtr` and `ComObjType`.
//! - No file-writing functions in `snippets.ahk`.

use crate::read_utf8;
use std::fs;
use std::path::{Path, PathBuf};

/// AutoHotkey v2 functions that type, paste, click or send window messages.
const INPUT_FUNCTIONS: [&str; 17] = [
    "send",
    "sendtext",
    "sendinput",
    "sendplay",
    "sendevent",
    "controlsend",
    "controlsendtext",
    "controlsettext",
    "editpaste",
    "controlclick",
    "click",
    "mouseclick",
    "mouseclickdrag",
    "mousemove",
    "postmessage",
    "sendmessage",
    "hotstring",
];

const WIN32_INPUT_APIS: [&str; 9] = [
    "keybd_event",
    "mouse_event",
    "sendinput",
    "postmessage",
    "postmessagea",
    "postmessagew",
    "sendmessage",
    "sendmessagea",
    "sendmessagew",
];

const SNIPPET_WRITE_FUNCTIONS: [&str; 8] = [
    "fileappend",
    "filecopy",
    "filedelete",
    "filemove",
    "filesetattrib",
    "filesettime",
    "iniwrite",
    "rawwrite",
];

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Yields `(start, end, word)` for every maximal identifier token in `text`.
fn identifiers(text: &str) -> impl Iterator<Item = (usize, usize, &str)> {
    let mut chars = text.char_indices().peekable();
    std::iter::from_fn(move || {
        while let Some(&(start, c)) = chars.peek() {
            if is_word_char(c) {
                chars.next();
                let mut end = start + c.len_utf8();
                while let Some(&(at, next)) = chars.peek() {
                    if is_word_char(next) {
                        chars.next();
                        end = at + next.len_utf8();
                    } else {
                        break;
                    }
                }
                return Some((start, end, &text[start..end]));
            }
            chars.next();
        }
        None
    })
}

fn contains_word_ci(lower: &str, targets: &[&str]) -> bool {
    identifiers(lower).any(|(_, _, word)| targets.contains(&word))
}

fn has_denied_input_call(lower: &str, allow_send_text: bool) -> bool {
    identifiers(lower).any(|(start, _, word)| {
        if allow_send_text && word == "sendtext" {
            return false;
        }
        if !INPUT_FUNCTIONS.contains(&word) {
            return false;
        }
        !lower[..start]
            .chars()
            .next_back()
            .is_some_and(|c| c == '.' || c == '"' || c == '\'')
    })
}

fn has_hotstring_line(source: &str) -> bool {
    source.lines().any(|raw| {
        let line = raw.trim_start_matches([' ', '\t']);
        line.strip_prefix(':')
            .and_then(|rest| rest.split_once(':'))
            .is_some_and(|(opts, after)| {
                !opts.chars().any(char::is_whitespace) && after.contains("::")
            })
    })
}

fn has_snippet_write_call(lower: &str) -> bool {
    identifiers(lower).any(|(_, end, word)| {
        SNIPPET_WRITE_FUNCTIONS.contains(&word) && lower[end..].trim_start().starts_with('(')
    })
}

pub fn find_violations(name: &str, source: &str) -> Vec<&'static str> {
    let lower = source.to_ascii_lowercase();
    let mut violations = Vec::new();

    if contains_word_ci(&lower, &["onclipboardchange", "clipboardall"]) {
        violations.push("Clipboard monitoring or snapshots");
    }
    if !name.eq_ignore_ascii_case("clipboard.ahk") && contains_word_ci(&lower, &["a_clipboard"]) {
        violations.push("Clipboard access outside adapter");
    }
    let allow_send_text = name.eq_ignore_ascii_case("accounting-hotkeys.ahk");
    if has_denied_input_call(&lower, allow_send_text)
        || contains_word_ci(&lower, &WIN32_INPUT_APIS)
        || has_hotstring_line(source)
    {
        violations.push("Typing outside immediate hotkeys");
    }
    if !name.eq_ignore_ascii_case("excel.ahk") {
        if identifiers(&lower).any(|(_, _, word)| {
            word.starts_with("comobj") || word == "comvalue" || word == "comcall"
        }) {
            violations.push("COM outside the Excel formatting shortcuts");
        }
    } else if identifiers(&lower).any(|(_, _, word)| {
        word == "comvalue"
            || word == "comcall"
            || (word.starts_with("comobj") && word != "comobjfromptr" && word != "comobjtype")
    }) {
        violations.push("Excel shortcuts create or attach other COM objects");
    }
    if name.eq_ignore_ascii_case("snippets.ahk") && has_snippet_write_call(&lower) {
        violations.push("Snippet loader writes data");
    }
    violations
}

fn root_ahk_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(root).map_err(|error| format!("{}: {error}", root.display()))?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("ahk"))
        })
        .collect();
    files.sort_by_key(|path| {
        path.file_name()
            .map(|name| name.to_string_lossy().to_uppercase())
    });
    Ok(files)
}

pub fn run(root: &Path, quiet: bool) -> Result<Option<String>, String> {
    let files = root_ahk_files(root)?;
    let has_entry = files.iter().any(|path| {
        path.file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("accounting-hotkeys.ahk"))
    });
    if !has_entry {
        return Err("Production sources not found.".into());
    }
    for path in &files {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let source = read_utf8(path)?;
        let violations = find_violations(&name, &source);
        if !violations.is_empty() {
            return Err(format!("{name}: {}", violations.join("; ")));
        }
    }
    if quiet {
        Ok(None)
    } else {
        Ok(Some("Production boundaries verified".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn temp_root(files: &[(&str, &str)]) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "check-boundaries-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        for (name, text) in files {
            fs::write(root.join(name), text).unwrap();
        }
        root
    }

    #[test]
    fn positive_controls_reject_violations() {
        let vectors: Vec<(&str, String)> =
            vec![
            ("picker.ahk", "OnClipboardChange(Watch)".into()),
            ("picker.ahk", "saved := ClipboardAll()".into()),
            ("picker.ahk", "text := A_Clipboard".into()),
            ("picker.ahk", "SendText(text)".into()),
            ("snippets.ahk", "handle.RawWrite(bytes)".into()),
            ("picker.ahk", "SendText text".into()),
            ("picker.ahk", "typist := SendText".into()),
            ("accounting-hotkeys.ahk", "Send(text)".into()),
            (
                "picker.ahk",
                r#"DllCall("user32\keybd_event", "UChar", 0x56, "UChar", 0, "UInt", 0, "Ptr", 0)"#
                    .into(),
            ),
            (
                "picker.ahk",
                r#"DllCall("SendInput", "UInt", 1, "Ptr", inputs, "Int", size)"#.into(),
            ),
            ("picker.ahk", ":*:fye::30/06/2026".into()),
            ("picker.ahk", r#"shell := ComObject("WScript.Shell")"#.into()),
            (
                "accounting-hotkeys.ahk",
                r#"excel := ComObjActive("Excel.Application")"#.into(),
            ),
            (
                "excel.ahk",
                r#"excel := ComObjActive("Excel.Application")"#.into(),
            ),
            ("excel.ahk", r#"shell := ComObject("WScript.Shell")"#.into()),
            ("excel.ahk", "val := ComValue(0, 1)".into()),
            ("picker.ahk", "ComCall(3, ptr)".into()),
        ];
        for (name, source) in &vectors {
            assert!(
                !find_violations(name, source).is_empty(),
                "Boundary positive control failed: {name}: {source}"
            );
        }
        for func in INPUT_FUNCTIONS {
            let call = format!("{func}(text)");
            assert!(
                !find_violations("picker.ahk", &call).is_empty(),
                "Boundary positive control failed: picker.ahk: {call}"
            );
        }
        for api in WIN32_INPUT_APIS {
            let call = format!(r#"DllCall("user32\{api}")"#);
            assert!(
                !find_violations("picker.ahk", &call).is_empty(),
                "Boundary positive control failed: picker.ahk: {call}"
            );
        }
        for write_fn in SNIPPET_WRITE_FUNCTIONS {
            let call = format!("{write_fn}(data)");
            assert!(
                !find_violations("snippets.ahk", &call).is_empty(),
                "Boundary positive control failed: snippets.ahk: {call}"
            );
        }
    }

    #[test]
    fn negative_controls_pass() {
        assert!(find_violations("clipboard.ahk", "A_Clipboard := text").is_empty());
        assert!(find_violations("accounting-hotkeys.ahk", "SendText(text)").is_empty());
        assert!(find_violations("picker.ahk", r#"button.OnEvent("Click", handler)"#).is_empty());
        assert!(find_violations("picker.ahk", "button.OnEvent('Click', handler)").is_empty());
        assert!(find_violations("picker.ahk", "obj.Click()").is_empty());
        assert!(
            find_violations(
                "excel.ahk",
                r#"ComObjType(ComObjFromPtr(window).Selection, "Name")"#
            )
            .is_empty()
        );
    }

    #[test]
    fn run_checks_directory_and_reports_failures() {
        let missing = std::env::temp_dir().join("check-boundaries-nonexistent-dir");
        assert!(run(&missing, false).is_err());

        let empty = temp_root(&[("picker.ahk", "; clean")]);
        assert_eq!(
            run(&empty, false),
            Err("Production sources not found.".into())
        );
        fs::remove_dir_all(&empty).unwrap();

        let bad = temp_root(&[
            ("accounting-hotkeys.ahk", "SendText(text)"),
            ("picker.ahk", "text := A_Clipboard"),
        ]);
        assert_eq!(
            run(&bad, false),
            Err("picker.ahk: Clipboard access outside adapter".into())
        );
        fs::remove_dir_all(&bad).unwrap();

        let good = temp_root(&[
            ("accounting-hotkeys.ahk", "SendText(text)\r\n"),
            ("clipboard.ahk", "A_Clipboard := text\n"),
            ("notes.txt", "ComObject()"),
        ]);
        assert_eq!(
            run(&good, false),
            Ok(Some("Production boundaries verified".into()))
        );
        assert_eq!(run(&good, true), Ok(None));
        fs::remove_dir_all(&good).unwrap();
    }

    #[test]
    fn shipped_sources_pass() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(
            run(&root, false),
            Ok(Some("Production boundaries verified".into()))
        );
    }
}
