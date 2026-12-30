//! Verify source evidence at immutable Git revisions without running the projects.
use anyhow::{ensure, Context, Result};
use repowalk_core::reader::{paths::Reach, Document};
use std::{path::Path, process::Command, time::Instant};
fn blob(root: &Path, commit: &str, path: &str) -> Result<String> {
    let object = format!("{commit}:{path}");
    let result = Command::new("git")
        .current_dir(root)
        .args(["cat-file", "blob", &object])
        .output()?;
    ensure!(result.status.success(), "missing pinned blob {object}");
    Ok(String::from_utf8(result.stdout)?)
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    ensure!(args.len() == 2, "pass RepoWalk and Flask checkout paths");
    let rev = "487ebd13cb11d68a7f53ea58dc403836a284a80b";
    let path = "crates/gui/src/atlas/mod.rs";
    let atlas = blob(Path::new(&args[0]), rev, path)?;
    let map = blob(Path::new(&args[0]), rev, "crates/gui/src/atlas/spatial.rs")?;
    let helpers = blob(
        Path::new(&args[1]),
        "2c1b30d0503cfb064f1cb252e6614a06915a362a",
        "src/flask/helpers.py",
    )?;
    let start = Instant::now();
    let d = Document::parse(path, &atlas);
    let id = atlas.find("id, view);").context("destination missing")?;
    let call = d.call(&atlas, id).context("unknown receiver")?;
    ensure!(
        d.line(id) == 93 && call.owner.as_deref() == Some("Map") && call.name == "follow",
        "wrong receiver"
    );
    let target = Document::parse("spatial.rs", &map);
    let params = target
        .parameters(&map, 34, "follow")
        .context("no parameters")?;
    ensure!(
        call.paired(&params, id).is_some_and(|p| p.name == "to"),
        "wrong destination"
    );
    println!(
        "RepoWalk L93 → Map::follow L34 · id → to · {:?}",
        start.elapsed()
    );
    let start = Instant::now();
    let d = Document::parse("helpers.py", &helpers);
    let at = helpers
        .find("session.pop(\"_flashes\")")
        .context("pop missing")?;
    let report = d.report(&helpers, at);
    let paths = d.paths(&report);
    let guard = report
        .guards
        .iter()
        .find(|g| &helpers[g.range.clone()] == "flashes is None")
        .context("missing cache guard")?;
    let step = paths
        .steps
        .iter()
        .find(|(s, _)| s.label == "Call" && s.range.start == at)
        .context("missing pop step")?;
    ensure!(
        d.line(at) == 385 && d.line(guard.range.start) == 384,
        "wrong cache site"
    );
    for (assumption, expected) in [(false, Reach::Excluded), (true, Reach::Possible)] {
        ensure!(
            repowalk_core::reader::paths::reach(&step.1, &[(guard.range.start, assumption)].into())
                == expected,
            "wrong path"
        );
    }
    println!(
        "Flask L384 → L385 · cached messages exclude session.pop · {:?}",
        start.elapsed()
    );
    Ok(())
}
