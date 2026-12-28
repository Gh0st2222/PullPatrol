// Issues: look into several, answer, close, and give two to agents until there is a pull request.
export default async (t) => {
  await t.sees('Speed up the build'); await t.all(); await t.key('2'); await t.sees('Clock shows 24:00');
  await t.click('Select the'); await t.click('Look into', '.list footer .btn');
  await t.until("document.querySelectorAll('.rows .lamps svg.dark').length === 0 && !document.querySelector('.rows .lamps svg.running')", 40000); await t.shot('30-triaged');
  await t.click('Midnight is displayed', '.item .open'); await t.sees('Suggested labels'); await t.click('Add it'); await t.until("!document.body.innerText.includes('Suggested labels')");
  await t.click('Clock shows 24:00', '.item .open'); await t.sees('How it could be solved'); await t.shot('31-issue');
  t.check('only offers labels that exist', !(await t.has('invented')));
  await t.click('doesnt work', '.item .open'); await t.sees('What is missing'); await t.key('c'); await t.until("document.querySelector('.sheet textarea')?.value.includes('Sorry to hear that')"); await t.shot('32-ask'); await t.click('Send comment'); await t.sees('Your comment is on GitHub');
  await t.click('Midnight is displayed', '.item .open'); await t.sees('Looks like the same thing as'); await t.click('Close', '.detail > footer .btn'); await t.sees("It won't be done"); await t.click('Close issue'); await t.sees('#24 is closed');
  t.check('comments, labels and closes', ['Sorry to hear', '"bug"', 'not_planned'].every((x) => JSON.stringify(t.posted()).includes(x)), JSON.stringify(t.posted()));

  await t.click('Select 21', '.box'); await t.click('Select 23', '.box'); await t.click('Give to agents'); await t.sees('Give 2 issues to agents'); await t.shot('33-claim');
  if (!(await t.js("document.querySelector('.sheet .sw').classList.contains('on')"))) await t.click('Assign the issues to me');
  await t.click('Start 2 agents'); await t.until("document.querySelectorAll('.rows .item').length === 2"); await t.sleep(700); await t.shot('34-working');
  await t.until("document.body.innerText.includes('Has a question for you')", 30000); await t.click('Show heights in feet', '.item .open'); await t.sees('What should I build?'); t.check('its question is announced', t.notices().some((x) => x.title === 'An agent has a question'), JSON.stringify(t.notices())); await t.shot('35-question');
  await t.click('Nothing for now', '.card button'); await t.sees('git push origin HEAD', 20000); await t.shot('36-permission'); await t.click('Refuse', '.card .btn'); await t.click('Refuse', '.card .btn');
  await t.until("[...document.querySelectorAll('.rows .item')].some(i => /heights/.test(i.innerText) && !/working|has a question|checking/i.test(i.innerText))", 30000); await t.shot('37-nothing');
  t.check('the refused push did not happen', !t.posted().some((x) => /pulls$/.test(x.path)));
  await t.click('Clock shows 24:00', '.item .open'); await t.until("document.querySelector('.track .now')?.innerText.trim() === 'Your turn'", 60000); await t.sees('What really ran'); await t.shot('38-ready');
  t.check('the reviewers sent it back once, and then it passed', await t.js("[...document.querySelectorAll('.item.on .lamps svg')].every(s => s.classList.contains('pass'))"));
  t.check('lists what ran, with the failing test first', await t.js("[...document.querySelectorAll('section li b')].map(b => b.innerText).join('')") === '✕✓✓', await t.js("[...document.querySelectorAll('section li b')].map(b => b.innerText).join('')"));
  await t.click('Steps', '.tabs button'); await t.sleep(300); await t.shot('39-steps');
  t.check('shows short paths', await t.has('src/format.js') && !(await t.has('/.pullpatrol/')));
  t.check('shows what was sent back', await t.has('From PullPatrol'));
  await t.click('Changes', '.tabs button'); await t.sees('% 24'); await t.shot('40-files'); await t.click('Review', '.tabs button'); await t.sees('The reviewers would take this');
  await t.js("document.querySelector('.detail form input').focus()"); await t.type('Say in the changelog what it was before.'); await t.key('Enter');
  await t.until("document.querySelector('.track .now')?.innerText.trim() === 'Work'"); await t.until("document.querySelector('.track .now')?.innerText.trim() === 'Your turn'", 60000);
  await t.click('Changes', '.tabs button'); await t.sees('instead of 24:00');
  await t.click('Open pull request'); await t.sees('This pushes the branch to GitHub'); await t.shot('41-pull'); await t.click('Open pull request', '.sheet .btn'); await t.sees('is open.', 30000); await t.sleep(400); await t.shot('42-opened');
  const p = t.posted().find((x) => /pulls$/.test(x.path));
  t.check('opens the pull request with report and issue', p?.input.title === 'Show midnight as 00:00' && /Closes #21/.test(p.input.body) && p.input.head.includes('patrol/issue-21'), JSON.stringify(p));
  const { execFileSync } = await import('node:child_process'); const refs = execFileSync('git', ['--git-dir', t.world.bare, 'for-each-ref', '--format=%(refname) %(subject)'], { encoding: 'utf8' });
  t.check('the branch is pushed', /patrol\/issue-21\S* Show midnight as 00:00/.test(refs), refs);
  await t.click('Show heights in feet', '.item .open'); await t.click('Throw away', '.detail > footer .btn'); await t.sees('deleted for good'); await t.shot('43-discard'); await t.click('Throw away', '.sheet .btn'); await t.until("document.querySelectorAll('.rows .item').length === 1");
  t.check('its folder is gone', (await import('node:fs')).readdirSync(`${t.home}/work`).length === 1);
};
