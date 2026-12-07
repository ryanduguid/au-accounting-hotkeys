// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Repository checks for `au-accounting-hotkeys`:
//! - `check-triggers [triggers] [<root>]` — hotstring trigger collisions
//! - `check-triggers boundaries [--quiet] [<root>]` — production `.ahk` boundaries
//! - `check-triggers readme [<root>]` — README, `CITATION.cff`, `docs/security.md` and super due dates
//! - `check-triggers runtime-pin [<root>] --winget-versions <v1,v2,...>` — AutoHotkey runtime pin

mod boundaries;
mod readme;
mod runtime_pin;
mod triggers;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub(crate) fn read_utf8(path: &Path) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

fn parse_single_root(args: &[OsString]) -> Result<PathBuf, String> {
    match args {
        [] => Ok(PathBuf::from(".")),
        [root] => Ok(PathBuf::from(root)),
        [_, extra, ..] => Err(format!("unexpected argument: {}", extra.to_string_lossy())),
    }
}

fn dispatch(args: &[OsString]) -> Result<Option<String>, String> {
    let Some(first) = args.first() else {
        return triggers::run(Path::new(".")).map(Some);
    };
    match first.to_str() {
        Some("triggers") => {
            let root = parse_single_root(&args[1..])?;
            triggers::run(&root).map(Some)
        }
        Some("boundaries") => {
            let (root, quiet) = parse_boundaries(&args[1..])?;
            boundaries::run(&root, quiet)
        }
        Some("readme") => {
            let root = parse_single_root(&args[1..])?;
            readme::run(&root).map(Some)
        }
        Some("runtime-pin") => {
            let (root, versions) = parse_runtime_pin(&args[1..])?;
            let list: Vec<&str> = versions.split(',').collect();
            runtime_pin::run(&root, &list).map(Some)
        }
        _ => {
            let root = parse_single_root(args)?;
            triggers::run(&root).map(Some)
        }
    }
}

fn parse_boundaries(args: &[OsString]) -> Result<(PathBuf, bool), String> {
    let mut root = None;
    let mut quiet = false;
    for arg in args {
        if arg == "--quiet" {
            quiet = true;
        } else if root.is_none() {
            root = Some(PathBuf::from(arg));
        } else {
            return Err(format!("unexpected argument: {}", arg.to_string_lossy()));
        }
    }
    Ok((root.unwrap_or_else(|| PathBuf::from(".")), quiet))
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
        Ok(Some(summary)) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("check-triggers: {message}");
            ExitCode::FAILURE
        }
    }
}
