// A project whose rules allow no new branch: the work goes to the fork, under the name the branch has in the agent's copy.
import { execFileSync } from 'node:child_process';
import { chmodSync, readdirSync, writeFileSync } from 'node:fs';
export const options = { choices: { self_review: false }, book: { repos: [{ name: 'ann/tide-clock', about: '', private: false, branch: 'main', permission: 'WRITE', viewer: 'marlow', merges: ['squash'], labels: [] }] }, world: (edit) => edit((w) => { w.viewer = 'marlow'; w.repos[0].viewerPermission = 'WRITE'; }) };
export default async (t) => {
  const hook = `${t.world.bare}/hooks/pre-receive`, refs = (bare) => execFileSync('git', ['--git-dir', bare, 'for-each-ref', '--format=%(refname) %(subject)', 'refs/heads'], { encoding: 'utf8' });
  writeFileSync(hook, '#!/bin/sh\nwhile read old new ref; do case "$ref" in refs/heads/main) ;; refs/heads/*) echo "error: GH013: Repository rule violations found for $ref." >&2; echo "- Cannot create ref due to creations being restricted." >&2; exit 1;; esac; done\n'); chmodSync(hook, 0o755);
  await t.sees('Speed up the build'); await t.all(); await t.key('2'); await t.sees('Clock shows 24:00'); await t.click('Clock shows 24:00', '.item .open'); await t.sees('What marlow says');
  await t.key('f'); await t.until("document.querySelector('.sheet')"); await t.click('Start', '.sheet .btn.main'); await t.sees('Open pull request', 60000);

  const work = `${t.home}/work/${readdirSync(`${t.home}/work`)[0]}/tide-clock`;
  execFileSync('git', ['-C', work, 'branch', '-m', 'feature/midnight']);
  await t.restart(); await t.size(1440, 900); await t.key('3'); await t.click('Clock shows 24:00', '.item .open'); await t.click('Open pull request', 'footer .btn'); await t.sees('This pushes the branch to GitHub');
  t.check('shows the name the branch has now', await t.js("document.querySelector('.sheet .mono').innerText") === 'feature/midnight', await t.js("document.querySelector('.sheet').innerText")); await t.shot('90-name');

  // A name the app didn't choose never moves a branch that is there already.
  const fork = t.world.bare.replace(/([\\/])ann([\\/])/, '$1marlow$2');
  execFileSync('git', ['clone', '-q', '--bare', t.world.bare, fork], { stdio: 'ignore' }); execFileSync('git', ['--git-dir', fork, 'branch', 'feature/midnight', 'main']);
  await t.click('Open pull request', '.sheet .btn.main'); await t.sees('has another branch with the name feature/midnight already', 30000); await t.shot('91-taken');
  t.check('the other branch is as it was', /feature\/midnight Show the date/.test(refs(fork)), refs(fork)); t.check('nothing was opened', !t.posted().some((x) => /pulls$/.test(x.path)));
  execFileSync('git', ['--git-dir', fork, 'branch', '-D', 'feature/midnight']);

  await t.click('Open pull request', '.sheet .btn.main'); await t.sees('is open, with its branch in marlow/tide-clock.', 30000); await t.shot('92-fork');
  const p = t.posted().find((x) => /pulls$/.test(x.path));
  t.check('the pull request comes from the fork', p?.path === 'repos/ann/tide-clock/pulls' && p.input.head === 'marlow:feature/midnight', JSON.stringify(p));
  t.check('the branch is in the fork only', refs(fork).includes('feature/midnight Show midnight as 00:00') && !refs(t.world.bare).includes('feature/'), refs(fork) + refs(t.world.bare));
};
