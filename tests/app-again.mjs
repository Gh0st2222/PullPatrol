// An agent whose pull request gets comments and a failed check goes on. After the merge its copy is gone, and the space is free.
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync } from 'node:fs';
export const options = { watch: 2, choices: { self_review: false }, settings: { allowed_commands: { 'ann/tide-clock': ['npm run build'] } }, limit: 170 };
export default async (t) => {
  const copies = () => existsSync(`${t.home}/work`) ? readdirSync(`${t.home}/work`).length : 0;
  await t.sees('Show the time until high water'); await t.all(); await t.key('2'); await t.sees('Clock shows 24:00'); await t.click('Clock shows 24:00', '.item .open'); await t.sees('What marlow says');
  await t.key('f'); await t.until("document.querySelector('.sheet')"); await t.shot('80-claim'); await t.click('Start', '.sheet .btn.main'); await t.sees('Open pull request', 60000); await t.sees('What really ran');
  t.check('the result is announced', t.notices().some((x) => x.title === "An agent's work is ready"), JSON.stringify(t.notices()));
  // Remarks on lines go back to the agent.
  await t.click('Changes', '.tabs button'); await t.until("document.querySelector('.files .plus')"); await t.js("document.querySelector('.files .l.add .plus').click()"); await t.sees('On line'); await t.type('Name the version here.'); await t.click('Keep it'); await t.sees('Send back with 1 remark'); await t.shot('82-send-back');
  await t.click('Send back with 1 remark'); await t.until("document.querySelector('.track .now')?.innerText !== 'Your turn'"); await t.until("document.querySelector('.track .now')?.innerText === 'Your turn'", 60000); t.check('remarks reach the agent', await t.told('Name the version here.'));
  await t.click('Open pull request', 'footer .btn'); await t.click('Open pull request', '.sheet .btn.main'); await t.sees('Pull request #40 is open'); t.check('its copy is still there', copies() === 1);

  // The world answers.
  t.edit((w) => { const p = w.pulls.find((p) => p.number === 40); p.reviewDecision = 'CHANGES_REQUESTED'; p.commits.nodes[0].commit.statusCheckRollup = { state: 'FAILURE' }; const c = p.last.nodes[0].commit.statusCheckRollup.contexts.nodes[0]; c.conclusion = 'FAILURE';
    p.reviews.nodes.push({ author: { login: 'marlow' }, authorAssociation: 'COLLABORATOR', state: 'CHANGES_REQUESTED', body: 'Which issue was this?', bodyHTML: '<p>Which issue was this?</p>', createdAt: new Date(Date.now() + 1000).toISOString(), url: 'https://github.com/ann/tide-clock/pull/40#r1', comments: { nodes: [] } }); });
  await t.sees('changes are asked for'); await t.key('i'); await t.until("[...document.querySelectorAll('.need')].some((x) => x.innerText.includes('Show midnight as 00:00'))"); await t.shot('83-inbox'); await t.click('Show midnight as 00:00', '.need .open'); await t.click('Continue', 'footer .btn'); await t.sees('Repair the failed checks'); await t.sees('Which issue was this?'); await t.shot('84-continue');
  t.check('a comment by the project is chosen', await t.js("document.querySelector('.picks input').checked")); await t.click('Start', '.sheet .btn.main');
  await t.sees('Push to #40', 60000); t.check('the log of the check reaches the agent', await t.told('changelog has a line')); await t.shot('85-answer');
  await t.click('Changes', '.tabs button'); await t.click('Not on GitHub yet'); await t.until("document.querySelectorAll('.files article').length === 1"); t.check('shows only the new part', true); await t.shot('86-new-part');
  await t.click('Push to #40'); await t.until("document.querySelector('.sheet textarea')?.value.includes('names the issue now')"); await t.shot('87-push'); await t.click('Push', '.sheet .btn.main'); await t.sees('Pull request #40 is up to date');
  t.check('posts the answer', t.posted().some((p) => /issues\/40\/comments$/.test(p.path) && p.input.body.includes('names the issue now')), JSON.stringify(t.posted().slice(-1)));

  // Main moves on in the same place.
  t.world.push(0, 'Run on Node 24', { 'CHANGELOG.md': ['## Unreleased\n', '## Unreleased\n\n- Runs on Node 24\n'] }, 'refs/heads/main'); t.edit((w) => { const p = w.pulls.find((p) => p.number === 40); p.mergeable = 'CONFLICTING'; p.reviewDecision = null; p.commits.nodes[0].commit.statusCheckRollup = null; p.last.nodes[0].commit.statusCheckRollup.contexts.nodes = []; });
  await t.sees('it conflicts with its base branch'); await t.click('Continue', 'footer .btn'); await t.sees('Solve the conflicts with main'); await t.shot('87-conflicts'); await t.click('Start', '.sheet .btn.main'); await t.sees('Push to #40', 60000); await t.click('Push to #40'); await t.until("document.querySelector('.sheet textarea')?.value.includes('Both lines stay')"); await t.click('Push', '.sheet .btn.main'); await t.until("document.querySelector('.track .now')?.innerText === 'Pull request'", 30000);
  const g = (...a) => execFileSync('git', ['--git-dir', t.world.bare, ...a], { encoding: 'utf8' }).trim(); await t.until("document.querySelector('.rows')"); const branch = g('for-each-ref', '--format=%(refname)', 'refs/heads/patrol');
  t.check('the conflict is solved with a merge', g('rev-list', '--parents', '-1', branch).split(' ').length === 3 && /Runs on Node 24[\s\S]*midnight|midnight[\s\S]*Runs on Node 24/.test(g('show', `${branch}:CHANGELOG.md`)) && !/<<<|>>>/.test(g('show', `${branch}:CHANGELOG.md`)), g('show', `${branch}:CHANGELOG.md`));
  t.edit((w) => { w.pulls.find((p) => p.number === 40).mergeable = 'MERGEABLE'; });

  // What an agent may always do can be seen and taken back. The dialog stays until GitHub has answered everything.
  await t.until("!document.querySelector('.sheet')");
  await t.click('Settings', 'nav .item'); await t.sees('AI services'); await t.click('tide-clock', '.set nav button'); await t.sees('npm run build'); await t.shot('88-rights'); await t.click('Ask again'); await t.sees('None yet'); t.check('a right can be taken back', true);
  await t.click('Space', '.set nav button'); await t.sees('Copies of repositories'); await t.shot('89-space'); await t.click('Clean now'); await t.until("/free again|nothing to clean/.test(document.querySelector('.clean').innerText)"); t.check('cleaning keeps the open work', copies() === 1); await t.key('Escape');

  execFileSync('git', ['--git-dir', t.world.bare, 'update-ref', 'refs/heads/main', 'refs/pull/40/head']);
  t.edit((w) => { w.pulls.find((p) => p.number === 40).state = 'MERGED'; });
  await t.key('3'); await t.sees('is merged'); await t.click('Changes', '.tabs button'); await t.until("document.querySelectorAll('.files article').length === 3"); t.check('the change can still be read', true); await t.shot('90-merged'); t.check('its copy is gone after the merge', copies() === 0, String(copies()));
  // Leaving a repository takes everything about it along.
  await t.click('tide-clock', 'nav .repo'); await t.sees('Repositories'); await t.click('Take ann/tide-clock off the list'); await t.sees('are deleted'); await t.shot('91-leave'); await t.click('Take it off', '.leave .btn'); await t.sees('A repository to look after');
  t.check('and its clone goes too', !existsSync(`${t.home}/repos/ann/tide-clock.git`) && !existsSync(`${t.home}/repos/ann/tide-clock`));
};
