use talktown_core::config::PersonalityConfig;
use talktown_core::rng::SimRng;

use serde::{Deserialize, Serialize};

/// Big Five personality model.
/// Values range from -1.0 to 1.0.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Personality {
    pub openness: f64,
    pub conscientiousness: f64,
    pub extroversion: f64,
    pub agreeableness: f64,
    pub neuroticism: f64,
}

impl Personality {
    /// Generate a random personality from population distributions.
    pub fn generate(rng: &mut SimRng, config: &PersonalityConfig) -> Self {
        Self {
            openness: rng.normal_clamped(config.openness.mean, config.openness.std_dev, -1.0, 1.0),
            conscientiousness: rng.normal_clamped(
                config.conscientiousness.mean,
                config.conscientiousness.std_dev,
                -1.0,
                1.0,
            ),
            extroversion: rng.normal_clamped(
                config.extroversion.mean,
                config.extroversion.std_dev,
                -1.0,
                1.0,
            ),
            agreeableness: rng.normal_clamped(
                config.agreeableness.mean,
                config.agreeableness.std_dev,
                -1.0,
                1.0,
            ),
            neuroticism: rng.normal_clamped(
                config.neuroticism.mean,
                config.neuroticism.std_dev,
                -1.0,
                1.0,
            ),
        }
    }

    /// Inherit personality from two parents with heritability and random variation.
    pub fn inherit(
        rng: &mut SimRng,
        parent_a: &Personality,
        parent_b: &Personality,
        config: &PersonalityConfig,
    ) -> Self {
        Self {
            openness: Self::inherit_trait(
                rng,
                parent_a.openness,
                parent_b.openness,
                &config.openness,
            ),
            conscientiousness: Self::inherit_trait(
                rng,
                parent_a.conscientiousness,
                parent_b.conscientiousness,
                &config.conscientiousness,
            ),
            extroversion: Self::inherit_trait(
                rng,
                parent_a.extroversion,
                parent_b.extroversion,
                &config.extroversion,
            ),
            agreeableness: Self::inherit_trait(
                rng,
                parent_a.agreeableness,
                parent_b.agreeableness,
                &config.agreeableness,
            ),
            neuroticism: Self::inherit_trait(
                rng,
                parent_a.neuroticism,
                parent_b.neuroticism,
                &config.neuroticism,
            ),
        }
    }

    fn inherit_trait(
        rng: &mut SimRng,
        parent_a_val: f64,
        parent_b_val: f64,
        trait_config: &talktown_core::config::TraitConfig,
    ) -> f64 {
        let parent_avg = (parent_a_val + parent_b_val) / 2.0;
        // Blend between parent average and random population value based on heritability
        let random_component = rng.normal(trait_config.mean, trait_config.std_dev);
        let h = trait_config.heritability;
        let value = h * parent_avg + (1.0 - h) * random_component;
        value.clamp(-1.0, 1.0)
    }

    // Composite personality traits (from Python's personality.py)

    /// High extroversion + high agreeableness - low neuroticism
    pub fn gregariousness(&self) -> f64 {
        ((self.extroversion + self.agreeableness - self.neuroticism) / 3.0).clamp(-1.0, 1.0)
    }

    /// Low extroversion - low agreeableness + high conscientiousness
    pub fn coldness(&self) -> f64 {
        ((-self.extroversion - self.agreeableness + self.conscientiousness) / 3.0).clamp(-1.0, 1.0)
    }

    /// Whether trait is "high" (positive).
    pub fn is_high(value: f64) -> bool {
        value > 0.0
    }

    /// Whether trait is "low" (negative).
    pub fn is_low(value: f64) -> bool {
        value < 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use talktown_core::config::PersonalityConfig;
    use talktown_core::rng::SimRng;

    #[test]
    fn test_generate_personality_in_range() {
        let mut rng = SimRng::new(42);
        let config = PersonalityConfig::default();
        for _ in 0..100 {
            let p = Personality::generate(&mut rng, &config);
            assert!((-1.0..=1.0).contains(&p.openness));
            assert!((-1.0..=1.0).contains(&p.conscientiousness));
            assert!((-1.0..=1.0).contains(&p.extroversion));
            assert!((-1.0..=1.0).contains(&p.agreeableness));
            assert!((-1.0..=1.0).contains(&p.neuroticism));
        }
    }

    #[test]
    fn test_generate_deterministic() {
        let config = PersonalityConfig::default();
        let p1 = Personality::generate(&mut SimRng::new(42), &config);
        let p2 = Personality::generate(&mut SimRng::new(42), &config);
        assert_eq!(p1.openness, p2.openness);
        assert_eq!(p1.extroversion, p2.extroversion);
    }

    #[test]
    fn test_inherit_personality_in_range() {
        let mut rng = SimRng::new(42);
        let config = PersonalityConfig::default();
        let parent_a = Personality {
            openness: 0.8,
            conscientiousness: -0.5,
            extroversion: 0.3,
            agreeableness: 0.7,
            neuroticism: -0.2,
        };
        let parent_b = Personality {
            openness: -0.3,
            conscientiousness: 0.6,
            extroversion: -0.1,
            agreeableness: -0.4,
            neuroticism: 0.9,
        };
        for _ in 0..100 {
            let child = Personality::inherit(&mut rng, &parent_a, &parent_b, &config);
            assert!((-1.0..=1.0).contains(&child.openness));
            assert!((-1.0..=1.0).contains(&child.conscientiousness));
            assert!((-1.0..=1.0).contains(&child.extroversion));
            assert!((-1.0..=1.0).contains(&child.agreeableness));
            assert!((-1.0..=1.0).contains(&child.neuroticism));
        }
    }

    #[test]
    fn test_inherit_tends_toward_parents() {
        let config = PersonalityConfig::default();
        // Both parents have very high openness
        let parent = Personality {
            openness: 0.9,
            conscientiousness: 0.9,
            extroversion: 0.9,
            agreeableness: 0.9,
            neuroticism: 0.9,
        };
        let mut total_openness = 0.0;
        let n = 1000;
        let mut rng = SimRng::new(42);
        for _ in 0..n {
            let child = Personality::inherit(&mut rng, &parent, &parent, &config);
            total_openness += child.openness;
        }
        let avg = total_openness / n as f64;
        // Children should tend positive (toward parents)
        assert!(avg > 0.2, "avg openness was {}", avg);
    }

    #[test]
    fn test_gregariousness() {
        let p = Personality {
            openness: 0.0,
            conscientiousness: 0.0,
            extroversion: 0.9,
            agreeableness: 0.9,
            neuroticism: -0.9,
        };
        assert!(p.gregariousness() > 0.5);
    }

    #[test]
    fn test_coldness() {
        let p = Personality {
            openness: 0.0,
            conscientiousness: 0.9,
            extroversion: -0.9,
            agreeableness: -0.9,
            neuroticism: 0.0,
        };
        assert!(p.coldness() > 0.5);
    }

    #[test]
    fn test_is_high_low() {
        assert!(Personality::is_high(0.5));
        assert!(!Personality::is_high(-0.5));
        assert!(Personality::is_low(-0.5));
        assert!(!Personality::is_low(0.5));
    }
}
