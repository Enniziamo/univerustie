//! Cell metabolism and reproduction.

use crate::cell::Cell;
use crate::evolution::{Genetics, Mutation};
use crate::planet::Planet;
use crate::vec3::Vec3;
use crate::world::WorldState;

pub struct Metabolism;

impl Metabolism {
    pub fn process(
        cell_index: usize,
        world: &mut WorldState,
        dt: f64,
        planet: Option<&Planet>,
    ) {
        let (alive, is_producer, size, metabolism, resilience) = {
            let cell = &world.cells[cell_index];
            (
                cell.alive,
                cell.is_producer,
                cell.size(),
                Genetics::trait_value(&cell.genome, Genetics::GENE_METABOLISM),
                Genetics::trait_value(&cell.genome, Genetics::GENE_RESILIENCE),
            )
        };

        // The reference implementation shifts the raw metabolism gene by 0.4
        // before using it in the energy budget.
        let metabolism = 0.4 + metabolism;

        if !alive {
            return;
        }

        let (environment_temperature, environment_water, environment_oxygen, radiation, resource_level) = {
            let environment = &world.environment;
            (
                environment.temperature,
                environment.water,
                environment.oxygen,
                environment.radiation,
                environment.resource_level,
            )
        };

        let local_temp = planet
            .map(|planet| planet.surface_temperature_k)
            .unwrap_or(environment_temperature);
        let local_water = planet.map(|planet| planet.water).unwrap_or(environment_water);
        let local_oxygen = planet
            .map(|planet| planet.oxygen)
            .unwrap_or(environment_oxygen);

        if is_producer {
            let mut light = 0.4 + 0.6 * local_water.clamp(0.0, 1.0);
            let temp_factor = 1.0 - ((local_temp - 295.0).abs() / 220.0).min(1.0);
            light *= 0.4 + 0.6 * temp_factor.max(0.0);

            let gain = (1.5 + 5.0 * metabolism) * light * dt;
            world.cells[cell_index].energy += gain;

            world.environment.resource_level =
                (world.environment.resource_level + gain * 0.4).min(5000.0);
        } else {
            let demand = (0.8 + 1.2 * metabolism) * size * dt;
            let gain = resource_level.min(demand);

            world.cells[cell_index].energy += gain;
            world.environment.resource_level -= gain;
        }

        let mut maintenance = (0.7 + 0.9 * size) * dt;

        let optimum = 295.0;
        let tolerance = 50.0 + 170.0 * resilience;
        let distance = (local_temp - optimum).abs();

        if distance > tolerance {
            maintenance +=
                (distance - tolerance) / optimum.max(60.0) * (1.0 - resilience) * size * 2.0 * dt;
        }

        // Low oxygen stresses non-producers a little (soft constraint).
        if !is_producer {
            maintenance += (1.0 - local_oxygen.clamp(0.0, 1.0)) * 0.15 * dt;
        }

        maintenance += radiation * (1.0 - resilience) * 0.3 * dt;

        // Very low water is harsh.
        maintenance += (1.0 - local_water.clamp(0.0, 1.0)) * 0.4 * dt;

        let cell = &mut world.cells[cell_index];
        cell.energy -= maintenance;
        cell.age += dt;

        if cell.energy <= 0.0 {
            cell.energy = 0.0;
            cell.alive = false;
        }
    }
}

pub struct Reproduction;

impl Reproduction {
    pub fn try_divide(cell_index: usize, world: &mut WorldState, dt: f64) -> Option<Cell> {
        {
            let parent = &world.cells[cell_index];

            if !parent.alive || parent.age < 12.0 {
                return None;
            }
        }

        if world.living_cell_count() as f64 >= world.environment.carrying_capacity {
            return None;
        }

        let (energy, threshold, genome, reproduction_trait, is_producer, position, generation) = {
            let parent = &world.cells[cell_index];

            if parent.energy < parent.reproduction_threshold() {
                return None;
            }

            (
                parent.energy,
                parent.reproduction_threshold(),
                parent.genome.clone(),
                Genetics::trait_value(&parent.genome, Genetics::GENE_REPRODUCTION),
                parent.is_producer,
                parent.position,
                parent.generation,
            )
        };

        let _ = energy;
        let chance = 0.03 + 0.20 * reproduction_trait;

        if !world.random.chance(chance * dt) {
            return None;
        }

        let cost = threshold * 0.75;
        world.cells[cell_index].energy -= cost;

        let child_genome = Mutation::create_mutated(
            &genome,
            &mut world.random,
            Mutation::mutation_rate(&genome, 0.06),
        );

        let mut producer = is_producer;

        // Rare horizontal transfer: the trophic level can flip.
        if world.random.chance(0.01) {
            producer = !producer;
        }

        Some(Cell {
            id: world.new_id(),
            genome: child_genome,
            energy: (cost * 0.6).max(20.0),
            age: 0.0,
            alive: true,
            is_producer: producer,
            position: position
                + Vec3::new(
                    world.random.gaussian() * 0.5,
                    world.random.gaussian() * 0.5,
                    world.random.gaussian() * 0.5,
                ),
            planet_id: 0,
            generation: generation + 1,
            fitness: 0.0,
        })
    }
}
