#!/usr/bin/env node
// Makes a folder of static files that runs the game in a browser: node tools/build-web.mjs <dir>
// Needs the target wasm32-unknown-unknown and wasm-bindgen in the version of Cargo.lock; uses wasm-opt if it is there.
// The files of the original game are not in it: the page asks the player for them, or takes them from data/ next to it.
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { gzipSync } from 'node:zlib';

const ROOT = resolve(import.meta.dirname, '..');
const fail = (words) => { console.error(`build-web: ${words}`); process.exit(2); };
const run = (command, args) => { const r = spawnSync(command, args, { cwd: ROOT, stdio: 'inherit', windowsHide: true }); if (r.status !== 0) fail(`${command}: ${r.error?.message ?? `exit ${r.status}`}`); };
const has = (command) => spawnSync(command, ['--version'], { encoding: 'utf8', windowsHide: true }).stdout?.trim();
if (!process.argv[2]) fail('which folder?');
const out = resolve(process.argv[2]);

// Panic messages carry paths; the names of this machine's folders do not go into them.
const flags = [[homedir(), 'home'], [ROOT, 'freescape']].map(([from, to]) => `--remap-path-prefix=${from}=${to}`);
run('cargo', ['build', '--profile', 'web', '--target', 'wasm32-unknown-unknown', '-p', 'freescape-engine', '--config', `target.wasm32-unknown-unknown.rustflags=${JSON.stringify(flags)}`]);
const wanted = /name = "wasm-bindgen"\r?\nversion = "([^"]+)"/.exec(readFileSync(join(ROOT, 'Cargo.lock'), 'utf8'))[1];
if (has('wasm-bindgen')?.split(' ')[1] !== wanted) fail(`cargo install wasm-bindgen-cli --version ${wanted} --locked`);
mkdirSync(out, { recursive: true });
run('wasm-bindgen', ['--target', 'web', '--no-typescript', '--out-dir', out, '--out-name', 'game',
  join(process.env.CARGO_TARGET_DIR ?? join(ROOT, 'target'), 'wasm32-unknown-unknown/web/freescape-engine.wasm')]);
const raw = join(out, 'game_bg.wasm');
if (has('wasm-opt')) {
  const features = ['bulk-memory', 'bulk-memory-opt', 'call-indirect-overlong', 'multivalue', 'mutable-globals', 'nontrapping-float-to-int', 'reference-types', 'sign-ext'];
  run('wasm-opt', ['-Oz', '--mvp-features', ...features.map((f) => `--enable-${f}`), '--strip-debug', '--strip-producers', raw, '-o', raw]);
} else console.warn('build-web: without wasm-opt the program is larger');
writeFileSync(`${raw}.gz`, gzipSync(readFileSync(raw), { level: 9 }));
rmSync(raw);
for (const f of ['index.html', 'boot.js']) cpSync(join(ROOT, 'web', f), join(out, f));
console.log(`${out}: program ${(statSync(`${raw}.gz`).size / 1e6).toFixed(1)} MB packed`);
