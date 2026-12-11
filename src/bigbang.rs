//! The Big Bang: creates a universe from nothing.

use crate::config::SimulationConfig;
use crate::matter::{Matter, MatterKind};
use crate::planet::Planet;
use crate::star::Star;
use crate::thermodynamics::Thermodynamics;
use crate::universe_rules::UniverseRules;
use crate::vec3::Vec3;
use crate::world::WorldState;

pub struct BigBang;

impl BigBang {
    pub fn create(config: &SimulationConfig) -> WorldState {
        let random = crate::random::RandomManager::new(config.seed);

        let mut world = WorldState {
            random,
            clock: crate::clock::SimulationClock::new(config.initial_time),
            temperature: Thermodynamics::temperature_at(config.initial_time),
            scale_factor: crate::spacetime::Spacetime::scale_factor_at(config.initial_time),
            environment: crate::environment::Environment {
                carrying_capacity: config.carrying_capacity as f64,
                resource_level: 0.0,
                water: 0.55,
                oxygen: 0.0,
                ..crate::environment::Environment::default()
            },
            ..WorldState::default()
        };

        world.epoch = UniverseRules::epoch_name(world.temperature).to_string();

        for _ in 0..config.initial_matter_count {
            let id = world.new_id();
            world.matter.push(Matter {
                id,
                kind: MatterKind::Gas,
                mass: world.random.range(0.6, 1.8),
                position: world.random.point_in_sphere(config.initial_universe_radius),
                velocity: Vec3::new(
                    world.random.gaussian() * 0.04,
                    world.random.gaussian() * 0.04,
                    world.random.gaussian() * 0.04,
                ),
                alive: true,
            });
        }

        // Dense seeds for gravity: the cores of the first stars / black holes.
        for _ in 0..10 {
            let id = world.new_id();
            world.matter.push(Matter {
                id,
                kind: MatterKind::Star,
                mass: world.random.range(4.0, 9.0),
                position: world
                    .random
                    .point_in_sphere(config.initial_universe_radius * 0.5),
                velocity: Vec3::new(
                    world.random.gaussian() * 0.02,
                    world.random.gaussian() * 0.02,
                    world.random.gaussian() * 0.02,
                ),
                alive: true,
            });
        }

        create_star_systems(&mut world, config);

        world
    }

    pub fn announcement(world: &WorldState) -> String {
        format!(
            "Buyuk Patlama gerceklesti. Sicaklik {:.2e} K, {} madde parcacigi, {} yildiz, {} gezegen.",
            world.temperature,
            world.living_matter_count(),
            world.star_count(),
            world.planet_count()
        )
    }
}

/// Creates the initial star systems and their planets. Also used when loading
/// a checkpoint that predates celestial bodies.
pub fn create_star_systems(world: &mut WorldState, config: &SimulationConfig) {
    let star_count = config.initial_star_count.clamp(6, 40);

    for _ in 0..star_count {
        let star_id = world.new_id();
        let star = Star::create(
            &mut world.random,
            star_id,
            config.initial_universe_radius * 0.8,
        );

        let planet_count = world.random.next_int(2, 7);

        for p in 0..planet_count {
            let planet_id = world.new_id();
            let planet = Planet::create(
                &mut world.random,
                planet_id,
                &star,
                p,
                star.surface_temperature_k,
            );
            world.planets.push(planet);
        }

        world.stars.push(star);
    }
}
