//! Genetics, mutation, adaptation and natural selection.

use crate::cell::Cell;
use crate::dna::DNA;
use crate::random::RandomManager;
use crate::world::WorldState;

pub struct Genetics;

impl Genetics {
    pub const GENE_COUNT: usize = 8;

    pub const GENE_SIZE: usize = 0;
    pub const GENE_METABOLISM: usize = 1;
    pub const GENE_REPRODUCTION: usize = 2;
    pub const GENE_AGGRESSION: usize = 3;
    pub const GENE_RESILIENCE: usize = 4;
    pub const GENE_LIFESPAN: usize = 5;
    pub const GENE_EFFICIENCY: usize = 6;
    pub const GENE_SOCIAL: usize = 7;

    pub fn trait_value(dna: &DNA, index: usize) -> f64 {
        dna.get(index)
    }

    pub fn species_key(dna: &DNA) -> String {
        let mut key = String::with_capacity(Self::GENE_COUNT);

        for i in 0..Self::GENE_COUNT {
            let bucket = (Self::trait_value(dna, i) * 5.0)
                .floor()
                .clamp(0.0, 4.0) as u8;
            key.push(char::from(b'0' + bucket));
        }

        key
    }

    pub fn describe(dna: &DNA) -> String {
        format!(
            "boy={:.2} met={:.2} ure={:.2} saldirgan={:.2} dayaniklilik={:.2}",
            Self::trait_value(dna, Self::GENE_SIZE),
            Self::trait_value(dna, Self::GENE_METABOLISM),
            Self::trait_value(dna, Self::GENE_REPRODUCTION),
            Self::trait_value(dna, Self::GENE_AGGRESSION),
            Self::trait_value(dna, Self::GENE_RESILIENCE),
        )
    }
}

pub struct Mutation;

impl Mutation {
    pub fn apply(dna: &mut DNA, random: &mut RandomManager, rate: f64) {
        for gene in &mut dna.genes {
            if !random.chance(rate) {
                continue;
            }

            let delta = random.gaussian() * 0.12;
            *gene = (*gene + delta).clamp(0.0, 1.0);
        }
    }

    pub fn create_mutated(parent: &DNA, random: &mut RandomManager, rate: f64) -> DNA {
        let mut child = parent.clone();
        Self::apply(&mut child, random, rate);
        child
    }

    pub fn mutation_rate(dna: &DNA, base_rate: f64) -> f64 {
        let efficiency = Genetics::trait_value(dna, Genetics::GENE_EFFICIENCY);
        base_rate * (1.5 - efficiency)
    }
}

pub struct Adaptation;

const OPTIMUM_TEMPERATURE: f64 = 300.0;

impl Adaptation {
    pub fn apply(cell_index: usize, world: &mut WorldState, dt: f64) {
        let (alive, resilience, size) = {
            let cell = &world.cells[cell_index];
            (
                cell.alive,
                Genetics::trait_value(&cell.genome, Genetics::GENE_RESILIENCE),
                cell.size(),
            )
        };

        if !alive {
            return;
        }

        let tolerance = 50.0 + 150.0 * resilience;
        let distance = (world.environment.temperature - OPTIMUM_TEMPERATURE).abs();

        if distance <= tolerance {
            return;
        }

        let penalty =
            (distance - tolerance) / OPTIMUM_TEMPERATURE * (1.0 - resilience) * size * dt;

        let cell = &mut world.cells[cell_index];
        cell.energy -= penalty;

        if cell.energy <= 0.0 {
            cell.energy = 0.0;
            cell.alive = false;
        }
    }

    pub fn stress(cell: &Cell, world: &WorldState) -> f64 {
        let resilience =
            Genetics::trait_value(&cell.genome, Genetics::GENE_RESILIENCE);

        let tolerance = 50.0 + 150.0 * resilience;
        let distance =
            (world.environment.temperature - OPTIMUM_TEMPERATURE).abs();

        (distance - tolerance).max(0.0) / OPTIMUM_TEMPERATURE
    }
}

pub struct NaturalSelection;

impl NaturalSelection {
    pub fn apply(world: &mut WorldState, _dt: f64) {
        for index in 0..world.cells.len() {
            if !world.cells[index].alive {
                continue;
            }

            let fitness = Self::compute_fitness(&world.cells[index], world);
            let lifespan = world.cells[index].lifespan();

            let cell = &mut world.cells[index];
            cell.fitness = fitness;

            if cell.age > lifespan {
                cell.alive = false;
                cell.energy = 0.0;
            }

            if cell.energy > 250.0 {
                cell.energy = 250.0;
            }
        }

        world.cells.retain(|cell| cell.alive);

        let capacity = (world.environment.carrying_capacity as i32).max(10) as usize;

        if world.cells.len() <= capacity {
            return;
        }

        let excess = world.cells.len() - capacity;
        let mut indices: Vec<usize> = (0..world.cells.len()).collect();

        indices.sort_by(|a, b| {
            world.cells[*a]
                .fitness
                .partial_cmp(&world.cells[*b].fitness)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        for index in indices.into_iter().take(excess) {
            world.cells[index].alive = false;
        }

        world.cells.retain(|cell| cell.alive);
    }

    pub fn compute_fitness(cell: &Cell, world: &WorldState) -> f64 {
        let environment = &world.environment;
        let planet = world
            .planets
            .iter()
            .find(|planet| planet.id == cell.planet_id);

        let mut fitness = cell.energy;

        let resilience =
            Genetics::trait_value(&cell.genome, Genetics::GENE_RESILIENCE);

        let local_temp = planet
            .map(|planet| planet.surface_temperature_k)
            .unwrap_or(environment.temperature);
        let distance = (local_temp - 295.0).abs();

        fitness += resilience * (220.0 - distance).max(0.0) * 0.15;

        if let Some(planet) = planet {
            fitness += planet.habitability_score() * 20.0;
            fitness += planet.water * 5.0;
            fitness += planet.oxygen * 3.0;
        }

        fitness += cell.generation as f64 * 0.05;

        if cell.is_producer {
            fitness += 8.0;
        }

        fitness += Genetics::trait_value(&cell.genome, Genetics::GENE_SOCIAL) * 4.0;

        fitness
    }
}
