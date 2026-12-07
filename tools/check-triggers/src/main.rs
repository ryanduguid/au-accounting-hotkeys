// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Repository checks for `au-accounting-hotkeys`:
//! - `check-triggers [triggers] [<root>]` — hotstring trigger collisions
//! - `check-triggers boundaries [<root>]` — production `.ahk` boundaries
//! - `check-triggers readme [<root>]` — README, `CITATION.cff`, `docs/security.md` and super due dates
//! - `check-triggers runtime-pin [<root>] --winget-versions <v1,v2,...>` — AutoHotkey runtime pin

mod boundaries;
mod readme;
mod runtime_pin;
mod triggers;

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub(crate) fn read_utf8(path: &Path) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

pub(crate) fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub(crate) fn consume_semver(text: &str) -> Option<(&str, &str)> {
    let bytes = text.as_bytes();
    let mut end = 0;
    for part in 0..3 {
        let start = end;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        if end == start {
            return None;
        }
        if part < 2 {
            if bytes.get(end) != Some(&b'.') {
                return None;
            }
            end += 1;
        }
    }
    Some((&text[..end], &text[end..]))
}

pub(crate) fn ahk_files_in(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("ahk"))
        })
        .collect();
    files.sort_by_key(|path| {
        path.file_name()
            .map(|name| name.to_string_lossy().to_uppercase())
    });
    Ok(files)
}

#[cfg(test)]
pub(crate) fn temp_root(prefix: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn parse_single_root(args: &[OsString]) -> Result<PathBuf, String> {
    match args {
        [] => Ok(PathBuf::from(".")),
        [root] => Ok(PathBuf::from(root)),
        [_, extra, ..] => Err(format!("unexpected argument: {}", extra.to_string_lossy())),
    }
}

fn dispatch(args: &[OsString]) -> Result<String, String> {
    match args.first().and_then(|first| first.to_str()) {
        Some("triggers") => {
            let root = parse_single_root(&args[1..])?;
            triggers::run(&root)
        }
        Some("boundaries") => {
            let root = parse_single_root(&args[1..])?;
            boundaries::run(&root)
        }
        Some("readme") => {
            let root = parse_single_root(&args[1..])?;
            readme::run(&root)
        }
        Some("runtime-pin") => {
            let (root, versions) = parse_runtime_pin(&args[1..])?;
            let list: Vec<&str> = versions.split(',').collect();
            runtime_pin::run(&root, &list)
        }
        _ => {
            let root = parse_single_root(args)?;
            triggers::run(&root)
        }
    }
}

fn parse_runtime_pin(args: &[OsString]) -> Result<(PathBuf, String), String> {
    let mut root = None;
    let mut versions = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--winget-versions" {
            let value = iter
                .next()
                .ok_or_else(|| "--winget-versions requires a value.".to_owned())?;
            versions = Some(value.to_string_lossy().into_owned());
        } else if root.is_none() {
            root = Some(PathBuf::from(arg));
        } else {
            return Err(format!("unexpected argument: {}", arg.to_string_lossy()));
        }
    }
    let versions =
        versions.ok_or_else(|| "runtime-pin requires --winget-versions <v1,v2,...>.".to_owned())?;
    Ok((root.unwrap_or_else(|| PathBuf::from(".")), versions))
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match dispatch(&args) {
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
