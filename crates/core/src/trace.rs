//! Read-only import of one user-supplied call trace. Records contain identifiers
//! only. They never name files to open or programs to execute.
use anyhow::{ensure, Result};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Hash, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Site {
    file: String,
    line: usize,
    target: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Trace {
    run: String,
    revision: String,
    test: Option<String>,
    calls: Vec<Site>,
}

#[derive(Debug)]
pub struct Overlay {
    pub run: String,
    pub revision: String,
    pub test: Option<String>,
    pub counts: HashMap<usize, usize>,
    /// Input order including repeats and unresolved positions.
    pub events: Vec<Option<usize>>,
    pub unmatched: usize,
}

/// Only attach unique static edges. Duplicate calls in input count towards
/// frequency, but duplicate candidates in the index are inconclusive.
pub fn match_trace<'a>(
    json: &str,
    sites: impl Iterator<Item = (usize, &'a str, usize, &'a str)>,
) -> Result<Overlay> {
    ensure!(json.len() <= 2_097_152, "Trace exceeds 2 MiB.");
    let trace: Trace = serde_json::from_str(json)?;
    for label in [&trace.run, &trace.revision]
        .into_iter()
        .chain(trace.test.iter())
    {
        ensure!(
            !label.trim().is_empty() && label.len() <= 160 && !label.chars().any(char::is_control),
            "Enter a short run, revision and optional test name."
        );
    }
    ensure!(!trace.calls.is_empty(), "No calls in trace.");
    let mut requested = HashMap::new();
    for call in &trace.calls {
        ensure!(
            call.line > 0 && !call.file.is_empty() && !call.target.is_empty(),
            "Each call needs a file, one-based line and target definition ID."
        );
        requested
            .entry((call.file.as_str(), call.line, call.target.as_str()))
            .or_insert((0, None))
            .0 += 1;
    }
    for (edge, file, line, target) in sites {
        if let Some((_, id)) = requested.get_mut(&(file, line, target)) {
            *id = Some(if id.is_some() { usize::MAX } else { edge });
        }
    }
    let mut result = Overlay {
        run: trace.run,
        revision: trace.revision,
        test: trace.test,
        events: trace
            .calls
            .iter()
            .map(|c| {
                requested
                    .get(&(c.file.as_str(), c.line, c.target.as_str()))
                    .and_then(|(_, id)| id.filter(|i| *i != usize::MAX))
            })
            .collect(),
        counts: HashMap::new(),
        unmatched: 0,
    };
    for (count, id) in requested.into_values() {
        if let Some(edge) = id.filter(|i| *i != usize::MAX) {
            result.counts.insert(edge, count);
        } else {
            result.unmatched += count;
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imported_runs_reject_ambiguous_stale_and_invalid_sites() {
        let raw = r#"{"run":"demo","revision":"abc","test":"test_cost","calls":[{"file":"a","line":7,"target":"b:4"},{"file":"a","line":7,"target":"b:4"},{"file":"a","line":9,"target":"b:4"}]}"#;
        let sites = [(0, "a", 7, "b:4"), (1, "a", 9, "b:4"), (2, "a", 9, "b:4")];
        let o = match_trace(raw, sites.into_iter()).unwrap();
        assert_eq!(o.counts, HashMap::from([(0, 2)]));
        assert_eq!(o.unmatched, 1);
        assert_eq!(o.events, vec![Some(0), Some(0), None]);
        assert_eq!(o.test.as_deref(), Some("test_cost"));
        assert_eq!(match_trace(raw, std::iter::empty()).unwrap().unmatched, 3);
        assert!(match_trace("{}", std::iter::empty()).is_err());
        assert!(match_trace(&raw.replace(":7", ":0"), sites.into_iter()).is_err());
    }
}
