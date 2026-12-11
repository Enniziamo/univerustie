//! Expansion and the cosmological scale factor.

use crate::world::WorldState;

pub struct Spacetime;

impl Spacetime {
    pub fn scale_factor_at(age: f64) -> f64 {
        1.0 + age.max(0.0) / 1000.0
    }

    pub fn hubble_at(age: f64) -> f64 {
        1.0 / (1000.0 + age.max(0.0))
    }

    pub fn update(world: &mut WorldState) {
        world.scale_factor = Self::scale_factor_at(world.age());
    }

    pub fn expansion_rate(world: &WorldState) -> f64 {
        Self::hubble_at(world.age()) * world.scale_factor.max(1.0e-9)
    }
}
