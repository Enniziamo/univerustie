//! The universe's cooling curve. Chemistry and life thresholds open up as the
//! temperature falls with age.

use crate::world::WorldState;

pub const CMB_TEMPERATURE_TODAY: f64 = 2.725;

pub struct Thermodynamics;

impl Thermodynamics {
    pub fn temperature_at(age: f64) -> f64 {
        let safe_age = age.max(0.0);
        1.0e10 / (1.0 + safe_age * 1.0e5) + CMB_TEMPERATURE_TODAY
    }

    pub fn update(world: &mut WorldState) {
        world.temperature = Self::temperature_at(world.age());
    }

    pub fn entropy(probabilities: &[f64]) -> f64 {
        let mut entropy = 0.0;

        for probability in probabilities {
            if *probability <= 0.0 {
                continue;
            }

            entropy -= probability * probability.ln();
        }

        entropy
    }

    pub fn equilibrium_energy(temperature: f64) -> f64 {
        8.617_333_262e-5 * temperature.max(0.0)
    }
}
