use rand::prelude::*;
use rand_chacha::ChaCha8Rng;

/// Seeded RNG wrapper for deterministic simulation.
/// Same seed always produces the same simulation run.
pub struct SimRng {
    rng: ChaCha8Rng,
    seed: u64,
}

impl SimRng {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
            seed,
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Random f64 in [0, 1), matching Python's random.random().
    pub fn random(&mut self) -> f64 {
        self.rng.gen()
    }

    /// Random bool with given probability of true.
    pub fn chance(&mut self, probability: f64) -> bool {
        self.random() < probability
    }

    /// Random integer in [low, high] inclusive.
    pub fn range_inclusive(&mut self, low: i32, high: i32) -> i32 {
        self.rng.gen_range(low..=high)
    }

    /// Choose a random element from a slice.
    pub fn choose<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            let idx = self.rng.gen_range(0..items.len());
            Some(&items[idx])
        }
    }

    /// Generate a normally distributed value with given mean and std dev.
    /// Uses Box-Muller transform.
    pub fn normal(&mut self, mean: f64, std_dev: f64) -> f64 {
        let u1: f64 = self.random();
        let u2: f64 = self.random();
        let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
        mean + std_dev * z
    }

    /// Clamp a value to [min, max].
    pub fn normal_clamped(&mut self, mean: f64, std_dev: f64, min: f64, max: f64) -> f64 {
        self.normal(mean, std_dev).clamp(min, max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deterministic_same_seed() {
        let mut rng1 = SimRng::new(42);
        let mut rng2 = SimRng::new(42);
        let vals1: Vec<f64> = (0..100).map(|_| rng1.random()).collect();
        let vals2: Vec<f64> = (0..100).map(|_| rng2.random()).collect();
        assert_eq!(vals1, vals2);
    }

    #[test]
    fn test_different_seeds_differ() {
        let mut rng1 = SimRng::new(42);
        let mut rng2 = SimRng::new(99);
        let v1 = rng1.random();
        let v2 = rng2.random();
        assert_ne!(v1, v2);
    }

    #[test]
    fn test_random_in_range() {
        let mut rng = SimRng::new(42);
        for _ in 0..1000 {
            let v = rng.random();
            assert!((0.0..1.0).contains(&v));
        }
    }

    #[test]
    fn test_chance() {
        let mut rng = SimRng::new(42);
        // With probability 1.0, always true
        assert!(rng.chance(1.0));
        // With probability 0.0, always false
        assert!(!rng.chance(0.0));
    }

    #[test]
    fn test_range_inclusive() {
        let mut rng = SimRng::new(42);
        for _ in 0..1000 {
            let v = rng.range_inclusive(1, 10);
            assert!((1..=10).contains(&v));
        }
    }

    #[test]
    fn test_choose() {
        let mut rng = SimRng::new(42);
        let items = vec!["a", "b", "c"];
        let choice = rng.choose(&items);
        assert!(choice.is_some());
        assert!(items.contains(choice.unwrap()));
    }

    #[test]
    fn test_choose_empty() {
        let mut rng = SimRng::new(42);
        let items: Vec<i32> = vec![];
        assert!(rng.choose(&items).is_none());
    }

    #[test]
    fn test_normal_distribution_mean() {
        let mut rng = SimRng::new(42);
        let n = 10000;
        let sum: f64 = (0..n).map(|_| rng.normal(0.0, 1.0)).sum();
        let mean = sum / n as f64;
        // Mean should be close to 0
        assert!(mean.abs() < 0.1, "mean was {}", mean);
    }

    #[test]
    fn test_normal_clamped() {
        let mut rng = SimRng::new(42);
        for _ in 0..1000 {
            let v = rng.normal_clamped(0.0, 1.0, -1.0, 1.0);
            assert!((-1.0..=1.0).contains(&v));
        }
    }

    #[test]
    fn test_seed_accessor() {
        let rng = SimRng::new(42);
        assert_eq!(rng.seed(), 42);
    }
}
