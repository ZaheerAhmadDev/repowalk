//! Direct package declarations only. Never install, resolve or print source URLs.
mod manifests;
mod pip;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

type Declarations = BTreeMap<String, BTreeMap<&'static str, String>>;

fn declarations(path: &str, source: Option<&str>) -> Option<Declarations> {
    let mut packages = Declarations::new();
    let scopes: &[&str] = match Path::new(path).file_name().and_then(|n| n.to_str()) {
        Some("Cargo.toml") => return manifests::cargo(source.unwrap_or_default()),
        Some("pyproject.toml") => return manifests::python(source.unwrap_or_default()),
        Some("requirements.txt") => return pip::declarations(source.unwrap_or_default()),
        Some("composer.json") => &["require", "require-dev"],
        Some("package.json") => &[
            "dependencies",
            "devDependencies",
            "optionalDependencies",
            "peerDependencies",
        ],
        _ => return Some(packages),
    };
    if let Some(text) = source {
        let manifest: Value = serde_json::from_str(text).ok()?;
        let fields = manifest.as_object()?;
        for &scope in scopes {
            if let Some(section) = fields.get(scope) {
                for (name, spec) in section.as_object()? {
                    if name.is_empty() || name.chars().any(char::is_control) {
                        return None;
                    }
                    packages
                        .entry(name.clone())
                        .or_default()
                        .insert(scope, spec.as_str()?.to_owned());
                }
            }
        }
    }
    Some(packages)
}

pub(super) fn compare(
    old_path: &str,
    before: Option<&str>,
    path: &str,
    after: Option<&str>,
) -> Vec<(char, String)> {
    let (Some(mut old), Some(new)) = (declarations(old_path, before), declarations(path, after))
    else {
        return vec![('?', "Cannot compare direct package declarations".into())];
    };
    let same_ecosystem = Path::new(old_path).file_name() == Path::new(path).file_name();
    let mut changes = Vec::new();
    for (name, specs) in new {
        let previous = if same_ecosystem {
            old.remove(&name)
        } else {
            None
        };
        let sign = match previous {
            None => '+',
            Some(previous) if previous == specs => continue,
            Some(_) => '~',
        };
        let scopes = specs.keys().copied().collect::<Vec<_>>().join(", ");
        changes.push((sign, format!("{name} ({scopes})")));
    }
    changes.sort_by_key(|(sign, _)| *sign != '+');
    changes.extend(old.into_keys().map(|name| ('-', name)));
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composer_separates_platform_and_dev_requirements_from_npm() {
        let path = "api/composer.json";
        let old = Some(r#"{"require-dev":{"vendor/tool":"1"}}"#);
        let new = Some(r#"{"require":{"vendor/tool":"2","php":"^8.2","ext-json":"*"}}"#);
        assert_eq!(
            compare(path, old, path, new),
            vec![
                ('+', "ext-json (require)".into()),
                ('+', "php (require)".into()),
                ('~', "vendor/tool (require)".into()),
            ]
        );
        let npm = Some(r#"{"dependencies":{"vendor/tool":"1"}}"#);
        let moved = compare("package.json", npm, path, old);
        assert_eq!(moved[0].0, '+');
        assert_eq!(moved[1].0, '-');
        let bad = Some(r#"{"require-dev":{"vendor/tool":false}}"#);
        assert_eq!(compare(path, old, path, bad)[0].0, '?');
    }

    #[test]
    fn compares_names_across_scopes_without_exporting_specs() {
        let path = "web/package.json";
        let a = r#"{"dependencies":{"moved":"1","old":"1","same":"2","bump":"1"}}"#;
        let b = r#"{
            "scripts":{"install":"ignore"},
            "dependencies":{"same":"2","bump":"2"},
            "devDependencies":{"moved":"1"},
            "peerDependencies":{"@ui/a":"git+https://secret.invalid"},
            "optionalDependencies":{"@ui/a":"*"}
        }"#;
        assert_eq!(
            compare(path, Some(a), path, Some(b)),
            vec![
                ('+', "@ui/a (optionalDependencies, peerDependencies)".into()),
                ('~', "bump (dependencies)".into()),
                ('~', "moved (devDependencies)".into()),
                ('-', "old".into()),
            ]
        );
    }

    #[test]
    fn malformed_is_unknown_and_missing_is_empty() {
        let path = "package.json";
        let valid = Some(r#"{"dependencies":{"alpha":"1"}}"#);
        for bad in ["", "[]", r#"{"dependencies":{"x":false}}"#] {
            assert_eq!(compare(path, Some(bad), path, valid)[0].0, '?');
            assert_eq!(compare(path, valid, path, Some(bad))[0].0, '?');
        }
        assert_eq!(compare(path, None, path, valid)[0].0, '+');
        assert_eq!(compare(path, valid, path, None)[0].0, '-');
        assert!(compare(path, valid, "new/package.json", valid).is_empty());
        assert!(compare("package-lock.json", None, "package-lock.json", valid).is_empty());
    }
}
