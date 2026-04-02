use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A production rule: maps a nonterminal to a sequence of tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductionRule {
    pub symbol: String,
    pub body: Vec<String>,
    pub weight: f64,
    pub tags: Vec<String>,
}

/// A grammar: collection of production rules indexed by nonterminal symbol.
#[derive(Debug, Clone, Default)]
pub struct Grammar {
    rules: HashMap<String, Vec<ProductionRule>>,
}

impl Grammar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_rule(&mut self, symbol: &str, body: Vec<String>, weight: f64) {
        self.rules
            .entry(symbol.to_string())
            .or_default()
            .push(ProductionRule {
                symbol: symbol.to_string(),
                body,
                weight,
                tags: Vec::new(),
            });
    }

    pub fn add_rule_with_tags(
        &mut self,
        symbol: &str,
        body: Vec<String>,
        weight: f64,
        tags: Vec<String>,
    ) {
        self.rules
            .entry(symbol.to_string())
            .or_default()
            .push(ProductionRule {
                symbol: symbol.to_string(),
                body,
                weight,
                tags,
            });
    }

    pub fn rules_for(&self, symbol: &str) -> Option<&[ProductionRule]> {
        self.rules.get(symbol).map(|v| v.as_slice())
    }

    pub fn symbol_count(&self) -> usize {
        self.rules.len()
    }

    pub fn rule_count(&self) -> usize {
        self.rules.values().map(|v| v.len()).sum()
    }

    /// Parse a grammar from the talktown JSON format.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let raw: HashMap<String, serde_json::Value> = serde_json::from_str(json)?;
        let mut grammar = Grammar::new();

        for (symbol, value) in &raw {
            if let Some(rules_array) = value.as_array() {
                for rule_val in rules_array {
                    if let Some(body_str) = rule_val.as_str() {
                        // Simple string rule - parse into tokens
                        let tokens = parse_rule_body(body_str);
                        grammar.add_rule(symbol, tokens, 1.0);
                    } else if let Some(rule_obj) = rule_val.as_object() {
                        // Object with body, weight, tags
                        let body = rule_obj
                            .get("body")
                            .and_then(|b| b.as_str())
                            .map(|s| parse_rule_body(s))
                            .unwrap_or_default();
                        let weight = rule_obj
                            .get("weight")
                            .and_then(|w| w.as_f64())
                            .unwrap_or(1.0);
                        let tags: Vec<String> = rule_obj
                            .get("tags")
                            .and_then(|t| t.as_array())
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|v| v.as_str().map(String::from))
                                    .collect()
                            })
                            .unwrap_or_default();
                        grammar.add_rule_with_tags(symbol, body, weight, tags);
                    }
                }
            }
        }

        Ok(grammar)
    }
}

/// Parse a rule body string into tokens, separating nonterminal references.
fn parse_rule_body(body: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_bracket = false;

    for ch in body.chars() {
        match ch {
            '[' if !in_bracket => {
                if !current.is_empty() {
                    tokens.push(current.clone());
                    current.clear();
                }
                in_bracket = true;
                current.push('[');
            }
            ']' if in_bracket => {
                current.push(']');
                tokens.push(current.clone());
                current.clear();
                in_bracket = false;
            }
            _ => {
                current.push(ch);
            }
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grammar_creation() {
        let grammar = Grammar::new();
        assert_eq!(grammar.symbol_count(), 0);
    }

    #[test]
    fn test_add_and_lookup() {
        let mut grammar = Grammar::new();
        grammar.add_rule("greeting", vec!["Hello!".to_string()], 1.0);
        let rules = grammar.rules_for("greeting").unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].body, vec!["Hello!"]);
    }

    #[test]
    fn test_multiple_rules_same_symbol() {
        let mut grammar = Grammar::new();
        grammar.add_rule("greeting", vec!["Hello!".to_string()], 1.0);
        grammar.add_rule("greeting", vec!["Hi!".to_string()], 1.0);
        let rules = grammar.rules_for("greeting").unwrap();
        assert_eq!(rules.len(), 2);
    }

    #[test]
    fn test_missing_symbol() {
        let grammar = Grammar::new();
        assert!(grammar.rules_for("nonexistent").is_none());
    }

    #[test]
    fn test_parse_rule_body_simple() {
        let tokens = parse_rule_body("Hello, world!");
        assert_eq!(tokens, vec!["Hello, world!"]);
    }

    #[test]
    fn test_parse_rule_body_with_nonterminal() {
        let tokens = parse_rule_body("Hello, [name]!");
        assert_eq!(tokens, vec!["Hello, ", "[name]", "!"]);
    }

    #[test]
    fn test_parse_rule_body_multiple_nonterminals() {
        let tokens = parse_rule_body("[greeting] [name], how are you?");
        assert_eq!(
            tokens,
            vec!["[greeting]", " ", "[name]", ", how are you?"]
        );
    }

    #[test]
    fn test_from_json_simple() {
        let json = r#"{"greeting": ["Hello!", "Hi there!"]}"#;
        let grammar = Grammar::from_json(json).unwrap();
        assert_eq!(grammar.symbol_count(), 1);
        assert_eq!(grammar.rule_count(), 2);
    }

    #[test]
    fn test_from_json_with_nonterminals() {
        let json = r#"{
            "greeting": ["Hello, [name]!"],
            "name": ["Alice", "Bob"]
        }"#;
        let grammar = Grammar::from_json(json).unwrap();
        assert_eq!(grammar.symbol_count(), 2);
    }

    #[test]
    fn test_rule_count() {
        let mut grammar = Grammar::new();
        grammar.add_rule("a", vec!["1".to_string()], 1.0);
        grammar.add_rule("a", vec!["2".to_string()], 1.0);
        grammar.add_rule("b", vec!["3".to_string()], 1.0);
        assert_eq!(grammar.symbol_count(), 2);
        assert_eq!(grammar.rule_count(), 3);
    }
}
