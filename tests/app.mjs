// Drives the real window through its debugging port, with stand-ins for GitHub and the model.
// Usage: node tests/app.mjs <PullPatrol.exe> <scratch folder> <script.mjs> [port]
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { build } from './world.mjs';
const [exe, folder, script, portArg] = process.argv.slice(2);
const dir = resolve(folder).replaceAll('\\', '/'), port = +(portArg ?? 9433), fake = port + 1000, home = `${dir}/.pullpatrol`;
const plan = await import(pathToFileURL(resolve(script)).href), opts = plan.options ?? {};
// The folder is emptied, so only an empty one or one from an earlier run will do.
if (existsSync(dir) && readdirSync(dir).length && !existsSync(`${dir}/.pullpatrol-test`)) { console.log(`${dir} holds other files. Choose an empty folder.`); process.exit(2); }
rmSync(dir, { recursive: true, force: true, maxRetries: 8, retryDelay: 300 });
mkdirSync(home, { recursive: true }); writeFileSync(`${dir}/.pullpatrol-test`, '');
const world = build(dir, home, fake);
// The stand-in for `gh` holds this folder while it works. Without waiting for it, a call that is under way would write over the change.
const edit = (f) => { const lock = `${home}/gh.lock`; for (let i = 0; ; i++) try { mkdirSync(lock); break; } catch (e) { if (i > 1500) throw e; Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 10); }
  try { const w = JSON.parse(readFileSync(`${home}/gh.json`, 'utf8')); f(w); writeFileSync(`${home}/gh.json`, JSON.stringify(w)); } finally { rmSync(lock, { recursive: true, force: true }); } };
opts.world?.(edit);
if (!opts.fresh) writeFileSync(`${home}/patrol.json`, JSON.stringify({ repos: [{ name: 'ann/tide-clock', about: 'Shows when the water is high', private: false, branch: 'main', permission: 'ADMIN', viewer: 'ann', merges: ['squash', 'merge', 'rebase'], labels: [['bug', 'd73a4a'], ['feature', 'a2eeef'], ['question', 'd876e3']].map(([name, color]) => ({ name, color })) }], open: 'ann/tide-clock', choices: opts.choices ?? {}, since: 1, ...opts.book }));
if (opts.settings) writeFileSync(`${home}/settings.json`, JSON.stringify(opts.settings));
// With options.real the window talks to GitHub itself, through the signed-in `gh`. Only for a repository made for tests.
if (opts.real) writeFileSync(`${home}/patrol.json`, JSON.stringify({ repos: [], open: '', choices: {} }));
const env = { ...process.env, PULLPATROL_QUIET: '1', PULLPATROL_HOME: home, PULLPATROL_GH: resolve('tests/fake-gh.cmd'), PULLPATROL_GITHUB: `http://127.0.0.1:${fake}/github`, PULLPATROL_GIT: `file:///${dir}/git`, PULLPATROL_NOTICES: `${dir}/notices.txt`, ...(opts.watch ? { PULLPATROL_WATCH: String(opts.watch) } : {}), PULLPATROL_MEDIA: `http://127.0.0.1:${fake}/media/`, GHOST_BASE_URL: `http://127.0.0.1:${fake}`, GHOST_PRO_URL: `http://127.0.0.1:${fake}/pro`, GHOST_API_KEY: 'test-key',
  GIT_AUTHOR_NAME: 'Ann', GIT_AUTHOR_EMAIL: 'ann@example.com', GIT_COMMITTER_NAME: 'Ann', GIT_COMMITTER_EMAIL: 'ann@example.com', WEBVIEW2_USER_DATA_FOLDER: `${dir}/webview`,
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --remote-allow-origins=* --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-features=CalculateNativeWinOcclusion` };
const model = spawn('node', ['tests/fake-model.mjs', String(fake)], { env: { ...process.env, FAKE_DELAY: process.env.FAKE_DELAY ?? '3' } });
if (opts.real) for (const k of ['PULLPATROL_GH', 'PULLPATROL_GIT', 'PULLPATROL_MEDIA']) delete env[k];
// With options.live a real AI service answers. The script has to connect it, and it costs money.
if (opts.live) for (const k of ['GHOST_BASE_URL', 'GHOST_API_KEY']) delete env[k];
if (opts.author) [env.GIT_AUTHOR_NAME, env.GIT_AUTHOR_EMAIL] = [env.GIT_COMMITTER_NAME, env.GIT_COMMITTER_EMAIL] = opts.author;
Object.assign(env, opts.env?.(dir));
let app = spawn(resolve(exe), [], { env, stdio: 'ignore' });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let ws, id = 0; const wait = new Map(), errors = [];
const stop = () => { app.kill(); model.kill(); };
process.on('exit', stop);
for (const end of ['SIGTERM', 'SIGINT', 'SIGHUP']) process.on(end, () => process.exit(130));
// It ends itself, because on Windows a stopped script can't close what it started.
const limit = opts.limit ?? 150;
setTimeout(() => { console.log(`FAIL took longer than ${limit} seconds`); process.exit(1); }, limit * 1000).unref();
const send = (method, params = {}) => new Promise((ok, no) => { const n = ++id; wait.set(n, [ok, no]); ws.send(JSON.stringify({ id: n, method, params })); setTimeout(() => wait.has(n) && no(new Error(method + ' timed out')), 20000); });
async function attach() {
  ws = undefined;
  for (let i = 0; i < 100 && !ws; i++) {
    await sleep(150);
    try { const t = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((x) => x.type === 'page'); if (t) { ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise((r) => (ws.onopen = r)); } } catch {}
  }
  if (!ws) { console.log('the app did not open its debugging port'); process.exit(1); }
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) { const [ok, no] = wait.get(m.id) ?? []; wait.delete(m.id); m.error ? no?.(new Error(m.error.message)) : ok?.(m.result); }
    if (m.method === 'Runtime.exceptionThrown') errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') errors.push(m.params.args.map((a) => a.value ?? a.description).join(' '));
    if (m.method === 'Log.entryAdded' && m.params.entry.level === 'error') errors.push(m.params.entry.text + ' ' + (m.params.entry.url ?? ''));
  };
  await send('Runtime.enable'); await send('Log.enable'); await send('Page.enable'); await send('Emulation.setFocusEmulationEnabled', { enabled: true });
}
const codes = { Enter: 13, Escape: 27, Tab: 9, ArrowDown: 40, ArrowUp: 38, ArrowLeft: 37, ArrowRight: 39 };
export const t = {
  dir, home, world, env, edit, sleep, send, errors, port: fake,
  js: async (code) => { const r = await send('Runtime.evaluate', { expression: code, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? 'failed: ' + code); return r.result.value; },
  until: async (code, ms = 20000) => { const end = Date.now() + ms; while (Date.now() < end) { if (await t.js(`!!(${code})`)) return true; await sleep(60); } t.check('waiting for ' + code, false); if (t.bad === 1) await t.shot('failed').catch(() => {}); return false; },
  sees: (text, ms) => t.until(`document.body.innerText.includes(${JSON.stringify(text)})`, ms),
  has: (text) => t.js(`document.body.innerText.includes(${JSON.stringify(text)})`),
  size: (width, height) => send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: +(process.env.SCALE ?? 1), mobile: false }),
  shot: async (name) => { await sleep(260); const r = await send('Page.captureScreenshot', { format: 'png' }); writeFileSync(`${dir}/${name}.png`, Buffer.from(r.data, 'base64')); },
  click: async (text, sel = 'button') => { const p = await t.js(`(() => { const e = [...document.querySelectorAll(${JSON.stringify(sel)})].filter(e => e.getClientRects().length && !e.disabled).find(e => (e.textContent.trim() + '|' + (e.ariaLabel ?? '')).includes(${JSON.stringify(text)})); if (!e) return null; e.scrollIntoView({block:'nearest'}); const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`); if (!p) { t.check('find ' + text, false); return false; }
    await t.mouse('mouseMoved', p); await t.mouse('mousePressed', p); await t.mouse('mouseReleased', p); await sleep(120); return true; },
  /** Shows everything that is open in all three lists, for tests that aren't about the stages. */
  all: async () => { for (const k of ['3', '2', '1']) { await t.key(k); await t.click('All', '.stage'); } },
  mouse: (type, [x, y], more = {}) => send('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' ? 'none' : 'left', clickCount: 1, ...more }),
  type: (text) => send('Input.insertText', { text }),
  key: async (key, mod = 0) => { for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', { type, key, code: key.length === 1 && /[a-z]/i.test(key) ? 'Key' + key.toUpperCase() : key, windowsVirtualKeyCode: codes[key] ?? key.toUpperCase().charCodeAt(0), modifiers: mod, ...(type === 'keyDown' && key.length === 1 && !mod ? { text: key } : type === 'keyDown' && key === 'Enter' ? { text: '\r' } : {}) }); await sleep(90); },
  /** Everything that was changed on GitHub so far. */
  posted: () => existsSync(`${home}/gh.log`) ? readFileSync(`${home}/gh.log`, 'utf8').trim().split('\n').map((l) => JSON.parse(l)) : [],
  restart: async () => { app.kill(); await sleep(900); app = spawn(resolve(exe), [], { env, stdio: 'ignore' }); await attach(); await t.until("document.querySelector('main, .page')"); await t.shown(); },
  /** Input gets lost in the moment in which the window appears, sooner than anybody could press a key. */
  shown: async () => { await t.until("performance.getEntriesByType('resource').some((x) => x.name.endsWith('/ready') && x.responseEnd)"); await sleep(250); },
  /** Notifications Windows would have shown. */
  notices: () => existsSync(`${dir}/notices.txt`) ? readFileSync(`${dir}/notices.txt`, 'utf8').trim().split('\n').map((l) => JSON.parse(l)) : [],
  /** Whether the model was ever sent this text. */
  told: async (x) => (await fetch(`http://127.0.0.1:${fake}/told/${encodeURIComponent(x)}`)).text().then((r) => r === 'yes'),
  /** Without the made-up screen, to see what the window really measures. */
  real: () => send('Emulation.clearDeviceMetricsOverride'),
  lost: (x) => fetch(`http://127.0.0.1:${fake}/lost/${encodeURIComponent(x)}`),
  down: (x) => fetch(`http://127.0.0.1:${fake}/down/${x ? 1 : 0}`),
  speed: (x) => fetch(`http://127.0.0.1:${fake}/speed/${x}`),
  bad: 0,
  check: (name, ok, more = '') => { console.log((ok ? 'ok   ' : 'FAIL ') + name + (ok || !more ? '' : `: ${more}`)); if (!ok) t.bad++; },
};
await attach();
try { await t.until("document.querySelector('main, .page')"); await t.shown(); await t.size(1440, 900); await plan.default(t); } catch (e) { console.log('FAIL', e.stack); t.bad++; }
const p = await (await fetch(`http://127.0.0.1:${fake}/problems`)).json(); if (p.length) (console.log('model server:', p), (t.bad += p.length));
if (errors.length) { console.log('page errors:', [...new Set(errors)]); t.bad++; }
console.log(`${t.bad} problems`);
stop(); process.exit(t.bad ? 1 : 0);
