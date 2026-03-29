import init, { get_base_nations, get_dominions_enhanced, parse_mod_file, generate } from './dom6_gen_wasm.js';

// ── State ──────────────────────────────────────────────
let allNations = [];
let deNations = [];   // cached Dominions Enhanced nations
let modNations = [];  // array of { name: string, nations: array }
let players = [];
let bans = new Set();

// ── Init ───────────────────────────────────────────────
async function start() {
    await init();
    allNations = JSON.parse(get_base_nations());
    deNations = JSON.parse(get_dominions_enhanced());
    document.getElementById('mod-de-count').textContent = `(${deNations.length} nations)`;
    renderNations();
    updateValidation();
}

// ── Built-in Mods ──────────────────────────────────────
document.getElementById('mod-de').addEventListener('change', (e) => {
    renderNations();
    updateValidation();
});

function getBuiltinModNations() {
    const deEnabled = document.getElementById('mod-de').checked;
    return deEnabled ? deNations : [];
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
    const combined = [...allNations, ...getBuiltinModNations(), ...modNations.flatMap(m => m.nations)];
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
        mod_nations: [
            ...getBuiltinModNations().length ? [JSON.stringify(getBuiltinModNations())] : [],
            ...modNations.map(m => JSON.stringify(m.nations)),
        ],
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
