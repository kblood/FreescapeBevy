// Fetches the program, gets the files of the original game, waits for a click and starts it.
// The files are the player's own: from data/ next to this page if there is one, else chosen or
// dropped here. They stay in this browser and are kept for the next visit.
const $ = (id) => document.getElementById(id);
const NEEDED = ['CMEDF', 'CMLE'];
// Without them the game has no border, mountains or original lettering.
const WANTED = ['CME.EXE', 'CME.DAT'];
const files = (window.castleFiles = {});

const stop = (words) => {
  $('page').classList.remove('gone');
  $('words').textContent = words;
  $('bar').hidden = $('go').hidden = $('ask').hidden = true;
};
window.addEventListener('error', (e) => {
  // winit leaves its first call by an exception that means nothing.
  if (!e.message.includes('Using exceptions for control flow')) stop(`The game has stopped: ${e.message}`);
});

// A browser plays no sound before the first click or key, also when the sound was opened before it.
const Context = window.AudioContext;
if (Context) {
  const all = [];
  window.AudioContext = class extends Context {
    constructor(...a) {
      super(...a);
      all.push(this);
    }
  };
  for (const kind of ['pointerdown', 'keydown']) window.addEventListener(kind, () => all.forEach((c) => c.state === 'suspended' && c.resume()), true);
}

// The browser keeps Esc for itself while it holds the mouse. The game hears of it here, unless it
// let go of the mouse itself.
let own = false;
const exit = document.exitPointerLock.bind(document);
document.exitPointerLock = () => {
  own = !!document.pointerLockElement;
  exit();
};
document.addEventListener('pointerlockchange', () => {
  if (!document.pointerLockElement && !own) {
    for (const kind of ['keydown', 'keyup']) $('game').dispatchEvent(new KeyboardEvent(kind, { key: 'Escape', code: 'Escape', bubbles: true }));
  }
  own = false;
});
$('game').addEventListener('contextmenu', (e) => e.preventDefault());

// What the browser keeps between visits. A browser that keeps nothing (private window) is fine.
const store = (mode, act) => new Promise((done) => {
  const open = indexedDB.open('castle-master', 1);
  open.onupgradeneeded = () => open.result.createObjectStore('files');
  open.onerror = () => done();
  open.onsuccess = () => {
    const change = open.result.transaction('files', mode);
    const answer = act(change.objectStore('files'));
    change.oncomplete = () => { open.result.close(); done(answer.result); };
    change.onerror = change.onabort = () => { open.result.close(); done(); };
  };
});

const missing = (names) => names.filter((n) => !files[n]);

async function ownFiles() {
  for (const name of [...NEEDED, ...WANTED]) {
    const kept = await store('readonly', (s) => s.get(name)).catch(() => {});
    if (kept) files[name] = kept;
  }
  $('forget').hidden = missing([...NEEDED, ...WANTED]).length === 4;
  await Promise.all(missing([...NEEDED, ...WANTED]).map(async (name) => {
    const answer = await fetch(`data/${name}`).catch(() => {});
    // Some servers answer with a page of their own for what they do not have.
    if (answer?.ok && !answer.headers.get('content-type')?.includes('text/html')) files[name] = new Uint8Array(await answer.arrayBuffer());
  }));
  if (!missing(NEEDED).length) return;
  $('ask').hidden = false;
  const say = (more = '') => {
    $('words').textContent = `${more}This needs the files of the DOS game Castle Master (English): ${missing(NEEDED).join(' and ')}`
      + `${missing(WANTED).length ? `, and for the full picture ${missing(WANTED).join(' and ')}` : ''}. Choose them or drop them here. They stay in your browser.`;
  };
  say();
  await new Promise((done) => {
    const take = async (list) => {
      const other = [];
      for (const file of list) {
        const name = file.name.toUpperCase();
        if (![...NEEDED, ...WANTED].includes(name)) { other.push(file.name); continue; }
        files[name] = new Uint8Array(await file.arrayBuffer());
        await store('readwrite', (s) => s.put(files[name], name)).catch(() => {});
        $('forget').hidden = false;
      }
      if (!missing(NEEDED).length) done();
      else say(other.length ? `Not a file of the game: ${other.join(', ')}. ` : '');
    };
    $('files').onchange = (e) => take([...e.target.files]);
    window.addEventListener('dragover', (e) => e.preventDefault());
    window.addEventListener('drop', (e) => { e.preventDefault(); take([...e.dataTransfer.files]); });
  });
  $('ask').hidden = true;
}
$('forget').onclick = async () => {
  await store('readwrite', (s) => s.clear());
  location.reload();
};

async function program() {
  const answer = await fetch('game_bg.wasm.gz');
  if (!answer.ok) throw new Error(`the server says ${answer.status}`);
  const all = Number(answer.headers.get('content-length')) || 10e6;
  let came = 0;
  const count = new TransformStream({
    transform(part, on) {
      came += part.byteLength;
      $('bar').firstElementChild.style.width = `${Math.min(100, (came / all) * 100)}%`;
      on.enqueue(part);
    },
  });
  let body = answer.body.pipeThrough(count);
  // Some servers unpack it on the way.
  if (answer.headers.get('content-encoding') !== 'gzip') body = body.pipeThrough(new DecompressionStream('gzip'));
  return new Response(body, { headers: { 'content-type': 'application/wasm' } }).arrayBuffer();
}

try {
  if (!document.createElement('canvas').getContext('webgl2')) throw new Error('this browser has no WebGL 2');
  const coming = Promise.all([import('./game.js'), program()]);
  coming.catch(() => {});
  await ownFiles();
  if ($('words').textContent !== 'Loading...') $('words').textContent = 'Loading...';
  const [{ default: init }, bytes] = await coming;
  $('words').textContent = missing(WANTED).length ? `Ready, but without ${missing(WANTED).join(' and ')} some of the picture is missing.` : 'Ready.';
  $('bar').hidden = true;
  $('go').hidden = false;
  $('go').focus();
  await new Promise((go) => ($('go').onclick = go));
  $('page').classList.add('gone');
  $('game').focus();
  await init({ module_or_path: bytes }).catch((e) => {
    if (!String(e).includes('Using exceptions for control flow')) throw e;
  });
} catch (e) {
  console.error(e);
  stop(`The game could not start: ${e.message ?? e}`);
}
