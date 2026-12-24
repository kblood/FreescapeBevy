// Portal aperture probe: validates the P0 detection rule against real CMEDF
// data before any Rust implementation. Rule (field notes §4):
//   - index 0 = key colour (never drawn / transparent)
//   - index 1 = #000000 in the DOS palette (drawn; type-3 "window" panels)
//   - masonry is NEVER black  =>  "black material" = this is an opening
// A GOTO object is the *trigger*; the opening is a separate black object
// beside it (a8/o11 trigger vs a8/o17 pane; a30/o6 rail vs a30/o8 slot).
//
// Run from the workspace root:  node tools/portal_aperture_probe.mjs
//
// This is an analysis instrument (like the JS project's tools/portal-*.mjs);
// it does NOT reimplement parsing — it imports the reference parser.

import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const CM_DIR = 'C:/Modding/CastleMaster/web-release/castlemaster-vr';
const parser = await import(pathToFileURL(`${CM_DIR}/parser.js`).href);

const raw = readFileSync('tests/data/CMEDF');
const dec = parser.rollingXorDecrypt(new Uint8Array(raw));
const db = parser.parseCastleDosDB(dec);

const isGeo = (t) => t >= 1 && t <= 14;
const isBlack = (c) => c === 0 || c === 1;

// Dump structure of the first area so we can see what fields exist.
const a0 = db.areas[0];
console.log('=== db top-level keys ===');
console.log(Object.keys(db).join(', '));
console.log('=== areas[0] keys ===');
console.log(Object.keys(a0).join(', '));
const a0objs = a0.objects ?? [];
const typeHist = {};
for (const o of a0objs) typeHist[o.type] = (typeHist[o.type] ?? 0) + 1;
console.log('=== areas[0] id', a0.id, 'object count', a0objs.length, 'type histogram ===');
console.log(JSON.stringify(typeHist));
const firstObj = a0objs.find(isGeo);
if (firstObj) {
  console.log('=== first geometric object ===');
  console.log(JSON.stringify(firstObj, (k, v) => (k === 'fclData' ? (v ? '[fcl]' : v) : v), 1).slice(0, 500));
}

// Survey: black geometric objects across all areas, and whether GOTO
// connection objects are themselves black.
let geoCount = 0, blackCount = 0, gotoCount = 0, gotoBlack = 0;
const blackSamples = [];
const blackByType = {};
for (const area of db.areas) {
  const objs = area.objects ?? [];
  for (const o of objs) {
    if (!isGeo(o.type)) continue;
    geoCount++;
    const cols = o.colors ?? [];
    const allBlack = cols.length > 0 && cols.every(isBlack);
    const anyBlack = cols.some(isBlack);
    if (allBlack) {
      blackCount++;
      blackByType[o.type] = (blackByType[o.type] ?? 0) + 1;
      if (blackSamples.length < 12) {
        blackSamples.push({ area: area.areaId ?? area.id, id: o.id, type: o.type, colors: cols, origin: o.origin });
      }
    }
    // Is this object a GOTO connection (COLLIDED goto target)?
    const gotos = o.fclData?.gotoTargets ?? [];
    const isConn = gotos.some((g) => g.condition === 'COLLIDED');
    if (isConn) { gotoCount++; if (allBlack) gotoBlack++; }
  }
}

console.log('\n=== survey ===');
console.log('geometric objects (type 1-14):', geoCount);
console.log('all-black geometric objects (aperture candidates):', blackCount);
console.log('black by type:', JSON.stringify(blackByType));
console.log('GOTO connection objects:', gotoCount, ' of which all-black:', gotoBlack);
console.log('\n=== black-object samples (area/id/type/colors/origin) ===');
for (const s of blackSamples) console.log(JSON.stringify(s));

// Known examples from the field notes, if present in the DOS data.
console.log('\n=== known field-note examples ===');
for (const [areaWanted, objWanted] of [[8, 17], [8, 11], [30, 8], [30, 6]]) {
  const area = db.areas.find((a) => (a.areaId ?? a.id) === areaWanted);
  const o = area?.objects?.find((x) => x.id === objWanted);
  if (o) console.log(`a${areaWanted}/o${objWanted}: type=${o.type} colors=${JSON.stringify(o.colors)} origin=${JSON.stringify(o.origin)}`);
  else console.log(`a${areaWanted}/o${objWanted}: NOT PRESENT in DOS data`);
}