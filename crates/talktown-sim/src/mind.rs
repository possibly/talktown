use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use talktown_core::entity::PersonId;
use talktown_core::rng::SimRng;

use crate::belief::{MentalModel, ModelSubject};

/// A person's mind: memory, mental models, and signal processing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mind {
    pub owner: PersonId,
    /// Memory capability (0.0 to 1.0). Affects belief deterioration.
    pub memory: f64,
    /// Mental models of other entities (what this person believes about others).
    pub mental_models: HashMap<ModelSubject, MentalModel>,
    /// Current preoccupation (entity this mind is focused on).
    pub preoccupation: Option<PersonId>,
    /// Signal receptors: entities/concepts this mind tracks.
    pub receptors: HashMap<String, Receptor>,
    /// Synapses: connections between receptors.
    pub synapses: Vec<Synapse>,
}

/// A mental receptor for a signal (person, job, place, event type).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Receptor {
    pub signal: String,
    pub voltage: f64,
}

/// A connection between two receptors with learned weight.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Synapse {
    pub from: String,
    pub to: String,
    pub weight: f64,
}

impl Mind {
    pub fn new(owner: PersonId, memory: f64) -> Self {
        Self {
            owner,
            memory: memory.clamp(0.0, 1.0),
            mental_models: HashMap::new(),
            preoccupation: None,
            receptors: HashMap::new(),
            synapses: Vec::new(),
        }
    }

    /// Generate memory capability from normal distribution, with sex-based adjustment.
    pub fn generate_memory(rng: &mut SimRng, is_male: bool) -> f64 {
        let base = rng.normal(0.5, 0.15);
        let adjusted = if is_male { base - 0.03 } else { base };
        adjusted.clamp(0.0, 1.0)
    }

    /// Get or create a mental model for a subject.
    pub fn get_or_create_model(&mut self, subject: ModelSubject) -> &mut MentalModel {
        let owner = self.owner;
        self.mental_models
            .entry(subject.clone())
            .or_insert_with(|| MentalModel::new(owner, subject))
    }

    /// Get an existing mental model.
    pub fn get_model(&self, subject: &ModelSubject) -> Option<&MentalModel> {
        self.mental_models.get(subject)
    }

    /// Activate a receptor and propagate signal through synapses.
    pub fn activate_receptor(&mut self, signal: &str, activation: f64) {
        if let Some(receptor) = self.receptors.get_mut(signal) {
            receptor.voltage += activation;
        } else {
            self.receptors.insert(
                signal.to_string(),
                Receptor {
                    signal: signal.to_string(),
                    voltage: activation,
                },
            );
        }

        // Propagate through synapses
        let propagations: Vec<(String, f64)> = self
            .synapses
            .iter()
            .filter(|s| s.from == signal)
            .map(|s| (s.to.clone(), activation * s.weight))
            .collect();

        for (target, amount) in propagations {
            if let Some(receptor) = self.receptors.get_mut(&target) {
                receptor.voltage += amount;
            }
        }
    }

    /// Strengthen synapse between two signals that co-occurred.
    pub fn strengthen_synapse(&mut self, signal_a: &str, signal_b: &str, amount: f64) {
        if let Some(synapse) = self
            .synapses
            .iter_mut()
            .find(|s| s.from == signal_a && s.to == signal_b)
        {
            synapse.weight += amount;
        } else {
            self.synapses.push(Synapse {
                from: signal_a.to_string(),
                to: signal_b.to_string(),
                weight: amount,
            });
        }
    }

    /// Deteriorate all mental models based on memory capability.
    pub fn deteriorate_beliefs(&mut self, base_rate: f64) {
        let rate = base_rate * (1.0 - self.memory); // Better memory = slower deterioration
        for model in self.mental_models.values_mut() {
            model.deteriorate(rate);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slotmap::SlotMap;

    fn make_person_id() -> PersonId {
        let mut map: SlotMap<PersonId, ()> = SlotMap::with_key();
        map.insert(())
    }

    fn make_two_ids() -> (PersonId, PersonId) {
        let mut map: SlotMap<PersonId, ()> = SlotMap::with_key();
        let a = map.insert(());
        let b = map.insert(());
        (a, b)
    }

    #[test]
    fn test_mind_creation() {
        let id = make_person_id();
        let mind = Mind::new(id, 0.7);
        assert_eq!(mind.memory, 0.7);
        assert!(mind.mental_models.is_empty());
    }

    #[test]
    fn test_memory_clamped() {
        let id = make_person_id();
        let mind = Mind::new(id, 1.5);
        assert_eq!(mind.memory, 1.0);
    }

    #[test]
    fn test_generate_memory_in_range() {
        let mut rng = SimRng::new(42);
        for _ in 0..100 {
            let mem = Mind::generate_memory(&mut rng, true);
            assert!((0.0..=1.0).contains(&mem));
        }
    }

    #[test]
    fn test_get_or_create_model() {
        let (owner, subject) = make_two_ids();
        let mut mind = Mind::new(owner, 0.5);
        let model = mind.get_or_create_model(ModelSubject::Person(subject));
        assert!(model.facets.is_empty());
        // Getting again should return same model
        assert_eq!(mind.mental_models.len(), 1);
    }

    #[test]
    fn test_activate_receptor() {
        let id = make_person_id();
        let mut mind = Mind::new(id, 0.5);
        mind.activate_receptor("alice", 1.0);
        assert_eq!(mind.receptors["alice"].voltage, 1.0);
        mind.activate_receptor("alice", 0.5);
        assert_eq!(mind.receptors["alice"].voltage, 1.5);
    }

    #[test]
    fn test_synapse_propagation() {
        let id = make_person_id();
        let mut mind = Mind::new(id, 0.5);
        mind.receptors.insert(
            "bob".to_string(),
            Receptor {
                signal: "bob".to_string(),
                voltage: 0.0,
            },
        );
        mind.synapses.push(Synapse {
            from: "alice".to_string(),
            to: "bob".to_string(),
            weight: 0.5,
        });
        mind.activate_receptor("alice", 2.0);
        assert_eq!(mind.receptors["bob"].voltage, 1.0); // 2.0 * 0.5
    }

    #[test]
    fn test_strengthen_synapse_new() {
        let id = make_person_id();
        let mut mind = Mind::new(id, 0.5);
        mind.strengthen_synapse("alice", "bob", 0.3);
        assert_eq!(mind.synapses.len(), 1);
        assert_eq!(mind.synapses[0].weight, 0.3);
    }

    #[test]
    fn test_strengthen_synapse_existing() {
        let id = make_person_id();
        let mut mind = Mind::new(id, 0.5);
        mind.strengthen_synapse("alice", "bob", 0.3);
        mind.strengthen_synapse("alice", "bob", 0.2);
        assert_eq!(mind.synapses.len(), 1);
        assert_eq!(mind.synapses[0].weight, 0.5);
    }

    #[test]
    fn test_deteriorate_beliefs_high_memory() {
        let (owner, subject) = make_two_ids();
        let mut mind = Mind::new(owner, 0.9); // High memory
        let model = mind.get_or_create_model(ModelSubject::Person(subject));
        model.facets.push(crate::belief::Facet {
            feature_type: "name".to_string(),
            value: "Alice".to_string(),
            strength: 10.0,
            accurate: true,
            evidence: vec![],
        });
        mind.deteriorate_beliefs(1.0);
        let model = mind.get_model(&ModelSubject::Person(subject)).unwrap();
        // With 0.9 memory, rate is 1.0 * 0.1 = 0.1
        assert!((model.facets[0].strength - 9.9).abs() < 0.001);
    }
}
