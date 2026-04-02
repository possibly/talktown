use clap::Parser;
use talktown_core::config::Config;
use talktown_core::world::World;
use talktown_sim::simulation;

#[derive(Parser)]
#[command(name = "talktown-rs")]
#[command(about = "Procedural town simulation (Rust port of talktown)")]
struct Cli {
    /// Random seed for deterministic simulation
    #[arg(short, long, default_value_t = 42)]
    seed: u64,

    /// Run worldgen only (no gameplay)
    #[arg(long)]
    worldgen_only: bool,

    /// Number of hi-fi timesteps to simulate after worldgen
    #[arg(short, long, default_value_t = 10)]
    timesteps: u64,
}

fn main() {
    let cli = Cli::parse();

    println!("talktown-rs v0.1.0");
    println!("Seed: {}", cli.seed);

    let config = Config::default();
    let mut world = World::new(config, cli.seed);

    println!(
        "Starting worldgen from {} to {}...",
        world.date,
        world.gameplay_begins_date()
    );

    let stats = simulation::run_lofi_simulation(&mut world);
    println!(
        "Worldgen complete: {} timesteps ({} simulated)",
        stats.total_timesteps, stats.simulated_timesteps
    );
    println!("Population: {} persons", world.persons.len());
    println!("Businesses: {}", world.businesses.len());
    println!("Events: {}", world.events.len());

    if !cli.worldgen_only {
        println!("\nRunning {} hi-fi timesteps...", cli.timesteps);
        for _ in 0..cli.timesteps {
            simulation::run_hifi_timestep(&mut world);
        }
        println!("Simulation complete. Date: {}", world.date);
    }
}
