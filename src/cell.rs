//! A living cell, its genome and its expressed traits.

use crate::dna::DNA;
use crate::evolution::Genetics;
use crate::vec3::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Cell {
    pub id: i32,
    pub genome: DNA,
    pub energy: f64,
    pub age: f64,
    pub alive: bool,
    pub is_producer: bool,
    pub position: Vec3,
    pub planet_id: i32,
    pub generation: i32,
    pub fitness: f64,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            id: 0,
            genome: DNA::default(),
            energy: 50.0,
            age: 0.0,
            alive: true,
            is_producer: false,
            position: Vec3::zero(),
            planet_id: 0,
            generation: 0,
            fitness: 0.0,
        }
    }
}

impl Cell {
    pub fn size(&self) -> f64 {
        0.5 + Genetics::trait_value(&self.genome, Genetics::GENE_SIZE)
    }

    pub fn lifespan(&self) -> f64 {
        80.0 + Genetics::trait_value(&self.genome, Genetics::GENE_LIFESPAN) * 600.0
    }

    pub fn reproduction_threshold(&self) -> f64 {
        55.0 + Genetics::trait_value(&self.genome, Genetics::GENE_SIZE) * 45.0
    }

    pub fn species_key(&self) -> String {
        Genetics::species_key(&self.genome)
    }

    pub fn trophic_level(&self) -> &'static str {
        if self.is_producer {
            "Producer"
        } else if Genetics::trait_value(&self.genome, Genetics::GENE_AGGRESSION) > 0.55 {
            "Carnivore"
        } else {
            "Herbivore"
        }
    }
}

impl std::fmt::Display for Cell {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "Cell#{} [{}] energy={:.1} age={:.1}",
            self.id,
            self.trophic_level(),
            self.energy,
            self.age
        )
    }
}
