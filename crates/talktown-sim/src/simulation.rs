use talktown_core::world::World;

/// Simulation statistics for tracking progress.
#[derive(Debug, Clone, Default)]
pub struct SimStats {
    pub total_timesteps: u64,
    pub simulated_timesteps: u64,
    pub total_persons_born: u64,
    pub total_deaths: u64,
    pub total_businesses_founded: u64,
    pub total_events: u64,
}

/// Run the low-fidelity simulation (worldgen phase).
/// This sparsely samples timesteps from 1839-1979 to build town history.
pub fn run_lofi_simulation(world: &mut World) -> SimStats {
    let mut stats = SimStats::default();
    let gameplay_date = world.gameplay_begins_date();

    while world.date < gameplay_date {
        stats.total_timesteps += 1;

        // Only simulate a fraction of timesteps (matching Python's 0.5% = ~3.6/year)
        if world.rng.chance(world.config.world.chance_of_timestep_being_simulated) {
            stats.simulated_timesteps += 1;
            // In full implementation, this would:
            // 1. Age people (check birthdays)
            // 2. Process life events (births, deaths, marriages)
            // 3. Handle business operations (hiring, firing, founding, closing)
            // 4. Update relationships
        }

        world.advance_time();
    }

    stats.total_events = world.events.len() as u64;
    stats
}

/// Run the high-fidelity simulation (gameplay phase).
/// Every timestep is simulated with full detail.
pub fn run_hifi_timestep(world: &mut World) -> Vec<String> {
    let mut log = Vec::new();

    // 1. Generate random number for this timestep (used for deterministic decisions)
    let _timestep_random = world.rng.random();

    // 2. Process daily routines for all living persons
    // (In full implementation: decide_activity for each person, move them)

    // 3. Process encounters at shared locations
    // (In full implementation: people at same location may converse)

    // 4. Advance time
    world.advance_time();
    log.push(format!("Advanced to {}", world.date));

    log
}

#[cfg(test)]
mod tests {
    use super::*;
    use talktown_core::config::Config;

    #[test]
    fn test_lofi_simulation_runs() {
        let mut world = World::new(Config::default(), 42);
        let stats = run_lofi_simulation(&mut world);
        assert!(stats.total_timesteps > 0);
        assert!(stats.simulated_timesteps > 0);
        // Should have advanced to gameplay date
        assert!(world.worldgen_complete());
    }

    #[test]
    fn test_lofi_simulation_deterministic() {
        let mut w1 = World::new(Config::default(), 42);
        let mut w2 = World::new(Config::default(), 42);
        let s1 = run_lofi_simulation(&mut w1);
        let s2 = run_lofi_simulation(&mut w2);
        assert_eq!(s1.total_timesteps, s2.total_timesteps);
        assert_eq!(s1.simulated_timesteps, s2.simulated_timesteps);
    }

    #[test]
    fn test_lofi_simulated_fraction() {
        let mut world = World::new(Config::default(), 42);
        let stats = run_lofi_simulation(&mut world);
        // With 0.5% chance, should simulate roughly 0.5% of timesteps
        let fraction = stats.simulated_timesteps as f64 / stats.total_timesteps as f64;
        assert!(
            fraction > 0.002 && fraction < 0.01,
            "fraction was {}",
            fraction
        );
    }

    #[test]
    fn test_hifi_timestep_advances_time() {
        let mut world = World::new(Config::default(), 42);
        let initial_date = world.date;
        run_hifi_timestep(&mut world);
        assert_ne!(world.date, initial_date);
    }

    #[test]
    fn test_hifi_timestep_returns_log() {
        let mut world = World::new(Config::default(), 42);
        let log = run_hifi_timestep(&mut world);
        assert!(!log.is_empty());
        assert!(log[0].contains("Advanced to"));
    }
}
