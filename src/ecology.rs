//! Planet-aware ecosystem, food chain and biodiversity statistics.

use crate::biology::{Metabolism, Reproduction};
use crate::cell::Cell;
use crate::config::SimulationConfig;
use crate::dna::DNA;
use crate::evolution::{Adaptation, Genetics, NaturalSelection};
use crate::planet::Planet;
use crate::population::Population;
use crate::universe_rules::{LIFE_TEMPERATURE, MIN_ORGANIC_FOR_LIFE};
use crate::vec3::Vec3;
use crate::world::WorldState;
use std::collections::HashMap;

pub struct Ecosystem {
    config: SimulationConfig,
}

impl Ecosystem {
    pub fn new(config: &SimulationConfig) -> Self {
        Self {
            config: config.clone(),
        }
    }

    pub fn step(&self, world: &mut WorldState, dt: f64) {
        update_environment(world, dt);
        update_planets(world, dt);

        if !world.life_started {
            self.try_start_life(world);

            if !world.life_started {
                return;
            }
        }

        // Snapshot living indices so reproduction can append safely.
        let snapshot: Vec<usize> = (0..world.cells.len())
            .filter(|index| world.cells[*index].alive)
            .collect();

        for index in snapshot {
            if !world.cells[index].alive {
                continue;
            }

            let planet = resolve_planet(world, world.cells[index].planet_id).cloned();

            if let Some(planet) = &planet {
                // Keep cells loosely anchored near their planet.
                let offset = world.cells[index].position - planet.position;
                world.cells[index].position =
                    planet.position + clamp_offset(offset, 2.5);
            }

            Metabolism::process(index, world, dt, planet.as_ref());

            if !world.cells[index].alive {
                continue;
            }

            Adaptation::apply(index, world, dt);

            if !world.cells[index].alive {
                continue;
            }

            // Predation only among same-planet cells (enforced in FoodChain).
            FoodChain::try_predate(index, world, dt);
        }

        let cell_count = world.cells.len();
        let mut newborns = Vec::new();

        for index in 0..cell_count {
            if !world.cells[index].alive {
                continue;
            }

            if let Some(mut child) = Reproduction::try_divide(index, world, dt) {
                // Inherit the planet and place near the parent.
                child.planet_id = world.cells[index].planet_id;
                let parent_position = world.cells[index].position;
                child.position = parent_position
                    + Vec3::new(
                        world.random.gaussian() * 0.2,
                        world.random.gaussian() * 0.2,
                        world.random.gaussian() * 0.2,
                    );
                newborns.push(child);
            }
        }

        if !newborns.is_empty() {
            world.cells.extend(newborns);
        }

        NaturalSelection::apply(world, dt);

        world.populations = Population::build(&world.cells, &world.planets);

        // Update life markers per planet.
        for planet in &mut world.planets {
            planet.has_life = world
                .cells
                .iter()
                .any(|cell| cell.alive && cell.planet_id == planet.id);
        }
    }

    fn try_start_life(&self, world: &mut WorldState) {
        if !self.config.enable_life {
            return;
        }

        if world.temperature > LIFE_TEMPERATURE {
            return;
        }

        if (world.organic_molecule_count() as f64) < MIN_ORGANIC_FOR_LIFE {
            return;
        }

        let mut candidates: Vec<usize> = world
            .planets
            .iter()
            .enumerate()
            .filter(|(_, planet)| planet.is_habitable())
            .map(|(index, _)| index)
            .collect();

        candidates.sort_by(|a, b| {
            world.planets[*b]
                .habitability_score()
                .partial_cmp(&world.planets[*a].habitability_score())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        candidates.truncate(3);

        // Fallback: if no planets exist yet, keep the old global life behavior.
        if candidates.is_empty() {
            if !world.planets.is_empty() {
                // Planets exist but none are habitable yet.
                return;
            }

            seed_cells(world, 0, Vec3::zero(), 24);
            world.life_started = true;
            world.populations = Population::build(&world.cells, &world.planets);
            return;
        }

        let mut seeded = 0;

        for index in candidates {
            let planet_id = world.planets[index].id;
            let position = world.planets[index].position;
            // Slightly different initial mix per planet.
            let count = 18 + world.random.next_int(0, 14);
            seed_cells(world, planet_id, position, count);
            seeded += 1;
        }

        if seeded > 0 {
            world.environment.resource_level = world.environment.resource_level.max(250.0);
            world.life_started = true;
            world.populations = Population::build(&world.cells, &world.planets);
        }
    }
}

fn update_environment(world: &mut WorldState, dt: f64) {
    let temperature = world.temperature;
    let age = world.age();

    let average_water = if world.planets.is_empty() {
        0.55
    } else {
        world.planets.iter().map(|planet| planet.water).sum::<f64>()
            / world.planets.len() as f64
    };
    let average_oxygen = if world.planets.is_empty() {
        0.0
    } else {
        world.planets.iter().map(|planet| planet.oxygen).sum::<f64>()
            / world.planets.len() as f64
    };
    let producers = world
        .cells
        .iter()
        .filter(|cell| cell.alive && cell.is_producer)
        .count() as f64;
    let organic = world.organic_molecule_count() as f64;

    let environment = &mut world.environment;
    environment.temperature = temperature;
    environment.radiation = (1.0 - age / 60.0).max(0.0);
    environment.water = average_water.clamp(0.0, 1.0);
    environment.oxygen = average_oxygen.clamp(0.0, 1.0);
    environment.resource_level = (environment.resource_level
        + (0.2 + organic * 0.02 + producers * 0.08) * dt)
        .min(5000.0);
}

fn update_planets(world: &mut WorldState, dt: f64) {
    let age = world.age();

    let star_positions: HashMap<i32, Vec3> = world
        .stars
        .iter()
        .filter(|star| star.alive)
        .map(|star| (star.id, star.position))
        .collect();

    let producers_by_planet: HashMap<i32, usize> = {
        let mut map: HashMap<i32, usize> = HashMap::new();

        for cell in &world.cells {
            if cell.alive && cell.is_producer {
                *map.entry(cell.planet_id).or_insert(0) += 1;
            }
        }

        map
    };

    for planet in &mut world.planets {
        if let Some(star_position) = star_positions.get(&planet.star_id) {
            planet.update_orbit(age, *star_position);

            // Slow atmospheric evolution from local producers.
            let local_producers = producers_by_planet
                .get(&planet.id)
                .copied()
                .unwrap_or(0) as f64;

            if local_producers > 0.0 {
                planet.oxygen =
                    (planet.oxygen + local_producers * 0.0005 * dt).min(1.0);
                planet.water =
                    (planet.water + local_producers * 0.00002 * dt).clamp(0.0, 1.0);
            }
        }

        planet.oxygen = planet.oxygen.clamp(0.0, 1.0);
        planet.water = planet.water.clamp(0.0, 1.0);
    }
}

fn seed_cells(world: &mut WorldState, planet_id: i32, center: Vec3, count: i32) {
    for i in 0..count {
        let genome = DNA::create(&mut world.random);
        let id = world.new_id();

        world.cells.push(Cell {
            id,
            genome,
            energy: 90.0,
            age: 0.0,
            alive: true,
            is_producer: i < count / 2,
            planet_id,
            generation: 0,
            position: center
                + Vec3::new(
                    world.random.gaussian() * 1.2,
                    world.random.gaussian() * 1.2,
                    world.random.gaussian() * 1.2,
                ),
            fitness: 0.0,
        });
    }
}

fn resolve_planet(world: &WorldState, planet_id: i32) -> Option<&Planet> {
    if planet_id == 0 {
        return None;
    }

    world.planets.iter().find(|planet| planet.id == planet_id)
}

fn clamp_offset(offset: Vec3, max_len: f64) -> Vec3 {
    let len = offset.length();

    if len <= max_len || len < 1.0e-9 {
        return offset;
    }

    offset * (max_len / len)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrophicLevel {
    Producer,
    Herbivore,
    Carnivore,
}

pub struct FoodChain;

impl FoodChain {
    pub fn classify(cell: &Cell) -> TrophicLevel {
        if cell.is_producer {
            return TrophicLevel::Producer;
        }

        if Genetics::trait_value(&cell.genome, Genetics::GENE_AGGRESSION) > 0.55 {
            TrophicLevel::Carnivore
        } else {
            TrophicLevel::Herbivore
        }
    }

    pub fn try_predate(predator_index: usize, world: &mut WorldState, dt: f64) {
        let (alive, is_producer, aggression, size, position, planet_id, predator_id) = {
            let predator = &world.cells[predator_index];
            (
                predator.alive,
                predator.is_producer,
                Genetics::trait_value(&predator.genome, Genetics::GENE_AGGRESSION),
                predator.size(),
                predator.position,
                predator.planet_id,
                predator.id,
            )
        };

        if !alive || is_producer || aggression < 0.35 {
            return;
        }

        let predator_level = if aggression > 0.55 {
            TrophicLevel::Carnivore
        } else {
            TrophicLevel::Herbivore
        };

        let mut prey_index = None;
        let mut best_distance = 2.5;

        for (index, candidate) in world.cells.iter().enumerate() {
            if !candidate.alive || candidate.id == predator_id {
                continue;
            }

            // No direct interaction across planets.
            if planet_id != candidate.planet_id {
                continue;
            }

            let can_eat = match predator_level {
                TrophicLevel::Carnivore => !candidate.is_producer,
                _ => candidate.is_producer,
            };

            if !can_eat {
                continue;
            }

            // Strong / similar-sized prey can escape.
            if candidate.size() > size * 1.4 {
                continue;
            }

            let distance = Vec3::distance(position, candidate.position);

            if distance >= best_distance {
                continue;
            }

            best_distance = distance;
            prey_index = Some(index);
        }

        let Some(prey_index) = prey_index else {
            return;
        };

        if !world.random.chance(aggression * 0.5 * dt) {
            return;
        }

        let (prey_size, prey_energy) = {
            let prey = &world.cells[prey_index];
            (prey.size(), prey.energy)
        };

        let gain = prey_size * 8.0 + prey_energy * 0.4;

        world.cells[predator_index].energy += gain;
        world.cells[prey_index].alive = false;
        world.cells[prey_index].energy = 0.0;

        world.environment.resource_level =
            (world.environment.resource_level + prey_size * 0.5).min(5000.0);
    }
}

pub struct Biodiversity;

impl Biodiversity {
    pub fn shannon_index(cells: &[Cell]) -> f64 {
        let living: Vec<&Cell> = cells.iter().filter(|cell| cell.alive).collect();

        if living.is_empty() {
            return 0.0;
        }

        let mut groups: HashMap<String, usize> = HashMap::new();

        for cell in &living {
            *groups.entry(cell.species_key()).or_insert(0) += 1;
        }

        let mut entropy = 0.0;

        for count in groups.values() {
            let probability = *count as f64 / living.len() as f64;
            entropy -= probability * probability.ln();
        }

        entropy
    }

    pub fn genetic_diversity(cells: &[Cell]) -> f64 {
        let living: Vec<&Cell> = cells.iter().filter(|cell| cell.alive).collect();

        if living.len() < 2 {
            return 0.0;
        }

        let mut sum = 0.0;
        let mut pairs = 0;

        for i in 0..living.len() {
            for j in (i + 1)..living.len() {
                sum += 1.0 - living[i].genome.similarity(&living[j].genome);
                pairs += 1;
            }
        }

        if pairs == 0 {
            0.0
        } else {
            sum / pairs as f64
        }
    }

    pub fn report(world: &WorldState) -> String {
        format!(
            "Shannon={:.2} genetik={:.3} tur={} birey={}",
            Self::shannon_index(&world.cells),
            Self::genetic_diversity(&world.cells),
            world.species_count(),
            world.living_cell_count()
        )
    }
}
