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
