//! v2 learn pipeline: turn a repo into `(Index, Analysis)` in ordered phases,
//! with an incremental per-file cache so a re-learn only re-analyzes what
//! changed (F1 "Repo 101", F10 "fast & incremental indexing").
//!
//! Phases: `walk` → `parse` → `resolve` → `analyze` → `cache`. The
//! `parse`/`resolve` half is delegated to [`crate::pipeline`] (the single source
//! of truth for resolve/timestamp logic); `learn` keeps the walk result itself
//! so the incremental stamps below always see the *fresh* file list, even when
//! `index.json` was served from cache.
//!
//! # Incremental cache (F10)
//!
//! Each file gets a cheap stamp of `(mtime in nanoseconds, byte size)` —
//! persisted next to the analysis in `<root>/.repowalk/analysis-stamps.json`.
//! Nanosecond mtime catches two edits inside one whole second, and byte size
//! catches a `git checkout` / `touch -r` that preserved the mtime (R-14); the
//! old `(seconds, line count)` stamp let both through as a false hit. It lives
//! in a **sibling file** rather than inside `analysis.json` because:
//!   * `analysis.json` is a shared, version-checked consumer contract
//!     ([`crate::analysis`]); stamps are pipeline-internal bookkeeping, and
//!     widening [`Analysis`] would force every reader/test to change;
//!   * stamps can be rewritten or discarded without touching the artifact the
//!     GUI/CLI read, and the frozen `index.json` schema is untouched.
//!
//! On a re-learn the per-file entries (`variables`/`cfgs`/`types`/`uses`) of
//! files whose stamp is unchanged are reused verbatim from the loaded
//! `analysis.json`; changed/added files are re-analyzed; files that vanished
//! drop out. [`reanalyzed`] reports how many files the last `learn` re-analyzed
//! (F10's "observable in logs/UI").
//!
//! # Producer revision
//!
//! Per-file stamps only catch *input* staleness. When `learn()` itself begins
//! producing more or different output, every pre-existing cache would still
//! look like a hit. [`LEARN_REVISION`] is therefore stored at the top level of
//! the sidecar and must match for any per-file hit; a missing, unparsable, or
//! different revision re-analyzes everything and rewrites the sidecar. This is
//! a cache key, not a schema change: `ANALYSIS_VERSION` and `analysis.json`
//! are untouched.
//!
//! # Repo-level module graph
//!
//! After the per-file analyze stage this driver runs the repo-level module
//! builder ([`crate::modules::build`]) and stores its output in
//! [`Analysis::modules`]/[`Analysis::module_edges`] before `analysis::save`.
//! `modules::build` is already deterministic and sorted, so `learn` stores its
//! result verbatim (no re-sort/filter); a warm re-learn over an unchanged index
//! therefore reproduces the identical graph. This step is folded into the
//! existing `analyze`→`cache` boundary — it adds no sixth phase.
use crate::analysis::Analysis;
use crate::model::{FileEntry, Index, Symbol};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Current on-disk stamp-cache schema (independent of `ANALYSIS_VERSION`).
///
/// Version 2 added nanosecond mtime and byte size; version 3 adds a content
/// fingerprint so same-size edits are detected even when the filesystem
/// reports the same mtime.
const STAMP_VERSION: u32 = 3;

/// Producer revision of the [`learn`] pipeline's output.
///
/// **Bump this whenever `learn()`'s output shape or content changes** — a new
/// artifact field it starts filling, a changed analyzer, a different module
/// graph. It is a **cache key**, not a schema version: it is persisted only in
/// the pipeline-internal `.repowalk/analysis-stamps.json` sidecar and never in
/// `analysis.json`, whose `ANALYSIS_VERSION` stays 1 (that artifact is frozen).
///
/// A sidecar written by a different (or pre-revision) pipeline is treated as a
/// full cache miss, so a stale artifact can never be served silently. Revision
/// 2 is the first to carry the module graph ([`Analysis::modules`] /
/// [`Analysis::module_edges`]) that `learn` began building in CORE-9; every
/// revision-1 cache (which stored an empty graph) must be re-analyzed once.
/// Revision 3 stores [`crate::analysis::FunctionCfg::cognitive`] on every
/// function. A revision-2 cache has no cognitive scores (they would load as
/// `0`), so it is a miss and the repo is re-analyzed once.
/// Revision 4 canonicalizes mixed-language output and invalidates stale type links.
/// Revision 5 counts bare JS/TS initializer identifiers as reads.
/// Revision 6 keeps Rust receiver evidence when target definitions move.
/// Revision 7 recovers generic function names and typed Flow declarations.
/// Revision 8 bounds previews for long JS/TS source lines.
/// Revision 9 marks compact script excerpts so lineage can exclude them.
pub const LEARN_REVISION: u32 = 9;

/// Progress event for the UI (F1). `done`/`total` are per-phase: `done` starts
/// at 0 and ends at `total` for every phase. The four counts are running
/// totals over the whole analysis (they only grow during `analyze`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LearnProgress {
    pub phase: &'static str,
    pub done: usize,
    pub total: usize,
    pub variables: usize,
    pub cfgs: usize,
    pub types: usize,
    pub uses: usize,
}

/// One file's incremental stamp: nanosecond mtime + byte size (R-14).
///
/// The content fingerprint catches same-size edits when the filesystem
/// preserves the timestamp; mtime and size remain cheap cache diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Stamp {
    mtime_nanos: u64,
    size: u64,
    content_hash: u64,
}

/// The `.repowalk/analysis-stamps.json` payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct StampFile {
    #[serde(default)]
    receivers: BTreeMap<String, Vec<crate::reader::rust::Hint>>,
    version: u32,
    /// Producer revision ([`LEARN_REVISION`]) that wrote this sidecar. Pre-revision
    /// sidecars lack the field ⇒ serde default `0`, which never matches the
    /// current revision and so forces a full re-analysis.
    #[serde(default)]
    revision: u32,
    /// Number of files (re)analyzed by the most recent [`learn`] call.
    reanalyzed: usize,
    /// `repo-relative path -> (mtime_nanos, size)` for every file at that call.
    stamps: BTreeMap<String, Stamp>,
}

/// `<root>/.repowalk/analysis-stamps.json` — the incremental stamp cache.
pub fn stamps_path(root: &Path) -> PathBuf {
    root.join(".repowalk").join("analysis-stamps.json")
}

/// Number of files the most recent [`learn`] re-analyzed (F10 observable).
/// `0` when no learn has run yet or the sidecar is unreadable/stale (a
/// revision-mismatched sidecar does not count as a cache hit).
pub fn reanalyzed(root: &Path) -> usize {
    load_stamps(root).map(|s| s.reanalyzed).unwrap_or(0)
}

/// The v2 analysis artifact from cache only — **never** re-analyzes anything.
/// `None` when no (version-matching) `analysis.json` exists yet. This is what
/// the GUI/CLI read after a learn.
pub fn analysis_for(root: &Path) -> Option<Analysis> {
    crate::analysis::load(root)
}

/// Learn `root`: walk → parse → resolve → analyze → cache, returning the frozen
/// [`Index`] plus the v2 [`Analysis`]. `progress` is called at every phase
/// boundary and once per file during `parse` and `analyze`.
///
/// Reuses the cached analysis for unchanged files; only changed/added files are
/// re-analyzed. A missing/unreadable `root` is an `Err` (never a panic).
pub fn learn(root: &Path, progress: &dyn Fn(LearnProgress)) -> anyhow::Result<(Index, Analysis)> {
    learn_cancellable(root, progress, &|| false)
}

/// Cancel between stages or between analyzed files. Never publish partial analysis.
pub fn learn_cancellable(
    root: &Path,
    progress: &dyn Fn(LearnProgress),
    cancelled: &dyn Fn() -> bool,
) -> anyhow::Result<(Index, Analysis)> {
    let check = || -> anyhow::Result<()> {
        anyhow::ensure!(!cancelled(), "opening cancelled");
        Ok(())
    };
    check()?;
    let lock = crate::cache_lock::CacheLock::acquire(root)?;
    let empty = Analysis::new();

    // ---- walk -------------------------------------------------------------
    emit(progress, "walk", 0, 0, &empty);
    let files = crate::walk::walk(root)?;
    check()?;
    emit(progress, "walk", files.len(), files.len(), &empty);

    // Fresh stamps. We keep our own `files` for this: `index.json` may be a
    // cache hit carrying stale line counts. The stamp is stat'ed fresh from
    // disk (nanosecond mtime + size) rather than taken from the walked
    // `FileEntry`, whose `mtime` is whole seconds (R-14).
    let current: BTreeMap<String, Stamp> = files
        .iter()
        .map(|f| {
            let full = root.join(f.path.as_str());
            Ok((
                f.path.clone(),
                Stamp {
                    mtime_nanos: crate::walk::mtime_nanos(&full),
                    size: crate::walk::file_size(&full),
                    content_hash: crate::walk::content_hash(&full)?,
                },
            ))
        })
        .collect::<anyhow::Result<_>>()?;

    // ---- parse + resolve (delegated to the pipeline) ----------------------
    check()?;
    let idx = crate::pipeline::build_index_from_files(
        &lock,
        root,
        files.clone(),
        &|phase, done, total| {
            emit(progress, phase, done, total, &empty);
        },
    )?;

    // ---- analyze (incremental) -------------------------------------------
    // The cached artifact is the other half of the cache key, so load it before
    // consulting the per-file stamps. `analysis::load` returns `None` for an
    // absent, unreadable, corrupt, or version-mismatched artifact (it is the
    // authority on that check — no hand-rolled version test here). When the
    // artifact did not load, a matching stamp sidecar is *not* a safe hit:
    // seeding would keep nothing and `save` would persist a version-current but
    // **empty** artifact that the next read serves silently (R-21) and that a
    // torn/absent write (R-24) never heals. So an unloadable artifact is treated
    // as full staleness — every analyzable file is forced into re-analysis and
    // the sidecar is rewritten at the end.
    check()?;
    let cached = crate::analysis::load(root);

    // Stamps are only trusted when the artifact they describe actually loaded.
    // An empty `old_stamps` makes every comparison below a difference, which is
    // exactly "re-analyze every analyzable file".
    let stamps = cached.as_ref().and_then(|_| load_stamps(root));
    let stamps_match = stamps.as_ref().is_some_and(|s| s.stamps == current);
    let (old_stamps, mut receivers) = stamps.map(|s| (s.stamps, s.receivers)).unwrap_or_default();

    // A file is "stale" — its cached entries must be dropped — when it
    // changed, or when it is not analyzable any more (e.g. extension swap).
    // A file also becomes stale when a type edge it owns points at a type in
    // a stale file: the target id may have moved or disappeared, and keeping
    // the edge would describe a type that is no longer there.
    let mut stale: BTreeSet<String> = files
        .iter()
        .filter(|f| {
            crate::analyze::Lang::from_walk(&f.lang).is_none()
                || old_stamps.get(f.path.as_str()) != current.get(f.path.as_str())
        })
        .map(|f| f.path.clone())
        .collect();
    // A deleted declaration has no current stamp. A new declaration can
    // resolve a previously unknown use, which has no old edge to follow.
    // Rust resolves names in path order, so invalidate the affected suffix.
    if let Some(old) = &cached {
        let removed = |path: &str| !current.contains_key(path);
        let previous = old
            .types
            .iter()
            .filter(|t| removed(&t.file) || stale.contains(&t.file))
            .map(|t| &t.file);
        let added = idx
            .symbols
            .iter()
            .filter(|s| {
                stale.contains(&s.file)
                    && matches!(
                        s.kind,
                        crate::model::SymbolKind::Struct
                            | crate::model::SymbolKind::Enum
                            | crate::model::SymbolKind::Trait
                            | crate::model::SymbolKind::Class
                    )
            })
            .map(|s| &s.file);
        if let Some(first) = previous.chain(added).min() {
            stale.extend(
                files
                    .iter()
                    .filter(|f| f.lang == "rust" && f.path > *first)
                    .map(|f| f.path.clone()),
            );
        }
        // Rust emits an Impl edge from the owning file and an Inherit
        // edge from the type, both on the same line. The latter outlives
        // a removed impl only if its type file stays cached. Fall back to a
        // full Rust refresh for any such candidate, including ambiguous pairs.
        if !stamps_match {
            use crate::analysis::TypeEdgeKind;
            let inherited: BTreeSet<_> = old
                .type_edges
                .iter()
                .filter(|edge| edge.kind == TypeEdgeKind::Inherit)
                .map(|edge| (&edge.from, edge.line))
                .collect();
            let invalid = |id: &str| {
                let file = symbol_file(id);
                removed(&file) || stale.contains(&file)
            };
            if old.type_edges.iter().any(|edge| {
                edge.kind == TypeEdgeKind::Impl
                    && inherited.contains(&(&edge.to, edge.line))
                    && invalid(&edge.from)
                    && !invalid(&edge.to)
            }) {
                stale.extend(
                    files
                        .iter()
                        .filter(|f| f.lang == "rust")
                        .map(|f| f.path.clone()),
                );
            }
        }
    }
    // A file needs re-analysis when it is analyzable and its stamp changed
    // (or it is new), or a stale target forced it back into the set above.
    let needs: Vec<&FileEntry> = files
        .iter()
        .filter(|f| {
            crate::analyze::Lang::from_walk(&f.lang).is_some() && stale.contains(f.path.as_str())
        })
        .collect();

    // Seed from the cached artifact, keeping only entries for files that still
    // exist and did not change. Only the per-file stages are seeded here; the
    // repo-level module graph is recomputed below (it is not per-file). When the
    // artifact did not load there is nothing to seed — `Analysis::new()` carries
    // the current `ANALYSIS_VERSION`, and every section is filled by the full
    // re-analysis above, so the persisted artifact can never be a partially
    // filled one.
    receivers.retain(|file, _| current.contains_key(file) && !stale.contains(file));
    let mut analysis = match cached {
        Some(old) => old,
        // Default has version zero. A fresh result must carry ANALYSIS_VERSION.
        None => Analysis::new(),
    };
    let mut publish = !stamps_match || !needs.is_empty();
    // Retain in place. Dropping even one orphan means the on-disk artifact
    // must be replaced, regardless of whether any source needs analysis.
    let mut keep = |file: &str| {
        let valid = current.contains_key(file) && !stale.contains(file);
        publish |= !valid;
        valid
    };
    analysis.variables.retain(|v| keep(&v.file));
    analysis.cfgs.retain(|c| keep(&symbol_file(&c.symbol)));
    analysis.types.retain(|t| keep(&t.file));
    analysis.type_edges.retain(|e| keep(&symbol_file(&e.from)));
    analysis.uses.retain(|u| keep(&u.file));

    // Symbols grouped by file so each analyzer sees only its own file's symbols.
    let mut symbols_by_file: BTreeMap<String, Vec<Symbol>> = BTreeMap::new();
    for s in idx.symbols.iter().filter(|s| stale.contains(&s.file)) {
        symbols_by_file
            .entry(s.file.clone())
            .or_default()
            .push(s.clone());
    }

    let total = needs.len();
    emit(progress, "analyze", 0, total, &analysis);
    // Sequential on purpose. Rust type edges resolve against types already
    // in `analysis` (files earlier in path order). A parallel merge would
    // hand each file an empty type table and drop those edges. Parsing stays
    // parallel; the parsers and queries are reused, which is where the time
    // went.
    let mut known = BTreeMap::new();
    let mut cached_types = analysis
        .types
        .iter()
        .filter(|_| total > 0)
        .map(|t| (t.file.clone(), t.name.clone(), t.id.clone()))
        .collect::<Vec<_>>()
        .into_iter()
        .peekable();
    for (i, f) in needs.iter().enumerate() {
        check()?;
        let Some(lang) = crate::analyze::Lang::from_walk(&f.lang) else {
            continue;
        };
        let source = std::fs::read_to_string(root.join(f.path.as_str()))?;
        let symbols = symbols_by_file
            .get(f.path.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        while cached_types
            .peek()
            .is_some_and(|(file, _, _)| file < &f.path)
        {
            let (_, name, id) = cached_types.next().unwrap();
            known.insert(name, id);
        }
        if lang == crate::analyze::Lang::Rust {
            let hints =
                crate::analyze::rust::append(&f.path, &source, symbols, &mut analysis, &mut known);
            if !hints.is_empty() {
                receivers.insert(f.path.clone(), hints);
            }
        } else {
            let mut local = Analysis::new();
            crate::analyze::analyze(&f.path, lang, &source, symbols, &mut local);
            known.extend(local.types.iter().map(|t| (t.name.clone(), t.id.clone())));
            analysis.types.extend(local.types);
            analysis.type_edges.extend(local.type_edges);
            analysis.variables.extend(local.variables);
            analysis.uses.extend(local.uses);
            analysis.cfgs.extend(local.cfgs);
        }
        emit(progress, "analyze", i + 1, total, &analysis);
    }

    check()?;
    if total > 0 || old_stamps.len() != current.len() {
        crate::reader::rust::rebind(&idx, &mut analysis, &receivers);
        crate::analyze::rust::sort_analysis(&mut analysis);
    }
    // ---- modules (repo-level, deterministic) ------------------------------
    // Derived from the frozen index; `modules::build` is already sorted, so the
    // result is stored verbatim. Folded into the analyze→cache boundary.
    let (modules, module_edges) = crate::modules::build_resolved(&idx);
    if publish || analysis.modules != modules || analysis.module_edges != module_edges {
        analysis.modules = modules;
        analysis.module_edges = module_edges;
        publish = true;
    }

    // ---- cache ------------------------------------------------------------
    emit(progress, "cache", 0, 1, &analysis);
    check()?;
    // A fully warm hit can avoid rewriting gigabytes. Still update the
    // sidecar so reanalyzed() reflects this run, including a transition to 0.
    if publish {
        crate::analysis::save_locked(&lock, root, &analysis)?;
    }
    save_stamps(
        root,
        &StampFile {
            receivers,
            version: STAMP_VERSION,
            revision: LEARN_REVISION,
            reanalyzed: total,
            stamps: current,
        },
    )?;
    emit(progress, "cache", 1, 1, &analysis);

    Ok((idx, analysis))
}

/// Emit a [`LearnProgress`] snapshotting the running analysis counts.
fn emit(
    progress: &dyn Fn(LearnProgress),
    phase: &'static str,
    done: usize,
    total: usize,
    analysis: &Analysis,
) {
    progress(LearnProgress {
        phase,
        done,
        total,
        variables: analysis.variables.len(),
        cfgs: analysis.cfgs.len(),
        types: analysis.types.len(),
        uses: analysis.uses.len(),
    });
}

/// Map a stable id (`file:line` or `file:name`) back to its file.
fn symbol_file(id: &str) -> String {
    id.rsplit_once(':')
        .map(|(file, _)| file.to_string())
        .unwrap_or_else(|| id.to_string())
}

fn load_stamps(root: &Path) -> Option<StampFile> {
    let bytes = std::fs::read(stamps_path(root)).ok()?;
    let stamps: StampFile = serde_json::from_slice(&bytes).ok()?;
    // A sidecar is only usable when both its schema version and its producer
    // revision match. Anything else — missing, unparsable, or written by an
    // older pipeline — is a full cache miss: `learn` re-analyzes every file and
    // rewrites the sidecar at the current revision.
    (stamps.version == STAMP_VERSION && stamps.revision == LEARN_REVISION).then_some(stamps)
}

fn save_stamps(root: &Path, stamps: &StampFile) -> anyhow::Result<()> {
    let path = stamps_path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec(stamps)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{ModuleEdgeKind, ModuleKind};
    use std::cell::RefCell;

    fn temp_root(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("rw-learn-test-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn field_receiver_refs_rebind_after_target_moves() {
        let root = temp_root("field-refs");
        std::fs::write(root.join("a.rs"),"struct Atlas { spatial: spatial::Map }\nimpl Atlas {\nfn follow(&self,n:usize){}\nfn go(&self){self.spatial.follow(1,2,3);} }").unwrap();
        let verify = |expected: &str| {
            let (_, analysis) = learn(&root, &|_| {}).unwrap();
            let call = analysis
                .uses
                .iter()
                .find(|u| u.kind == crate::analysis::UseKind::Call)
                .unwrap();
            assert_eq!(call.target, expected);
            assert!(!analysis
                .uses
                .iter()
                .any(|u| u.kind == crate::analysis::UseKind::FieldAccess && u.target == "follow"));
        };
        let file = root.join("spatial.rs");
        let def = "impl Map {\nfn follow(&self,a:u8,b:u8,c:u8){} }";
        std::fs::write(&file, def).unwrap();
        verify("spatial.rs:2");
        verify("spatial.rs:2");
        std::fs::write(&file, format!("\n{def}")).unwrap();
        verify("spatial.rs:3");
        std::fs::write(&file, "impl Map {\nfn follow(&self,a:u8){} }").unwrap();
        verify("follow");
        std::fs::remove_dir_all(root).unwrap();
    }

    fn write_fixture(root: &Path) {
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("src/main.rs"),
            "fn main() {\n    let x = 1;\n    println!(\"{}\", x);\n}\n",
        )
        .unwrap();
        std::fs::write(
            root.join("src/tool.py"),
            "def run():\n    y = 2\n    return y\n",
        )
        .unwrap();
    }

    #[test]
    fn same_repository_learn_and_index_wait_for_cache_publication() {
        use std::sync::mpsc;
        use std::time::Duration;

        let root = temp_root("concurrent-learn");
        write_fixture(&root);
        std::thread::scope(|scope| {
            let (publishing, publication) = mpsc::channel();
            let (release, released) = mpsc::channel();
            let root = &root;
            let first = scope.spawn(move || {
                learn(root, &|p| {
                    if p.phase == "cache" && p.done == 0 {
                        publishing.send(()).unwrap();
                        let _ = released.recv();
                    }
                })
                .unwrap()
            });
            publication.recv_timeout(Duration::from_secs(5)).unwrap();

            let (attempted, attempts) = mpsc::channel();
            let (entered, entries) = mpsc::channel();
            let attempted_by_learner = attempted.clone();
            let entered_by_learner = entered.clone();
            let second = scope.spawn(move || {
                attempted_by_learner.send(()).unwrap();
                learn(root, &|p| {
                    if p.phase == "walk" && p.done == 0 {
                        entered_by_learner.send(()).unwrap();
                    }
                })
                .unwrap()
            });
            let indexer = scope.spawn(move || {
                attempted.send(()).unwrap();
                crate::pipeline::build_index(root, &|_| entered.send(()).unwrap()).unwrap()
            });
            for _ in 0..2 {
                attempts.recv_timeout(Duration::from_secs(5)).unwrap();
            }
            let blocked = matches!(
                entries.recv_timeout(Duration::from_millis(100)),
                Err(mpsc::RecvTimeoutError::Timeout)
            );
            release.send(()).unwrap();
            let (first_index, first_analysis) = first.join().unwrap();
            let (second_index, second_analysis) = second.join().unwrap();
            let index_only = indexer.join().unwrap();
            assert!(
                blocked,
                "another worker entered the pipeline before publication finished"
            );
            assert_eq!(first_index.indexed_at, second_index.indexed_at);
            assert_eq!(first_index.indexed_at, index_only.indexed_at);
            assert_eq!(first_analysis, second_analysis);
            assert_eq!(analysis_for(root), Some(second_analysis));
            assert_eq!(reanalyzed(root), 0);
        });
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn publishing_standalone_analysis_invalidates_incremental_stamps() {
        let root = temp_root("standalone-analysis");
        write_fixture(&root);
        let (_, original) = learn(&root, &|_| {}).unwrap();
        assert!(stamps_path(&root).is_file());
        crate::analysis::save(&root, &Analysis::new()).unwrap();
        assert!(!stamps_path(&root).exists());
        let (_, rebuilt) = learn(&root, &|_| {}).unwrap();
        assert_eq!(rebuilt, original);
        assert_eq!(reanalyzed(&root), 2);
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Run learn and return every progress event it emitted.
    fn learn_events(root: &Path) -> Vec<LearnProgress> {
        let seen = RefCell::new(Vec::new());
        learn(root, &|p| seen.borrow_mut().push(p)).unwrap();
        seen.into_inner()
    }

    fn analyze_done(events: &[LearnProgress]) -> usize {
        events
            .iter()
            .filter(|p| p.phase == "analyze")
            .map(|p| p.done)
            .max()
            .unwrap_or(0)
    }

    /// Rewrite the raw stamp sidecar in place. Used to simulate a cache written
    /// by an older pipeline (force/remove the `revision` field) or to corrupt it.
    fn rewrite_sidecar(root: &Path, mutate: impl FnOnce(&mut serde_json::Value)) {
        let path = stamps_path(root);
        let mut value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        mutate(&mut value);
        std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    }

    /// A throwaway copy of the real `fixtures/sample` repo (files only, so the
    /// shared `.repowalk` cache is never copied). Lets a test learn the real
    /// fixture without racing `learns_sample_and_populates_modules`.
    fn copy_sample_fixture(tag: &str) -> PathBuf {
        let src = sample_root();
        let dst = temp_root(tag);
        for entry in std::fs::read_dir(&src).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                std::fs::copy(entry.path(), dst.join(entry.file_name())).unwrap();
            }
        }
        dst
    }

    /// Analyzable files in an index — exactly what `reanalyzed` counts on a full
    /// (revision-mismatched) pass.
    fn analyzable_count(idx: &Index) -> usize {
        idx.files
            .iter()
            .filter(|f| crate::analyze::Lang::from_walk(&f.lang).is_some())
            .count()
    }

    #[test]
    fn learns_fixture_and_writes_analysis_artifact() {
        let root = temp_root("basic");
        write_fixture(&root);

        assert!(
            analysis_for(&root).is_none(),
            "analysis_for must be None before the first learn"
        );

        let (idx, analysis) = learn(&root, &|_| {}).unwrap();

        assert!(
            crate::analysis::analysis_path(&root).exists(),
            "learn must write analysis.json"
        );
        assert_eq!(analysis.version, crate::analysis::ANALYSIS_VERSION);
        assert_eq!(analysis_for(&root).unwrap(), analysis);
        assert!(
            !analysis.variables.is_empty()
                || !analysis.cfgs.is_empty()
                || !analysis.uses.is_empty(),
            "learn must produce a non-empty analysis for the fixture"
        );
        assert!(idx.files.len() >= 2, "both fixture files are indexed");
        assert!(
            reanalyzed(&root) >= 1,
            "cold learn analyzed at least one file"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn phases_run_in_order_and_end_at_totals() {
        let root = temp_root("phases");
        write_fixture(&root);
        let events = learn_events(&root);

        let order = ["walk", "parse", "resolve", "analyze", "cache"];
        let mut previous = -1i64;
        for phase in order {
            let idx = events
                .iter()
                .position(|p| p.phase == phase)
                .unwrap_or_else(|| panic!("phase {phase} never reported"));
            assert!(idx as i64 > previous, "phase {phase} out of order");
            previous = idx as i64;
        }
        for phase in order {
            let last = events.iter().rfind(|p| p.phase == phase).unwrap();
            assert_eq!(last.done, last.total, "phase {phase} must end at its total");
        }
        let done: Vec<usize> = events
            .iter()
            .filter(|p| p.phase == "analyze")
            .map(|p| p.done)
            .collect();
        assert!(done.windows(2).all(|w| w[0] <= w[1]), "analyze monotonic");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn unrelated_edits_reuse_trait_edges_but_deleting_the_impl_drops_them() {
        use crate::analysis::TypeEdgeKind;
        let root = temp_root("split-trait");
        std::fs::write(root.join("a.rs"), "trait Draw {}\nstruct Point;\n").unwrap();
        std::fs::write(root.join("b.rs"), "impl Draw for Point {}\n").unwrap();
        std::fs::write(root.join("c.rs"), "fn run() {}\n").unwrap();
        let (_, first) = learn(&root, &|_| {}).unwrap();
        assert!(first
            .type_edges
            .iter()
            .any(|e| e.kind == TypeEdgeKind::Inherit));
        std::fs::write(root.join("notes.md"), "# Notes").unwrap();
        let (_, docs) = learn(&root, &|_| {}).unwrap();
        assert_eq!(reanalyzed(&root), 0);
        assert_eq!(docs.type_edges, first.type_edges);
        std::fs::write(root.join("c.rs"), "fn run() { let x = 2; }\n").unwrap();
        let (_, edit) = learn(&root, &|_| {}).unwrap();
        assert_eq!(reanalyzed(&root), 1);
        assert_eq!(edit.type_edges, first.type_edges);
        std::fs::remove_file(root.join("b.rs")).unwrap();
        let (_, deleted) = learn(&root, &|_| {}).unwrap();
        assert!(!deleted
            .type_edges
            .iter()
            .any(|e| e.kind == TypeEdgeKind::Inherit));
        std::fs::remove_dir_all(root.join(".repowalk")).unwrap();
        let (_, cold) = learn(&root, &|_| {}).unwrap();
        assert_eq!(deleted, cold);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn unchanged_manifest_does_not_invalidate_rust_trait_edges() {
        let root = temp_root("trait-cache");
        std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
        std::fs::write(
            root.join("lib.rs"),
            "trait Draw { fn draw(&self); }\nstruct Point;\nimpl Draw for Point { fn draw(&self) {} }\n",
        ).unwrap();
        let (_, first) = learn(&root, &|_| {}).unwrap();
        assert!(load_stamps(&root)
            .unwrap()
            .stamps
            .contains_key("Cargo.toml"));
        assert!(first
            .type_edges
            .iter()
            .any(|e| e.kind == crate::analysis::TypeEdgeKind::Inherit));
        let (_, warm) = learn(&root, &|_| {}).unwrap();
        assert_eq!(reanalyzed(&root), 0);
        assert_eq!(warm, first);
        std::fs::write(
            root.join("lib.rs"),
            "trait Draw { fn draw(&self); }\nstruct Point;\n",
        )
        .unwrap();
        let (_, edited) = learn(&root, &|_| {}).unwrap();
        assert_eq!(reanalyzed(&root), 1);
        assert!(!edited
            .type_edges
            .iter()
            .any(|e| e.kind == crate::analysis::TypeEdgeKind::Inherit));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn warm_learn_skips_the_analysis_write_but_repairs_changed_modules() {
        let root = temp_root("warm-write");
        write_fixture(&root);
        let (_, first) = learn(&root, &|_| {}).unwrap();
        let path = crate::analysis::analysis_path(&root);
        let temp = path.with_extension("json.tmp");
        // Any attempted analysis write would fail, even on coarse filesystems
        // where checking timestamps could miss a rewrite.
        std::fs::create_dir(&temp).unwrap();
        let events = learn_events(&root);
        assert_eq!(reanalyzed(&root), 0);
        assert!(events.iter().any(|p| p.phase == "cache" && p.done == 1));
        assert_eq!(analysis_for(&root).unwrap(), first);
        std::fs::remove_dir(&temp).unwrap();

        let mut damaged = first.clone();
        assert!(!damaged.modules.is_empty());
        damaged.modules.clear();
        std::fs::write(&path, serde_json::to_vec(&damaged).unwrap()).unwrap();
        let (_, repaired) = learn(&root, &|_| {}).unwrap();
        assert_eq!(repaired, first);
        assert_eq!(analysis_for(&root).unwrap(), first);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn warm_learn_removes_orphaned_records_from_disk() {
        let root = temp_root("warm-orphan");
        write_fixture(&root);
        let (_, first) = learn(&root, &|_| {}).unwrap();
        let mut damaged = first.clone();
        let mut orphan = first.variables[0].clone();
        orphan.file = "gone.py".into();
        damaged.variables.push(orphan);
        let path = crate::analysis::analysis_path(&root);
        std::fs::write(path, serde_json::to_vec(&damaged).unwrap()).unwrap();
        let (_, repaired) = learn(&root, &|_| {}).unwrap();
        assert_eq!(repaired, first);
        assert_eq!(analysis_for(&root).unwrap(), first);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn re_learn_reuses_cache_and_reanalyzes_nothing() {
        let root = temp_root("cached");
        write_fixture(&root);

        let (_, first) = learn(&root, &|_| {}).unwrap();
        assert!(reanalyzed(&root) >= 1);

        let events = learn_events(&root);
        assert_eq!(
            analyze_done(&events),
            0,
            "unchanged files must not be re-analyzed"
        );
        assert_eq!(reanalyzed(&root), 0, "no file re-analyzed on re-learn");
        assert_eq!(
            analysis_for(&root).unwrap(),
            first,
            "re-learn returns the same data"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn touching_one_file_reanalyzes_exactly_that_file() {
        let root = temp_root("one-touch");
        write_fixture(&root);
        learn(&root, &|_| {}).unwrap();
        let before = analysis_for(&root).unwrap();

        // Rewrite main.rs with a different byte size so the stamp differs even
        // if the mtime happens to land in the same (nano)second.
        std::fs::write(
            root.join("src/main.rs"),
            "fn main() {\n    let x = 1;\n    let y = 2;\n    println!(\"{}\", x + y);\n}\n",
        )
        .unwrap();

        let events = learn_events(&root);
        assert_eq!(analyze_done(&events), 1, "one file re-analyzed");
        assert_eq!(reanalyzed(&root), 1, "reanalyzed() reports exactly one");

        // The untouched file's cached entries survive verbatim.
        let after = analysis_for(&root).unwrap();
        let py_before: Vec<_> = before
            .variables
            .iter()
            .filter(|v| v.file == "src/tool.py")
            .cloned()
            .collect();
        let py_after: Vec<_> = after
            .variables
            .iter()
            .filter(|v| v.file == "src/tool.py")
            .cloned()
            .collect();
        assert_eq!(py_before, py_after, "unchanged file reused from cache");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_root_is_err_not_panic() {
        let root = temp_root("missing").join("does-not-exist");
        assert!(learn(&root, &|_| {}).is_err());
    }

    /// `fixtures/sample` is the real repo fixture (flat layout, one crate).
    fn sample_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/sample")
            .canonicalize()
            .expect("fixtures/sample must exist")
    }

    #[test]
    fn learns_sample_and_populates_modules() {
        let root = sample_root();
        let (idx, analysis) = learn(&root, &|_| {}).unwrap();

        assert!(
            !analysis.modules.is_empty(),
            "learn must populate Analysis.modules"
        );
        assert!(
            analysis
                .module_edges
                .iter()
                .any(|e| e.kind == ModuleEdgeKind::Submodule),
            "the tree must carry at least one Submodule edge"
        );
        for f in &idx.files {
            assert!(
                analysis
                    .modules
                    .iter()
                    .any(|n| n.kind == ModuleKind::File && n.id == f.path),
                "missing File node for indexed source {}",
                f.path
            );
        }

        // The artifact round-trips the graph exactly (save → analysis_for/load).
        let loaded = analysis_for(&root).expect("saved analysis loads");
        assert_eq!(loaded.modules, analysis.modules);
        assert_eq!(loaded.module_edges, analysis.module_edges);
        assert_eq!(loaded, analysis);
    }

    #[test]
    fn learns_two_dir_fixture_with_crate_dir_file_shape() {
        let root = temp_root("two-dir");
        std::fs::create_dir_all(root.join("src/sub")).unwrap();
        std::fs::write(root.join("src/alpha.rs"), "pub fn alpha() {}\n").unwrap();
        std::fs::write(root.join("src/beta.rs"), "pub fn beta() {}\n").unwrap();
        std::fs::write(root.join("src/sub/gamma.rs"), "pub fn gamma() {}\n").unwrap();

        let (_, analysis) = learn(&root, &|_| {}).unwrap();

        let count = |kind: ModuleKind| analysis.modules.iter().filter(|n| n.kind == kind).count();
        assert_eq!(count(ModuleKind::Crate), 1, "one root crate");
        assert_eq!(count(ModuleKind::Dir), 2, "src + src/sub are Dir nodes");
        assert_eq!(count(ModuleKind::Module), 0, "no module-root file");
        assert_eq!(count(ModuleKind::File), 3, "one File node per source");

        let has_submodule = |from: &str, to: &str| {
            analysis
                .module_edges
                .iter()
                .any(|e| e.kind == ModuleEdgeKind::Submodule && e.from == from && e.to == to)
        };
        assert!(has_submodule("src", "src/sub"));
        assert!(has_submodule("src", "src/alpha.rs"));
        assert!(has_submodule("src/sub", "src/sub/gamma.rs"));
    }

    #[test]
    fn empty_repo_yields_empty_modules() {
        let root = temp_root("empty-modules");
        let (idx, analysis) = learn(&root, &|_| {}).unwrap();
        assert!(idx.files.is_empty());
        assert!(analysis.modules.is_empty(), "no sources ⇒ no module nodes");
        assert!(
            analysis.module_edges.is_empty(),
            "no sources ⇒ no module edges"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn warm_relearn_reproduces_modules_and_reanalyzes_nothing() {
        let root = temp_root("modules-warm");
        write_fixture(&root);

        let (_, first) = learn(&root, &|_| {}).unwrap();
        assert!(!first.modules.is_empty(), "cold learn builds the tree");

        let seen = RefCell::new(Vec::new());
        let (_, second) = learn(&root, &|p| seen.borrow_mut().push(p)).unwrap();
        assert_eq!(
            analyze_done(&seen.into_inner()),
            0,
            "warm re-learn must re-analyze 0 files"
        );
        assert_eq!(second.modules, first.modules, "warm modules identical");
        assert_eq!(
            second.module_edges, first.module_edges,
            "warm module edges identical"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    // ---- producer revision (CORE-10) -------------------------------------

    #[test]
    fn stale_revision_forces_full_reanalysis() {
        let root = temp_root("rev-stale");
        write_fixture(&root);

        let (idx, first) = learn(&root, &|_| {}).unwrap();
        let file_count = analyzable_count(&idx);
        assert_eq!(file_count, 2, "fixture has two analyzable files");
        assert_eq!(
            reanalyzed(&root),
            file_count,
            "cold learn analyzes all files"
        );

        // Simulate a cache written by revision 1 (pre-modules output).
        rewrite_sidecar(&root, |v| {
            v["revision"] = serde_json::json!(1);
        });

        let events = learn_events(&root);
        assert_eq!(
            reanalyzed(&root),
            file_count,
            "a revision-1 sidecar must force re-analysis of every file"
        );
        assert_eq!(analyze_done(&events), file_count);
        assert_eq!(
            analysis_for(&root).unwrap(),
            first,
            "full re-analysis reproduces the same artifact"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_revision_forces_full_reanalysis() {
        let root = temp_root("rev-absent");
        write_fixture(&root);

        let (idx, _) = learn(&root, &|_| {}).unwrap();
        let file_count = analyzable_count(&idx);

        // A pre-revision sidecar simply lacks the field.
        rewrite_sidecar(&root, |v| {
            v.as_object_mut().unwrap().remove("revision");
        });

        let events = learn_events(&root);
        assert_eq!(
            reanalyzed(&root),
            file_count,
            "an absent revision must force re-analysis of every file"
        );
        assert_eq!(analyze_done(&events), file_count);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn current_revision_preserves_incremental_behaviour() {
        let root = temp_root("rev-incremental");
        write_fixture(&root);
        learn(&root, &|_| {}).unwrap();

        // Warm re-learn at the current revision: nothing to do.
        let warm = learn_events(&root);
        assert_eq!(analyze_done(&warm), 0, "warm re-learn analyzes 0");
        assert_eq!(reanalyzed(&root), 0);

        // Touch exactly one file (larger byte size ⇒ stamp changes regardless
        // of whether the mtime lands in the same nanosecond-or-second window).
        std::fs::write(
            root.join("src/main.rs"),
            "fn main() {\n    let x = 1;\n    let y = 2;\n    println!(\"{}\", x + y);\n}\n",
        )
        .unwrap();
        let touched = learn_events(&root);
        assert_eq!(
            analyze_done(&touched),
            1,
            "only the touched file is re-analyzed"
        );
        assert_eq!(reanalyzed(&root), 1);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn revision_roundtrips_through_sidecar() {
        let root = temp_root("rev-roundtrip");
        write_fixture(&root);
        learn(&root, &|_| {}).unwrap();

        let raw: serde_json::Value =
            serde_json::from_slice(&std::fs::read(stamps_path(&root)).unwrap()).unwrap();
        assert_eq!(
            raw["revision"],
            serde_json::json!(LEARN_REVISION),
            "sidecar persists the current producer revision"
        );

        let loaded = load_stamps(&root).expect("current-revision sidecar is a valid cache");
        assert_eq!(loaded.revision, LEARN_REVISION);
        assert_eq!(loaded.version, STAMP_VERSION);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn corrupt_sidecar_forces_full_reanalysis_without_panic() {
        let root = temp_root("rev-corrupt");
        write_fixture(&root);

        let (idx, first) = learn(&root, &|_| {}).unwrap();
        let file_count = analyzable_count(&idx);

        std::fs::write(stamps_path(&root), b"{ not valid json").unwrap();

        let events = learn_events(&root);
        assert_eq!(
            reanalyzed(&root),
            file_count,
            "a corrupt sidecar must never be a silent hit"
        );
        assert_eq!(analyze_done(&events), file_count);
        assert_eq!(analysis_for(&root).unwrap(), first);
        // The rewrite healed the sidecar at the current revision.
        assert_eq!(load_stamps(&root).unwrap().revision, LEARN_REVISION);

        let _ = std::fs::remove_dir_all(&root);
    }

    /// The regression this card exists to prevent: a revision-1 cache served
    /// `modules: []`. After the bump the real fixture's module tree is back and
    /// the following warm learn is a hit again (0 re-analyzed).
    #[test]
    fn sample_fixture_repopulates_modules_after_revision_bump() {
        let root = copy_sample_fixture("rev-sample");
        let (idx, _) = learn(&root, &|_| {}).unwrap();
        let file_count = analyzable_count(&idx);
        assert!(file_count > 0, "the real fixture has analyzable sources");

        // Exactly the on-disk state DSN-4 hit: stamps present, revision 1.
        rewrite_sidecar(&root, |v| {
            v["revision"] = serde_json::json!(1);
        });

        let (_, after_bump) = learn(&root, &|_| {}).unwrap();
        assert_eq!(
            reanalyzed(&root),
            file_count,
            "revision 1 ⇒ full re-analysis on the real fixture"
        );
        assert!(
            !after_bump.modules.is_empty(),
            "Analysis.modules must be non-empty after the bump"
        );

        let warm = learn_events(&root);
        assert_eq!(analyze_done(&warm), 0, "warm re-learn after bump is a hit");
        assert_eq!(reanalyzed(&root), 0);
        assert!(
            !analysis_for(&root).unwrap().modules.is_empty(),
            "the served artifact still carries the module tree"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    // ---- unloadable analysis.json forces full staleness (CORE-11) ---------

    /// Learn once, prove it is complete, then poison `analysis.json` and learn
    /// again. The rewrite must be a complete artifact (real variables/types),
    /// never the version-current-but-empty artifact the defect produced, and
    /// the learn after it must be a warm hit that still serves the real values.
    fn assert_unloadable_artifact_forces_complete_reanalysis(
        tag: &str,
        poison: impl FnOnce(&Path),
    ) {
        // The real fixture: it has the card's observable values (variables=5,
        // types=1), so "complete" is judged against a genuinely non-empty
        // artifact, not a synthetic one.
        let root = copy_sample_fixture(tag);

        // Cold learn: the real per-file payload, with types present.
        let (idx, first) = learn(&root, &|_| {}).unwrap();
        let file_count = analyzable_count(&idx);
        assert!(file_count > 0, "the fixture has analyzable files");
        assert!(
            !first.variables.is_empty() && !first.types.is_empty(),
            "cold learn must be complete: variables={} types={}",
            first.variables.len(),
            first.types.len()
        );
        let warm = learn_events(&root);
        assert!(!warm.is_empty(), "warm learn ran");
        assert_eq!(analyze_done(&warm), 0, "baseline is warm");

        // Poison the cached artifact, leaving the stamp sidecar current.
        poison(&root);
        assert!(
            analysis_for(&root).is_none(),
            "the poisoned artifact must not load"
        );

        // The unloadable artifact is full staleness: every analyzable file is
        // re-analyzed and the rewrite is complete, not empty.
        let events = learn_events(&root);
        assert_eq!(
            reanalyzed(&root),
            file_count,
            "{tag}: an unloadable analysis.json must force a full re-analysis"
        );
        assert_eq!(analyze_done(&events), file_count);
        let healed = analysis_for(&root).expect("a complete artifact was written back");
        assert_eq!(
            (
                healed.variables.len(),
                healed.cfgs.len(),
                healed.types.len(),
                healed.uses.len()
            ),
            (
                first.variables.len(),
                first.cfgs.len(),
                first.types.len(),
                first.uses.len()
            ),
            "{tag}: the rewritten artifact must be complete, not empty"
        );
        assert!(!healed.variables.is_empty() && !healed.types.is_empty());

        // A second learn immediately after is a warm hit that keeps the values.
        assert_eq!(
            analyze_done(&learn_events(&root)),
            0,
            "{tag}: the learn after the heal must be warm"
        );
        assert_eq!(reanalyzed(&root), 0);
        assert_eq!(
            analysis_for(&root).unwrap(),
            first,
            "{tag}: warm re-learn still serves the complete artifact"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    /// (a) The artifact is simply gone while the sidecar is current.
    #[test]
    fn missing_analysis_artifact_forces_complete_reanalysis() {
        assert_unloadable_artifact_forces_complete_reanalysis("poison-absent", |root| {
            std::fs::remove_file(crate::analysis::analysis_path(root)).unwrap();
        });
    }

    /// (b) The artifact body is garbage that does not even parse.
    #[test]
    fn corrupt_analysis_artifact_forces_complete_reanalysis() {
        assert_unloadable_artifact_forces_complete_reanalysis("poison-corrupt", |root| {
            std::fs::write(crate::analysis::analysis_path(root), b"{ broken").unwrap();
        });
    }

    /// (c) The artifact parses but carries an unknown version, which
    /// `analysis::load` refuses.
    #[test]
    fn unknown_version_analysis_artifact_forces_complete_reanalysis() {
        assert_unloadable_artifact_forces_complete_reanalysis("poison-version", |root| {
            let path = crate::analysis::analysis_path(root);
            let mut v: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            v["version"] = serde_json::json!(crate::analysis::ANALYSIS_VERSION + 1);
            std::fs::write(&path, serde_json::to_vec(&v).unwrap()).unwrap();
        });
    }

    #[test]
    fn editing_a_type_drops_edges_that_pointed_at_it() {
        let root = temp_root("type-dep");
        std::fs::write(root.join("a.rs"), "pub struct Bar { n: i32 }\n").unwrap();
        std::fs::write(
            root.join("b.rs"),
            "struct Foo { item: Bar }\nfn use_it(v: Bar) {}\n",
        )
        .unwrap();
        let original_mtime = std::fs::metadata(root.join("a.rs"))
            .unwrap()
            .modified()
            .unwrap();
        let (_, first) = learn(&root, &|_| {}).unwrap();
        assert!(
            first
                .type_edges
                .iter()
                .any(|e| e.from.contains("b.rs") && e.to.contains("a.rs")),
            "b.rs should link to Bar in a.rs: {:?}",
            first.type_edges
        );
        std::fs::write(root.join("a.rs"), "pub struct Baz { n: i32 }\n").unwrap();
        std::fs::File::open(root.join("a.rs"))
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(original_mtime))
            .unwrap();
        let (_, second) = learn(&root, &|_| {}).unwrap();
        assert!(
            second.type_edges.iter().all(|e| e.to != "a.rs:Bar"),
            "stale edge to the old Bar survived: {:?}",
            second.type_edges
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn cancelled_learn_leaves_the_previous_analysis_intact() {
        let root = temp_root("cancel");
        write_fixture(&root);
        let (_, old) = learn(&root, &|_| {}).unwrap();
        std::fs::write(root.join("extra.py"), "def newer(): return 1").unwrap();
        let stop = std::cell::Cell::new(false);
        let result = learn_cancellable(&root, &|p| stop.set(p.phase == "analyze"), &|| stop.get());
        assert!(result.is_err());
        assert_eq!(analysis_for(&root), Some(old));
        assert!(learn(&root, &|_| {})
            .unwrap()
            .1
            .cfgs
            .iter()
            .any(|c| c.symbol.starts_with("extra.py:")));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn incremental_edits_renames_deletions_and_additions_match_cold_data() {
        let root = temp_root("parity");
        let write = |file: &str, data: &str| std::fs::write(root.join(file), data).unwrap();
        let check = || {
            let (mut idx, analysis) = learn(&root, &|_| {}).unwrap();
            std::fs::remove_dir_all(root.join(".repowalk")).unwrap();
            let (mut fresh, clean) = learn(&root, &|_| {}).unwrap();
            idx.indexed_at.clear();
            fresh.indexed_at.clear();
            assert_eq!(
                serde_json::to_vec(&idx).unwrap(),
                serde_json::to_vec(&fresh).unwrap()
            );
            assert_eq!(analysis, clean);
        };
        write("a.rs", "pub struct Base { n: i32 }");
        write(
            "d.rs",
            "struct Child { item: Base }
fn child(b: Base) {}",
        );
        write("e.rs", "struct Later { item: Child }");
        write(
            "f.py",
            "import g
def run(): return g.work()",
        );
        write("g.py", "def work(): return 1");
        check();
        std::fs::rename(root.join("a.rs"), root.join("b.rs")).unwrap();
        check();
        std::fs::remove_file(root.join("b.rs")).unwrap();
        check();
        write("a.rs", "pub struct Base;");
        check();
        write("a.rs", "pub struct Base { later: Later }");
        write(
            "f.py",
            "import g
def run(): return g.replacement(2)",
        );
        check();
        std::fs::remove_dir_all(root).unwrap();
    }
}
