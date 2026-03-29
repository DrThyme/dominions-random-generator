# Dominions 6 Random Nation Generator — Web Frontend Design Spec

## Overview

A client-side single-page application that provides a visual interface for the Dom6 random nation generator. The existing Rust library is compiled to WASM and runs entirely in the browser — no server required. The frontend is vanilla HTML/CSS/JS with a dark theme.

## Architecture

### Workspace Structure

The repo becomes a Cargo workspace:

```
dominions-random-generator/
├── Cargo.toml              # workspace root
├── dom6-gen/               # existing library + CLI (moved)
│   ├── Cargo.toml
│   ├── src/
│   ├── data/
│   └── tests/
├── dom6-gen-wasm/          # thin WASM binding crate
│   ├── Cargo.toml
│   └── src/lib.rs
└── web/                    # frontend (vanilla HTML/CSS/JS)
    ├── index.html
    ├── style.css
    └── app.js
```

### WASM Binding Layer

`dom6-gen-wasm` is a `cdylib` crate that depends on `dom6-gen` and uses `wasm-bindgen` to expose three functions to JavaScript:

**`get_base_nations() -> String`**
Returns a JSON array of all base game nations:
```json
[{"name": "Ermor", "era": "early", "aquatic": false, "underground": false}, ...]
```

**`parse_mod_file(toml_content: &str) -> String`**
Parses a TOML mod file string and returns JSON:
```json
{"ok": [{"name": "Chaco", "era": "early", "aquatic": false, "underground": false}, ...]}
```
Or on error:
```json
{"error": "Failed to parse: ..."}
```

**`generate(config_json: &str) -> String`**
Takes a configuration JSON and returns assignments:

Input:
```json
{
  "players": ["Alice", "Bob"],
  "eras": ["early"],
  "bans": ["Mictlan"],
  "max_aquatic": 1,
  "max_underground": null,
  "max_special": null
}
```

Output (success):
```json
{"ok": [{"player": "Alice", "nations": [{"name": "Ermor", "era": "early", "aquatic": false, "underground": false}, ...]}, ...]}
```

Output (error):
```json
{"error": "Cannot distribute 29 nations evenly among 4 players. Ban 1 more nation(s) or adjust player count."}
```

All communication across the WASM boundary uses JSON strings to keep the interface simple.

### Build Tooling

- `wasm-pack build dom6-gen-wasm --target web` produces a `dom6-gen-wasm/pkg/` directory with `.wasm` and JS glue
- A build script copies `pkg/` contents + `web/` files into `dist/` for deployment
- `dist/` works when opened locally or served from static hosting (GitHub Pages)

## UI Design

### Layout

Single page, dark theme (#1a1a2e background), with all controls visible. Advanced options (constraints, mod upload) are in a collapsible section, collapsed by default.

### Sections (top to bottom)

**1. Era Selection**
- Toggle buttons for Early, Middle, Late
- Multiple eras can be selected simultaneously
- Default: all three selected
- Selecting/deselecting an era immediately updates the nation grid below

**2. Players**
- Player names displayed as removable chips/pills
- Text input + "Add" button to add players
- Pressing Enter in the input also adds
- Players can be removed by clicking the X on their chip

**3. Nation Grid**
- All nations for selected eras displayed as clickable tags in a scrollable container
- Visual differentiation:
  - Normal nations: neutral dark background
  - Aquatic nations: blue-tinted background with wave icon
  - Underground nations: amber-tinted background with pickaxe icon
  - Banned nations: red-tinted, crossed out text
- Click a nation to toggle its ban status
- Summary line below: "30 available, 1 banned, 5 aquatic, 3 underground"

**4. Advanced Options (collapsible)**
- Collapsed by default, click header to expand
- Three number inputs in a row: Max Aquatic, Max Underground, Max Special (per player)
- Empty = no limit
- "Upload .toml file" button for loading mod files
- Loaded mods listed with a remove button

**5. Validation + Generate**
- Live validation message next to the Generate button
- Green checkmark when valid: "30 nations / 3 players = 10 each"
- Red warning when invalid: "Cannot distribute 29 nations evenly among 4 players"
- Generate button disabled when validation fails
- Clicking Generate calls the WASM `generate` function

**6. Results**
- Displayed in columns (one per player), responsive grid
- Player name as header in accent color
- Nation list below, aquatic/underground nations visually tagged
- "Copy for Discord" button that copies markdown format to clipboard
- Results section hidden until generation is triggered

### Discord Copy Format

Same markdown as the CLI output:

```
## Dom6 Random Nations

**Alice**
- Ermor
- Ulm
- Pelagia

**Bob**
- Arcoscephale
- Agartha
```

Single era selected: no era suffix. Multiple eras: suffix shown (EA/MA/LA).

## Distribution

The build produces a `dist/` folder containing:
- `index.html`
- `style.css`
- `app.js`
- `dom6_gen_wasm.js` (generated glue)
- `dom6_gen_wasm_bg.wasm` (compiled module)

This folder can be:
- Opened directly in a browser (local file)
- Deployed to GitHub Pages or any static host
- Shared as a zip

## Dependencies

### Rust (dom6-gen-wasm)
- `wasm-bindgen` — JS interop
- `serde` + `serde_json` — JSON serialization for WASM boundary
- `dom6-gen` — the existing library (workspace dependency)

### Frontend
- No JS dependencies — vanilla HTML/CSS/JS
- WASM module loaded via ES module import

### Build tools
- `wasm-pack` — builds the WASM crate
