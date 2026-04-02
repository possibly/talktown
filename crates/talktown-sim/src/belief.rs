use serde::{Deserialize, Serialize};
use talktown_core::date::SimDate;
use talktown_core::entity::PersonId;

/// What kind of entity a mental model is about.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModelSubject {
    Person(PersonId),
    Business(talktown_core::entity::BusinessId),
    Dwelling(talktown_core::entity::DwellingId),
}

/// A single belief about a specific feature of a subject.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Facet {
    pub feature_type: String,
    pub value: String,
    pub strength: f64,
    pub accurate: bool,
    pub evidence: Vec<Evidence>,
}

/// A piece of evidence supporting a belief.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evidence {
    pub kind: EvidenceKind,
    pub strength: f64,
    pub date: SimDate,
    pub source: Option<PersonId>,
}

/// Types of evidence, replacing Python's evidence.py subclass hierarchy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceKind {
    /// Directly observing something.
    Observation,
    /// Self-knowledge (e.g., "I know my own name").
    Reflection,
    /// Someone told you (default trust).
    Statement,
    /// Someone intentionally lied.
    Lie,
    /// Statement with self-reinforcement.
    Declaration,
    /// Overheard from a conversation.
    Eavesdropping,
    /// Simulated prior knowledge (for transitioning to hi-fi sim).
    Implant,
    /// False memory creation.
    Confabulation,
    /// Misremembering a detail.
    Mutation,
    /// Confusing one person's attribute with another's.
    Transference { confused_with: PersonId },
    /// Complete memory loss.
    Forgetting,
    /// Examining an artifact (gravestone, photo, etc.).
    Examination,
}

/// A mental model: what one person believes about a subject.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MentalModel {
    pub owner: PersonId,
    pub subject: ModelSubject,
    pub facets: Vec<Facet>,
}

impl MentalModel {
    pub fn new(owner: PersonId, subject: ModelSubject) -> Self {
        Self {
            owner,
            subject,
            facets: Vec::new(),
        }
    }

    /// Get the current belief about a feature, if any.
    pub fn get_belief(&self, feature_type: &str) -> Option<&Facet> {
        self.facets.iter().find(|f| f.feature_type == feature_type)
    }

    /// Add or update a belief based on new evidence.
    pub fn update_belief(
        &mut self,
        feature_type: &str,
        value: &str,
        evidence: Evidence,
        actual_value: Option<&str>,
    ) {
        let accurate = actual_value.map_or(false, |av| av == value);

        if let Some(facet) = self.facets.iter_mut().find(|f| f.feature_type == feature_type) {
            if facet.value == value {
                // Reinforcing existing belief
                facet.strength += evidence.strength;
                facet.evidence.push(evidence);
            } else if evidence.strength > facet.strength {
                // New evidence is stronger, replace belief
                *facet = Facet {
                    feature_type: feature_type.to_string(),
                    value: value.to_string(),
                    strength: evidence.strength,
                    accurate,
                    evidence: vec![evidence],
                };
            }
            // Otherwise, existing belief is stronger - new evidence is ignored
        } else {
            // No existing belief - create one
            self.facets.push(Facet {
                feature_type: feature_type.to_string(),
                value: value.to_string(),
                strength: evidence.strength,
                accurate,
                evidence: vec![evidence],
            });
        }
    }

    /// Deteriorate all beliefs by the given rate.
    pub fn deteriorate(&mut self, rate: f64) {
        for facet in &mut self.facets {
            facet.strength = (facet.strength - rate).max(0.0);
        }
        // Remove beliefs that have fully deteriorated
        self.facets.retain(|f| f.strength > 0.0);
    }
}

/// Calculate evidence strength based on type and modifiers.
pub fn calculate_evidence_strength(
    kind: &EvidenceKind,
    base_strengths: &std::collections::HashMap<String, f64>,
    trust_in_source: Option<f64>,
) -> f64 {
    let type_name = match kind {
        EvidenceKind::Observation => "observation",
        EvidenceKind::Reflection => "reflection",
        EvidenceKind::Statement => "statement",
        EvidenceKind::Lie => "lie",
        EvidenceKind::Declaration => "declaration",
        EvidenceKind::Eavesdropping => "eavesdropping",
        EvidenceKind::Implant => "implant",
        EvidenceKind::Confabulation => "confabulation",
        EvidenceKind::Mutation => "mutation",
        EvidenceKind::Transference { .. } => "transference",
        EvidenceKind::Forgetting => "forgetting",
        EvidenceKind::Examination => "examination",
    };

    let base = base_strengths
        .get(type_name)
        .copied()
        .unwrap_or(1.0);

    // Modify by trust for propagated evidence
    match kind {
        EvidenceKind::Statement | EvidenceKind::Lie | EvidenceKind::Declaration | EvidenceKind::Eavesdropping => {
            base * trust_in_source.unwrap_or(0.5)
        }
        _ => base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slotmap::SlotMap;
    use std::collections::HashMap;

    fn make_person_ids() -> (PersonId, PersonId) {
        let mut map: SlotMap<PersonId, ()> = SlotMap::with_key();
        let a = map.insert(());
        let b = map.insert(());
        (a, b)
    }

    fn make_evidence(kind: EvidenceKind, strength: f64) -> Evidence {
        Evidence {
            kind,
            strength,
            date: SimDate::new(1979, 8, 19),
            source: None,
        }
    }

    #[test]
    fn test_mental_model_creation() {
        let (owner, subject) = make_person_ids();
        let model = MentalModel::new(owner, ModelSubject::Person(subject));
        assert!(model.facets.is_empty());
    }

    #[test]
    fn test_update_belief_new() {
        let (owner, subject) = make_person_ids();
        let mut model = MentalModel::new(owner, ModelSubject::Person(subject));
        model.update_belief(
            "hair color",
            "brown",
            make_evidence(EvidenceKind::Observation, 5.0),
            Some("brown"),
        );
        let belief = model.get_belief("hair color").unwrap();
        assert_eq!(belief.value, "brown");
        assert!(belief.accurate);
        assert_eq!(belief.strength, 5.0);
    }

    #[test]
    fn test_update_belief_reinforce() {
        let (owner, subject) = make_person_ids();
        let mut model = MentalModel::new(owner, ModelSubject::Person(subject));
        model.update_belief(
            "hair color",
            "brown",
            make_evidence(EvidenceKind::Observation, 5.0),
            Some("brown"),
        );
        model.update_belief(
            "hair color",
            "brown",
            make_evidence(EvidenceKind::Statement, 3.0),
            Some("brown"),
        );
        let belief = model.get_belief("hair color").unwrap();
        assert_eq!(belief.strength, 8.0); // 5 + 3
        assert_eq!(belief.evidence.len(), 2);
    }

    #[test]
    fn test_update_belief_stronger_replaces() {
        let (owner, subject) = make_person_ids();
        let mut model = MentalModel::new(owner, ModelSubject::Person(subject));
        model.update_belief(
            "hair color",
            "brown",
            make_evidence(EvidenceKind::Statement, 3.0),
            Some("blonde"),
        );
        model.update_belief(
            "hair color",
            "blonde",
            make_evidence(EvidenceKind::Observation, 5.0),
            Some("blonde"),
        );
        let belief = model.get_belief("hair color").unwrap();
        assert_eq!(belief.value, "blonde");
        assert!(belief.accurate);
    }

    #[test]
    fn test_update_belief_weaker_ignored() {
        let (owner, subject) = make_person_ids();
        let mut model = MentalModel::new(owner, ModelSubject::Person(subject));
        model.update_belief(
            "hair color",
            "brown",
            make_evidence(EvidenceKind::Observation, 5.0),
            Some("brown"),
        );
        model.update_belief(
            "hair color",
            "blonde",
            make_evidence(EvidenceKind::Statement, 2.0),
            Some("blonde"),
        );
        let belief = model.get_belief("hair color").unwrap();
        assert_eq!(belief.value, "brown"); // Kept stronger belief
    }

    #[test]
    fn test_inaccurate_belief() {
        let (owner, subject) = make_person_ids();
        let mut model = MentalModel::new(owner, ModelSubject::Person(subject));
        model.update_belief(
            "hair color",
            "brown",
            make_evidence(EvidenceKind::Lie, 5.0),
            Some("blonde"), // Actually blonde
        );
        let belief = model.get_belief("hair color").unwrap();
        assert!(!belief.accurate);
    }

    #[test]
    fn test_deteriorate() {
        let (owner, subject) = make_person_ids();
        let mut model = MentalModel::new(owner, ModelSubject::Person(subject));
        model.update_belief(
            "hair color",
            "brown",
            make_evidence(EvidenceKind::Observation, 2.0),
            Some("brown"),
        );
        model.deteriorate(1.0);
        assert_eq!(model.get_belief("hair color").unwrap().strength, 1.0);
        model.deteriorate(1.5);
        assert!(model.get_belief("hair color").is_none()); // Fully deteriorated
    }

    #[test]
    fn test_calculate_evidence_strength_observation() {
        let base_strengths: HashMap<String, f64> =
            [("observation".to_string(), 10.0)].into_iter().collect();
        let s = calculate_evidence_strength(&EvidenceKind::Observation, &base_strengths, None);
        assert_eq!(s, 10.0);
    }

    #[test]
    fn test_calculate_evidence_strength_statement_with_trust() {
        let base_strengths: HashMap<String, f64> =
            [("statement".to_string(), 6.0)].into_iter().collect();
        let s = calculate_evidence_strength(
            &EvidenceKind::Statement,
            &base_strengths,
            Some(0.8),
        );
        assert!((s - 4.8).abs() < 0.001); // 6.0 * 0.8
    }

    #[test]
    fn test_evidence_kinds_exhaustive() {
        // Ensure all evidence kinds can be created
        let kinds = vec![
            EvidenceKind::Observation,
            EvidenceKind::Reflection,
            EvidenceKind::Statement,
            EvidenceKind::Lie,
            EvidenceKind::Declaration,
            EvidenceKind::Eavesdropping,
            EvidenceKind::Implant,
            EvidenceKind::Confabulation,
            EvidenceKind::Mutation,
            EvidenceKind::Forgetting,
            EvidenceKind::Examination,
        ];
        assert_eq!(kinds.len(), 11);
    }
}
