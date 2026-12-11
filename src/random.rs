//! Deterministic xorshift64* PRNG. Its state is part of the checkpoint, so the
//! same seed and the same tick always produce the same universe.

use crate::vec3::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RandomManager {
    state: u64,
}

impl Default for RandomManager {
    fn default() -> Self {
        Self::new(2026)
    }
}

impl RandomManager {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 1 } else { seed },
        }
    }

    pub fn state(&self) -> u64 {
        self.state
    }

    pub fn restore(&mut self, state: u64) {
        self.state = if state == 0 { 1 } else { state };
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;

        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;

        self.state = x;

        x.wrapping_mul(2_685_821_657_736_338_717)
    }

    pub fn next_double(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
    }

    /// Half-open integer range, `min..max`.
    pub fn next_int(&mut self, min: i32, max: i32) -> i32 {
        assert!(min < max, "max must be greater than min");
        min + (self.next_u64() % (max - min) as u64) as i32
    }

    pub fn range(&mut self, min: f64, max: f64) -> f64 {
        min + self.next_double() * (max - min)
    }

    pub fn chance(&mut self, probability: f64) -> bool {
        self.next_double() < probability
    }

    /// Approximate standard normal distribution (Box-Muller).
    pub fn gaussian(&mut self) -> f64 {
        let u1 = self.next_double().max(1.0e-12);
        let u2 = self.next_double();

        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }

    pub fn pick_index(&mut self, count: usize) -> usize {
        assert!(count > 0, "cannot pick from an empty list");
        self.next_int(0, count as i32) as usize
    }

    /// Uniformly distributed point inside a sphere.
    pub fn point_in_sphere(&mut self, radius: f64) -> Vec3 {
        let r = radius * self.next_double().cbrt();
        let theta = self.range(0.0, 2.0 * std::f64::consts::PI);
        let phi = self.range(-1.0, 1.0).acos();

        Vec3::new(
            r * phi.sin() * theta.cos(),
            r * phi.sin() * theta.sin(),
            r * phi.cos(),
        )
    }
}
