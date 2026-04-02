pub mod grammar;

use grammar::{Grammar, ProductionRule};
use talktown_core::rng::SimRng;

/// The Productionist NLG engine.
/// Loads grammar specifications from JSON and generates text by
/// recursively expanding nonterminal symbols.
pub struct Productionist {
    pub grammar: Grammar,
}

impl Productionist {
    pub fn new(grammar: Grammar) -> Self {
        Self { grammar }
    }

    /// Load a Productionist from a JSON grammar file.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let grammar = Grammar::from_json(json)?;
        Ok(Self::new(grammar))
    }

    /// Generate text by expanding a top-level nonterminal symbol.
    pub fn generate(&self, symbol: &str, rng: &mut SimRng) -> Option<String> {
        self.expand(symbol, rng, 0)
    }

    fn expand(&self, symbol: &str, rng: &mut SimRng, depth: usize) -> Option<String> {
        if depth > 50 {
            return None; // Prevent infinite recursion
        }

        let rules = self.grammar.rules_for(symbol)?;
        if rules.is_empty() {
            return None;
        }

        // Select a rule probabilistically
        let rule = self.select_rule(rules, rng);

        // Expand the rule body
        let mut result = String::new();
        for token in &rule.body {
            if token.starts_with('[') && token.ends_with(']') {
                // Nonterminal reference
                let inner = &token[1..token.len() - 1];
                if let Some(expanded) = self.expand(inner, rng, depth + 1) {
                    result.push_str(&expanded);
                }
            } else {
                // Terminal text
                result.push_str(token);
            }
        }

        Some(result)
    }

    fn select_rule<'a>(&self, rules: &'a [ProductionRule], rng: &mut SimRng) -> &'a ProductionRule {
        if rules.len() == 1 {
            return &rules[0];
        }

        let total_weight: f64 = rules.iter().map(|r| r.weight).sum();
        let mut roll = rng.random() * total_weight;
        for rule in rules {
            roll -= rule.weight;
            if roll <= 0.0 {
                return rule;
            }
        }
        rules.last().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use grammar::Grammar;

    #[test]
    fn test_simple_grammar() {
        let mut grammar = Grammar::new();
        grammar.add_rule("greeting", vec!["Hello, world!".to_string()], 1.0);
        let prod = Productionist::new(grammar);
        let mut rng = SimRng::new(42);
        let result = prod.generate("greeting", &mut rng);
        assert_eq!(result, Some("Hello, world!".to_string()));
    }

    #[test]
    fn test_grammar_with_nonterminals() {
        let mut grammar = Grammar::new();
        grammar.add_rule("greeting", vec!["Hello, ".to_string(), "[name]".to_string(), "!".to_string()], 1.0);
        grammar.add_rule("name", vec!["Alice".to_string()], 1.0);
        let prod = Productionist::new(grammar);
        let mut rng = SimRng::new(42);
        let result = prod.generate("greeting", &mut rng);
        assert_eq!(result, Some("Hello, Alice!".to_string()));
    }

    #[test]
    fn test_weighted_selection() {
        let mut grammar = Grammar::new();
        grammar.add_rule("coin", vec!["heads".to_string()], 9.0);
        grammar.add_rule("coin", vec!["tails".to_string()], 1.0);
        let prod = Productionist::new(grammar);

        let mut heads = 0;
        for seed in 0..1000 {
            let mut rng = SimRng::new(seed);
            if prod.generate("coin", &mut rng) == Some("heads".to_string()) {
                heads += 1;
            }
        }
        // Should be roughly 90% heads
        assert!(heads > 800, "heads was {}", heads);
    }

    #[test]
    fn test_missing_symbol() {
        let grammar = Grammar::new();
        let prod = Productionist::new(grammar);
        let mut rng = SimRng::new(42);
        assert_eq!(prod.generate("nonexistent", &mut rng), None);
    }

    #[test]
    fn test_recursion_limit() {
        let mut grammar = Grammar::new();
        grammar.add_rule("infinite", vec!["[infinite]".to_string()], 1.0);
        let prod = Productionist::new(grammar);
        let mut rng = SimRng::new(42);
        // Should not hang - returns empty or None due to depth limit
        let result = prod.generate("infinite", &mut rng);
        match result {
            None => {} // OK
            Some(s) => assert!(s.is_empty(), "Expected empty string, got: {}", s),
        }
    }

    #[test]
    fn test_deterministic_generation() {
        let mut grammar = Grammar::new();
        grammar.add_rule("a", vec!["X".to_string()], 1.0);
        grammar.add_rule("a", vec!["Y".to_string()], 1.0);
        grammar.add_rule("a", vec!["Z".to_string()], 1.0);
        let prod = Productionist::new(grammar);

        let r1 = prod.generate("a", &mut SimRng::new(42));
        let r2 = prod.generate("a", &mut SimRng::new(42));
        assert_eq!(r1, r2);
    }
}
