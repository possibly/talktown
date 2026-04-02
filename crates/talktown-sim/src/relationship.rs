use serde::{Deserialize, Serialize};
use talktown_core::date::SimDate;
use talktown_core::entity::PersonId;

/// Type of relationship between two people.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RelationshipType {
    Acquaintance,
    Friend,
    Coworker,
    Neighbor,
    FamilyMember,
    Lover,
    Spouse,
    ExSpouse,
}

/// A directional relationship from `owner` to `subject`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub owner: PersonId,
    pub subject: PersonId,
    pub rel_type: RelationshipType,
    /// How much the owner likes the subject (-1.0 to 1.0).
    pub charge: f64,
    /// Romantic attraction (-1.0 to 1.0).
    pub spark: f64,
    /// How much the owner trusts the subject (0.0 to 1.0).
    pub trust: f64,
    /// Objective personality compatibility (-1.0 to 1.0).
    pub compatibility: f64,
    /// Total number of interactions.
    pub total_interactions: u32,
    /// When they first met.
    pub met_date: SimDate,
    /// Where they first met.
    pub met_at: Option<String>,
    /// Last interaction date.
    pub last_interaction: SimDate,
}

impl Relationship {
    pub fn new_acquaintance(
        owner: PersonId,
        subject: PersonId,
        compatibility: f64,
        date: SimDate,
    ) -> Self {
        Self {
            owner,
            subject,
            rel_type: RelationshipType::Acquaintance,
            charge: compatibility * 0.5, // Initial charge based on first impression
            spark: 0.0,
            trust: 0.5,
            compatibility,
            total_interactions: 1,
            met_date: date,
            met_at: None,
            last_interaction: date,
        }
    }

    /// Update the relationship after an interaction.
    pub fn interact(&mut self, date: SimDate) {
        self.total_interactions += 1;
        self.last_interaction = date;
        // Charge moves toward compatibility with each interaction
        self.charge += (self.compatibility - self.charge) * 0.1;
        self.charge = self.charge.clamp(-1.0, 1.0);
    }

    /// Apply time-based decay to charge and spark.
    pub fn decay(&mut self, rate: f64) {
        // Charge decays toward 0
        if self.charge > 0.0 {
            self.charge = (self.charge - rate).max(0.0);
        } else if self.charge < 0.0 {
            self.charge = (self.charge + rate).min(0.0);
        }
        // Spark decays toward 0
        if self.spark > 0.0 {
            self.spark = (self.spark - rate).max(0.0);
        } else if self.spark < 0.0 {
            self.spark = (self.spark + rate).min(0.0);
        }
    }

    /// Check if this relationship qualifies for promotion to friend.
    pub fn qualifies_as_friend(&self) -> bool {
        self.charge > 0.3 && self.total_interactions >= 5
    }

    /// Promote to friend.
    pub fn promote_to_friend(&mut self) {
        if self.qualifies_as_friend() {
            self.rel_type = RelationshipType::Friend;
        }
    }

    /// Update trust based on a lie being detected.
    pub fn penalize_trust(&mut self, severity: f64) {
        self.trust = (self.trust - severity).max(0.0);
    }
}

/// Calculate personality compatibility between two people.
/// Based on Python's relationship.py compatibility calculation.
pub fn calculate_compatibility(
    openness_a: f64,
    conscientiousness_a: f64,
    extroversion_a: f64,
    agreeableness_a: f64,
    neuroticism_a: f64,
    openness_b: f64,
    conscientiousness_b: f64,
    extroversion_b: f64,
    agreeableness_b: f64,
    neuroticism_b: f64,
) -> f64 {
    // Compatibility is inversely related to personality distance
    let diff = |a: f64, b: f64| (a - b).abs();
    let total_diff = diff(openness_a, openness_b)
        + diff(conscientiousness_a, conscientiousness_b)
        + diff(extroversion_a, extroversion_b)
        + diff(agreeableness_a, agreeableness_b)
        + diff(neuroticism_a, neuroticism_b);
    // Max possible diff is 10 (5 traits * 2.0 range each)
    // Convert to -1..1 scale
    1.0 - (total_diff / 5.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use slotmap::SlotMap;

    fn make_person_ids() -> (PersonId, PersonId) {
        let mut map: SlotMap<PersonId, ()> = SlotMap::with_key();
        let a = map.insert(());
        let b = map.insert(());
        (a, b)
    }

    #[test]
    fn test_new_acquaintance() {
        let (a, b) = make_person_ids();
        let date = SimDate::new(1979, 8, 19);
        let rel = Relationship::new_acquaintance(a, b, 0.6, date);
        assert_eq!(rel.rel_type, RelationshipType::Acquaintance);
        assert_eq!(rel.total_interactions, 1);
        assert!(rel.charge > 0.0);
    }

    #[test]
    fn test_interact_increases_count() {
        let (a, b) = make_person_ids();
        let date = SimDate::new(1979, 8, 19);
        let mut rel = Relationship::new_acquaintance(a, b, 0.6, date);
        rel.interact(SimDate::new(1979, 8, 20));
        assert_eq!(rel.total_interactions, 2);
    }

    #[test]
    fn test_interact_moves_charge_toward_compatibility() {
        let (a, b) = make_person_ids();
        let date = SimDate::new(1979, 8, 19);
        let mut rel = Relationship::new_acquaintance(a, b, 0.8, date);
        let initial_charge = rel.charge;
        for i in 0..20 {
            rel.interact(SimDate::new(1979, 8, 20 + i));
        }
        // Charge should have moved closer to compatibility (0.8)
        assert!(
            (rel.charge - rel.compatibility).abs() < (initial_charge - rel.compatibility).abs()
        );
    }

    #[test]
    fn test_decay_reduces_charge() {
        let (a, b) = make_person_ids();
        let date = SimDate::new(1979, 8, 19);
        let mut rel = Relationship::new_acquaintance(a, b, 0.6, date);
        let initial = rel.charge;
        rel.decay(0.1);
        assert!(rel.charge < initial);
    }

    #[test]
    fn test_decay_doesnt_overshoot_zero() {
        let (a, b) = make_person_ids();
        let date = SimDate::new(1979, 8, 19);
        let mut rel = Relationship::new_acquaintance(a, b, 0.01, date);
        rel.charge = 0.05;
        rel.decay(0.1);
        assert_eq!(rel.charge, 0.0);
    }

    #[test]
    fn test_qualifies_as_friend() {
        let (a, b) = make_person_ids();
        let date = SimDate::new(1979, 8, 19);
        let mut rel = Relationship::new_acquaintance(a, b, 0.8, date);
        assert!(!rel.qualifies_as_friend()); // Only 1 interaction
        for i in 0..10 {
            rel.interact(SimDate::new(1979, 8, 20 + i));
        }
        assert!(rel.qualifies_as_friend());
    }

    #[test]
    fn test_promote_to_friend() {
        let (a, b) = make_person_ids();
        let date = SimDate::new(1979, 8, 19);
        let mut rel = Relationship::new_acquaintance(a, b, 0.8, date);
        for i in 0..10 {
            rel.interact(SimDate::new(1979, 8, 20 + i));
        }
        rel.promote_to_friend();
        assert_eq!(rel.rel_type, RelationshipType::Friend);
    }

    #[test]
    fn test_penalize_trust() {
        let (a, b) = make_person_ids();
        let date = SimDate::new(1979, 8, 19);
        let mut rel = Relationship::new_acquaintance(a, b, 0.5, date);
        rel.penalize_trust(0.3);
        assert!((rel.trust - 0.2).abs() < 0.001);
    }

    #[test]
    fn test_compatibility_identical_personalities() {
        let c = calculate_compatibility(0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5);
        assert!((c - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_compatibility_opposite_personalities() {
        let c = calculate_compatibility(1.0, 1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0, -1.0);
        assert!(c < 0.0);
    }

    #[test]
    fn test_compatibility_symmetric() {
        let c1 = calculate_compatibility(0.3, -0.2, 0.5, 0.1, -0.4, -0.1, 0.6, -0.3, 0.4, 0.2);
        let c2 = calculate_compatibility(-0.1, 0.6, -0.3, 0.4, 0.2, 0.3, -0.2, 0.5, 0.1, -0.4);
        assert!((c1 - c2).abs() < 0.001);
    }
}
