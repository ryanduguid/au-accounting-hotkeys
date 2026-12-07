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
    for args in [&["../.."][..], &["triggers", "../.."][..]] {
        let output = check_triggers(args);
        assert!(output.status.success(), "{args:?}");
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .starts_with("Hotstring triggers checked: ")
        );
    }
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

    for args in [
        &["triggers"][..],
        &["boundaries"][..],
        &["readme"][..],
        &["runtime-pin", "--winget-versions", "2.0.33"][..],
    ] {
        let out = check_triggers(args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
    }
}

#[test]
fn boundaries_subcommand_works_verbose_and_quiet() {
    let verbose = check_triggers(&["boundaries", "../.."]);
    assert!(verbose.status.success());
    assert_eq!(
        String::from_utf8(verbose.stdout).unwrap(),
        "Production boundaries verified\n"
    );

    let quiet = check_triggers(&["boundaries", "--quiet", "../.."]);
    assert!(quiet.status.success());
    assert_eq!(String::from_utf8(quiet.stdout).unwrap(), "");

    let extra = check_triggers(&["boundaries", "../..", "extra"]);
    assert_eq!(extra.status.code(), Some(1));
    assert!(
        String::from_utf8(extra.stderr)
            .unwrap()
            .contains("unexpected argument: extra")
    );
}

#[test]
fn readme_subcommand_works() {
    let output = check_triggers(&["readme", "../.."]);
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .starts_with("README and release metadata checked for v")
    );

    for args in [
        &["readme", "../..", "extra"][..],
        &["triggers", "../..", "extra"][..],
        &["../..", "extra"][..],
    ] {
        let extra = check_triggers(args);
        assert_eq!(extra.status.code(), Some(1), "{args:?}");
        assert!(
            String::from_utf8(extra.stderr)
                .unwrap()
                .contains("unexpected argument: extra"),
            "{args:?}"
        );
    }
}

#[test]
fn runtime_pin_subcommand_works_and_validates_args() {
    let ok = check_triggers(&[
        "runtime-pin",
        "../..",
        "--winget-versions",
        "1.1.99.99,2.0.33",
    ]);
    assert!(ok.status.success());
    assert!(
        String::from_utf8(ok.stdout)
            .unwrap()
            .contains("AutoHotkey pin 2.0.33 matches")
    );

    let stale = check_triggers(&["runtime-pin", "../..", "--winget-versions", "2.0.33,2.0.34"]);
    assert_eq!(stale.status.code(), Some(1));
    assert!(
        String::from_utf8(stale.stderr)
            .unwrap()
            .contains("winget offers AutoHotkey 2.0.34")
    );

    let missing_flag = check_triggers(&["runtime-pin", "../.."]);
    assert_eq!(missing_flag.status.code(), Some(1));
    assert!(
        String::from_utf8(missing_flag.stderr)
            .unwrap()
            .contains("requires --winget-versions")
    );

    let missing_val = check_triggers(&["runtime-pin", "--winget-versions"]);
    assert_eq!(missing_val.status.code(), Some(1));
    assert!(
        String::from_utf8(missing_val.stderr)
            .unwrap()
            .contains("--winget-versions requires a value.")
    );

    let extra = check_triggers(&[
        "runtime-pin",
        "../..",
        "extra",
        "--winget-versions",
        "2.0.33",
    ]);
    assert_eq!(extra.status.code(), Some(1));
    assert!(
        String::from_utf8(extra.stderr)
            .unwrap()
            .contains("unexpected argument: extra")
    );
}
