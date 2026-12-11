//! Simulation clock, measured in millions of years.

#[derive(Debug, Clone, Default)]
pub struct SimulationClock {
    pub universe_age: f64,
}

impl SimulationClock {
    pub fn new(initial_time: f64) -> Self {
        assert!(initial_time >= 0.0, "initial time cannot be negative");
        Self {
            universe_age: initial_time,
        }
    }

    pub fn advance(&mut self, delta_time: f64) {
        assert!(delta_time >= 0.0, "delta time cannot be negative");
        self.universe_age += delta_time;
    }

    pub fn restore(&mut self, saved_time: f64) {
        assert!(saved_time >= 0.0, "saved time cannot be negative");
        self.universe_age = saved_time;
    }
}
