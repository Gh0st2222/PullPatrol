// Checks that haven't run: why, and one button that starts them all.
import { execFileSync } from 'node:child_process';
const none = { totalCount: 1, nodes: [{ commit: { statusCheckRollup: null } }] };
export const options = { watch: 2, world: (edit) => edit((w) => {
  const p = (n) => w.pulls.find((p) => p.number === n), add = (number, title, more) => { execFileSync('git', ['--git-dir', w.bare, 'update-ref', `refs/pull/${number}/head`, p(15).headRefOid]); w.pulls.push({ ...structuredClone(p(15)), number, title, commits: structuredClone(none), closingIssuesReferences: { nodes: [] }, touches: ['src/a.js'], ...more }); };
  add(17, 'Name the harbour', { mergeable: 'CONFLICTING' }); add(18, 'Round the corners', { wakes: true }); add(19, 'Use fewer pixels', { held: ['build'], stubborn: true });
  p(12).held = ['build', 'lint'];
  Object.assign(p(14), { held: ['build'], commits: structuredClone(none), touches: ['src/b.js'] });
  Object.assign(p(15), { held: ['build'], commits: structuredClone(none), touches: ['.github/workflows/build.yml', 'README.md'] });
  Object.assign(p(16), { commits: { totalCount: 1, nodes: [{ commit: { statusCheckRollup: { state: 'SUCCESS' } } }] } });
}) };
export default async (t) => {
  const dialog = () => t.js("document.querySelector('[role=dialog]').innerText.replace(/\\s+/g, ' ')");
  const ticked = () => t.js("[...document.querySelectorAll('[role=dialog] .one')].filter((x) => x.querySelector('input')?.checked).map((x) => +x.querySelector('.sub').innerText.match(/#(\\d+)/)[1]).sort().join()");
  const state = (n) => t.js(`[...document.querySelectorAll('[role=dialog] .one')].find((x) => x.innerText.includes('#${n} '))?.innerText.replace(/\\s+/g, ' ') ?? ''`);
  const line = (n) => t.sees(`Checks haven't run on ${n}`, 30000);
  const sent = () => t.posted().filter((p) => /actions|issues/.test(p.path));

  await t.sees('Show the time until high water'); await line(5); await t.all(); await t.sleep(150);
  t.check('one where only some have run says so', await t.js("[...document.querySelectorAll('.rows .item')].find((i) => i.innerText.includes('Show the time until')).innerText.includes('Some checks not started')")); await t.shot('c1-line');
  await t.click('Run checks', '.door .btn'); await t.sees('Held back by GitHub'); await t.shot('c2-dialog'); const said = await dialog();
  t.check('says why, for each kind', ["Changes the checks themselves", "Never started", "Can't start yet", "#12 marlow, build, lint", "Changes .github/workflows/build.yml"].every((x) => said.includes(x)), said);
  t.check('only the harmless ones are chosen', await ticked() === '12,14,19', await ticked());
  t.check('nothing happens by looking', sent().length === 0);
  await t.click('Run the checks of 3', '[role=dialog] .btn'); await t.sees('2 pull requests started', 30000); await t.shot('c3-started');
  t.check('each held run is approved once', JSON.stringify(sent().filter((p) => !p.path.includes('/190')).map((p) => p.path.split('/').slice(-3).join('/')).sort()) === JSON.stringify(['runs/1200/approve', 'runs/1201/approve', 'runs/1400/approve']), JSON.stringify(sent()));
  t.check('one that fails says why', (await state(19)).includes('Must have admin rights'), await state(19));
  t.check('the others are left alone', !sent().some((p) => /1500|issues/.test(p.path)));

  // Now the ones that need a second thought.
  await t.js("document.querySelector('#c15').click()"); await t.js("document.querySelector('#c18').click()"); await t.click('Run the checks of 2', '[role=dialog] .btn'); await t.sees('4 pull requests started', 40000);
  const again = sent().filter((p) => p.path.includes('issues/18')).map((p) => p.input.state).join();
  t.check('one without a run is closed and opened again, and then approved', again === 'closed,open' && sent().some((p) => p.path.endsWith('runs/1800/approve')), JSON.stringify(sent())); await t.shot('c4-again');
  t.check('conflicts are left alone', !sent().some((p) => p.path.includes('issues/17')) && await t.js("document.querySelector('#c17').disabled"));
  await t.click('Done', '[role=dialog] .btn'); await line(1); t.check('only what failed is left', true);
  await t.until("[...document.querySelectorAll('.rows .item')].find((i) => i.innerText.includes('Speed up the build')).innerText.includes('eing checked')", 30000); t.check('and the list says that they run', true); await t.shot('c5-after');

  // New commits are held back again. Alone from its page.
  const head = t.world.push(14, 'One more', { 'src/format.js': ['Minutes since midnight', 'Minutes since 0:00'] }); t.edit((w) => Object.assign(w.pulls.find((p) => p.number === 14), { headRefOid: head, held: ['build'], approved: [], commits: structuredClone(none) }));
  await line(2); await t.click('Speed up the build', '.item .open'); await t.click('Run the checks', '.by .chip'); await t.sees('Run its checks'); t.check('from its page it is about this one only', await ticked() === '14' && await t.js("document.querySelectorAll('[role=dialog] .one').length") === 1); await t.shot('c6-one');
  // Somebody pushes while the dialog is open: that version was never looked at.
  const newer = t.world.push(14, 'And more', { 'src/format.js': ['Minutes since 0:00', 'Minutes since 00:00'] }), before = sent().length; t.edit((w) => { w.pulls.find((p) => p.number === 14).headRefOid = newer; }); await t.click('Run its checks', '[role=dialog] .btn'); await t.sees('It has new commits since you looked.'); t.check('only the version that was looked at is started', sent().length === before);
  await t.click('Close', '[role=dialog] .btn');

  // Whoever can't start them isn't told.
  t.edit((w) => { w.repos[0].viewerPermission = 'READ'; }); await t.key('F5'); await t.until("!document.querySelector('.rows').innerText.includes(\"Checks haven't run\")", 20000); t.check('without write access there is no button', true);
  t.edit((w) => { w.repos[0].viewerPermission = 'WRITE'; }); await t.key('F5'); await t.sees("Checks haven't run", 20000); t.check('and with it there is one again', true);
};
