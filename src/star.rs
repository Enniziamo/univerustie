//! Simplified star / compact object model.

use crate::random::RandomManager;
use crate::vec3::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarKind {
    Protostar,
    MainSequence,
    RedGiant,
    WhiteDwarf,
    NeutronStar,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Star {
    pub id: i32,
    pub name: String,
    pub kind: StarKind,
    pub position: Vec3,
    pub velocity: Vec3,
    pub mass: f64,
    pub radius: f64,
    pub surface_temperature_k: f64,
    pub luminosity: f64,
    pub age_myr: f64,
    pub alive: bool,
}

impl Default for Star {
    fn default() -> Self {
        Self {
            id: 0,
            name: String::new(),
            kind: StarKind::Protostar,
            position: Vec3::zero(),
            velocity: Vec3::zero(),
            mass: 1.0,
            radius: 1.0,
            surface_temperature_k: 3000.0,
            luminosity: 1.0,
            age_myr: 0.0,
            alive: true,
        }
    }
}

impl Star {
    pub fn kind_name(&self) -> &'static str {
        match self.kind {
            StarKind::Protostar => "Protostar",
            StarKind::MainSequence => "Main Sequence",
            StarKind::RedGiant => "Red Giant",
            StarKind::WhiteDwarf => "White Dwarf",
            StarKind::NeutronStar => "Neutron Star",
        }
    }

    pub fn create(random: &mut RandomManager, id: i32, radius: f64) -> Self {
        let mass = sample_mass(random);
        let kind = kind_from_mass(mass);
        let (r, t, l) = properties_for(kind, mass, random);

        Self {
            id,
            name: format!("Star-{id:03}"),
            kind,
            mass,
            radius: r,
            surface_temperature_k: t,
            luminosity: l,
            position: random.point_in_sphere(radius),
            velocity: Vec3::new(
                random.gaussian() * 0.01,
                random.gaussian() * 0.01,
                random.gaussian() * 0.01,
            ),
            ..Self::default()
        }
    }
}

fn sample_mass(random: &mut RandomManager) -> f64 {
    let u = random.next_double().max(0.0001);
    (0.2 * u.powf(-0.7)).clamp(0.2, 25.0)
}

fn kind_from_mass(mass: f64) -> StarKind {
    if mass >= 10.0 {
        StarKind::NeutronStar
    } else if mass >= 2.5 {
        StarKind::RedGiant
    } else if mass >= 0.9 {
        StarKind::MainSequence
    } else {
        StarKind::Protostar
    }
}

fn properties_for(
    kind: StarKind,
    mass: f64,
    random: &mut RandomManager,
) -> (f64, f64, f64) {
    match kind {
        StarKind::Protostar => (
            (0.8 * mass.powf(0.8)).max(0.4),
            2500.0 + random.next_double() * 1500.0,
            0.2 * mass.powf(2.0),
        ),
        StarKind::MainSequence => (
            mass.powf(0.8),
            3500.0 + 2200.0 * mass.powf(0.55),
            mass.powf(3.5),
        ),
        StarKind::RedGiant => (
            20.0 + mass * 8.0,
            3200.0 + random.next_double() * 800.0,
            200.0 + mass * 120.0,
        ),
        StarKind::WhiteDwarf => (
            0.012,
            8000.0 + random.next_double() * 20_000.0,
            0.001 + random.next_double() * 0.01,
        ),
        StarKind::NeutronStar => (
            0.00002,
            600_000.0 + random.next_double() * 400_000.0,
            0.2 + random.next_double() * 0.5,
        ),
    }
}
