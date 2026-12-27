// Writes THIRD-PARTY.txt: everything that is part of the finished program, and its licences. Usage: node tools/licences.mjs [check]
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
const run = (...a) => execFileSync(a[0], a.slice(1), { encoding: 'utf8', maxBuffer: 1e9, stdio: ['ignore', 'pipe', 'inherit'] });
const texts = (dir) => existsSync(dir) ? readdirSync(dir).filter((f) => /^(un)?licen[sc]e|^copying|^copyright|^notice/i.test(f)).sort().flatMap((f) => { try { return [readFileSync(join(dir, f), 'utf8').replace(/\r/g, '').trim()]; } catch { return []; } }) : [];
// The common texts, for crates that name a licence but ship without its text.
const plain = { MIT: (by) => `MIT License\n\nCopyright (c) ${by}\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.\n\nTHE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.` };

const parts = [], missing = [];
const meta = JSON.parse(run('cargo', 'metadata', '--format-version', '1', '--locked', '--filter-platform', 'x86_64-pc-windows-msvc'));
// Only what ends up in the program, not what builds or tests it. Macros are left in: their output is part of it.
const used = new Set(run('cargo', 'tree', '--locked', '-p', 'patrol-app', '-p', 'patrol-cli', '-e', 'normal', '--target', 'x86_64-pc-windows-msvc', '--prefix', 'none', '-f', '{p}').split('\n').map((l) => l.split(' ').slice(0, 2).join(' ')));
for (const p of meta.packages.filter((p) => p.source && used.has(`${p.name} v${p.version}`))) parts.push({ name: p.name, version: p.version, licence: p.license ?? 'see its text', from: p.repository ?? `https://crates.io/crates/${p.name}`, by: p.authors.map((a) => a.replace(/\s*<.*>/, '')).join(', ') || `the authors of ${p.name}`, texts: texts(dirname(p.manifest_path)) });
const ui = 'app/ui', lock = JSON.parse(readFileSync(`${ui}/package-lock.json`, 'utf8')).packages;
for (const [path, p] of Object.entries(lock)) {
  if (!path || p.dev || p.optional) continue;
  const own = JSON.parse(readFileSync(`${ui}/${path}/package.json`, 'utf8')), at = own.repository?.url ?? own.repository ?? own.homepage ?? '';
  parts.push({ name: path.replace(/^.*node_modules\//, ''), version: p.version, licence: p.license ?? own.license, from: String(at).replace(/^git\+|\.git$/g, ''), by: own.author?.name ?? own.author ?? `the authors of ${own.name}`, texts: texts(`${ui}/${path}`) });
}
parts.sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));

// The same text is printed once, with the names it belongs to.
const said = new Map();
for (const p of parts) {
  let t = p.texts;
  if (!t.length) { if (/MIT/.test(p.licence)) t = [plain.MIT(p.by)]; else missing.push(p); }
  for (const x of t) { const key = x.replace(/\s+/g, ' ').toLowerCase(); if (!said.has(key)) said.set(key, { text: x, of: [] }); said.get(key).of.push(`${p.name} ${p.version}`); }
}
// A crate without a text of its own gets the one of another crate with the same licence.
for (const p of missing) { const like = parts.find((o) => o !== p && o.texts.length && o.licence === p.licence) ?? parts.find((o) => o.texts.length === 1 && p.licence.split(/ OR |\//).includes(o.licence)); if (!like) throw new Error(`No licence text for ${p.name} (${p.licence})`); said.get(like.texts[0].replace(/\s+/g, ' ').toLowerCase()).of.push(`${p.name} ${p.version}`); }
const odd = parts.filter((p) => /GPL/.test(p.licence) && !/ OR |\//.test(p.licence)); if (odd.length) throw new Error('These do not go together with our licence: ' + odd.map((p) => p.name).join(', '));

const line = '='.repeat(100);
const mpl = parts.filter((p) => /MPL/.test(p.licence));
let out = `What PullPatrol is made of\n\nPullPatrol contains the ${parts.length} open-source parts below. Each stays under its own licence, whatever the licence of PullPatrol says.\nTheir texts follow after the list. Written by tools/licences.mjs.\n\nThe agent engine comes from Ghost, https://github.com/Gh0st2222/ghost-harness, by the same author and under the same licence as PullPatrol.\n`;
if (mpl.length) out += `\nThese are under the Mozilla Public License 2.0 and are used without changes. Their source is at the address behind each: ${mpl.map((p) => p.name).join(', ')}.\n`;
out += `\n${line}\n\n${parts.map((p) => `${p.name} ${p.version}\n    ${p.licence}, ${p.from}`).join('\n')}\n`;
for (const { text, of } of said.values()) out += `\n${line}\n${of.join(', ')}\n${line}\n\n${text}\n`;
if (process.argv[2] === 'check') { if (!existsSync('THIRD-PARTY.txt') || readFileSync('THIRD-PARTY.txt', 'utf8').replace(/\r/g, '') !== out) { console.error('THIRD-PARTY.txt is out of date. Run: node tools/licences.mjs'); process.exit(1); } }
else writeFileSync('THIRD-PARTY.txt', out);
console.log(`${parts.length} parts, ${said.size} texts, ${Math.round(out.length / 1024)} KB, ${missing.length} without a text of their own: ${missing.map((p) => `${p.name} (${p.licence})`).join(', ')}`);
