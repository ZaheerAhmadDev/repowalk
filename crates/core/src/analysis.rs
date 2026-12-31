//! v2 analysis artifacts: variables, control flow, types, modules, references.
//!
//! ADDITIVE contract — the frozen `index.json` (`model.rs`) is untouched; these
//! types are serialized to `.repowalk/analysis.json` and version-checked on load.
//! Changing a type here requires coordinating with every consumer first
//! (gui/cli/tests), same rule as `model.rs`.
use serde::{Deserialize, Serialize};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

pub const ANALYSIS_VERSION: u32 = 1;

/// Where a variable is declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VarKind {
    Local,
    Param,
    Field,
    Static,
    Global,
}

/// One variable with its usage counts (F4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variable {
    /// Stable id: `file:decl_line:name`.
    pub id: String,
    pub name: String,
    pub kind: VarKind,
    pub file: String,
    pub decl_line: usize,
    /// Scope range (inclusive lines) the variable is visible in.
    pub scope_start: usize,
    pub scope_end: usize,
    /// Declared or simply inferred type, when the source states one.
    pub type_name: Option<String>,
    pub reads: usize,
    pub writes: usize,
    /// First / last use line, when used at all.
    pub first_use: Option<usize>,
    pub last_use: Option<usize>,
    /// Enclosing symbol id (`file:line`), empty for file-level items.
    pub enclosing: String,
}

/// What a control-flow node represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CfgKind {
    Entry,
    Exit,
    Block,
    Branch,
    Loop,
    Match,
    Call,
    Return,
}

/// One node of a function's control-flow graph (F2a).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CfgNode {
    pub id: u32,
    pub kind: CfgKind,
    pub start_line: usize,
    pub end_line: usize,
    /// Short human label (condition text, call name, "entry", …).
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CfgEdgeKind {
    Normal,
    True,
    False,
    Back,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CfgEdge {
    pub from: u32,
    pub to: u32,
    pub kind: CfgEdgeKind,
    /// Source line the edge originates from.
    pub line: usize,
}

/// Control-flow graph + complexity for one function (F2a, F6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionCfg {
    /// Symbol id (`file:line`) of the function/method.
    pub symbol: String,
    pub nodes: Vec<CfgNode>,
    pub edges: Vec<CfgEdge>,
    /// Cyclomatic complexity: decision points + 1.
    pub cyclomatic: u32,
    pub max_nesting: u32,
    /// Sonar cognitive complexity of this function. `0` when an older
    /// `analysis.json` (written before the field existed) is loaded.
    #[serde(default)]
    pub cognitive: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TypeKind {
    Struct,
    Enum,
    Trait,
    Class,
    Interface,
}

/// A field of a struct/class (F2c).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    pub type_name: String,
    pub visibility: String,
    pub line: usize,
}

/// A type declaration node (F2c).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeNode {
    /// Stable id: `file:name`.
    pub id: String,
    pub name: String,
    pub kind: TypeKind,
    pub file: String,
    pub line: usize,
    pub fields: Vec<Field>,
    /// Method/function names implemented by this type.
    pub methods: Vec<String>,
    pub doc: String,
    /// Owning module path (`crate::module` style, best effort).
    pub module_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TypeEdgeKind {
    /// Field whose type is another declared type (containment).
    Field,
    /// `impl`/method-owner relationship.
    Impl,
    /// Inheritance / trait implementation.
    Inherit,
    /// Enum variant payload type.
    Variant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeEdge {
    pub from: String,
    pub to: String,
    pub kind: TypeEdgeKind,
    pub line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModuleKind {
    Crate,
    Dir,
    Module,
    File,
}

/// A crate/dir/module/file node of the structure graph (F2d).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleNode {
    /// Repo-relative path (or crate name for `Crate` nodes).
    pub id: String,
    pub kind: ModuleKind,
    pub loc: usize,
    pub symbols: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModuleEdgeKind {
    Import,
    Submodule,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleEdge {
    pub from: String,
    pub to: String,
    pub kind: ModuleEdgeKind,
    /// Number of underlying imports this edge aggregates.
    pub count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UseKind {
    Call,
    TypeRef,
    FieldAccess,
    VarRead,
    VarWrite,
    Import,
}

/// One reference site of a symbol or variable (F7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UseSite {
    /// Referenced symbol id, or `Variable::id` for variable uses.
    pub target: String,
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub kind: UseKind,
    /// Trimmed source line or marked excerpt, for the refs panel.
    pub snippet: String,
}

impl UseSite {
    /// A full source line is always trimmed. Clipped script previews have
    /// exterior whitespace so even a literal ellipsis can be source text.
    pub fn complete_snippet(&self) -> Option<&str> {
        (self.snippet.trim() == self.snippet).then_some(&self.snippet)
    }
}

/// The whole v2 analysis artifact (`.repowalk/analysis.json`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Analysis {
    pub version: u32,
    pub variables: Vec<Variable>,
    pub cfgs: Vec<FunctionCfg>,
    pub types: Vec<TypeNode>,
    pub type_edges: Vec<TypeEdge>,
    pub modules: Vec<ModuleNode>,
    pub module_edges: Vec<ModuleEdge>,
    pub uses: Vec<UseSite>,
}

impl Analysis {
    /// Empty artifact at the current version.
    pub fn new() -> Self {
        Self {
            version: ANALYSIS_VERSION,
            ..Self::default()
        }
    }
}

/// `<root>/.repowalk/analysis.json`.
pub fn analysis_path(root: &Path) -> PathBuf {
    root.join(".repowalk").join("analysis.json")
}

/// Load the artifact; `None` when missing, unreadable, or version-mismatched
/// (a stale analysis is a miss, never a silent misuse).
pub fn load(root: &Path) -> Option<Analysis> {
    load_with_limit(root, 256 * 1024 * 1024)
}

fn load_with_limit(root: &Path, buffer_limit: u64) -> Option<Analysis> {
    let mut file = std::fs::File::open(analysis_path(root)).ok()?;
    let size = file.metadata().ok()?.len();
    // Keep the fast slice parser for typical caches. On large projects
    // retaining a second multi-gigabyte buffer can exhaust the process.
    let a: Analysis = if size > buffer_limit {
        serde_json::from_reader(BufReader::new(file)).ok()?
    } else {
        let mut bytes = Vec::with_capacity(size as usize);
        file.read_to_end(&mut bytes).ok()?;
        serde_json::from_slice(&bytes).ok()?
    };
    (a.version == ANALYSIS_VERSION).then_some(a)
}

/// Persist the artifact atomically (write temp, then rename).
pub fn save(root: &Path, analysis: &Analysis) -> anyhow::Result<()> {
    let lock = crate::cache_lock::CacheLock::acquire(root)?;
    save_locked(&lock, root, analysis)
}

pub(crate) fn save_locked(
    _lock: &crate::cache_lock::CacheLock,
    root: &Path,
    analysis: &Analysis,
) -> anyhow::Result<()> {
    let path = analysis_path(root);
    // A large project can produce gigabytes of JSON. Borrow the current
    // analysis and stream to disk instead of holding three copies at once.
    let normalized;
    let data = if analysis.version == ANALYSIS_VERSION {
        analysis
    } else {
        normalized = Analysis {
            version: ANALYSIS_VERSION,
            ..analysis.clone()
        };
        &normalized
    };
    let tmp = path.with_extension("json.tmp");
    {
        let mut writer = BufWriter::new(std::fs::File::create(&tmp)?);
        serde_json::to_writer(&mut writer, data)?;
        // Dropping a buffered writer ignores I/O errors. Only publish a
        // successful flush and close the handle before renaming on Windows.
        writer.flush()?;
    }
    crate::cache_lock::invalidate_sidecar(&crate::learn::stamps_path(root))?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_through_json() {
        let mut a = Analysis::new();
        a.variables.push(Variable {
            id: "src/lib.rs:10:i".into(),
            name: "i".into(),
            kind: VarKind::Local,
            file: "src/lib.rs".into(),
            decl_line: 10,
            scope_start: 10,
            scope_end: 14,
            type_name: Some("usize".into()),
            reads: 3,
            writes: 1,
            first_use: Some(11),
            last_use: Some(14),
            enclosing: "src/lib.rs:8".into(),
        });
        a.cfgs.push(FunctionCfg {
            symbol: "src/lib.rs:8".into(),
            nodes: vec![CfgNode {
                id: 0,
                kind: CfgKind::Entry,
                start_line: 8,
                end_line: 8,
                label: "entry".into(),
            }],
            edges: vec![],
            cyclomatic: 1,
            max_nesting: 0,
            cognitive: 0,
        });
        let bytes = serde_json::to_vec(&a).expect("serialize");
        let back: Analysis = serde_json::from_slice(&bytes).expect("deserialize");
        assert_eq!(a, back);
        assert_eq!(back.version, ANALYSIS_VERSION);
    }

    #[test]
    fn streamed_cache_preserves_bytes_version_and_publication_order() {
        let root = std::env::temp_dir().join(format!("repowalk-stream-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let mut a = Analysis::new();
        a.uses.push(UseSite {
            target: "api.py:1".into(),
            file: "api.py".into(),
            line: 11,
            col: 2,
            kind: UseKind::Call,
            snippet: "send(\"é\")\n".repeat(4096),
        });
        let expected = serde_json::to_vec(&a).unwrap();
        save(&root, &a).unwrap();
        let path = analysis_path(&root);
        assert_eq!(std::fs::read(&path).unwrap(), expected);
        let stamps = crate::learn::stamps_path(&root);
        std::fs::write(&stamps, "existing stamps").unwrap();
        let temp = path.with_extension("json.tmp");
        std::fs::create_dir(&temp).unwrap();
        assert!(save(&root, &Analysis::new()).is_err());
        assert_eq!(load(&root).unwrap(), a);
        assert!(stamps.exists());
        std::fs::remove_dir(&temp).unwrap();
        a.version = ANALYSIS_VERSION + 1;
        save(&root, &a).unwrap();
        assert_eq!(a.version, ANALYSIS_VERSION + 1);
        assert_eq!(std::fs::read(path).unwrap(), expected);
        assert!(!stamps.exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn streamed_reload_rejects_invalid_or_stale_artifacts() {
        let root = std::env::temp_dir().join(format!("repowalk-reload-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let mut a = Analysis::new();
        save(&root, &a).unwrap();
        let path = analysis_path(&root);
        assert_eq!(load_with_limit(&root, 0), Some(a.clone()));
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.push(b'x');
        std::fs::write(&path, &bytes).unwrap();
        assert!(load_with_limit(&root, 0).is_none());
        std::fs::write(&path, &bytes[..bytes.len() - 2]).unwrap();
        assert!(load_with_limit(&root, 0).is_none());
        a.version += 1;
        std::fs::write(&path, serde_json::to_vec(&a).unwrap()).unwrap();
        assert!(load_with_limit(&root, 0).is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn version_mismatch_is_a_miss() {
        let mut a = Analysis::new();
        a.version = ANALYSIS_VERSION + 1;
        let bytes = serde_json::to_vec(&a).unwrap();
        let parsed: Analysis = serde_json::from_slice(&bytes).unwrap();
        assert_ne!(parsed.version, ANALYSIS_VERSION);
        // `load` treats that as None — checked at the call site, not here.
    }
}
