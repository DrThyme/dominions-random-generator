# Dom6 Web Frontend Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a browser-based frontend for the Dom6 random nation generator, compiling the existing Rust library to WASM.

**Architecture:** Convert the repo to a Cargo workspace. Add a thin WASM binding crate (`dom6-gen-wasm`) that exposes the library via JSON strings. Build a vanilla HTML/CSS/JS frontend (`web/`) that calls the WASM module. Build with `wasm-pack`.

**Tech Stack:** Rust, wasm-bindgen, wasm-pack, serde_json, vanilla HTML/CSS/JS

---

### Task 1: Convert to Cargo Workspace

Move the existing crate into a `dom6-gen/` subdirectory and create a workspace root.

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Move: `src/`, `data/`, `tests/` into `dom6-gen/`
- Create: `dom6-gen/Cargo.toml`

- [ ] **Step 1: Create the dom6-gen subdirectory and move files**

```bash
mkdir dom6-gen
git mv src dom6-gen/src
git mv data dom6-gen/data
git mv tests dom6-gen/tests
```

- [ ] **Step 2: Move the current Cargo.toml into dom6-gen/**

```bash
git mv Cargo.toml dom6-gen/Cargo.toml
```

- [ ] **Step 3: Create workspace root Cargo.toml**

Create `Cargo.toml`:

```toml
[workspace]
members = ["dom6-gen", "dom6-gen-wasm"]
resolver = "2"
```

- [ ] **Step 4: Verify it builds and tests pass**

Run: `cargo build && cargo test`
Expected: All 21 tests pass, CLI still works.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "refactor: convert to Cargo workspace, move crate to dom6-gen/"
```

---

### Task 2: Add Serialize Derives to Model Types

The WASM layer needs to serialize nations and assignments to JSON. The model types currently only derive `Deserialize`.

**Files:**
- Modify: `dom6-gen/src/model.rs`

- [ ] **Step 1: Add Serialize to Era**

In `dom6-gen/src/model.rs`, change:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Era {
```

to:

```rust
use serde::{Deserialize, Serialize};
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Era {
```

- [ ] **Step 2: Add Serialize to Nation**

Change:

```rust
#[derive(Debug, Clone, Deserialize)]
pub struct Nation {
```

to:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Nation {
```

- [ ] **Step 3: Add Serialize to Assignment**

Change:

```rust
#[derive(Debug, Clone)]
pub struct Assignment {
```

to:

```rust
#[derive(Debug, Clone, Serialize)]
pub struct Assignment {
```

- [ ] **Step 4: Add Serialize to ModFile**

Change:

```rust
#[derive(Debug, Clone, Deserialize)]
pub struct ModFile {
```

to:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModFile {
```

- [ ] **Step 5: Add Serialize + Deserialize to GeneratorConfig**

Change:

```rust
#[derive(Debug, Clone)]
pub struct GeneratorConfig {
```

to:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratorConfig {
```

- [ ] **Step 6: Update the serde import**

The file currently has `use serde::Deserialize;`. Change to:

```rust
use serde::{Deserialize, Serialize};
```

- [ ] **Step 7: Verify everything still compiles and tests pass**

Run: `cargo test`
Expected: All 21 tests pass.

- [ ] **Step 8: Commit**

```bash
git add dom6-gen/src/model.rs
git commit -m "feat: add Serialize derives to model types for WASM JSON output"
```

---

### Task 3: Add parse_mod_content Function

The browser can't use `load_mod_file` (which reads from a filesystem path). Add a `parse_mod_content` function that parses TOML from a string.

**Files:**
- Modify: `dom6-gen/src/data.rs`
- Create: `dom6-gen/tests/data_tests.rs` (add test — file already exists, append)

- [ ] **Step 1: Add test for parse_mod_content**

Add to `dom6-gen/tests/data_tests.rs`:

```rust
use dom6_gen::data::parse_mod_content;

#[test]
fn test_parse_mod_content() {
    let toml = r#"
name = "Test Mod"

[[nations]]
name = "TestNation"
era = "early"
aquatic = true
underground = false
"#;
    let mod_file = parse_mod_content(toml).unwrap();
    assert_eq!(mod_file.name, "Test Mod");
    assert_eq!(mod_file.nations.len(), 1);
    assert_eq!(mod_file.nations[0].name, "TestNation");
    assert!(mod_file.nations[0].aquatic);
}

#[test]
fn test_parse_mod_content_invalid() {
    let result = parse_mod_content("this is not valid toml [[[");
    assert!(result.is_err());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test test_parse_mod_content`
Expected: FAIL — function doesn't exist.

- [ ] **Step 3: Implement parse_mod_content**

Add to `dom6-gen/src/data.rs`:

```rust
pub fn parse_mod_content(content: &str) -> Result<ModFile, String> {
    let mod_file: ModFile = toml::from_str(content)
        .map_err(|e| format!("Failed to parse mod content: {}", e))?;
    Ok(mod_file)
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: All tests pass.

- [ ] **Step 5: Commit**

```bash
git add dom6-gen/src/data.rs dom6-gen/tests/data_tests.rs
git commit -m "feat: add parse_mod_content for string-based TOML parsing"
```

---

### Task 4: WASM Binding Crate

Create the `dom6-gen-wasm` crate with wasm-bindgen functions.

**Files:**
- Create: `dom6-gen-wasm/Cargo.toml`
- Create: `dom6-gen-wasm/src/lib.rs`

- [ ] **Step 1: Create dom6-gen-wasm/Cargo.toml**

```toml
[package]
name = "dom6-gen-wasm"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
dom6-gen = { path = "../dom6-gen" }
wasm-bindgen = "0.2"
serde_json = "1"
getrandom = { version = "0.2", features = ["js"] }
```

The `getrandom` dependency with the `js` feature is required because `rand` (used by `dom6-gen`) needs a WASM-compatible random source in the browser.

- [ ] **Step 2: Create dom6-gen-wasm/src/lib.rs**

```rust
use wasm_bindgen::prelude::*;

use dom6_gen::data::{load_base_nations, parse_mod_content};
use dom6_gen::generator::Generator;
use dom6_gen::model::{Era, GeneratorConfig};

#[wasm_bindgen]
pub fn get_base_nations() -> String {
    let nations = load_base_nations();
    serde_json::to_string(&nations).unwrap()
}

#[wasm_bindgen]
pub fn parse_mod_file(toml_content: &str) -> String {
    match parse_mod_content(toml_content) {
        Ok(mod_file) => {
            let result = serde_json::json!({ "ok": mod_file.nations });
            serde_json::to_string(&result).unwrap()
        }
        Err(e) => {
            let result = serde_json::json!({ "error": e });
            serde_json::to_string(&result).unwrap()
        }
    }
}

#[wasm_bindgen]
pub fn generate(config_json: &str) -> String {
    let config: WasmConfig = match serde_json::from_str(config_json) {
        Ok(c) => c,
        Err(e) => {
            let result = serde_json::json!({ "error": format!("Invalid config: {}", e) });
            return serde_json::to_string(&result).unwrap();
        }
    };

    let eras: Vec<Era> = config
        .eras
        .iter()
        .filter_map(|s| match s.as_str() {
            "early" => Some(Era::Early),
            "middle" => Some(Era::Middle),
            "late" => Some(Era::Late),
            _ => None,
        })
        .collect();

    let mut nations = load_base_nations();
    for mod_nations_json in &config.mod_nations {
        if let Ok(mod_nations) =
            serde_json::from_str::<Vec<dom6_gen::model::Nation>>(mod_nations_json)
        {
            nations.extend(mod_nations);
        }
    }

    let gen_config = GeneratorConfig {
        players: config.players,
        eras,
        bans: config.bans,
        max_aquatic: config.max_aquatic,
        max_underground: config.max_underground,
        max_special: config.max_special,
    };

    let gen = Generator::new(nations, gen_config);
    match gen.generate() {
        Ok(assignments) => {
            let result = serde_json::json!({ "ok": assignments });
            serde_json::to_string(&result).unwrap()
        }
        Err(e) => {
            let result = serde_json::json!({ "error": e });
            serde_json::to_string(&result).unwrap()
        }
    }
}

#[derive(serde::Deserialize)]
struct WasmConfig {
    players: Vec<String>,
    eras: Vec<String>,
    #[serde(default)]
    bans: Vec<String>,
    #[serde(default)]
    mod_nations: Vec<String>,
    max_aquatic: Option<u32>,
    max_underground: Option<u32>,
    max_special: Option<u32>,
}
```

- [ ] **Step 3: Verify it compiles for the default target**

Run: `cargo build -p dom6-gen-wasm`
Expected: Compiles (won't have wasm target yet, but Rust compilation should succeed).

Note: This will fail because `cdylib` requires a wasm target. Instead verify with:
Run: `cargo check -p dom6-gen-wasm`
Expected: Type checking passes.

- [ ] **Step 4: Install wasm-pack if needed and build for WASM**

Run: `which wasm-pack || cargo install wasm-pack`
Then: `wasm-pack build dom6-gen-wasm --target web --out-dir pkg`
Expected: Produces `dom6-gen-wasm/pkg/` with `.wasm`, `.js`, and `.d.ts` files.

- [ ] **Step 5: Commit**

```bash
git add dom6-gen-wasm/
git commit -m "feat: WASM binding crate with get_base_nations, parse_mod_file, generate"
```

---

### Task 5: Frontend — HTML Structure

Create the main HTML page with the layout structure from the spec.

**Files:**
- Create: `web/index.html`

- [ ] **Step 1: Create web/index.html**

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Dom6 Random Nation Generator</title>
    <link rel="stylesheet" href="style.css">
</head>
<body>
    <div class="container">
        <h1>Dom6 Random Nation Generator</h1>

        <!-- Era Selection -->
        <section class="section">
            <label class="section-label">Era</label>
            <div class="era-buttons" id="era-buttons">
                <button class="era-btn active" data-era="early">Early</button>
                <button class="era-btn active" data-era="middle">Middle</button>
                <button class="era-btn active" data-era="late">Late</button>
            </div>
        </section>

        <!-- Players -->
        <section class="section">
            <label class="section-label">Players</label>
            <div class="player-chips" id="player-chips"></div>
            <div class="player-input-row">
                <input type="text" id="player-input" placeholder="Add player name..." />
                <button id="add-player-btn">Add</button>
            </div>
        </section>

        <!-- Nation Grid -->
        <section class="section">
            <label class="section-label">Nations <span class="hint">(click to ban)</span></label>
            <div class="nation-grid" id="nation-grid"></div>
            <div class="nation-summary" id="nation-summary"></div>
        </section>

        <!-- Advanced Options -->
        <section class="section">
            <div class="collapsible-header" id="advanced-toggle">
                <span>Advanced Options</span>
                <span class="arrow" id="advanced-arrow">&#9654;</span>
            </div>
            <div class="collapsible-body hidden" id="advanced-body">
                <div class="constraint-row">
                    <div class="constraint-field">
                        <label>Max Aquatic / Player</label>
                        <input type="number" id="max-aquatic" min="0" placeholder="No limit" />
                    </div>
                    <div class="constraint-field">
                        <label>Max Underground / Player</label>
                        <input type="number" id="max-underground" min="0" placeholder="No limit" />
                    </div>
                    <div class="constraint-field">
                        <label>Max Special / Player</label>
                        <input type="number" id="max-special" min="0" placeholder="No limit" />
                    </div>
                </div>
                <div class="mod-upload">
                    <label>Load Mod File</label>
                    <input type="file" id="mod-file-input" accept=".toml" />
                    <div id="loaded-mods"></div>
                </div>
            </div>
        </section>

        <!-- Generate -->
        <section class="section generate-section">
            <button id="generate-btn" disabled>Generate!</button>
            <span class="validation-msg" id="validation-msg"></span>
        </section>

        <!-- Results -->
        <section class="section hidden" id="results-section">
            <div class="results-header">
                <h2>Results</h2>
                <button id="copy-discord-btn">&#128203; Copy for Discord</button>
            </div>
            <div class="results-grid" id="results-grid"></div>
        </section>
    </div>

    <script type="module" src="app.js"></script>
</body>
</html>
```

- [ ] **Step 2: Commit**

```bash
git add web/index.html
git commit -m "feat: frontend HTML structure"
```

---

### Task 6: Frontend — CSS Styling

Create the dark theme stylesheet.

**Files:**
- Create: `web/style.css`

- [ ] **Step 1: Create web/style.css**

```css
* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

body {
    background: #1a1a2e;
    color: #e0e0e0;
    font-family: system-ui, -apple-system, sans-serif;
    line-height: 1.6;
}

.container {
    max-width: 900px;
    margin: 0 auto;
    padding: 32px 24px;
}

h1 {
    font-size: 24px;
    margin-bottom: 32px;
    color: #fff;
}

h2 {
    font-size: 18px;
    margin: 0;
}

/* Sections */
.section {
    margin-bottom: 24px;
}

.section-label {
    font-weight: 600;
    font-size: 14px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: #aaa;
    display: block;
    margin-bottom: 8px;
}

.hint {
    font-weight: 400;
    font-size: 12px;
    color: #666;
    text-transform: none;
    letter-spacing: normal;
}

/* Era Buttons */
.era-buttons {
    display: flex;
    gap: 8px;
}

.era-btn {
    padding: 8px 20px;
    border-radius: 6px;
    border: 2px solid #555;
    background: transparent;
    color: #888;
    font-weight: 600;
    cursor: pointer;
    font-size: 14px;
    transition: all 0.15s;
}

.era-btn.active {
    border-color: #4a9eff;
    background: rgba(74, 158, 255, 0.13);
    color: #4a9eff;
}

/* Player Chips */
.player-chips {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    margin-bottom: 8px;
}

.player-chip {
    padding: 6px 12px;
    background: #2a2a4a;
    border-radius: 16px;
    font-size: 14px;
    display: flex;
    align-items: center;
    gap: 6px;
}

.player-chip .remove {
    color: #888;
    cursor: pointer;
    font-size: 16px;
    line-height: 1;
}

.player-chip .remove:hover {
    color: #ff6b6b;
}

.player-input-row {
    display: flex;
    gap: 8px;
}

.player-input-row input {
    flex: 1;
    padding: 8px 12px;
    background: #2a2a4a;
    border: 1px solid #444;
    border-radius: 6px;
    color: #e0e0e0;
    font-size: 14px;
}

.player-input-row input:focus {
    outline: none;
    border-color: #4a9eff;
}

.player-input-row button {
    padding: 8px 16px;
    background: #4a9eff;
    color: white;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 14px;
    font-weight: 600;
}

/* Nation Grid */
.nation-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    max-height: 250px;
    overflow-y: auto;
    padding: 12px;
    background: #16162a;
    border-radius: 8px;
    border: 1px solid #333;
}

.nation-tag {
    padding: 4px 10px;
    background: #2a2a4a;
    border-radius: 4px;
    font-size: 13px;
    cursor: pointer;
    border: 1px solid transparent;
    transition: all 0.15s;
    user-select: none;
}

.nation-tag:hover {
    border-color: #555;
}

.nation-tag.aquatic {
    background: #1a3a4a;
    border-color: rgba(74, 158, 255, 0.3);
    color: #6ab4ff;
}

.nation-tag.underground {
    background: #3a2a1a;
    border-color: rgba(170, 119, 68, 0.3);
    color: #cc9966;
}

.nation-tag.banned {
    background: rgba(255, 74, 74, 0.13);
    border-color: #ff4a4a;
    text-decoration: line-through;
    color: #ff6b6b;
}

.nation-summary {
    font-size: 12px;
    color: #666;
    margin-top: 6px;
}

/* Collapsible */
.collapsible-header {
    padding: 10px 14px;
    background: #2a2a4a;
    border-radius: 6px;
    cursor: pointer;
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-weight: 600;
    font-size: 14px;
    user-select: none;
}

.collapsible-header:hover {
    background: #333355;
}

.collapsible-body {
    padding: 16px;
    background: #1e1e3a;
    border-radius: 0 0 8px 8px;
    border: 1px solid #333;
    border-top: none;
}

.arrow {
    transition: transform 0.2s;
    font-size: 12px;
}

.arrow.open {
    transform: rotate(90deg);
}

.hidden {
    display: none;
}

/* Constraints */
.constraint-row {
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    gap: 16px;
}

.constraint-field label {
    font-size: 12px;
    color: #888;
    display: block;
    margin-bottom: 4px;
}

.constraint-field input {
    width: 100%;
    padding: 6px 10px;
    background: #2a2a4a;
    border: 1px solid #444;
    border-radius: 4px;
    color: #e0e0e0;
    font-size: 14px;
}

.constraint-field input:focus {
    outline: none;
    border-color: #4a9eff;
}

/* Mod Upload */
.mod-upload {
    margin-top: 16px;
}

.mod-upload > label {
    font-size: 12px;
    color: #888;
    display: block;
    margin-bottom: 4px;
}

.mod-upload input[type="file"] {
    font-size: 13px;
    color: #aaa;
}

.mod-item {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    font-size: 13px;
    color: #aaa;
}

.mod-item .remove {
    color: #888;
    cursor: pointer;
}

.mod-item .remove:hover {
    color: #ff6b6b;
}

/* Generate */
.generate-section {
    display: flex;
    align-items: center;
    gap: 16px;
}

#generate-btn {
    padding: 12px 32px;
    background: #4a9eff;
    color: white;
    border: none;
    border-radius: 8px;
    font-size: 16px;
    font-weight: 600;
    cursor: pointer;
    transition: opacity 0.15s;
}

#generate-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
}

.validation-msg {
    font-size: 13px;
}

.validation-msg.valid {
    color: #66cc66;
}

.validation-msg.invalid {
    color: #ff6b6b;
}

/* Results */
.results-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 16px;
}

#copy-discord-btn {
    padding: 6px 14px;
    background: #2a2a4a;
    border: 1px solid #555;
    border-radius: 4px;
    color: #aaa;
    font-size: 12px;
    cursor: pointer;
}

#copy-discord-btn:hover {
    background: #333355;
}

#results-section {
    background: #16162a;
    border-radius: 8px;
    padding: 20px;
    border: 1px solid #333;
}

.results-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 16px;
}

.result-player h3 {
    font-size: 15px;
    color: #4a9eff;
    margin-bottom: 8px;
}

.result-player ul {
    list-style: none;
    font-size: 13px;
    line-height: 1.8;
}

.result-player .aquatic-nation {
    color: #6ab4ff;
}

.result-player .underground-nation {
    color: #cc9966;
}

/* Responsive */
@media (max-width: 600px) {
    .constraint-row {
        grid-template-columns: 1fr;
    }
    .results-grid {
        grid-template-columns: 1fr;
    }
}
```

- [ ] **Step 2: Verify by opening index.html in a browser**

Open `web/index.html` directly in a browser. It should show the dark-themed layout (no functionality yet — just structure and styling).

- [ ] **Step 3: Commit**

```bash
git add web/style.css
git commit -m "feat: dark theme CSS for frontend"
```

---

### Task 7: Frontend — JavaScript Application

Wire up all the interactive behavior and WASM integration.

**Files:**
- Create: `web/app.js`

- [ ] **Step 1: Create web/app.js**

```javascript
import init, { get_base_nations, parse_mod_file, generate } from './dom6_gen_wasm.js';

// ── State ──────────────────────────────────────────────
let allNations = [];
let modNations = [];  // array of { name: string, nations: array }
let players = [];
let bans = new Set();

// ── Init ───────────────────────────────────────────────
async function start() {
    await init();
    allNations = JSON.parse(get_base_nations());
    renderNations();
    updateValidation();
}

// ── Era Selection ──────────────────────────────────────
function getSelectedEras() {
    return Array.from(document.querySelectorAll('.era-btn.active'))
        .map(btn => btn.dataset.era);
}

document.getElementById('era-buttons').addEventListener('click', (e) => {
    if (!e.target.classList.contains('era-btn')) return;
    e.target.classList.toggle('active');
    renderNations();
    updateValidation();
});

// ── Players ────────────────────────────────────────────
function addPlayer(name) {
    name = name.trim();
    if (!name || players.includes(name)) return;
    players.push(name);
    renderPlayers();
    updateValidation();
}

function removePlayer(name) {
    players = players.filter(p => p !== name);
    renderPlayers();
    updateValidation();
}

function renderPlayers() {
    const container = document.getElementById('player-chips');
    container.innerHTML = players.map(name =>
        `<div class="player-chip">
            ${escapeHtml(name)}
            <span class="remove" data-player="${escapeHtml(name)}">&times;</span>
        </div>`
    ).join('');
}

document.getElementById('add-player-btn').addEventListener('click', () => {
    const input = document.getElementById('player-input');
    addPlayer(input.value);
    input.value = '';
    input.focus();
});

document.getElementById('player-input').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
        addPlayer(e.target.value);
        e.target.value = '';
    }
});

document.getElementById('player-chips').addEventListener('click', (e) => {
    if (e.target.classList.contains('remove')) {
        removePlayer(e.target.dataset.player);
    }
});

// ── Nations ────────────────────────────────────────────
function getVisibleNations() {
    const eras = getSelectedEras();
    const combined = [...allNations, ...modNations.flatMap(m => m.nations)];
    return combined.filter(n => eras.includes(n.era));
}

function renderNations() {
    const visible = getVisibleNations();
    const grid = document.getElementById('nation-grid');

    grid.innerHTML = visible.map(n => {
        let cls = 'nation-tag';
        let icon = '';
        if (bans.has(nationKey(n))) cls += ' banned';
        else if (n.aquatic) { cls += ' aquatic'; icon = ' &#x1f30a;'; }
        else if (n.underground) { cls += ' underground'; icon = ' &#x26cf;'; }
        return `<span class="${cls}" data-key="${escapeHtml(nationKey(n))}">${escapeHtml(n.name)}${icon}</span>`;
    }).join('');

    // Summary
    const available = visible.filter(n => !bans.has(nationKey(n)));
    const banned = visible.filter(n => bans.has(nationKey(n)));
    const aquatic = available.filter(n => n.aquatic);
    const underground = available.filter(n => n.underground);
    document.getElementById('nation-summary').innerHTML =
        `${available.length} available &middot; ${banned.length} banned &middot; ` +
        `<span style="color:#6ab4ff">${aquatic.length} aquatic</span> &middot; ` +
        `<span style="color:#cc9966">${underground.length} underground</span>`;
}

function nationKey(n) {
    return `${n.name}|${n.era}`;
}

function nationNameFromKey(key) {
    return key.split('|')[0];
}

document.getElementById('nation-grid').addEventListener('click', (e) => {
    const tag = e.target.closest('.nation-tag');
    if (!tag) return;
    const key = tag.dataset.key;
    if (bans.has(key)) bans.delete(key);
    else bans.add(key);
    renderNations();
    updateValidation();
});

// ── Advanced Options ───────────────────────────────────
document.getElementById('advanced-toggle').addEventListener('click', () => {
    const body = document.getElementById('advanced-body');
    const arrow = document.getElementById('advanced-arrow');
    body.classList.toggle('hidden');
    arrow.classList.toggle('open');
});

// Constraint inputs trigger revalidation
['max-aquatic', 'max-underground', 'max-special'].forEach(id => {
    document.getElementById(id).addEventListener('input', updateValidation);
});

// Mod file upload
document.getElementById('mod-file-input').addEventListener('change', (e) => {
    const file = e.target.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
        const result = JSON.parse(parse_mod_file(reader.result));
        if (result.error) {
            alert('Failed to load mod: ' + result.error);
            return;
        }
        modNations.push({ name: file.name, nations: result.ok });
        renderMods();
        renderNations();
        updateValidation();
    };
    reader.readAsText(file);
    e.target.value = '';
});

function renderMods() {
    const container = document.getElementById('loaded-mods');
    container.innerHTML = modNations.map((m, i) =>
        `<div class="mod-item">
            ${escapeHtml(m.name)} (${m.nations.length} nations)
            <span class="remove" data-mod-index="${i}">&times;</span>
        </div>`
    ).join('');
}

document.getElementById('loaded-mods').addEventListener('click', (e) => {
    if (e.target.classList.contains('remove')) {
        const idx = parseInt(e.target.dataset.modIndex);
        modNations.splice(idx, 1);
        renderMods();
        renderNations();
        updateValidation();
    }
});

// ── Validation ─────────────────────────────────────────
function updateValidation() {
    const msg = document.getElementById('validation-msg');
    const btn = document.getElementById('generate-btn');
    const visible = getVisibleNations();
    const available = visible.filter(n => !bans.has(nationKey(n)));

    if (players.length === 0) {
        msg.textContent = 'Add at least one player';
        msg.className = 'validation-msg invalid';
        btn.disabled = true;
        return;
    }

    if (available.length === 0) {
        msg.textContent = 'No nations available';
        msg.className = 'validation-msg invalid';
        btn.disabled = true;
        return;
    }

    const perPlayer = available.length / players.length;
    if (!Number.isInteger(perPlayer)) {
        const remainder = available.length % players.length;
        msg.textContent = `Cannot distribute ${available.length} nations evenly among ${players.length} players. Ban ${remainder} more.`;
        msg.className = 'validation-msg invalid';
        btn.disabled = true;
        return;
    }

    msg.innerHTML = `&#10003; ${available.length} nations &divide; ${players.length} players = ${perPlayer} each`;
    msg.className = 'validation-msg valid';
    btn.disabled = false;
}

// ── Generate ───────────────────────────────────────────
document.getElementById('generate-btn').addEventListener('click', () => {
    const eras = getSelectedEras();
    const banNames = Array.from(bans).map(nationNameFromKey);

    const maxAq = document.getElementById('max-aquatic').value;
    const maxUg = document.getElementById('max-underground').value;
    const maxSp = document.getElementById('max-special').value;

    const config = {
        players: players,
        eras: eras,
        bans: banNames,
        mod_nations: modNations.map(m => JSON.stringify(m.nations)),
        max_aquatic: maxAq ? parseInt(maxAq) : null,
        max_underground: maxUg ? parseInt(maxUg) : null,
        max_special: maxSp ? parseInt(maxSp) : null,
    };

    const result = JSON.parse(generate(JSON.stringify(config)));
    if (result.error) {
        alert('Error: ' + result.error);
        return;
    }

    renderResults(result.ok, eras.length === 1);
});

// ── Results ────────────────────────────────────────────
let lastAssignments = null;
let lastSingleEra = true;

function renderResults(assignments, singleEra) {
    lastAssignments = assignments;
    lastSingleEra = singleEra;

    const section = document.getElementById('results-section');
    section.classList.remove('hidden');

    const grid = document.getElementById('results-grid');
    grid.innerHTML = assignments.map(a => {
        const nations = a.nations.map(n => {
            let cls = '';
            let icon = '';
            if (n.aquatic) { cls = 'aquatic-nation'; icon = ' &#x1f30a;'; }
            else if (n.underground) { cls = 'underground-nation'; icon = ' &#x26cf;'; }
            const era = singleEra ? '' : ` (${eraLabel(n.era)})`;
            return `<li class="${cls}">${escapeHtml(n.name)}${era}${icon}</li>`;
        }).join('');
        return `<div class="result-player"><h3>${escapeHtml(a.player)}</h3><ul>${nations}</ul></div>`;
    }).join('');

    section.scrollIntoView({ behavior: 'smooth' });
}

function eraLabel(era) {
    switch (era) {
        case 'early': return 'EA';
        case 'middle': return 'MA';
        case 'late': return 'LA';
        default: return era;
    }
}

// ── Copy for Discord ───────────────────────────────────
document.getElementById('copy-discord-btn').addEventListener('click', () => {
    if (!lastAssignments) return;

    let text = '## Dom6 Random Nations\n';
    for (const a of lastAssignments) {
        text += `\n**${a.player}**\n`;
        for (const n of a.nations) {
            const era = lastSingleEra ? '' : ` (${eraLabel(n.era)})`;
            text += `- ${n.name}${era}\n`;
        }
    }

    navigator.clipboard.writeText(text).then(() => {
        const btn = document.getElementById('copy-discord-btn');
        const original = btn.innerHTML;
        btn.textContent = 'Copied!';
        setTimeout(() => btn.innerHTML = original, 1500);
    });
});

// ── Utilities ──────────────────────────────────────────
function escapeHtml(str) {
    const div = document.createElement('div');
    div.textContent = str;
    return div.innerHTML;
}

// ── Start ──────────────────────────────────────────────
start();
```

- [ ] **Step 2: Commit**

```bash
git add web/app.js
git commit -m "feat: frontend JavaScript application with WASM integration"
```

---

### Task 8: Build Script & Distribution

Create a build script that produces the `dist/` folder.

**Files:**
- Create: `build.sh`
- Create: `.gitignore` updates

- [ ] **Step 1: Create build.sh**

```bash
#!/usr/bin/env bash
set -euo pipefail

echo "Building WASM..."
wasm-pack build dom6-gen-wasm --target web --out-dir pkg

echo "Assembling dist/..."
rm -rf dist
mkdir -p dist

# Copy frontend files
cp web/index.html dist/
cp web/style.css dist/
cp web/app.js dist/

# Copy WASM artifacts
cp dom6-gen-wasm/pkg/dom6_gen_wasm.js dist/
cp dom6-gen-wasm/pkg/dom6_gen_wasm_bg.wasm dist/

echo "Done! Open dist/index.html or serve dist/ with a web server."
echo "  python3 -m http.server -d dist 8080"
```

- [ ] **Step 2: Make it executable**

Run: `chmod +x build.sh`

- [ ] **Step 3: Update .gitignore**

Create or update `.gitignore`:

```
/target
/dom6-gen/target
/dom6-gen-wasm/target
/dom6-gen-wasm/pkg
/dist
.superpowers/
```

- [ ] **Step 4: Run the build**

Run: `./build.sh`
Expected: `dist/` folder created with all 5 files.

- [ ] **Step 5: Test by serving locally**

Run: `python3 -m http.server -d dist 8080 &`
Open `http://localhost:8080` in a browser.
Expected: The full UI loads, nations appear, you can add players, ban nations, and generate.

Kill the server after testing: `kill %1`

- [ ] **Step 6: Commit**

```bash
git add build.sh .gitignore
git commit -m "feat: build script for WASM + frontend distribution"
```

---

### Task 9: End-to-End Smoke Test

Verify the complete flow works.

**Files:** None (manual testing)

- [ ] **Step 1: Build fresh**

Run: `./build.sh`

- [ ] **Step 2: Serve and test in browser**

Run: `python3 -m http.server -d dist 8080 &`
Open `http://localhost:8080`

Test the following:
1. Page loads, all EA/MA/LA nations visible
2. Deselect Middle and Late — only EA nations shown
3. Add players: "Alice", "Bob", "Charlie"
4. Validation shows green: "35 nations / ... players = ... each" — if not divisible, ban nations until it is
5. Click some nations to ban them (they turn red with strikethrough)
6. Open Advanced Options, set Max Aquatic to 1
7. Click Generate — results appear in columns
8. Click "Copy for Discord" — paste somewhere to verify markdown format
9. Upload `dom6-gen/data/dominions_enhanced.toml` as a mod — nation count increases

Kill the server: `kill %1`

- [ ] **Step 3: Verify CLI still works**

Run: `cargo run -p dom6-gen -- --era early --num-players 5`
Expected: CLI still works as before.

- [ ] **Step 4: Run all Rust tests**

Run: `cargo test`
Expected: All tests pass.

- [ ] **Step 5: Commit any fixes if needed**

```bash
git add -A
git commit -m "test: verify end-to-end frontend and CLI functionality"
```
