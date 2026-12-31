//! Run the same read-only adapter shipped for standalone Python clients.
use anyhow::{ensure, Context, Result};
use std::path::{absolute, PathBuf};
use std::process::Command;

const ADAPTER: &str = include_str!("../../../../integrations/mcp/server.py");

#[derive(clap::Args)]
pub struct Args {
    /// Serve the existing index over MCP stdio. Requires Python 3.10+.
    #[arg(long, required = true)]
    mcp: bool,
    /// Indexed project. Never rebuilt by this command.
    #[arg(default_value = ".")]
    root: PathBuf,
    /// Trusted trace-value JSON export. Repeat up to 25 times.
    #[arg(long)]
    trace: Vec<PathBuf>,
    /// Trusted review JSON export with two committed revisions.
    #[arg(long)]
    review: Option<PathBuf>,
    /// Absolute path to a trusted Python interpreter.
    #[arg(long)]
    python: Option<PathBuf>,
}

impl Args {
    pub fn run(self) -> Result<()> {
        let mut cmd = if let Some(path) = self.python {
            ensure!(path.is_absolute(), "Use an absolute interpreter path");
            Command::new(path)
        } else {
            Command::new(if cfg!(windows) { "python" } else { "python3" })
        };
        // No shell, checkout imports, site hooks, or Python bytecode writes.
        // Keep stdout exclusively for the adapter's JSON-RPC stream.
        cmd.args(["-I", "-B", "-S", "-c", ADAPTER])
            .arg(absolute(self.root)?);
        for trace in self.trace {
            cmd.arg("--trace").arg(absolute(trace)?);
        }
        if let Some(review) = self.review {
            cmd.arg("--review").arg(absolute(review)?);
        }
        let status = cmd.status().context(
            "Could not start Python 3.10+ for MCP. Supply --python /absolute/path/to/python",
        )?;
        ensure!(status.success(), "MCP adapter exited with {status}");
        Ok(())
    }
}
