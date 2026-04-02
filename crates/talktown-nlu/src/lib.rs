use serde::{Deserialize, Serialize};
use talktown_nlg::grammar::Grammar;

/// The Impressionist NLU engine.
/// Parses player utterances into structured intents.
pub struct Impressionist {
    pub grammar: Grammar,
}

/// Parsed intent from player input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Intent {
    AskAbout { subject: String, feature: String },
    TellAbout { subject: String, feature: String, value: String },
    Greet,
    Farewell,
    Affirm,
    Deny,
    Unknown(String),
}

impl Impressionist {
    pub fn new(grammar: Grammar) -> Self {
        Self { grammar }
    }

    /// Preprocess a raw utterance for matching.
    pub fn preprocess(utterance: &str) -> String {
        utterance.trim().to_lowercase()
    }

    /// Parse an utterance into an intent.
    pub fn parse(&self, utterance: &str) -> Intent {
        let processed = Self::preprocess(utterance);

        // Simple keyword-based intent detection (placeholder for full NLU)
        if processed.contains("hello") || processed.contains("hi ") || processed == "hi" {
            Intent::Greet
        } else if processed.contains("bye") || processed.contains("goodbye") {
            Intent::Farewell
        } else if processed.contains("yes") || processed.contains("yeah") {
            Intent::Affirm
        } else if processed.contains("no ") || processed == "no" || processed.contains("nope") {
            Intent::Deny
        } else {
            Intent::Unknown(utterance.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_impressionist() -> Impressionist {
        Impressionist::new(Grammar::new())
    }

    #[test]
    fn test_preprocess() {
        assert_eq!(Impressionist::preprocess("  Hello!  "), "hello!");
    }

    #[test]
    fn test_parse_greeting() {
        let imp = test_impressionist();
        assert_eq!(imp.parse("Hello there!"), Intent::Greet);
        assert_eq!(imp.parse("Hi"), Intent::Greet);
    }

    #[test]
    fn test_parse_farewell() {
        let imp = test_impressionist();
        assert_eq!(imp.parse("Goodbye!"), Intent::Farewell);
        assert_eq!(imp.parse("Bye now"), Intent::Farewell);
    }

    #[test]
    fn test_parse_affirm() {
        let imp = test_impressionist();
        assert_eq!(imp.parse("Yes, I think so"), Intent::Affirm);
        assert_eq!(imp.parse("Yeah"), Intent::Affirm);
    }

    #[test]
    fn test_parse_deny() {
        let imp = test_impressionist();
        assert_eq!(imp.parse("No"), Intent::Deny);
        assert_eq!(imp.parse("Nope"), Intent::Deny);
    }

    #[test]
    fn test_parse_unknown() {
        let imp = test_impressionist();
        let result = imp.parse("What's the weather like?");
        assert!(matches!(result, Intent::Unknown(_)));
    }
}
