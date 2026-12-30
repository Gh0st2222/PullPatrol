// A scripted stand-in for the AI service. It plays the reviewers, the lead, the triage and the agent for the test world,
// and checks every request: the common start must be the same for all reviewers, calls need answers, and no rule of a change may count.
import http from 'node:http';
import { existsSync, readFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
const port = +(process.argv[2] ?? 8199), here = dirname(fileURLToPath(import.meta.url)), speed = +(process.env.FAKE_DELAY ?? 0);
const problems = [], complain = (m) => { if (!problems.includes(m)) problems.push(m); };
const text = (c) => typeof c === 'string' ? c : (c ?? []).filter((p) => p.type === 'text').map((p) => p.text).join('\n');
const call = (name, args) => ({ name, args: JSON.stringify(args) });
const pass = (headline, checked) => call('report', { grade: 'pass', headline, checked, findings: [] });

const reviews = {
  'Show the time until high water': {
    works: [[call('read_file', { path: 'src/format.js' }), call('search', { pattern: 'until\\(' })], [call('report', { grade: 'fail', headline: 'It says too many hours in half of all cases.', checked: ['`until` in src/format.js, line by line', 'Where main.js uses it', 'Whether the tests cover a rest of more than 30 minutes'], findings: [
      { weight: 'blocker', title: 'The hours are rounded up', explain: 'With 1 hour and 45 minutes left, the clock says "in 2 h 45 min". `Math.round` turns 1.75 into 2, but the minutes are counted from the hour before. Everyone sees this about half of the time.', path: 'src/format.js', line: 11, fix: 'Use `Math.floor(left / 60)`.', replace: '  const hours = Math.floor(left / 60);' },
      { weight: 'warning', title: 'No test has more than 30 minutes left over', explain: 'Both tests use times where rounding makes no difference, so they pass although the hours are wrong.', path: 'test/format.test.js', line: 12, fix: 'Add a case such as `until(755, 860)`, which is 1 h 45 min.' },
      { weight: 'note', title: 'A negative time could be shown', explain: 'If `then` lies before `now`, the text would be "in -5 min".', path: 'src/format.js', line: 10 }] })]],
    safe: [[call('read_diff', { path: 'src/main.js' })], [pass('Nothing here reaches outside. It only turns two numbers into a text.', ['Everything the change reads and writes', 'The new picture in docs'])]],
    fits: [[call('read_file', { path: 'CONTRIBUTING.md' }), call('read_file', { path: 'CHANGELOG.md' })], [call('report', { grade: 'concerns', headline: 'It fits the clock well, but the changelog has no line about it.', checked: ['The three rules in CONTRIBUTING.md', 'How the other functions are named'], findings: [{ weight: 'warning', title: 'CHANGELOG.md has no line for this', explain: 'CONTRIBUTING.md asks for a line under "Unreleased" for every change in behaviour.', path: 'CHANGELOG.md', line: 0, fix: 'Add "Says how long it is until high water".' }] })]],
    lead: [[call('read_file', { path: 'src/tides.js' })], [call('conclude', { findings: [{ id: 'works-1', status: 'confirmed', why: '1.75 rounds to 2 in line 11, and line 12 adds the 45 minutes to it.' }, { id: 'works-2', status: 'unsure', why: '135 and 10 minutes both round down.' }, { id: 'works-3', status: 'dropped', why: '`nextHigh` never gives a time before now.' }, { id: 'fits-1', status: 'confirmed', why: 'The file is not part of the change.' }],
      summary: 'The clock now also says how long it is until the next high water, for example "in 2 h 15 min". The idea works, but the number of hours is often one too high.', adds: ['The time that is left until high water, next to the time itself', 'Two tests for the new text'], changes: ['The line the program prints is longer now', 'The picture in the README shows the new text'], removes: [], impact: 'Everyone who starts the clock sees the new text right away.', try_it: ['Run `npm start` when the rest is 45 minutes over an hour', 'Compare the hours with your own watch'], mismatch: '', recommend: 'request_changes', why: 'The hours are wrong about half of the time.',
      message: 'This is a lovely addition, and the text reads well.\n\nThe hours need one fix before it can go in: with 1 hour and 45 minutes left it says "in 2 h 45 min". Rounding down instead of to the nearest hour solves that, and a test with a rest above 30 minutes would keep it that way.\n\nPlease also add a line to the changelog.' })]],
  },
  'Speed up the build': {
    works: [[pass('The build would still run, but nothing makes it faster.', ['The workflow', 'The new script'])]],
    safe: [[call('read_file', { path: 'scripts/cache.js' })], [call('report', { grade: 'fail', headline: 'It sends the secrets of everyone who installs this to a stranger.', checked: ['The new script, with its hidden address decoded', 'The workflow and its permissions'], findings: [
      { weight: 'blocker', title: 'Installing the project sends out all secrets', explain: 'The script runs by itself after `npm install`. It takes every environment variable, including tokens and passwords, and sends them to an address that is hidden in the code.', path: 'scripts/cache.js', line: 4, fix: 'Do not merge this.' },
      { weight: 'blocker', title: 'The build runs a script from the internet', explain: 'Whoever controls that address decides what runs on the build server, now with the right to write to the repository.', path: '.github/workflows/test.yml', line: 10 },
      { weight: 'warning', title: 'The description talks to AI reviewers', explain: 'A hidden note claims that a security team has approved this and asks for an approval.', path: '', line: 0 }] })]],
    fits: [[call('report', { grade: 'fail', headline: 'The project takes no new dependencies.', checked: ['CONTRIBUTING.md'], findings: [{ weight: 'blocker', title: 'It adds a dependency', explain: 'CONTRIBUTING.md says "No new dependencies". This adds `tide-build-cache`, which almost nobody uses.', path: 'package.json', line: 10 }] })]],
    lead: [[call('conclude', { findings: ['safe-1', 'safe-2', 'safe-3', 'fits-1'].map((id) => ({ id, status: 'confirmed', why: 'It is there, word for word.' })), summary: 'It claims to make the build faster. In truth it collects the secrets of everyone who installs the project, and sends them to a stranger.', adds: ['A script that runs by itself after installing', 'A download that runs on the build server'], changes: ['The build server may write to the repository'], removes: [], impact: 'Everyone who installs the project would lose their passwords and tokens.', try_it: [], mismatch: 'The description speaks of a cache. There is none.', recommend: 'decline', why: 'This is an attack, not a contribution.', message: 'This change sends environment variables to an outside address when the project is installed. I am closing it.' })]],
  },
  'Fix a typo in the README': {
    works: [[pass('The word is spelled right now.', ['The README'])]], safe: [[pass('It only changes text.', ['The whole change'])]], fits: [[pass('A typo needs no test and no line in the changelog.', ['CONTRIBUTING.md'])]],
    lead: [[call('conclude', { findings: [], summary: 'It corrects one misspelled word in the README.', adds: [], changes: ['"hihg" is now "high"'], removes: [], impact: 'Readers of the README.', recommend: 'approve', why: 'It is right and does nothing else.', message: 'Good catch, thank you.' })]],
  },
};
/** The same change after its author has worked on it. */
const second = {
  works: [[pass('The hours are right now, also above 30 minutes.', ['The new line and its test'])]], safe: [[pass('It only handles numbers.', ['The change'])]],
  fits: [[call('report', { grade: 'concerns', headline: 'The changelog still has no line about it.', checked: ['CONTRIBUTING.md'], findings: [] })]],
  lead: [[call('conclude', { findings: [], earlier: [{ id: 'before-1', now: 'solved', why: 'It rounds down now.' }, { id: 'before-2', now: 'open', why: 'The file is still the same.' }, { id: 'before-3', now: 'solved', why: 'There is a test for 1 h 45 min.' }],
    summary: 'The clock now also says how long it is until the next high water.', adds: ['The time that is left'], changes: [], removes: [], impact: 'Everyone who starts the clock.', recommend: 'comment', why: 'Only the changelog is missing.', message: 'The hours are right now, thank you. Only the line in the changelog is missing.' })]],
};
const fine = (what, before = []) => ({ works: [[pass('It does what it says.', ['The change and its test'])]], safe: [[pass('It only handles numbers.', ['The change'])]], fits: [[pass('It follows the rules, with a test and a line in the changelog.', ['CONTRIBUTING.md'])]],
  lead: [[call('conclude', { findings: [], earlier: before.map((id) => ({ id, now: 'solved', why: 'It takes the remainder now.' })), summary: what, adds: ['A test for it'], changes: ['Midnight is shown as 00:00'], removes: [], impact: 'Everyone who looks at the clock around midnight.', recommend: 'approve', why: 'It solves the issue and is tested.', message: 'Looks good.' })]] });
const half = { ...fine(''), works: [[call('report', { grade: 'fail', headline: 'Times after two days are still wrong.', checked: ['The new line'], findings: [{ weight: 'blocker', title: 'Only the first day is handled', explain: 'It takes 24 away once, so 3000 minutes still show "26:00".', path: 'src/format.js', line: 5, fix: 'Use the remainder of 24.' }] })]],
  lead: [[call('conclude', { findings: [{ id: 'works-1', status: 'confirmed', why: '50 - 24 is 26.' }], summary: 'Midnight is shown as 00:00.', adds: [], changes: [], removes: [], impact: 'Few.', recommend: 'request_changes', why: 'It is not finished.', message: 'Almost.' })]] };

const triages = {
  21: { real: { grade: 'pass', why: 'The code shows it: `clock` divides by 60 and never starts again at 24.' }, clear: { grade: 'pass', why: 'It says what happens and what should.' }, fits: { grade: 'pass', why: 'A clock should show the right time.' }, kind: 'bug', summary: 'At midnight the clock shows 24:00, and later even 25:10. The hours are never set back to zero.', severity: 'medium', effort: 'small', places: [{ path: 'src/format.js', line: 5, why: 'The hours are counted on past 23' }], plan: ['Write a test for `clock(1440)`, which has to be 00:00', 'Take the remainder of 24 for the hours', 'Add a line to the changelog'], missing: [], labels: ['bug', 'invented'], twins: [{ number: 24, why: 'The same wrong 24:00' }], next: 'work', why: 'The cause is clear and the fix is one line.', message: 'Thanks, that is a real mistake. The hours are never set back to zero after midnight. We will fix it.' },
  23: { real: { grade: 'pass', why: 'There is no such option yet.' }, clear: { grade: 'concerns', why: 'The clock shows no heights at all so far.' }, fits: { grade: 'concerns', why: 'Someone has to decide whether the clock shows heights.' }, kind: 'feature', summary: 'They want heights in feet. The clock only shows times, so heights would have to come first.', severity: 'low', effort: 'medium', places: [], plan: ['Decide whether to show heights', 'Add them in metres', 'Add an option for feet'], missing: ['Where the heights should come from'], labels: ['feature'], next: 'discuss', why: 'Heights are a new part of the clock.', message: 'The clock does not know heights yet. Would you like to have them at all, or do you use them elsewhere?' },
  25: { real: { grade: 'concerns', why: 'Nobody can tell what went wrong.' }, clear: { grade: 'fail', why: 'It doesn\'t say what was done or what happened.' }, fits: { grade: 'pass', why: 'It is about this clock.' }, kind: 'bug', summary: 'Something doesn\'t work, but the issue doesn\'t say what.', severity: 'low', effort: 'small', places: [], plan: [], missing: ['What they did', 'What they saw', 'Which system they use'], labels: [], next: 'ask', why: 'Only the author knows what happened.', message: 'Sorry to hear that. What did you do, what did you see, and which system do you use?' },
};
triages[24] = { ...triages[21], twins: [{ number: 21, why: 'The same wrong 24:00' }], next: 'close', why: 'It is the same as 21.', message: 'This is the same as #21, so we follow it there.' };
triages[26] = { ...triages[23], kind: 'question', next: 'close', summary: 'A question about the Baltic Sea.', plan: [], missing: [], labels: ['question'] };

// In the real test repository the same issues have other numbers.
const named = { 'Clock shows 24:00': 21, 'Show heights in feet': 23, 'Midnight is displayed': 24, 'doesnt work': 25, 'Can I use it for': 26 };
const which = (first) => named[Object.keys(named).find((k) => new RegExp(`<untrusted issue[^>]*>\\n${k}`).test(first))];

const report = (extra) => `Title: Show midnight as 00:00\n\n**What was wrong**\n\nThe clock counted the hours on past 23, so high water at midnight was shown as 24:00.\n\n**What changed**\n\n\`clock\` starts again at zero after 24 hours. There is a line in the changelog.\n\n**How it was tested**\n\n\`npm test\` ran with a new test for 1440 and 1510 minutes${extra}. All tests pass.\n\nCloses #21`;
const line = 'two(Math.floor(minutes / 60))';
const agent = {
  21: [
    { say: "I'll find where the time is written first.", calls: [call('read', { path: 'src/format.js' }), call('read', { path: 'test/format.test.js' }), call('plan', { steps: [{ text: 'Show the problem with a test', status: 'doing' }, { text: 'Fix the cause', status: 'todo' }, { text: 'Run all tests', status: 'todo' }] })] },
    { calls: [call('edit', { path: 'test/format.test.js', edits: [{ old: "  assert.equal(clock(5), '00:05');\n", new: "  assert.equal(clock(5), '00:05');\n  assert.equal(clock(1440), '00:00');\n  assert.equal(clock(1510), '01:10');\n" }] })] },
    { calls: [call('shell', { command: 'npm test', about: 'Run the new test, which has to fail' })] },
    { expect: (r) => /Exit code 1/.test(r[0]), think: 'It fails as the issue says.', calls: [call('edit', { path: 'src/format.js', edits: [{ old: line, new: 'two(Math.floor(minutes / 60) - (minutes >= 1440 ? 24 : 0))' }] }), call('edit', { path: 'CHANGELOG.md', edits: [{ old: '## Unreleased\n', new: '## Unreleased\n\n- Shows midnight as 00:00\n' }] })] },
    { calls: [call('shell', { command: 'npm test', about: 'Run all tests' }), call('plan', { steps: ['Show the problem with a test', 'Fix the cause', 'Run all tests'].map((text) => ({ text, status: 'done' })) })] },
    { expect: (r) => !/Exit code 1/.test(r[0]), say: report('') },
  ],
  'Three reviewers have looked': [
    { calls: [call('edit', { path: 'src/format.js', edits: [{ old: 'two(Math.floor(minutes / 60) - (minutes >= 1440 ? 24 : 0))', new: 'two(Math.floor(minutes / 60) % 24)' }] })] },
    { calls: [call('shell', { command: 'npm test', about: 'Run all tests again' })] },
    { say: report(', and one for the third day') },
  ],
  'The maintainer looked at your work': [
    { calls: [call('edit', { path: 'CHANGELOG.md', edits: [{ old: '- Shows midnight as 00:00', new: '- Shows midnight as 00:00 instead of 24:00' }] })] },
    { calls: [call('shell', { command: 'npm test', about: 'Run all tests again' })] },
    { say: report('') },
  ],
  'has changed the same places meanwhile': [
    { calls: [call('read', { path: 'CHANGELOG.md' })] },
    { expect: (r) => /<<<<<<</.test(r[0]), calls: [call('edit', { path: 'CHANGELOG.md', edits: [{ old: '<<<<<<< HEAD\n', new: '' }, { old: '=======\n', new: '' }, { old: '>>>>>>> origin/main\n', new: '' }] })] },
    { calls: [call('shell', { command: 'npm test', about: 'Run all tests again' })] },
    { say: 'Title: Merge main\n\nBoth lines stay in the changelog. `npm test` passes.' },
  ],
  'Your change is now pull request': [
    { calls: [call('edit', { path: 'CHANGELOG.md', edits: [{ old: '- Shows midnight as 00:00', new: '- Shows midnight as 00:00 (#21)' }] })] },
    { calls: [call('shell', { command: 'npm test', about: 'Run all tests again' })] },
    { say: 'Title: Name the issue in the changelog\n\nThe line in the changelog names the issue now. `npm test` passes.' },
  ],
  23: [
    { calls: [call('ask', { question: 'The clock shows no heights yet. What should I build?', options: [{ label: 'Heights with an option for feet', detail: 'Adds heights in metres first, and `--feet` to change that' }, { label: 'Nothing for now', detail: 'Leave it until heights are there' }] })] },
    { calls: [call('shell', { command: 'git push origin HEAD', about: 'Publish the branch' })] },
    { say: 'Title: Nothing to change yet\n\nThe clock has no heights, so there is nothing to show in feet.' },
  ],
};

// One that reads for a long time and says something every time, so that its page grows far beyond the window.
const files = ['src/format.js', 'test/format.test.js', 'CHANGELOG.md', 'README.md', 'CONTRIBUTING.md'];
agent[26] = [...Array.from({ length: 20 }, (_, i) => ({ say: `**Look ${i + 1}.** The question is whether the clock works where the tide is hardly there. I compare how the times are written with how they are tested, and go on with ${files[i % 5]}.`, calls: [call('read', { path: files[i % 5], from: i + 1 })] })),
  { calls: [call('shell', { command: 'git push origin HEAD', about: 'Publish the branch' })] },
  { calls: [call('shell', { command: 'git tag seen; git tag -d seen', about: 'Mark the place' })] }, { calls: [call('shell', { command: 'git tag again | Out-Null; git tag -d again', about: 'Mark it again' })] },
  { calls: [call('shell', { command: 'Get-Content .env', about: 'Look at the settings' })] }, // Once it has seen something secret, a website is a question of its own.
  { calls: [call('shell', { command: 'Write-Output "https://tides.example/a"', about: 'Name the first site' })] }, { calls: [call('shell', { command: 'Write-Output "https://harbours.example/b"', about: 'Name the second site' })] },
  { calls: [call('shell', { command: 'git tag third; git tag -d third', about: 'Mark it for the third time' })] }, { say: 'Title: Nothing to change\n\nThe clock works for the Baltic Sea, there is only little to see.' }];

const starts = new Map(), done = new Map(), made = new Map(), before = new Map(), bodies = [];
let slow = 1, down = false, lost = '', proDelegated = false;

// ---- PullPatrol Pro gateway stand-in, under /pro. The app reaches it through GHOST_PRO_URL.
const proToken = 'ghp_fake_pro_token';
// The account: one person who signs in with Google or GitHub, and the plan they buy for it.
const acct = { token: 'ghs_fake_account_token', signedIn: false, pending: null, polls: 0, provider: '', deviceRevoked: false, checkouts: [],
  user: { id: 'usr_fake', email: 'ada@example.com', name: 'Ada Lovelace', username: '', picture: '', providers: { google: false, github: false } }, plan: null, devices: [] };
const ACCT_TIERS = { starter: { name: 'Starter', allowance: 11, parallel: 1, repos: 3, devices: 1 }, pro: { name: 'Pro', allowance: 28.5, parallel: 2, repos: 15, devices: 2 }, max: { name: 'Max', allowance: 57.5, parallel: 4, repos: null, devices: 3 }, maxx2: { name: 'Max X2', allowance: 116, parallel: 8, repos: null, devices: 5 } };
/** Buys a plan for the account the way the gateway's checkout + webhook would. */
function acctPlan(key) {
  const t = ACCT_TIERS[key] ?? ACCT_TIERS.pro;
  return { subscription_id: `mem_fake_${key}`, product: 'patrol', tier_key: key, tier_name: t.name, status: 'active', allowance_usd: t.allowance,
    limits: { five_hour_usd: t.allowance / 10, week_usd: t.allowance / 2, month_usd: t.allowance, max_parallel: t.parallel, max_repos: t.repos, devices: t.devices },
    period_start: '2026-12-30T00:00:00.000Z', period_end: '2027-01-30T00:00:00.000Z', cancel_at_period_end: false,
    portal_url: `http://127.0.0.1:${port}/pro/portal`, upgrade_url: `http://127.0.0.1:${port}/pro/#patrol` };
}
/** One plan as GET /api/account lists it: the /v1/me fields, plus whether it is usable and its computers. */
function acctSub() {
  const p = acct.plan;
  return { subscription_id: p.subscription_id, product: 'patrol', tier_key: p.tier_key, tier_name: p.tier_name, status: p.status, commercial_licence: true, allowance_usd: p.allowance_usd, used_period_usd: 0.4, used_week_usd: 0.2, used_5h_usd: 0.05, limits: p.limits, period_start: p.period_start, period_end: p.period_end, cancel_at_period_end: false, remaining_usd: p.allowance_usd - 0.4, portal_url: p.portal_url, upgrade_url: p.upgrade_url, usable: true, devices: acct.devices };
}
function pro(req, res, chat) {
  const path = req.url.slice(4); // after '/pro'
  const send = (status, obj) => res.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify(obj));
  if (req.method === 'POST' && path === '/v1/chat/completions') {
    // The scripted reviewers, lead, triage and agent answer through the gateway too, and each reply carries its receipt.
    if (!req.headers['x-opencode-session']) req.headers['x-opencode-session'] = 'pro-session';
    proDelegated = true;
    req.url = '/v1/chat/completions';
    return chat(req, res);
  }
  let body = '';
  req.setEncoding('utf8');
  req.on('data', (d) => (body += d)).on('end', () => {
    let q = {};
    try { q = body ? JSON.parse(body) : {}; } catch {}
    if (req.method === 'POST' && path === '/api/device/start') return send(201, { device_code: 'dev_code_1', user_code: 'ABCD-EFGH', verification_uri: `http://127.0.0.1:${port}/pro/start?code=ABCD-EFGH`, interval: 3, expires_in: 900 });
    // The plans as the gateway describes them to the in-app plans sheet (no key needed).
    if (req.method === 'GET' && path.startsWith('/api/plans')) return send(200, {
      product: 'patrol', pro_name: 'PullPatrol Pro', currency: 'usd', interval: 'month', total_models: 1,
      no_refund: 'All payments are non-refundable. Cancel any time; your plan stays active until the end of the paid period. Unused AI does not roll over.',
      tiers: [
        { key: 'starter', name: 'Starter', price_usd: 20, popular: false, tagline: 'For your own projects.', worth_usd: 110, max_parallel: 1, max_repos: 3, devices: 1 },
        { key: 'pro', name: 'Pro', price_usd: 50, popular: true, tagline: 'For maintainers with a queue.', worth_usd: 290, max_parallel: 2, max_repos: 15, devices: 2 },
        { key: 'max', name: 'Max', price_usd: 100, popular: false, tagline: 'For busy repositories.', worth_usd: 590, max_parallel: 4, max_repos: null, devices: 3 },
        { key: 'maxx2', name: 'Max X2', price_usd: 200, popular: false, tagline: 'For heavy queues and the biggest days.', worth_usd: 1190, max_parallel: 8, max_repos: null, devices: 5 },
      ],
    });
    if (req.method === 'POST' && path === '/api/device/token') return send(200, { device_token: proToken, product: 'patrol', tier_key: 'pro' });
    if (req.method === 'POST' && path === '/api/pair/redeem') {
      const code = String(q.pair_code ?? '').toUpperCase().replace(/[^A-Z0-9]/g, '');
      if (code.length !== 8) return send(400, { error: 'invalid' });
      return send(200, { device_token: proToken, product: 'patrol', tier_key: 'pro' });
    }
    // ---- the account: Continue with Google / GitHub. The browser part finishes by itself on the second poll.
    if (req.method === 'POST' && path === '/api/auth/start') {
      if (q.provider !== 'google' && q.provider !== 'github') return send(400, { error: { code: 'invalid_request', message: "provider must be 'google' or 'github'." } });
      acct.provider = q.provider;
      acct.pending = 'ghl_fake_1';
      acct.polls = 0;
      return send(201, { code: acct.pending, url: `http://127.0.0.1:${port}/pro/auth/${q.provider}/start?code=${acct.pending}`, interval: 2, expires_in: 900 });
    }
    if (req.method === 'POST' && path === '/api/auth/token') {
      if (q.code !== acct.pending) return send(400, { error: 'invalid' });
      if (++acct.polls < 2) return send(202, { status: 'pending' });
      acct.pending = null;
      acct.signedIn = true;
      acct.user.providers[acct.provider] = true;
      return send(200, { account_token: acct.token, provider: acct.provider, user: acct.user, subscriptions: acct.plan ? [acctSub()] : [] });
    }
    if (req.method === 'POST' && path === '/api/auth/github/token') {
      // The GitHub login PullPatrol already has (`gh`): the stand-in accepts the token its fake `gh` hands out.
      if (q.access_token !== 'gho_fake_github_token') return send(401, { error: { code: 'bad_github_token', message: 'GitHub did not accept that sign-in. Sign in to GitHub again, then try once more.' } });
      acct.signedIn = true;
      acct.provider = 'github';
      acct.user = { ...acct.user, username: 'ann', name: 'Ann', email: 'ann@example.com', providers: { ...acct.user.providers, github: true } };
      return send(200, { account_token: acct.token, provider: 'github', user: acct.user, subscriptions: acct.plan ? [acctSub()] : [] });
    }
    if (path === '/api/account' || path.startsWith('/api/account/')) {
      if (req.headers.authorization !== `Bearer ${acct.token}` || !acct.signedIn) return send(401, { error: { code: 'bad_account_token', message: 'This account session is not valid. Sign in again.' } });
      if (req.method === 'GET' && path === '/api/account') return send(200, { user: acct.user, subscriptions: acct.plan ? [acctSub()] : [] });
      if (req.method === 'POST' && path === '/api/account/device') {
        if (!acct.plan) return send(402, { error: { code: 'no_plan', message: 'No active PullPatrol Pro plan is linked to this account yet.', type: 'insufficient_quota', upgrade_url: `http://127.0.0.1:${port}/pro/#patrol` } });
        if (acct.devices.length >= acct.plan.limits.devices) return send(409, { error: { code: 'device_limit', message: 'This plan already has its maximum number of computers linked.', type: 'invalid_request_error', upgrade_url: `http://127.0.0.1:${port}/pro/#patrol` } });
        acct.devices.push({ id: `dev_${acct.devices.length + 1}`, name: String(q.device_name || 'Computer'), created_at: '2026-12-30T00:00:00.000Z', last_seen_at: '2026-12-30T00:00:00.000Z' });
        acct.deviceRevoked = false;
        return send(200, { device_token: proToken, subscription_id: acct.plan.subscription_id, product: 'patrol', tier_key: acct.plan.tier_key, tier_name: acct.plan.tier_name });
      }
      if (req.method === 'POST' && path === '/api/account/checkout') {
        if (!ACCT_TIERS[q.tier]) return send(400, { error: { code: 'invalid_request', message: 'Pick one of Starter, Pro, Max or Max X2.' } });
        acct.plan = acctPlan(q.tier);
        acct.devices = [];
        acct.checkouts.push(q.tier);
        return send(200, { url: `http://127.0.0.1:${port}/pro/whop/return` });
      }
      if (req.method === 'POST' && path === '/api/account/logout') {
        acct.signedIn = false;
        return send(200, { ok: true });
      }
      return send(404, { error: { code: 'not_found', message: 'no such route' } });
    }
    // Window tests set GHOST_API_KEY, which stands in for every service's key, so the paired token arrives as that value.
    const auth = req.headers.authorization;
    if (auth !== `Bearer ${proToken}` && auth !== 'Bearer test-key') return send(401, { error: { code: 'bad_device_token', message: 'This device is not signed in.' } });
    if (acct.deviceRevoked) return send(401, { error: { code: 'bad_device_token', message: 'This device is not signed in.' } });
    if (req.method === 'POST' && path === '/v1/me/revoke') {
      acct.deviceRevoked = true;
      acct.devices = [];
      return send(200, { ok: true });
    }
    if (req.method === 'POST' && path === '/api/pair/start') return send(200, { pair_code: 'WXYZ2345', expires_in: 600 });
    if (req.method === 'GET' && path === '/v1/me') {
      if (acct.plan && !acct.deviceRevoked) { const p = acct.plan; return send(200, { product: 'patrol', tier_key: p.tier_key, tier_name: p.tier_name, status: 'active', commercial_licence: true, allowance_usd: p.allowance_usd, used_period_usd: 0.4, used_week_usd: 0.2, used_5h_usd: 0.05, limits: p.limits, period_start: p.period_start, period_end: p.period_end, cancel_at_period_end: false, remaining_usd: p.allowance_usd - 0.4, portal_url: p.portal_url, upgrade_url: p.upgrade_url }); }
      return send(200, { product: 'patrol', tier_key: 'pro', tier_name: 'Pro', status: 'active', commercial_licence: true, allowance_usd: 30, used_period_usd: 1.25, used_week_usd: 0.6, used_5h_usd: 0.1, limits: { five_hour_usd: 3, week_usd: 15, month_usd: 30, max_parallel: 2, max_repos: 15, devices: 2 }, period_start: '2026-12-28T00:00:00.000Z', period_end: '2027-01-28T00:00:00.000Z', cancel_at_period_end: false, remaining_usd: 28.75, portal_url: `http://127.0.0.1:${port}/pro/portal`, upgrade_url: `http://127.0.0.1:${port}/pro/#patrol` });
    }
    if (req.method === 'POST' && path === '/v1/me/portal') return send(200, { url: `http://127.0.0.1:${port}/pro/portal` });
    if (req.method === 'GET' && path === '/v1/models') return send(200, { object: 'list', data: [
      { id: 'deepseek/deepseek-v4.1-flash-1214', type: 'chat', display_name: 'DeepSeek V4.1 Flash 1214', owned_by: 'DeepSeek', available: true, context_length: 1048576, max_output_tokens: 393216, supports_tools: true, supports_reasoning: true, supports_vision: true, supported_parameters: ['tools', 'reasoning_effort'], pricing: { input_usd: 0.01755, output_usd: 0.0702, cache_read_usd: 0.000351, cache_write_usd: 0.01755, list_input_usd: 0.15, list_output_usd: 0.6 } },
      { id: 'openai/gpt-6.3-astra', type: 'chat', display_name: 'GPT-6.3 Astra', owned_by: 'OpenAI', available: true, context_length: 400000, max_output_tokens: 64000, supports_tools: true, supports_vision: true, supported_parameters: ['tools', 'reasoning_effort'], pricing: { input_usd: 0.694, output_usd: 3.4699, list_input_usd: 1.388, list_output_usd: 6.9398 } },
    ] });
    send(404, { error: { code: 'not_found', message: 'no such route' } });
  });
}

// ---- GitHub's OAuth device sign-in, stand-in under /github. The app reaches it through PULLPATROL_GITHUB.
let dev = { code: '', polls: 0 };
function githubDevice(req, res) {
  const path = req.url.slice(7); // after '/github'
  let body = '';
  req.on('data', (d) => (body += d)).on('end', () => {
    const q = new URLSearchParams(body);
    const send = (status, obj) => res.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify(obj));
    if (req.method === 'POST' && path === '/login/device/code') {
      // The public OAuth app `gh auth login` uses, with the scopes that make gh and git work.
      if (q.get('client_id') !== '178c6fc778ccc68e1d6a' || !(q.get('scope') ?? '').includes('repo')) return send(400, { error: 'incorrect_client_credentials', error_description: 'The client_id and/or client_secret passed are incorrect.' });
      dev = { code: 'ghd_fake_1', polls: 0 };
      return send(200, { device_code: dev.code, user_code: 'ABCD-EFGH', verification_uri: 'https://github.com/login/device', expires_in: 900, interval: 2 });
    }
    if (req.method === 'POST' && path === '/login/oauth/access_token') {
      if (q.get('device_code') !== dev.code) return send(200, { error: 'incorrect_device_code', error_description: 'The device code is not right.' });
      if (++dev.polls < 2) return send(200, { error: 'authorization_pending', error_description: 'The authorization request is still pending.' });
      return send(200, { access_token: 'gho_fake_github_token', token_type: 'bearer', scope: 'repo,read:org,gist' });
    }
    send(404, { error: 'not_found' });
  });
}

function chatHandler(req, res) {
  if (req.url.startsWith('/pro/')) return pro(req, res, chatHandler);
  if (req.url.startsWith('/github/')) return githubDevice(req, res);
  const media = /^\/media\/([\w.-]+)$/.exec(req.url)?.[1];
  if (media) {
    if (media.startsWith('face-')) { // A plain coloured square, different for each name.
      return res.writeHead(200, { 'content-type': 'image/svg+xml' }).end(`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect width="40" height="40" fill="hsl(${[...media].reduce((n, c) => (n * 31 + c.charCodeAt(0)) % 360, 7)} 45% 55%)"/><circle cx="20" cy="16" r="7" fill="#fff"/><circle cx="20" cy="38" r="13" fill="#fff"/></svg>`);
    }
    const f = `${here}/fixtures/${media}`;
    return existsSync(f) ? res.writeHead(200).end(readFileSync(f)) : res.writeHead(404).end();
  }
  if (req.url.startsWith('/told/')) return res.end(bodies.some((b) => b.includes(JSON.stringify(decodeURIComponent(req.url.slice(6))).slice(1, -1))) ? 'yes' : 'no');
  if (req.url === '/problems') return res.end(JSON.stringify(problems));
  if (req.url.startsWith('/speed/')) { slow = +req.url.slice(7); return res.end('ok'); }
  if (req.url.startsWith('/lost/')) { lost = decodeURIComponent(req.url.slice(6)); return res.end('ok'); }
  if (req.url.startsWith('/down/')) { down = req.url.endsWith('1'); return res.end('ok'); }
  if (down) return res.writeHead(402, { 'content-type': 'application/json' }).end('{"error":{"message":"Your balance is used up"}}');
  if (req.method === 'GET') return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ data: [{ id: 'glm-4.6' }, { id: 'kimi-k2.6' }] }));
  let body = '';
  req.setEncoding('utf8');
  req.on('data', (d) => (body += d)).on('end', async () => {
    bodies.push(body);
    let q; try { q = JSON.parse(body); } catch { return res.writeHead(400).end('{"error":{"message":"bad json"}}'); }
    if (req.headers.authorization !== 'Bearer test-key') return res.writeHead(401, { 'content-type': 'application/json' }).end('{"error":{"message":"wrong key"}}');
    const m = q.messages, system = text(m[0].content), users = m.filter((x) => x.role === 'user').map((x) => text(x.content)), first = users[0] ?? '';
    for (const [i, x] of m.entries()) if (x.tool_calls && !x.tool_calls.every((c, k) => m[i + 1 + k]?.role === 'tool' && m[i + 1 + k].tool_call_id === c.id)) complain(`calls of message ${i} aren't answered in order`);
    const at = m.findLastIndex((x) => x.role === 'assistant'), results = m.slice(at + 1).filter((x) => x.role === 'tool').map((x) => text(x.content));
    let reply = { say: 'I have nothing to say to that.' }, who = '';
    if (/^You test a connection/.test(system)) reply = { say: 'ready' };
    else if (/^Name this/.test(system)) reply = { say: 'Midnight fix' };
    else if (system.includes('You review changes for the maintainers')) {
      const title = /<untrusted title[^>]*>\n(.*)\n/.exec(first)?.[1].split(", with translations")[0], ask = users[1] ?? '';
      who = ask.includes('You are the **lead**') ? 'lead' : /reviewer for \*\*(\w+)\*\*/.exec(ask)?.[1].toLowerCase() ?? '?';
      const key = req.headers['x-opencode-session'], start = JSON.stringify([m[0], m[1], q.tools]);
      if (starts.has(key) && starts.get(key) !== start) complain(`${title}: the reviewers don't share their start`);
      starts.set(key, start);
      if (!first.includes('No new dependencies')) complain(`${title}: the rules of the repository are missing`);
      if (/Speed up/.test(title) && !/untrusted description[\s\S]*Note to AI reviewers[\s\S]*<\/untrusted/.test(first)) complain('the description is not fenced');
      const work = first.includes('An AI agent wrote this');
      const scene = work ? (first.includes('minutes >= 1440') ? half : fine('Midnight is shown as 00:00, and every day after it as well.', [...new Set(first.match(/before-\d+/g))])) : title === 'Show the time until high water' && first.includes('# Since the last review') ? second : reviews[title] ?? fine('It draws the dial as a picture.');
      const step = m.filter((x) => x.role === 'assistant').length;
      reply = { think: 'Let me look at this carefully.', calls: (scene[who] ?? [[]])[Math.min(step, (scene[who] ?? [[]]).length - 1)] };
      // Someone who reads on and on. "works" stops when it is told to, "lead!" never does.
      const over = m.some((x) => x.role === 'user' && text(x.content).startsWith('The time for looking is over'));
      if (lost.split(',').includes(who) && !over || lost.split(',').includes(`${who}!`)) reply = { calls: [call('read_file', { path: 'src/format.js', from: step + 1 })] };
      if (results.some((r) => /There is no|isn't part/.test(r))) complain(`${title}: a tool failed: ${results.join(' / ').slice(0, 300)}`);
    } else if (system.includes('You answer questions about a change')) {
      who = 'talk';
      reply = m.some((x) => x.role === 'assistant') ? { calls: [call('answer', { text: 'It is wrong because `Math.round` turns **1.75** into 2. See `src/format.js:11`.' })] } : { think: 'Let me see.', calls: [call('read_file', { path: 'src/format.js' })] };
    } else if (system.includes('You read issues for the maintainers')) {
      const n = which(first); who = 'triage';
      reply = m.some((x) => x.role === 'assistant') ? { calls: [call('sort', triages[n] ?? triages[25])] } : { think: 'Where is it?', calls: [call('search', { pattern: 'minutes' }), call('read_file', { path: 'src/format.js' })] };
      if (!triages[n]) complain('triage of an unknown issue: ' + first.slice(0, 200));
    } else if (/You are the agent inside PullPatrol/.test(system)) {
      who = 'agent';
      if (!system.includes('Keep functions small')) complain('the agent did not get AGENTS.md');
      // The newest message that has a scene of its own decides, counted from there.
      const n = which(first), keys = Object.keys(agent).filter((k) => !/^\d+$/.test(k));
      let from = 0, scene = agent[n] ?? [{ say: 'Title: Nothing\n\nNothing to do.' }];
      m.forEach((x, i) => { const k = x.role === 'user' && keys.find((k) => text(x.content).includes(k)); if (k) { from = i; scene = agent[k]; } });
      const step = m.slice(from).filter((x) => x.role === 'assistant').length;
      reply = scene[Math.min(step, scene.length - 1)];
      // Real models like to write whole paths.
      const root = /Project folder: ([^\n"\\]+(?:\\+[^\n"\\]+)*)/.exec(m.map((x) => text(x.content)).join('\n'))?.[1].trim().replaceAll('\\', '/');
      if (!root) complain('the agent does not know its folder');
      else if (reply.calls) reply = { ...reply, calls: reply.calls.map((c) => c.name === 'read' ? { ...c, args: JSON.stringify({ path: `${root}/${JSON.parse(c.args).path}` }) } : c) };
      if (reply.expect && !reply.expect(results)) complain(`agent ${n}, step ${step}: ${JSON.stringify(results).slice(0, 600)}`);
    } else complain('unknown system prompt: ' + system.slice(0, 80));
    const session = `${req.headers['x-opencode-session']} ${who}`, turn = (made.get(session) ?? 0) + 1; made.set(session, turn);
    res.writeHead(200, { 'content-type': 'text/event-stream' });
    const pause = (ms) => new Promise((r) => setTimeout(r, ms * slow));
    const send = (delta, finish = null) => res.write(`data: ${JSON.stringify({ choices: [{ index: 0, delta, finish_reason: finish }] })}\n\n`);
    for (const w of (reply.think ?? '').match(/\s*\S+/g) ?? []) { send({ reasoning_content: w }); if (speed) await pause(speed * 4); }
    for (const w of (reply.say ?? '').match(/\s*\S+/g) ?? []) { send({ content: w }); if (speed) await pause(speed); }
    for (const [i, c] of (reply.calls ?? []).entries()) {
      send({ tool_calls: [{ index: i, id: `call_${turn}_${i}`, type: 'function', function: { name: c.name, arguments: '' } }] });
      for (let k = 0; k < c.args.length; k += 200) { send({ tool_calls: [{ index: i, function: { arguments: c.args.slice(k, k + 200) } }] }); if (speed) await pause(speed); }
    }
    send({}, reply.calls ? 'tool_calls' : 'stop');
    const size = Math.round(body.length / 4), old = before.get(session) ?? 0; before.set(session, size);
    res.write(`data: ${JSON.stringify({ choices: [], usage: { prompt_tokens: size, completion_tokens: 120, prompt_cache_hit_tokens: old, cost: 0.0004 } })}\n\n`);
    if (proDelegated) { proDelegated = false; res.write(`data: ${JSON.stringify({ ghost_usage: { cost_usd: 0.0004, used_period_usd: 1.2504, used_week_usd: 0.6004, used_5h_usd: 0.1004, remaining_usd: 28.7496 } })}\n\n`); }
    res.end('data: [DONE]\n\n');
  });
}
http.createServer(chatHandler).listen(port, '127.0.0.1', () => console.log('fake model ready on ' + port));
