// Stands in for GitHub's `gh`. What it knows is in gh.json in PullPatrol's folder, and every call that changes something is noted in gh.log.
import { execFileSync } from 'node:child_process';
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
const home = process.env.PULLPATROL_HOME, args = process.argv.slice(2);
const no = (text, body) => { if (body) process.stdout.write(JSON.stringify(body)); console.error(text); process.exit(1); };
const say = (v) => { process.stdout.write(typeof v === 'string' || Buffer.isBuffer(v) ? v : JSON.stringify(v)); };
if (args[0] === '--version') { say('gh version 2.0.0 (stand-in)\n'); process.exit(0); }
if (args[0] !== 'api') no('unknown: ' + args.join(' '));
// Several calls come at once. Whoever changes something holds this folder meanwhile.
const lock = `${home}/gh.lock`, nap = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
for (let i = 0; ; i++) try { mkdirSync(lock); break; } catch { if (i > 400 && existsSync(lock) && Date.now() - statSync(lock).mtimeMs > 5000) rmSync(lock, { recursive: true, force: true }); nap(15); }
process.on('exit', () => rmSync(lock, { recursive: true, force: true }));
const w = JSON.parse(readFileSync(`${home}/gh.json`, 'utf8'));
const save = () => writeFileSync(`${home}/gh.json`, JSON.stringify(w));
const input = args.includes('--input') ? JSON.parse(readFileSync(0, 'utf8')) : undefined;
if (w.offline && args[1] === 'graphql') no('error connecting to api.github.com');
if (w.signedOut) no('To get started with GitHub CLI, please run:  gh auth login');
if (args[1] === 'user') { say(args.includes('--jq') ? w.viewer + '\n' : { login: w.viewer }); process.exit(0); }
const page = (items, v) => { const at = +(v.a ?? 0), size = w.size ?? 50; return { totalCount: items.length, pageInfo: { hasNextPage: at + size < items.length, endCursor: String(at + size) }, nodes: items.slice(at, at + size) }; };

if (args[1] === 'graphql') {
  const { query: q, variables: v } = input;
  if (q.includes('viewer{repositories')) say({ data: { viewer: { repositories: { nodes: w.repos } } } });
  else {
    const r = w.repos.find((r) => r.nameWithOwner.toLowerCase() === `${v.o}/${v.n}`.toLowerCase());
    if (!r) no('gh: Could not resolve to a Repository', { data: { repository: null }, errors: [{ message: `Could not resolve to a Repository with the name '${v.o}/${v.n}'.` }] });
    const here = r.nameWithOwner === 'ann/tide-clock', state = /states:\[(\w+)\]/.exec(q)?.[1];
    const repository = q.includes('pullRequest(number') ? { pullRequest: here && w.pulls.find((p) => p.number === v.i) || null }
      : q.includes('issue(number') ? { issue: here && w.issues.find((p) => p.number === v.i) || null }
      : q.includes('pullRequests(first') ? { pullRequests: page(here ? w.pulls.filter((p) => p.state === state) : [], v) }
      : q.includes('issues(first') ? { issues: page(here ? w.issues.filter((p) => p.state === state) : [], v) } : r;
    say({ data: { viewer: { login: w.viewer }, repository } });
  }
  process.exit(0);
}

const method = args.includes('-X') ? args[args.indexOf('-X') + 1] : 'GET', path = args[1] === '-X' ? args[3] : args[1];
if (method !== 'GET') appendFileSync(`${home}/gh.log`, JSON.stringify({ method, path, input }) + '\n');
const m = /^repos\/ann\/tide-clock\/(.+)$/.exec(path)?.[1] ?? no('gh: Not Found (HTTP 404)', { message: 'Not Found' });
const now = () => new Date().toISOString().replace(/\.\d+/, '');
const said = (text, more = {}) => ({ author: { login: w.viewer, avatarUrl: '' }, authorAssociation: 'OWNER', body: text, bodyHTML: `<p>${text}</p>`, createdAt: now(), url: `https://github.com/ann/tide-clock/issues/1#c${Date.now()}`, ...more });
let n;
if ((n = /^pulls\/(\d+)$/.exec(m)?.[1])) {
  const p = w.pulls.find((p) => p.number == n);
  if (args.join(' ').includes('.diff')) say(execFileSync('git', ['-C', w.bare, 'diff', '-M', '--binary', `main...${p.headRefOid}`], { maxBuffer: 1e8 }));
  else say({ head: { sha: p.headRefOid }, state: p.state === 'OPEN' ? 'open' : 'closed' });
} else if ((n = /^pulls\/(\d+)\/reviews$/.exec(m)?.[1])) {
  const p = w.pulls.find((p) => p.number == n);
  if (p.viewerDidAuthor && input.event !== 'COMMENT') no('gh: Unprocessable Entity (HTTP 422)', { message: 'Unprocessable Entity', errors: ['Can not approve your own pull request'] });
  const state = { APPROVE: 'APPROVED', REQUEST_CHANGES: 'CHANGES_REQUESTED', COMMENT: 'COMMENTED' }[input.event];
  if (state !== 'COMMENTED') p.reviewDecision = state;
  p.reviews.nodes.push(said(input.body, { state, comments: { nodes: input.comments.map((c) => said(c.body, { path: c.path, line: c.line })) } })); p.updatedAt = now(); save();
  say({ html_url: p.url + '#pullrequestreview-1' });
} else if ((n = /^pulls\/(\d+)\/merge$/.exec(m)?.[1])) {
  const p = w.pulls.find((p) => p.number == n);
  if (p.headRefOid !== input.sha) no('gh: Head branch was modified (HTTP 409)', { message: 'Head branch was modified. Review and try the merge again.' });
  p.state = 'MERGED'; save(); say({ merged: true });
} else if (m === 'pulls' && method === 'POST') {
  const sha = execFileSync('git', ['-C', w.bare, 'rev-parse', input.head.split(':').pop()], { encoding: 'utf8' }).trim();
  const like = structuredClone(w.pulls.find((p) => p.number === 15)), number = w.next++;
  w.pulls.unshift({ ...like, number, title: input.title, body: input.body, bodyHTML: `<p>${input.body}</p>`, isDraft: input.draft, headRefName: input.head, headRefOid: sha, author: { login: w.viewer, avatarUrl: '' }, viewerDidAuthor: true, labels: { nodes: [] }, url: `https://github.com/ann/tide-clock/pull/${number}`, updatedAt: now(), createdAt: now() });
  execFileSync('git', ['-C', w.bare, 'update-ref', `refs/pull/${number}/head`, sha]); save();
  say({ number, html_url: `https://github.com/ann/tide-clock/pull/${number}` });
} else if ((n = /^issues\/(\d+)/.exec(m)?.[1])) {
  const p = [...w.issues, ...w.pulls].find((p) => p.number == n), what = m.split('/')[2];
  if (what === 'comments') { const c = said(input.body); p.thread.nodes.push(c); p.comments.totalCount++; save(); say({ html_url: c.url }); }
  else if (what === 'labels') { const all = w.repos[0].labels.nodes; for (const l of input.labels) if (!p.labels.nodes.some((x) => x.name === l)) p.labels.nodes.push(all.find((x) => x.name === l)); save(); say([]); }
  else if (what === 'assignees') { if (!w.noAssign) p.assignees.nodes = input.assignees.map((login) => ({ login })); save(); say({ assignees: p.assignees.nodes }); }
  else if (method === 'PATCH') { if (input.state) p.state = input.state.toUpperCase(); p.updatedAt = now(); save(); say({}); }
} else if ((n = /^contents\/(.+)\?ref=(\w+)$/.exec(m))) say(execFileSync('git', ['-C', w.bare, 'show', `${n[2]}:${decodeURIComponent(n[1])}`], { maxBuffer: 1e8 }));
else no('gh: Not Found (HTTP 404)', { message: 'Not Found' });
