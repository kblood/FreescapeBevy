// FCL golden generator: runs the REFERENCE JS parser (CastleMaster
// web-release) over the Castle Master DOS database and dumps the FCL
// instruction streams for the Rust golden test to compare against.
//
// Run from the FreescapeBevy workspace root:
//   node tools/fcl_golden.mjs
//
// Dataset notes (verified 2026-12-24):
// - Per-area type-0 objects in CMEDF all have objSize 9 → no inline FCL.
// - Castle Master has NO id-254 connection blobs (0 areas). Navigation
//   comes from GEOMETRIC objects with COLLIDED GOTO FCL (objectConnections,
//   275 edges) — see parser.js lines ~463-476.
// - Area-level condition blocks live at area_offset + c_ptr (same
//   [numConds][len,bytes]+ format as GBCT): 33 blocks, 205 instructions.
// - The game's global FCL lives in the GLOBAL condition table: GBCT at
//   0x48 (u16 LE) → [numConds] followed by [len, FCL bytes]+ blocks.
//   ScummVM runs these every collision/shot/10s-timer.
//
// This script does NOT reimplement parsing — it imports
// rollingXorDecrypt + parseFCLCondition from the reference implementation
// and reads conditions straight off it.

import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const CM_DIR = 'C:/Modding/CastleMaster/web-release/castlemaster-vr';
const parser = await import(pathToFileURL(`${CM_DIR}/parser.js`).href);

const raw = readFileSync('tests/data/CMEDF');
const dec = parser.rollingXorDecrypt(new Uint8Array(raw));
const dv = new DataView(dec.buffer);

// GBCT block (mirrors parser.js lines ~136-152).
const gbct = dv.getUint16(0x48, true);
const blocks = [];
if (gbct > 0 && gbct < dec.length) {
  let gp = gbct;
  const numGlobalConds = dv.getUint8(gp); gp += 1;
  for (let ci = 0; ci < numGlobalConds && gp < dec.length; ci++) {
    const len = dv.getUint8(gp); gp += 1;
    if (len > 0 && gp + len <= dec.length) {
      blocks.push({ index: ci, bytes: [...dec.slice(gp, gp + len)] });
      gp += len;
    }
  }
}

// Parse each block with the reference parser.
const out = [];
let totalInstrs = 0;
for (const b of blocks) {
  const fcl = parser.parseFCLCondition(new Uint8Array(b.bytes), false);
  const instrs = [];
  for (const cond of fcl.conditions ?? []) {
    for (const i of cond.instructions ?? []) {
      instrs.push({ cond: cond.type, opcode: i.opcode, args: i.args ?? [] });
    }
  }
  out.push({ index: b.index, bytes: b.bytes, instrs });
  totalInstrs += instrs.length;
}

// Cross-check against parseCastleDosDB's own globalConditions.
const db = parser.parseCastleDosDB(dec);
const dbInstrs = db.globalConditions.reduce(
  (s, gc) => s + gc.conditions.reduce((t, c) => t + c.instructions.length, 0), 0);

const result = { gbct, total_blocks: out.length, total_instrs: totalInstrs, blocks: out };
writeFileSync('tests/golden_fcl.json', JSON.stringify(result, null, 1));
console.log(`fcl golden: gbct=${gbct}, ${out.length} blocks, ${totalInstrs} instructions ` +
  `(parseCastleDosDB cross-check: ${dbInstrs})`);
if (dbInstrs !== totalInstrs) {
  console.error('WARNING: block walk disagrees with parseCastleDosDB globalConditions');
  process.exitCode = 1;
}

// --- Navigation golden: objectConnections + areaConditions --------------
// CM navigation = geometric objects with COLLIDED GOTO (no id-254 blobs).
// Area conditions: parser.js parses them at area_offset + c_ptr into
// areaConditions (one parseFCLCondition result per block entry).
const nav = [];
let navConns = 0, navBlocks = 0, navInstrs = 0;
for (const area of db.areas) {
  const conns = [];
  for (const [objId, c] of Object.entries(area.objectConnections || {})) {
    conns.push({
      object_id: Number(objId),
      target_area: c.areaId,
      target_entrance: c.entranceId,
    });
  }
  navConns += conns.length;

  const blocksOut = [];
  for (const ac of area.areaConditions || []) {
    // One golden entry per BLOCK (parseFCLCondition result); runs inside
    // the block are flattened, each instruction carrying its run's type.
    const instrs = [];
    for (const cond of ac.conditions || []) {
      for (const i of cond.instructions || []) {
        instrs.push({ type: cond.type, opcode: i.opcode, args: i.args ?? [] });
      }
    }
    blocksOut.push({ instrs });
  }
  navBlocks += blocksOut.length;
  navInstrs += blocksOut.reduce((s, b) => s + b.instrs.length, 0);

  nav.push({ area_id: area.id, connections: conns, area_conditions: blocksOut });
}

writeFileSync('tests/golden_nav.json', JSON.stringify({
  total_connections: navConns,
  total_area_condition_blocks: navBlocks,
  total_area_condition_instrs: navInstrs,
  areas: nav,
}, null, 1));
console.log(`nav golden: ${navConns} objectConnections, ${navBlocks} area-condition ` +
  `blocks, ${navInstrs} instructions`);

// --- Aperture golden: all-black geometric objects (P0 portal detection) ----
// Rule (field notes §4): index 0 = key/transparent, 1 = #000000; masonry is
// never black, so "every face colour is 0 or 1" identifies an opening. The
// Rust golden test compares freescape_data::area_apertures against this.
const apertures = [];
let totalApertures = 0;
for (const area of db.areas) {
  const ids = [];
  for (const o of area.objects || []) {
    if (o.type < 1 || o.type > 14) continue; // geometric only
    const cols = o.colors || [];
    if (cols.length > 0 && cols.every((c) => c <= 1)) ids.push(o.id);
  }
  totalApertures += ids.length;
  apertures.push({ area_id: area.id, apertures: ids });
}

writeFileSync('tests/golden_apertures.json', JSON.stringify({
  total_apertures: totalApertures,
  areas: apertures,
}, null, 1));
console.log(`aperture golden: ${totalApertures} all-black geometric objects ` +
  `across ${apertures.length} areas`);