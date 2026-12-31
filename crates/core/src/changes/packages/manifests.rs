//! Compare local declarations. Never resolve a dependency, read another file,
//! or expose target selectors, private sources or version strings.
use super::{pip, Declarations};
use serde_json::Value;
use std::collections::BTreeMap;

type Entries = BTreeMap<(String, &'static str), Vec<String>>;

fn declarations(entries: Entries) -> Declarations {
    let mut result = Declarations::new();
    for ((name, scope), mut specs) in entries {
        specs.sort();
        result
            .entry(name)
            .or_default()
            .insert(scope, specs.join("\n"));
    }
    result
}

fn cargo_table(
    entries: &mut Entries,
    table: &Value,
    target: Option<&str>,
    workspace: bool,
) -> Option<()> {
    for scope in ["dependencies", "dev-dependencies", "build-dependencies"] {
        let Some(deps) = table.get(scope) else {
            continue;
        };
        let label = match (workspace, target.is_some(), scope) {
            (true, _, "dependencies") => "workspace",
            (true, _, _) => return None,
            (_, true, "dependencies") => "target",
            (_, true, "dev-dependencies") => "target dev",
            (_, true, _) => "target build",
            _ => scope,
        };
        for (alias, spec) in deps.as_object()? {
            let name = match spec {
                Value::String(s) if !s.is_empty() => alias,
                Value::Object(fields) if !fields.is_empty() => match fields.get("package") {
                    Some(name) => name.as_str()?,
                    None => alias,
                },
                _ => return None,
            };
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
            {
                return None;
            }
            let private = serde_json::to_string(&(target, alias, spec)).ok()?;
            entries
                .entry((name.into(), label))
                .or_default()
                .push(private);
        }
    }
    Some(())
}

pub(super) fn cargo(source: &str) -> Option<Declarations> {
    let root: Value = toml::from_str(source).ok()?;
    let mut entries = Entries::new();
    cargo_table(&mut entries, &root, None, false)?;
    if let Some(workspace) = root.get("workspace") {
        workspace.as_object()?;
        cargo_table(&mut entries, workspace, None, true)?;
    }
    if let Some(targets) = root.get("target") {
        for (target, table) in targets.as_object()? {
            table.as_object()?;
            cargo_table(&mut entries, table, Some(target), false)?;
        }
    }
    Some(declarations(entries))
}

fn requirements(
    entries: &mut Entries,
    list: &Value,
    scope: &'static str,
    group: &str,
) -> Option<()> {
    for row in list.as_array()? {
        let text = row.as_str()?;
        if text.contains(['\n', '\r', '#']) {
            return None;
        }
        let mut parsed = pip::declarations(text)?;
        let (name, fields) = parsed.pop_first()?;
        entries
            .entry((name, scope))
            .or_default()
            .push(serde_json::to_string(&(group, fields.get("pip")?)).ok()?);
    }
    Some(())
}

pub(super) fn python(source: &str) -> Option<Declarations> {
    let root: Value = toml::from_str(source).ok()?;
    let mut entries = Entries::new();
    if root.pointer("/tool/poetry/dependencies").is_some()
        || root.pointer("/tool/poetry/group").is_some()
    {
        return None;
    }
    if let Some(project) = root.get("project") {
        project.as_object()?;
        if let Some(dynamic) = project.get("dynamic") {
            for field in dynamic.as_array()? {
                if matches!(field.as_str()?, "dependencies" | "optional-dependencies") {
                    return None;
                }
            }
        }
        if let Some(list) = project.get("dependencies") {
            requirements(&mut entries, list, "project", "")?;
        }
        if let Some(groups) = project.get("optional-dependencies") {
            for (key, list) in groups.as_object()? {
                requirements(&mut entries, list, "optional", key)?;
            }
        }
    }
    if let Some(list) = root.pointer("/build-system/requires") {
        requirements(&mut entries, list, "build", "")?;
    }
    if let Some(groups) = root.get("dependency-groups") {
        for (key, list) in groups.as_object()? {
            requirements(&mut entries, list, "group", key)?;
        }
    }
    Some(declarations(entries))
}

#[cfg(test)]
mod tests {
    use super::super::compare;
    #[test]
    fn cargo_alias_target_and_workspace_stay_private() {
        let path = "nested/Cargo.toml";
        let before = "[dependencies]\napp='1'\n";
        let after = r#"[dependencies]
app='2'
web={package="server",git="https://private.invalid"}
[workspace.dependencies]
shared = "1"
[target.'cfg(unix)'.build-dependencies]
native = { path = "/private" }
"#;
        assert_eq!(
            compare(path, Some(before), path, Some(after)),
            vec![
                ('+', "native (target build)".into()),
                ('+', "server (dependencies)".into()),
                ('+', "shared (workspace)".into()),
                ('~', "app (dependencies)".into())
            ]
        );
        assert_eq!(
            compare(path, None, path, Some("[dependencies]\na=3"))[0].0,
            '?'
        );
    }
    #[test]
    fn python_groups_move_and_unsupported_inputs_are_unknown() {
        let path = "pyproject.toml";
        let old = "[project]\ndependencies=['Some_Lib>=1']";
        let new="[project.optional-dependencies]\ndev=['some-lib>=1']\n[build-system]\nrequires=['setuptools']";
        assert_eq!(
            compare(path, Some(old), path, Some(new)),
            vec![
                ('+', "setuptools (build)".into()),
                ('~', "some-lib (optional)".into())
            ]
        );
        for bad in [
            "[project]\ndynamic=['dependencies']",
            "[project]\ndependencies=['x @ https://private.invalid']",
            "[project",
            "[dependency-groups]\na=[{include-group='b'}]",
        ] {
            assert_eq!(
                compare(path, Some(old), path, Some(bad)),
                vec![('?', "Cannot compare direct package declarations".into())]
            );
        }
    }
}
