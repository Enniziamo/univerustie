//! Epoch thresholds and descriptions.

use crate::thermodynamics::Thermodynamics;

pub const ATOM_FORMATION_TEMPERATURE: f64 = 1.0e6;
pub const MOLECULE_FORMATION_TEMPERATURE: f64 = 5_000.0;
pub const ORGANIC_FORMATION_TEMPERATURE: f64 = 500.0;
pub const LIFE_TEMPERATURE: f64 = 350.0;
pub const MIN_MOLECULES_FOR_LIFE: f64 = 150.0;
pub const MIN_ORGANIC_FOR_LIFE: f64 = 20.0;

pub static EPOCH_NAMES: [&str; 7] = [
    "Inflation",
    "Nucleosynthesis",
    "Recombination",
    "First Stars",
    "Chemistry",
    "Life",
    "Evolution",
];

pub struct UniverseRules;

impl UniverseRules {
    pub fn epoch_name(temperature: f64) -> &'static str {
        if temperature > 1.0e9 {
            "Inflation"
        } else if temperature > 1.0e6 {
            "Nucleosynthesis"
        } else if temperature > 5_000.0 {
            "Recombination"
        } else if temperature > 500.0 {
            "First Stars"
        } else if temperature > 350.0 {
            "Chemistry"
        } else if temperature > 200.0 {
            "Life"
        } else {
            "Evolution"
        }
    }

    pub fn describe(temperature: f64) -> &'static str {
        match Self::epoch_name(temperature) {
            "Inflation" => "Uzay genisliyor, madde henuz olusmadi.",
            "Nucleosynthesis" => "Temel parcaciklar ve hafif elementler olusuyor.",
            "Recombination" => "Atomlar olusuyor, evren seffaflasiyor.",
            "First Stars" => "Ilk yildizlar ve molekuller beliriyor.",
            "Chemistry" => "Organik kimya hizlaniyor.",
            "Life" => "Yasam icin uygun kosullar olusuyor.",
            _ => "Yasam evrimlesiyor ve cesitleniyor.",
        }
    }

    pub fn temperature_at(age: f64) -> f64 {
        Thermodynamics::temperature_at(age)
    }
}
