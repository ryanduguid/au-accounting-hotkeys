// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Verifies that `README.md`, `docs/security.md` and `CITATION.cff` agree on
//! the release version, tagged release URL and verification commands, and that
//! shipped hotstrings do not state the retired quarterly super due date.

use crate::read_utf8;
use std::collections::BTreeSet;
use std::path::Path;

const RELEASE_URL: &str = "https://github.com/ryanduguid/au-accounting-hotkeys/releases/";
const ZIP_PREFIX: &str = "au-accounting-hotkeys-v";
const SUPER_FILES: [&str; 2] = [
    "examples/Accounting-hotstrings.ahk",
    "snippets/Fiscal-periods.ahk",
];

fn is_semver(value: &str) -> bool {
    let mut parts = value.split('.');
    let Some(a) = parts.next() else { return false };
    let Some(b) = parts.next() else { return false };
    let Some(c) = parts.next() else { return false };
    parts.next().is_none()
        && [a, b, c]
            .into_iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

fn unquote(value: &str) -> &str {
    let trimmed = value.trim();
    trimmed
        .strip_prefix(['\'', '"'])
        .unwrap_or(trimmed)
        .strip_suffix(['\'', '"'])
        .unwrap_or(trimmed)
}

fn citation_version(citation: &str) -> Option<String> {
    citation.lines().find_map(|line| {
        let rest = line.strip_prefix("version:")?;
        let candidate = unquote(rest);
        is_semver(candidate).then(|| candidate.to_owned())
    })
}

fn citation_license_url(citation: &str) -> Option<String> {
    citation.lines().find_map(|line| {
        let rest = line.strip_prefix("license-url:")?;
        let candidate = unquote(rest);
        (!candidate.is_empty()
            && !candidate
                .chars()
                .any(|c| c.is_whitespace() || c == '\'' || c == '"'))
        .then(|| candidate.to_owned())
    })
}

/// Finds every `au-accounting-hotkeys-v[^\s`]*\.zip` match in `text`.
fn zip_names(text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = text[cursor..].find(ZIP_PREFIX) {
        let start = cursor + rel;
        let run_end = text[start..]
            .find(|c: char| c.is_whitespace() || c == '`')
            .map_or(text.len(), |offset| start + offset);
        let run = &text[start..run_end];
        if let Some(zip_pos) = run.rfind(".zip") {
            let matched = &run[..zip_pos + 4];
            names.push(matched);
            cursor = start + matched.len();
        } else {
            cursor = run_end;
        }
    }
    names
}

/// Extracts the body between a `## <heading>` line and the next `## ` line.
fn markdown_section(text: &str, heading: &str) -> Option<String> {
    let mut lines = text.lines();
    lines.find(|line| *line == heading)?;
    let mut body = Vec::new();
    for line in lines {
        if line.starts_with("## ") {
            return Some(body.join("\n"));
        }
        body.push(line);
    }
    None
}

fn release_links(text: &str) -> BTreeSet<String> {
    let mut links = BTreeSet::new();
    let mut cursor = 0;
    while let Some(rel) = text[cursor..].find(RELEASE_URL) {
        let start = cursor + rel;
        let end = text[start..]
            .find(|c: char| c.is_whitespace() || c == ')')
            .map_or(text.len(), |offset| start + offset);
        links.insert(text[start..end].to_owned());
        cursor = end;
    }
    links
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn consume_semver(text: &str) -> Option<&str> {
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
    Some(&text[..end])
}

/// Finds every whole-word `vMAJOR.MINOR.PATCH` tag in `text`.
fn version_tags(text: &str) -> BTreeSet<String> {
    let mut tags = BTreeSet::new();
    let bytes = text.as_bytes();
    for (at, _) in text.match_indices('v') {
        let prev_is_word = text[..at].chars().next_back().is_some_and(is_word_char);
        if prev_is_word {
            continue;
        }
        let Some(ver) = consume_semver(&text[at + 1..]) else {
            continue;
        };
        let end = at + 1 + ver.len();
        let next_is_word = text[end..].chars().next().is_some_and(is_word_char);
        let has_extra_numeric_part =
            bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit);
        if !next_is_word && !has_extra_numeric_part {
            tags.insert(text[at..end].to_owned());
        }
    }
    tags
}

fn word_due_positions(line: &str) -> Vec<(usize, usize)> {
    line.match_indices("due")
        .filter(|&(start, word)| {
            let prev = line[..start].chars().next_back().is_some_and(is_word_char);
            let next = line[start + word.len()..]
                .chars()
                .next()
                .is_some_and(is_word_char);
            !prev && !next
        })
        .map(|(start, word)| (start, start + word.len()))
        .collect()
}

fn quarter_end_positions(line: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for needle in ["quarter end", "quarter-end"] {
        for (start, m) in line.match_indices(needle) {
            found.push((start, start + m.len()));
        }
    }
    found
}

/// Returns `true` when `text` does not state the retired quarterly super due
/// date (replaced by Payday Super from 1 July 2026).
pub fn no_quarter_end_super_date(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    if lower.contains("28 days")
        || lower.contains("after quarter end")
        || lower.contains("after quarter-end")
    {
        return false;
    }
    for line in lower.lines() {
        let dues = word_due_positions(line);
        if dues.is_empty() {
            continue;
        }
        let quarters = quarter_end_positions(line);
        for &(q_start, q_end) in &quarters {
            for &(d_start, d_end) in &dues {
                if q_end <= d_start && line[q_end..d_start].chars().count() <= 40 {
                    return false;
                }
                if d_end <= q_start && line[d_end..q_start].chars().count() <= 40 {
                    return false;
                }
            }
        }
    }
    true
}

pub fn run(root: &Path) -> Result<String, String> {
    let citation = read_utf8(&root.join("CITATION.cff"))?;
    let version = citation_version(&citation)
        .ok_or_else(|| "CITATION.cff declares no version.".to_owned())?;
    let expected_license_url =
        format!("https://github.com/ryanduguid/au-accounting-hotkeys/blob/v{version}/LICENSE");
    if citation_license_url(&citation).as_deref() != Some(expected_license_url.as_str()) {
        return Err(format!(
            "CITATION.cff license-url must be {expected_license_url}."
        ));
    }

    let expected_zip = format!("{ZIP_PREFIX}{version}.zip");
    let readme = read_utf8(&root.join("README.md"))?;
    let names = zip_names(&readme);
    if names.is_empty() {
        return Err(format!("README.md does not name {expected_zip}."));
    }
    let wrong: Vec<&str> = names
        .into_iter()
        .filter(|name| *name != expected_zip)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if !wrong.is_empty() {
        return Err(format!(
            "README.md names {}; CITATION.cff declares {expected_zip}.",
            wrong.join(", ")
        ));
    }

    let start = markdown_section(&readme, "## Start")
        .ok_or_else(|| "README.md has no Start section.".to_owned())?;
    let links: Vec<String> = release_links(&start).into_iter().collect();
    let expected_release = format!("{RELEASE_URL}tag/v{version}");
    if links.len() != 1 || links[0] != expected_release {
        return Err(format!(
            "README.md Start links {}; CITATION.cff declares {expected_release}.",
            links.join(", ")
        ));
    }
    for asset in [expected_zip.as_str(), "SHA256SUMS"] {
        if !start.contains(asset) {
            return Err(format!("README.md Start does not name {asset}."));
        }
    }

    let security = read_utf8(&root.join("docs/security.md"))?;
    let verify = markdown_section(&security, "## Verify a download")
        .ok_or_else(|| "docs/security.md has no Verify a download section.".to_owned())?;
    let tags: Vec<String> = version_tags(&verify).into_iter().collect();
    let expected_tag = format!("v{version}");
    if tags.len() != 1 || tags[0] != expected_tag {
        return Err(format!(
            "docs/security.md verifies {}; CITATION.cff declares {expected_tag}.",
            tags.join(", ")
        ));
    }
    let required = [
        format!(r".\{expected_zip}"),
        format!(r".\{ZIP_PREFIX}{version}.sigstore.json"),
        "--repo ryanduguid/au-accounting-hotkeys".into(),
        "--signer-workflow ryanduguid/au-accounting-hotkeys/.github/workflows/release.yml".into(),
        format!("--source-ref refs/tags/v{version}"),
    ];
    for needle in &required {
        if !verify.contains(needle.as_str()) {
            return Err(format!(
                "docs/security.md Verify a download lacks {needle}."
            ));
        }
    }
    if !root.join(".github/workflows/release.yml").is_file() {
        return Err(
            "docs/security.md names .github/workflows/release.yml, which does not exist.".into(),
        );
    }

    for rel in SUPER_FILES {
        let text = read_utf8(&root.join(rel))?;
        if !no_quarter_end_super_date(&text) {
            return Err(format!(
                "{rel} states a quarter-end super due date; superannuation guarantee is due within 7 business days of payday from 1 July 2026."
            ));
        }
    }

    Ok(format!(
        "README and release metadata checked for v{version}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn fixture() -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "check-readme-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::create_dir_all(root.join(".github/workflows")).unwrap();
        fs::create_dir_all(root.join("examples")).unwrap();
        fs::create_dir_all(root.join("snippets")).unwrap();

        fs::write(
            root.join("CITATION.cff"),
            "version: 1.4.0\nlicense-url: \"https://github.com/ryanduguid/au-accounting-hotkeys/blob/v1.4.0/LICENSE\"\n",
        )
        .unwrap();
        fs::write(
            root.join("README.md"),
            "## Start\r\nDownload from https://github.com/ryanduguid/au-accounting-hotkeys/releases/tag/v1.4.0\r\n`au-accounting-hotkeys-v1.4.0.zip` and `SHA256SUMS`.\r\n## Next\r\n",
        )
        .unwrap();
        fs::write(
            root.join("docs/security.md"),
            "## Verify a download\nVerify v1.4.0:\n.\\au-accounting-hotkeys-v1.4.0.zip\n.\\au-accounting-hotkeys-v1.4.0.sigstore.json\n--repo ryanduguid/au-accounting-hotkeys\n--signer-workflow ryanduguid/au-accounting-hotkeys/.github/workflows/release.yml\n--source-ref refs/tags/v1.4.0\n## Publish\n",
        )
        .unwrap();
        fs::write(
            root.join(".github/workflows/release.yml"),
            "name: release\n",
        )
        .unwrap();
        fs::write(
            root.join("examples/Accounting-hotstrings.ahk"),
            ":T:zzsg::Please confirm the date and amount of each super guarantee payment.\n",
        )
        .unwrap();
        fs::write(
            root.join("snippets/Fiscal-periods.ahk"),
            ":T:zzfy::Financial year\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn super_due_date_controls() {
        assert!(!no_quarter_end_super_date(
            "Superannuation guarantee for [quarter] is due 28 days after quarter end."
        ));
        assert!(!no_quarter_end_super_date("Paid after quarter-end."));
        assert!(!no_quarter_end_super_date("Quarter-end super is due soon."));
        assert!(!no_quarter_end_super_date(
            "Payment due before quarter end."
        ));
        assert!(no_quarter_end_super_date(
            "Please confirm the date and amount of each super guarantee payment."
        ));
        assert!(no_quarter_end_super_date("Overdue notice without mention."));
        assert!(no_quarter_end_super_date(
            "Due now; this sentence has way more than forty characters before mentioning quarter end."
        ));
    }

    #[test]
    fn helper_edge_cases() {
        assert!(!is_semver("1.2"));
        assert!(!is_semver("1"));
        assert!(!is_semver(""));
        assert!(!is_semver("1.2.a"));
        assert_eq!(
            zip_names("au-accounting-hotkeys-v1.4.0"),
            Vec::<&str>::new()
        );
        assert_eq!(
            version_tags(
                "rev1.2.3 v1.2.3a v1.2 v1.4.0.1 v1.2.3 v1.4.0. au-accounting-hotkeys-v1.3.0.zip v1.5.0.sigstore.json"
            ),
            BTreeSet::from([
                "v1.2.3".to_owned(),
                "v1.3.0".to_owned(),
                "v1.4.0".to_owned(),
                "v1.5.0".to_owned(),
            ])
        );
    }

    #[test]
    fn clean_fixture_and_each_failure_mode() {
        let root = fixture();
        assert_eq!(
            run(&root),
            Ok("README and release metadata checked for v1.4.0".into())
        );

        // Missing version
        fs::write(root.join("CITATION.cff"), "title: test\n").unwrap();
        assert_eq!(run(&root), Err("CITATION.cff declares no version.".into()));

        // Wrong license-url
        fs::write(
            root.join("CITATION.cff"),
            "version: 1.4.0\nlicense-url: https://example.com/LICENSE\n",
        )
        .unwrap();
        assert!(
            run(&root)
                .unwrap_err()
                .contains("CITATION.cff license-url must be")
        );
        fs::remove_dir_all(&root).unwrap();

        // Missing zip in README
        let root = fixture();
        fs::write(root.join("README.md"), "## Start\nNo zip\n## Next\n").unwrap();
        assert_eq!(
            run(&root),
            Err("README.md does not name au-accounting-hotkeys-v1.4.0.zip.".into())
        );

        // Wrong zip in README
        fs::write(
            root.join("README.md"),
            "## Start\nau-accounting-hotkeys-v1.3.0.zip\n## Next\n",
        )
        .unwrap();
        assert!(
            run(&root)
                .unwrap_err()
                .contains("README.md names au-accounting-hotkeys-v1.3.0.zip")
        );

        // Missing Start section
        fs::write(
            root.join("README.md"),
            "au-accounting-hotkeys-v1.4.0.zip\n## Start\nNo following heading\n",
        )
        .unwrap();
        assert_eq!(run(&root), Err("README.md has no Start section.".into()));

        // Wrong Start release link
        fs::write(
            root.join("README.md"),
            "## Start\nhttps://github.com/ryanduguid/au-accounting-hotkeys/releases/latest\nau-accounting-hotkeys-v1.4.0.zip\nSHA256SUMS\n## Next\n",
        )
        .unwrap();
        assert!(run(&root).unwrap_err().contains("README.md Start links"));

        // Missing SHA256SUMS in Start
        fs::write(
            root.join("README.md"),
            "## Start\nhttps://github.com/ryanduguid/au-accounting-hotkeys/releases/tag/v1.4.0\nau-accounting-hotkeys-v1.4.0.zip\n## Next\n",
        )
        .unwrap();
        assert_eq!(
            run(&root),
            Err("README.md Start does not name SHA256SUMS.".into())
        );
        fs::remove_dir_all(&root).unwrap();

        // docs/security.md failures
        let root = fixture();
        fs::write(root.join("docs/security.md"), "# Security\n").unwrap();
        assert_eq!(
            run(&root),
            Err("docs/security.md has no Verify a download section.".into())
        );

        fs::write(
            root.join("docs/security.md"),
            "## Verify a download\nv1.3.0\n## Next\n",
        )
        .unwrap();
        assert!(
            run(&root)
                .unwrap_err()
                .contains("docs/security.md verifies v1.3.0")
        );

        fs::write(
            root.join("docs/security.md"),
            "## Verify a download\nv1.4.0\n## Next\n",
        )
        .unwrap();
        assert!(
            run(&root)
                .unwrap_err()
                .contains("docs/security.md Verify a download lacks")
        );
        fs::remove_dir_all(&root).unwrap();

        // Missing release.yml
        let root = fixture();
        fs::remove_file(root.join(".github/workflows/release.yml")).unwrap();
        assert_eq!(
            run(&root),
            Err(
                "docs/security.md names .github/workflows/release.yml, which does not exist."
                    .into()
            )
        );
        fs::remove_dir_all(&root).unwrap();

        // Quarter-end super date failure
        let root = fixture();
        fs::write(
            root.join("examples/Accounting-hotstrings.ahk"),
            ":T:zzsg::Due 28 days after quarter end.\n",
        )
        .unwrap();
        assert!(
            run(&root)
                .unwrap_err()
                .contains("states a quarter-end super due date")
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn shipped_docs_pass() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(
            run(&root)
                .unwrap()
                .starts_with("README and release metadata checked for v")
        );
    }
}
