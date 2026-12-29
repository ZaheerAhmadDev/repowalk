//! A small, closed grammar. A question can only select a view or filter
//! evidence. The term never becomes a command, URL, or filesystem path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Intent {
    Search,
    Callers,
    Dependencies,
    Purpose,
    Impact,
    Origin,
    Journey,
    Tour,
    Today,
    Changes,
}

impl Intent {
    pub fn parse(input: &str) -> (Self, &str) {
        let text = input.trim().trim_end_matches('?').trim();
        let q = text.to_ascii_lowercase();
        match q.as_str() {
            "what should i read first" | "where should i start" | "start a tour" | "start tour" => {
                return (Self::Tour, "")
            }
            "what changed today" => return (Self::Today, ""),
            "what changed" | "show changes" => return (Self::Changes, ""),
            "how does authentication work" | "where is authentication" => {
                return (Self::Search, "auth")
            }
            _ => {}
        }
        for (prefix, suffix, intent) in [
            ("who calls ", "", Self::Callers),
            ("what calls ", "", Self::Callers),
            ("what uses ", "", Self::Callers),
            ("what does ", " call", Self::Dependencies),
            ("what does ", " use", Self::Dependencies),
            ("why does ", " exist", Self::Purpose),
            ("what does ", " do", Self::Purpose),
            ("what breaks if i remove ", "", Self::Impact),
            ("what if i remove ", "", Self::Impact),
            ("where does ", " come from", Self::Origin),
            ("what happens when i click ", "", Self::Journey),
            ("how does ", " work", Self::Journey),
            ("follow ", "", Self::Journey),
            ("where is ", "", Self::Search),
            ("find ", "", Self::Search),
        ] {
            if q.starts_with(prefix) && q.ends_with(suffix) && q.len() > prefix.len() + suffix.len()
            {
                let term = text[prefix.len()..text.len() - suffix.len()]
                    .trim()
                    .trim_matches('`');
                if !term.is_empty() {
                    return (intent, term);
                }
            }
        }
        (Self::Search, input.trim())
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Search=>"Exact names first, then prefix, substring, category and path.",
            Self::Impact=>"Choose a definition for its possible dependents and test paths.",
            Self::Callers=>"Choose a definition to see incoming calls and imports.",
            Self::Dependencies=>"Choose a definition to see outgoing calls and imports.",
            Self::Purpose=>"Inspect the definition, documentation and links. Design intent is unknown without further evidence.",
            Self::Origin=>"Choose a binding to trace its references back to the declaration.",
            Self::Journey=>"Select Follow for a possible route. Use Scan disk and find to refresh requests and handlers.",
            Self::Tour=>"Start the suggested reading order.",
            Self::Today=>"Show commits since local midnight.",
            Self::Changes=>"Open the local Git comparison.",
        }
    }

    pub fn matches(self, kind: &str, exact: bool) -> bool {
        match self {
            Self::Callers | Self::Dependencies | Self::Purpose | Self::Impact => {
                exact && matches!(kind, "Symbol" | "File" | "Possible test")
            }
            Self::Origin => exact && kind == "Value",
            Self::Journey => matches!(kind, "Route" | "Request" | "Symbol" | "File"),
            Self::Search => true,
            Self::Tour | Self::Today | Self::Changes => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Intent::*;
    #[test]
    fn grammar_preserves_targets_and_rejects_unknown_actions() {
        use super::Intent;
        for (question, intent, term) in [
            ("WHO calls `Price`?", Callers, "Price"),
            ("what does checkout call?", Dependencies, "checkout"),
            ("Why does send exist?", Purpose, "send"),
            ("What if I remove a.py?", Impact, "a.py"),
            ("Where does Δ come from?", Origin, "Δ"),
            ("What happens when I click checkout?", Journey, "checkout"),
            ("How does authentication work?", Search, "auth"),
            ("What changed today?", Today, ""),
            ("What changed?", Changes, ""),
            ("Where should I start?", Tour, ""),
            ("delete repo", Search, "delete repo"),
            ("what does do", Search, "what does do"),
        ] {
            assert_eq!(Intent::parse(question), (intent, term));
        }
        assert!(!Impact.matches("Call", true));
        assert!(!Purpose.matches("Symbol", false));
        assert!(Origin.matches("Value", true));
        assert!(!Origin.matches("Value", false));
    }
}
