//! Feature candidates group paths, never assert that two services are connected.
use crate::discover::Inventory;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub path: String,
    pub signals: Vec<usize>,
    pub suggested: String,
}

pub fn candidates(inv: &Inventory) -> Vec<Endpoint> {
    let mut by_path = BTreeMap::<&str, Vec<usize>>::new();
    for (i, signal) in inv.signals.iter().enumerate() {
        if matches!(signal.kind, "Route" | "Request") {
            if let Some((_, path)) = signal.name.split_once("  ") {
                by_path.entry(path).or_default().push(i);
            }
        }
    }
    by_path
        .into_iter()
        .map(|(path, signals)| {
            let suggested = path
                .split('/')
                .find(|part| {
                    !part.is_empty()
                        && *part != "api"
                        && !part.starts_with([':', '{'])
                        && !part
                            .strip_prefix('v')
                            .is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
                })
                .unwrap_or("Root")
                .replace(['-', '_'], " ");
            Endpoint {
                path: path.into(),
                suggested,
                signals,
            }
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::Signal;
    #[test]
    fn keep_multiple_methods_and_dynamic_paths_separate() {
        let signal = |kind, name: &str| Signal {
            kind,
            name: name.into(),
            file: 0,
            line: 1,
            branches: None,
            callbacks: vec![],
        };
        let inv = Inventory {
            signals: vec![
                signal("Route", "app.post  /api/v2/order-history"),
                signal("Request", "fetch  /api/v2/order-history"),
                signal("Route", "app.get  /api/v2/order-history/:id"),
                signal("Route", "app.get  /api/v2/order-history"),
                signal("Config", "ignored"),
            ],
            ..Default::default()
        };
        let c = candidates(&inv);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].signals, vec![0, 1, 3]);
        assert_eq!(c[1].suggested, "order history");
    }
}
