#!/usr/bin/env node
// Plays the browser build a little with real keys and mouse, in a headless, silent Chrome, and takes pictures:
//   node tools/see-web.mjs <dir of build-web> <folder with the game's files> <dir for pictures> <module folder with puppeteer-core>
// Exit 0 = the page asked for the files, kept them for the next visit, and the game ran without an error.
import { createReadStream, existsSync, mkdirSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { extname, join, resolve } from 'node:path';
const [dir, data, out, modules] = process.argv.slice(2);
const puppeteer = createRequire(join(resolve(modules), 'x.js'))('puppeteer-core');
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
const browser = await puppeteer.launch({ executablePath: chrome, headless: true, timeout: 300e3, protocolTimeout: 300e3, args: ['--mute-audio', `--window-size=${width},${height}`, '--ignore-gpu-blocklist'], defaultViewport: { width, height } });
let bad = 0;
const check = (what, good) => { bad += !good; console.log(good ? 'ok  ' : 'BAD ', what); };
try {
  const page = await browser.newPage();
  page.on('console', (m) => { if (m.type() === 'error' && !m.text().includes('404')) { bad++; console.log('error', m.text().slice(0, 600)); } });
  page.on('pageerror', (e) => { if (!String(e).includes('control flow')) { bad++; console.log('pageerror', String(e).slice(0, 600)); } });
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
  await input.uploadFile(join(data, 'CMLE'));
  await wait(0.5);
  check('one file is not enough', await page.$eval('#words', (e) => e.textContent.includes('CMEDF') && !e.textContent.includes('CMLE')));
  await input.uploadFile(...['CMEDF', 'CME.EXE', 'CME.DAT'].map((f) => join(data, f)));
  await shown('go');
  await page.reload({ waitUntil: 'domcontentloaded' });
  await shown('go');
  check('the files are kept for the next visit', await page.$eval('#ask', (e) => e.hidden));
  await page.click('#go');
  await wait(6); await see('2-title');
  await page.keyboard.press('Space');
  await wait(1); await see('3-start');
  await page.mouse.click(width / 2, height / 2);
  await wait(0.5);
  check('a click takes the mouse', await page.evaluate(() => !!document.pointerLockElement));
  await page.keyboard.down('KeyW'); await wait(3); await page.keyboard.up('KeyW'); await see('4-walked');
  await page.mouse.move(width / 2 + 300, height / 2, { steps: 10 }); await wait(0.5); await see('5-turned');
  await page.mouse.down(); await wait(0.05); await see('6-threw'); await page.mouse.up();
  const fps = await page.evaluate(() => new Promise((go) => { let n = 0; const t = performance.now(); const f = () => { n++; const d = performance.now() - t; d < 3000 ? requestAnimationFrame(f) : go(n * 1000 / d); }; requestAnimationFrame(f); }));
  console.log(`${fps.toFixed(1)} pictures a second`);
  await page.evaluate(() => document.exitPointerLock());
  await page.setViewport({ width: 700, height: 900 }); await wait(1); await see('7-narrow');
  check('the game still runs', await page.$eval('#page', (e) => e.classList.contains('gone')));
} catch (e) { bad++; console.log(String(e)); } finally { await browser.close(); server.close(); }
process.exitCode = bad ? 1 : 0;
