//! Paths are grouped by a shared literal URL. A handler needs a unique
//! declaration in its registering file before any downstream call is followed.
use super::{Catalog, Index, Kind};
use repowalk_core::discover::{Inventory, Signal};
use std::collections::{HashSet, VecDeque};

const MAX_STEPS: usize = 160;
#[derive(Debug)]
pub struct Step {
    pub file: usize,
    pub line: usize,
    pub role: &'static str,
    pub detail: String,
    pub depth: usize,
    /// Only resolved calls can be compared with an imported trace.
    pub edge: Option<usize>,
    pub branches: Option<repowalk_core::discover::Branches>,
}

#[derive(Default)]
pub struct Journey {
    pub path: String,
    pub steps: Vec<Step>,
    pub routes: usize,
    pub requests: usize,
    pub limited: bool,
}

fn enclosing(c: &Catalog, idx: &Index, site: &Signal) -> Option<usize> {
    let file = *c.ids.get(&idx.files[site.file].path)?;
    c.nodes[file]
        .children
        .iter()
        .copied()
        .filter(|&id| {
            let Kind::Symbol(i) = c.nodes[id].kind else {
                return false;
            };
            (idx.symbols[i].start_line..=idx.symbols[i].end_line).contains(&site.line)
        })
        .min_by_key(|&id| c.nodes[id].lines)
}

fn method(signal: &str) -> Option<&'static str> {
    let (label, _) = signal.split_once("  ")?;
    match label.rsplit(['.', ' ']).next()? {
        "get" | "GET" => Some("GET"),
        "post" | "POST" => Some("POST"),
        "put" | "PUT" => Some("PUT"),
        "patch" | "PATCH" => Some("PATCH"),
        "delete" | "DELETE" => Some("DELETE"),
        "head" | "HEAD" => Some("HEAD"),
        "options" | "OPTIONS" => Some("OPTIONS"),
        _ => None,
    }
}

fn route_detail(name: &str, requests: &[Option<&str>]) -> String {
    if requests.is_empty() {
        return name.to_owned();
    }
    let Some(verb) = method(name) else {
        return format!("{name} · route method unknown");
    };
    let known = requests.iter().flatten().count();
    let same = requests.iter().filter(|m| **m == Some(verb)).count();
    let different = known - same;
    let unknown = requests.len() - known;
    format!("{name} · request methods · {same} same, {different} different, {unknown} unknown")
}

impl Journey {
    pub fn build(name: &str, c: &Catalog, idx: &Index, inventory: &Inventory) -> Self {
        let path = name.split_once("  ").map_or(name, |(_, path)| path);
        let mut result = Self {
            path: path.to_owned(),
            ..Default::default()
        };
        let mut methods = Vec::new();
        let matching = |s: &&Signal| s.name.split_once("  ").is_some_and(|(_, url)| url == path);
        for site in inventory
            .signals
            .iter()
            .filter(matching)
            .filter(|s| s.kind == "Request")
        {
            result.requests += 1;
            methods.push(method(&site.name));
            if result.full() {
                break;
            }
            let owner = enclosing(c, idx, site);
            let caller = owner.map_or("module", |id| &c.nodes[id].label);
            if let Some(id) = owner {
                let file = c.file(id);
                let unique = c.nodes[file]
                    .children
                    .iter()
                    .filter(|&&kid| c.nodes[kid].label == caller)
                    .count()
                    == 1;
                let offset = inventory.signals.partition_point(|s| s.file < site.file);
                for trigger in inventory.signals[offset..]
                    .iter()
                    .take_while(|s| s.file == site.file)
                {
                    if result.full() {
                        break;
                    }
                    if trigger.kind == "Trigger"
                        && trigger
                            .name
                            .split_once("  ")
                            .is_some_and(|(_, name)| name == caller)
                    {
                        if unique {
                            result.at(trigger, "UI event", trigger.name.clone(), 0);
                        } else {
                            result.at(
                                trigger,
                                "Gap",
                                format!("Multiple definitions of {caller}"),
                                0,
                            );
                        }
                    }
                }
            }
            result.at(site, "Request", format!("{caller} · {}", site.name), 0);
        }
        for site in inventory
            .signals
            .iter()
            .filter(matching)
            .filter(|s| s.kind == "Route")
        {
            if result.full() {
                break;
            }
            result.routes += 1;
            result.at(site, "Route", route_detail(&site.name, &methods), 0);
            let file = c.ids[&idx.files[site.file].path];
            if site.callbacks.is_empty() {
                result.at(site, "Gap", "No named callback recovered".into(), 1);
            }
            for (i, callback) in site.callbacks.iter().enumerate() {
                if result.full() {
                    break;
                }
                let role = if i + 1 == site.callbacks.len() {
                    "Handler"
                } else {
                    "Middleware?"
                };
                let mut definitions = c.nodes[file]
                    .children
                    .iter()
                    .copied()
                    .filter(|&id| c.nodes[id].label == *callback);
                let Some(id) = definitions.next().filter(|_| definitions.next().is_none()) else {
                    let label = if callback.is_empty() {
                        "dynamic callback"
                    } else {
                        callback
                    };
                    result.at(
                        site,
                        "Gap",
                        format!("{role} · {label} · no unique local definition"),
                        1,
                    );
                    continue;
                };
                let Kind::Symbol(i) = c.nodes[id].kind else {
                    continue;
                };
                result.steps.push(Step {
                    file: site.file,
                    line: idx.symbols[i].start_line,
                    role,
                    detail: callback.clone(),
                    depth: 1,
                    branches: None,
                    edge: None,
                });
                result.downstream(id, c, idx, inventory);
            }
        }
        result
    }

    fn full(&mut self) -> bool {
        let full = self.steps.len() >= MAX_STEPS;
        self.limited |= full;
        full
    }
    fn at(&mut self, site: &Signal, role: &'static str, detail: String, depth: usize) {
        if !self.full() {
            self.steps.push(Step {
                file: site.file,
                line: site.line,
                role,
                detail,
                depth,
                branches: site.branches,
                edge: None,
            });
        }
    }
    fn downstream(&mut self, start: usize, c: &Catalog, idx: &Index, inventory: &Inventory) {
        let mut seen = HashSet::from([start]);
        let mut todo = VecDeque::from([(start, 2)]);
        while let Some((id, depth)) = todo.pop_front() {
            if self.full() {
                break;
            }
            let Kind::File(file) = c.nodes[c.file(id)].kind else {
                continue;
            };
            let offset = inventory.signals.partition_point(|s| s.file < file);
            let begin = self.steps.len();
            let controls = &inventory.controls;
            let first = controls.partition_point(|s| s.file < file);
            for site in controls[first..].iter().take_while(|s| s.file == file) {
                if self.full() {
                    break;
                }
                if enclosing(c, idx, site) == Some(id) {
                    let owner = &c.nodes[id].label;
                    let detail = format!("{owner} · {} · possible source path", site.name);
                    self.at(site, site.kind, detail, depth);
                }
            }
            for site in inventory.signals[offset..]
                .iter()
                .take_while(|s| s.file == file)
            {
                if self.full() {
                    break;
                }
                if matches!(
                    site.kind,
                    "Storage" | "Query" | "Environment" | "Flag" | "Config"
                ) && enclosing(c, idx, site) == Some(id)
                {
                    self.at(
                        site,
                        site.kind,
                        format!("{} · {}", c.nodes[id].label, site.name),
                        depth,
                    );
                }
            }
            for (i, target) in c.calls_from(idx, id) {
                if self.full() {
                    break;
                }
                let e = &idx.edges[i];
                let raw = idx
                    .call_sites
                    .get(i)
                    .filter(|s| s.line == e.line && s.file == idx.files[file].path)
                    .map_or(&e.callee, |s| &s.callee);
                let detail = format!("{} calls {} · {:?}", c.nodes[id].label, raw, e.confidence);
                self.steps.push(Step {
                    file,
                    line: e.line,
                    role: if target.is_some() { "Call" } else { "Gap" },
                    detail,
                    depth,
                    branches: None,
                    edge: target.map(|_| i),
                });
                if let Some(next) = target.filter(|n| seen.insert(*n)) {
                    if depth < 5 {
                        todo.push_back((next, depth + 1));
                    } else {
                        self.limited = true;
                    }
                }
            }
            self.steps[begin..].sort_by_key(|s| s.line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compares_explicit_methods_without_assuming_fetch_or_dispatch() {
        let methods = [
            method("axios.patch  /buy"),
            method("axios.get  /buy"),
            method("fetch  /buy"),
        ];
        let detail = route_detail("http.HandleFunc PATCH  /buy", &methods);
        assert!(detail.ends_with("1 same, 1 different, 1 unknown"));
        let other = route_detail("router.post  /buy", &methods);
        assert!(other.ends_with("0 same, 2 different, 1 unknown"));
        assert!(route_detail("path  /buy", &methods).ends_with("route method unknown"));
        assert_eq!(route_detail("app.post  /buy", &[]), "app.post  /buy");
    }

    #[test]
    fn django_view_is_the_handler_even_with_named_route_metadata() {
        let root = std::env::temp_dir().join(format!("repowalk-django-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let urls = "from django.urls import path\ndef pay(request):\n    return 1\n\
                    urlpatterns = [path('buy/', pay, name='checkout'), path('buy/', views.pay)]";
        std::fs::write(root.join("urls.py"), urls).unwrap();
        std::fs::write(root.join("client.js"), "fetch('/buy/');").unwrap();
        let idx = repowalk_core::pipeline::build_index(&root, &|_| {}).unwrap();
        let c = Catalog::build(&idx);
        let inv = repowalk_core::discover::scan(&root, &idx, || false).unwrap();
        let j = Journey::build("fetch  /buy/", &c, &idx, &inv);
        assert_eq!((j.routes, j.requests), (2, 1));
        let handlers: Vec<_> = j.steps.iter().filter(|s| s.role == "Handler").collect();
        assert_eq!(handlers.len(), 1);
        assert_eq!(handlers[0].line, 2);
        assert!(j.steps.iter().any(|s| s.role == "Gap"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn request_to_storage_retains_routes_and_stops_at_unresolved_callbacks() {
        let root = std::env::temp_dir().join(format!("repowalk-journey-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("api.py"),"@app.post('/buy')\ndef pay():\n    save()\n\ndef save():\n    db.table('orders')\n    if invalid:\n        raise ValueError('private')\n    pay()\n").unwrap();
        std::fs::write(root.join("client.ts"),"button.addEventListener('click',buy);\nfunction buy(){ fetch('/buy'); axios.patch('/buy'); }\nrouter.post('/buy', missing); router.get('/other',skip);").unwrap();
        let idx = repowalk_core::pipeline::build_index(&root, &|_| {}).unwrap();
        let c = Catalog::build(&idx);
        let inv = repowalk_core::discover::scan(&root, &idx, || false).unwrap();
        let j = Journey::build("fetch  /buy", &c, &idx, &inv);
        assert_eq!(j.path, "/buy");
        assert_eq!(j.steps[0].role, "UI event");
        assert_eq!((j.routes, j.requests), (2, 2));
        let route = j.steps.iter().find(|s| s.role == "Route").unwrap();
        assert!(route.detail.ends_with("0 same, 1 different, 1 unknown"));
        assert!(j.steps.iter().any(|s| s.role == "Storage" && s.line == 6));
        assert!(j
            .steps
            .iter()
            .any(|s| s.role == "Gap" && s.detail.contains("missing")));
        assert!(j.steps.iter().any(|s| s.role == "Decision" && s.line == 7));
        assert!(j.steps.iter().any(|s| s.role == "Exception" && s.line == 8));
        let call = j
            .steps
            .iter()
            .find(|s| s.role == "Call" && s.line == 3)
            .unwrap();
        let edge = call.edge.unwrap();
        assert!(c.resolved(edge));
        assert_eq!(idx.edges[edge].line, 3);
        assert!(j
            .steps
            .iter()
            .filter(|s| s.role != "Call")
            .all(|s| s.edge.is_none()));
        assert!(!j.limited);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
