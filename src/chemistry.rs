//! Matter -> atoms -> molecules -> organic polymers.

use crate::atom::{Atom, Element};
use crate::molecule::{Molecule, MoleculeKind};
use crate::random::RandomManager;
use crate::universe_rules::{ATOM_FORMATION_TEMPERATURE, MOLECULE_FORMATION_TEMPERATURE};
use crate::vec3::Vec3;
use crate::world::WorldState;
use std::collections::{HashMap, HashSet};

struct Reaction {
    product: MoleculeKind,
    inputs: &'static [Element],
    max_temperature: f64,
    weight: i32,
}

const REACTIONS: &[Reaction] = &[
    Reaction {
        product: MoleculeKind::Hydrogen,
        inputs: &[Element::Hydrogen, Element::Hydrogen],
        max_temperature: 5000.0,
        weight: 1,
    },
    Reaction {
        product: MoleculeKind::Water,
        inputs: &[Element::Hydrogen, Element::Hydrogen, Element::Oxygen],
        max_temperature: 500.0,
        weight: 2,
    },
    Reaction {
        product: MoleculeKind::CarbonDioxide,
        inputs: &[Element::Carbon, Element::Oxygen, Element::Oxygen],
        max_temperature: 500.0,
        weight: 1,
    },
    Reaction {
        product: MoleculeKind::Methane,
        inputs: &[
            Element::Carbon,
            Element::Hydrogen,
            Element::Hydrogen,
            Element::Hydrogen,
            Element::Hydrogen,
        ],
        max_temperature: 500.0,
        weight: 1,
    },
    Reaction {
        product: MoleculeKind::Ammonia,
        inputs: &[
            Element::Nitrogen,
            Element::Hydrogen,
            Element::Hydrogen,
            Element::Hydrogen,
        ],
        max_temperature: 500.0,
        weight: 1,
    },
    Reaction {
        product: MoleculeKind::AminoAcid,
        inputs: &[
            Element::Carbon,
            Element::Hydrogen,
            Element::Hydrogen,
            Element::Oxygen,
            Element::Nitrogen,
        ],
        max_temperature: 500.0,
        weight: 4,
    },
    Reaction {
        product: MoleculeKind::Nucleotide,
        inputs: &[
            Element::Carbon,
            Element::Carbon,
            Element::Hydrogen,
            Element::Hydrogen,
            Element::Oxygen,
            Element::Oxygen,
            Element::Nitrogen,
            Element::Nitrogen,
        ],
        max_temperature: 500.0,
        weight: 4,
    },
];

pub struct ChemicalReactions;

impl ChemicalReactions {
    pub fn try_synthesize(
        atoms: &mut [Atom],
        pool: &mut HashMap<Element, Vec<usize>>,
        temperature: f64,
        random: &mut RandomManager,
    ) -> Option<Molecule> {
        let mut eligible: Vec<usize> = Vec::new();

        for (index, reaction) in REACTIONS.iter().enumerate() {
            if temperature > reaction.max_temperature {
                continue;
            }

            if !has_inputs(pool, reaction.inputs) {
                continue;
            }

            for _ in 0..reaction.weight {
                eligible.push(index);
            }
        }

        if eligible.is_empty() {
            return None;
        }

        let chosen = &REACTIONS[eligible[random.pick_index(eligible.len())]];

        let mut selected = Vec::with_capacity(chosen.inputs.len());

        for element in chosen.inputs {
            let list = pool.get_mut(element).expect("reaction inputs checked");
            let atom_index = list.pop().expect("reaction inputs checked");
            let atom = &mut atoms[atom_index];
            atom.alive = false;
            selected.push((atom.position, atom.velocity));
        }

        let mut position = Vec3::zero();
        let mut velocity = Vec3::zero();

        for (atom_position, atom_velocity) in &selected {
            position += *atom_position;
            velocity += *atom_velocity;
        }

        let count = selected.len() as f64;
        position = position / count;
        velocity = velocity / count;

        Some(Molecule {
            // The reference implementation draws an id from the PRNG here,
            // then the engine overwrites it with world.NewId().
            id: random.next_int(1, i32::MAX),
            kind: chosen.product,
            position,
            velocity,
            atom_count: selected.len() as i32,
            alive: true,
        })
    }

    pub fn polymerize(
        molecules: &mut [Molecule],
        random: &mut RandomManager,
        required: usize,
    ) -> Option<Molecule> {
        let alive: Vec<usize> = molecules
            .iter()
            .enumerate()
            .filter(|(_, molecule)| {
                molecule.alive
                    && molecule.is_organic()
                    && molecule.kind != MoleculeKind::OrganicPolymer
            })
            .map(|(index, _)| index)
            .collect();

        if alive.len() < required {
            return None;
        }

        let mut chosen = Vec::with_capacity(required);
        let mut used = HashSet::new();

        while chosen.len() < required {
            let index = alive[random.pick_index(alive.len())];
            let id = molecules[index].id;

            if !used.insert(id) {
                continue;
            }

            chosen.push(index);
        }

        let mut position = Vec3::zero();
        let mut velocity = Vec3::zero();
        let mut atom_count = 0;

        for index in chosen {
            let molecule = &mut molecules[index];
            molecule.alive = false;
            position += molecule.position;
            velocity += molecule.velocity;
            atom_count += molecule.atom_count;
        }

        let count = required as f64;

        Some(Molecule {
            // Consumes one PRNG value, matching the reference implementation.
            id: random.next_int(1, i32::MAX),
            kind: MoleculeKind::OrganicPolymer,
            position: position / count,
            velocity: velocity / count,
            atom_count,
            alive: true,
        })
    }
}

fn has_inputs(pool: &HashMap<Element, Vec<usize>>, inputs: &[Element]) -> bool {
    let mut counts: HashMap<Element, usize> = HashMap::new();

    for element in inputs {
        *counts.entry(*element).or_insert(0) += 1;
    }

    for (element, needed) in counts {
        match pool.get(&element) {
            Some(atoms) if atoms.len() >= needed => {}
            _ => return false,
        }
    }

    true
}

pub struct ChemistryEngine {
    max_atoms: usize,
}

impl ChemistryEngine {
    pub fn new(max_atoms: usize) -> Self {
        Self { max_atoms }
    }

    pub fn step(&self, world: &mut WorldState, dt: f64) {
        if world.temperature > ATOM_FORMATION_TEMPERATURE {
            return;
        }

        self.condense_matter(world);

        if world.temperature > MOLECULE_FORMATION_TEMPERATURE {
            return;
        }

        self.synthesize(world, dt);
        self.polymerize(world, dt);
    }

    fn condense_matter(&self, world: &mut WorldState) {
        if world.atoms.len() >= self.max_atoms {
            return;
        }

        let mut index = 0;

        while index < world.matter.len() {
            if world.atoms.len() >= self.max_atoms {
                break;
            }

            if !world.matter[index].alive {
                index += 1;
                continue;
            }

            // Star cores do not condense; they stay as black-hole seeds.
            if world.matter[index].kind == crate::matter::MatterKind::Star {
                index += 1;
                continue;
            }

            // A significant fraction of the particles condense each step; the
            // rest stays around for gravity.
            if !world.random.chance(0.35) {
                index += 1;
                continue;
            }

            let atom_count = world.random.next_int(10, 21);
            let base_position = world.matter[index].position;
            let base_velocity = world.matter[index].velocity;

            for _ in 0..atom_count {
                if world.atoms.len() >= self.max_atoms {
                    break;
                }

                let kind = pick_element(&mut world.random);
                let position = base_position
                    + Vec3::new(
                        world.random.gaussian() * 0.3,
                        world.random.gaussian() * 0.3,
                        world.random.gaussian() * 0.3,
                    );
                let id = world.new_id();

                world.atoms.push(Atom {
                    id,
                    kind,
                    position,
                    velocity: base_velocity,
                    alive: true,
                });
            }

            world.matter[index].alive = false;
            index += 1;
        }

        world.matter.retain(|matter| matter.alive);
    }

    fn synthesize(&self, world: &mut WorldState, dt: f64) {
        let mut pool: HashMap<Element, Vec<usize>> = HashMap::new();

        for (index, atom) in world.atoms.iter().enumerate() {
            if atom.alive {
                pool.entry(atom.kind).or_default().push(index);
            }
        }

        let attempts = ((if world.temperature > crate::universe_rules::ORGANIC_FORMATION_TEMPERATURE {
            3.0
        } else {
            14.0
        }) * dt.min(5.0)) as i32;
        let attempts = attempts.max(1);

        for _ in 0..attempts {
            let molecule = ChemicalReactions::try_synthesize(
                &mut world.atoms,
                &mut pool,
                world.temperature,
                &mut world.random,
            );

            let Some(mut molecule) = molecule else {
                continue;
            };

            molecule.id = world.new_id();
            world.molecules.push(molecule);
        }

        world.atoms.retain(|atom| atom.alive);
    }

    fn polymerize(&self, world: &mut WorldState, dt: f64) {
        if world.temperature > crate::universe_rules::ORGANIC_FORMATION_TEMPERATURE {
            return;
        }

        if !world.random.chance(0.25 * dt) {
            return;
        }

        let Some(mut polymer) =
            ChemicalReactions::polymerize(&mut world.molecules, &mut world.random, 4)
        else {
            return;
        };

        polymer.id = world.new_id();
        world.molecules.push(polymer);
    }
}

fn pick_element(random: &mut RandomManager) -> Element {
    let roll = random.next_double();

    if roll < 0.62 {
        Element::Hydrogen
    } else if roll < 0.80 {
        Element::Helium
    } else if roll < 0.88 {
        Element::Carbon
    } else if roll < 0.94 {
        Element::Nitrogen
    } else if roll < 0.99 {
        Element::Oxygen
    } else {
        Element::Iron
    }
}
