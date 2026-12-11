//! Simplified N-body gravity plus collisions, mergers and black-hole formation.

use crate::matter::{Matter, MatterKind};
use crate::vec3::Vec3;
use crate::world::WorldState;

pub const GRAVITY: f64 = 1.0;
pub const SOFTENING: f64 = 0.5;
pub const MERGE_DISTANCE: f64 = 1.2;
pub const BLACK_HOLE_FORMATION_MASS: f64 = 15.0;
const MAX_SPEED: f64 = 50.0;

pub struct Gravity;

impl Gravity {
    pub fn step(world: &mut WorldState, dt: f64) {
        world.matter.retain(|matter| matter.alive);
        world.atoms.retain(|atom| atom.alive);
        world.molecules.retain(|molecule| molecule.alive);

        let n = world.matter.len();
        let black_hole_count = world.black_holes.len();

        if n == 0 && black_hole_count == 0 {
            return;
        }

        // AccretionRate is a per-step rate; it resets every step.
        for black_hole in &mut world.black_holes {
            black_hole.accretion_rate = 0.0;
        }

        let mut acceleration = vec![Vec3::zero(); n];
        let mut black_hole_acceleration = vec![Vec3::zero(); black_hole_count];
        let mut atom_acceleration = vec![Vec3::zero(); world.atoms.len()];
        let mut molecule_acceleration = vec![Vec3::zero(); world.molecules.len()];

        for i in 0..n {
            for j in (i + 1)..n {
                let delta = world.matter[j].position - world.matter[i].position;

                let distance_squared =
                    delta.length_squared() + SOFTENING * SOFTENING;
                let inverse_distance = 1.0 / distance_squared.sqrt();
                let inverse_cube =
                    inverse_distance * inverse_distance * inverse_distance;

                let direction = delta * inverse_cube;

                acceleration[i] += direction * (GRAVITY * world.matter[j].mass);
                acceleration[j] -= direction * (GRAVITY * world.matter[i].mass);
            }
        }

        // Matter and black holes pull on each other.
        for b in 0..black_hole_count {
            let black_hole_position = world.black_holes[b].position;
            let black_hole_mass = world.black_holes[b].mass;
            let soft = world.black_holes[b].radius().max(SOFTENING);

            for i in 0..n {
                let delta = black_hole_position - world.matter[i].position;

                let distance_squared = delta.length_squared() + soft * soft;
                let inverse_distance = 1.0 / distance_squared.sqrt();
                let inverse_cube =
                    inverse_distance * inverse_distance * inverse_distance;

                let pull = delta * (GRAVITY * black_hole_mass * inverse_cube);

                acceleration[i] += pull;

                if black_hole_mass > 0.0 {
                    black_hole_acceleration[b] -=
                        pull * (world.matter[i].mass / black_hole_mass);
                }
            }

            for i in 0..world.atoms.len() {
                if !world.atoms[i].alive {
                    continue;
                }

                let delta = black_hole_position - world.atoms[i].position;

                let distance_squared = delta.length_squared() + soft * soft;
                let inverse_distance = 1.0 / distance_squared.sqrt();
                let inverse_cube =
                    inverse_distance * inverse_distance * inverse_distance;

                atom_acceleration[i] +=
                    delta * (GRAVITY * black_hole_mass * inverse_cube);
            }

            for i in 0..world.molecules.len() {
                if !world.molecules[i].alive {
                    continue;
                }

                let delta = black_hole_position - world.molecules[i].position;

                let distance_squared = delta.length_squared() + soft * soft;
                let inverse_distance = 1.0 / distance_squared.sqrt();
                let inverse_cube =
                    inverse_distance * inverse_distance * inverse_distance;

                molecule_acceleration[i] +=
                    delta * (GRAVITY * black_hole_mass * inverse_cube);
            }
        }

        // Black holes also pull on each other.
        for i in 0..black_hole_count {
            for j in (i + 1)..black_hole_count {
                let a = &world.black_holes[i];
                let b = &world.black_holes[j];

                let delta = b.position - a.position;
                let soft = (a.radius() + b.radius()).max(SOFTENING);

                let distance_squared = delta.length_squared() + soft * soft;
                let inverse_distance = 1.0 / distance_squared.sqrt();
                let inverse_cube =
                    inverse_distance * inverse_distance * inverse_distance;

                let pull = delta * (GRAVITY * b.mass * inverse_cube);

                black_hole_acceleration[i] += pull;

                if b.mass > 0.0 {
                    black_hole_acceleration[j] -= pull * (a.mass / b.mass);
                }
            }
        }

        for i in 0..n {
            let body = &mut world.matter[i];

            if !body.alive {
                continue;
            }

            body.velocity += acceleration[i] * dt;
            body.velocity = clamp_speed(body.velocity);
            body.position += body.velocity * dt;
        }

        for i in 0..world.atoms.len() {
            let atom = &mut world.atoms[i];

            if !atom.alive {
                continue;
            }

            atom.velocity += atom_acceleration[i] * dt;
            atom.velocity = clamp_speed(atom.velocity);
            atom.position += atom.velocity * dt;
        }

        for i in 0..world.molecules.len() {
            let molecule = &mut world.molecules[i];

            if !molecule.alive {
                continue;
            }

            molecule.velocity += molecule_acceleration[i] * dt;
            molecule.velocity = clamp_speed(molecule.velocity);
            molecule.position += molecule.velocity * dt;
        }

        for i in 0..black_hole_count {
            let black_hole = &mut world.black_holes[i];

            black_hole.velocity += black_hole_acceleration[i] * dt;
            black_hole.velocity = clamp_speed(black_hole.velocity);
            black_hole.position += black_hole.velocity * dt;
        }

        capture_into_black_holes(world, dt);
        merge_collisions(world);
        merge_black_holes(world, dt);
    }
}

fn clamp_speed(velocity: Vec3) -> Vec3 {
    let speed = velocity.length();

    if speed > MAX_SPEED {
        velocity * (MAX_SPEED / speed)
    } else {
        velocity
    }
}

fn capture_into_black_holes(world: &mut WorldState, dt: f64) {
    if world.black_holes.is_empty() {
        return;
    }

    for b in 0..world.black_holes.len() {
        let black_hole_position = world.black_holes[b].position;
        let black_hole_radius = world.black_holes[b].radius();

        for i in 0..world.matter.len() {
            if !world.matter[i].alive {
                continue;
            }

            if Vec3::distance(black_hole_position, world.matter[i].position) > black_hole_radius {
                continue;
            }

            let mass = world.matter[i].mass;
            let velocity = world.matter[i].velocity;
            world.matter[i].alive = false;
            world.black_holes[b].absorb(mass, velocity, dt);
        }

        // Chemistry turns matter into atoms and molecules, so black holes must
        // be able to swallow those pools as well.
        for i in 0..world.atoms.len() {
            if !world.atoms[i].alive {
                continue;
            }

            if Vec3::distance(black_hole_position, world.atoms[i].position) > black_hole_radius {
                continue;
            }

            let mass = world.atoms[i].mass();
            let velocity = world.atoms[i].velocity;
            world.atoms[i].alive = false;
            world.black_holes[b].absorb(mass, velocity, dt);
        }

        for i in 0..world.molecules.len() {
            if !world.molecules[i].alive {
                continue;
            }

            if Vec3::distance(black_hole_position, world.molecules[i].position) > black_hole_radius {
                continue;
            }

            let mass = world.molecules[i].mass();
            let velocity = world.molecules[i].velocity;
            world.molecules[i].alive = false;
            world.black_holes[b].absorb(mass, velocity, dt);
        }
    }

    world.matter.retain(|matter| matter.alive);
    world.atoms.retain(|atom| atom.alive);
    world.molecules.retain(|molecule| molecule.alive);
}

fn merge_collisions(world: &mut WorldState) {
    loop {
        let mut merged_any = false;

        'outer: for i in 0..world.matter.len() {
            for j in (i + 1)..world.matter.len() {
                let a = &world.matter[i];
                let b = &world.matter[j];

                if !a.alive || !b.alive {
                    continue;
                }

                let distance = Vec3::distance(a.position, b.position);

                if distance > MERGE_DISTANCE + a.radius() + b.radius() {
                    continue;
                }

                let (a_mass, a_velocity, a_position, a_kind) =
                    (a.mass, a.velocity, a.position, a.kind);
                let (b_mass, b_velocity, b_position, b_kind) =
                    (b.mass, b.velocity, b.position, b.kind);

                let total_mass = a_mass + b_mass;
                let momentum = a_velocity * a_mass + b_velocity * b_mass;
                let position = (a_position * a_mass + b_position * b_mass) / total_mass;

                let merged_kind = if a_kind == MatterKind::Star || b_kind == MatterKind::Star {
                    MatterKind::Star
                } else {
                    MatterKind::Dust
                };

                let merged = &mut world.matter[i];
                merged.position = position;
                merged.velocity = momentum / total_mass;
                merged.mass = total_mass;
                merged.kind = merged_kind;

                world.matter[j].alive = false;

                merged_any = true;
                break 'outer;
            }
        }

        if !merged_any {
            break;
        }
    }

    resolve_black_holes(world);

    world.matter.retain(|matter| matter.alive);
}

fn resolve_black_holes(world: &mut WorldState) {
    for i in 0..world.matter.len() {
        if !world.matter[i].alive {
            continue;
        }

        if world.matter[i].mass < BLACK_HOLE_FORMATION_MASS {
            continue;
        }

        let mass = world.matter[i].mass;
        let position = world.matter[i].position;
        let velocity = world.matter[i].velocity;
        let id = world.new_id();

        world.black_holes.push(crate::blackhole::BlackHole {
            id,
            mass,
            position,
            velocity,
            formed_at_age: world.age(),
            ..crate::blackhole::BlackHole::default()
        });

        world.matter[i].alive = false;
    }
}

fn merge_black_holes(world: &mut WorldState, dt: f64) {
    loop {
        let mut merged_any = false;

        'outer: for i in 0..world.black_holes.len() {
            for j in (i + 1)..world.black_holes.len() {
                let a = &world.black_holes[i];
                let b = &world.black_holes[j];

                let distance = Vec3::distance(a.position, b.position);

                if distance > a.radius() + b.radius() {
                    continue;
                }

                let a_mass = a.mass;
                let a_position = a.position;
                let b_mass = b.mass;
                let b_position = b.position;
                let b_velocity = b.velocity;
                let b_formed_at_age = b.formed_at_age;

                let total_mass = a_mass + b_mass;
                let position = (a_position * a_mass + b_position * b_mass) / total_mass;

                let a = &mut world.black_holes[i];
                a.position = position;
                a.absorb(b_mass, b_velocity, dt);

                if b_formed_at_age < a.formed_at_age {
                    a.formed_at_age = b_formed_at_age;
                }

                world.black_holes.remove(j);

                merged_any = true;
                break 'outer;
            }
        }

        if !merged_any {
            break;
        }
    }
}

/// Kept for API completeness with the C# model.
pub fn merge(a: &mut Matter, b: &mut Matter) {
    let total_mass = a.mass + b.mass;

    let momentum = a.velocity * a.mass + b.velocity * b.mass;
    let position = (a.position * a.mass + b.position * b.mass) / total_mass;

    a.position = position;
    a.velocity = momentum / total_mass;
    a.mass = total_mass;
    a.kind = if a.kind == MatterKind::Star || b.kind == MatterKind::Star {
        MatterKind::Star
    } else {
        MatterKind::Dust
    };

    b.alive = false;
}
