//! Immutable snapshots shared between the simulation and the web dashboard.

use crate::universe_rules::EPOCH_NAMES;
use crate::vec3::Vec3;
use crate::world::WorldState;
use crate::{ecology::Biodiversity, storage::EventLogger, universe_rules::UniverseRules};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, RwLock};

pub type SharedSnapshot = Arc<RwLock<Option<Arc<UniverseSnapshot>>>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CountsDto {
    pub matter: usize,
    pub atoms: usize,
    pub molecules: usize,
    pub organic_molecules: usize,
    pub stars: usize,
    pub planets: usize,
    pub habitable_planets: usize,
    pub neutron_stars: usize,
    pub black_holes: usize,
    pub cells: usize,
    pub species: usize,
    pub total_mass: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentDto {
    pub temperature: f64,
    pub resource_level: f64,
    pub water: f64,
    pub oxygen: f64,
    pub radiation: f64,
    pub habitability: f64,
    pub carrying_capacity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PopulationDto {
    pub species_key: String,
    pub name: String,
    pub planet_id: i32,
    pub planet_name: String,
    pub planet_type: String,
    pub count: i32,
    pub generation: i32,
    pub average_energy: f64,
    pub average_fitness: f64,
    pub average_size: f64,
    pub is_producer: bool,
    pub trophic_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatterPointDto {
    pub id: i32,
    pub mass: f64,
    pub position: Vec3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtomPointDto {
    pub id: i32,
    pub element: String,
    pub position: Vec3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CellPointDto {
    pub id: i32,
    pub planet_id: i32,
    pub is_producer: bool,
    pub position: Vec3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarDto {
    pub id: i32,
    pub name: String,
    pub kind: String,
    pub mass: f64,
    pub radius: f64,
    pub surface_temperature_k: f64,
    pub luminosity: f64,
    pub planet_count: usize,
    pub life_bearing_planet_count: usize,
    pub position: Vec3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanetDto {
    pub id: i32,
    pub name: String,
    pub star_id: i32,
    pub star_name: String,
    pub planet_type: String,
    pub orbit_radius: f64,
    pub mass: f64,
    pub surface_temperature_k: f64,
    pub water: f64,
    pub oxygen: f64,
    pub atmosphere: f64,
    pub habitability_score: f64,
    pub has_life: bool,
    pub cell_count: usize,
    pub species_count: usize,
    pub position: Vec3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackHoleDto {
    pub id: i32,
    pub mass: f64,
    pub radius: f64,
    pub schwarzschild_radius: f64,
    pub hawking_temperature: f64,
    pub formed_at_age: f64,
    pub position: Vec3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPoint {
    pub tick: i64,
    pub age: f64,
    pub temperature: f64,
    pub matter: usize,
    pub atoms: usize,
    pub molecules: usize,
    pub organic_molecules: usize,
    pub stars: usize,
    pub planets: usize,
    pub habitable_planets: usize,
    pub cells: usize,
    pub species: usize,
    pub shannon: f64,
    pub habitability: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventDto {
    pub universe_age: f64,
    pub message: String,
    pub created_at_utc: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UniverseSnapshot {
    pub tick: i64,
    pub age: f64,
    pub temperature: f64,
    pub epoch: String,
    pub epoch_index: usize,
    pub epochs: Vec<String>,
    pub scale_factor: f64,
    pub redshift: f64,
    pub life_started: bool,
    pub captured_at_utc: DateTime<Utc>,
    pub counts: CountsDto,
    pub environment: EnvironmentDto,
    pub stars: Vec<StarDto>,
    pub planets: Vec<PlanetDto>,
    pub populations: Vec<PopulationDto>,
    pub black_holes: Vec<BlackHoleDto>,
    pub matter: Vec<MatterPointDto>,
    pub atoms: Vec<AtomPointDto>,
    pub cells: Vec<CellPointDto>,
    pub events: Vec<EventDto>,
    pub history: Vec<HistoryPoint>,
}

pub const HISTORY_LIMIT: usize = 600;
const MAX_POPULATIONS: usize = 120;
const MAX_EVENTS: usize = 60;
const MAX_STARS: usize = 60;
const MAX_PLANETS: usize = 120;
const MAX_MATTER_SAMPLE: usize = 300;
const MAX_ATOM_SAMPLE: usize = 200;
const MAX_CELL_SAMPLE: usize = 200;

pub struct UniverseMonitor {
    history: VecDeque<HistoryPoint>,
    current: SharedSnapshot,
}

impl UniverseMonitor {
    pub fn new(world: &WorldState, logger: &EventLogger) -> Self {
        let history = VecDeque::new();
        let snapshot = capture(world, logger, &history);

        Self {
            history,
            current: Arc::new(RwLock::new(Some(Arc::new(snapshot)))),
        }
    }

    pub fn shared(&self) -> SharedSnapshot {
        self.current.clone()
    }

    pub fn publish(&mut self, world: &WorldState, logger: &EventLogger) {
        let point = sample(world);

        self.history.push_back(point);

        while self.history.len() > HISTORY_LIMIT {
            self.history.pop_front();
        }

        let snapshot = Arc::new(capture(world, logger, &self.history));

        if let Ok(mut current) = self.current.write() {
            *current = Some(snapshot);
        }
    }
}

fn capture(
    world: &WorldState,
    logger: &EventLogger,
    history: &VecDeque<HistoryPoint>,
) -> UniverseSnapshot {
    let epoch = UniverseRules::epoch_name(world.temperature);
    let epoch_index = EPOCH_NAMES
        .iter()
        .position(|name| *name == epoch)
        .unwrap_or(0);

    let environment = &world.environment;

    let mut cells_by_planet: HashMap<i32, Vec<usize>> = HashMap::new();

    for (index, cell) in world.cells.iter().enumerate() {
        if cell.alive {
            cells_by_planet
                .entry(cell.planet_id)
                .or_default()
                .push(index);
        }
    }

    let mut stars: Vec<&crate::star::Star> =
        world.stars.iter().filter(|star| star.alive).collect();
    stars.sort_by(|a, b| {
        b.mass
            .partial_cmp(&a.mass)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    stars.truncate(MAX_STARS);

    let stars = stars
        .into_iter()
        .map(|star| {
            let planet_list: Vec<&crate::planet::Planet> = world
                .planets
                .iter()
                .filter(|planet| planet.star_id == star.id)
                .collect();

            let life_planets = planet_list
                .iter()
                .filter(|planet| {
                    planet.has_life
                        || cells_by_planet
                            .get(&planet.id)
                            .is_some_and(|cells| !cells.is_empty())
                })
                .count();

            StarDto {
                id: star.id,
                name: star.name.clone(),
                kind: star.kind_name().to_string(),
                mass: star.mass,
                radius: star.radius,
                surface_temperature_k: star.surface_temperature_k,
                luminosity: star.luminosity,
                planet_count: planet_list.len(),
                life_bearing_planet_count: life_planets,
                position: star.position,
            }
        })
        .collect();

    let mut planets: Vec<&crate::planet::Planet> = world.planets.iter().collect();

    planets.sort_by(|a, b| {
        b.has_life
            .cmp(&a.has_life)
            .then_with(|| {
                b.habitability_score()
                    .partial_cmp(&a.habitability_score())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.star_id.cmp(&b.star_id))
            .then_with(|| {
                a.orbit_radius
                    .partial_cmp(&b.orbit_radius)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    planets.truncate(MAX_PLANETS);

    let planets = planets
        .into_iter()
        .map(|planet| {
            let planet_cells = cells_by_planet.get(&planet.id);

            let cell_count = planet_cells.map(Vec::len).unwrap_or(0);
            let species_count = planet_cells
                .map(|indices| {
                    let species: HashSet<String> = indices
                        .iter()
                        .map(|index| world.cells[*index].species_key())
                        .collect();
                    species.len()
                })
                .unwrap_or(0);

            PlanetDto {
                id: planet.id,
                name: planet.name.clone(),
                star_id: planet.star_id,
                star_name: planet.star_name.clone(),
                planet_type: planet.type_name().to_string(),
                orbit_radius: planet.orbit_radius,
                mass: planet.mass,
                surface_temperature_k: planet.surface_temperature_k,
                water: planet.water,
                oxygen: planet.oxygen,
                atmosphere: planet.atmosphere,
                habitability_score: planet.habitability_score(),
                has_life: planet.has_life || cell_count > 0,
                cell_count,
                species_count,
                position: planet.position,
            }
        })
        .collect();

    let mut populations: Vec<&crate::population::Population> = world
        .populations
        .iter()
        .filter(|population| population.count > 0)
        .collect();
    populations.sort_by(|a, b| b.count.cmp(&a.count));
    populations.truncate(MAX_POPULATIONS);

    let populations = populations
        .into_iter()
        .map(|population| PopulationDto {
            species_key: population.species_key.clone(),
            name: population.name.clone(),
            planet_id: population.planet_id,
            planet_name: population.planet_name.clone(),
            planet_type: population.planet_type.clone(),
            count: population.count,
            generation: population.generation,
            average_energy: population.average_energy,
            average_fitness: population.average_fitness,
            average_size: population.average_size,
            is_producer: population.is_producer,
            trophic_level: population.trophic_level.clone(),
        })
        .collect();

    let mut black_holes: Vec<&crate::blackhole::BlackHole> =
        world.black_holes.iter().collect();
    black_holes.sort_by(|a, b| {
        b.mass
            .partial_cmp(&a.mass)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let black_holes = black_holes
        .into_iter()
        .map(|black_hole| BlackHoleDto {
            id: black_hole.id,
            mass: black_hole.mass,
            radius: black_hole.radius(),
            schwarzschild_radius: black_hole.schwarzschild_radius(),
            hawking_temperature: black_hole.hawking_temperature(),
            formed_at_age: black_hole.formed_at_age,
            position: black_hole.position,
        })
        .collect();

    let matter = world
        .matter
        .iter()
        .filter(|matter| matter.alive)
        .take(MAX_MATTER_SAMPLE)
        .map(|matter| MatterPointDto {
            id: matter.id,
            mass: matter.mass,
            position: matter.position,
        })
        .collect();

    let atoms = world
        .atoms
        .iter()
        .filter(|atom| atom.alive)
        .take(MAX_ATOM_SAMPLE)
        .map(|atom| AtomPointDto {
            id: atom.id,
            element: atom.symbol().to_string(),
            position: atom.position,
        })
        .collect();

    let cells = world
        .cells
        .iter()
        .filter(|cell| cell.alive)
        .take(MAX_CELL_SAMPLE)
        .map(|cell| CellPointDto {
            id: cell.id,
            planet_id: cell.planet_id,
            is_producer: cell.is_producer,
            position: cell.position,
        })
        .collect();

    let events = logger
        .recent_events(MAX_EVENTS)
        .into_iter()
        .map(|event| EventDto {
            universe_age: event.universe_age,
            message: event.message,
            created_at_utc: event.created_at_utc,
        })
        .collect();

    UniverseSnapshot {
        tick: world.tick,
        age: world.age(),
        temperature: world.temperature,
        epoch: epoch.to_string(),
        epoch_index,
        epochs: EPOCH_NAMES.iter().map(|name| name.to_string()).collect(),
        scale_factor: world.scale_factor,
        redshift: world.redshift(),
        life_started: world.life_started,
        captured_at_utc: Utc::now(),
        counts: CountsDto {
            matter: world.living_matter_count(),
            atoms: world.living_atom_count(),
            molecules: world.living_molecule_count(),
            organic_molecules: world.organic_molecule_count(),
            stars: world.star_count(),
            planets: world.planet_count(),
            habitable_planets: world.habitable_planet_count(),
            neutron_stars: world.neutron_star_count(),
            black_holes: world.black_holes.len(),
            cells: world.living_cell_count(),
            species: world.species_count(),
            total_mass: world.total_mass(),
        },
        environment: EnvironmentDto {
            temperature: environment.temperature,
            resource_level: environment.resource_level,
            water: environment.water,
            oxygen: environment.oxygen,
            radiation: environment.radiation,
            habitability: environment.habitability(),
            carrying_capacity: environment.carrying_capacity,
        },
        stars,
        planets,
        populations,
        black_holes,
        matter,
        atoms,
        cells,
        events,
        history: history.iter().cloned().collect(),
    }
}

fn sample(world: &WorldState) -> HistoryPoint {
    HistoryPoint {
        tick: world.tick,
        age: world.age(),
        temperature: world.temperature,
        matter: world.living_matter_count(),
        atoms: world.living_atom_count(),
        molecules: world.living_molecule_count(),
        organic_molecules: world.organic_molecule_count(),
        stars: world.star_count(),
        planets: world.planet_count(),
        habitable_planets: world.habitable_planet_count(),
        cells: world.living_cell_count(),
        species: world.species_count(),
        shannon: Biodiversity::shannon_index(&world.cells),
        habitability: world.environment.habitability(),
    }
}
