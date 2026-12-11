//! Atoms and the periodic-table subset used by the simulation.

use crate::vec3::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Element {
    Hydrogen,
    Helium,
    Carbon,
    Nitrogen,
    Oxygen,
    Iron,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Atom {
    pub id: i32,
    pub kind: Element,
    pub position: Vec3,
    pub velocity: Vec3,
    pub alive: bool,
}

impl Default for Atom {
    fn default() -> Self {
        Self {
            id: 0,
            kind: Element::Hydrogen,
            position: Vec3::zero(),
            velocity: Vec3::zero(),
            alive: true,
        }
    }
}

impl Atom {
    pub fn radius(&self) -> f64 {
        0.05 * self.mass().max(0.001).cbrt()
    }

    pub fn mass(&self) -> f64 {
        match self.kind {
            Element::Hydrogen => 1.0,
            Element::Helium => 4.0,
            Element::Carbon => 12.0,
            Element::Nitrogen => 14.0,
            Element::Oxygen => 16.0,
            Element::Iron => 56.0,
        }
    }

    pub fn symbol(&self) -> &'static str {
        match self.kind {
            Element::Hydrogen => "H",
            Element::Helium => "He",
            Element::Carbon => "C",
            Element::Nitrogen => "N",
            Element::Oxygen => "O",
            Element::Iron => "Fe",
        }
    }
}

impl std::fmt::Display for Atom {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}#{}", self.symbol(), self.id)
    }
}
