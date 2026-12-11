//! Runtime configuration. Edit these values to change the universe.

#[derive(Debug, Clone)]
pub struct SimulationConfig {
    pub universe_name: String,

    /// Deterministic universe seed.
    pub seed: u64,

    pub initial_time: f64,

    /// Virtual time advanced per real second, in million years.
    /// 20 => the universe reaches the life era in about 14 seconds.
    pub time_scale: f64,

    /// Real seconds between automatic checkpoints.
    pub checkpoint_interval_seconds: f64,

    /// Maximum length of one physics sub-step, in million years.
    pub max_physics_step: f64,

    pub auto_save: bool,

    pub initial_matter_count: usize,

    pub initial_universe_radius: f64,

    /// Memory/snapshot limit for the atom pool.
    pub max_atoms: usize,

    pub carrying_capacity: i32,

    pub initial_star_count: usize,

    pub enable_life: bool,

    pub status_interval_ticks: i64,

    /// Start the local read-only web dashboard.
    pub enable_web_dashboard: bool,

    /// First port to try; 5080-5089 are probed in order.
    pub web_port: u16,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            universe_name: "BlackHole Universe".to_string(),
            seed: 2026,
            initial_time: 0.0,
            time_scale: 20.0,
            checkpoint_interval_seconds: 30.0,
            max_physics_step: 1.0,
            auto_save: true,
            initial_matter_count: 256,
            initial_universe_radius: 40.0,
            max_atoms: 12_000,
            carrying_capacity: 600,
            initial_star_count: 16,
            enable_life: true,
            status_interval_ticks: 25,
            enable_web_dashboard: true,
            web_port: 5080,
        }
    }
}
