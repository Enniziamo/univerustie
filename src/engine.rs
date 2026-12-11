//! The simulation loop: real time in, million-years per physics sub-step out.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::chemistry::ChemistryEngine;
use crate::config::SimulationConfig;
use crate::ecology::{Biodiversity, Ecosystem};
use crate::gravity::Gravity;
use crate::monitor::UniverseMonitor;
use crate::spacetime::Spacetime;
use crate::storage::{CheckpointManager, EventLogger};
use crate::thermodynamics::Thermodynamics;
use crate::universe_rules::UniverseRules;
use crate::world::WorldState;

pub struct SimulationEngine {
    config: SimulationConfig,
    chemistry: ChemistryEngine,
    ecosystem: Ecosystem,
    last_cell_count: usize,
    extinction_logged: bool,
    last_neutron_star_count: usize,
}

impl SimulationEngine {
    pub fn new(config: &SimulationConfig, world: &WorldState) -> Self {
        Self {
            config: config.clone(),
            chemistry: ChemistryEngine::new(config.max_atoms),
            ecosystem: Ecosystem::new(config),
            last_cell_count: world.living_cell_count(),
            extinction_logged: false,
            last_neutron_star_count: world.neutron_star_count(),
        }
    }

    pub fn run(
        mut self,
        world: &mut WorldState,
        checkpoints: &CheckpointManager,
        logger: &mut EventLogger,
        monitor: &mut UniverseMonitor,
        running: &AtomicBool,
    ) {
        logger.log(world.age(), "Simulasyon motoru baslatildi.");

        let timer = Instant::now();
        let mut last_time = timer.elapsed().as_secs_f64();
        let mut save_accumulator = 0.0;

        while running.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(100));

            let current_time = timer.elapsed().as_secs_f64();
            let elapsed = current_time - last_time;
            last_time = current_time;

            if elapsed <= 0.0 {
                continue;
            }

            let mut simulation_delta = elapsed * self.config.time_scale;

            while simulation_delta > 0.0 {
                let step = simulation_delta.min(self.config.max_physics_step);

                self.step(world, step, logger);
                simulation_delta -= step;
            }

            monitor.publish(world, logger);

            save_accumulator += elapsed;

            if self.config.status_interval_ticks != 0
                && world.tick % self.config.status_interval_ticks == 0
            {
                print_status(world);
            }

            if self.config.auto_save
                && save_accumulator >= self.config.checkpoint_interval_seconds
            {
                checkpoints.save(world);
                save_accumulator = 0.0;
                logger.log(world.age(), "Otomatik kayit alindi.");
            }
        }

        logger.log(world.age(), "Simulasyon durdurma istegi alindi.");
        checkpoints.save(world);
        logger.log(world.age(), "Son durum kaydedildi.");
        print_status(world);
        monitor.publish(world, logger);
    }

    fn step(&mut self, world: &mut WorldState, dt: f64, logger: &mut EventLogger) {
        world.clock.advance(dt);
        world.tick += 1;

        Thermodynamics::update(world);
        Spacetime::update(world);

        Gravity::step(world, dt);
        update_celestial_bodies(world);
        self.chemistry.step(world, dt);
        self.ecosystem.step(world, dt);

        let epoch = UniverseRules::epoch_name(world.temperature);

        if epoch != world.epoch {
            world.epoch = epoch.to_string();
            logger.log(
                world.age(),
                format!(
                    "{}: {}",
                    epoch,
                    UniverseRules::describe(world.temperature)
                ),
            );
        }

        self.check_milestones(world, logger);
    }

    fn check_milestones(&mut self, world: &mut WorldState, logger: &mut EventLogger) {
        if !world.first_atoms_logged && world.living_atom_count() > 0 {
            world.first_atoms_logged = true;
            logger.log(
                world.age(),
                format!(
                    "Ilk atomlar olustu: {} atom.",
                    world.living_atom_count()
                ),
            );
        }

        if !world.first_molecule_logged && world.living_molecule_count() > 0 {
            world.first_molecule_logged = true;
            logger.log(
                world.age(),
                format!(
                    "Ilk molekuller sentezlendi: {} molekul.",
                    world.living_molecule_count()
                ),
            );
        }

        if !world.first_organic_logged && world.organic_molecule_count() > 0 {
            world.first_organic_logged = true;
            logger.log(
                world.age(),
                format!(
                    "Ilk organik bilesikler belirdi: {} molekul.",
                    world.organic_molecule_count()
                ),
            );
        }

        if !world.first_star_logged && world.star_count() > 0 {
            world.first_star_logged = true;
            logger.log(
                world.age(),
                format!(
                    "Yildiz sistemleri olustu: {} yildiz, {} gezegen.",
                    world.star_count(),
                    world.planet_count()
                ),
            );
        }

        if !world.first_planet_logged && world.habitable_planet_count() > 0 {
            world.first_planet_logged = true;

            if let Some(planet) = world.planets.iter().find(|planet| planet.is_habitable()) {
                logger.log(
                    world.age(),
                    format!(
                        "Yasanabilir gezegen bulundu: {} ({}, {:.0}K).",
                        planet.name,
                        planet.type_name(),
                        planet.surface_temperature_k
                    ),
                );
            }
        }

        let neutron = world.neutron_star_count();

        if !world.first_neutron_star_logged && neutron > 0 {
            world.first_neutron_star_logged = true;
            logger.log(
                world.age(),
                format!("Ilk notron yildizi gozlemlendi. Toplam: {neutron}."),
            );
        } else if neutron > self.last_neutron_star_count && world.first_neutron_star_logged {
            logger.log(
                world.age(),
                format!("Yeni notron yildizi olustu. Toplam: {neutron}."),
            );
        }

        self.last_neutron_star_count = neutron;

        if !world.first_black_hole_logged && !world.black_holes.is_empty() {
            world.first_black_hole_logged = true;

            let black_hole = &world.black_holes[0];
            logger.log(
                world.age(),
                format!("Ilk kara delik olustu. Kutle: {:.1}.", black_hole.mass),
            );
        }

        let cells = world.living_cell_count();

        if world.life_started && self.last_cell_count == 0 && cells > 0 {
            self.extinction_logged = false;
            logger.log(
                world.age(),
                format!(
                    "Yasam basladi: {} ilk hucre, {} tur.",
                    cells,
                    world.species_count()
                ),
            );
        }

        if world.life_started
            && self.last_cell_count > 0
            && cells == 0
            && !self.extinction_logged
        {
            self.extinction_logged = true;
            logger.log(
                world.age(),
                "Toplu yok olus: tum hucreler oldu.",
            );
        }

        self.last_cell_count = cells;
    }
}

fn update_celestial_bodies(world: &mut WorldState) {
    // Keep star positions stable for now; planets orbit their stars.
    let star_positions: std::collections::HashMap<i32, crate::vec3::Vec3> = world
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
}

pub fn print_status(world: &WorldState) {
    println!(
        "Tick {:6} | yas {:8.1} Myr | T {:8.1e} K | {:<15}",
        world.tick,
        world.age(),
        world.temperature,
        world.epoch
    );

    println!(
        "  madde {:4} | atom {:4} | molekul {:4} (organik {:3}) | yildiz {:3} (notron {:2}) | gezegen {:3} | kara delik {:2} | hucre {:4} | tur {:3}",
        world.living_matter_count(),
        world.living_atom_count(),
        world.living_molecule_count(),
        world.organic_molecule_count(),
        world.star_count(),
        world.neutron_star_count(),
        world.planet_count(),
        world.black_holes.len(),
        world.living_cell_count(),
        world.species_count()
    );

    if world.life_started {
        println!(
            "  {} | su {:.2} O2 {:.2} kaynak {:.0}",
            Biodiversity::report(world),
            world.environment.water,
            world.environment.oxygen,
            world.environment.resource_level
        );
    }
}
