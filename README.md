# univerustie

A deterministic, single-process universe simulation in Rust — a direct
port of the C# **BlackHole Universe**. It starts at the Big Bang and
evolves through cooling, structure formation, chemistry, abiogenesis and
biological evolution, all in real time in the console, with SQLite
persistence.

```
Big Bang
  -> gravity / structure formation
  -> cooling (thermodynamics)
  -> atoms condense
  -> molecules synthesize
  -> organic compounds polymerize
  -> first cells appear
  -> ecology, predation, reproduction
  -> natural selection and biodiversity
```

## Run

```bash
cd rust/univerustie
cargo run --release
```

Press `Ctrl+C` to stop. The full world state is saved on shutdown and
restored the next time you start, so the universe continues exactly where
it left off.

A stable Rust toolchain with edition 2024 support is required. Crates:
`serde`/`serde_json`, `chrono`, `rusqlite` (bundled SQLite) and `ctrlc`.

## Live web dashboard

The simulation starts a local, read-only dashboard alongside the console
loop:

```
http://127.0.0.1:5080
```

If that port is busy, the next free port in `5080-5089` is used; the
actual URL is printed on startup. The page polls `/api/state` once per
second and shows the current epoch, temperature, tick, entity counts,
live charts, environment gauges, black holes, dominant species and the
event log.

It also includes a real-time cosmic map with two focus modes:

- **Overview** — frames the whole simulation (stars, planets, matter,
  atoms, cells and black holes).
- **Follow life (alt target)** — frames life-bearing planets and their
  sampled cells, falling back to habitable candidates until life
  emerges.

The map samples matter, atoms and cells to keep each snapshot small, and
the API exposes the same positions. `/api/health` returns a tiny
health/status payload.

The dashboard binds to `127.0.0.1` only and has no external JavaScript
or CSS dependencies. Disable it or change the port in `src/config.rs`:

| Option | Default | Meaning |
| --- | --- | --- |
| `enable_web_dashboard` | true | start the localhost panel |
| `web_port` | 5080 | first port to try |

## What you will see

Each status line reports the tick, universe age (million years),
temperature, epoch and entity counts:

```
Tick    575 | yas    401.5 Myr | T    2.5e2 K | Life
  madde    7 | atom  704 | molekul  999 (organik  22) | yildiz  16 (notron  0) | gezegen  60 | kara delik  1 | hucre  600 | tur  72
  Shannon=2.60 genetik=0.234 tur=72 birey=600 | su 0.48 O2 1.00 kaynak 5000
```

Milestones (first atoms, first molecules, first organics, first black
hole, first life, mass extinction) are printed and written to the
`events` table.

## Simulation pipeline

Every physics sub-step runs the systems in this order:

1. `SimulationClock` advances and `Thermodynamics`/`Spacetime` update
   temperature and scale factor.
2. `Gravity` integrates N-body motion, merges collisions and turns
   sufficiently massive remnants into black holes.
3. `ChemistryEngine` condenses matter into atoms, synthesizes molecules
   from temperature-dependent recipes and polymerizes organic compounds.
4. `Ecosystem` updates the environment, starts life when conditions
   allow, then runs metabolism, adaptation, predation, reproduction and
   natural selection.

## Epochs

| Temperature | Epoch | What happens |
| --- | --- | --- |
| > 1e9 K | Inflation | matter/space expanding |
| > 1e6 K | Nucleosynthesis | particles and light elements |
| > 5000 K | Recombination | atoms form, universe clears |
| > 500 K | First Stars | stars, black holes, molecules |
| > 350 K | Chemistry | organic chemistry accelerates |
| > 200 K | Life | first cells, ecosystems |
| ≤ 200 K | Evolution | selection, adaptation, biodiversity |

Thresholds live in `src/universe_rules.rs`.

## Project layout

```
src/main.rs          startup, checkpoint load, dashboard, Ctrl+C wiring
src/engine.rs        engine loop, status output, milestones
src/world.rs         world state, ids, derived counts
src/clock.rs         simulation clock
src/random.rs        deterministic xorshift64* RNG
src/config.rs        configuration defaults
src/storage.rs       SQLite checkpoints and event log
src/bigbang.rs       Big Bang creation
src/universe_rules.rs epoch rules
src/blackhole.rs     black holes
src/vec3.rs          vector math
src/matter.rs        matter particles
src/gravity.rs       N-body gravity, collisions, black-hole formation
src/energy.rs        physical constants and energy helpers
src/thermodynamics.rs cooling curve
src/spacetime.rs     expansion / scale factor
src/atom.rs          chemical elements
src/molecule.rs      molecules
src/chemistry.rs     reactions and chemistry engine
src/dna.rs           genomes
src/cell.rs          cells
src/biology.rs       metabolism, mutation, reproduction
src/environment.rs   environment state
src/ecology.rs       ecosystem, food chain, biodiversity
src/evolution.rs     genetics, populations, natural selection
src/planet.rs        planets and orbits
src/star.rs          stars
src/monitor.rs       dashboard snapshot publisher and DTOs
src/server.rs        standard-library localhost HTTP dashboard
web/                 dashboard HTML and CSS
```

## Persistence

`universe.db` contains (same schema as the C# reference):

- `Checkpoints` — one row with tick, universe age, PRNG state and the
  complete world as JSON in `WorldJson`.
- `Events` — human-readable event history with universe age.

Old databases are migrated automatically: the `WorldJson` column is
added if it does not exist. If the JSON cannot be read, the simulation
falls back to a fresh Big Bang while preserving the saved age/PRNG state.
A C# checkpoint database can be read and resumed by this port.

## Determinism

All randomness goes through `RandomManager` (xorshift64*). Its state is
part of the checkpoint, so the same seed and the same tick produce the
same universe. Change `SimulationConfig::seed` for a different one.

The port matches the reference implementation's RNG consumption order,
including the PRNG draws that the original performs before overwriting
generated ids.

## Configuration

Edit `src/config.rs`:

| Option | Default | Meaning |
| --- | --- | --- |
| `seed` | 2026 | deterministic universe seed |
| `time_scale` | 20 | million years per real second |
| `max_physics_step` | 1.0 | max million years per sub-step |
| `checkpoint_interval_seconds` | 30 | real seconds between autosaves |
| `initial_matter_count` | 256 | Big Bang particles |
| `initial_universe_radius` | 40 | initial cloud radius |
| `max_atoms` | 12000 | atom budget |
| `carrying_capacity` | 600 | max living cells |
| `enable_life` | true | allow abiogenesis |
| `enable_web_dashboard` | true | start the localhost panel |
| `web_port` | 5080 | first port to try (5080-5089) |

## Simplified physics

This is an emergent toy universe, not a research cosmology. Gravity,
expansion, temperatures and chemical rates are deliberately scaled to
make the whole arc observable in under a minute. The structure is
designed so any individual model can be replaced without touching the
engine.

## Reference

This crate is a port of the C# project at `../c#/universe`; that project
remains the behavioral reference for the simulation.
