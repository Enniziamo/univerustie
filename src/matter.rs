//! Primordial matter particles (gas / dust clouds and dense seeds).

use crate::vec3::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatterKind {
    Gas,
    Dust,
    Star,
    Remnant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Matter {
    pub id: i32,
    pub kind: MatterKind,
    pub mass: f64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub alive: bool,
}

impl Default for Matter {
    fn default() -> Self {
        Self {
            id: 0,
            kind: MatterKind::Gas,
            mass: 1.0,
            position: Vec3::zero(),
            velocity: Vec3::zero(),
            alive: true,
        }
    }
}

impl Matter {
    pub fn radius(&self) -> f64 {
        0.12 * self.mass.max(0.001).cbrt()
    }

    pub fn kinetic_energy(&self) -> f64 {
        0.5 * self.mass * self.velocity.length_squared()
    }
}
