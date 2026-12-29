//! Repository walk: gitignore-aware traversal, skip noise dirs, LOC + entrypoint flags.
//! OWNER: RSK-1. Signature is contract — callers: index pipeline, tests.
use crate::model::FileEntry;
use ignore::WalkBuilder;
use std::ffi::OsStr;
use std::path::Path;

const SKIP_DIRS: [&str; 5] = [".git", ".repowalk", "target", "node_modules", ".venv"];

/// Directories whose contents are vendored, generated, or example material:
/// indexed (so references resolve) but noise for a "read this codebase" tour or
/// entrypoint list. Matched as whole path segments at any depth.
const AUXILIARY_DIRS: [&str; 8] = [
    "fixtures", "vendor", "vendored", "examples", "example", "tests", "test", "benches",
];

/// True when a repo-relative, `/`-separated `path` sits under an auxiliary
/// directory. Used to keep fixtures/vendor/examples/tests out of the default
/// reading order and entrypoint headline.
pub fn is_auxiliary_path(path: &str) -> bool {
    path.split('/').any(|seg| {
        AUXILIARY_DIRS
            .iter()
            .any(|dir| seg.eq_ignore_ascii_case(dir))
    })
}

/// Walk `root` (honors .gitignore; skips .git, target, node_modules, .venv).
/// Fills path, lang (by extension), lines, mtime, is_entrypoint (main.rs/lib.rs/fn main/__main__).
pub fn walk(root: &Path) -> anyhow::Result<Vec<FileEntry>> {
    let walker = WalkBuilder::new(root)
        .hidden(false)
        .require_git(false)
        .filter_entry(|e| e.depth() == 0 || !is_noise(e.file_name()))
        .build();
    let mut entries = Vec::new();
    for result in walker {
        let entry = result?;
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let path = entry.path();
        let rel = path.strip_prefix(root)?;
        let bytes = std::fs::read(path)?;
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        entries.push(FileEntry {
            path: rel.to_string_lossy().replace('\\', "/"),
            lang: lang_of(path),
            lines: text.lines().count(),
            mtime: mtime_secs(path),
            is_entrypoint: is_entrypoint(rel, &text),
        });
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

fn is_noise(name: &OsStr) -> bool {
    name.to_str().is_some_and(|n| SKIP_DIRS.contains(&n))
}

pub(crate) fn lang_of(path: &Path) -> String {
    let Some(ext) = path.extension().and_then(OsStr::to_str) else {
        return "other".to_string();
    };
    let ext = ext.to_ascii_lowercase();
    match ext.as_str() {
        "rs" => "rust".to_string(),
        "py" | "pyi" => "python".to_string(),
        "md" => "markdown".to_string(),
        "toml" => "toml".to_string(),
        "json" => "json".to_string(),
        "yml" | "yaml" => "yaml".to_string(),
        "sh" | "bash" => "shell".to_string(),
        "js" | "mjs" | "cjs" => "javascript".to_string(),
        "ts" | "tsx" => "typescript".to_string(),
        "go" => "go".to_string(),
        "html" => "html".to_string(),
        "css" => "css".to_string(),
        "c" | "h" => "c".to_string(),
        "cpp" | "cxx" | "cc" | "hpp" => "cpp".to_string(),
        _ => ext,
    }
}

fn mtime_secs(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Nanosecond mtime since the Unix epoch (`0` when unavailable).
///
/// The cache stamp (R-14) uses this instead of [`mtime_secs`] so two edits
/// inside the same whole second — which truncate to the same `.as_secs()` —
/// still compare as different. Kept as the narrow, per-path primitive the
/// cache composes with [`file_size`]; [`mtime_secs`] stays for callers that
/// only need whole seconds (`FileEntry.mtime`).
pub(crate) fn mtime_nanos(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// File size in bytes (`0` when unavailable).
///
/// Paired with [`mtime_nanos`] and [`content_hash`] in the cache stamp.
pub(crate) fn file_size(path: &Path) -> u64 {
    std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// Hash file contents for cache invalidation when timestamp and size are unchanged.
pub(crate) fn content_hash(path: &Path) -> anyhow::Result<u64> {
    use std::hash::{Hash, Hasher};

    let bytes = std::fs::read(path)?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    Ok(hasher.finish())
}

pub(crate) fn is_entrypoint(rel: &Path, text: &str) -> bool {
    let name = rel.file_name().and_then(OsStr::to_str).unwrap_or("");
    if name == "main.rs" || name == "lib.rs" || name == "__main__.py" {
        return true;
    }
    // Only the language that can actually be an entrypoint. A markdown file
    // that quotes `fn main` is not a program entry, and `fn main_helper` is
    // not `fn main`.
    match rel.extension().and_then(OsStr::to_str) {
        Some("rs") => rust_fn_main(text),
        Some("py") => python_dunder_main(text),
        _ => false,
    }
}

fn rust_fn_main(text: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with("fn main(")
            || trimmed.starts_with("fn main (")
            || trimmed.starts_with("pub fn main(")
            || trimmed.starts_with("pub(crate) fn main(")
            || trimmed.starts_with("async fn main(")
            || trimmed.starts_with("pub async fn main(")
    })
}

fn python_dunder_main(text: &str) -> bool {
    text.lines().any(|line| {
        let code = line.split('#').next().unwrap_or("");
        code.contains("__main__")
    })
}

/// Test-path convention only. Does not establish coverage.
pub fn test_path(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.split('/')
        .any(|p| matches!(p, "test" | "tests" | "__tests__" | "spec"))
        || name.starts_with("test_")
        || name.contains("_test.")
        || name.contains(".test.")
        || name.contains(".spec.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn fixture(name: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        dir.push(format!("repowalk-walk-{}-{}", std::process::id(), name));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn paths(entries: &[FileEntry]) -> Vec<&str> {
        entries.iter().map(|e| e.path.as_str()).collect()
    }

    #[test]
    fn skips_noise_dirs_and_honors_gitignore() {
        let root = fixture("gitignore");
        for dir in [
            "src",
            "target",
            "node_modules/pkg",
            ".venv",
            ".git",
            "ignored",
        ] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join(".gitignore"), "ignored/\n*.log\n").unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}\n").unwrap();
        fs::write(root.join("target/junk.rs"), "fn x() {}\n").unwrap();
        fs::write(root.join("node_modules/pkg/dep.js"), "let x = 1;\n").unwrap();
        fs::write(root.join(".venv/mod.py"), "x = 1\n").unwrap();
        fs::write(root.join(".git/config"), "core = true\n").unwrap();
        fs::write(root.join("ignored/secret.rs"), "fn s() {}\n").unwrap();
        fs::write(root.join("debug.log"), "noise\n").unwrap();

        let entries = walk(&root).unwrap();
        assert_eq!(paths(&entries), vec![".gitignore", "src/main.rs"]);

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn fills_lang_lines_mtime_and_entrypoints() {
        let root = fixture("fields");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {\n    run();\n}\n").unwrap();
        fs::write(
            root.join("src/lib.rs"),
            "pub fn add(a: i32, b: i32) -> i32 { a + b }",
        )
        .unwrap();
        fs::write(
            root.join("tools/report.py"),
            "if __name__ == \"__main__\":\n    main()\n",
        )
        .unwrap();
        fs::write(root.join("README.md"), "# title\n").unwrap();
        fs::write(root.join("empty.rs"), "").unwrap();

        let entries = walk(&root).unwrap();
        let get = |p: &str| entries.iter().find(|e| e.path == p).unwrap();

        let main = get("src/main.rs");
        assert_eq!(main.lang, "rust");
        assert_eq!(main.lines, 3);
        assert!(main.mtime > 0);
        assert!(main.is_entrypoint);

        assert_eq!(get("src/lib.rs").lines, 1);
        assert!(get("src/lib.rs").is_entrypoint);

        let py = get("tools/report.py");
        assert_eq!(py.lang, "python");
        assert_eq!(py.lines, 2);
        assert!(py.is_entrypoint);

        assert_eq!(get("README.md").lang, "markdown");
        assert!(!get("README.md").is_entrypoint);
        assert_eq!(get("empty.rs").lines, 0);

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn entrypoint_does_not_match_a_lookalike_or_a_quote_in_prose() {
        let root = fixture("entry-lookalike");
        fs::write(root.join("helper.rs"), "fn main_helper() {}\n").unwrap();
        fs::write(root.join("app.rs"), "pub fn main() {}\n").unwrap();
        fs::write(root.join("notes.md"), "call `fn main()` to start\n").unwrap();
        fs::write(
            root.join("tool.py"),
            "# see __main__\ndef run():\n    pass\n",
        )
        .unwrap();

        let entries = walk(&root).unwrap();
        let get = |p: &str| entries.iter().find(|e| e.path == p).unwrap();
        assert!(!get("helper.rs").is_entrypoint);
        assert!(get("app.rs").is_entrypoint);
        assert!(!get("notes.md").is_entrypoint);
        assert!(
            !get("tool.py").is_entrypoint,
            "a comment is not an entrypoint"
        );

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_root_is_an_error() {
        assert!(walk(Path::new("/definitely-missing-rsk1")).is_err());
    }

    #[test]
    fn auxiliary_paths_match_whole_directories_only() {
        assert!(is_auxiliary_path("fixtures/sample/a.rs"));
        assert!(is_auxiliary_path("vendor/egui_code_editor/src/lib.rs"));
        assert!(is_auxiliary_path("crates/gui/tests/shell.rs"));
        assert!(is_auxiliary_path("examples/demo/main.rs"));
        assert!(is_auxiliary_path("benches/parse.rs"));
        // Case-insensitive on the segment.
        assert!(is_auxiliary_path("Vendor/lib.rs"));
        // A file *named* like an auxiliary dir is not a directory.
        assert!(!is_auxiliary_path("src/testing.rs"));
        assert!(!is_auxiliary_path("src/tour.rs"));
        assert!(!is_auxiliary_path("crates/core/src/main.rs"));
    }
}
