//! Energy helpers and cosmological / thermodynamic constants.

pub struct Energy;

impl Energy {
    pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;

    pub fn kinetic(mass: f64, velocity: crate::vec3::Vec3) -> f64 {
        0.5 * mass * velocity.length_squared()
    }

    pub fn gravitational(mass1: f64, mass2: f64, distance: f64) -> f64 {
        -crate::gravity::GRAVITY * mass1 * mass2 / distance.max(1.0e-6)
    }

    pub fn thermal(temperature: f64, particle_count: f64) -> f64 {
        const K: f64 = 8.617_333_262e-5;
        particle_count * K * temperature.max(0.0)
    }

    pub fn mass_to_energy(mass: f64) -> f64 {
        mass * Self::SPEED_OF_LIGHT * Self::SPEED_OF_LIGHT
    }
}
