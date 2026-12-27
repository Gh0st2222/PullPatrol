// Two people look after the same repository: one sees what the other does, uses their review, and hands something over.
import { readFileSync } from 'node:fs';
const now = Date.now(), room = 'ann/pullpatrol-team';
/** What the PullPatrol of a teammate has written. */
const review = (p, more = {}) => ({ id: 'r9', repo: 'ann/tide-clock', number: p.number, title: p.title, base: '', head: p.headRefOid, started: now - 9e5, finished: now - 8e5, model: 'zen:big-model', state: 'done', step: '', error: '',
  axes: [['works', 'fail', 'The hours are rounded up, so it is wrong half of the time.'], ['safe', 'pass', 'Nothing here can do harm.'], ['fits', 'pass', 'It follows the project.']].map(([id, grade, headline]) => ({ id, grade, headline, state: 'done', checked: [], step: '', steps: 3, error: '' })),
  findings: [{ id: 'works-1', axis: 'works', weight: 'blocker', title: 'Hours are rounded up', explain: 'With 95 minutes left it says 2 h 35 min.', path: 'src/format.js', line: 11, end: 11, fix: 'Use Math.floor.', replace: null, status: 'confirmed', why: '' }],
  brief: { summary: 'Says how long it is until high water.', adds: ['A countdown'], changes: [], removes: [], impact: '', try_it: [], mismatch: '' }, verdict: { choice: 'request_changes', why: 'The countdown is wrong.', held: '' }, draft: 'Please round down.', files: 4, sent: [], ...more });
const person = (busy) => JSON.stringify({ name: 'piet', device: 'pc9', at: Date.now(), busy });
const busy = (kind, number, title, more = {}) => ({ id: `${kind}${number}`, kind, repo: 'ann/tide-clock', number, title, head: '', stage: 'run', since: Date.now() - 6e4, pull: 0, files: [], ...more });
export const options = { watch: 2, limit: 110, env: () => ({ PULLPATROL_TEAM: '1' }), book: { rooms: [{ name: room, repos: ['ann/tide-clock'] }], device: 'pc1' },
  world: (edit) => edit((w) => {
    const pull = (n) => w.pulls.find((p) => p.number === n);
    w.room = { name: room, members: ['ann', 'piet'], invited: ['zoe'], files: { 'pullpatrol.json': '{"format":1}',
      'people/piet/pc9.json': person([busy('review', 14, 'Speed up the build', { head: pull(14).headRefOid }), busy('agent', 23, 'Show heights in feet', { stage: 'working', files: ['src/format.js'] })]),
      [`reviews/ann__tide-clock/12/${pull(12).headRefOid}/piet.json`]: JSON.stringify(review(pull(12))),
      'notes/ann/n1.json': JSON.stringify({ from: 'piet', kind: 'issue', repo: 'ann/tide-clock', number: 26, title: 'Can I use it for the Baltic Sea?', text: 'You know the Baltic better than I do.', at: Date.now() - 6e5 }) } };
    w.repos.push({ ...w.repos[1], nameWithOwner: room });
    w.helpers = ['ann', 'piet', 'marlow'];
  }) };
export default async (t) => {
  const world = () => { let w; t.edit((x) => (w = x)); return w; }, file = (p) => { const f = world().room.files[p]; return f && JSON.parse(f); };

  await t.sees('The AI of piet is reading it', 30000); await t.click('Being reviewed', '.stage'); await t.sleep(120); t.check('what a teammate reviews is among what is being reviewed', await t.js("[...document.querySelectorAll('.rows .item')].map((i) => i.querySelector('.title').innerText).join()") === 'Speed up the build'); await t.shot('t1-list');
  await t.click('Your decision', '.stage'); await t.sees('AI: request changes, by piet'); await t.click('Show the time until', '.item .open'); await t.sees('Review by piet'); await t.sees('Hours are rounded up'); t.check('the review of a teammate is there, without one of the own', await t.has('Run my own review') && !(await t.told('Show the time until high water'))); await t.shot('t2-theirs');

  // The same version isn't read twice.
  await t.click('To review', '.stage'); await t.click('Speed up the build', '.item .open'); await t.sees('is reading this right now'); t.check('one sentence says how it stands', !(await t.has('Nobody has looked at it yet'))); await t.shot('t3-banner'); await t.click('Review', 'footer .btn'); await t.sees('Waits for the review of piet'); await t.shot('t4-waits');
  t.edit((w) => { const p = w.pulls.find((p) => p.number === 14); w.room.files['people/piet/pc9.json'] = person([busy('agent', 23, 'Show heights in feet', { stage: 'working' })]); w.room.files[`reviews/ann__tide-clock/14/${p.headRefOid}/piet.json`] = JSON.stringify(review(p, { findings: [], verdict: { choice: 'decline', why: 'It sends secrets away.', held: '' } })); });
  await t.sees("yours wasn't started", 20000); await t.sees('It sends secrets away.'); t.check('no review was paid for', !(await t.told('Speed up the build'))); await t.shot('t5-reused');

  // What is reviewed here is told to the others: first that it happens, and then what came out.
  await t.speed(3); await t.click('Fix a typo', '.item .open'); await t.sees('What the author says'); await t.click('Review', 'footer .btn'); await t.sees('Your AI is reading it');
  const head = world().pulls.find((p) => p.number === 15).headRefOid; let said; for (let i = 0; i < 60 && !(said = file('people/ann/pc1.json')?.busy ?? []).some((b) => b.number === 15 && b.stage === 'run' && b.head === head); i++) await t.sleep(150);
  t.check('the others see it', said?.some((b) => b.number === 15 && b.kind === 'review' && b.stage === 'run'), JSON.stringify(said)); t.check('and it is reserved', file(`claims/ann__tide-clock/15/${head}.json`)?.by === 'ann'); await t.speed(1);
  await t.sees('Reviewed', 60000); let mine; for (let i = 0; i < 60 && !(mine = file(`reviews/ann__tide-clock/15/${head}/ann.json`)); i++) await t.sleep(150);
  t.check('the result is shared, without what it cost', mine?.verdict && mine.usage.cost === 0 && mine.usage.input === 0 && !mine.step, JSON.stringify(mine ?? '').slice(0, 300)); for (let i = 0; i < 40 && file(`claims/ann__tide-clock/15/${head}.json`); i++) await t.sleep(150); t.check('and it is free again', !file(`claims/ann__tide-clock/15/${head}.json`));

  // What was handed over is in the inbox, with the words that came along.
  await t.key('i'); await t.sees('piet handed it to you'); t.check('with their words', await t.has('You know the Baltic better than I do.')); await t.shot('t6-inbox'); t.check('and Windows says it', t.notices().some((n) => n.title === 'piet handed something to you'), JSON.stringify(t.notices())); await t.click('Can I use it', '.item .open'); await t.sees('Done with it'); await t.shot('t7-handed'); await t.click('Done with it'); await t.until("!document.body.innerText.includes('handed')"); t.check('done is done for both', !file('notes/ann/n1.json'));
  // An agent of somebody else, and giving something away.
  await t.key('2'); await t.click('Being worked on', '.stage'); await t.sees('An agent of piet works on it'); await t.click('Show heights in feet', '.item .open'); await t.sees('An agent of piet works on this'); await t.click('Give to an agent', 'footer .btn'); await t.sees('works on #23 already'); await t.shot('t8-claim'); await t.key('Escape');
  await t.click('Hand over', '.title .btn'); await t.sees('Hand it to piet'); await t.type('Your agent has it anyway.'); await t.shot('t9-hand'); await t.click('Hand it to piet', '.btn'); await t.sees('#23 is with piet now'); await t.sees('You handed this to piet'); t.check('the list says it too', await t.js("[...document.querySelectorAll('.rows .item')].find((i) => i.innerText.includes('heights')).innerText.includes('With piet')")); await t.shot('t9-given'); const note = Object.entries(world().room.files).find(([p]) => p.startsWith('notes/piet/')); t.check('it is there for them', note && JSON.parse(note[1]).text === 'Your agent has it anyway.');
  await t.key('3'); await t.click("Your team's agents", '.stage'); await t.sees('piet: the agent is working'); await t.shot('t10-agents');

  // The page about it, and somebody new.
  await t.key(',', 2); await t.click('Team', 'nav button'); await t.sees('piet'); await t.sees("Invited, hasn't answered yet"); await t.sees('Agent on ann/tide-clock#23'); await t.shot('t11-settings'); await t.click('Invite', 'li .btn'); await t.sees('was asked on GitHub'); t.check('marlow was invited', world().room.invited.includes('marlow'));
  await t.click('Costs', 'nav button'); await t.sees("What it didn't have to cost this month"); await t.sees('Reviews of teammates used'); await t.shot('t12-saved');
  await t.click('Team', 'nav button'); await t.click('Leave the team'); await t.click('Leave', '.danger'); await t.sees('Make a team'); t.check('it leaves the repository alone', !!world().room.files['pullpatrol.json']); await t.key('Escape'); await t.key('1'); await t.click('All open', '.stage'); await t.until("!document.body.innerText.includes('by piet')"); t.check('without the team, its reviews are gone', true);
  // And a new one.
  await t.key(',', 2); await t.click('Team', 'nav button'); await t.click('Make a team'); await t.sees('A new team'); await t.shot('t13-make'); await t.click('Create the team'); await t.sees('(you)', 20000); t.check('a private repository was made', t.posted().some((p) => p.path === 'user/repos' && p.input.private === true)); t.check('and marked as a team', file('pullpatrol.json')?.format === 1); await t.shot('t14-new');
  const book = JSON.parse(readFileSync(`${t.home}/patrol.json`, 'utf8')); t.check('it shares what was open', JSON.stringify(book.rooms) === JSON.stringify([{ name: room, repos: ['ann/tide-clock'] }]), JSON.stringify(book.rooms));
};
