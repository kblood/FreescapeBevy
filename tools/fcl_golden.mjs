// FCL golden generator: runs the REFERENCE JS parser (CastleMaster
// web-release) over the Castle Master DOS database and dumps the FCL
// instruction streams for the Rust golden test to compare against.
//
// Run from the FreescapeBevy workspace root:
//   node tools/fcl_golden.mjs
//
// Dataset notes (verified 2026-12-24):
// - Per-area type-0 objects in CMEDF all have objSize 9 → no inline FCL.
//   Navigation lives in the id-254 connection blobs (not FCL).
// - The game's FCL lives in the GLOBAL condition table: GBCT at 0x48
//   (u16 LE) → [numConds] followed by [len, FCL bytes]+ blocks. ScummVM
//   runs these every collision/shot/10s-timer (executeLocalGlobalConditions).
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