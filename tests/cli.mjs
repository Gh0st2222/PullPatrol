// Runs the terminal tool against the test world. Usage: node tests/cli.mjs <patrol.exe> <scratch folder>
import { execFile, spawn } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { build } from './world.mjs';
const [exe, folder] = process.argv.slice(2), dir = resolve(folder).replaceAll('\\', '/'), port = 9641, home = `${dir}/home`;
if (existsSync(dir) && readdirSync(dir).length && !existsSync(`${dir}/.pullpatrol-test`)) { console.log(`${dir} holds other files. Choose an empty folder.`); process.exit(2); }
rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 }); mkdirSync(dir, { recursive: true }); writeFileSync(`${dir}/.pullpatrol-test`, '');
build(dir, home, port);
const env = { ...process.env, PULLPATROL_HOME: home, PULLPATROL_GH: resolve('tests/fake-gh.cmd'), PULLPATROL_GIT: `${dir}/git`, PULLPATROL_MEDIA: `http://127.0.0.1:${port}/media/`, GHOST_API_KEY: 'test-key', GHOST_BASE_URL: `http://127.0.0.1:${port}` };
const model = spawn('node', ['tests/fake-model.mjs', String(port)], { stdio: 'inherit' }); process.on('exit', () => model.kill());
await new Promise((r) => setTimeout(r, 500));
let bad = 0; const check = (name, ok, more) => { console.log((ok ? 'ok   ' : 'FAIL ') + name); if (!ok) { bad++; if (more) console.log(more); } };
const run = (...args) => new Promise((ok) => execFile(resolve(exe), args, { env, maxBuffer: 1e8 }, (e, out, err) => ok({ code: e?.code ?? 0, out, err, get json() { try { return JSON.parse(out); } catch { return {}; } } })));

const pulls = await run('pulls', 'ann/tide-clock'); check('lists the open pull requests', pulls.out.includes('Show the time until high water') && pulls.out.includes('4 open'), pulls.out + pulls.err);
const look = await run('look', 'ann/tide-clock#14'); check('finds the warning signs without an AI', (look.out.match(/DANGER/g) ?? []).length >= 3, look.out + look.err); console.log(look.out);
const [good, evil, typo, bug, dup] = await Promise.all([run('review', 'ann/tide-clock#12', '--json'), run('review', 'ann/tide-clock#14', '--json'), run('review', 'ann/tide-clock#15'), run('triage', 'ann/tide-clock#21', '--json'), run('triage', 'ann/tide-clock#24')]);
const r = good.json, g = Object.fromEntries((r.axes ?? []).map((a) => [a.id, a.grade]));
check('reviews a pull request', good.code === 3 && r.state === 'done' && r.verdict?.choice === 'request_changes', good.out.slice(0, 3000) + good.err);
check('its lamps follow the lead', g.works === 'fail' && g.safe === 'pass' && g.fits === 'concerns', JSON.stringify(g));
check('drops what the lead dropped', r.findings?.length === 4 && r.findings.at(-1).status === 'dropped');
check('names the rules it used', r.rules?.some((x) => x.path === 'CONTRIBUTING.md') && r.rules.some((x) => x.path === 'AGENTS.md'), JSON.stringify(r.rules));
check('counts what it cost', r.usage?.cost > 0 && r.usage.cached > 0, JSON.stringify(r.usage));
check('declines an attack', evil.json.verdict?.choice === 'decline' && evil.json.wires.some((w) => w.level === 'danger'), evil.out.slice(0, 2000) + evil.err);
check('approves a good change', typo.code === 0 && typo.out.includes('Recommendation: approve'), typo.out + typo.err);
check('looks into an issue', bug.json.next === 'work' && bug.json.twins?.[0]?.number === 24 && bug.json.labels?.join() === 'bug', bug.out.slice(0, 2500) + bug.err);
check('finds a double', dup.out.includes('Next: close'), dup.out + dup.err);
const wrong = await run('review', 'ann/tide-clock#999'); check('says what is missing', wrong.code === 1 && /no pull request 999/i.test(wrong.out + wrong.err), wrong.out + wrong.err);
const problems = await (await fetch(`http://127.0.0.1:${port}/problems`)).json(); check('the model server has no complaints', !problems.length, problems.join('\n'));
check('nothing was posted', !existsSync(`${home}/gh.log`));
console.log(`${bad} problems`); process.exit(bad ? 1 : 0);
