use serde::{Deserialize, Serialize};
use talktown_core::entity::PersonId;
use talktown_core::rng::SimRng;

/// A single facial feature with value, variant, and provenance.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Feature {
    pub value: String,
    pub variant_id: u32,
    pub inherited_from: Option<PersonId>,
    pub exact_variant_inherited: bool,
}

impl Feature {
    pub fn new(value: impl Into<String>, variant_id: u32) -> Self {
        Self {
            value: value.into(),
            variant_id,
            inherited_from: None,
            exact_variant_inherited: false,
        }
    }

    pub fn inherited(
        value: impl Into<String>,
        variant_id: u32,
        from: PersonId,
        exact: bool,
    ) -> Self {
        Self {
            value: value.into(),
            variant_id,
            inherited_from: Some(from),
            exact_variant_inherited: exact,
        }
    }
}

/// The complete set of facial features for a person.
/// Flat struct replaces the 12 sub-objects in Python (Skin, Head, Hair, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Face {
    pub skin_color: Feature,
    pub head_size: Feature,
    pub head_shape: Feature,
    pub hair_length: Feature,
    pub hair_color: Feature,
    pub eyebrow_size: Feature,
    pub eyebrow_color: Feature,
    pub eye_size: Feature,
    pub eye_shape: Feature,
    pub eye_color: Feature,
    pub eye_horizontal_settedness: Feature,
    pub eye_vertical_settedness: Feature,
    pub ear_size: Feature,
    pub ear_angle: Feature,
    pub nose_size: Feature,
    pub nose_shape: Feature,
    pub mouth_size: Feature,
    pub facial_hair_style: Feature,
    pub freckles: Feature,
    pub birthmark: Feature,
    pub scar: Feature,
    pub tattoo: Feature,
    pub glasses: Feature,
    pub sunglasses: Feature,
}

/// Distribution entry: (probability_range, value_string)
#[derive(Debug, Clone)]
pub struct FeatureDistribution {
    pub entries: Vec<(f64, f64, String)>, // (low, high, value)
}

impl FeatureDistribution {
    /// Sample a value from this distribution.
    pub fn sample(&self, rng: &mut SimRng) -> String {
        let x = rng.random();
        for (low, high, value) in &self.entries {
            if x >= *low && x < *high {
                return value.clone();
            }
        }
        // Fallback to last entry
        self.entries
            .last()
            .map(|(_, _, v)| v.clone())
            .unwrap_or_default()
    }
}

impl Face {
    /// Generate a face from population distributions (for PersonExNihilo).
    pub fn generate(rng: &mut SimRng) -> Self {
        // For now, use placeholder values. Full distributions will come from config.
        Self {
            skin_color: Self::random_feature(rng),
            head_size: Self::random_feature(rng),
            head_shape: Self::random_feature(rng),
            hair_length: Self::random_feature(rng),
            hair_color: Self::random_feature(rng),
            eyebrow_size: Self::random_feature(rng),
            eyebrow_color: Self::random_feature(rng),
            eye_size: Self::random_feature(rng),
            eye_shape: Self::random_feature(rng),
            eye_color: Self::random_feature(rng),
            eye_horizontal_settedness: Self::random_feature(rng),
            eye_vertical_settedness: Self::random_feature(rng),
            ear_size: Self::random_feature(rng),
            ear_angle: Self::random_feature(rng),
            nose_size: Self::random_feature(rng),
            nose_shape: Self::random_feature(rng),
            mouth_size: Self::random_feature(rng),
            facial_hair_style: Self::random_feature(rng),
            freckles: Self::random_feature(rng),
            birthmark: Self::random_feature(rng),
            scar: Self::random_feature(rng),
            tattoo: Self::random_feature(rng),
            glasses: Self::random_feature(rng),
            sunglasses: Self::random_feature(rng),
        }
    }

    fn random_feature(rng: &mut SimRng) -> Feature {
        Feature::new("default", (rng.random() * 1000.0) as u32)
    }

    /// Get a feature by its type name (for generic access).
    pub fn get_feature(&self, feature_type: &str) -> Option<&Feature> {
        match feature_type {
            "skin color" => Some(&self.skin_color),
            "head size" => Some(&self.head_size),
            "head shape" => Some(&self.head_shape),
            "hair length" => Some(&self.hair_length),
            "hair color" => Some(&self.hair_color),
            "eyebrow size" => Some(&self.eyebrow_size),
            "eyebrow color" => Some(&self.eyebrow_color),
            "eye size" => Some(&self.eye_size),
            "eye shape" => Some(&self.eye_shape),
            "eye color" => Some(&self.eye_color),
            "eye horizontal settedness" => Some(&self.eye_horizontal_settedness),
            "eye vertical settedness" => Some(&self.eye_vertical_settedness),
            "ear size" => Some(&self.ear_size),
            "ear angle" => Some(&self.ear_angle),
            "nose size" => Some(&self.nose_size),
            "nose shape" => Some(&self.nose_shape),
            "mouth size" => Some(&self.mouth_size),
            "facial hair style" => Some(&self.facial_hair_style),
            "freckles" => Some(&self.freckles),
            "birthmark" => Some(&self.birthmark),
            "scar" => Some(&self.scar),
            "tattoo" => Some(&self.tattoo),
            "glasses" => Some(&self.glasses),
            "sunglasses" => Some(&self.sunglasses),
            _ => None,
        }
    }

    /// List all feature type names.
    pub fn feature_types() -> &'static [&'static str] {
        &[
            "skin color",
            "head size",
            "head shape",
            "hair length",
            "hair color",
            "eyebrow size",
            "eyebrow color",
            "eye size",
            "eye shape",
            "eye color",
            "eye horizontal settedness",
            "eye vertical settedness",
            "ear size",
            "ear angle",
            "nose size",
            "nose shape",
            "mouth size",
            "facial hair style",
            "freckles",
            "birthmark",
            "scar",
            "tattoo",
            "glasses",
            "sunglasses",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_creation() {
        let f = Feature::new("brown", 42);
        assert_eq!(f.value, "brown");
        assert_eq!(f.variant_id, 42);
        assert_eq!(f.inherited_from, None);
    }

    #[test]
    fn test_face_generate_deterministic() {
        let face1 = Face::generate(&mut SimRng::new(42));
        let face2 = Face::generate(&mut SimRng::new(42));
        assert_eq!(face1.skin_color, face2.skin_color);
        assert_eq!(face1.hair_color, face2.hair_color);
        assert_eq!(face1.eye_color, face2.eye_color);
    }

    #[test]
    fn test_face_has_all_features() {
        let face = Face::generate(&mut SimRng::new(42));
        for ft in Face::feature_types() {
            assert!(
                face.get_feature(ft).is_some(),
                "Missing feature type: {}",
                ft
            );
        }
    }

    #[test]
    fn test_get_feature_invalid() {
        let face = Face::generate(&mut SimRng::new(42));
        assert!(face.get_feature("nonexistent").is_none());
    }

    #[test]
    fn test_feature_types_count() {
        assert_eq!(Face::feature_types().len(), 24);
    }

    #[test]
    fn test_feature_distribution_sample() {
        let dist = FeatureDistribution {
            entries: vec![
                (0.0, 0.3, "small".to_string()),
                (0.3, 0.7, "medium".to_string()),
                (0.7, 1.0, "large".to_string()),
            ],
        };
        let mut rng = SimRng::new(42);
        let mut counts = std::collections::HashMap::new();
        for _ in 0..1000 {
            let val = dist.sample(&mut rng);
            *counts.entry(val).or_insert(0) += 1;
        }
        // All three values should appear
        assert!(counts.contains_key("small"));
        assert!(counts.contains_key("medium"));
        assert!(counts.contains_key("large"));
    }
}
