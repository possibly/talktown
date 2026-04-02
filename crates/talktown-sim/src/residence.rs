use talktown_core::entity::PersonId;
use talktown_core::rng::SimRng;
use talktown_core::world::Dwelling;

/// Check if a dwelling's door is locked based on occupants' neuroticism.
pub fn is_door_locked(
    rng: &mut SimRng,
    dwelling: &Dwelling,
    neuroticism_of: impl Fn(PersonId) -> f64,
    is_daytime: bool,
) -> bool {
    if dwelling.residents.is_empty() {
        return true; // Empty homes are locked
    }

    if is_daytime {
        // During day: locked if no one home, based on most neurotic resident
        let max_neuroticism = dwelling
            .residents
            .iter()
            .map(|&p| neuroticism_of(p))
            .fold(0.0f64, f64::max);
        rng.chance(max_neuroticism.max(0.0))
    } else {
        // At night: locked based on most neurotic owner
        let max_neuroticism = dwelling
            .owners
            .iter()
            .map(|&p| neuroticism_of(p))
            .fold(0.0f64, f64::max);
        rng.chance(max_neuroticism.max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use talktown_core::config::Config;
    use talktown_core::world::*;

    #[test]
    fn test_empty_home_is_locked() {
        let mut rng = SimRng::new(42);
        let dwelling = Dwelling {
            dwelling_type: DwellingType::House,
            lot: None,
            address: None,
            residents: vec![],
            owners: vec![],
        };
        assert!(is_door_locked(&mut rng, &dwelling, |_| 0.0, true));
    }

    #[test]
    fn test_neurotic_resident_locks_door_more() {
        let mut world = World::new(Config::default(), 42);
        let p = world.spawn_person(PersonCore {
            first_name: talktown_core::name::Name::new("Test"),
            middle_name: None,
            last_name: talktown_core::name::Name::new("Person"),
            suffix: None,
            sex: Sex::Male,
            birth_date: world.date,
            death_date: None,
            alive: true,
            home: None,
            money: 0,
        });

        let dwelling = Dwelling {
            dwelling_type: DwellingType::House,
            lot: None,
            address: None,
            residents: vec![p],
            owners: vec![p],
        };

        // High neuroticism -> higher chance of locking
        let mut locked_neurotic = 0;
        let mut locked_calm = 0;
        for seed in 0..1000 {
            let mut rng1 = SimRng::new(seed);
            let mut rng2 = SimRng::new(seed);
            if is_door_locked(&mut rng1, &dwelling, |_| 0.9, true) {
                locked_neurotic += 1;
            }
            if is_door_locked(&mut rng2, &dwelling, |_| 0.1, true) {
                locked_calm += 1;
            }
        }
        assert!(locked_neurotic > locked_calm);
    }
}
