# Dominions 6 Random Nation Generator — Design Spec

## Overview

A CLI tool (with future web UI) that randomly assigns nations to players for Dominions 6 games. Supports banning nations, filtering by era, loading mod nations from TOML files, and constraining how many aquatic/underground nations each player receives.

## Data Model

### Nation

| Field          | Type   | Description                        |
|----------------|--------|------------------------------------|
| name           | String | Nation name (e.g. "Mictlan")       |
| era            | Era    | Early, Middle, or Late             |
| is_aquatic     | bool   | Whether the nation is aquatic      |
| is_underground | bool   | Whether the nation is underground  |

### Era

Enum: `Early`, `Middle`, `Late`

### Mod File Format (TOML)

```toml
name = "My Mod"

[[nations]]
name = "Mictlan"
era = "early"
aquatic = false
underground = false
```

Base game nations use the same format but are embedded into the binary at compile time via `include_str!`.

## Generator Configuration

| Field           | Type            | Description                                                  |
|-----------------|-----------------|--------------------------------------------------------------|
| nations         | Vec<Nation>     | All loaded nations (base + active mods)                      |
| bans            | Vec<String>     | Nation names to exclude from the pool                        |
| players         | Vec<String>     | Player names (default to "Player 1", "Player 2", etc.)       |
| eras            | Vec<Era>        | Which eras to include (default: all)                         |
| max_aquatic     | Option<u32>     | Per-player max aquatic nations (None = unlimited)            |
| max_underground | Option<u32>     | Per-player max underground nations (None = unlimited)        |
| max_special     | Option<u32>     | Per-player max aquatic + underground combined (None = unlimited) |

## Validation

Performed before randomization:

1. Filter nations to selected eras only
2. Remove banned nations from the pool
3. Check `pool_size / num_players` is a whole number (equal distribution)
4. Check that constraints are satisfiable — enough non-aquatic/non-underground nations exist to fill remaining slots given the limits

If validation fails, report a clear error message explaining what went wrong and how to fix it.

## Randomization Algorithm

1. Shuffle the valid pool
2. Deal nations round-robin to players
3. After each deal, check per-player constraints (max_aquatic, max_underground, max_special). If a nation would violate a player's limit, swap it with an unconstrained nation later in the deck.
4. Output the assignments

## CLI Interface

### Flag Mode

```
dom6-gen \
  --players Alice Bob Charlie \
  --era early \
  --ban "Mictlan" "Abysia" \
  --mod path/to/mod.toml \
  --max-aquatic 1 \
  --max-underground 1 \
  --max-special 1
```

### Interactive Mode

Activated when no arguments are given, or with `--interactive`. Steps:

1. "Load mod files? Enter paths (or skip):"
2. "Which eras? (early/middle/late/all):"
3. "Enter player names (comma-separated, or enter count):"
4. Show full nation list, prompt for bans
5. Ask about aquatic/underground/special limits
6. Validate and generate

### Output

Discord-friendly markdown, shown in terminal and suitable for copy-paste:

```
## Dom6 Random Nations

**Alice**
- Mictlan (EA)
- Ulm (MA)
- Ermor (LA)

**Bob**
- Abysia (EA)
- T'ien Ch'i (MA)
- Pangaea (LA)
```

When a single era is selected, the era suffix is omitted. When multiple eras are selected, era suffixes are shown.

## Architecture

**Library + CLI binary** in a single Cargo crate.

- `src/lib.rs` — re-exports modules
- `src/model.rs` — Nation, Era, Assignment, GeneratorConfig structs/enums
- `src/data.rs` — embedded base game nations, mod file loading/parsing
- `src/generator.rs` — validation and randomization logic
- `src/format.rs` — Discord-friendly output formatting
- `src/main.rs` — CLI binary (clap for argument parsing, interactive mode prompts)
- `data/base_nations.toml` — base game nation data (embedded at compile time)
- `tests/integration.rs` — integration tests

### Dependencies

- `clap` — CLI argument parsing
- `serde` + `toml` — TOML deserialization for mod files and base data
- `rand` — shuffling and randomization

### Future: Web UI

The library design enables a future web UI (e.g. via WASM or a small web server) to reuse all core logic. The CLI is just one consumer of the library.
