//! Owns a pending repository open from background indexing through adoption.
use eframe::egui;
use repowalk_core::{analysis::Analysis, learn, model::Index, pipeline};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};

/// Resolve a checkout or linked worktree without executing Git or changing branches.
pub(super) fn git_root(path: &Path) -> Option<PathBuf> {
    let dir = path.canonicalize().ok()?;
    dir.ancestors()
        .find(|root| {
            let marker = root.join(".git");
            marker.is_dir()
                || (marker.is_file()
                    && std::fs::File::open(marker).is_ok_and(|mut file| {
                        let mut header = [0; 8];
                        std::io::Read::read_exact(&mut file, &mut header).is_ok()
                            && &header == b"gitdir: "
                    }))
        })
        .map(Path::to_owned)
}

#[test]
fn git_tree_uses_nearest_root_including_worktrees() {
    let root = std::env::temp_dir().join(format!("repowalk-roots-{}", std::process::id()));
    let child = root.join("work/src");
    std::fs::create_dir_all(&child).unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    assert_eq!(git_root(&child), root.canonicalize().ok());
    std::fs::write(root.join("work/.git"), "gitdir: ../.git/worktrees/work").unwrap();
    assert_eq!(git_root(&child), root.join("work").canonicalize().ok());
    assert_eq!(git_root(&child.join("missing")), None);
    std::fs::remove_dir_all(root).unwrap();
}

pub(super) struct LearnedRepository {
    pub index: Index,
    pub catalog: crate::atlas::Catalog,
    pub metrics: repowalk_core::metrics::Metrics,
    pub analysis: Analysis,
    pub warning: Option<String>,
}

impl LearnedRepository {
    pub fn new(index: Index, analysis: Analysis, warning: Option<String>) -> Self {
        let mut catalog = crate::atlas::Catalog::build(&index);
        catalog.prepare_guide(&index, &analysis);
        Self {
            catalog,
            metrics: repowalk_core::metrics::compute(&index),
            index,
            analysis,
            warning,
        }
    }
}

type LearnResult = Result<LearnedRepository, String>;

enum OpenState {
    Idle,
    Learning {
        path: PathBuf,
        progress: Arc<Mutex<learn::LearnProgress>>,
        result: mpsc::Receiver<LearnResult>,
    },
    AwaitingDiscard(PathBuf, Box<LearnedRepository>),
}

pub(super) struct RepositoryOpen {
    state: OpenState,
    pub(super) git_tree: bool,
    folder_pick: Option<mpsc::Receiver<Option<PathBuf>>>,
    ctx: egui::Context,
}

pub(super) enum OpenEvent {
    Adopt(PathBuf, Box<LearnedRepository>),
    ConfirmDiscard,
    Failed(String),
}

impl RepositoryOpen {
    pub fn new(ctx: egui::Context) -> Self {
        Self {
            state: OpenState::Idle,
            git_tree: false,
            folder_pick: None,
            ctx,
        }
    }

    pub fn browse(&mut self, git_tree: bool) {
        let Some(sender) = self.begin_folder_pick() else {
            return;
        };
        self.git_tree = git_tree;
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title(if git_tree {
                    "Choose a folder inside a local Git working tree"
                } else {
                    "Open a codebase folder"
                })
                .pick_folder();
            let _ = sender.send(path);
            ctx.request_repaint();
        });
    }

    fn begin_folder_pick(&mut self) -> Option<mpsc::Sender<Option<PathBuf>>> {
        if self.folder_pick.is_some() {
            return None;
        }
        let (sender, receiver) = mpsc::channel();
        self.folder_pick = Some(receiver);
        Some(sender)
    }

    pub fn poll_folder_pick(&mut self) -> Option<PathBuf> {
        let result = self.folder_pick.as_ref()?.try_recv();
        if matches!(result, Err(mpsc::TryRecvError::Empty)) {
            return None;
        }
        self.folder_pick = None;
        result
            .ok()
            .flatten()
            .filter(|path| !path.as_os_str().is_empty())
    }

    pub fn start(&mut self, path: PathBuf) {
        let (progress, result) = self.begin(path.clone());
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let report = |snapshot| {
                *progress.lock().unwrap() = snapshot;
                ctx.request_repaint();
            };
            // The pending open owns the other progress handle. Superseding or
            // cancelling the open drops it, including while analysis is running.
            let cancelled = || Arc::strong_count(&progress) == 1;
            let learned = match learn::learn_cancellable(&path, &report, &cancelled) {
                _ if cancelled() => return,
                Ok((index, analysis)) => Ok(LearnedRepository::new(index, analysis, None)),
                Err(e) => match pipeline::build_index(&path, &|_| {}) {
                    Ok(index) => Ok(LearnedRepository::new(
                        index,
                        Analysis::new(),
                        Some(format!(
                            "analysis unavailable ({e:#}) — showing the index only"
                        )),
                    )),
                    Err(_) => Err(format!("{e:#}")),
                },
            };
            let learned = learned.map(|mut repo| {
                repo.catalog.head = repowalk_core::changes::local_head(&path);
                repo
            });
            let _ = result.send(learned);
            ctx.request_repaint();
        });
    }

    fn begin(
        &mut self,
        path: PathBuf,
    ) -> (Arc<Mutex<learn::LearnProgress>>, mpsc::Sender<LearnResult>) {
        // A direct open supersedes an older native dialog result.
        self.folder_pick = None;
        let progress = Arc::new(Mutex::new(learn::LearnProgress {
            phase: "",
            done: 0,
            total: 0,
            variables: 0,
            cfgs: 0,
            types: 0,
            uses: 0,
        }));
        let (sender, result) = mpsc::channel();
        self.state = OpenState::Learning {
            path,
            progress: progress.clone(),
            result,
        };
        (progress, sender)
    }

    pub fn poll(&mut self, has_unsaved_edits: bool) -> Option<OpenEvent> {
        let OpenState::Learning { path, result, .. } = &self.state else {
            return None;
        };
        let result = match result.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("repository indexing stopped unexpectedly".into())
            }
        };
        let path = path.clone();
        self.state = OpenState::Idle;
        Some(match result {
            Ok(learned) if has_unsaved_edits => {
                self.state = OpenState::AwaitingDiscard(path, Box::new(learned));
                OpenEvent::ConfirmDiscard
            }
            Ok(learned) => OpenEvent::Adopt(path, Box::new(learned)),
            Err(error) => OpenEvent::Failed(error),
        })
    }

    pub fn progress(&self) -> Option<learn::LearnProgress> {
        match &self.state {
            OpenState::Learning { progress, .. } => Some(*progress.lock().unwrap()),
            _ => None,
        }
    }

    pub fn pending_discard_path(&self) -> Option<&Path> {
        match &self.state {
            OpenState::AwaitingDiscard(path, _) => Some(path),
            _ => None,
        }
    }

    pub fn confirm_discard(&mut self) -> Option<(PathBuf, Box<LearnedRepository>)> {
        match std::mem::replace(&mut self.state, OpenState::Idle) {
            OpenState::AwaitingDiscard(path, learned) => Some((path, learned)),
            state => {
                self.state = state;
                None
            }
        }
    }

    /// Dropping the result receiver prevents a late worker from adopting.
    pub fn cancel(&mut self) {
        self.state = OpenState::Idle;
    }

    #[cfg(test)]
    pub fn start_controlled(&mut self, path: PathBuf) -> mpsc::Sender<LearnResult> {
        self.begin(path).1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_picker_releases_terminal_results_and_ignores_superseded_choices() {
        let mut opening = RepositoryOpen::new(egui::Context::default());
        let picker = opening.begin_folder_pick().unwrap();
        assert!(opening.poll_folder_pick().is_none());
        assert!(opening.begin_folder_pick().is_none());
        picker.send(None).unwrap();
        assert!(opening.poll_folder_pick().is_none());

        drop(opening.begin_folder_pick().unwrap());
        assert!(opening.poll_folder_pick().is_none());

        let picker = opening.begin_folder_pick().unwrap();
        picker.send(Some("chosen".into())).unwrap();
        assert_eq!(opening.poll_folder_pick(), Some("chosen".into()));
        assert!(opening.poll_folder_pick().is_none());

        let picker = opening.begin_folder_pick().unwrap();
        let _worker = opening.start_controlled("direct".into());
        assert!(picker.send(Some("stale".into())).is_err());
        assert!(opening.poll_folder_pick().is_none());
    }

    #[test]
    fn a_new_attempt_detaches_the_old_result_and_detects_worker_disconnect() {
        let mut opening = RepositoryOpen::new(egui::Context::default());
        let old = opening.start_controlled("old".into());
        let current = opening.start_controlled("current".into());
        assert!(old.send(Err("stale failure".into())).is_err());
        assert!(opening.poll(false).is_none());
        drop(current);
        assert!(matches!(opening.poll(false), Some(OpenEvent::Failed(_))));
        assert!(opening.progress().is_none());
        assert!(opening.poll(false).is_none());
    }
}
