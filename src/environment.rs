//! The environment in which life evolves.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Environment {
    pub temperature: f64,
    pub resource_level: f64,
    pub carrying_capacity: f64,
    pub radiation: f64,
    pub water: f64,
    pub oxygen: f64,
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            temperature: 1.0e10,
            resource_level: 0.0,
            carrying_capacity: 600.0,
            radiation: 1.0,
            water: 0.55,
            oxygen: 0.0,
        }
    }
}

impl Environment {
    pub fn habitability(&self) -> f64 {
        if self.temperature <= 0.0 {
            return 0.0;
        }

        let thermal = (1.0 - (self.temperature - 300.0).abs() / 300.0).max(0.0);
        let water = self.water.clamp(0.0, 1.0);
        let radiation = (1.0 - self.radiation).clamp(0.0, 1.0);

        thermal * water * radiation
    }
}

impl std::fmt::Display for Environment {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "T={:.1}K kaynak={:.0} O2={:.2} yasanabilirlik={:.2}",
            self.temperature,
            self.resource_level,
            self.oxygen,
            self.habitability()
        )
    }
}
