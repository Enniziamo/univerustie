//! Molecules and organic compounds.

use crate::vec3::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MoleculeKind {
    Hydrogen,
    Water,
    CarbonDioxide,
    Methane,
    Ammonia,
    AminoAcid,
    Nucleotide,
    OrganicPolymer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Molecule {
    pub id: i32,
    pub kind: MoleculeKind,
    pub position: Vec3,
    pub velocity: Vec3,
    pub atom_count: i32,
    pub alive: bool,
}

impl Default for Molecule {
    fn default() -> Self {
        Self {
            id: 0,
            kind: MoleculeKind::Hydrogen,
            position: Vec3::zero(),
            velocity: Vec3::zero(),
            atom_count: 0,
            alive: true,
        }
    }
}

impl Molecule {
    pub fn radius(&self) -> f64 {
        0.08 * self.mass().max(0.001).cbrt()
    }

    pub fn is_organic(&self) -> bool {
        matches!(
            self.kind,
            MoleculeKind::AminoAcid
                | MoleculeKind::Nucleotide
                | MoleculeKind::OrganicPolymer
        )
    }

    pub fn mass(&self) -> f64 {
        match self.kind {
            MoleculeKind::Hydrogen => 2.0,
            MoleculeKind::Water => 18.0,
            MoleculeKind::CarbonDioxide => 44.0,
            MoleculeKind::Methane => 16.0,
            MoleculeKind::Ammonia => 17.0,
            MoleculeKind::AminoAcid => 75.0,
            MoleculeKind::Nucleotide => 120.0,
            MoleculeKind::OrganicPolymer => 480.0,
        }
    }

    pub fn formula(&self) -> &'static str {
        match self.kind {
            MoleculeKind::Hydrogen => "H2",
            MoleculeKind::Water => "H2O",
            MoleculeKind::CarbonDioxide => "CO2",
            MoleculeKind::Methane => "CH4",
            MoleculeKind::Ammonia => "NH3",
            MoleculeKind::AminoAcid => "AminoAsit",
            MoleculeKind::Nucleotide => "Nukleotit",
            MoleculeKind::OrganicPolymer => "OrganikPolimer",
        }
    }
}

impl std::fmt::Display for Molecule {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}#{}", self.formula(), self.id)
    }
}
