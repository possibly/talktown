use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Master configuration for the simulation.
/// Replaces the 2661-line Python Config class with structured, serializable data.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    pub world: WorldConfig,
    pub personality: PersonalityConfig,
    pub face: FaceConfig,
    pub routine: RoutineConfig,
    pub relationship: RelationshipConfig,
    pub belief: BeliefConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldConfig {
    pub date_worldgen_begins: (i32, u8, u8),
    pub date_gameplay_begins: (i32, u8, u8),
    pub date_of_epilogue: (i32, u8, u8),
    pub chance_of_a_coal_mine_at_founding: f64,
    pub chance_of_a_quarry_at_founding: f64,
    pub chance_of_timestep_being_simulated: f64,
    pub quadtree_loci: u32,
    pub quadtree_samples: u32,
    pub quadtree_size: u32,
    pub quadtree_multiplier: u32,
    pub n_buildings_per_parcel: u32,
    pub largest_possible_house_number: u32,
    pub smallest_possible_house_number: u32,
    pub chance_city_gets_named_for_founder: f64,
    pub chance_avenue_gets_numbered_name: f64,
    pub chance_street_gets_numbered_name: f64,
    pub age_of_city_founder: u32,
    pub age_of_city_founders_spouse: u32,
    pub money_city_founder_starts_with: i32,
    pub boost_to_founders_conception_chance: f64,
    pub n_apartment_complexes_downtown: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalityConfig {
    /// Big Five trait parameters: (mean, std_dev, heritability)
    pub openness: TraitConfig,
    pub conscientiousness: TraitConfig,
    pub extroversion: TraitConfig,
    pub agreeableness: TraitConfig,
    pub neuroticism: TraitConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraitConfig {
    pub mean: f64,
    pub std_dev: f64,
    pub heritability: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaceConfig {
    /// Heritability rate per feature type (0.0 - 1.0).
    pub feature_heritability: HashMap<String, f64>,
    /// Chance feature inherits by same-sex parent/grandparent.
    pub same_sex_inheritance_chance: HashMap<String, f64>,
    /// Variant heritability rate per feature type.
    pub variant_heritability: HashMap<String, f64>,
    /// Chance eyebrows match hair color.
    pub chance_eyebrows_match_hair: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutineConfig {
    pub chance_calls_in_sick: f64,
    pub chance_no_work_today: f64,
    pub chance_leaves_home_multiplier_kids: f64,
    pub chance_leaves_home_floor_day: f64,
    pub chance_leaves_home_floor_night: f64,
    pub chance_leaves_home_cap_day: f64,
    pub chance_leaves_home_cap_night: f64,
    pub chance_leaves_home_sick_day: f64,
    pub chance_errand_vs_visit: f64,
    pub chance_goes_to_closest_business: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipConfig {
    pub initial_charge_for_friend: f64,
    pub initial_charge_for_family: f64,
    pub charge_decay_rate: f64,
    pub spark_decay_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeliefConfig {
    /// Base evidence strength by evidence type name.
    pub evidence_base_strength: HashMap<String, f64>,
    /// Rate at which beliefs deteriorate without reinforcement.
    pub deterioration_rate: f64,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            date_worldgen_begins: (1839, 8, 20),
            date_gameplay_begins: (1979, 8, 19),
            date_of_epilogue: (2009, 8, 19),
            chance_of_a_coal_mine_at_founding: 0.2,
            chance_of_a_quarry_at_founding: 0.15,
            chance_of_timestep_being_simulated: 0.005,
            quadtree_loci: 3,
            quadtree_samples: 32,
            quadtree_size: 16,
            quadtree_multiplier: 2,
            n_buildings_per_parcel: 2,
            largest_possible_house_number: 799,
            smallest_possible_house_number: 100,
            chance_city_gets_named_for_founder: 0.3,
            chance_avenue_gets_numbered_name: 0.0,
            chance_street_gets_numbered_name: 0.8,
            age_of_city_founder: 30,
            age_of_city_founders_spouse: 30,
            money_city_founder_starts_with: 100000,
            boost_to_founders_conception_chance: 0.2,
            n_apartment_complexes_downtown: 3,
        }
    }
}

impl Default for PersonalityConfig {
    fn default() -> Self {
        Self {
            openness: TraitConfig {
                mean: 0.0,
                std_dev: 0.4,
                heritability: 0.57,
            },
            conscientiousness: TraitConfig {
                mean: 0.0,
                std_dev: 0.4,
                heritability: 0.54,
            },
            extroversion: TraitConfig {
                mean: 0.0,
                std_dev: 0.4,
                heritability: 0.49,
            },
            agreeableness: TraitConfig {
                mean: 0.0,
                std_dev: 0.4,
                heritability: 0.48,
            },
            neuroticism: TraitConfig {
                mean: 0.0,
                std_dev: 0.4,
                heritability: 0.42,
            },
        }
    }
}

impl Default for FaceConfig {
    fn default() -> Self {
        Self {
            feature_heritability: HashMap::new(),
            same_sex_inheritance_chance: HashMap::new(),
            variant_heritability: HashMap::new(),
            chance_eyebrows_match_hair: 0.8,
        }
    }
}

impl Default for RoutineConfig {
    fn default() -> Self {
        Self {
            chance_calls_in_sick: 0.03,
            chance_no_work_today: 0.0,
            chance_leaves_home_multiplier_kids: 0.3,
            chance_leaves_home_floor_day: 0.3,
            chance_leaves_home_floor_night: 0.15,
            chance_leaves_home_cap_day: 0.95,
            chance_leaves_home_cap_night: 0.9,
            chance_leaves_home_sick_day: 0.05,
            chance_errand_vs_visit: 0.75,
            chance_goes_to_closest_business: 0.75,
        }
    }
}

impl Default for RelationshipConfig {
    fn default() -> Self {
        Self {
            initial_charge_for_friend: 0.5,
            initial_charge_for_family: 0.7,
            charge_decay_rate: 0.01,
            spark_decay_rate: 0.005,
        }
    }
}

impl Default for BeliefConfig {
    fn default() -> Self {
        Self {
            evidence_base_strength: HashMap::new(),
            deterioration_rate: 0.01,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::SimDate;

    #[test]
    fn test_default_config_creates_successfully() {
        let config = Config::default();
        assert_eq!(config.world.date_worldgen_begins, (1839, 8, 20));
        assert_eq!(config.world.date_gameplay_begins, (1979, 8, 19));
    }

    #[test]
    fn test_worldgen_dates_are_ordered() {
        let config = Config::default();
        let start = SimDate::new(
            config.world.date_worldgen_begins.0,
            config.world.date_worldgen_begins.1,
            config.world.date_worldgen_begins.2,
        );
        let end = SimDate::new(
            config.world.date_gameplay_begins.0,
            config.world.date_gameplay_begins.1,
            config.world.date_gameplay_begins.2,
        );
        assert!(start < end);
    }

    #[test]
    fn test_personality_config_heritability_in_range() {
        let config = PersonalityConfig::default();
        let traits = [
            &config.openness,
            &config.conscientiousness,
            &config.extroversion,
            &config.agreeableness,
            &config.neuroticism,
        ];
        for t in traits {
            assert!(
                (0.0..=1.0).contains(&t.heritability),
                "heritability {} out of range",
                t.heritability
            );
        }
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let config = Config::default();
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(
            deserialized.world.date_worldgen_begins,
            config.world.date_worldgen_begins
        );
        assert_eq!(
            deserialized.personality.openness.heritability,
            config.personality.openness.heritability
        );
    }

    #[test]
    fn test_routine_config_probabilities_valid() {
        let config = RoutineConfig::default();
        assert!((0.0..=1.0).contains(&config.chance_calls_in_sick));
        assert!((0.0..=1.0).contains(&config.chance_errand_vs_visit));
        assert!(config.chance_leaves_home_floor_day <= config.chance_leaves_home_cap_day);
    }
}
