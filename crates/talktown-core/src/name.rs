use serde::{Deserialize, Serialize};
use std::fmt;

use crate::entity::PersonId;

/// A name with provenance tracking.
/// Replaces Python's Name class that extends str.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Name {
    pub value: String,
    /// The person who first bore this name (if known).
    pub progenitor: Option<PersonId>,
    /// Ethnicity inferred from surname corpus.
    pub ethnicity: Option<Ethnicity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ethnicity {
    English,
    French,
    German,
    Irish,
    Italian,
    Scandinavian,
}

impl Name {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            progenitor: None,
            ethnicity: None,
        }
    }

    pub fn with_ethnicity(value: impl Into<String>, ethnicity: Ethnicity) -> Self {
        Self {
            value: value.into(),
            progenitor: None,
            ethnicity: Some(ethnicity),
        }
    }

    pub fn with_progenitor(
        value: impl Into<String>,
        progenitor: PersonId,
        ethnicity: Option<Ethnicity>,
    ) -> Self {
        Self {
            value: value.into(),
            progenitor: Some(progenitor),
            ethnicity,
        }
    }

    /// Create a hyphenated surname from two parent surnames.
    pub fn hyphenate(a: &Name, b: &Name) -> Self {
        Self {
            value: format!("{}-{}", a.value, b.value),
            progenitor: None,
            ethnicity: a.ethnicity, // Take from first parent
        }
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl fmt::Display for Ethnicity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ethnicity::English => write!(f, "English"),
            Ethnicity::French => write!(f, "French"),
            Ethnicity::German => write!(f, "German"),
            Ethnicity::Irish => write!(f, "Irish"),
            Ethnicity::Italian => write!(f, "Italian"),
            Ethnicity::Scandinavian => write!(f, "Scandinavian"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_name_creation() {
        let n = Name::new("Alice");
        assert_eq!(n.value, "Alice");
        assert_eq!(n.progenitor, None);
        assert_eq!(n.ethnicity, None);
    }

    #[test]
    fn test_name_with_ethnicity() {
        let n = Name::with_ethnicity("O'Brien", Ethnicity::Irish);
        assert_eq!(n.value, "O'Brien");
        assert_eq!(n.ethnicity, Some(Ethnicity::Irish));
    }

    #[test]
    fn test_name_display() {
        let n = Name::new("Bob");
        assert_eq!(format!("{}", n), "Bob");
    }

    #[test]
    fn test_hyphenate() {
        let a = Name::with_ethnicity("Smith", Ethnicity::English);
        let b = Name::with_ethnicity("Mueller", Ethnicity::German);
        let h = Name::hyphenate(&a, &b);
        assert_eq!(h.value, "Smith-Mueller");
        assert_eq!(h.ethnicity, Some(Ethnicity::English));
    }

    #[test]
    fn test_name_equality() {
        let n1 = Name::new("Alice");
        let n2 = Name::new("Alice");
        assert_eq!(n1, n2);
    }

    #[test]
    fn test_name_inequality_different_value() {
        let n1 = Name::new("Alice");
        let n2 = Name::new("Bob");
        assert_ne!(n1, n2);
    }

    #[test]
    fn test_as_str() {
        let n = Name::new("Charlie");
        assert_eq!(n.as_str(), "Charlie");
    }

    #[test]
    fn test_ethnicity_display() {
        assert_eq!(format!("{}", Ethnicity::Irish), "Irish");
        assert_eq!(format!("{}", Ethnicity::Scandinavian), "Scandinavian");
    }
}
