// Builds the Rust game and packs it with the page into one file: index.html
// Usage: node build.mjs
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
// Built outside the project because Windows sometimes locks fresh files in synced or deep folders.
const target = process.env.CARGO_TARGET_DIR || join(tmpdir(), 'ship_wrecker-target');
execFileSync('cargo', ['build', '--release', '--lib', '--target', 'wasm32-unknown-unknown'], { cwd: here, stdio: 'inherit', env: { ...process.env, CARGO_TARGET_DIR: target } });
const wasm = readFileSync(join(target, 'wasm32-unknown-unknown', 'release', 'ship_wrecker.wasm'));
const page = readFileSync(join(here, 'web', 'index.html'), 'utf8').replace('/*WASM*/', () => wasm.toString('base64'));
writeFileSync(join(here, 'index.html'), page);
console.log(`index.html: ${(page.length / 1024).toFixed(0)} KB (game code ${(wasm.length / 1024).toFixed(0)} KB)`);
