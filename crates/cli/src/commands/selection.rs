use anyhow::{ensure, Context, Result};
use repowalk_core::reader::Document;
use std::{
    fmt::Write,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(clap::Args)]
pub struct Args {
    /// Repository-relative file:line.
    #[arg(long)]
    at: String,
    /// One-based character column.
    #[arg(long, default_value_t = 1)]
    column: usize,
    /// Exclusive end line:column. Defaults to the end of the starting line.
    #[arg(long)]
    end: Option<String>,
    #[arg(default_value = ".")]
    path: PathBuf,
}

fn position(doc: &Document, src: &str, line: usize, column: usize) -> Result<usize> {
    ensure!((1..=doc.starts.len()).contains(&line), "Invalid line");
    ensure!(
        (1..=src[doc.row(src, line)].chars().count() + 1).contains(&column),
        "Invalid column"
    );
    Ok(doc.byte(src, line, column - 1))
}

fn explain(file: &str, src: &str, line: usize, column: usize, end: Option<&str>) -> Result<String> {
    let doc = Document::parse(file, src);
    let start = position(&doc, src, line, column)?;
    let stop = if let Some(end) = end {
        let (l, c) = end.split_once(':').context("Expected --end line:column")?;
        position(&doc, src, l.parse()?, c.parse()?)?
    } else {
        doc.row(src, line).end
    };
    let text = src
        .get(start..stop)
        .context("The selection ends before it starts")?;
    ensure!(!text.trim().is_empty(), "Select nonblank code");
    let start = start + text.len() - text.trim_start().len();
    let stop = start + text.trim().len();
    let report = doc.report(src, start);
    ensure!(
        !report.syntax.is_empty(),
        "No syntax information for this selection"
    );
    if let Some(scope) = report.scope.as_ref() {
        ensure!(scope.end >= stop, "Select code inside one function");
    }
    let mut output = format!(
        "{} · lines {}–{}\nAt the start · {}\n{}\n",
        file.escape_debug(),
        doc.line(start),
        doc.line(stop - 1),
        report.syntax,
        report.explanation.escape_debug()
    );
    for guard in &report.guards {
        writeln!(
            output,
            "L{} · {} · {}",
            doc.line(guard.range.start),
            guard.label,
            src[guard.range.clone()]
                .chars()
                .take(100)
                .collect::<String>()
                .escape_debug()
        )?;
    }
    let mut sites = report
        .effects
        .iter()
        .filter(|s| (start..stop).contains(&s.range.start));
    for site in sites.by_ref().take(40) {
        writeln!(
            output,
            "L{} · {} · {}",
            doc.line(site.range.start),
            site.label,
            src[site.range.clone()]
                .lines()
                .next()
                .unwrap_or_default()
                .chars()
                .take(100)
                .collect::<String>()
                .escape_debug()
        )?;
    }
    if sites.next().is_some() || report.truncated {
        output.push_str("Partial evidence · scope or display limit reached\n");
    }
    output.push_str("Static evidence only. Conditions apply at the start. Nested functions are separate scopes.");
    Ok(output)
}
impl Args {
    pub fn run(self) -> Result<()> {
        let (file, line) = self.at.rsplit_once(':').context("Expected file:line")?;
        ensure!(Path::new(file).is_relative(), "Use a relative path");
        let root = self.path.canonicalize()?;
        let path = root.join(file).canonicalize()?;
        ensure!(
            path.starts_with(&root) && path.is_file(),
            "Choose a file in this project"
        );
        let mut src = String::new();
        std::fs::File::open(path)?
            .take(2_097_153)
            .read_to_string(&mut src)?;
        ensure!(src.len() <= 2_097_152, "File exceeds 2 MiB");
        println!(
            "{}",
            explain(file, &src, line.parse()?, self.column, self.end.as_deref())?
        );
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_bounds_effects_and_sees_guards() {
        let src = "def order(ok):\n    if ok:\n        café()\n        save()\n        later()\n";
        let out = explain("x.py", src, 3, 1, Some("5:1")).unwrap();
        assert!(
            out.contains("ok")
                && out.contains("café()")
                && out.contains("save()")
                && !out.contains("later()"),
            "{out}"
        );
        assert!(explain("x.py", src, 3, 16, None).is_err());
        assert!(explain("x.py", src, 3, 1, Some("2:1")).is_err());
    }
}
