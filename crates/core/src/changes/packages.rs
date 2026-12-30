//! Direct package declarations only. Never install, resolve or print source URLs.
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

type Declarations = BTreeMap<String, BTreeMap<&'static str, String>>;

fn declarations(path: &str, source: Option<&str>) -> Option<Declarations> {
    let mut packages = Declarations::new();
    if let Some(text) = source.filter(|_| Path::new(path).ends_with("package.json")) {
        let manifest: Value = serde_json::from_str(text).ok()?;
        let fields = manifest.as_object()?;
        for scope in [
            "dependencies",
            "devDependencies",
            "optionalDependencies",
            "peerDependencies",
        ] {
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
        return vec![('?', "Cannot compare package.json declarations".into())];
    };
    let mut changes = Vec::new();
    for (name, specs) in new {
        let sign = match old.remove(&name) {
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
