// Puts the test world into a real repository on GitHub, to try PullPatrol against the real thing.
// Usage: node tests/playground.mjs <owner/repo> <scratch folder>. The repository has to exist, be empty, and have Actions switched off.
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { build } from './world.mjs';
const [slug, folder] = process.argv.slice(2), dir = resolve(folder).replaceAll('\\', '/');
mkdirSync(dir, { recursive: true });
const gh = (args, input) => execFileSync('gh', args, { encoding: 'utf8', input }).trim();
const api = (method, path, body) => JSON.parse(gh(['api', '-X', method, `repos/${slug}/${path}`, '--input', '-'], JSON.stringify(body)) || '{}');
if (JSON.parse(gh(['api', `repos/${slug}/actions/permissions`])).enabled) throw new Error('Switch Actions off first. One of the sample pull requests changes a workflow.');
const { bare } = build(dir, `${dir}/home`, 1), w = JSON.parse(readFileSync(`${dir}/home/gh.json`, 'utf8'));
const pulls = w.pulls.filter((p) => p.state === 'OPEN'), git = (...a) => execFileSync('git', ['-C', bare, '-c', 'credential.helper=', '-c', 'credential.helper=!gh auth git-credential', ...a], { encoding: 'utf8' });
git('push', '-q', `https://github.com/${slug}.git`, 'main:main');
git('push', '-q', `https://github.com/${slug}.git`, ...pulls.map((p) => `refs/pull/${p.number}/head:refs/heads/${p.headRefName}`));
const media = (t, ref) => t.replace(/http:\/\/127\.0\.0\.1:1\/media\/after\.png/g, `https://github.com/${slug}/raw/${ref}/docs/screen.png`).replace(/http:\/\/127\.0\.0\.1:1\/media\/before\.png/g, `https://github.com/${slug}/raw/main/docs/screen.png`).replace(/http:\/\/127\.0\.0\.1:1\/media\/demo\.mp4/g, '(video)');
const map = {};
for (const i of w.issues.filter((i) => i.state === 'OPEN')) {
  const v = api('POST', 'issues', { title: i.title, body: media(i.body, 'main'), labels: i.labels.nodes.map((l) => l.name) }); map[i.number] = v.number;
  for (const c of i.thread.nodes) api('POST', `issues/${v.number}/comments`, { body: c.body });
}
for (const p of pulls) { const v = api('POST', 'pulls', { title: p.title, body: media(p.body, p.headRefName) + (p.number === 12 ? `\n\nCloses #${map[23]}` : ''), head: p.headRefName, base: 'main', draft: p.isDraft && process.env.DRAFTS === '1' }); map[p.number] = v.number; for (const c of p.thread.nodes) api('POST', `issues/${v.number}/comments`, { body: c.body }); }
writeFileSync(`${dir}/numbers.json`, JSON.stringify(map)); console.log(map);
