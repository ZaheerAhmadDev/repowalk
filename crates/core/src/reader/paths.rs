//! A structural path filter. Assumptions apply to conditions at a specific
//! source range. Unknown conditions are kept as alternatives.
use super::{Document, Report, Site};
use std::collections::BTreeMap;
#[derive(Default, Clone)]
pub struct Paths {
    pub conditions: BTreeMap<usize, Site>,
    pub steps: Vec<(Site, Vec<(usize, bool)>)>,
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Reach {
    Possible,
    Excluded,
    Conditional,
}
pub type Assumptions = BTreeMap<usize, bool>;
pub fn reach(guards: &[(usize, bool)], assume: &Assumptions) -> Reach {
    let mut result = Reach::Possible;
    for (offset, required) in guards {
        match assume.get(offset) {
            Some(v) if v != required => return Reach::Excluded,
            None => result = Reach::Conditional,
            _ => {}
        }
    }
    result
}
impl Document {
    pub fn paths(&self, report: &Report) -> Paths {
        let mut paths = Paths::default();
        for site in report.effects.iter().take(150) {
            let Some(n) = self.node(site.range.start) else {
                continue;
            };
            let mut guards = vec![];
            for guard in super::facts::guards(n) {
                let yes = match guard.label {
                    "True branch" => true,
                    "False branch" | "Must be false to continue" => false,
                    _ => continue,
                };
                guards.push((guard.range.start, yes));
                paths.conditions.insert(guard.range.start, guard);
            }
            paths.steps.push((site.clone(), guards));
        }
        paths
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn false_inner_guard_skips_only_nested_call() {
        let text = "fn go(){if changed {if cached {follow();} self.selected=id;}}";
        let d = Document::parse("go.rs", text);
        let p = d.paths(&d.report(text, text.find("follow").unwrap()));
        let assume = Assumptions::from([
            (text.find("changed").unwrap(), true),
            (text.find("cached").unwrap(), false),
        ]);
        let check = |label| {
            reach(
                &p.steps.iter().find(|(s, _)| s.label == label).unwrap().1,
                &assume,
            )
        };
        assert_eq!(check("Call"), Reach::Excluded);
        assert_eq!(check("Field or index write"), Reach::Possible);
    }
    #[test]
    fn conditional_return_and_else() {
        let src = "function run(x){ if (!x) return; if (a) yes(); else no(); }";
        let d = Document::parse("run.js", src);
        let p = d.paths(&d.report(src, src.find("yes").unwrap()));
        let calls: Vec<_> = p.steps.iter().filter(|(s, _)| s.label == "Call").collect();
        assert_eq!(reach(&calls[0].1, &Assumptions::new()), Reach::Conditional);
        let mut a = Assumptions::from([
            (src.find("(!x)").unwrap(), false),
            (src.find("(a)").unwrap(), true),
        ]);
        assert_eq!(reach(&calls[0].1, &a), Reach::Possible);
        assert_eq!(reach(&calls[1].1, &a), Reach::Excluded);
        a.insert(src.find("(!x)").unwrap(), true);
        assert_eq!(reach(&calls[0].1, &a), Reach::Excluded);
    }
}
