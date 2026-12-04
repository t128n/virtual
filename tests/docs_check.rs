#![forbid(unsafe_code)]

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use virtual_core::model::SurfaceSpec;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn slugify(heading: &str) -> String {
    let mut out = String::new();
    let mut prev_hyphen = false;
    for ch in heading.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() || lower == '_' {
            out.push(lower);
            prev_hyphen = false;
        } else if (lower == ' ' || lower == '-') && !prev_hyphen && !out.is_empty() {
            out.push('-');
            prev_hyphen = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn collect_headings(md: &str) -> BTreeSet<String> {
    let mut anchors = BTreeSet::new();
    let mut in_code = false;
    for line in md.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            anchors.insert(slugify(rest));
        } else if let Some(rest) = trimmed.strip_prefix("### ") {
            anchors.insert(slugify(rest));
        }
    }
    anchors
}

fn doc_files(root: &Path) -> Vec<(&'static str, String)> {
    let names = [
        "docs/quick-start-http.md",
        "docs/quick-start-cli.md",
        "docs/learn.md",
        "docs/reference.md",
    ];
    names
        .into_iter()
        .map(|rel| {
            let content = std::fs::read_to_string(root.join(rel)).unwrap();
            (rel, content)
        })
        .collect()
}

#[test]
fn examples_check_all_json_blocks_deserialize_as_surface_spec() {
    let root = repo_root();
    let mut checked = 0usize;
    for (rel, content) in doc_files(&root) {
        let mut lines = content.lines();
        while let Some(line) = lines.next() {
            if line.trim() == "```json" {
                let mut block = String::new();
                for inner in lines.by_ref() {
                    if inner.trim() == "```" {
                        break;
                    }
                    block.push_str(inner);
                    block.push('\n');
                }
                serde_json::from_str::<SurfaceSpec>(&block)
                    .unwrap_or_else(|e| panic!("{rel}: invalid SurfaceSpec JSON:\n{block}\nerr: {e}"));
                checked += 1;
            }
        }
    }
    assert!(checked >= 6, "expected at least 6 JSON examples, found {checked}");
}

#[test]
fn coverage_check_every_public_surface_has_reference_entry_and_learn_link() {
    let root = repo_root();
    let ref_md = std::fs::read_to_string(root.join("docs/reference.md")).unwrap();
    let ref_anchors = collect_headings(&ref_md);

    let expected_entries = [
        "virtual-serve",
        "virtual-list",
        "virtual-put",
        "virtual-rm",
        "virtual-events",
        "get-v1health",
        "get-v1surfaces",
        "put-v1surfacesid",
        "patch-v1surfacesid",
        "get-v1surfacesid",
        "delete-v1surfacesid",
        "get-v1events",
        "surfacestore",
        "surfacespec",
        "surfacepatch",
        "surfacesummary",
        "componentspec",
        "placement",
        "anchor",
        "edge",
        "monitortarget",
        "themeoverride",
        "virtualevent",
    ];

    for entry in expected_entries {
        assert!(
            ref_anchors.contains(entry),
            "missing reference entry #{entry} in docs/reference.md"
        );
    }

    // Every ### entry in reference.md must link to learn.md#...
    let sections: Vec<&str> = ref_md.split("\n### ").skip(1).collect();
    for sec in sections {
        let title = sec.lines().next().unwrap_or("");
        assert!(
            sec.contains("learn.md#"),
            "reference entry `{title}` is missing a link to learn.md"
        );
    }
}

#[test]
fn links_and_urls_check_all_internal_links_resolve_and_match_urls_list() {
    let root = repo_root();
    let files = doc_files(&root);
    let mut anchors_by_file: HashMap<&str, BTreeSet<String>> = HashMap::new();
    let mut published_urls = BTreeSet::new();

    for (rel, content) in &files {
        let anchors = collect_headings(content);
        published_urls.insert((*rel).to_string());
        for a in &anchors {
            published_urls.insert(format!("{rel}#{a}"));
        }
        anchors_by_file.insert(*rel, anchors);
    }

    // Check links in docs/* and README.md
    let mut all_to_check: Vec<(&str, String)> = files.clone();
    all_to_check.push((
        "README.md",
        std::fs::read_to_string(root.join("README.md")).unwrap(),
    ));

    for (rel, content) in &all_to_check {
        let base_dir = Path::new(rel).parent().unwrap_or(Path::new(""));
        let mut idx = 0;
        while let Some(open) = content[idx..].find("](") {
            let start = idx + open + 2;
            let Some(close) = content[start..].find(')') else {
                break;
            };
            let target = &content[start..start + close];
            idx = start + close + 1;

            if target.starts_with("http://") || target.starts_with("https://") {
                continue;
            }
            let (path_part, frag_part) = match target.split_once('#') {
                Some((p, f)) => (p, Some(f)),
                None => (target, None),
            };
            let resolved_rel = if path_part.is_empty() {
                (*rel).to_string()
            } else {
                let joined = base_dir.join(path_part);
                joined.to_string_lossy().replace('\\', "/")
            };

            assert!(
                root.join(&resolved_rel).exists(),
                "{rel}: broken link target `{target}` -> `{resolved_rel}`"
            );
            if let Some(frag) = frag_part
                && let Some(anchors) = anchors_by_file.get(resolved_rel.as_str())
            {
                assert!(
                    anchors.contains(frag),
                    "{rel}: broken anchor `#{frag}` in `{resolved_rel}`"
                );
            }
        }
    }

    // Check docs/urls.txt and docs/redirects.json
    let urls_raw = std::fs::read_to_string(root.join("docs/urls.txt")).unwrap();
    let committed_urls: BTreeSet<String> = urls_raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let redirects: HashMap<String, String> = serde_json::from_str(
        &std::fs::read_to_string(root.join("docs/redirects.json")).unwrap(),
    )
    .unwrap();

    for url in &published_urls {
        assert!(
            committed_urls.contains(url),
            "published URL `{url}` missing from docs/urls.txt"
        );
    }
    for old_url in &committed_urls {
        assert!(
            published_urls.contains(old_url) || redirects.contains_key(old_url),
            "removed URL `{old_url}` has no entry in docs/redirects.json"
        );
    }
}
