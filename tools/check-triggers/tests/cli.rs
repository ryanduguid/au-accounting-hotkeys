// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use std::process::{Command, Output};

const CRATE: &str = env!("CARGO_MANIFEST_DIR");

fn check_triggers(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_check-triggers"))
        .args(args)
        .current_dir(CRATE)
        .output()
        .unwrap()
}

#[test]
fn shipped_scripts_pass() {
    let output = check_triggers(&["../.."]);
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .starts_with("Hotstring triggers checked: ")
    );
}

/// With no argument the current folder is the root; the crate's own folder
/// holds no snippets or examples.
#[test]
fn an_empty_folder_fails() {
    let output = check_triggers(&[]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "check-triggers: Trigger check found no .ahk files under snippets or examples.\n"
    );
}
