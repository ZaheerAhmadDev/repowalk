//! Coordinates cache publishers for one repository across threads and processes.
use anyhow::Context;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;

/// Keep the descriptor for the entire read, build, and publication sequence.
/// The lock file stays in place so every process locks the same file.
pub(crate) struct CacheLock {
    _file: File,
}

impl CacheLock {
    pub(crate) fn acquire(root: &Path) -> anyhow::Result<Self> {
        let dir = root.join(".repowalk");
        if !dir.is_dir() {
            match fs::create_dir(&dir) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => {
                    return Err(error).with_context(|| format!("create {}", dir.display()))
                }
            }
        }
        let path = dir.join("cache.lock");
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            // A warm index can be reused when the existing lock is read-only.
            .or_else(|error| File::open(&path).or(Err(error)))
            .with_context(|| format!("open cache lock {}", path.display()))?;
        file.lock()
            .with_context(|| format!("acquire cache lock {}", path.display()))?;
        Ok(Self { _file: file })
    }
}

/// Keep an interrupted publication from pairing new contents with old stamps.
pub(crate) fn invalidate_sidecar(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}
