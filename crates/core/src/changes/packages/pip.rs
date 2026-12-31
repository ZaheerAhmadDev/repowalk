//! Conservative requirements.txt subset. Unsupported lines make the entire
//! comparison unknown, so includes and private indexes cannot look like removals.
use super::Declarations;
use regex::Regex;
use std::sync::LazyLock;

pub(super) fn declarations(text: &str) -> Option<Declarations> {
    static NAME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[a-zA-Z0-9](?:[a-zA-Z0-9._-]*[a-zA-Z0-9])?").unwrap());
    static SEPARATORS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[._-]+").unwrap());
    static LIMIT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:(?:==|!=|>=?|<=?)[ \t]*[0-9]+|~=[ \t]*[0-9]+\.[0-9]+)(?:\.[0-9]+)*$")
            .unwrap()
    });
    let mut result = Declarations::new();
    for raw in text.lines() {
        let raw = raw.trim();
        if raw.ends_with('\\') {
            return None;
        }
        let line = match raw.split_once('#') {
            Some((before, _)) if before.is_empty() || before.ends_with(char::is_whitespace) => {
                before.trim_end()
            }
            _ => raw,
        };
        if line.is_empty() {
            continue;
        }
        let name = NAME.find(line)?.as_str();
        let key = SEPARATORS.replace_all(name, "-").to_ascii_lowercase();
        let spec = line[name.len()..].trim();
        if !spec.is_empty() && !spec.split(',').all(|s| LIMIT.is_match(s.trim())) {
            return None;
        }
        let normalized = spec.replace([' ', '\t'], "");
        if result
            .entry(key)
            .or_default()
            .insert("pip", normalized)
            .is_some()
        {
            return None;
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::super::compare;
    const FILE: &str = "api/requirements.txt";

    #[test]
    fn normalizes_distribution_names_and_keeps_separate_ecosystems() {
        let old = Some("Foo_.Bar == 2.1\r\nrequests>=2, <3\nold\n");
        let new = Some("# ignored\nfoo-bar==2.1 # reason\nrequests>=2,<4\nFlask~=3.1\n");
        assert_eq!(
            compare(FILE, old, FILE, new),
            vec![
                ('+', "flask (pip)".into()),
                ('~', "requests (pip)".into()),
                ('-', "old".into())
            ]
        );
        let npm = Some(r#"{"dependencies":{"old":"1"}}"#);
        assert_eq!(
            compare("package.json", npm, FILE, Some("old")),
            vec![('+', "old (pip)".into()), ('-', "old".into())]
        );
    }

    #[test]
    fn unsupported_or_duplicate_lines_hide_specifications_and_prevent_partial_results() {
        for bad in [
            "-r private.txt",
            "x @ https://secret.invalid",
            "foo[dev]",
            "foo; marker",
            "Foo\nfoo",
            "foo==",
            "foo~=1",
            "foo==1\\",
            "foo==1#bad",
        ] {
            let after = format!("new\n{bad}");
            assert_eq!(
                compare(FILE, Some("old"), FILE, Some(&after)),
                vec![('?', "Cannot compare direct package declarations".into())]
            );
        }
    }

    #[test]
    fn staged_python_packages_are_independent_of_later_disk_edits() {
        use crate::changes::{compare, Target};
        use std::{fs, process::Command};
        let root = std::env::temp_dir().join(format!("repowalk-pip-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let git = |args: &[&str]| {
            assert!(Command::new("git")
                .current_dir(&root)
                .args(args)
                .output()
                .unwrap()
                .status
                .success())
        };
        git(&["init", "-q"]);
        git(&[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--allow-empty",
            "-m",
            "base",
        ]);
        let path = root.join("requirements.txt");
        fs::write(&path, "Flask==3.1.2").unwrap();
        git(&["add", "requirements.txt"]);
        fs::write(&path, "fastapi").unwrap();
        let report = |target| {
            compare(&root, "HEAD", target)
                .unwrap()
                .checklist(&root, "")
                .markdown()
        };
        let staged = report(Target::Staged);
        let disk = report(Target::Worktree);
        fs::remove_dir_all(root).unwrap();
        assert!(staged.contains("+ Package flask (pip)") && !staged.contains("fastapi"));
        assert!(disk.contains("+ Package fastapi (pip)") && !disk.contains("flask"));
    }
}
