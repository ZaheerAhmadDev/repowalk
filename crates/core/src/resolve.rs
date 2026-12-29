//! Call-site → symbol resolution with explicit confidence tiers (plan §7.1).
//! OWNER: RSK-5.
//!
//! Tier order, exactly as the plan specifies: no candidates → Unresolved,
//! same file → Exact, same module (shared path prefix ≥ 1 dir) → Exact,
//! unique global candidate → NameOnly. Ties in the best tier → Ambiguous.
//! Candidate lists and match sets are sorted, so the result never depends
//! on input ordering.
use crate::model::{CallSite, Confidence, Edge, EdgeKind, FileEntry, Import, Symbol};
use std::collections::{BTreeMap, BTreeSet};

/// Resolve call sites to edges: Exact (same file/module), NameOnly (unique global),
/// Ambiguous (multiple candidates), Unresolved (none). Deterministic.
pub fn resolve(files: &[FileEntry], symbols: &[Symbol], sites: &[CallSite]) -> Vec<Edge> {
    let known: BTreeSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    let mut by_name: BTreeMap<&str, Vec<&Symbol>> = BTreeMap::new();
    let mut by_qualified: BTreeMap<String, Vec<&Symbol>> = BTreeMap::new();
    for sym in symbols {
        // Rust module declarations are navigable definitions, but cannot
        // own a call target (e.g. painter.text() vs a sibling mod text).
        if sym.kind == crate::model::SymbolKind::Mod {
            continue;
        }
        // Only resolve into files the index actually knows.
        if !known.contains(sym.file.as_str()) {
            continue;
        }
        by_name.entry(sym.name.as_str()).or_default().push(sym);
        if let Some(container) = &sym.container {
            by_qualified
                .entry(format!("{container}::{}", sym.name))
                .or_default()
                .push(sym);
        }
    }
    for cands in by_name.values_mut().chain(by_qualified.values_mut()) {
        cands.sort_by(|a, b| a.id.cmp(&b.id));
    }

    sites
        .iter()
        .map(|site| {
            let empty = Vec::new();
            let cands = by_qualified
                .get(site.callee.as_str())
                .or_else(|| by_name.get(site.callee.as_str()))
                .unwrap_or(&empty);
            let local = |matches: &dyn Fn(&Symbol) -> bool| {
                let mut hits = cands.iter().filter(|s| matches(s));
                let first = hits.next()?;
                let confidence = if hits.next().is_some() {
                    Confidence::Ambiguous
                } else {
                    Confidence::Exact
                };
                Some((first.id.clone(), confidence))
            };
            let (callee, confidence) = local(&|s| s.file == site.file)
                .or_else(|| local(&|s| same_module(&site.file, &s.file)))
                .unwrap_or_else(|| match cands.as_slice() {
                    [] => (site.callee.clone(), Confidence::Unresolved),
                    [only] => (only.id.clone(), Confidence::NameOnly),
                    [first, ..] => (first.id.clone(), Confidence::Ambiguous),
                });
            Edge {
                caller: site.enclosing.clone().unwrap_or_else(|| site.file.clone()),
                callee,
                line: site.line,
                kind: EdgeKind::Call,
                confidence,
            }
        })
        .collect()
}

/// Resolve imports to file-level Import edges where the target is identifiable.
/// Direct path hit → Exact, unique repo-suffix hit → NameOnly, several hits →
/// Ambiguous, none → Unresolved (callee keeps the raw target).
pub fn resolve_imports(files: &[FileEntry], imports: &[Import]) -> Vec<Edge> {
    let known: BTreeSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    let crate_roots: BTreeSet<String> = files
        .iter()
        .filter(|f| matches!(file_name(&f.path), "main.rs" | "lib.rs"))
        .map(|f| parent_path(&f.path).to_string())
        .collect();

    let mut suffixes = None;
    imports
        .iter()
        .map(|imp| {
            let cands = import_candidates(&imp.target, &imp.file, &crate_roots);
            let (callee, confidence) = match import_tier(&cands, &known, &mut suffixes) {
                Some((path, tier)) => (path.to_string(), tier),
                None => (imp.target.clone(), Confidence::Unresolved),
            };
            Edge {
                caller: imp.file.clone(),
                callee,
                line: 0,
                kind: EdgeKind::Import,
                confidence,
            }
        })
        .collect()
}

/// True when both paths share at least one leading directory (plan §7.1:
/// "same module (shared path prefix ≥ 1 dir)").
fn same_module(a: &str, b: &str) -> bool {
    let (pa, pb) = (parent_dirs(a), parent_dirs(b));
    pa.iter().zip(pb.iter()).take_while(|(x, y)| x == y).count() >= 1
}

fn parent_dirs(path: &str) -> Vec<&str> {
    match path.rsplit_once('/') {
        Some((parent, _)) => parent.split('/').filter(|c| !c.is_empty()).collect(),
        None => Vec::new(),
    }
}

fn parent_path(path: &str) -> &str {
    path.rsplit_once('/')
        .map(|(parent, _)| parent)
        .unwrap_or("")
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn path_join(base: &str, rest: &str) -> String {
    if base.is_empty() {
        rest.to_string()
    } else {
        format!("{base}/{rest}")
    }
}

/// Candidate files for one import target, sorted and deduplicated.
fn import_candidates(target: &str, from_file: &str, crate_roots: &BTreeSet<String>) -> Vec<String> {
    let target = target.trim();
    let from_dir = parent_path(from_file);
    let mut bases: Vec<String> = Vec::new();
    let rest: &str;
    let mut rust = false;
    let mut python = false;

    if target.starts_with('.') {
        // Python relative import: n leading dots → n-1 dirs up from the file.
        let dots = target.chars().take_while(|&c| c == '.').count();
        let mut base = from_dir.to_string();
        for _ in 1..dots {
            base = parent_path(&base).to_string();
        }
        bases.push(base);
        rest = &target[dots..];
        python = true;
    } else if let Some(r) = target.strip_prefix("crate::") {
        rust = true;
        rest = r;
        push_crate_roots(&mut bases, crate_roots);
    } else if let Some(r) = target.strip_prefix("self::") {
        rust = true;
        rest = r;
        bases.push(from_dir.to_string());
    } else if target.starts_with("super::") || target.starts_with("super.") {
        let mut r = target;
        let mut up = 0;
        while let Some(next) = r
            .strip_prefix("super::")
            .or_else(|| r.strip_prefix("super."))
        {
            up += 1;
            r = next;
        }
        let mut base = from_dir.to_string();
        for _ in 0..up {
            base = parent_path(&base).to_string();
        }
        bases.push(base);
        rest = r;
        rust = target.contains("::");
        python = !rust;
    } else if let Some(r) = target.strip_prefix("mod ") {
        // Rust `mod foo;` declaration → sibling module file.
        rust = true;
        rest = r.trim();
        bases.push(from_dir.to_string());
    } else if target.contains("::") {
        rust = true;
        rest = target;
        push_crate_roots(&mut bases, crate_roots);
    } else {
        // Bare / Python absolute path: repo root plus crate roots.
        rust = true;
        python = true;
        rest = target;
        push_crate_roots(&mut bases, crate_roots);
    }

    let segs: Vec<&str> = rest.split([':', '.']).filter(|s| !s.is_empty()).collect();

    let mut out: BTreeSet<String> = BTreeSet::new();
    for base in &bases {
        if segs.is_empty() {
            if rust {
                out.insert(path_join(base, "mod.rs"));
            }
            if python {
                out.insert(path_join(base, "__init__.py"));
            }
            continue;
        }
        let joined = segs.join("/");
        if rust {
            out.insert(path_join(base, &format!("{joined}.rs")));
            out.insert(path_join(base, &format!("{joined}/mod.rs")));
            if segs.len() > 1 {
                // Last segment may be an inline module inside its parent's file.
                out.insert(path_join(
                    base,
                    &format!("{}.rs", segs[..segs.len() - 1].join("/")),
                ));
            }
        }
        if python {
            out.insert(path_join(base, &format!("{joined}.py")));
            out.insert(path_join(base, &format!("{joined}/__init__.py")));
        }
    }
    out.into_iter().collect()
}

fn push_crate_roots(bases: &mut Vec<String>, crate_roots: &BTreeSet<String>) {
    if crate_roots.is_empty() {
        bases.push(String::new());
    } else {
        bases.extend(crate_roots.iter().cloned());
    }
}

/// Keep the lexicographically first hit and whether another distinct path
/// matched. A path can satisfy several candidates, but only counts once.
#[derive(Clone, Copy)]
pub(crate) struct PathHit<'a> {
    pub first: &'a str,
    multiple: bool,
}

impl<'a> PathHit<'a> {
    fn single(path: &'a str) -> Self {
        Self {
            first: path,
            multiple: false,
        }
    }

    fn merge(self, other: Self) -> Self {
        Self {
            first: self.first.min(other.first),
            multiple: self.multiple || other.multiple || self.first != other.first,
        }
    }

    fn classify(self, single: Confidence) -> (&'a str, Confidence) {
        (
            self.first,
            if self.multiple {
                Confidence::Ambiguous
            } else {
                single
            },
        )
    }
}

/// Index only suffixes after a separator, borrowing from the snapshot.
/// Build lazily on the first miss to keep direct-only projects cheap.
pub(crate) fn path_suffixes<'a>(
    paths: impl Iterator<Item = &'a str>,
) -> BTreeMap<&'a str, PathHit<'a>> {
    let mut suffixes = BTreeMap::new();
    for path in paths {
        let hit = PathHit::single(path);
        for (offset, _) in path.match_indices('/') {
            suffixes
                .entry(&path[offset + 1..])
                .and_modify(|old| *old = hit.merge(*old))
                .or_insert(hit);
        }
    }
    suffixes
}

fn import_tier<'a>(
    cands: &[String],
    known: &BTreeSet<&'a str>,
    suffixes: &mut Option<BTreeMap<&'a str, PathHit<'a>>>,
) -> Option<(&'a str, Confidence)> {
    let exact = cands
        .iter()
        .filter_map(|c| known.get(c.as_str()).copied().map(PathHit::single))
        .reduce(PathHit::merge);
    if let Some(hit) = exact {
        return Some(hit.classify(Confidence::Exact));
    }
    let by_suffix = suffixes.get_or_insert_with(|| path_suffixes(known.iter().copied()));
    cands
        .iter()
        .filter_map(|c| by_suffix.get(c.as_str()).copied())
        .reduce(PathHit::merge)
        .map(|hit| hit.classify(Confidence::NameOnly))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SymbolKind;

    fn file(path: &str) -> FileEntry {
        FileEntry {
            path: path.into(),
            lang: "rust".into(),
            lines: 50,
            mtime: 0,
            is_entrypoint: false,
        }
    }

    fn entrypoint(path: &str) -> FileEntry {
        FileEntry {
            is_entrypoint: true,
            ..file(path)
        }
    }

    fn sym(file: &str, line: usize, name: &str) -> Symbol {
        Symbol {
            id: format!("{file}:{line}"),
            name: name.into(),
            kind: SymbolKind::Function,
            signature: format!("fn {name}()"),
            doc: String::new(),
            start_line: line,
            end_line: line + 1,
            container: None,
            file: file.into(),
        }
    }

    fn call(file: &str, callee: &str, line: usize, enclosing: Option<&str>) -> CallSite {
        CallSite {
            file: file.into(),
            callee: callee.into(),
            line,
            enclosing: enclosing.map(str::to_string),
        }
    }

    fn imp(file: &str, target: &str) -> Import {
        Import {
            file: file.into(),
            target: target.into(),
        }
    }

    // ---- resolve(): all four confidence tiers ----

    #[test]
    fn rust_module_is_not_a_callable_target() {
        let mut module = sym("src/main.rs", 2, "text");
        module.kind = SymbolKind::Mod;
        let edges = resolve(
            &[file("src/main.rs")],
            &[module],
            &[call("src/main.rs", "text", 9, None)],
        );
        assert_eq!(edges[0].confidence, Confidence::Unresolved);
    }

    #[test]
    fn shared_directory_does_not_break_a_tie() {
        let files = [file("src/main.rs"), file("src/a.rs"), file("src/b.rs")];
        let symbols = [sym("src/a.rs", 1, "run"), sym("src/b.rs", 1, "run")];
        let edges = resolve(&files, &symbols, &[call("src/main.rs", "run", 9, None)]);
        assert_eq!(edges[0].confidence, Confidence::Ambiguous);
    }

    #[test]
    fn tier_exact_same_file() {
        let files = vec![file("src/a.rs")];
        let symbols = vec![sym("src/a.rs", 1, "caller"), sym("src/a.rs", 10, "helper")];
        let sites = vec![call("src/a.rs", "helper", 5, Some("src/a.rs:1"))];

        let edges = resolve(&files, &symbols, &sites);
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].caller, "src/a.rs:1");
        assert_eq!(edges[0].callee, "src/a.rs:10");
        assert_eq!(edges[0].line, 5);
        assert_eq!(edges[0].kind, EdgeKind::Call);
        assert_eq!(edges[0].confidence, Confidence::Exact);
    }

    #[test]
    fn tier_exact_same_module_shared_dir_prefix() {
        // Callers in src/app, callee in src/lib: shared prefix "src" ≥ 1 dir.
        let files = vec![file("src/app/main.rs"), file("src/lib/util.rs")];
        let symbols = vec![sym("src/lib/util.rs", 7, "util_fn")];
        let sites = vec![call(
            "src/app/main.rs",
            "util_fn",
            3,
            Some("src/app/main.rs:1"),
        )];

        let edges = resolve(&files, &symbols, &sites);
        assert_eq!(edges[0].callee, "src/lib/util.rs:7");
        assert_eq!(edges[0].confidence, Confidence::Exact);
    }

    #[test]
    fn tier_name_only_unique_global() {
        // lib/ vs helpers/ share no directory → not same module, but unique.
        let files = vec![file("lib/main.rs"), file("helpers/util.rs")];
        let symbols = vec![sym("helpers/util.rs", 4, "util_fn")];
        let sites = vec![call("lib/main.rs", "util_fn", 9, Some("lib/main.rs:1"))];

        let edges = resolve(&files, &symbols, &sites);
        assert_eq!(edges[0].callee, "helpers/util.rs:4");
        assert_eq!(edges[0].confidence, Confidence::NameOnly);
    }

    #[test]
    fn tier_ambiguous_multiple_candidates() {
        let files = vec![
            file("lib/main.rs"),
            file("helpers/a.rs"),
            file("helpers/b.rs"),
        ];
        let symbols = vec![
            sym("helpers/b.rs", 1, "util_fn"),
            sym("helpers/a.rs", 3, "util_fn"),
        ];
        let sites = vec![call("lib/main.rs", "util_fn", 9, None)];

        let edges = resolve(&files, &symbols, &sites);
        assert_eq!(edges[0].confidence, Confidence::Ambiguous);
        // Deterministic pick: lowest symbol id, independent of input order.
        assert_eq!(edges[0].callee, "helpers/a.rs:3");
        // Caller falls back to the file when no enclosing symbol is known.
        assert_eq!(edges[0].caller, "lib/main.rs");

        let reversed: Vec<Symbol> = symbols.iter().rev().cloned().collect();
        let again = resolve(&files, &reversed, &sites);
        assert_eq!(again[0].callee, edges[0].callee);
        assert_eq!(again[0].confidence, Confidence::Ambiguous);
    }

    #[test]
    fn tier_unresolved_no_candidates() {
        let files = vec![file("src/main.rs")];
        let symbols = vec![sym("src/main.rs", 1, "main")];
        let sites = vec![call("src/main.rs", "nowhere", 12, Some("src/main.rs:1"))];

        let edges = resolve(&files, &symbols, &sites);
        assert_eq!(edges[0].callee, "nowhere");
        assert_eq!(edges[0].confidence, Confidence::Unresolved);
    }

    #[test]
    fn qualified_map_beats_ambiguous_plain_name() {
        // Two `render` symbols: only the Widget::render one matches the callee.
        let mut widget = sym("ui/button.rs", 5, "render");
        widget.container = Some("Widget".into());
        let mut panel = sym("ui/panel.rs", 5, "render");
        panel.container = Some("Panel".into());
        let files = vec![
            file("app/main.rs"),
            file("ui/button.rs"),
            file("ui/panel.rs"),
        ];
        let symbols = vec![panel, widget];
        let sites = vec![call("app/main.rs", "Widget::render", 2, None)];

        let edges = resolve(&files, &symbols, &sites);
        assert_eq!(edges[0].callee, "ui/button.rs:5");
        assert_eq!(edges[0].confidence, Confidence::NameOnly);
    }

    #[test]
    fn symbols_outside_the_index_are_ignored() {
        let files = vec![file("src/main.rs")];
        let symbols = vec![sym("ghost/mod.rs", 1, "phantom")];
        let sites = vec![call("src/main.rs", "phantom", 4, None)];

        let edges = resolve(&files, &symbols, &sites);
        assert_eq!(edges[0].confidence, Confidence::Unresolved);
    }

    // ---- resolve_imports(): file-level resolution ----

    #[test]
    fn import_exact_crate_path() {
        let files = vec![entrypoint("src/main.rs"), file("src/model.rs")];
        let imports = vec![imp("src/main.rs", "crate::model")];

        let edges = resolve_imports(&files, &imports);
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].caller, "src/main.rs");
        assert_eq!(edges[0].callee, "src/model.rs");
        assert_eq!(edges[0].line, 0);
        assert_eq!(edges[0].kind, EdgeKind::Import);
        assert_eq!(edges[0].confidence, Confidence::Exact);
    }

    #[test]
    fn import_exact_python_relative() {
        let files = vec![file("pkg/mod.py"), file("pkg/dep.py")];
        let imports = vec![imp("pkg/mod.py", ".dep")];

        let edges = resolve_imports(&files, &imports);
        assert_eq!(edges[0].callee, "pkg/dep.py");
        assert_eq!(edges[0].confidence, Confidence::Exact);
    }

    #[test]
    fn import_name_only_unique_suffix() {
        let files = vec![file("libs/util.py")];
        let imports = vec![imp("app/main.py", "util")];

        let edges = resolve_imports(&files, &imports);
        assert_eq!(edges[0].callee, "libs/util.py");
        assert_eq!(edges[0].confidence, Confidence::NameOnly);
    }

    #[test]
    fn import_ambiguous_across_crate_roots() {
        let files = vec![
            entrypoint("bin/a/main.rs"),
            entrypoint("bin/b/main.rs"),
            file("bin/a/shared.rs"),
            file("bin/b/shared.rs"),
        ];
        let imports = vec![imp("bin/a/main.rs", "crate::shared")];

        let edges = resolve_imports(&files, &imports);
        assert_eq!(edges[0].confidence, Confidence::Ambiguous);
        assert_eq!(edges[0].callee, "bin/a/shared.rs");
    }

    #[test]
    fn import_unresolved_keeps_raw_target() {
        let files = vec![entrypoint("src/main.rs")];
        let imports = vec![imp("src/main.rs", "crate::missing")];

        let edges = resolve_imports(&files, &imports);
        assert_eq!(edges[0].callee, "crate::missing");
        assert_eq!(edges[0].confidence, Confidence::Unresolved);
    }

    #[test]
    fn suffix_lookup_matches_distinct_paths_in_sorted_order() {
        let known = BTreeSet::from(["z/util.py", "a/util/__init__.py", "pkg/sub/item.py"]);
        let mut suffixes = None;
        let mut tier = |names: &[&str]| {
            let names: Vec<_> = names.iter().map(|s| s.to_string()).collect();
            import_tier(&names, &known, &mut suffixes)
        };
        assert_eq!(tier(&["til.py"]), None);
        assert_eq!(
            tier(&["item.py", "sub/item.py"]),
            Some(("pkg/sub/item.py", Confidence::NameOnly))
        );
        assert_eq!(
            tier(&["util.py", "util/__init__.py"]),
            Some(("a/util/__init__.py", Confidence::Ambiguous))
        );
        assert_eq!(
            tier(&["z/util.py", "util/__init__.py"]),
            Some(("z/util.py", Confidence::Exact))
        );
    }

    #[test]
    fn imports_are_deterministic() {
        let files = vec![
            entrypoint("bin/a/main.rs"),
            entrypoint("bin/b/main.rs"),
            file("bin/a/shared.rs"),
            file("bin/b/shared.rs"),
        ];
        let imports = vec![imp("bin/a/main.rs", "crate::shared")];
        let first = resolve_imports(&files, &imports);
        let second = resolve_imports(&files, &imports);
        assert_eq!(first[0].callee, second[0].callee);
        assert_eq!(first[0].confidence, second[0].confidence);
    }
}
