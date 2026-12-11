//! A group of living cells that share the same genetic signature.

use crate::cell::Cell;
use crate::planet::Planet;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Population {
    pub species_key: String,
    pub name: String,
    pub count: i32,
    pub generation: i32,
    pub average_energy: f64,
    pub average_fitness: f64,
    pub average_size: f64,
    pub is_producer: bool,
    pub trophic_level: String,
    pub planet_id: i32,
    pub planet_name: String,
    pub planet_type: String,
}

impl Population {
    pub fn build(cells: &[Cell], planets: &[Planet]) -> Vec<Population> {
        let planet_map: HashMap<i32, &Planet> =
            planets.iter().map(|planet| (planet.id, planet)).collect();

        #[derive(Default)]
        struct Group {
            species_key: String,
            planet_id: i32,
            cells: Vec<usize>,
        }

        let mut groups: HashMap<(String, i32), Group> = HashMap::new();

        for (index, cell) in cells.iter().enumerate() {
            if !cell.alive {
                continue;
            }

            let key = (cell.species_key(), cell.planet_id);
            let group = groups.entry(key).or_insert_with(|| Group {
                species_key: cell.species_key(),
                planet_id: cell.planet_id,
                cells: Vec::new(),
            });
            group.cells.push(index);
        }

        let mut result: Vec<Population> = groups
            .into_values()
            .map(|group| {
                let group_cells: Vec<&Cell> =
                    group.cells.iter().map(|index| &cells[*index]).collect();

                let dominant = group_cells
                    .iter()
                    .max_by(|a, b| {
                        a.fitness
                            .partial_cmp(&b.fitness)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .copied()
                    .unwrap();

                let planet = planet_map.get(&group.planet_id).copied();
                let count = group_cells.len();

                Population {
                    species_key: group.species_key.clone(),
                    name: format!("Species-{}", group.species_key),
                    planet_id: group.planet_id,
                    planet_name: planet
                        .map(|planet| planet.name.clone())
                        .unwrap_or_else(|| {
                            if group.planet_id == 0 {
                                "Global".to_string()
                            } else {
                                format!("Planet-{}", group.planet_id)
                            }
                        }),
                    planet_type: planet
                        .map(|planet| planet.type_name().to_string())
                        .unwrap_or_else(|| "Unknown".to_string()),
                    count: count as i32,
                    generation: group_cells
                        .iter()
                        .map(|cell| cell.generation)
                        .max()
                        .unwrap_or(0),
                    average_energy: group_cells.iter().map(|cell| cell.energy).sum::<f64>()
                        / count as f64,
                    average_fitness: group_cells.iter().map(|cell| cell.fitness).sum::<f64>()
                        / count as f64,
                    average_size: group_cells.iter().map(|cell| cell.size()).sum::<f64>()
                        / count as f64,
                    is_producer: group_cells.iter().filter(|cell| cell.is_producer).count() * 2
                        >= count,
                    trophic_level: dominant.trophic_level().to_string(),
                }
            })
            .collect();

        result.sort_by(|a, b| b.count.cmp(&a.count));
        result
    }
}
