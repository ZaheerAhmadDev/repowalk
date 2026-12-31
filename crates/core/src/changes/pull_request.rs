//! Offline import shared by Review and review-pr. Never follow event URLs.
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::{io::Read, path::Path};

pub fn read(path: &Path) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    ensure!(path.is_file(), "Expected a regular report file");
    let file = std::fs::File::open(path)?;
    file.take(2_097_153).read_to_end(&mut data)?;
    ensure!(data.len() <= 2_097_152, "Metadata exceeds 2 MiB");
    Ok(data)
}

pub fn endpoints(event: &Value) -> Result<(&str, &str)> {
    let pr = event.get("pull_request").unwrap_or(event);
    let sha = |side: &str| {
        pr[side]["sha"]
            .as_str()
            .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .context("Expected a full GitHub base and head commit ID")
    };
    Ok((sha("base")?, sha("head")?))
}

pub fn import(path: &Path) -> Result<(String, String)> {
    let event = serde_json::from_slice(&read(path)?)
        .context("Choose a GitHub pull request or event JSON file")?;
    let (base, head) = endpoints(&event)?;
    Ok((base.to_ascii_lowercase(), head.to_ascii_lowercase()))
}
