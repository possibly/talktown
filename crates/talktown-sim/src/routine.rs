use talktown_core::config::RoutineConfig;
use talktown_core::date::TimeOfDay;
use talktown_core::rng::SimRng;

/// What a person decided to do this timestep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Activity {
    Work,
    School,
    Home,
    Errand(ServiceType),
    Visit(VisitTarget),
}

/// Type of service being sought on an errand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ServiceType {
    BakedGoods,
    Dairy,
    Meat,
    Clothes,
    Banking,
    Furniture,
    Haircut,
    Restaurant,
    Park,
    Medicine,
    Shoes,
    Tools,
    Insurance,
    Jewelry,
    Confections,
    Bar,
    Dentist,
    Eyeglasses,
    Cemetery,
    Tattoo,
}

/// Who to visit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VisitTarget {
    Neighbor,
    Friend,
    ImmediateFamily,
    ExtendedFamily,
}

/// Decide what a person does during a timestep.
pub fn decide_activity(
    rng: &mut SimRng,
    config: &RoutineConfig,
    is_employed: bool,
    is_child: bool,
    is_sick: bool,
    has_day_off: bool,
    has_kids_at_home: bool,
    extroversion: f64,
    time_of_day: TimeOfDay,
) -> Activity {
    // Children go to school during the day, home at night
    if is_child {
        return match time_of_day {
            TimeOfDay::Day => Activity::School,
            TimeOfDay::Night => Activity::Home,
        };
    }

    // Employed and not sick/day off -> work
    if is_employed && !is_sick && !has_day_off {
        return Activity::Work;
    }

    // Sick day - small chance of going out
    if is_sick && !rng.chance(config.chance_leaves_home_sick_day) {
        return Activity::Home;
    }

    // Decide whether to leave home based on extroversion
    let (floor, cap) = match time_of_day {
        TimeOfDay::Day => (
            config.chance_leaves_home_floor_day,
            config.chance_leaves_home_cap_day,
        ),
        TimeOfDay::Night => (
            config.chance_leaves_home_floor_night,
            config.chance_leaves_home_cap_night,
        ),
    };

    let mut chance = extroversion.clamp(floor, cap);
    if has_kids_at_home {
        chance *= config.chance_leaves_home_multiplier_kids;
    }

    if !rng.chance(chance) {
        return Activity::Home;
    }

    // Going out: errand or visit?
    if rng.chance(config.chance_errand_vs_visit) {
        Activity::Errand(choose_errand(rng))
    } else {
        Activity::Visit(choose_visit_target(rng))
    }
}

fn choose_errand(rng: &mut SimRng) -> ServiceType {
    // Weighted selection matching Python's relative_frequencies_of_errands_for_service_types
    let options = [
        (3.0, ServiceType::BakedGoods),
        (3.0, ServiceType::Dairy),
        (3.0, ServiceType::Meat),
        (2.5, ServiceType::Clothes),
        (2.0, ServiceType::Banking),
        (2.0, ServiceType::Furniture),
        (2.0, ServiceType::Haircut),
        (2.0, ServiceType::Restaurant),
        (2.0, ServiceType::Park),
        (1.5, ServiceType::Medicine),
        (1.5, ServiceType::Shoes),
        (1.5, ServiceType::Tools),
        (1.0, ServiceType::Insurance),
        (1.0, ServiceType::Jewelry),
        (0.5, ServiceType::Confections),
        (0.25, ServiceType::Bar),
        (0.25, ServiceType::Dentist),
        (0.15, ServiceType::Eyeglasses),
        (0.1, ServiceType::Cemetery),
        (0.1, ServiceType::Tattoo),
    ];

    let total: f64 = options.iter().map(|(w, _)| w).sum();
    let mut roll = rng.random() * total;

    for (weight, service) in &options {
        roll -= weight;
        if roll <= 0.0 {
            return *service;
        }
    }
    ServiceType::Restaurant // Fallback
}

fn choose_visit_target(rng: &mut SimRng) -> VisitTarget {
    let roll = rng.random();
    if roll < 0.35 {
        VisitTarget::Neighbor
    } else if roll < 0.65 {
        VisitTarget::Friend
    } else if roll < 0.9 {
        VisitTarget::ImmediateFamily
    } else {
        VisitTarget::ExtendedFamily
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_child_goes_to_school_during_day() {
        let mut rng = SimRng::new(42);
        let config = RoutineConfig::default();
        let activity = decide_activity(
            &mut rng, &config, false, true, false, false, false, 0.5, TimeOfDay::Day,
        );
        assert_eq!(activity, Activity::School);
    }

    #[test]
    fn test_child_goes_home_at_night() {
        let mut rng = SimRng::new(42);
        let config = RoutineConfig::default();
        let activity = decide_activity(
            &mut rng, &config, false, true, false, false, false, 0.5, TimeOfDay::Night,
        );
        assert_eq!(activity, Activity::Home);
    }

    #[test]
    fn test_employed_goes_to_work() {
        let mut rng = SimRng::new(42);
        let config = RoutineConfig::default();
        let activity = decide_activity(
            &mut rng, &config, true, false, false, false, false, 0.5, TimeOfDay::Day,
        );
        assert_eq!(activity, Activity::Work);
    }

    #[test]
    fn test_sick_usually_stays_home() {
        let config = RoutineConfig::default();
        let mut home_count = 0;
        for seed in 0..100 {
            let mut rng = SimRng::new(seed);
            let activity = decide_activity(
                &mut rng, &config, false, false, true, false, false, 0.5, TimeOfDay::Day,
            );
            if activity == Activity::Home {
                home_count += 1;
            }
        }
        // With 5% chance to leave, ~95% should stay home
        assert!(home_count > 80, "home_count was {}", home_count);
    }

    #[test]
    fn test_extrovert_leaves_home_more() {
        let config = RoutineConfig::default();
        let mut extro_left = 0;
        let mut intro_left = 0;
        for seed in 0..200 {
            let mut rng1 = SimRng::new(seed);
            let mut rng2 = SimRng::new(seed);
            let a1 = decide_activity(
                &mut rng1, &config, false, false, false, false, false, 0.9, TimeOfDay::Day,
            );
            let a2 = decide_activity(
                &mut rng2, &config, false, false, false, false, false, 0.1, TimeOfDay::Day,
            );
            if a1 != Activity::Home {
                extro_left += 1;
            }
            if a2 != Activity::Home {
                intro_left += 1;
            }
        }
        assert!(
            extro_left > intro_left,
            "extro_left={}, intro_left={}",
            extro_left,
            intro_left
        );
    }

    #[test]
    fn test_errand_selection_covers_all_types() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..10000 {
            let mut rng = SimRng::new(seed);
            seen.insert(choose_errand(&mut rng));
        }
        // Should see most types with enough samples
        assert!(seen.len() >= 15, "Only saw {} types", seen.len());
    }

    #[test]
    fn test_visit_target_distribution() {
        let mut counts = std::collections::HashMap::new();
        for seed in 0..10000 {
            let mut rng = SimRng::new(seed);
            let target = choose_visit_target(&mut rng);
            *counts.entry(target).or_insert(0) += 1;
        }
        assert!(counts.contains_key(&VisitTarget::Neighbor));
        assert!(counts.contains_key(&VisitTarget::Friend));
        assert!(counts.contains_key(&VisitTarget::ImmediateFamily));
        assert!(counts.contains_key(&VisitTarget::ExtendedFamily));
    }
}
