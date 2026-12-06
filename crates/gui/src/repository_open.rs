//! Owns a pending repository open from background indexing through adoption.
use eframe::egui;
use repowalk_core::{analysis::Analysis, learn, model::Index, pipeline};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};

pub(super) struct LearnedRepository {
    pub index: Index,
    pub analysis: Analysis,
    pub warning: Option<String>,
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
            ctx,
        }
    }

    pub fn start(&mut self, path: PathBuf) {
        let (progress, result) = self.begin(path.clone());
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let report = |snapshot| {
                *progress.lock().unwrap() = snapshot;
                ctx.request_repaint();
            };
            let learned = match learn::learn(&path, &report) {
                Ok((index, analysis)) => Ok(LearnedRepository {
                    index,
                    analysis,
                    warning: None,
                }),
                Err(e) => match pipeline::build_index(&path, &|_| {}) {
                    Ok(index) => Ok(LearnedRepository {
                        index,
                        analysis: Analysis::new(),
                        warning: Some(format!(
                            "analysis unavailable ({e:#}) — showing the index only"
                        )),
                    }),
                    Err(_) => Err(format!("{e:#}")),
                },
            };
            let _ = result.send(learned);
            ctx.request_repaint();
        });
    }

    fn begin(
        &mut self,
        path: PathBuf,
    ) -> (Arc<Mutex<learn::LearnProgress>>, mpsc::Sender<LearnResult>) {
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
