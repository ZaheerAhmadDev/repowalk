//! `repowalk find <query> <path>` — ranked fuzzy hits: path:line  name  score.
//! OWNER: RSK-13.
use repowalk_core::model::Symbol;
use repowalk_core::pipeline;
use repowalk_core::search;
use std::path::Path;

pub(crate) const DEFAULT_LIMIT: usize = 20;

pub fn run(
    query: &str,
    path: &Path,
    json: bool,
    limit: usize,
    file: Option<&str>,
) -> anyhow::Result<()> {
    let idx = pipeline::build_index(path, &|_done| {})?;
    if let Some(path) = file {
        anyhow::ensure!(
            idx.files.iter().any(|entry| entry.path == path),
            "Unknown indexed file {path:?}. Use the repository-relative path shown by find."
        );
    }
    let hits = if query.trim().is_empty() {
        Vec::new()
    } else {
        search::search_rows(&idx, query, limit, file)
    };
    if json {
        println!(
            "{}",
            serde_json::to_string(&hits.iter().map(|(hit, _)| hit).collect::<Vec<_>>())?
        );
    } else if limit == 0 && !query.trim().is_empty() {
        println!("No results requested (--limit 0).");
    } else {
        print!("{}", render_find(query, &hits));
    }
    Ok(())
}

/// Ranked hits, one per line: path:line, name, and score.
fn render_find(query: &str, hits: &[(search::Hit, Option<&Symbol>)]) -> String {
    if query.trim().is_empty() {
        return "usage: repowalk find <query> <path>\n".to_string();
    }
    if hits.is_empty() {
        return format!("No matches for {query:?}\n");
    }
    let mut out = String::new();
    for (h, symbol) in hits {
        let name = symbol.map_or(h.target.as_str(), |s| s.name.as_str());
        out.push_str(&format!(
            "{}:{}  {}  {:.1}\n",
            h.path, h.line, name, h.score
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use repowalk_core::model::Index;
    use std::path::PathBuf;

    fn temp_root(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("rw-cli-find-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn sample_index(root: &Path) -> Index {
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("src/store.rs"),
            "pub fn save_index() {}\npub fn load_index() {}\n",
        )
        .unwrap();
        pipeline::build_index(root, &|_| {}).unwrap()
    }

    #[test]
    fn find_lists_ranked_hits_path_line_name_score() {
        let root = temp_root("content");
        let idx = sample_index(&root);
        let out = render_find(
            "index",
            &search::search_rows(&idx, "index", DEFAULT_LIMIT, None),
        );

        assert!(out.contains("src/store.rs:"), "path:line: {out}");
        assert!(
            out.contains("save_index") && out.contains("load_index"),
            "{out}"
        );
        let line = out.lines().find(|l| l.contains("save_index")).unwrap();
        let score: f64 = line.split_whitespace().last().unwrap().parse().unwrap();
        assert!(score > 0.0, "positive score: {line}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn find_ranking_is_score_descending() {
        let root = temp_root("rank");
        let idx = sample_index(&root);
        let out = render_find(
            "index",
            &search::search_rows(&idx, "index", DEFAULT_LIMIT, None),
        );
        let scores: Vec<f64> = out
            .lines()
            .filter(|l| l.contains("src/store.rs:"))
            .map(|l| l.split_whitespace().last().unwrap().parse().unwrap())
            .collect();
        assert!(scores.windows(2).all(|w| w[0] >= w[1]), "desc: {scores:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn find_no_hits_is_honest() {
        let root = temp_root("none");
        let out = render_find("zzz_no_match", &[]);
        assert!(out.contains("No matches"), "{out}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
