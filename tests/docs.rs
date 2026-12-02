//! Checks the READMEs and the user guide: every relative link and image points at a file that
//! exists, every `#anchor` matches a heading, the Korean and English guides have the same pages, and
//! everything linked is shipped in the release bundle (`scripts/package.sh`).

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The Markdown files a reader sees: the READMEs, the build notes and the guide in both languages.
fn documents() -> Vec<PathBuf> {
    let mut files = vec![
        root().join("README.md"),
        root().join("README.en.md"),
        root().join("BUILD.md"),
    ];
    for language in ["ko", "en"] {
        files.extend(
            pages(language)
                .iter()
                .map(|page| root().join("docs").join(language).join(page)),
        );
    }
    files
}

/// The guide's page names in one language.
fn pages(language: &str) -> BTreeSet<String> {
    std::fs::read_dir(root().join("docs").join(language))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".md"))
        .collect()
}

/// Lines outside fenced code blocks, with inline code removed.
fn prose(text: &str) -> Vec<String> {
    let mut fenced = false;
    let mut lines = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        // Drop `code` spans so their contents are not read as links.
        let mut kept = String::new();
        for (i, part) in line.split('`').enumerate() {
            if i % 2 == 0 {
                kept.push_str(part);
            }
        }
        lines.push(kept);
    }
    lines
}

/// Link and image targets: `[text](target)`, `![alt](target)` and `<img src="target">`.
fn targets(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in prose(text) {
        let mut rest = line.as_str();
        while let Some(start) = rest.find("](") {
            let after = &rest[start + 2..];
            let Some(end) = after.find(')') else { break };
            // Drop an optional title: (path "title")
            let target = after[..end].split_whitespace().next().unwrap_or("");
            found.push(target.to_string());
            rest = &after[end..];
        }
        let mut rest = line.as_str();
        while let Some(start) = rest.find("src=\"") {
            let after = &rest[start + 5..];
            let Some(end) = after.find('"') else { break };
            found.push(after[..end].to_string());
            rest = &after[end..];
        }
    }
    found
}

/// GitHub's anchor for a heading: lowercase, punctuation other than `-` and `_` removed, spaces
/// turned into `-`.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// Anchors of every heading in a Markdown file. Repeated headings get `-1`, `-2`, … as on GitHub.
fn anchors(text: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    for line in prose(text) {
        let level = line.chars().take_while(|&c| c == '#').count();
        if level == 0 || !line[level..].starts_with(' ') {
            continue;
        }
        let base = slug(&line[level..]);
        let mut anchor = base.clone();
        let mut n = 0;
        while seen.contains(&anchor) {
            n += 1;
            anchor = format!("{base}-{n}");
        }
        seen.insert(anchor);
    }
    seen
}

/// Removes `.` and `..` from a path without touching the file system.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// What `scripts/package.sh` copies into the bundle (its `docs="…"` line).
fn shipped() -> Vec<PathBuf> {
    let script = std::fs::read_to_string(root().join("scripts/package.sh")).unwrap();
    let line = script
        .lines()
        .find_map(|line| line.strip_prefix("docs=\""))
        .expect("scripts/package.sh has no docs=\"…\" line");
    line.trim_end_matches('"')
        .split_whitespace()
        .map(PathBuf::from)
        .collect()
}

#[test]
fn links_images_and_anchors_resolve() {
    let shipped = shipped();
    let mut problems = Vec::new();
    for file in documents() {
        let text = std::fs::read_to_string(&file).unwrap();
        let name = file.strip_prefix(root()).unwrap().display().to_string();
        for target in targets(&text) {
            if target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            let (path, anchor) = match target.split_once('#') {
                Some((path, anchor)) => (path, Some(anchor)),
                None => (target.as_str(), None),
            };
            let linked = if path.is_empty() {
                file.clone()
            } else {
                normalize(&file.parent().unwrap().join(path))
            };
            if !linked.exists() {
                problems.push(format!("{name}: {target}: no such file"));
                continue;
            }
            let relative = linked.strip_prefix(root()).unwrap_or(&linked);
            if !shipped.iter().any(|entry| relative.starts_with(entry)) {
                problems.push(format!(
                    "{name}: {target}: not shipped in the release bundle (scripts/package.sh)"
                ));
            }
            if let Some(anchor) = anchor {
                let headings = std::fs::read_to_string(&linked).unwrap_or_default();
                if !anchors(&headings).contains(anchor) {
                    problems.push(format!("{name}: {target}: no heading with this anchor"));
                }
            }
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn the_korean_and_english_guides_have_the_same_pages() {
    assert_eq!(pages("ko"), pages("en"));
}

#[test]
fn every_shipped_document_exists() {
    for path in shipped() {
        assert!(root().join(&path).exists(), "{}", path.display());
    }
}

#[test]
fn anchors_follow_github() {
    assert_eq!(slug("Quick start"), "quick-start");
    assert_eq!(slug("피부 보정 (실험 기능)"), "피부-보정-실험-기능");
    assert_eq!(slug("Files & logs"), "files--logs");
    let text = "# A\n\n```\n# not a heading\n```\n\n## A\n";
    assert_eq!(anchors(text), BTreeSet::from(["a".into(), "a-1".into()]));
}
