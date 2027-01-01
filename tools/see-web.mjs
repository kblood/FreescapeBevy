#!/usr/bin/env node
// Plays the browser build a little with real keys and mouse, in a headless, silent browser, and takes pictures:
//   node tools/see-web.mjs <dir of build-web> <folder with the game's files> <dir for pictures> <module folder with puppeteer-core>
// BROWSER=firefox or webkit (Safari's engine) takes that instead; the module folder then has playwright-core, with
// its browsers installed (PLAYWRIGHT_BROWSERS_PATH).
// Exit 0 = the page asked for the files, kept them for the next visit, and the game ran without an error.
import { createReadStream, existsSync, mkdirSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { extname, join, resolve } from 'node:path';
const [dir, data, out, modules] = process.argv.slice(2);
const load = createRequire(join(resolve(modules), 'x.js'));
const other = process.env.BROWSER;
const kinds = { '.html': 'text/html', '.js': 'text/javascript' };
const server = createServer((q, a) => {
  const file = join(resolve(dir), decodeURIComponent(new URL(q.url, 'http://x').pathname).replace(/\/$/, '/index.html'));
  if (!existsSync(file)) return a.writeHead(404).end();
  a.writeHead(200, { 'content-type': kinds[extname(file)] ?? 'application/octet-stream', 'content-length': statSync(file).size });
  createReadStream(file).pipe(a);
});
await new Promise((go) => server.listen(0, '127.0.0.1', go));
mkdirSync(out, { recursive: true });
const chrome = process.env.CHROME ?? ['C:/Program Files/Google/Chrome/Application/chrome.exe', '/usr/bin/google-chrome'].find(existsSync);
const [width, height] = [1280, 800];
const browser = other
  ? await load('playwright-core')[other].launch({ headless: true, timeout: 300e3, ...(other === 'firefox' && { firefoxUserPrefs: { 'media.volume_scale': '0.0' } }) })
  : await load('puppeteer-core').launch({ executablePath: chrome, headless: true, timeout: 300e3, protocolTimeout: 300e3, args: ['--mute-audio', `--window-size=${width},${height}`, '--ignore-gpu-blocklist'], defaultViewport: { width, height } });
let bad = 0;
const check = (what, good) => { bad += !good; console.log(good ? 'ok  ' : 'BAD ', what); };
try {
  const page = await browser.newPage(other ? { viewport: { width, height } } : undefined);
  if (other) { // the names Playwright has for the same things
    page.evaluateOnNewDocument = (f) => page.addInitScript(f);
    page.setViewport = (size) => page.setViewportSize(size);
    // No sound reaches the speakers, also where the browser has no switch for it.
    await page.addInitScript(() => {
      if (!window.AudioNode) return; // WebKit on Windows has no sound at all
      const { connect } = AudioNode.prototype;
      AudioNode.prototype.connect = function (to, ...rest) { return to instanceof AudioDestinationNode ? to : connect.call(this, to, ...rest); };
    });
  }
  page.on('console', (m) => { if (m.type() === 'error' && !m.text().includes('404')) { bad++; console.log('error', m.text().slice(0, 600)); } });
  page.on('pageerror', (e) => { if (!/control flow|Pointer lock requires the window to have focus/.test(e)) { bad++; console.log('pageerror', String(e).slice(0, 600)); } });
  // On Windows the browser translates every shader for Direct3D while the page stands still.
  const programs = [];
  await page.exposeFunction('gotProgram', (ms, letters) => programs.push([ms, letters]));
  await page.evaluateOnNewDocument(() => {
    const p = WebGL2RenderingContext.prototype, { linkProgram, getProgramParameter } = p, begun = new Map();
    p.linkProgram = function (program) {
      begun.set(program, this.getAttachedShaders(program).map((s) => this.getShaderSource(s).length));
      linkProgram.call(this, program);
    };
    p.getProgramParameter = function (program, what) {
      const t = performance.now(), r = getProgramParameter.call(this, program, what);
      if (what === this.LINK_STATUS && begun.has(program)) { window.gotProgram(Math.round(performance.now() - t), begun.get(program)); begun.delete(program); }
      return r;
    };
  });
  const see = async (name) => { await page.screenshot({ path: join(out, `${name}.png`) }); console.log(`${((Date.now() - start) / 1000).toFixed(1)} s`, name); };
  page.setDefaultTimeout(300e3);
  // On a busy machine the game gets few pictures a second: wait for those as well, not only for the clock.
  const wait = (s) => page.evaluate((s) => new Promise((go) => {
    const end = performance.now() + s * 1000;
    let left = s * 20;
    const f = () => (--left > 0 || performance.now() < end ? requestAnimationFrame(f) : go());
    requestAnimationFrame(f);
  }), s);
  const start = Date.now();
  const shown = (id) => page.waitForSelector(`#${id}:not([hidden])`);
  await page.goto(`http://127.0.0.1:${server.address().port}/`, { waitUntil: 'domcontentloaded' });
  await shown('ask');
  await see('1-asks');
  const input = await page.$('#files');
  const choose = (...files) => (other ? input.setInputFiles(files) : input.uploadFile(...files));
  await choose(join(data, 'CMLE'));
  await wait(0.5);
  check('one file is not enough', await page.$eval('#words', (e) => e.textContent.includes('CMEDF') && !e.textContent.includes('CMLE')));
  await choose(...['CMEDF', 'CME.EXE', 'CME.DAT'].map((f) => join(data, f)));
  await shown('go');
  await page.reload({ waitUntil: 'domcontentloaded' });
  await shown('go');
  check('the files are kept for the next visit', await page.$eval('#ask', (e) => e.hidden));
  const pressed = Date.now();
  await page.click('#go');
  await wait(6);
  programs.sort((a, b) => b[0] - a[0]);
  console.log(`${((Date.now() - pressed) / 1000).toFixed(1)} s from Play to the title; ${programs.length} shader programs took ${(programs.reduce((n, [ms]) => n + ms, 0) / 1000).toFixed(1)} s, the slowest: ${programs.slice(0, 6).map(([ms, l]) => `${ms} ms (${l.join('+')} letters)`).join(', ')}`);
  await see('2-title');
  await page.keyboard.press('Digit2');
  await wait(1); await see('3-start');
  await page.mouse.click(width / 2, height / 2);
  await wait(0.5);
  // A headless WebKit never has the focus, and gives no mouse without it.
  if (other === 'webkit') console.log('NOT TRIED: a click takes the mouse');
  else check('a click takes the mouse', await page.evaluate(() => !!document.pointerLockElement));
  // Not longer: 2.7 s straight ahead ends in the moat.
  await page.keyboard.down('KeyW'); await wait(1.5); await page.keyboard.up('KeyW'); await see('4-walked');
  await page.mouse.move(width / 2 + 300, height / 2, { steps: 10 }); await wait(0.5); await see('5-turned');
  await page.mouse.down(); await wait(0.05); await see('6-threw'); await page.mouse.up();
  const fps = await page.evaluate(() => new Promise((go) => { let n = 0; const t = performance.now(); const f = () => { n++; const d = performance.now() - t; d < 3000 ? requestAnimationFrame(f) : go(n * 1000 / d); }; requestAnimationFrame(f); }));
  console.log(`${fps.toFixed(1)} pictures a second`);
  await page.evaluate(() => document.exitPointerLock());
  await page.setViewport({ width: 700, height: 900 }); await wait(1); await see('7-narrow');
  check('the game still runs', await page.$eval('#page', (e) => e.classList.contains('gone')));
} catch (e) { bad++; console.log(String(e)); } finally { await browser.close(); server.close(); }
process.exitCode = bad ? 1 : 0;
