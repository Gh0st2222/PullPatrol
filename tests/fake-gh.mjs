// Stands in for GitHub's `gh`. What it knows is in gh.json in PullPatrol's folder, and every call that changes something is noted in gh.log.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
const home = process.env.PULLPATROL_HOME, args = process.argv.slice(2);
const no = (text, body) => { if (body) process.stdout.write(JSON.stringify(body)); console.error(text); process.exit(1); };
const say = (v) => { process.stdout.write(typeof v === 'string' || Buffer.isBuffer(v) ? v : JSON.stringify(v)); };
if (args[0] === '--version') { say('gh version 2.0.0 (stand-in)\n'); process.exit(0); }
if (args[0] !== 'api' && args[0] !== 'auth') no('unknown: ' + args.join(' '));
// Several calls come at once. Whoever changes something holds this folder meanwhile.
const lock = `${home}/gh.lock`, nap = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
for (let i = 0; ; i++) try { mkdirSync(lock); break; } catch { if (i > 400 && existsSync(lock) && Date.now() - statSync(lock).mtimeMs > 5000) rmSync(lock, { recursive: true, force: true }); nap(15); }
process.on('exit', () => rmSync(lock, { recursive: true, force: true }));
const w = JSON.parse(readFileSync(`${home}/gh.json`, 'utf8'));
const save = () => writeFileSync(`${home}/gh.json`, JSON.stringify(w));
// The login `gh` keeps: `auth token` hands the token out while there is one, and `auth logout` removes it and signs out.
if (args[0] === 'auth') {
  if (args[1] === 'token') { if (w.signedOut || !w.token) no('You are not logged into any GitHub hosts. To log in, run: gh auth login'); say(w.token + '\n'); process.exit(0); }
  if (args[1] === 'login') { if (!args.includes('--with-token')) no('interactive login is not supported by the stand-in'); const t = readFileSync(0, 'utf8').trim(); if (!t) no('no token on standard input'); w.token = t; delete w.signedOut; save(); console.error('✓ Logged in as ' + w.viewer); process.exit(0); }
  if (args[1] === 'setup-git') { say(''); process.exit(0); }
  if (args[1] === 'logout') { if (w.signedOut) no('not logged in to github.com'); delete w.token; w.signedOut = true; save(); console.error('Logged out of github.com'); process.exit(0); }
  no('unknown: ' + args.join(' '));
}
const input = args.includes('--input') ? JSON.parse(readFileSync(0, 'utf8')) : undefined;
if (w.offline && args[1] === 'graphql') no('error connecting to api.github.com');
if (w.signedOut) no('To get started with GitHub CLI, please run:  gh auth login');
if (args[1] === 'user') { nap(+(process.env.FAKE_GH_USER ?? 0)); say(args.includes('--jq') ? w.viewer + '\n' : { login: w.viewer }); process.exit(0); }
const page = (items, v) => { const at = +(v.a ?? 0), size = w.size ?? 50; return { totalCount: items.length, pageInfo: { hasNextPage: at + size < items.length, endCursor: String(at + size) }, nodes: items.slice(at, at + size) }; };

// What is pushed to a branch shows up in its pull request.
const git = (...a) => execFileSync('git', ['-C', w.bare, ...a], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], maxBuffer: 1e8 }).trim();
for (const p of w.pulls.filter((p) => p.number >= 40 && !p.still && p.state === 'OPEN')) try { const sha = git('rev-parse', `refs/heads/${p.headRefName}`); if (sha !== p.headRefOid) { git('update-ref', `refs/pull/${p.number}/head`, sha); p.headRefOid = sha; p.updatedAt = new Date().toISOString().replace(/\.\d+/, ''); save(); } } catch {}
// Which commits a pull request has. Asked for once for each version, because every question starts Git.
for (const p of w.pulls.filter((p) => !p.still && p.log?.of !== p.headRefOid)) { let nodes = []; try { nodes = git('log', '--reverse', '-20', '--format=%H%x09%cI%x09%an%x09%s', `refs/heads/main..${p.headRefOid}`).split('\n').filter(Boolean).map((l) => { const [oid, committedDate, name, messageHeadline] = l.split('\t'); return { commit: { oid, committedDate, messageHeadline, author: { name, user: null } } }; }); } catch {} p.log = { of: p.headRefOid, nodes }; p.recent = { nodes }; p.commits.totalCount = nodes.length || 1; save(); }
for (const p of w.pulls) { p.opinions ??= { nodes: [] }; p.newest = { nodes: (p.thread?.nodes ?? []).slice(-1) }; }
for (const p of w.pulls) { p.solves = p.closingIssuesReferences; const c = p.commits.nodes[0]?.commit?.statusCheckRollup, all = p.last?.nodes[0]?.commit?.statusCheckRollup?.contexts?.nodes; if (c && all) c.contexts = { checkRunCount: all.length, checkRunCountsByState: Object.entries(Object.groupBy(all, (x) => x.conclusion ?? x.status)).map(([state, l]) => ({ state, count: l.length })), statusContextCount: 0, statusContextCountsByState: [] }; }
const issue = (i) => ({ ...i, newest: { nodes: i.thread.nodes.slice(-1) } });

if (args[1] === 'graphql') {
  const { query: q, variables: v } = input;
  const many = [...q.matchAll(/(r\d+):repository\(owner:"([^"]+)",name:"([^"]+)"\)/g)];
  if (many.length) {
    const open = (l) => l.filter((x) => x.state === 'OPEN').slice(0, 50);
    say({ data: Object.fromEntries(many.map(([, id, o, n]) => { const r = w.repos.find((r) => r.nameWithOwner === `${o}/${n}`), here = r?.nameWithOwner === 'ann/tide-clock'; return [id, r ? { nameWithOwner: r.nameWithOwner, viewerPermission: r.viewerPermission, pullRequests: here ? page(w.pulls.filter((x) => x.state === 'OPEN'), {}) : { pageInfo: { hasNextPage: false }, nodes: w.others?.pulls ?? [] }, issues: { nodes: here ? open(w.issues).map(issue) : [] } } : null]; })) });
  } else if (q.includes('search(query')) {
    const words = v.q.split(/\s+/).filter((x) => !/^(repo|is|sort):/.test(x)).map((x) => x.toLowerCase());
    if (!v.q.startsWith('repo:ann/tide-clock ')) no('the search left the repository');
    say({ data: { search: page((v.q.includes('is:pr') ? w.pulls : w.issues.map(issue)).filter((x) => words.every((k) => `${x.title} ${x.body}`.toLowerCase().includes(k))), v) } });
  } else if (q.includes('checkSuites(')) {
    // Which checks haven't run: "held" are workflows that wait for an approval. An approved one runs.
    const tip = (p) => { const c = p.commits.nodes[0]?.commit?.statusCheckRollup, of = (name, k, conclusion) => ({ conclusion, workflowRun: { databaseId: p.number * 100 + k, event: 'pull_request', workflow: { name } } }); let files = p.touches ?? []; if (!p.touches) try { files = git('diff', '--name-only', `main...${p.headRefOid}`).split('\n').filter(Boolean); } catch {} return { ...p, files: { totalCount: files.length, nodes: files.map((path) => ({ path })) }, tip: { nodes: [{ commit: { statusCheckRollup: c ?? null, checkSuites: { nodes: (p.held ?? []).map((h, k) => of(h, k, 'ACTION_REQUIRED')) } } }] } }; };
    const here = `${v.o}/${v.n}` === 'ann/tide-clock', open = here ? w.pulls.filter((p) => p.state === 'OPEN') : [];
    say({ data: { repository: v.i ? { pullRequest: tip(w.pulls.find((p) => p.number === v.i)) } : { pullRequests: page(open.map(tip), v) } } });
  } else if (q.includes('viewer{repositories')) say({ data: { viewer: { repositories: { nodes: w.repos } } } });
  else {
    const r = w.repos.find((r) => r.nameWithOwner.toLowerCase() === `${v.o}/${v.n}`.toLowerCase());
    if (!r) no('gh: Could not resolve to a Repository', { data: { repository: null }, errors: [{ message: `Could not resolve to a Repository with the name '${v.o}/${v.n}'.` }] });
    const here = r.nameWithOwner === 'ann/tide-clock', state = /states:\[(\w+)\]/.exec(q)?.[1];
    const which = [...q.matchAll(/p(\d+):pullRequest\(number:/g)].map((m) => +m[1]);
    const repository = which.length ? Object.fromEntries(which.map((n) => { const p = w.pulls.find((p) => p.number === n); let files = p?.touches ?? []; if (p && !p.touches) try { files = git('diff', '--name-only', `main...${p.headRefOid}`).split('\n').filter(Boolean); } catch {} return [`p${n}`, { files: { nodes: files.map((path) => ({ path })) } }]; }))
      : q.includes('pullRequest(number') ? { pullRequest: here && w.pulls.find((p) => p.number === v.i) || null }
      : q.includes('issue(number') ? { issue: here && w.issues.find((p) => p.number === v.i) || null }
      : q.includes('pullRequests(first') ? { pullRequests: page(here ? w.pulls.filter((p) => p.state === state) : [], v) }
      : q.includes('issues(first') ? { issues: page(here ? w.issues.filter((p) => p.state === state).map(issue) : [], v) } : r;
    say({ data: { viewer: { login: w.viewer }, repository } });
  }
  process.exit(0);
}

const method = args.includes('-X') ? args[args.indexOf('-X') + 1] : 'GET', path = args[1] === '-X' ? args[3] : args[1] === '-i' ? args[2] : args[1];
if (method !== 'GET') appendFileSync(`${home}/gh.log`, JSON.stringify({ method, path, input }) + '\n');
if (path.startsWith('repos/Gh0st2222/PullPatrol/')) w.release ? (say(w.release), process.exit(0)) : no('gh: Not Found (HTTP 404)', { message: 'Not Found' });
// The fork of somebody who isn't Ann.
const fork = `${w.viewer}/tide-clock`, forked = w.bare.replace('/ann/', `/${w.viewer}/`);
if (path === 'repos/ann/tide-clock/forks' && w.viewer !== 'ann') { if (!existsSync(forked)) execFileSync('git', ['clone', '-q', '--bare', w.bare, forked], { stdio: 'ignore' }); say({ full_name: fork }); process.exit(0); }
if (path.startsWith(`repos/${fork}/branches`) && existsSync(forked)) { say([{ name: 'main' }]); process.exit(0); }
// A team's repository: files that are only written with the version that was there before, and created once.
const sum = (x) => createHash('sha1').update(x).digest('hex'), room = w.room;
if (path === 'user/repos' && method === 'POST') { const name = `${w.viewer}/${input.name}`; w.room = { name, files: {}, members: [w.viewer], invited: [] }; w.repos.push({ ...w.repos[1], nameWithOwner: name, isPrivate: input.private, viewerPermission: 'ADMIN' }); save(); say({ full_name: name }); process.exit(0); }
if (path.startsWith('user/repos?')) { say((w.rooms ?? []).map((full_name) => ({ full_name, name: full_name.split('/')[1] }))); process.exit(0); }
if (path.startsWith('user/repository_invitations')) { if (method === 'PATCH') { w.invites = []; save(); say(''); } else say(w.invites ?? []); process.exit(0); }
if (/^repos\/ann\/tide-clock\/collaborators/.test(path)) { say((w.helpers ?? []).map((login) => ({ login, type: 'User' }))); process.exit(0); }
if (room && path.startsWith(`repos/${room.name}/`)) {
  const at = path.slice(`repos/${room.name}/`.length), file = decodeURIComponent(/^contents\/([^?]+)/.exec(at)?.[1] ?? '');
  if (at.startsWith('git/trees/')) {
    const tag = `"${sum(JSON.stringify(room.files))}"`;
    if (args.includes(`If-None-Match: ${tag}`)) { process.stdout.write('HTTP/2.0 304 Not Modified\r\n\r\n'); console.error('gh: HTTP 304'); process.exit(1); }
    say(`HTTP/2.0 200 OK\r\nEtag: ${tag}\r\n\r\n${JSON.stringify({ tree: Object.entries(room.files).map(([p, text]) => ({ path: p, type: 'blob', size: text.length, sha: sum(text) })) })}`);
  } else if (at.startsWith('git/blobs/')) say(Object.values(room.files).find((x) => sum(x) === at.slice(10)) ?? no('gh: Not Found (HTTP 404)', { message: 'Not Found' }));
  else if (file) {
    const old = room.files[file];
    if (method === 'GET') old === undefined ? no('gh: Not Found (HTTP 404)', { message: 'Not Found' }) : say({ sha: sum(old), content: Buffer.from(old).toString('base64').replace(/(.{60})/g, '$1\n') });
    if (old !== undefined && !input.sha) no('gh: Invalid request.\n\n"sha" wasn\'t supplied. (HTTP 422)', { message: 'Invalid request.\n\n"sha" wasn\'t supplied.' });
    if (input.sha && input.sha !== sum(old ?? '')) no(`gh: ${file} does not match ${input.sha} (HTTP 409)`, { message: `${file} does not match ${input.sha}` });
    if (method === 'DELETE') delete room.files[file]; else room.files[file] = Buffer.from(input.content, 'base64').toString();
    save(); say({ content: method === 'DELETE' ? null : { sha: sum(room.files[file]) } });
  } else if (/^collaborators\/(.+)$/.test(at) && method === 'PUT') { room.invited.push(at.split('/')[1]); save(); say({}); }
  else if (at.startsWith('collaborators')) say(room.members.map((login) => ({ login, type: 'User' })));
  else if (at.startsWith('invitations')) say(room.invited.map((login) => ({ invitee: { login, type: 'User' } })));
  else no('gh: Not Found (HTTP 404)', { message: 'Not Found' });
  process.exit(0);
}
const m = /^repos\/ann\/tide-clock\/(.+)$/.exec(path)?.[1] ?? no('gh: Not Found (HTTP 404)', { message: 'Not Found' });
const now = () => new Date().toISOString().replace(/\.\d+/, '');
const said = (text, more = {}) => ({ author: { login: w.viewer, avatarUrl: '' }, authorAssociation: 'OWNER', body: text, bodyHTML: `<p>${text}</p>`, createdAt: now(), url: `https://github.com/ann/tide-clock/issues/1#c${Date.now()}`, ...more });
let n;
if ((n = /^pulls\/(\d+)$/.exec(m)?.[1])) {
  const p = w.pulls.find((p) => p.number == n);
  if (args.join(' ').includes('.diff')) say(execFileSync('git', ['-C', w.bare, 'diff', '-M', '--binary', `main...${p.headRefOid}`], { maxBuffer: 1e8 }));
  else say({ head: { sha: p.headRefOid }, base: { sha: w.base }, state: p.state === 'OPEN' ? 'open' : 'closed' });
} else if ((n = /^pulls\/(\d+)\/reviews$/.exec(m)?.[1])) {
  const p = w.pulls.find((p) => p.number == n);
  if (p.viewerDidAuthor && input.event !== 'COMMENT') no('gh: Unprocessable Entity (HTTP 422)', { message: 'Unprocessable Entity', errors: ['Can not approve your own pull request'] });
  const state = { APPROVE: 'APPROVED', REQUEST_CHANGES: 'CHANGES_REQUESTED', COMMENT: 'COMMENTED' }[input.event];
  if (state !== 'COMMENTED') p.reviewDecision = state;
  const word = { state, submittedAt: now(), commit: { oid: input.commit_id ?? p.headRefOid } };
  p.viewerLatestReview = word;
  if (state !== 'COMMENTED') p.opinions.nodes = [...p.opinions.nodes.filter((o) => o.author.login !== w.viewer), { ...word, author: { login: w.viewer } }];
  for (const c of input.comments ?? []) if (!c.side || (c.start_line && c.start_line >= c.line)) no('gh: Unprocessable Entity (HTTP 422)', { message: 'Unprocessable Entity', errors: ['a remark stands on no line'] });
  p.reviews.nodes.push(said(input.body, { state, comments: { nodes: input.comments.map((c) => said(c.body, { path: c.path, line: c.line })) } })); p.updatedAt = now(); save();
  say({ html_url: p.url + '#pullrequestreview-1' });
} else if ((n = /^pulls\/(\d+)\/merge$/.exec(m)?.[1])) {
  const p = w.pulls.find((p) => p.number == n);
  if (p.headRefOid !== input.sha) no('gh: Head branch was modified (HTTP 409)', { message: 'Head branch was modified. Review and try the merge again.' });
  p.state = 'MERGED'; save(); say({ merged: true });
} else if ((n = /^compare\/(.+)\.\.\.(\w+)\?/.exec(m))) say({ merge_base_commit: { sha: git('merge-base', n[1], n[2]) } });
else if (/^actions\/jobs\/\d+\/logs$/.test(m)) say(['##[group]Run npm test', 'not ok 3 - changelog has a line', '##[error]Process completed with exit code 1.'].map((l) => `2026-12-26T10:00:00.0000000Z ${l}`).join('\n'));
else if ((n = /^actions\/runs\/(\d+)\/approve$/.exec(m)?.[1])) {
  const p = w.pulls.find((p) => p.number === Math.floor(n / 100));
  if (p.stubborn) no('gh: Forbidden (HTTP 403)', { message: 'Must have admin rights to Repository.' });
  p.approved = [...(p.approved ?? []), +n]; if (p.approved.length >= p.held.length) { p.held = []; p.commits.nodes = [{ commit: { statusCheckRollup: { state: 'PENDING' } } }]; p.updatedAt = now(); } save(); say({});
} else if (m.startsWith('pulls?state=open')) say([]);
else if ((n = /^git\/refs\/heads\/(.+)$/.exec(m)?.[1]) && method === 'DELETE') { try { git('update-ref', '-d', `refs/heads/${n}`); } catch {} say(''); }
else if (m === 'pulls' && method === 'POST') {
  const from = input.head.includes(':') ? forked : w.bare;
  if (from !== w.bare) git('fetch', '-q', from, `refs/heads/${input.head.split(':').pop()}`);
  const sha = execFileSync('git', ['-C', from, 'rev-parse', input.head.split(':').pop()], { encoding: 'utf8' }).trim();
  const like = structuredClone(w.pulls.find((p) => p.number === 15)), number = w.next++;
  w.pulls.unshift({ ...like, number, title: input.title, body: input.body, bodyHTML: `<p>${input.body}</p>`, isDraft: input.draft, headRefName: input.head, headRefOid: sha, author: { login: w.viewer, avatarUrl: '' }, viewerDidAuthor: true, labels: { nodes: [] }, url: `https://github.com/ann/tide-clock/pull/${number}`, updatedAt: now(), createdAt: now() });
  execFileSync('git', ['-C', w.bare, 'update-ref', `refs/pull/${number}/head`, sha]); save();
  say({ number, html_url: `https://github.com/ann/tide-clock/pull/${number}` });
} else if ((n = /^issues\/(\d+)/.exec(m)?.[1])) {
  const p = [...w.issues, ...w.pulls].find((p) => p.number == n), what = m.split('/')[2];
  if (what === 'comments') { const c = said(input.body); p.thread.nodes.push(c); p.comments.totalCount++; save(); say({ html_url: c.url }); }
  else if (what === 'labels') { const all = w.repos[0].labels.nodes; for (const l of input.labels) if (!p.labels.nodes.some((x) => x.name === l)) p.labels.nodes.push(all.find((x) => x.name === l)); save(); say([]); }
  else if (what === 'assignees') { if (!w.noAssign) p.assignees.nodes = input.assignees.map((login) => ({ login })); save(); say({ assignees: p.assignees.nodes }); }
  else if (method === 'PATCH') { if (input.state === 'open' && p.state === 'CLOSED' && p.wakes) p.held = ['build']; if (input.state) p.state = input.state.toUpperCase(); p.updatedAt = now(); save(); say({}); }
} else if ((n = /^contents\/(.+)\?ref=(\w+)$/.exec(m))) say(execFileSync('git', ['-C', w.bare, 'show', `${n[2]}:${decodeURIComponent(n[1])}`], { maxBuffer: 1e8 }));
else no('gh: Not Found (HTTP 404)', { message: 'Not Found' });
