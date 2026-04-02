use serde::{Deserialize, Serialize};
use talktown_core::entity::PersonId;

/// Types of artifacts that exist in the world.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArtifactKind {
    Gravestone {
        person: PersonId,
        birth_year: i32,
        death_year: i32,
        epitaph: Option<String>,
    },
    WeddingRing {
        owner: PersonId,
        spouse: PersonId,
    },
    Photograph {
        subjects: Vec<PersonId>,
        year: i32,
    },
    Document {
        subject: PersonId,
        content: String,
    },
}

/// Information that can be learned from examining an artifact.
#[derive(Debug, Clone)]
pub struct ExaminationResult {
    pub subject: PersonId,
    pub learned_facts: Vec<(String, String)>, // (feature_type, value)
}

/// Examine a gravestone and return what can be learned.
pub fn examine_gravestone(
    person: PersonId,
    birth_year: i32,
    death_year: i32,
    name: &str,
    occupation: Option<&str>,
) -> ExaminationResult {
    let mut facts = vec![
        ("first name".to_string(), name.to_string()),
        ("birth year".to_string(), birth_year.to_string()),
        ("death year".to_string(), death_year.to_string()),
        ("alive".to_string(), "false".to_string()),
    ];
    if let Some(occ) = occupation {
        facts.push(("occupation".to_string(), occ.to_string()));
    }
    ExaminationResult {
        subject: person,
        learned_facts: facts,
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

    #[test]
    fn test_gravestone_examination() {
        let person = make_person_id();
        let result = examine_gravestone(person, 1850, 1920, "John Smith", Some("Farmer"));
        assert_eq!(result.subject, person);
        assert!(result.learned_facts.iter().any(|(k, v)| k == "first name" && v == "John Smith"));
        assert!(result.learned_facts.iter().any(|(k, v)| k == "alive" && v == "false"));
        assert!(result.learned_facts.iter().any(|(k, v)| k == "occupation" && v == "Farmer"));
    }

    #[test]
    fn test_gravestone_without_occupation() {
        let person = make_person_id();
        let result = examine_gravestone(person, 1850, 1920, "Jane Doe", None);
        assert!(!result.learned_facts.iter().any(|(k, _)| k == "occupation"));
    }

    #[test]
    fn test_artifact_kinds() {
        let person = make_person_id();
        let _gravestone = ArtifactKind::Gravestone {
            person,
            birth_year: 1850,
            death_year: 1920,
            epitaph: Some("Rest in peace".to_string()),
        };
        let _ring = ArtifactKind::WeddingRing {
            owner: person,
            spouse: person, // Self-married for testing
        };
        let _photo = ArtifactKind::Photograph {
            subjects: vec![person],
            year: 1900,
        };
    }
}
