//! Optional on-demand discovery. Keep only names and positions from source,
//! never literal defaults, SQL payloads, request bodies or environment values.
use crate::{model::Index, syntax};
use std::{io::Read, path::Path};
use tree_sitter::Node;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signal {
    pub kind: &'static str,
    pub name: String,
    pub file: usize,
    pub line: usize,
    pub callbacks: Vec<String>,
    pub branches: Option<Branches>,
}

/// Inclusive source lines of explicit arms. Keep rows shared by two arms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Branches {
    pub yes: (usize, usize),
    pub no: Option<(usize, usize)>,
}
impl Branches {
    fn from_node(node: Node) -> Option<Self> {
        let rows = |n: Node| (n.start_position().row + 1, n.end_position().row + 1);
        let yes = rows(node.child_by_field_name("consequence")?);
        let no = node.child_by_field_name("alternative").map(rows);
        Some(Self { yes, no })
    }
    pub fn excludes(self, line: usize, assume: bool) -> bool {
        let inside = |(a, b)| (a..=b).contains(&line);
        let yes = inside(self.yes);
        let no = self.no.is_some_and(inside);
        if assume {
            no && !yes
        } else {
            yes && !no
        }
    }
}

#[derive(Default)]
pub struct Inventory {
    pub signals: Vec<Signal>,
    /// Separate budget so control sites cannot displace route discovery.
    pub controls: Vec<Signal>,
    pub scanned: usize,
    pub skipped: usize,
    pub truncated: bool,
}

fn literal(text: &str) -> Option<&str> {
    let q = text.chars().next()?;
    if !matches!(q, '\'' | '"' | '`') {
        return None;
    }
    text.strip_prefix(q)?.strip_suffix(q)
}

fn name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 96
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
}

fn event_target<'a>(node: Node<'_>, src: &'a str) -> Option<&'a str> {
    let id = match node.kind() {
        "identifier" => node,
        "arrow_function" => {
            let body = node.child_by_field_name("body")?;
            if body.kind() != "call_expression" {
                return None;
            }
            body.child_by_field_name("function")?
        }
        _ => return None,
    };
    let value = src.get(id.byte_range())?;
    (id.kind() == "identifier" && name(value)).then_some(value)
}

fn query(function: &str) -> Option<String> {
    let mut parts = function.split('.');
    let (a, b, op) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || !name(a) || !name(b) {
        return None;
    }
    match (a, b, op) {
        (
            _,
            "objects",
            "get" | "all" | "filter" | "create" | "update" | "delete" | "get_or_create",
        )
        | (
            "prisma",
            _,
            "findUnique" | "findFirst" | "findMany" | "create" | "update" | "delete" | "upsert"
            | "count",
        ) => Some(function.into()),
        _ => None,
    }
}

fn route_path(value: &str) -> bool {
    value.starts_with('/')
        && !value.starts_with("//")
        && value.len() <= 160
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_/.:{}".contains(&c))
}

fn django_pattern(call: Node, src: &str) -> bool {
    let Some(list) = call.parent() else {
        return false;
    };
    if !matches!(list.kind(), "list" | "tuple") {
        return false;
    }
    let Some(assignment) = list.parent().filter(|a| a.kind() == "assignment") else {
        return false;
    };
    assignment
        .child_by_field_name("left")
        .and_then(|n| src.get(n.byte_range()))
        == Some("urlpatterns")
}

fn signal(n: Node<'_>, src: &str, lang: &str, in_test: bool) -> Option<(&'static str, String)> {
    let text = |n: Node<'_>| src.get(n.byte_range());
    let (func, value) = match n.kind() {
        "jsx_attribute" => {
            let event = text(n.named_child(0)?)?;
            if !matches!(event, "onClick" | "onSubmit" | "onChange" | "onDrop") {
                return None;
            }
            let target = event_target(n.named_child(1)?.named_child(0)?, src)?;
            return Some(("Trigger", format!("{event}  {target}")));
        }
        "class_definition" => {
            let bases = n.child_by_field_name("superclasses")?;
            let mut cursor = bases.walk();
            if bases.named_children(&mut cursor).any(|b| {
                matches!(
                    text(b),
                    Some("models.Model" | "db.Model" | "DeclarativeBase")
                )
            }) {
                let key = text(n.child_by_field_name("name")?)?;
                return name(key).then(|| ("Model", key.into()));
            }
            return None;
        }
        "assignment" if n.child_by_field_name("left").and_then(text) == Some("__tablename__") => {
            let table = literal(text(n.child_by_field_name("right")?)?)?;
            return name(table).then(|| ("Storage", table.into()));
        }
        "member_expression"
            if n.child_by_field_name("object").and_then(text) == Some("process.env") =>
        {
            let key = text(n.child_by_field_name("property")?)?;
            return name(key).then(|| ("Environment", key.to_owned()));
        }
        "subscript" if n.child_by_field_name("value").and_then(text) == Some("os.environ") => (
            "os.getenv",
            literal(text(n.child_by_field_name("subscript")?)?)?,
        ),
        "call" | "call_expression" => {
            let func = text(n.child_by_field_name("function")?)?;
            if let Some(query) = query(func) {
                return Some(("Query", query));
            }
            let args = n.child_by_field_name("arguments")?;
            let arg = args.named_child(0)?;
            if func.ends_with(".addEventListener") {
                let event = literal(text(arg)?)?;
                if !matches!(event, "click" | "submit" | "change" | "drop") {
                    return None;
                }
                let target = event_target(args.named_child(1)?, src)?;
                return Some(("Trigger", format!("{event}  {target}")));
            }
            if matches!(func, "session.query" | "db.session.query") && arg.kind() == "identifier" {
                let model = text(arg)?;
                return name(model).then(|| ("Query", format!("{model} · {func}")));
            }
            (func, literal(text(arg)?)?)
        }
        _ => return None,
    };
    if lang == "python" && func == "path" && django_pattern(n, src) {
        let path = format!("/{value}");
        return route_path(&path).then(|| ("Route", format!("path  {path}")));
    }
    if lang == "go" && func == "http.HandleFunc" {
        if let Some((method, path)) = value.split_once(' ') {
            let known = matches!(
                method,
                "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS"
            );
            return (known && route_path(path))
                .then(|| ("Route", format!("{func} {method}  {path}")));
        }
    }
    if in_test
        && lang == "python"
        && func.rsplit_once('.').is_some_and(|(obj, verb)| {
            matches!(obj, "client" | "self.client" | "test_client")
                && matches!(
                    verb,
                    "get" | "post" | "put" | "patch" | "delete" | "head" | "options"
                )
        })
    {
        return route_path(value).then(|| ("Test request", format!("{func}  {value}")));
    }
    let kind = match func {
        "os.getenv" | "os.environ.get" | "os.Getenv" | "os.LookupEnv" | "env::var"
        | "std::env::var" => "Environment",
        "config.get" | "settings.get" | "viper.GetString" => "Config",
        "flags.enabled" | "flags.isEnabled" | "isFeatureEnabled" => "Flag",
        "db.table" | "db.collection" | "db.Table" | "Table" => "Storage",
        "fetch" | "axios.get" | "axios.post" | "axios.put" | "axios.patch" | "axios.delete"
        | "axios.head" | "axios.options" => "Request",
        _ => {
            let (obj, method) = func.split_once('.')?;
            if !matches!(obj, "app" | "router" | "api" | "server" | "http")
                || !matches!(
                    method,
                    "get"
                        | "put"
                        | "patch"
                        | "post"
                        | "delete"
                        | "head"
                        | "options"
                        | "route"
                        | "HandleFunc"
                )
            {
                return None;
            }
            "Route"
        }
    };
    if matches!(kind, "Request" | "Route") {
        if route_path(value) {
            let kind = if kind == "Request" && in_test {
                "Test request"
            } else {
                kind
            };
            return Some((kind, format!("{func}  {value}")));
        }
        return None;
    }
    name(value).then(|| (kind, value.to_owned()))
}

// Use syntax and retain only identifiers. Anonymous and dynamic callback
// expressions remain explicit gaps instead of exposing their source.
fn callbacks(node: Node<'_>, src: &str) -> Vec<String> {
    let ident = |n: Node<'_>| {
        if n.kind() != "identifier" {
            return None;
        }
        src.get(n.byte_range())
            .filter(|s| s.len() <= 128)
            .map(str::to_owned)
    };
    if let Some(parent) = node.parent().filter(|p| p.kind() == "decorator") {
        return parent
            .parent()
            .and_then(|p| p.child_by_field_name("definition"))
            .and_then(|n| n.child_by_field_name("name"))
            .and_then(ident)
            .into_iter()
            .collect();
    }
    let Some(args) = node.child_by_field_name("arguments") else {
        return vec![];
    };
    let django = node.kind() == "call" && django_pattern(node, src);
    let mut cursor = args.walk();
    args.named_children(&mut cursor)
        .filter(|n| !n.is_extra())
        .skip(1)
        .take(if django { 1 } else { 32 })
        .map(|n| ident(n).unwrap_or_default())
        .collect()
}

pub(crate) const CAP: usize = 50_000;
pub(crate) fn collect(
    file: usize,
    path: &str,
    lang: &str,
    src: &str,
    out: &mut Vec<Signal>,
) -> bool {
    collect_sites(file, path, lang, src, out, None)
}

// Restrict status evidence to literal codes in known response positions.
// A success code in source does not establish that a request completed.
fn response(n: Node, src: &str) -> Option<(&'static str, &'static str)> {
    let text = |node: Node| src.get(node.byte_range());
    let function = n.child_by_field_name("function").and_then(text)?;
    let args = n.child_by_field_name("arguments")?;
    let number = match function {
        "res.status" | "response.status" | "res.sendStatus" | "res.writeHead" => {
            args.named_child(0)?
        }
        "http.Error" => args.named_child(2)?,
        "Response" | "JSONResponse" | "JsonResponse" | "HttpResponse" | "HTTPException" => {
            let mut cursor = args.walk();
            let arg = args.named_children(&mut cursor).find(|a| {
                a.kind() == "keyword_argument"
                    && matches!(
                        a.child_by_field_name("name").and_then(text),
                        Some("status" | "status_code")
                    )
            })?;
            arg.child_by_field_name("value")?
        }
        _ => return None,
    };
    match text(number)?.parse::<u16>().ok()? {
        200..=299 => Some(("Success response", "HTTP 2xx")),
        400..=499 => Some(("Error response", "HTTP 4xx")),
        500..=599 => Some(("Error response", "HTTP 5xx")),
        _ => None,
    }
}

struct Mount<'a> {
    parent: &'a str,
    child: &'a str,
    prefix: &'a str,
    line: usize,
}

// Match literal, same-file mounts. Keep the unprefixed registration
// as separate evidence because imports and runtime scopes may differ.
fn mount<'a>(n: Node, src: &'a str, lang: &str) -> Option<Mount<'a>> {
    if !matches!(n.kind(), "call" | "call_expression") || n.has_error() {
        return None;
    }
    let text = |v: Node| src.get(v.byte_range());
    let func = text(n.child_by_field_name("function")?)?;
    let args = n.child_by_field_name("arguments")?;
    let (parent, method) = func.split_once('.')?;
    if !matches!(parent, "app" | "server" | "router" | "api") {
        return None;
    }
    let (router, value) = match (lang, method) {
        ("javascript" | "typescript", "use") if args.named_child_count() == 2 => {
            (args.named_child(1)?, args.named_child(0)?)
        }
        ("python", "include_router") if parent != "server" => {
            let mut walk = args.walk();
            let prefix = args.named_children(&mut walk).find(|arg| {
                arg.kind() == "keyword_argument"
                    && arg.child_by_field_name("name").and_then(text) == Some("prefix")
            })?;
            (args.named_child(0)?, prefix.child_by_field_name("value")?)
        }
        _ => return None,
    };
    let prefix = literal(text(value)?)?.trim_end_matches('/');
    let object = text(router)?;
    if object == parent || !matches!(object, "router" | "api") || !route_path(prefix) {
        return None;
    }
    Some(Mount {
        parent,
        child: object,
        prefix,
        line: n.start_position().row + 1,
    })
}

fn add_mounts(out: &mut Vec<Signal>, start: usize, mounts: &[Mount<'_>]) {
    if mounts.is_empty() {
        return;
    }
    // Only router and api can be intermediate nodes. Rooted paths therefore
    // need at most two edges, independent of source order and cycles.
    for i in start..out.len() {
        if out[i].kind != "Route" {
            continue;
        }
        let original = out[i].clone();
        let Some((label, path)) = original.name.split_once("  ") else {
            continue;
        };
        let Some((receiver, _)) = label.split_once('.') else {
            continue;
        };
        let mut emit = |full: String, lines: String| {
            if out.len() < CAP && route_path(&full) {
                let mut alias = original.clone();
                alias.name = format!("Possible mount {lines} · {label}  {full}");
                out.push(alias);
            }
        };
        for site in mounts.iter().filter(|m| m.child == receiver) {
            if matches!(site.parent, "app" | "server") {
                emit(format!("{}{path}", site.prefix), format!("L{}", site.line));
            } else {
                for root in mounts
                    .iter()
                    .filter(|m| m.child == site.parent && matches!(m.parent, "app" | "server"))
                {
                    emit(
                        format!("{}{}{path}", root.prefix, site.prefix),
                        format!("L{} → L{}", root.line, site.line),
                    );
                }
            }
        }
        if out.len() >= CAP {
            return;
        }
    }
}

fn collect_sites(
    file: usize,
    path: &str,
    lang: &str,
    src: &str,
    out: &mut Vec<Signal>,
    mut controls: Option<&mut Vec<Signal>>,
) -> bool {
    let tree = match lang {
        "python" => syntax::parse_python(src),
        "javascript" | "typescript" => syntax::parse_script(syntax::script_kind(path), src),
        "rust" => syntax::parse_rust(src),
        "go" => syntax::parse_go(src),
        _ => None,
    };
    let Some(tree) = tree else {
        return false;
    };
    let in_test = crate::walk::test_path(path);
    let start = out.len();
    let mut mounts = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let n = cursor.node();
        if mounts.len() < 32 {
            if let Some(site) = mount(n, src, lang) {
                mounts.push(site);
            }
        }
        if let Some(sites) = controls.as_deref_mut().filter(|s| s.len() < CAP) {
            let control = match n.kind() {
                "if_statement" | "if_expression" | "elif_clause" => Some(("Decision", "if")),
                "call_expression" | "call" => response(n, src),
                "catch_clause" | "except_clause" => Some(("Handler boundary", "catch or except")),
                "throw_statement" => Some(("Exception", "throw")),
                "raise_statement" => Some(("Exception", "raise")),
                _ => None,
            };
            if let Some((kind, label)) = control.filter(|_| !n.has_error()) {
                sites.push(Signal {
                    kind,
                    name: label.into(),
                    file,
                    line: n.start_position().row + 1,
                    callbacks: Vec::new(),
                    branches: Branches::from_node(n),
                });
            }
        }
        if let Some((kind, name)) = signal(n, src, lang, in_test) {
            out.push(Signal {
                file,
                line: n.start_position().row + 1,
                kind,
                branches: None,
                callbacks: if kind == "Route" {
                    callbacks(n, src)
                } else {
                    vec![]
                },
                name,
            });
            if out.len() >= CAP {
                return true;
            }
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                add_mounts(out, start, &mounts);
                return true;
            }
        }
    }
}

/// Explicit rescan of supported files on disk. Skip symlinks, oversize files
/// and paths that no longer point inside the same checkout.
pub fn scan(root: &Path, idx: &Index, cancelled: impl Fn() -> bool) -> std::io::Result<Inventory> {
    let root = root.canonicalize()?;
    let mut result = Inventory::default();
    for (i, file) in idx.files.iter().enumerate() {
        if cancelled() || result.signals.len() >= CAP {
            result.truncated = true;
            break;
        }
        if !matches!(
            file.lang.as_str(),
            "python" | "javascript" | "typescript" | "rust" | "go"
        ) {
            continue;
        }
        let read = || -> Option<String> {
            let path = root.join(&file.path);
            if !path.symlink_metadata().ok()?.is_file() {
                return None;
            }
            let path = path.canonicalize().ok()?;
            if !path.starts_with(&root) {
                return None;
            }
            let mut src = String::new();
            std::fs::File::open(path)
                .ok()?
                .take(2_097_153)
                .read_to_string(&mut src)
                .ok()?;
            (src.len() <= 2_097_152).then_some(src)
        };
        if read().is_some_and(|src| {
            if result.controls.len() >= CAP {
                return collect(i, &file.path, &file.lang, &src, &mut result.signals);
            }
            collect_sites(
                i,
                &file.path,
                &file.lang,
                &src,
                &mut result.signals,
                Some(&mut result.controls),
            )
        }) {
            result.scanned += 1;
        } else {
            result.skipped += 1;
        }
    }
    result.truncated |= result.signals.len() >= CAP || result.controls.len() >= CAP;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_requests_do_not_become_application_traffic() {
        let mut inv = Inventory::default();
        for (i,(path,lang,src)) in [
            ("routes.py","python","@app.get('/pay')\ndef pay(): pass\n@app.post('/pay')\ndef save(): pass"),
            ("tests/test_pay.py","python","client.get('/pay')\nself.client.delete('/pay')\nclient.post('/pay?key=SECRET')\nclient.post(dynamic)"),
            ("pay.spec.ts","typescript","fetch('/pay'); axios.get('/pay');"),
            ("main.py","python","client.post('/pay')"),
        ].iter().enumerate(){
            assert!(collect(i,path,lang,src,&mut inv.signals));
        }
        let endpoints = crate::features::candidates(&inv);
        assert_eq!(endpoints.len(), 1);
        let e = &endpoints[0];
        assert_eq!(e.signals.len(), 2);
        assert_eq!(e.test_requests.len(), 4);
        assert_eq!(e.unmatched_methods(&inv), ["POST"]);
        assert!(!format!("{:?}", inv.signals).contains("SECRET"));
    }

    #[test]
    fn nested_mounts_need_a_literal_root_and_preserve_both_sites() {
        for (path, lang, src) in [
            (
                "a.ts",
                "typescript",
                "app.use('/v1',api);\napi.use('/x/',router);\nrouter.post('/pay',pay);",
            ),
            (
                "a.py",
                "python",
                "app.include_router(api,prefix='/v1')\napi.include_router(router,prefix='/x')\n@router.post('/pay')\ndef pay(): pass",
            ),
        ] {
            let mut signals = vec![];
            assert!(collect(0, path, lang, src, &mut signals));
            assert_eq!(signals.len(), 2, "{signals:?}");
            let alias = &signals[1];
            assert_eq!(alias.name, "Possible mount L1 → L2 · router.post  /v1/x/pay");
            assert_eq!(alias.callbacks, ["pay"]);
            assert_eq!(crate::features::method(&alias.name), Some("POST"));
        }
        let mut signals = vec![];
        let src = "api.use('/x',router); router.use('/y',api); router.use('/z',router);
                   app.use(dynamic,api); router.get('/pay',pay);";
        assert!(collect(0, "a.js", "javascript", src, &mut signals));
        assert_eq!(signals.len(), 1);
    }

    #[test]
    fn mount_paths_keep_original_handlers_and_refuse_dynamic_prefixes() {
        for (path,lang,src) in [
            ("a.ts","typescript","router.get('/pay',pay);\napp.use('/v1/',router); app.use(dynamic,router);"),
            ("a.py","python","@router.get('/pay')\ndef pay(): pass\napp.include_router(router, prefix='/v1')\napp.include_router(router,prefix=dynamic)")
        ]{
            let mut signals=vec![];
            assert!(collect(0,path,lang,src,&mut signals));
            assert_eq!(signals.len(),2,"{signals:?}");
            assert!(signals[0].name.ends_with("  /pay"));
            assert!(signals[1].name.ends_with("  /v1/pay"));
            assert_eq!(signals[1].callbacks,["pay"]);
        }
    }
    #[test]
    fn responses_require_literal_status_in_a_supported_position() {
        let mut controls = vec![];
        for (path, lang, src) in [
            (
                "app.ts",
                "typescript",
                "res.status(201); res.status(code); obj.status(404); res.sendStatus(503);",
            ),
            (
                "app.py",
                "python",
                "try:\n    Response(status=403)\nexcept Error:\n    pass",
            ),
        ] {
            assert!(collect_sites(
                0,
                path,
                lang,
                src,
                &mut vec![],
                Some(&mut controls)
            ));
        }
        assert_eq!(
            controls.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            ["HTTP 2xx", "HTTP 5xx", "HTTP 4xx", "catch or except"]
        );
    }
    #[test]
    fn branch_rows_exclude_only_the_opposite_arm() {
        let mut controls = vec![];
        assert!(collect_sites(
            0,
            "a.ts",
            "typescript",
            "if (ok) {\n go();\n} else {\n stop();\n}",
            &mut vec![],
            Some(&mut controls)
        ));
        let arms = controls[0].branches.unwrap();
        assert!(arms.excludes(2, false) && arms.excludes(4, true));
        assert!(!arms.excludes(3, true) && !arms.excludes(3, false));
        assert!(!arms.excludes(7, false));
    }
    #[test]
    fn control_sites_do_not_store_conditions_or_exception_messages() {
        let mut controls = Vec::new();
        let mut signals = Vec::new();
        let src = "if (secret) { throw new Error('private') }";
        assert!(collect_sites(
            0,
            "a.ts",
            "typescript",
            src,
            &mut signals,
            Some(&mut controls),
        ));
        assert!(signals.is_empty());
        assert_eq!(controls.len(), 2);
        assert_eq!(controls[0].name, "if");
        assert_eq!(controls[1].name, "throw");
    }

    #[test]
    fn urlpatterns_and_method_patterns_keep_only_literal_paths_and_handlers() {
        let mut out = vec![];
        let django = r#"from django.urls import path
other = [path("unrelated", ignore)]
urlpatterns = [
    path("buy/", pay, name="SECRET"),
    path("account/", views.account),
    path(dynamic, ignore),
    path("bad?token=SECRET", ignore),
]
"#;
        let go = r#"package api
func register() {
    http.HandleFunc("POST /buy/", Pay)
    http.HandleFunc("/status", Status)
    http.HandleFunc("GET host.invalid/private", Ignore)
    http.HandleFunc("GET /bad?token=SECRET", Ignore)
}
"#;
        assert!(collect(0, "urls.py", "python", django, &mut out));
        assert!(collect(1, "api.go", "go", go, &mut out));
        assert_eq!(out.len(), 4);
        assert_eq!(out[0].name, "path  /buy/");
        assert_eq!(out[0].callbacks, ["pay"]);
        assert_eq!(out[1].callbacks, [""]);
        assert_eq!(out[2].name, "http.HandleFunc POST  /buy/");
        assert_eq!(out[2].callbacks, ["Pay"]);
        assert_eq!(out[3].name, "http.HandleFunc  /status");
    }

    #[test]
    fn named_events_and_orm_operations_discard_arguments() {
        let mut out = vec![];
        assert!(collect(
            0,
            "shop.tsx",
            "typescript",
            r#"
            <button onClick={() => buy("SECRET")} onChange={dynamic.handler} />;
            form.addEventListener("submit",send);
            form.addEventListener("dynamic",send);
            prisma.order.findMany({where:{key:"SECRET"}});
            prisma[table].findMany({});
        "#,
            &mut out
        ));
        assert!(collect(
            1,
            "api.py",
            "python",
            r#"
class Order(models.Model):
    __tablename__ = 'orders'
Order.objects.filter(key="SECRET")
db.session.query(Order)
db.execute("select SECRET")
shadow.objects.unknown("SECRET")
"#,
            &mut out
        ));
        assert_eq!(
            out.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            [
                "onClick  buy",
                "submit  send",
                "prisma.order.findMany",
                "Order",
                "orders",
                "Order.objects.filter",
                "Order · db.session.query"
            ]
        );
    }

    #[test]
    fn adapters_keep_names_but_drop_defaults_dynamic_values_comments_and_queries() {
        let mut out = vec![];
        for (lang, src) in [
            (
                "python",
                r#"# os.getenv('BAD')
@app.post("/checkout")
def run():
    url=os.environ.get("DB_URL","SECRET")
    db.table('orders')
    os.getenv(dynamic)
    txt="app.get('/BAD')"
    os.environ['REGION']
"#,
            ),
            (
                "typescript",
                r#"router.get('/login', auth, handler); fetch('/checkout'); fetch('/login?token=SECRET'); const key=process.env.PORT; flags.enabled("beta");"#,
            ),
            (
                "go",
                r#"package main
func f(){os.Getenv("HOME")}"#,
            ),
            ("rust", r#"fn f(){std::env::var("API_KEY");}"#),
        ] {
            assert!(collect(0, "a.ts", lang, src, &mut out));
        }
        assert_eq!(
            out.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            vec![
                "app.post  /checkout",
                "DB_URL",
                "orders",
                "REGION",
                "router.get  /login",
                "fetch  /checkout",
                "PORT",
                "beta",
                "HOME",
                "API_KEY"
            ]
        );
        assert_eq!(out[0].line, 2);
        assert_eq!(out[0].callbacks, vec!["run"]);
        assert_eq!(out[4].callbacks, vec!["auth", "handler"]);
        assert!(out[5].callbacks.is_empty());
    }
}
