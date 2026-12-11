//! `univerustie` — a deterministic BlackHole Universe simulation.
//!
//! The program owns the simulation loop, writes SQLite checkpoints and event
//! history, and serves a read-only localhost dashboard.

// The port keeps the reference model's full helper surface (energy, entropy,
// alternate constructors, and so on), even where the current loop does not
// exercise every helper.
#![allow(dead_code)]

mod atom;
mod bigbang;
mod biology;
mod blackhole;
mod cell;
mod chemistry;
mod clock;
mod config;
mod dna;
mod ecology;
mod energy;
mod engine;
mod environment;
mod evolution;
mod gravity;
mod matter;
mod molecule;
mod monitor;
mod planet;
mod population;
mod random;
mod server;
mod spacetime;
mod star;
mod storage;
mod thermodynamics;
mod universe_rules;
mod vec3;
mod world;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use bigbang::BigBang;
use config::SimulationConfig;
use engine::SimulationEngine;
use monitor::UniverseMonitor;
use storage::{CheckpointManager, EventLogger, UniverseDatabase};

fn main() {
    let config = SimulationConfig::default();

    let database = match UniverseDatabase::new("universe.db") {
        Ok(database) => database,
        Err(error) => {
            eprintln!("Could not open universe.db: {error}");
            std::process::exit(1);
        }
    };

    let checkpoints = CheckpointManager::new(&database);
    let loaded = checkpoints.load(&config);
    let resumed = loaded.is_some();
    let mut world = loaded.unwrap_or_else(|| BigBang::create(&config));

    let mut logger = EventLogger::new(&database);

    if resumed {
        logger.log(
            world.age(),
            format!(
                "Saved universe resumed. Age: {:.1} Myr, Tick: {}.",
                world.age(),
                world.tick
            ),
        );
    } else {
        logger.log(world.age(), BigBang::announcement(&world));
    }

    let mut monitor = UniverseMonitor::new(&world, &logger);
    let running = Arc::new(AtomicBool::new(true));

    {
        let running = running.clone();

        let _ = ctrlc::set_handler(move || {
            running.store(false, Ordering::SeqCst);
        });
    }

    let mut web_handle = None;

    if config.enable_web_dashboard {
        match server::start(config.web_port, monitor.shared()) {
            Some((port, handle)) => {
                if port != config.web_port {
                    println!(
                        "Port {} is busy; dashboard moved to {}.",
                        config.web_port, port
                    );
                }

                println!("Web panel: http://127.0.0.1:{port}");
                web_handle = Some(handle);
            }
            None => {
                eprintln!(
                    "Web dashboard could not bind to ports {}-{}.",
                    config.web_port,
                    config.web_port.saturating_add(9)
                );
            }
        }
    }

    println!("BLACKHOLE UNIVERSE v0.3 (Rust)");
    println!("=================================");

    if resumed {
        println!(
            "Resumed universe: age {:.1} Myr, tick {}.",
            world.age(),
            world.tick
        );
    } else {
        println!("{}", BigBang::announcement(&world));
    }

    println!("Press Ctrl+C to stop.");

    let engine = SimulationEngine::new(&config, &world);
    engine.run(&mut world, &checkpoints, &mut logger, &mut monitor, &running);

    // The dashboard listener blocks on I/O; dropping the handle lets the
    // process exit cleanly after the final checkpoint.
    drop(web_handle);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_fixed_steps(config: &SimulationConfig, ticks: usize) -> world::WorldState {
        let mut world = BigBang::create(config);
        let chemistry = chemistry::ChemistryEngine::new(config.max_atoms);
        let ecosystem = ecology::Ecosystem::new(config);

        for _ in 0..ticks {
            world.clock.advance(1.0);
            world.tick += 1;

            thermodynamics::Thermodynamics::update(&mut world);
            spacetime::Spacetime::update(&mut world);
            gravity::Gravity::step(&mut world, 1.0);

            let star_positions: std::collections::HashMap<i32, vec3::Vec3> = world
                .stars
                .iter()
                .filter(|star| star.alive)
                .map(|star| (star.id, star.position))
                .collect();
            let age = world.age();

            for planet in &mut world.planets {
                if let Some(position) = star_positions.get(&planet.star_id) {
                    planet.update_orbit(age, *position);
                }
            }

            chemistry.step(&mut world, 1.0);
            ecosystem.step(&mut world, 1.0);
        }

        world
    }

    #[test]
    fn fixed_seed_replays_deterministically() {
        let config = SimulationConfig::default();

        let first = run_fixed_steps(&config, 260);
        let second = run_fixed_steps(&config, 260);

        assert_eq!(first.tick, second.tick);
        assert_eq!(first.random.state(), second.random.state());
        assert_eq!(first.living_atom_count(), second.living_atom_count());
        assert_eq!(first.living_molecule_count(), second.living_molecule_count());
        assert_eq!(first.living_cell_count(), second.living_cell_count());
        assert_eq!(first.populations.len(), second.populations.len());
        assert_eq!(first.planets.len(), second.planets.len());
    }
}
