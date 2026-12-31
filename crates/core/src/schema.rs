//! Bounded extraction of simple, unquoted CREATE TABLE statements.
//! Never run SQL or infer relationships from column names.
use anyhow::{ensure, Result};
use std::{io::Read, path::Path};

#[derive(Debug)]
pub struct Table {
    pub name: String,
    pub line: usize,
    pub columns: Vec<String>,
    pub links: Vec<Link>,
}
#[derive(Debug)]
pub struct Link {
    pub column: String,
    pub table: String,
    pub target: String,
    pub target_columns: Vec<String>,
    pub line: usize,
}
#[derive(Debug, Default)]
pub struct Schema {
    pub tables: Vec<Table>,
    pub skipped: usize,
}

pub fn read(path: &Path) -> Result<Schema> {
    ensure!(path.is_file(), "Choose a SQL file");
    let mut src = String::new();
    std::fs::File::open(path)?
        .take(2_097_153)
        .read_to_string(&mut src)?;
    ensure!(src.len() <= 2_097_152, "SQL file exceeds 2 MiB");
    parse(&src)
}

type Token<'a> = (&'a str, usize);
fn ident(t: &str) -> bool {
    t.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && t.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
pub fn parse(src: &str) -> Result<Schema> {
    ensure!(src.len() <= 2_097_152, "SQL file exceeds 2 MiB");
    let mut schema = Schema::default();
    let mut tokens = Vec::new();
    let mut line = 1;
    let mut rest = src;
    while !rest.is_empty() {
        let n = if rest.starts_with("--") {
            rest.find('\n').unwrap_or(rest.len())
        } else if let Some(body) = rest.strip_prefix("/*") {
            let end = body
                .find("*/")
                .ok_or_else(|| anyhow::anyhow!("Unclosed SQL comment"))?;
            ensure!(
                !body[..end].contains("/*"),
                "Nested SQL comments are unsupported"
            );
            end + 4
        } else if rest.starts_with(['\'', '"', '`']) {
            let quote = rest.as_bytes()[0];
            let mut i = 1;
            loop {
                ensure!(i < rest.len(), "Unclosed SQL quote");
                if rest.as_bytes()[i] == quote {
                    i += 1;
                    if rest.as_bytes().get(i) != Some(&quote) {
                        break;
                    }
                }
                i += 1;
            }
            tokens.push(("?", line));
            i
        } else {
            let c = rest.chars().next().unwrap();
            ensure!(c != '$', "Dollar quoting and parameters are unsupported");
            let n = if c.is_ascii_alphanumeric() || c == '_' {
                rest.bytes()
                    .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                    .count()
            } else {
                c.len_utf8()
            };
            if c == ';' {
                statement(&mut schema, &tokens)?;
                tokens.clear();
            } else if !c.is_whitespace() {
                tokens.push((&rest[..n], line));
            }
            n
        };
        ensure!(tokens.len() <= 32_768, "SQL statement exceeds token limit");
        line += rest[..n].bytes().filter(|&b| b == b'\n').count();
        rest = &rest[n..];
    }
    statement(&mut schema, &tokens)?;
    Ok(schema)
}
fn statement(schema: &mut Schema, t: &[Token]) -> Result<()> {
    if t.is_empty() {
        return Ok(());
    }
    if let Some(table) = table(t) {
        ensure!(schema.tables.len() < 500, "SQL file exceeds 500 tables");
        schema.tables.push(table);
    } else {
        schema.skipped += 1;
    }
    Ok(())
}
fn table(t: &[Token]) -> Option<Table> {
    if !t.first()?.0.eq_ignore_ascii_case("create") || !t.get(1)?.0.eq_ignore_ascii_case("table") {
        return None;
    }
    let mut at = 2;
    if t.get(2..5).is_some_and(|v| {
        v.iter()
            .zip(["if", "not", "exists"])
            .all(|(a, b)| a.0.eq_ignore_ascii_case(b))
    }) {
        at = 5;
    }
    let &(name, line) = t.get(at)?;
    if !ident(name) || t.get(at + 1)?.0 != "(" || t.last()?.0 != ")" {
        return None;
    }
    let mut out = Table {
        name: name.into(),
        line,
        columns: vec![],
        links: vec![],
    };
    let mut depth = 0usize;
    let mut begin = at + 2;
    let mut referenced = Vec::new();
    for i in at + 2..t.len() {
        match t[i].0 {
            "(" => depth += 1,
            ")" if i < t.len() - 1 => depth = depth.checked_sub(1)?,
            "," | ")" if depth == 0 => {
                field(&mut out, &t[begin..i], &mut referenced)?;
                begin = i + 1;
            }
            _ => {}
        }
    }
    if !referenced.is_empty() {
        let declared: std::collections::BTreeSet<_> =
            out.columns.iter().map(|s| s.to_ascii_lowercase()).collect();
        if referenced.iter().any(|name| !declared.contains(name)) {
            return None;
        }
    }
    (depth == 0 && !out.columns.is_empty()).then_some(out)
}
/// Read one ordered list, rejecting empty, repeated and quoted identifiers.
fn key_columns<'a>(t: &[Token<'a>], at: usize) -> Option<(Vec<&'a str>, usize)> {
    if t.get(at)?.0 != "(" {
        return None;
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut names = Vec::new();
    let mut i = at + 1;
    loop {
        let name = t.get(i)?.0;
        if !ident(name) || !seen.insert(name.to_ascii_lowercase()) {
            return None;
        }
        names.push(name);
        match t.get(i + 1)?.0 {
            ")" => return Some((names, i + 2)),
            "," => i += 2,
            _ => return None,
        }
    }
}

// One link represents one constraint, including the order of both tuples.
fn key_label(columns: &[&str]) -> String {
    if let [name] = columns {
        (*name).into()
    } else {
        format!("({})", columns.join(", "))
    }
}

fn field(table: &mut Table, mut t: &[Token], referenced: &mut Vec<String>) -> Option<()> {
    if t.first()?.0.eq_ignore_ascii_case("constraint") {
        t = t.get(2..)?;
    }
    let first = t.first()?.0;
    if ["primary", "unique", "check", "exclude"]
        .iter()
        .any(|k| first.eq_ignore_ascii_case(k))
    {
        return Some(());
    }
    let (columns, i) = if first.eq_ignore_ascii_case("foreign") {
        if !t.get(1)?.0.eq_ignore_ascii_case("key") {
            return None;
        }
        let (columns, i) = key_columns(t, 2)?;
        if !t.get(i)?.0.eq_ignore_ascii_case("references") {
            return None;
        }
        referenced.extend(columns.iter().map(|name| name.to_ascii_lowercase()));
        (columns, i)
    } else {
        if !ident(first) || !ident(t.get(1)?.0) {
            return None;
        }
        table.columns.push(first.into());
        match t
            .iter()
            .position(|v| v.0.eq_ignore_ascii_case("references"))
        {
            Some(i) => (vec![first], i),
            None => return Some(()),
        }
    };
    let (name, line) = *t.get(i + 1)?;
    let (targets, _) = key_columns(t, i + 2)?;
    if !ident(name) || columns.len() != targets.len() {
        return None;
    }
    table.links.push(Link {
        column: key_label(&columns),
        table: name.into(),
        target: key_label(&targets),
        target_columns: targets.into_iter().map(String::from).collect(),
        line,
    });
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schema_composite_preserves_position_and_source() {
        let sql = "CREATE TABLE items (
            CONSTRAINT fk FOREIGN KEY (tenant, owner)
            REFERENCES users (org, id) ON DELETE CASCADE,
            owner INT, Tenant INT);";
        let schema = parse(sql).unwrap();
        assert_eq!(schema.skipped, 0);
        let links = &schema.tables[0].links;
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].column, "(tenant, owner)");
        assert_eq!(links[0].table, "users");
        assert_eq!(links[0].target, "(org, id)");
        assert_eq!(links[0].target_columns, ["org", "id"]);
        assert_eq!(links[0].line, 3);
    }

    #[test]
    fn schema_bad_keys_skip_only_the_invalid_table() {
        for key in [
            "foreign key(a,b) references y(id)",
            "foreign key(a,A) references y(id,org)",
            "foreign key(a,b) references y(id,ID)",
            "foreign key(a,) references y(id,org)",
            "foreign key() references y()",
            "foreign key(a,b)",
            "c int references y(id,org)",
        ] {
            let sql = format!("create table x(a int,b int,{key}); create table z(id int);");
            let schema = parse(&sql).unwrap();
            assert_eq!(schema.skipped, 1, "{key}");
            assert_eq!(schema.tables[0].name, "z");
        }
    }

    #[test]
    fn schema_retains_locations_and_ignores_quoted_ddl() {
        let s=parse("-- create table fake(id int);\nCREATE TABLE IF NOT EXISTS users(id INT PRIMARY KEY);\ncreate table orders(id int, amt decimal(10,2),\n owner INT REFERENCES users(id), note text default 'x; CREATE TABLE ghost(id int);',\n constraint fk FOREIGN KEY(id) REFERENCES remote(id));").unwrap();
        assert_eq!(s.tables.len(), 2);
        let t = &s.tables[1];
        assert_eq!(t.columns, ["id", "amt", "owner", "note"]);
        assert_eq!((t.links[0].line, t.links[1].line), (4, 5));
        assert_eq!(t.links[1].table, "remote");
        assert!(parse("/* broken").is_err());
        assert_eq!(
            parse("CREATE TABLE x(a INT, foreign key(a,b) references y(a,b));")
                .unwrap()
                .skipped,
            1
        );
    }
}
