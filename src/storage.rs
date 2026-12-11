//! SQLite checkpoints and event history.

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::bigbang::{create_star_systems, BigBang};
use crate::config::SimulationConfig;
use crate::world::WorldState;

#[derive(Debug, Clone)]
pub struct CheckpointState {
    pub tick: i64,
    pub universe_age: f64,
    pub random_state: u64,
    pub saved_at_utc: DateTime<Utc>,
    pub status: String,
    pub world_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniverseEvent {
    pub universe_age: f64,
    pub message: String,
    pub created_at_utc: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct UniverseDatabase {
    path: String,
}

impl UniverseDatabase {
    pub fn new(path: impl Into<String>) -> rusqlite::Result<Self> {
        let database = Self { path: path.into() };

        let connection = Connection::open(&database.path)?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS Checkpoints (
                Id INTEGER PRIMARY KEY,
                Tick INTEGER NOT NULL,
                UniverseAge REAL NOT NULL,
                RandomState TEXT NOT NULL,
                SavedAtUtc TEXT NOT NULL,
                Status TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS Events (
                Id INTEGER PRIMARY KEY AUTOINCREMENT,
                UniverseAge REAL NOT NULL,
                Message TEXT NOT NULL,
                CreatedAtUtc TEXT NOT NULL
            );",
        )?;

        database.ensure_world_json_column(&connection)?;

        Ok(database)
    }

    fn open(&self) -> rusqlite::Result<Connection> {
        Connection::open(&self.path)
    }

    fn ensure_world_json_column(&self, connection: &Connection) -> rusqlite::Result<()> {
        let mut exists = false;

        {
            let mut statement = connection.prepare("PRAGMA table_info(Checkpoints);")?;
            let rows = statement.query_map([], |row| row.get::<_, String>(1))?;

            for row in rows {
                if row? == "WorldJson" {
                    exists = true;
                    break;
                }
            }
        }

        if !exists {
            connection.execute(
                "ALTER TABLE Checkpoints ADD COLUMN WorldJson TEXT NOT NULL DEFAULT '';",
                [],
            )?;
        }

        Ok(())
    }

    pub fn save_checkpoint(&self, state: &CheckpointState) -> rusqlite::Result<()> {
        let connection = self.open()?;

        connection.execute(
            "INSERT INTO Checkpoints
             (Id, Tick, UniverseAge, RandomState, SavedAtUtc, Status, WorldJson)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(Id) DO UPDATE SET
                 Tick = excluded.Tick,
                 UniverseAge = excluded.UniverseAge,
                 RandomState = excluded.RandomState,
                 SavedAtUtc = excluded.SavedAtUtc,
                 Status = excluded.Status,
                 WorldJson = excluded.WorldJson;",
            params![
                state.tick,
                state.universe_age,
                state.random_state.to_string(),
                state
                    .saved_at_utc
                    .to_rfc3339_opts(SecondsFormat::Nanos, true),
                state.status,
                state.world_json,
            ],
        )?;

        Ok(())
    }

    pub fn load_checkpoint(&self) -> rusqlite::Result<Option<CheckpointState>> {
        let connection = self.open()?;
        let mut statement = connection.prepare(
            "SELECT Tick, UniverseAge, RandomState, SavedAtUtc, Status, WorldJson
             FROM Checkpoints WHERE Id = 1;",
        )?;

        let mut rows = statement.query([])?;

        let Some(row) = rows.next()? else {
            return Ok(None);
        };

        let random_state_text: String = row.get(2)?;
        let saved_at_text: String = row.get(3)?;
        let saved_at_utc = DateTime::parse_from_rfc3339(&saved_at_text)
            .map(|date| date.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        Ok(Some(CheckpointState {
            tick: row.get(0)?,
            universe_age: row.get(1)?,
            random_state: random_state_text.parse().unwrap_or(1),
            saved_at_utc,
            status: row.get(4)?,
            world_json: row.get(5)?,
        }))
    }

    /// Returns events oldest-to-newest.
    pub fn load_recent_events(&self, limit: usize) -> rusqlite::Result<Vec<UniverseEvent>> {
        let connection = self.open()?;
        let mut statement = connection.prepare(
            "SELECT UniverseAge, Message, CreatedAtUtc
             FROM Events
             ORDER BY Id DESC
             LIMIT ?1;",
        )?;

        let rows = statement.query_map(params![limit as i64], |row| {
            let created_at_text: String = row.get(2)?;
            let created_at_utc = DateTime::parse_from_rfc3339(&created_at_text)
                .map(|date| date.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());

            Ok(UniverseEvent {
                universe_age: row.get(0)?,
                message: row.get(1)?,
                created_at_utc,
            })
        })?;

        let mut events = Vec::new();

        for event in rows {
            events.push(event?);
        }

        events.reverse();

        Ok(events)
    }

    pub fn save_event(&self, age: f64, message: &str) -> rusqlite::Result<()> {
        let connection = self.open()?;

        connection.execute(
            "INSERT INTO Events (UniverseAge, Message, CreatedAtUtc)
             VALUES (?1, ?2, ?3);",
            params![
                age,
                message,
                Utc::now().to_rfc3339_opts(SecondsFormat::Nanos, true)
            ],
        )?;

        Ok(())
    }
}

pub struct CheckpointManager {
    database: UniverseDatabase,
}

impl CheckpointManager {
    pub fn new(database: &UniverseDatabase) -> Self {
        Self {
            database: database.clone(),
        }
    }

    pub fn save(&self, world: &WorldState) {
        let world_json = match serde_json::to_string(world) {
            Ok(json) => json,
            Err(error) => {
                eprintln!("checkpoint serialization failed: {error}");
                return;
            }
        };

        let state = CheckpointState {
            tick: world.tick,
            universe_age: world.age(),
            random_state: world.random.state(),
            saved_at_utc: Utc::now(),
            status: "Running".to_string(),
            world_json,
        };

        if let Err(error) = self.database.save_checkpoint(&state) {
            eprintln!("checkpoint save failed: {error}");
        }
    }

    /// Returns the restored universe if a checkpoint exists.
    pub fn load(&self, config: &SimulationConfig) -> Option<WorldState> {
        let state = match self.database.load_checkpoint() {
            Ok(state) => state?,
            Err(error) => {
                eprintln!("checkpoint load failed: {error}");
                return None;
            }
        };

        let mut world = if state.world_json.trim().is_empty() {
            None
        } else {
            serde_json::from_str::<WorldState>(&state.world_json).ok()
        }
        .unwrap_or_else(|| BigBang::create(config));

        world.clock.restore(state.universe_age);
        world.random.restore(state.random_state);
        world.tick = state.tick;

        // Backward compatibility: older saves had no star/planet systems.
        ensure_celestial_bodies(&mut world, config);

        Some(world)
    }
}

fn ensure_celestial_bodies(world: &mut WorldState, config: &SimulationConfig) {
    if !world.stars.is_empty() || !world.planets.is_empty() {
        return;
    }

    create_star_systems(world, config);

    let star_positions: HashMap<i32, crate::vec3::Vec3> = world
        .stars
        .iter()
        .filter(|star| star.alive)
        .map(|star| (star.id, star.position))
        .collect();

    let age = world.age();

    for planet in &mut world.planets {
        if let Some(position) = star_positions.get(&planet.star_id) {
            planet.update_orbit(age, *position);
        }
    }
}

const RECENT_CAPACITY: usize = 200;

pub struct EventLogger {
    database: UniverseDatabase,
    recent: Vec<UniverseEvent>,
}

impl EventLogger {
    pub fn new(database: &UniverseDatabase) -> Self {
        let recent = database.load_recent_events(RECENT_CAPACITY).unwrap_or_default();

        Self {
            database: database.clone(),
            recent,
        }
    }

    pub fn log(&mut self, age: f64, message: impl Into<String>) {
        let message = message.into();

        if let Err(error) = self.database.save_event(age, &message) {
            eprintln!("event save failed: {error}");
        }

        self.recent.push(UniverseEvent {
            universe_age: age,
            message: message.clone(),
            created_at_utc: Utc::now(),
        });

        if self.recent.len() > RECENT_CAPACITY {
            let excess = self.recent.len() - RECENT_CAPACITY;
            self.recent.drain(0..excess);
        }

        println!("[EVREN {age:.3}] {message}");
    }

    /// Newest event first.
    pub fn recent_events(&self, max: usize) -> Vec<UniverseEvent> {
        let skip = self.recent.len().saturating_sub(max);

        self.recent[skip..].iter().rev().cloned().collect()
    }
}
