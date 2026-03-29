# Dominions 6 Random Nation Generator — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Rust CLI tool that randomly assigns Dominions 6 nations to players with era filtering, bans, mod support, and per-player aquatic/underground/special constraints.

**Architecture:** Library + CLI binary in a single Cargo crate. Core logic in `src/lib.rs` modules (model, data, generator, format). CLI binary in `src/main.rs` using clap. Base game nations embedded at compile time from `data/base_nations.toml`.

**Tech Stack:** Rust, clap (CLI), serde + toml (data), rand (randomization)

---

### Task 1: Project Scaffold & Data Model

**Files:**
- Create: `Cargo.toml`
- Create: `src/lib.rs`
- Create: `src/model.rs`
- Create: `src/main.rs`

- [ ] **Step 1: Initialize cargo project**

Run: `cargo init --name dom6-gen`

This creates `Cargo.toml` and `src/main.rs`. We'll add the lib structure next.

- [ ] **Step 2: Add dependencies to Cargo.toml**

Edit `Cargo.toml` to contain:

```toml
[package]
name = "dom6-gen"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
toml = "0.8"
rand = "0.8"
```

- [ ] **Step 3: Create src/model.rs with core types**

```rust
use serde::Deserialize;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Era {
    Early,
    Middle,
    Late,
}

impl fmt::Display for Era {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Era::Early => write!(f, "EA"),
            Era::Middle => write!(f, "MA"),
            Era::Late => write!(f, "LA"),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Nation {
    pub name: String,
    pub era: Era,
    #[serde(default)]
    pub aquatic: bool,
    #[serde(default)]
    pub underground: bool,
}

impl Nation {
    pub fn is_special(&self) -> bool {
        self.aquatic || self.underground
    }
}

#[derive(Debug, Clone)]
pub struct Assignment {
    pub player: String,
    pub nations: Vec<Nation>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModFile {
    pub name: String,
    pub nations: Vec<Nation>,
}

#[derive(Debug, Clone)]
pub struct GeneratorConfig {
    pub players: Vec<String>,
    pub eras: Vec<Era>,
    pub bans: Vec<String>,
    pub max_aquatic: Option<u32>,
    pub max_underground: Option<u32>,
    pub max_special: Option<u32>,
}
```

- [ ] **Step 4: Create src/lib.rs with module declarations**

```rust
pub mod model;
```

- [ ] **Step 5: Set src/main.rs to a minimal placeholder**

```rust
fn main() {
    println!("dom6-gen");
}
```

- [ ] **Step 6: Verify it compiles**

Run: `cargo build`
Expected: Compiles successfully.

- [ ] **Step 7: Commit**

```bash
git add Cargo.toml Cargo.lock src/
git commit -m "feat: project scaffold with data model types"
```

---

### Task 2: Base Nation Data

**Files:**
- Create: `data/base_nations.toml`
- Create: `src/data.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Write tests for data loading**

Create `tests/data_tests.rs`:

```rust
use dom6_gen::data::load_base_nations;
use dom6_gen::model::Era;

#[test]
fn test_base_nations_load() {
    let nations = load_base_nations();
    assert!(!nations.is_empty(), "Base nations should not be empty");
}

#[test]
fn test_base_nations_have_all_eras() {
    let nations = load_base_nations();
    let has_early = nations.iter().any(|n| n.era == Era::Early);
    let has_middle = nations.iter().any(|n| n.era == Era::Middle);
    let has_late = nations.iter().any(|n| n.era == Era::Late);
    assert!(has_early, "Should have Early Age nations");
    assert!(has_middle, "Should have Middle Age nations");
    assert!(has_late, "Should have Late Age nations");
}

#[test]
fn test_base_nations_have_aquatic() {
    let nations = load_base_nations();
    let aquatic_count = nations.iter().filter(|n| n.aquatic).count();
    assert!(aquatic_count > 0, "Should have aquatic nations");
}

#[test]
fn test_base_nations_have_underground() {
    let nations = load_base_nations();
    let underground_count = nations.iter().filter(|n| n.underground).count();
    assert!(underground_count > 0, "Should have underground nations");
}

#[test]
fn test_no_duplicate_nations() {
    let nations = load_base_nations();
    let mut seen = std::collections::HashSet::new();
    for nation in &nations {
        let key = (nation.name.clone(), nation.era);
        assert!(seen.insert(key.clone()), "Duplicate nation: {} ({:?})", nation.name, nation.era);
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test`
Expected: FAIL — `data` module doesn't exist yet.

- [ ] **Step 3: Create data/base_nations.toml**

This file contains all base game nations from the reference doc. One entry per nation name+era. Aquatic = CapTerrain starts with SEA. Underground = Underground column is Yes. Dual-entry nations (Abysia) use the surface variant for trait determination.

```toml
name = "Dominions 6 Base"

# === Early Age ===

[[nations]]
name = "Arcoscephale"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Mekone"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Pangaea"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Ermor"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Sauromatia"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Fomoria"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Tir Na N'og"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Marverni"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Ulm"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Pyrene"
era = "early"
aquatic = false
underground = true

[[nations]]
name = "Agartha"
era = "early"
aquatic = false
underground = true

[[nations]]
name = "Abysia"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Hinnom"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Ubar"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Ur"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Kailasa"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Lanka"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "T'ien Chi"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Yomi"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Caelum"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Mictlan"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Xibalba"
era = "early"
aquatic = false
underground = true

[[nations]]
name = "C'tis"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Machaka"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Berytos"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Vanheim"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Helheim"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Rus"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Niefelheim"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Muspelheim"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Pelagia"
era = "early"
aquatic = true
underground = false

[[nations]]
name = "Oceania"
era = "early"
aquatic = true
underground = false

[[nations]]
name = "Therodos"
era = "early"
aquatic = true
underground = false

[[nations]]
name = "Atlantis"
era = "early"
aquatic = true
underground = false

[[nations]]
name = "R'lyeh"
era = "early"
aquatic = true
underground = false

# === Middle Age ===

[[nations]]
name = "Arcoscephale"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Phlegra"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Pangaea"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Asphodel"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Ermor"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Sceleria"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Pythium"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Man"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Eriu"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Agartha"
era = "middle"
aquatic = false
underground = true

[[nations]]
name = "Ulm"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Marignon"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Pyrene"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Abysia"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Ashdod"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Na'Ba"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Uruk"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Ind"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Bandar Log"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "T'ien Chi"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Shinuyama"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Caelum"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Nazca"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Mictlan"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Xibalba"
era = "middle"
aquatic = false
underground = true

[[nations]]
name = "C'tis"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Machaka"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Phaeacia"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Vanheim"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Vanarus"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Jotunheim"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Nidavangr"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Ys"
era = "middle"
aquatic = true
underground = false

[[nations]]
name = "Pelagia"
era = "middle"
aquatic = true
underground = false

[[nations]]
name = "Oceania"
era = "middle"
aquatic = true
underground = false

[[nations]]
name = "Atlantis"
era = "middle"
aquatic = true
underground = false

[[nations]]
name = "R'lyeh"
era = "middle"
aquatic = true
underground = false

# === Late Age ===

[[nations]]
name = "Arcoscephale"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Phlegra"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Pangaea"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Pythium"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Lemuria"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Man"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Ulm"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Agartha"
era = "late"
aquatic = false
underground = true

[[nations]]
name = "Marignon"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Abysia"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Ragha"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Caelum"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Gath"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Patala"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "T'ien Chi"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Jomon"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Mictlan"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Xibalba"
era = "late"
aquatic = false
underground = true

[[nations]]
name = "C'tis"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Midgard"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Bogarus"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Utgard"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Vaettiheim"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Feminie"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Piconye"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Andramania"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Erytheia"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Atlantis"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "R'lyeh"
era = "late"
aquatic = true
underground = false
```

- [ ] **Step 4: Create src/data.rs**

```rust
use crate::model::{ModFile, Nation};
use std::path::Path;

const BASE_NATIONS_TOML: &str = include_str!("../data/base_nations.toml");

pub fn load_base_nations() -> Vec<Nation> {
    let mod_file: ModFile =
        toml::from_str(BASE_NATIONS_TOML).expect("embedded base nations TOML should be valid");
    mod_file.nations
}

pub fn load_mod_file(path: &Path) -> Result<ModFile, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read mod file '{}': {}", path.display(), e))?;
    let mod_file: ModFile = toml::from_str(&content)
        .map_err(|e| format!("Failed to parse mod file '{}': {}", path.display(), e))?;
    Ok(mod_file)
}
```

- [ ] **Step 5: Update src/lib.rs**

```rust
pub mod data;
pub mod model;
```

- [ ] **Step 6: Run tests to verify they pass**

Run: `cargo test`
Expected: All 5 data tests pass.

- [ ] **Step 7: Commit**

```bash
git add data/ src/data.rs src/lib.rs tests/
git commit -m "feat: base nation data and mod file loading"
```

---

### Task 3: Generator — Validation

**Files:**
- Create: `src/generator.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Write tests for validation logic**

Create `tests/generator_tests.rs`:

```rust
use dom6_gen::generator::Generator;
use dom6_gen::model::{Era, GeneratorConfig, Nation};

fn make_nations(count: usize) -> Vec<Nation> {
    (0..count)
        .map(|i| Nation {
            name: format!("Nation{}", i),
            era: Era::Early,
            aquatic: false,
            underground: false,
        })
        .collect()
}

fn make_aquatic(name: &str) -> Nation {
    Nation {
        name: name.to_string(),
        era: Era::Early,
        aquatic: true,
        underground: false,
    }
}

fn make_underground(name: &str) -> Nation {
    Nation {
        name: name.to_string(),
        era: Era::Early,
        aquatic: false,
        underground: true,
    }
}

#[test]
fn test_valid_config() {
    let nations = make_nations(6);
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    assert!(gen.validate().is_ok());
}

#[test]
fn test_uneven_distribution_fails() {
    let nations = make_nations(7);
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let result = gen.validate();
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("evenly"));
}

#[test]
fn test_bans_reduce_pool() {
    let nations = make_nations(6);
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec!["Nation0".into()],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let result = gen.validate();
    assert!(result.is_err()); // 5 nations / 2 players is not even
}

#[test]
fn test_era_filter() {
    let mut nations = make_nations(4); // all Early
    nations.push(Nation {
        name: "MiddleNation".into(),
        era: Era::Middle,
        aquatic: false,
        underground: false,
    });
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    assert!(gen.validate().is_ok()); // only 4 Early nations, 4/2=2
}

#[test]
fn test_zero_players_fails() {
    let nations = make_nations(6);
    let config = GeneratorConfig {
        players: vec![],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    assert!(gen.validate().is_err());
}

#[test]
fn test_empty_pool_fails() {
    let nations = make_nations(0);
    let config = GeneratorConfig {
        players: vec!["Alice".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    assert!(gen.validate().is_err());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test`
Expected: FAIL — `generator` module doesn't exist yet.

- [ ] **Step 3: Implement Generator with validation**

Create `src/generator.rs`:

```rust
use crate::model::{Assignment, Era, GeneratorConfig, Nation};

pub struct Generator {
    all_nations: Vec<Nation>,
    config: GeneratorConfig,
}

impl Generator {
    pub fn new(nations: Vec<Nation>, config: GeneratorConfig) -> Self {
        Self {
            all_nations: nations,
            config,
        }
    }

    /// Returns the filtered pool of nations (era filter + bans applied).
    fn build_pool(&self) -> Vec<Nation> {
        self.all_nations
            .iter()
            .filter(|n| self.config.eras.contains(&n.era))
            .filter(|n| {
                !self
                    .config
                    .bans
                    .iter()
                    .any(|b| b.eq_ignore_ascii_case(&n.name))
            })
            .cloned()
            .collect()
    }

    /// Validates the configuration. Returns Ok(pool) or Err(message).
    pub fn validate(&self) -> Result<Vec<Nation>, String> {
        if self.config.players.is_empty() {
            return Err("No players specified.".into());
        }

        let pool = self.build_pool();
        let num_players = self.config.players.len();

        if pool.is_empty() {
            return Err("No nations in the pool after filtering by era and bans.".into());
        }

        if pool.len() % num_players != 0 {
            return Err(format!(
                "Cannot distribute {} nations evenly among {} players. \
                 Ban {} more nation(s) or adjust player count.",
                pool.len(),
                num_players,
                pool.len() % num_players,
            ));
        }

        let per_player = pool.len() / num_players;

        // Check constraint satisfiability
        if let Some(max_aq) = self.config.max_aquatic {
            let total_aquatic = pool.iter().filter(|n| n.aquatic).count();
            let total_non_aquatic = pool.len() - total_aquatic;
            let min_non_aquatic_needed = num_players * (per_player - max_aq as usize);
            if total_non_aquatic < min_non_aquatic_needed {
                return Err(format!(
                    "Not enough non-aquatic nations to satisfy max_aquatic={}. \
                     Need at least {} non-aquatic but only {} available.",
                    max_aq, min_non_aquatic_needed, total_non_aquatic,
                ));
            }
        }

        if let Some(max_ug) = self.config.max_underground {
            let total_underground = pool.iter().filter(|n| n.underground).count();
            let total_non_underground = pool.len() - total_underground;
            let min_non_underground_needed = num_players * (per_player - max_ug as usize);
            if total_non_underground < min_non_underground_needed {
                return Err(format!(
                    "Not enough non-underground nations to satisfy max_underground={}. \
                     Need at least {} non-underground but only {} available.",
                    max_ug, min_non_underground_needed, total_non_underground,
                ));
            }
        }

        if let Some(max_sp) = self.config.max_special {
            let total_special = pool.iter().filter(|n| n.is_special()).count();
            let total_normal = pool.len() - total_special;
            let min_normal_needed = num_players * (per_player - max_sp as usize);
            if total_normal < min_normal_needed {
                return Err(format!(
                    "Not enough non-special nations to satisfy max_special={}. \
                     Need at least {} non-special but only {} available.",
                    max_sp, min_normal_needed, total_normal,
                ));
            }
        }

        Ok(pool)
    }
}
```

- [ ] **Step 4: Update src/lib.rs**

```rust
pub mod data;
pub mod generator;
pub mod model;
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test`
Expected: All 6 generator tests pass.

- [ ] **Step 6: Commit**

```bash
git add src/generator.rs src/lib.rs tests/generator_tests.rs
git commit -m "feat: generator validation logic with era/ban/constraint checks"
```

---

### Task 4: Generator — Randomization

**Files:**
- Modify: `src/generator.rs`

- [ ] **Step 1: Write tests for randomization**

Add to `tests/generator_tests.rs`:

```rust
#[test]
fn test_generate_assigns_all_nations() {
    let nations = make_nations(6);
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    assert_eq!(assignments.len(), 2);
    assert_eq!(assignments[0].nations.len(), 3);
    assert_eq!(assignments[1].nations.len(), 3);

    // All 6 nations should be assigned
    let all_assigned: Vec<&str> = assignments
        .iter()
        .flat_map(|a| a.nations.iter().map(|n| n.name.as_str()))
        .collect();
    assert_eq!(all_assigned.len(), 6);
}

#[test]
fn test_generate_respects_max_aquatic() {
    let mut nations = make_nations(4);
    nations.push(make_aquatic("Aqua1"));
    nations.push(make_aquatic("Aqua2"));
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: Some(1),
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    for assignment in &assignments {
        let aquatic_count = assignment.nations.iter().filter(|n| n.aquatic).count();
        assert!(
            aquatic_count <= 1,
            "Player {} got {} aquatic nations, expected <= 1",
            assignment.player,
            aquatic_count,
        );
    }
}

#[test]
fn test_generate_respects_max_underground() {
    let mut nations = make_nations(4);
    nations.push(make_underground("Cave1"));
    nations.push(make_underground("Cave2"));
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: Some(1),
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    for assignment in &assignments {
        let ug_count = assignment.nations.iter().filter(|n| n.underground).count();
        assert!(
            ug_count <= 1,
            "Player {} got {} underground nations, expected <= 1",
            assignment.player,
            ug_count,
        );
    }
}

#[test]
fn test_generate_respects_max_special() {
    let mut nations = make_nations(4);
    nations.push(make_aquatic("Aqua1"));
    nations.push(make_underground("Cave1"));
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: Some(1),
    };
    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    for assignment in &assignments {
        let special_count = assignment.nations.iter().filter(|n| n.is_special()).count();
        assert!(
            special_count <= 1,
            "Player {} got {} special nations, expected <= 1",
            assignment.player,
            special_count,
        );
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test`
Expected: FAIL — `generate()` method doesn't exist yet.

- [ ] **Step 3: Implement generate method**

Add to `src/generator.rs`:

```rust
use rand::seq::SliceRandom;
use rand::thread_rng;
```

Add this method to `impl Generator`:

```rust
    /// Validates config and generates random assignments.
    pub fn generate(&self) -> Result<Vec<Assignment>, String> {
        let mut pool = self.validate()?;
        let num_players = self.config.players.len();
        let per_player = pool.len() / num_players;

        let mut rng = thread_rng();
        pool.shuffle(&mut rng);

        let mut assignments: Vec<Assignment> = self
            .config
            .players
            .iter()
            .map(|p| Assignment {
                player: p.clone(),
                nations: Vec::with_capacity(per_player),
            })
            .collect();

        // Deal nations, respecting constraints via swapping
        let mut deck: Vec<Nation> = pool;
        let mut deck_idx = 0;

        for slot in 0..per_player {
            for player_idx in 0..num_players {
                // Find a valid nation from deck_idx onward
                let mut found = false;
                for swap_idx in deck_idx..deck.len() {
                    if self.nation_fits(&assignments[player_idx], &deck[swap_idx]) {
                        deck.swap(deck_idx, swap_idx);
                        found = true;
                        break;
                    }
                }

                if !found {
                    // Should not happen if validation passed, but handle gracefully
                    return Err(
                        "Could not satisfy constraints during assignment. \
                         Try loosening restrictions or banning fewer nations."
                            .into(),
                    );
                }

                assignments[player_idx].nations.push(deck[deck_idx].clone());
                deck_idx += 1;
            }
        }

        Ok(assignments)
    }

    /// Checks if adding a nation to a player's assignment would violate constraints.
    fn nation_fits(&self, assignment: &Assignment, nation: &Nation) -> bool {
        if let Some(max_aq) = self.config.max_aquatic {
            if nation.aquatic {
                let current = assignment.nations.iter().filter(|n| n.aquatic).count() as u32;
                if current >= max_aq {
                    return false;
                }
            }
        }

        if let Some(max_ug) = self.config.max_underground {
            if nation.underground {
                let current = assignment.nations.iter().filter(|n| n.underground).count() as u32;
                if current >= max_ug {
                    return false;
                }
            }
        }

        if let Some(max_sp) = self.config.max_special {
            if nation.is_special() {
                let current = assignment.nations.iter().filter(|n| n.is_special()).count() as u32;
                if current >= max_sp {
                    return false;
                }
            }
        }

        true
    }
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: All generator tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/generator.rs tests/generator_tests.rs
git commit -m "feat: constrained randomization algorithm"
```

---

### Task 5: Output Formatting

**Files:**
- Create: `src/format.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Write tests for formatting**

Create `tests/format_tests.rs`:

```rust
use dom6_gen::format::format_assignments;
use dom6_gen::model::{Assignment, Era, Nation};

#[test]
fn test_format_single_era_no_suffix() {
    let assignments = vec![Assignment {
        player: "Alice".into(),
        nations: vec![Nation {
            name: "Ermor".into(),
            era: Era::Early,
            aquatic: false,
            underground: false,
        }],
    }];
    let output = format_assignments(&assignments, true);
    assert!(output.contains("Ermor"));
    assert!(!output.contains("(EA)"));
}

#[test]
fn test_format_multi_era_has_suffix() {
    let assignments = vec![Assignment {
        player: "Alice".into(),
        nations: vec![
            Nation {
                name: "Ermor".into(),
                era: Era::Early,
                aquatic: false,
                underground: false,
            },
            Nation {
                name: "Ulm".into(),
                era: Era::Middle,
                aquatic: false,
                underground: false,
            },
        ],
    }];
    let output = format_assignments(&assignments, false);
    assert!(output.contains("Ermor (EA)"));
    assert!(output.contains("Ulm (MA)"));
}

#[test]
fn test_format_contains_player_names() {
    let assignments = vec![
        Assignment {
            player: "Alice".into(),
            nations: vec![],
        },
        Assignment {
            player: "Bob".into(),
            nations: vec![],
        },
    ];
    let output = format_assignments(&assignments, true);
    assert!(output.contains("**Alice**"));
    assert!(output.contains("**Bob**"));
}

#[test]
fn test_format_has_header() {
    let assignments = vec![Assignment {
        player: "Alice".into(),
        nations: vec![],
    }];
    let output = format_assignments(&assignments, true);
    assert!(output.contains("## Dom6 Random Nations"));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test`
Expected: FAIL — `format` module doesn't exist.

- [ ] **Step 3: Implement formatting**

Create `src/format.rs`:

```rust
use crate::model::Assignment;

/// Formats assignments as Discord-friendly markdown.
/// If `single_era` is true, era suffixes are omitted from nation names.
pub fn format_assignments(assignments: &[Assignment], single_era: bool) -> String {
    let mut output = String::from("## Dom6 Random Nations\n");

    for assignment in assignments {
        output.push_str(&format!("\n**{}**\n", assignment.player));
        for nation in &assignment.nations {
            if single_era {
                output.push_str(&format!("- {}\n", nation.name));
            } else {
                output.push_str(&format!("- {} ({})\n", nation.name, nation.era));
            }
        }
    }

    output
}
```

- [ ] **Step 4: Update src/lib.rs**

```rust
pub mod data;
pub mod format;
pub mod generator;
pub mod model;
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test`
Expected: All format tests pass.

- [ ] **Step 6: Commit**

```bash
git add src/format.rs src/lib.rs tests/format_tests.rs
git commit -m "feat: Discord-friendly output formatting"
```

---

### Task 6: CLI — Flag Mode

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Implement CLI argument parsing and flag mode**

Replace `src/main.rs` with:

```rust
use clap::Parser;
use dom6_gen::data::{load_base_nations, load_mod_file};
use dom6_gen::format::format_assignments;
use dom6_gen::generator::Generator;
use dom6_gen::model::{Era, GeneratorConfig};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "dom6-gen", about = "Dominions 6 random nation generator")]
struct Cli {
    /// Player names
    #[arg(long, num_args = 1..)]
    players: Option<Vec<String>>,

    /// Number of players (used if --players not given)
    #[arg(long)]
    num_players: Option<usize>,

    /// Eras to include (early, middle, late). Defaults to all.
    #[arg(long, value_delimiter = ',')]
    era: Option<Vec<String>>,

    /// Nations to ban
    #[arg(long, num_args = 1..)]
    ban: Option<Vec<String>>,

    /// Mod file paths to load
    #[arg(long = "mod", num_args = 1..)]
    mods: Option<Vec<PathBuf>>,

    /// Max aquatic nations per player
    #[arg(long)]
    max_aquatic: Option<u32>,

    /// Max underground nations per player
    #[arg(long)]
    max_underground: Option<u32>,

    /// Max special (aquatic + underground) nations per player
    #[arg(long)]
    max_special: Option<u32>,

    /// Run in interactive mode
    #[arg(long, short)]
    interactive: bool,
}

fn parse_eras(era_strs: &[String]) -> Result<Vec<Era>, String> {
    era_strs
        .iter()
        .map(|s| match s.to_lowercase().as_str() {
            "early" | "ea" => Ok(Era::Early),
            "middle" | "ma" => Ok(Era::Middle),
            "late" | "la" => Ok(Era::Late),
            "all" => Err("__all__".into()),
            other => Err(format!("Unknown era: '{}'. Use early, middle, late, or all.", other)),
        })
        .collect::<Result<Vec<_>, String>>()
        .or_else(|e| {
            if e == "__all__" {
                Ok(vec![Era::Early, Era::Middle, Era::Late])
            } else {
                Err(e)
            }
        })
}

fn run_flag_mode(cli: Cli) -> Result<(), String> {
    // Load nations
    let mut nations = load_base_nations();

    if let Some(mod_paths) = &cli.mods {
        for path in mod_paths {
            let mod_file = load_mod_file(path)?;
            eprintln!("Loaded mod: {} ({} nations)", mod_file.name, mod_file.nations.len());
            nations.extend(mod_file.nations);
        }
    }

    // Parse eras
    let eras = match &cli.era {
        Some(era_strs) => parse_eras(era_strs)?,
        None => vec![Era::Early, Era::Middle, Era::Late],
    };
    let single_era = eras.len() == 1;

    // Determine players
    let players = match (&cli.players, cli.num_players) {
        (Some(names), _) => names.clone(),
        (None, Some(count)) => (1..=count).map(|i| format!("Player {}", i)).collect(),
        (None, None) => return Err("Specify --players or --num-players.".into()),
    };

    let config = GeneratorConfig {
        players,
        eras,
        bans: cli.ban.unwrap_or_default(),
        max_aquatic: cli.max_aquatic,
        max_underground: cli.max_underground,
        max_special: cli.max_special,
    };

    let gen = Generator::new(nations, config);
    let assignments = gen.generate()?;
    println!("{}", format_assignments(&assignments, single_era));

    Ok(())
}

fn main() {
    let cli = Cli::parse();

    if cli.interactive || (cli.players.is_none() && cli.num_players.is_none() && cli.era.is_none())
    {
        // Interactive mode (Task 7)
        eprintln!("Interactive mode not yet implemented. Use flags — see --help.");
        std::process::exit(1);
    }

    if let Err(e) = run_flag_mode(cli) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
```

- [ ] **Step 2: Verify it compiles and --help works**

Run: `cargo build && cargo run -- --help`
Expected: Prints usage information with all flags.

- [ ] **Step 3: Smoke test with flags**

Run: `cargo run -- --era early --num-players 3 --max-aquatic 1`
Expected: Prints assignments for 3 players with EA nations, each getting at most 1 aquatic.

(If the nation count doesn't divide evenly by 3, it will error — that's correct. Adjust by banning some nations to make it work, e.g. `--ban "Pelagia" "Oceania"` etc.)

- [ ] **Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat: CLI flag mode with argument parsing"
```

---

### Task 7: CLI — Interactive Mode

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Implement interactive mode**

Add this function to `src/main.rs`:

```rust
use std::io::{self, BufRead, Write};

fn prompt(msg: &str) -> String {
    eprint!("{}", msg);
    io::stderr().flush().unwrap();
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line).unwrap();
    line.trim().to_string()
}

fn run_interactive_mode() -> Result<(), String> {
    let mut nations = load_base_nations();

    // Mods
    let mod_input = prompt("Load mod files? Enter paths comma-separated (or press Enter to skip): ");
    if !mod_input.is_empty() {
        for path_str in mod_input.split(',') {
            let path = PathBuf::from(path_str.trim());
            let mod_file = load_mod_file(&path)?;
            eprintln!("Loaded mod: {} ({} nations)", mod_file.name, mod_file.nations.len());
            nations.extend(mod_file.nations);
        }
    }

    // Eras
    let era_input = prompt("Which eras? (early/middle/late/all) [all]: ");
    let eras = if era_input.is_empty() || era_input.eq_ignore_ascii_case("all") {
        vec![Era::Early, Era::Middle, Era::Late]
    } else {
        parse_eras(&era_input.split(',').map(|s| s.trim().to_string()).collect::<Vec<_>>())?
    };
    let single_era = eras.len() == 1;

    // Players
    let player_input = prompt("Enter player names comma-separated, or a number for count: ");
    let players = match player_input.parse::<usize>() {
        Ok(count) => (1..=count).map(|i| format!("Player {}", i)).collect(),
        Err(_) => player_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>(),
    };
    if players.is_empty() {
        return Err("No players specified.".into());
    }

    // Show available nations and prompt for bans
    let available: Vec<&Nation> = nations
        .iter()
        .filter(|n| eras.contains(&n.era))
        .collect();
    eprintln!("\nAvailable nations ({}):", available.len());
    for nation in &available {
        let mut tags = Vec::new();
        if nation.aquatic {
            tags.push("aquatic");
        }
        if nation.underground {
            tags.push("underground");
        }
        let tag_str = if tags.is_empty() {
            String::new()
        } else {
            format!(" [{}]", tags.join(", "))
        };
        if single_era {
            eprintln!("  {}{}", nation.name, tag_str);
        } else {
            eprintln!("  {} ({}){}", nation.name, nation.era, tag_str);
        }
    }

    let ban_input = prompt("\nBan nations? Enter names comma-separated (or press Enter to skip): ");
    let bans: Vec<String> = if ban_input.is_empty() {
        vec![]
    } else {
        ban_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    };

    // Constraints
    let aq_input = prompt("Max aquatic per player? (Enter to skip): ");
    let max_aquatic = aq_input.parse::<u32>().ok();

    let ug_input = prompt("Max underground per player? (Enter to skip): ");
    let max_underground = ug_input.parse::<u32>().ok();

    let sp_input = prompt("Max special (aquatic+underground) per player? (Enter to skip): ");
    let max_special = sp_input.parse::<u32>().ok();

    let config = GeneratorConfig {
        players,
        eras,
        bans,
        max_aquatic,
        max_underground,
        max_special,
    };

    let gen = Generator::new(nations, config);
    let assignments = gen.generate()?;
    println!("{}", format_assignments(&assignments, single_era));

    Ok(())
}
```

Update the `main` function's interactive branch:

```rust
    if cli.interactive || (cli.players.is_none() && cli.num_players.is_none() && cli.era.is_none())
    {
        if let Err(e) = run_interactive_mode() {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
        return;
    }
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build`
Expected: Compiles successfully.

- [ ] **Step 3: Manual smoke test**

Run: `cargo run` (no args)
Expected: Interactive prompts appear, guiding through the flow.

- [ ] **Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat: interactive mode for CLI"
```

---

### Task 8: Dominions Enhanced Mod Data File

**Files:**
- Create: `data/dominions_enhanced.toml`

- [ ] **Step 1: Create the Dominions Enhanced mod file**

From the reference doc, these are the DE nations:

```toml
name = "Dominions Enhanced"

[[nations]]
name = "Chaco"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Ongtupqa"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Ongtupqa"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Sitecah"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Albion"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Zion"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Bhod"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Shamballa"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Fennoscandia"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Rotterland"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Tartary"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Great Arrada"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Alchera"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Sawaiiki"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Iram"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Nihuala"
era = "early"
aquatic = false
underground = false

[[nations]]
name = "Nihuala"
era = "middle"
aquatic = false
underground = false

[[nations]]
name = "Nihuala"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Venedia"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Gondwana"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Ryugo-jo"
era = "middle"
aquatic = true
underground = false

[[nations]]
name = "Houssa"
era = "late"
aquatic = false
underground = false

[[nations]]
name = "Dirgen"
era = "middle"
aquatic = true
underground = false

[[nations]]
name = "Bantay Tubig"
era = "early"
aquatic = true
underground = false
```

- [ ] **Step 2: Verify it parses correctly**

Add a quick test to `tests/data_tests.rs`:

```rust
use dom6_gen::data::load_mod_file;
use std::path::Path;

#[test]
fn test_dominions_enhanced_loads() {
    let mod_file = load_mod_file(Path::new("data/dominions_enhanced.toml")).unwrap();
    assert_eq!(mod_file.name, "Dominions Enhanced");
    assert!(!mod_file.nations.is_empty());
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test`
Expected: All tests pass.

- [ ] **Step 4: Commit**

```bash
git add data/dominions_enhanced.toml tests/data_tests.rs
git commit -m "feat: Dominions Enhanced mod data file"
```

---

### Task 9: Final Integration Test

**Files:**
- Create: `tests/integration.rs`

- [ ] **Step 1: Write end-to-end integration test**

```rust
use dom6_gen::data::load_base_nations;
use dom6_gen::format::format_assignments;
use dom6_gen::generator::Generator;
use dom6_gen::model::{Era, GeneratorConfig};

#[test]
fn test_full_early_age_generation() {
    let nations = load_base_nations();
    let ea_count = nations.iter().filter(|n| n.era == Era::Early).count();

    // Find a player count that divides evenly
    let num_players = if ea_count % 5 == 0 {
        5
    } else if ea_count % 3 == 0 {
        3
    } else {
        // Ban some to make it work
        panic!(
            "EA nation count {} doesn't divide by 3 or 5 — update test with bans",
            ea_count
        );
    };

    let config = GeneratorConfig {
        players: (1..=num_players)
            .map(|i| format!("Player {}", i))
            .collect(),
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: Some(1),
        max_underground: Some(1),
        max_special: Some(1),
    };

    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    assert_eq!(assignments.len(), num_players);
    for a in &assignments {
        assert_eq!(a.nations.len(), ea_count / num_players);
        let aq = a.nations.iter().filter(|n| n.aquatic).count();
        let ug = a.nations.iter().filter(|n| n.underground).count();
        let sp = a.nations.iter().filter(|n| n.is_special()).count();
        assert!(aq <= 1, "Aquatic constraint violated for {}", a.player);
        assert!(ug <= 1, "Underground constraint violated for {}", a.player);
        assert!(sp <= 1, "Special constraint violated for {}", a.player);
    }

    let output = format_assignments(&assignments, true);
    assert!(output.contains("## Dom6 Random Nations"));
    assert!(output.contains("**Player 1**"));
}
```

- [ ] **Step 2: Run the integration test**

Run: `cargo test test_full_early_age_generation`
Expected: PASS. If the EA nation count doesn't divide evenly by 3 or 5, the test will panic with the count — add appropriate bans.

- [ ] **Step 3: Run all tests**

Run: `cargo test`
Expected: All tests pass.

- [ ] **Step 4: Commit**

```bash
git add tests/integration.rs
git commit -m "feat: end-to-end integration test"
```
