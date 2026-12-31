//! Never restore a diff by ordinal after a refresh. Paths may move and
//! an unchanged hunk can acquire a different header or line numbers.
use super::{Comparison, Review};

#[derive(Default)]
pub(super) struct Resume {
    path: Option<String>,
    body: Option<Vec<String>>,
}
fn hunks(patch: &[String]) -> impl Iterator<Item = &[String]> {
    patch.split(|line| line.starts_with("@@ ")).skip(1)
}
impl Resume {
    pub fn capture(state: &Review) -> Self {
        let path = state
            .snapshot
            .as_ref()
            .and_then(|s| s.changes.get(state.current))
            .map(|c| c.path.clone());
        let body = state.hunk.and_then(|n| {
            let d = state.detail.as_ref()?.as_ref().ok()?;
            let body = hunks(&d.patch).nth(n)?;
            (!body.is_empty() && hunks(&d.patch).filter(|&v| v == body).count() == 1)
                .then(|| body.to_vec())
        });
        Self { path, body }
    }
    pub fn resolve(&self, c: &Comparison) -> Option<usize> {
        let path = self.path.as_deref()?;
        let mut hits = c
            .changes
            .iter()
            .enumerate()
            .filter(|(_, ch)| ch.path == path || ch.previous.as_deref() == Some(path));
        let (index, _) = hits.next()?;
        hits.next().is_none().then_some(index)
    }
    pub fn restore(self, patch: &[String]) -> Option<usize> {
        let body = self.body?;
        let mut hits = hunks(patch).enumerate().filter(|(_, h)| **h == body);
        let (i, _) = hits.next()?;
        hits.next().is_none().then_some(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repowalk_core::changes::{Change, Target};
    #[test]
    fn resume_tracks_unique_renames_and_repositioned_hunks() {
        let change = |name: &str, previous: Option<&str>| Change {
            status: 'R',
            path: name.into(),
            previous: previous.map(String::from),
        };
        let mut c = Comparison {
            base: "a".into(),
            target: Target::Worktree,
            head: None,
            changes: vec![change("a", None), change("b", Some("x"))],
        };
        let saved = || Resume {
            path: Some("x".into()),
            body: Some(vec!["+code".into()]),
        };
        assert_eq!(saved().resolve(&c), Some(1));
        c.changes.push(change("x", None));
        assert_eq!(saved().resolve(&c), None);
        let mut patch = vec![
            "@@ a".into(),
            "+other".into(),
            "@@ b".into(),
            "+code".into(),
        ];
        assert_eq!(saved().restore(&patch), Some(1));
        patch[1] = "+code".into();
        assert_eq!(saved().restore(&patch), None);
    }
}
