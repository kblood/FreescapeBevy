// Golden generator: Castle Master riddles from the reference JS parser.
// Run from the repo root: `node tools/riddle_golden.mjs`
// Writes tests/golden_riddles.json (compared by golden_riddles.rs).
import { readFileSync, writeFileSync } from 'fs';
import { pathToFileURL } from 'url';

console.debug = () => {}; // the reference parser is chatty

const CM_DIR = 'C:/Modding/CastleMaster/web-release/castlemaster-vr';
const parser = await import(pathToFileURL(CM_DIR + '/parser.js').href);

const raw = readFileSync('tests/data/CMLE');
const dec = parser.rollingXorDecrypt(new Uint8Array(raw));
const riddles = parser.parseCastleRiddles(dec);

const out = {
  count: riddles.length,
  riddles: riddles.map((r) => ({
    origin: { x: r.origin.x, y: r.origin.y },
    lines: r.lines.map((l) => ({ dx: l.dx, dy: l.dy, text: l.text })),
  })),
};

writeFileSync('tests/golden_riddles.json', JSON.stringify(out, null, 2) + '\n');
const total_lines = out.riddles.reduce((a, r) => a + r.lines.length, 0);
console.log(`riddles: ${out.count}, lines: ${total_lines}`);
for (let i = 0; i < out.riddles.length; i++) {
  const first = out.riddles[i].lines[0]?.text ?? '(empty)';
  console.log(`  [${i}] ${first}`);
}
