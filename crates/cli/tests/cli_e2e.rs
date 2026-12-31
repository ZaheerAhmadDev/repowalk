//! End-to-end smoke tests: run the real `repowalk-cli` binary against a copy of
//! `fixtures/sample` and assert on stdout. These complement the unit tests by
//! exercising argument parsing, the pipeline, and rendering together.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Absolute path to the binary Cargo built for this test run.
const BIN: &str = env!("CARGO_BIN_EXE_repowalk");

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("fixtures/sample")
        .canonicalize()
        .expect("fixtures/sample must exist")
}

fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let to = dst.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &to);
        } else {
            fs::copy(entry.path(), &to).unwrap();
        }
    }
}

/// Fresh copy of the sample fixture in a unique temp dir (avoids writing the
/// `.repowalk` cache into the checked-in fixture).
fn temp_repo(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rw-cli-e2e-{}-{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&dir);
    copy_dir(&fixture_root(), &dir);
    dir
}

fn run(args: &[&str]) -> String {
    let output = Command::new(BIN)
        .args(args)
        .output()
        .expect("spawn repowalk-cli");
    assert!(
        output.status.success(),
        "repowalk-cli {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("stdout is utf-8")
}

#[test]
fn map_prints_languages_loc_entrypoints_and_health() {
    let repo = temp_repo("map");
    let out = run(&["map", repo.to_str().unwrap()]);

    assert!(out.contains("Languages:"), "languages line missing:\n{out}");
    assert!(out.contains("rust"), "rust lang missing:\n{out}");
    assert!(out.contains("python"), "python lang missing:\n{out}");
    assert!(out.contains("LOC:"), "loc line missing:\n{out}");
    assert!(
        out.contains("Entrypoints"),
        "entrypoints line missing:\n{out}"
    );
    assert!(out.contains("Module tree"), "module tree missing:\n{out}");
    assert!(
        out.contains("cycles") && out.contains("unresolved"),
        "health line missing:\n{out}"
    );

    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn tour_lists_numbered_reading_order() {
    let repo = temp_repo("tour");
    let out = run(&["tour", repo.to_str().unwrap()]);

    assert!(out.contains("Tour"), "tour header missing:\n{out}");
    assert!(out.contains("1. a.rs"), "first tour item missing:\n{out}");
    assert!(out.contains("2. b.rs"), "second tour item missing:\n{out}");

    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn explain_resolves_a_known_symbol_with_callers() {
    let repo = temp_repo("explain");
    let out = run(&["explain", "greet", repo.to_str().unwrap()]);

    assert!(out.contains("greet"), "symbol name missing:\n{out}");
    assert!(out.contains("util.rs:"), "file:line missing:\n{out}");
    assert!(out.contains("Callers"), "callers section missing:\n{out}");
    assert!(out.contains("helper"), "caller not listed:\n{out}");

    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn explain_reports_unknown_symbol_honestly() {
    let repo = temp_repo("explain-missing");
    let out = run(&["explain", "definitely_not_a_symbol", repo.to_str().unwrap()]);

    assert!(
        out.contains("not found"),
        "expected not-found message:\n{out}"
    );

    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn find_returns_ranked_hits() {
    let repo = temp_repo("find");
    let out = run(&["find", "greet", repo.to_str().unwrap()]);

    assert!(out.contains("util.rs:"), "expected a util.rs hit:\n{out}");
    assert!(out.contains("greet"), "expected the greet symbol:\n{out}");

    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn unknown_subcommand_exits_nonzero() {
    let output = Command::new(BIN)
        .arg("not-a-real-command")
        .output()
        .expect("spawn repowalk-cli");
    assert!(!output.status.success(), "unknown command must fail");
}

#[test]
fn find_json_reports_ranked_hits_and_empty_results() {
    let repo = temp_repo("find-json");
    let path = repo.to_str().unwrap();
    let hits: Vec<repowalk_core::search::Hit> =
        serde_json::from_str(&run(&["find", "e", path, "--json"])).unwrap();
    assert!(hits
        .iter()
        .any(|h| h.path == "util.rs" && h.line == 9 && h.target == "util.rs:9"));
    assert!(hits.len() >= 2);
    assert!(hits.windows(2).all(|pair| pair[0].score >= pair[1].score));
    for query in ["absent_symbol_zzz", " "] {
        assert_eq!(run(&["find", "--json", query, path]).trim(), "[]");
    }
    fs::remove_dir_all(repo).unwrap();
}

#[test]
fn learn_creates_index_and_analysis_caches() {
    let repo = temp_repo("learn");
    let path = repo.to_str().unwrap();
    assert!(run(&["learn", path]).contains("Learned"));
    assert!(repowalk_core::store::cache_path(&repo).is_file());
    assert!(repowalk_core::analysis::analysis_path(&repo).is_file());
    assert!(run(&["learn", path]).contains("Learned"));
    fs::remove_dir_all(repo).unwrap();
}

#[test]
fn find_file_selects_symbols_before_limiting_even_for_shared_names() {
    let repo = temp_repo("find-file");
    let root = repo.to_str().unwrap();
    for dir in ["first", "second"] {
        fs::create_dir_all(repo.join(dir)).unwrap();
        fs::write(repo.join(dir).join("items.py"), "def read_items(): pass\n").unwrap();
    }
    let path = "second/items.py";
    let args = ["find", "read_items", root, "--file", path, "--limit", "1"];
    let text = run(&args);
    assert!(text.starts_with("second/items.py:1"), "{text}");
    let mut json = args.to_vec();
    json.push("--json");
    let hits: Vec<repowalk_core::search::Hit> = serde_json::from_str(&run(&json)).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].target, "second/items.py:1");
    assert_eq!(
        run(&["find", "items.py", root, "--file", path, "--json"]).trim(),
        "[]"
    );
    let bad = Command::new(BIN)
        .args(["find", "read_items", root, "--file", "items.py"])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("Unknown indexed file"));
    fs::remove_dir_all(repo).unwrap();
}

#[test]
fn find_limit_applies_to_text_and_json() {
    let repo = temp_repo("find-limit");
    let path = repo.to_str().unwrap();
    let text = run(&["find", "e", path, "--limit", "1"]);
    assert_eq!(text.lines().count(), 1);
    let json = run(&["find", "e", path, "--json", "--limit", "1"]);
    let hits: Vec<repowalk_core::search::Hit> = serde_json::from_str(&json).unwrap();
    assert_eq!(hits.len(), 1);
    assert!(text.starts_with(&format!("{}:{}", hits[0].path, hits[0].line)));
    assert_eq!(
        run(&["find", "e", path, "--json", "--limit", "0"]).trim(),
        "[]"
    );
    fs::remove_dir_all(repo).unwrap();
}
