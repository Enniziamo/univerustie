//! A creature's hereditary genome (genes are in the 0..1 range).

use crate::random::RandomManager;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DNA {
    pub genes: Vec<f64>,
}

impl DNA {
    pub fn create(random: &mut RandomManager) -> Self {
        let mut genes = Vec::with_capacity(crate::evolution::Genetics::GENE_COUNT);

        for _ in 0..crate::evolution::Genetics::GENE_COUNT {
            genes.push(random.next_double());
        }

        Self { genes }
    }

    pub fn get(&self, index: usize) -> f64 {
        self.genes
            .get(index)
            .copied()
            .unwrap_or(0.5)
            .clamp(0.0, 1.0)
    }

    pub fn similarity(&self, other: &DNA) -> f64 {
        let length = self.genes.len().min(other.genes.len());

        if length == 0 {
            return 0.0;
        }

        let mut sum = 0.0;

        for i in 0..length {
            sum += 1.0 - (self.genes[i] - other.genes[i]).abs().min(1.0);
        }

        sum / length as f64
    }
}

impl std::fmt::Display for DNA {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", crate::evolution::Genetics::species_key(self))
    }
}
