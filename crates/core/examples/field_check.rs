//! Verify source evidence at immutable Git revisions without running the projects.
use anyhow::{ensure, Context, Result};
use repowalk_core::reader::{paths::Reach, Document};
use std::{fs, path::Path, process::Command, time::Instant};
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
    ensure!(
        matches!(args.len(), 2 | 4),
        "pass RepoWalk, Flask and optionally both Express and FastAPI checkout paths"
    );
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
    if args.len() == 4 {
        let js = blob(
            Path::new(&args[2]),
            "cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4",
            "examples/route-middleware/index.js",
        )?;
        let py = blob(
            Path::new(&args[3]),
            "628c34e0cae200564d191c95d7edea78c88c4b5e",
            "docs_src/dependencies/tutorial001.py",
        )?;
        let root = std::env::temp_dir().join(format!("repowalk-field-{}", std::process::id()));
        fs::create_dir(&root)?;
        let result = routes(&root, &js, &py);
        fs::remove_dir_all(&root)?;
        result?;
    }
    Ok(())
}

fn routes(root: &Path, js: &str, py: &str) -> Result<()> {
    fs::write(root.join("index.js"), js)?;
    fs::write(root.join("tutorial001.py"), py)?;
    let start = Instant::now();
    let idx = repowalk_core::pipeline::build_index(root, &|_| {})?;
    let inv = repowalk_core::discover::scan(root, &idx, || false)?;
    ensure!(inv.scanned == 2 && !inv.truncated, "incomplete field scan");
    let expected = [
        (
            "index.js",
            78,
            "app.get  /user/:id/edit",
            &["loadUser", "andRestrictToSelf", ""][..],
        ),
        (
            "index.js",
            82,
            "app.delete  /user/:id",
            &["loadUser", "", ""][..],
        ),
        (
            "tutorial001.py",
            14,
            "app.get  /items/",
            &["read_items"][..],
        ),
        (
            "tutorial001.py",
            19,
            "app.get  /users/",
            &["read_users"][..],
        ),
    ];
    for (file, line, name, callbacks) in expected {
        let mut found = inv
            .signals
            .iter()
            .filter(|s| s.kind == "Route" && idx.files[s.file].path == file && s.line == line);
        let site = found
            .next()
            .with_context(|| format!("missing route at {file}:{line}"))?;
        ensure!(
            found.next().is_none() && site.name == name && site.callbacks == callbacks,
            "unexpected route or callbacks at {file}:{line}"
        );
    }
    for (file, name, line) in [
        ("index.js", "loadUser", 25),
        ("index.js", "andRestrictToSelf", 36),
        ("tutorial001.py", "read_items", 15),
        ("tutorial001.py", "read_users", 20),
    ] {
        let mut defs = idx
            .symbols
            .iter()
            .filter(|s| s.file == file && s.name == name);
        ensure!(
            defs.next().is_some_and(|s| s.start_line == line) && defs.next().is_none(),
            "expected one {name} at {file}:{line}"
        );
    }
    println!(
        "Express and FastAPI · 4 route sites, 4 unique local definitions, 3 callback gaps · {:?}",
        start.elapsed()
    );
    Ok(())
}
