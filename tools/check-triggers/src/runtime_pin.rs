// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Fails when winget offers a newer stable AutoHotkey v2 release than
//! `.github/workflows/check.yml` pins, or when `README.md` names another
//! version.

use crate::read_utf8;
use std::fmt;
use std::path::Path;

const DOWNLOAD_PREFIX: &str = "releases/download/v";
const FILE_PREFIX: &str = "/AutoHotkey_";
const FILE_SUFFIX: &str = ".zip";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version(u64, u64, u64);

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

fn parse_version(text: &str) -> Option<Version> {
    let mut parts = text.split('.');
    let major = parse_digits(parts.next()?)?;
    let minor = parse_digits(parts.next()?)?;
    let patch = parse_digits(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some(Version(major, minor, patch))
}

fn parse_digits(part: &str) -> Option<u64> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

fn consume_version(text: &str) -> Option<(&str, &str)> {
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

fn extract_pins(check_yml: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = check_yml[cursor..].find(DOWNLOAD_PREFIX) {
        let tag_start = cursor + rel + DOWNLOAD_PREFIX.len();
        if let Some((tag_ver, after_tag)) = consume_version(&check_yml[tag_start..])
            && let Some(after_prefix) = after_tag.strip_prefix(FILE_PREFIX)
            && let Some((file_ver, after_file)) = consume_version(after_prefix)
            && after_file.starts_with(FILE_SUFFIX)
        {
            found.push((tag_ver.to_owned(), file_ver.to_owned()));
            cursor =
                tag_start + tag_ver.len() + FILE_PREFIX.len() + file_ver.len() + FILE_SUFFIX.len();
        } else {
            cursor = tag_start;
        }
    }
    found
}

pub fn run(root: &Path, winget_versions: &[&str]) -> Result<String, String> {
    let check_yml = read_utf8(&root.join(".github/workflows/check.yml"))?;
    let pins = extract_pins(&check_yml);
    if pins.len() != 1 || pins[0].0 != pins[0].1 {
        return Err(
            "check.yml must download exactly one AutoHotkey_<version>.zip from its own release tag."
                .into(),
        );
    }
    let pin_str = &pins[0].0;
    let pin = parse_version(pin_str).unwrap();

    let readme = read_utf8(&root.join("README.md"))?;
    let expected_readme = format!("checksum-verified AutoHotkey {pin_str} runtimes");
    if !readme.contains(&expected_readme) {
        return Err(format!(
            "README.md must name the pinned AutoHotkey {pin_str} runtime."
        ));
    }

    // Only stable v2 releases: winget-pkgs also lists v1.1 releases, which this
    // script cannot run under.
    let latest = winget_versions
        .iter()
        .filter_map(|raw| {
            let ver = parse_version(raw.trim())?;
            (ver.0 == 2).then_some(ver)
        })
        .max()
        .ok_or_else(|| "winget lists no stable AutoHotkey v2 release.".to_owned())?;

    if latest > pin {
        return Err(format!(
            "winget offers AutoHotkey {latest}; check.yml pins {pin}. Move the pin, its SHA-256 and README.md together."
        ));
    }

    Ok(format!(
        "AutoHotkey pin {pin} matches winget's latest v2 release, {latest}."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn fixture(check_yml: &str, readme: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "check-runtime-pin-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join(".github/workflows")).unwrap();
        fs::write(root.join(".github/workflows/check.yml"), check_yml).unwrap();
        fs::write(root.join("README.md"), readme).unwrap();
        root
    }

    #[test]
    fn matches_latest_and_ignores_v1_and_prereleases() {
        let root = fixture(
            "https://github.com/AutoHotkey/AutoHotkey/releases/download/v2.0.33/AutoHotkey_2.0.33.zip",
            "uses checksum-verified AutoHotkey 2.0.33 runtimes",
        );
        assert_eq!(
            run(&root, &["1.1.99.99", "2.1-alpha.1", "2.0.33"]),
            Ok("AutoHotkey pin 2.0.33 matches winget's latest v2 release, 2.0.33.".into())
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn refuses_stale_pin_and_numeric_comparison_works() {
        let root = fixture(
            "releases/download/v2.0.33/AutoHotkey_2.0.33.zip",
            "checksum-verified AutoHotkey 2.0.33 runtimes",
        );
        assert_eq!(
            run(&root, &["2.0.33", "2.0.34"]),
            Err("winget offers AutoHotkey 2.0.34; check.yml pins 2.0.33. Move the pin, its SHA-256 and README.md together.".into())
        );
        assert_eq!(
            run(&root, &["2.0.100"]),
            Err("winget offers AutoHotkey 2.0.100; check.yml pins 2.0.33. Move the pin, its SHA-256 and README.md together.".into())
        );
        assert_eq!(
            run(&root, &["1.1.37", "2.1.0-beta.1", ""]),
            Err("winget lists no stable AutoHotkey v2 release.".into())
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn refuses_bad_pin_or_readme_mismatch() {
        let mismatched = fixture(
            "releases/download/v2.0.33/AutoHotkey_2.0.32.zip",
            "checksum-verified AutoHotkey 2.0.33 runtimes",
        );
        assert!(
            run(&mismatched, &["2.0.33"])
                .unwrap_err()
                .contains("exactly one AutoHotkey_<version>.zip")
        );
        fs::remove_dir_all(&mismatched).unwrap();

        let incomplete = fixture("releases/download/v2.0.33", "");
        assert!(run(&incomplete, &["2.0.33"]).is_err());
        fs::remove_dir_all(&incomplete).unwrap();

        let no_zip = fixture("releases/download/v2.0.33/AutoHotkey_2.0.33", "");
        assert!(run(&no_zip, &["2.0.33"]).is_err());
        fs::remove_dir_all(&no_zip).unwrap();

        let non_semver = fixture("releases/download/v2.0-beta/AutoHotkey_2.0-beta.zip", "");
        assert!(run(&non_semver, &["2.0.33"]).is_err());
        fs::remove_dir_all(&non_semver).unwrap();

        // Intervening path segment between tag and AutoHotkey zip must not match.
        let intervening = fixture(
            "releases/download/v2.0.33/extra/AutoHotkey_2.0.33.zip",
            "checksum-verified AutoHotkey 2.0.33 runtimes",
        );
        assert!(run(&intervening, &["2.0.33"]).is_err());
        fs::remove_dir_all(&intervening).unwrap();

        // Unrelated release URL before the AutoHotkey pin must not shadow or break it.
        let preceding_tool = fixture(
            "https://github.com/rhysd/actionlint/releases/download/v1.7.12/actionlint_1.7.12_windows_amd64.zip\n\
             https://github.com/AutoHotkey/AutoHotkey/releases/download/v2.0.33/AutoHotkey_2.0.33.zip\n\
             https://github.com/koalaman/shellcheck/releases/download/v0.11.0/shellcheck-v0.11.0.zip",
            "checksum-verified AutoHotkey 2.0.33 runtimes",
        );
        assert_eq!(
            run(&preceding_tool, &["2.0.33"]),
            Ok("AutoHotkey pin 2.0.33 matches winget's latest v2 release, 2.0.33.".into())
        );
        fs::remove_dir_all(&preceding_tool).unwrap();

        // Non-digit after releases/download/v must not panic or match.
        let non_digit = fixture("releases/download/vabc/AutoHotkey_2.0.33.zip", "");
        assert!(run(&non_digit, &["2.0.33"]).is_err());
        fs::remove_dir_all(&non_digit).unwrap();

        let bad_readme = fixture(
            "releases/download/v2.0.33/AutoHotkey_2.0.33.zip",
            "checksum-verified AutoHotkey 2.0.32 runtimes",
        );
        assert_eq!(
            run(&bad_readme, &["2.0.33"]),
            Err("README.md must name the pinned AutoHotkey 2.0.33 runtime.".into())
        );
        fs::remove_dir_all(&bad_readme).unwrap();
    }

    #[test]
    fn shipped_pin_passes_against_itself() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let check = read_utf8(&root.join(".github/workflows/check.yml")).unwrap();
        let pins = extract_pins(&check);
        assert_eq!(pins.len(), 1);
        let pin = pins[0].0.as_str();
        assert!(
            run(&root, &["1.1.99.99", "2.1-alpha.1", pin])
                .unwrap()
                .contains(&format!("AutoHotkey pin {pin} matches"))
        );
    }
}
