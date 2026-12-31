use anyhow::{ensure, Context, Result};
use repowalk_core::reader::{slice::Direction, Document};
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct Args {
    /// Exact identifier, case sensitive.
    name: String,
    /// Repository-relative file:line, counted from one.
    #[arg(long)]
    at: String,
    /// One-based character column of the identifier when a line repeats it.
    #[arg(long)]
    column: Option<usize>,
    #[arg(long, default_value = "both", value_parser = ["inputs", "uses", "both"])]
    direction: String,
    /// Emit locations without source excerpts.
    #[arg(long)]
    json: bool,
    #[arg(default_value = ".")]
    path: PathBuf,
}

impl Args {
    pub fn run(self) -> Result<()> {
        let (file, line) = self
            .at
            .rsplit_once(':')
            .context("Expected --at file:line")?;
        let line = line.parse::<usize>().context("Expected a line number")?;
        ensure!(!self.name.is_empty(), "Expected an identifier");
        ensure!(Path::new(file).is_relative(), "Use a relative file path");
        let root = self.path.canonicalize()?;
        let path = root.join(file).canonicalize()?;
        ensure!(
            path.starts_with(&root) && path.is_file(),
            "Choose a file inside the repository"
        );
        const LIMIT: u64 = 2 << 20;
        let mut src = String::new();
        std::fs::File::open(path)?
            .take(LIMIT + 1)
            .read_to_string(&mut src)?;
        ensure!(src.len() as u64 <= LIMIT, "File exceeds 2 MiB");
        let doc = Document::parse(file, &src);
        ensure!((1..=doc.starts.len()).contains(&line), "Line out of range");
        let row = doc.row(&src, line);
        let selected = match self.column {
            Some(c) => {
                let offset = c.checked_sub(1).context("Columns start at one")?;
                let (index, _) = src[row.clone()]
                    .char_indices()
                    .nth(offset)
                    .context("Column out of range")?;
                row.start + index
            }
            None => row.start,
        };
        let mut matches = src[selected..row.end]
            .match_indices(&self.name)
            .take_while(|(offset, _)| self.column.is_none() || *offset == 0)
            .map(|(offset, _)| selected + offset)
            .filter(|&at| doc.is_local_name(at..at + self.name.len()));
        let at = matches.next().context("No matching local identifier")?;
        ensure!(
            matches.next().is_none(),
            "Multiple occurrences on this line. Specify --column"
        );
        let direction = match self.direction.as_str() {
            "inputs" => Direction::Inputs,
            "uses" => Direction::Outputs,
            _ => Direction::Both,
        };
        let slice = doc.local_slice(&src, at, direction);
        ensure!(!slice.lines.is_empty(), "Select a value inside a function");
        let column = src[row.start..at].chars().count() + 1;
        if self.json {
            let report = serde_json::json!({
                "file": file,
                "line": line,
                "column": column,
                "name": self.name,
                "direction": self.direction,
                "scope": "local",
                "lines": slice.lines,
                "guards": slice.guards,
                "partial": slice.partial,
            });
            println!("{report}");
        } else {
            println!("Possible local {} · guards marked ?", self.direction);
            if slice.partial {
                println!("Partial slice · syntax or analysis limit");
            }
            for n in slice.lines {
                let mark = if slice.guards.contains(&n) { "?" } else { " " };
                println!("{mark} {}:{n}", file.escape_debug());
            }
        }
        Ok(())
    }
}
