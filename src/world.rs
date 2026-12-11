//! The complete, serializable state of the universe.
//!
//! Clock and PRNG are checkpointed separately in the `Checkpoints` table, so
//! they are skipped by the world JSON serializer.

use crate::atom::Atom;
use crate::blackhole::BlackHole;
use crate::cell::Cell;
use crate::clock::SimulationClock;
use crate::environment::Environment;
use crate::matter::Matter;
use crate::molecule::Molecule;
use crate::planet::Planet;
use crate::population::Population;
use crate::random::RandomManager;
use crate::star::Star;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldState {
    #[serde(skip)]
    pub clock: SimulationClock,

    #[serde(skip)]
    pub random: RandomManager,

    pub tick: i64,
    pub scale_factor: f64,
    pub temperature: f64,
    pub epoch: String,
    pub environment: Environment,
    pub matter: Vec<Matter>,
    pub atoms: Vec<Atom>,
    pub molecules: Vec<Molecule>,
    pub cells: Vec<Cell>,
    pub stars: Vec<Star>,
    pub planets: Vec<Planet>,
    pub black_holes: Vec<BlackHole>,
    pub populations: Vec<Population>,
    pub life_started: bool,
    pub first_atoms_logged: bool,
    pub first_molecule_logged: bool,
    pub first_organic_logged: bool,
    pub first_star_logged: bool,
    pub first_planet_logged: bool,
    pub first_neutron_star_logged: bool,
    pub first_black_hole_logged: bool,
    pub next_id: i32,
}

impl Default for WorldState {
    fn default() -> Self {
        Self {
            clock: SimulationClock::default(),
            random: RandomManager::default(),
            tick: 0,
            scale_factor: 1.0,
            temperature: 1.0e10,
            epoch: "Inflation".to_string(),
            environment: Environment::default(),
            matter: Vec::new(),
            atoms: Vec::new(),
            molecules: Vec::new(),
            cells: Vec::new(),
            stars: Vec::new(),
            planets: Vec::new(),
            black_holes: Vec::new(),
            populations: Vec::new(),
            life_started: false,
            first_atoms_logged: false,
            first_molecule_logged: false,
            first_organic_logged: false,
            first_star_logged: false,
            first_planet_logged: false,
            first_neutron_star_logged: false,
            first_black_hole_logged: false,
            next_id: 1,
        }
    }
}

impl WorldState {
    pub fn new_id(&mut self) -> i32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn age(&self) -> f64 {
        self.clock.universe_age
    }

    pub fn redshift(&self) -> f64 {
        1.0 / self.scale_factor.max(1.0e-9) - 1.0
    }

    pub fn living_matter_count(&self) -> usize {
        self.matter.iter().filter(|matter| matter.alive).count()
    }

    pub fn living_atom_count(&self) -> usize {
        self.atoms.iter().filter(|atom| atom.alive).count()
    }

    pub fn living_molecule_count(&self) -> usize {
        self.molecules.iter().filter(|molecule| molecule.alive).count()
    }

    pub fn organic_molecule_count(&self) -> usize {
        self.molecules
            .iter()
            .filter(|molecule| molecule.alive && molecule.is_organic())
            .count()
    }

    pub fn living_cell_count(&self) -> usize {
        self.cells.iter().filter(|cell| cell.alive).count()
    }

    pub fn species_count(&self) -> usize {
        self.populations
            .iter()
            .filter(|population| population.count > 0)
            .count()
    }

    pub fn star_count(&self) -> usize {
        self.stars.iter().filter(|star| star.alive).count()
    }

    pub fn planet_count(&self) -> usize {
        self.planets.len()
    }

    pub fn habitable_planet_count(&self) -> usize {
        self.planets.iter().filter(|planet| planet.is_habitable()).count()
    }

    pub fn neutron_star_count(&self) -> usize {
        self.stars
            .iter()
            .filter(|star| star.alive && star.kind == crate::star::StarKind::NeutronStar)
            .count()
    }

    pub fn total_mass(&self) -> f64 {
        let mut mass: f64 = self
            .matter
            .iter()
            .filter(|matter| matter.alive)
            .map(|matter| matter.mass)
            .sum();
        mass += self
            .atoms
            .iter()
            .filter(|atom| atom.alive)
            .map(|atom| atom.mass())
            .sum::<f64>();
        mass += self
            .molecules
            .iter()
            .filter(|molecule| molecule.alive)
            .map(|molecule| molecule.mass())
            .sum::<f64>();
        mass += self
            .stars
            .iter()
            .filter(|star| star.alive)
            .map(|star| star.mass)
            .sum::<f64>();
        mass += self.planets.iter().map(|planet| planet.mass * 0.001).sum::<f64>();
        mass += self.black_holes.iter().map(|black_hole| black_hole.mass).sum::<f64>();
        mass
    }
}
