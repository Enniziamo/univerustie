//! Planet model, orbital motion and habitability scoring.

use crate::random::RandomManager;
use crate::star::Star;
use crate::vec3::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanetType {
    Rocky,
    Ocean,
    Desert,
    GasGiant,
    IceWorld,
    Volcanic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Planet {
    pub id: i32,
    pub name: String,
    pub star_id: i32,
    pub star_name: String,
    pub planet_type: PlanetType,
    pub orbit_radius: f64,
    pub orbit_period_myr: f64,
    pub orbit_phase: f64,
    pub mass: f64,
    pub radius: f64,
    pub surface_temperature_k: f64,
    pub water: f64,
    pub oxygen: f64,
    pub atmosphere: f64,
    pub has_life: bool,
    pub position: Vec3,
}

impl Default for Planet {
    fn default() -> Self {
        Self {
            id: 0,
            name: String::new(),
            star_id: 0,
            star_name: String::new(),
            planet_type: PlanetType::Rocky,
            orbit_radius: 0.0,
            orbit_period_myr: 100.0,
            orbit_phase: 0.0,
            mass: 1.0,
            radius: 1.0,
            surface_temperature_k: 280.0,
            water: 0.0,
            oxygen: 0.0,
            atmosphere: 0.0,
            has_life: false,
            position: Vec3::zero(),
        }
    }
}

impl Planet {
    pub fn type_name(&self) -> &'static str {
        match self.planet_type {
            PlanetType::Rocky => "Rocky",
            PlanetType::Ocean => "Ocean",
            PlanetType::Desert => "Desert",
            PlanetType::GasGiant => "Gas Giant",
            PlanetType::IceWorld => "Ice World",
            PlanetType::Volcanic => "Volcanic",
        }
    }

    pub fn habitability_score(&self) -> f64 {
        if self.planet_type == PlanetType::GasGiant {
            return 0.0;
        }

        let temperature =
            (1.0 - (self.surface_temperature_k - 288.0).abs() / 160.0).max(0.0);
        let water = self.water.clamp(0.0, 1.0);
        let atmosphere = self.atmosphere.clamp(0.0, 1.0);
        let oxygen = self.oxygen.clamp(0.0, 1.0);
        let oxygen_bonus = 0.6 + 0.4 * oxygen;

        (temperature
            * (0.35 + 0.65 * water)
            * (0.25 + 0.75 * atmosphere)
            * oxygen_bonus)
            .clamp(0.0, 1.0)
    }

    pub fn is_habitable(&self) -> bool {
        self.habitability_score() >= 0.35 && self.planet_type != PlanetType::GasGiant
    }

    pub fn update_orbit(&mut self, age_myr: f64, star_position: Vec3) {
        let period = self.orbit_period_myr.max(1.0);
        let angle = self.orbit_phase + (age_myr / period) * std::f64::consts::PI * 2.0;

        self.position = star_position
            + Vec3::new(
                angle.cos() * self.orbit_radius,
                0.0,
                angle.sin() * self.orbit_radius,
            );
    }

    pub fn create(
        random: &mut RandomManager,
        id: i32,
        star: &Star,
        index: i32,
        star_temp_k: f64,
    ) -> Self {
        let mut planet_type = roll_type(random, index);
        let orbit = 4.0 + index as f64 * (2.8 + random.next_double() * 1.8);
        let mut base_temp = star_temp_k / (orbit / 4.5).sqrt();
        base_temp = base_temp.clamp(40.0, 900.0);

        let mut water = match planet_type {
            PlanetType::Ocean => 0.75 + random.next_double() * 0.2,
            PlanetType::Rocky => 0.15 + random.next_double() * 0.5,
            PlanetType::IceWorld => 0.3 + random.next_double() * 0.4,
            PlanetType::Desert => random.next_double() * 0.08,
            PlanetType::Volcanic => random.next_double() * 0.15,
            _ => random.next_double() * 0.1,
        };

        let atmosphere = match planet_type {
            PlanetType::GasGiant => 1.0,
            PlanetType::Ocean => 0.7 + random.next_double() * 0.3,
            PlanetType::Rocky => 0.4 + random.next_double() * 0.5,
            PlanetType::Desert => 0.1 + random.next_double() * 0.25,
            PlanetType::IceWorld => 0.2 + random.next_double() * 0.3,
            PlanetType::Volcanic => 0.5 + random.next_double() * 0.4,
        };

        let mass = if planet_type == PlanetType::GasGiant {
            30.0 + random.next_double() * 120.0
        } else {
            0.3 + random.next_double() * 2.2
        };

        let radius = if planet_type == PlanetType::GasGiant {
            3.5 + random.next_double() * 3.0
        } else {
            0.5 + mass.powf(0.35)
        };

        let mut temperature = match planet_type {
            PlanetType::IceWorld => base_temp.min(180.0),
            PlanetType::Volcanic => base_temp + 120.0,
            _ => base_temp,
        };

        // Bias one planet per system toward habitability.
        if index == 2 && planet_type != PlanetType::GasGiant {
            planet_type = PlanetType::Rocky;
            temperature = 260.0 + random.next_double() * 60.0;
            water = 0.45 + random.next_double() * 0.35;
        }

        let atmosphere = if index == 2 && planet_type == PlanetType::Rocky {
            0.6 + random.next_double() * 0.3
        } else {
            atmosphere
        };

        let mut planet = Self {
            id,
            name: format!("{}-P{}", star.name, index + 1),
            star_id: star.id,
            star_name: star.name.clone(),
            planet_type,
            orbit_radius: orbit,
            orbit_period_myr: 20.0 + orbit * (6.0 + random.next_double() * 4.0),
            orbit_phase: random.range(0.0, std::f64::consts::PI * 2.0),
            mass,
            radius,
            surface_temperature_k: temperature,
            water: water.clamp(0.0, 1.0),
            oxygen: 0.0,
            atmosphere: atmosphere.clamp(0.0, 1.0),
            has_life: false,
            position: Vec3::zero(),
        };

        planet.update_orbit(0.0, star.position);
        planet
    }
}

fn roll_type(random: &mut RandomManager, index: i32) -> PlanetType {
    if index >= 4 {
        return if random.chance(0.6) {
            PlanetType::GasGiant
        } else {
            PlanetType::IceWorld
        };
    }

    let roll = random.next_double();

    if roll < 0.30 {
        PlanetType::Rocky
    } else if roll < 0.45 {
        PlanetType::Ocean
    } else if roll < 0.60 {
        PlanetType::Desert
    } else if roll < 0.75 {
        PlanetType::IceWorld
    } else if roll < 0.90 {
        PlanetType::Volcanic
    } else {
        PlanetType::GasGiant
    }
}
