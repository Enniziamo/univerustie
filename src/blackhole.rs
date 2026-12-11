//! Black holes: capture, accretion and physical read-outs.

use crate::energy::Energy;
use crate::vec3::Vec3;
use serde::{Deserialize, Serialize};

const SOLAR_MASS_KG: f64 = 1.98847e30;
const GRAVITATIONAL_CONSTANT: f64 = 6.67430e-11;
const REDUCED_PLANCK_CONSTANT: f64 = 1.054571817e-34;
const BOLTZMANN_CONSTANT: f64 = 1.380649e-23;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BlackHole {
    pub id: i32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub mass: f64,
    /// Mass absorbed during the last step divided by the step duration.
    pub accretion_rate: f64,
    pub formed_at_age: f64,
}

impl BlackHole {
    /// Capture radius in simulation units.
    pub fn radius(&self) -> f64 {
        0.35 * self.mass.max(0.001).cbrt()
    }

    /// Physical Schwarzschild radius in metres.
    pub fn schwarzschild_radius(&self) -> f64 {
        2.0 * GRAVITATIONAL_CONSTANT * self.mass * SOLAR_MASS_KG
            / (Energy::SPEED_OF_LIGHT * Energy::SPEED_OF_LIGHT)
    }

    /// Hawking temperature in kelvin.
    pub fn hawking_temperature(&self) -> f64 {
        REDUCED_PLANCK_CONSTANT
            * Energy::SPEED_OF_LIGHT
            * Energy::SPEED_OF_LIGHT
            * Energy::SPEED_OF_LIGHT
            / (8.0
                * std::f64::consts::PI
                * GRAVITATIONAL_CONSTANT
                * self.mass
                * SOLAR_MASS_KG
                * BOLTZMANN_CONSTANT)
    }

    pub fn absorb(&mut self, mass: f64, velocity: Vec3, dt: f64) {
        if mass <= 0.0 {
            return;
        }

        let total_mass = self.mass + mass;

        if total_mass > 0.0 {
            self.velocity = (self.velocity * self.mass + velocity * mass) / total_mass;
        }

        self.mass = total_mass;

        if dt > 0.0 {
            self.accretion_rate += mass / dt;
        }
    }
}

impl std::fmt::Display for BlackHole {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "Kara delik #{} | Kutle: {:.1} | Olay ufku: {:.2e} m",
            self.id,
            self.mass,
            self.schwarzschild_radius()
        )
    }
}
