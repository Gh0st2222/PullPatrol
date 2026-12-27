// Everything that needs the user, from all repositories, without a click on reload. Notifications, automatic reviews, and the settings around them.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
const repo = (name) => ({ name, about: '', private: false, branch: 'main', permission: 'ADMIN', viewer: 'ann', merges: ['merge'], labels: [] });
export const options = { watch: 2, book: { repos: [repo('ann/tide-clock'), repo('ann/harbour-map')], rules: {} }, choices: { updates: true } };
export default async (t) => {
  await t.sees('Show the time until high water'); await t.all(); await t.key('i'); await t.sees('Needs you'); await t.sees('Not looked at yet'); await t.shot('70-inbox');
  t.check('new things and own ones stand apart', await t.js("[...document.querySelectorAll('.group h3')].map((x) => x.innerText).join()") === 'Fix your pull requests,Needs your answer,Not looked at yet', await t.js("[...document.querySelectorAll('.group h3')].map((x) => x.innerText).join()"));
  // Something happens elsewhere, and appears by itself.
  t.edit((w) => { const p = structuredClone(w.pulls.find((p) => p.number === 15)); w.others = { pulls: [{ ...p, number: 5, title: 'A chart of the inner harbour', viewerLatestReviewRequest: { id: 'x' }, updatedAt: new Date().toISOString() }] }; w.release = { tag_name: 'v9.1.0', html_url: 'https://github.com/Gh0st2222/PullPatrol/releases/tag/v9.1.0' }; });
  await t.sees('A chart of the inner harbour'); t.check('what nobody has looked at is one line for each list', await t.js("[...document.querySelectorAll('.door')].map((x) => x.innerText.trim()).join()") === '3 pull requests in tide-clock,4 issues in tide-clock', await t.js("[...document.querySelectorAll('.door')].map((x) => x.innerText.trim()).join()")); t.check('other repositories are in it, without a reload', await t.has('ann/harbour-map#5')); await t.shot('71-inbox-more');
  const n = await t.js("document.querySelectorAll('.need').length"); await t.js("[...document.querySelectorAll('.need')].find((x) => x.innerText.includes('Clock shows')).querySelector('.off').click()"); await t.until(`document.querySelectorAll('.need').length === ${n - 1}`);
  await t.sleep(2500); t.check('what was put aside stays away', !(await t.js("document.querySelector('.rows').innerText.includes('Clock shows')")));
  t.edit((w) => { w.issues.find((p) => p.number === 21).updatedAt = new Date().toISOString(); }); await t.until("document.querySelector('.rows').innerText.includes('Clock shows')"); t.check('and comes back when something changes', true);
  await t.click('Clock shows', '.need .open'); await t.sees('What marlow says'); await t.shot('72-inbox-open'); await t.click('3 pull requests', '.door'); await t.sees('Speed up the build'); t.check('the line leads to what is new', await t.js("document.querySelector('.stage.on').innerText.includes('To review')"));

  // Lists follow GitHub by themselves too, and reviews of new ones start where that is wanted.
  await t.click('Settings', 'nav .item'); await t.sees('AI services'); await t.click('tide-clock', '.set nav button'); await t.js("document.querySelector('.set textarea').focus()"); await t.type('The clock hangs in a kitchen.'); await t.click('Review new pull requests by itself'); await t.until("document.querySelector('.set .sw.on')"); await t.shot('73-repo'); await t.key('Escape');
  await t.key('1'); await t.click('All open', '.stage'); await t.sees('Speed up the build'); await t.sleep(300);
  execFileSync('git', ['--git-dir', t.world.bare, 'update-ref', 'refs/pull/17/head', t.world.heads[15]]);
  t.edit((w) => { const p = structuredClone(w.pulls.find((p) => p.number === 15)); const now = new Date(Date.now() + 2000).toISOString(); w.pulls.unshift({ ...p, number: 17, title: 'Fix a typo in the README', headRefOid: p.headRefOid, createdAt: now, updatedAt: now }); });
  await t.until("[...document.querySelectorAll('.item')].some((x) => x.innerText.includes('#17'))"); t.check('the open list follows', true);
  await t.until("[...document.querySelectorAll('.item')].find((x) => x.innerText.includes('#17')).querySelectorAll('.lamps svg.pass').length === 3", 40000); t.check('a new pull request is reviewed by itself', true);
  t.check('the others are left alone', await t.js("[...document.querySelectorAll('.item')].filter((x) => !x.innerText.includes('#17')).every((x) => !x.querySelector('.lamps svg.pass, .lamps svg.fail'))"));
  t.check('the standing instructions reach the AI', await t.told('The clock hangs in a kitchen.'));
  await t.sees('AI: approve');
  t.check('Windows would have said so once', t.notices().filter((x) => x.number === 17).length === 1 && t.notices().some((x) => x.title === 'The AI would approve this'), JSON.stringify(t.notices()));
  t.check('nothing was posted', t.posted().length === 0);

  // Language, costs, theme.
  await t.click('Settings', 'nav .item'); await t.sees('Settings'); await t.click('Reviews and agents', '.set nav button'); await t.click('Language:', '.set .pick'); await t.click('Deutsch', '.menu:popover-open button'); await t.shot('74-work');
  await t.click('Costs', '.set nav button'); await t.sees('This month'); await t.until("document.querySelector('.sums b')"); await t.shot('75-costs'); t.check('costs are counted', (await t.js("document.querySelector('.sums b').innerText")) !== '$0');
  await t.js("(() => { const s = document.querySelector('.set input[type=number]'); s.value = '0.001'; s.dispatchEvent(new Event('change', { bubbles: true })); })()"); await t.sleep(300);
  await t.click('Notifications', '.set nav button'); await t.shot('76-news'); await t.click('Look and keys', '.set nav button'); await t.click('Like Windows'); await t.shot('77-look');
  await t.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'light' }] }); await t.until("document.documentElement.dataset.theme === 'day'"); await t.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'dark' }] }); await t.until("document.documentElement.dataset.theme === 'night'"); t.check('the theme follows Windows', true);
  await t.key('Escape'); await t.click('Draw the dial', '.item .open'); await t.sees('to bring'); await t.key('r'); await t.sees('for this month is reached'); await t.shot('78-limit'); t.check('nothing starts above the limit', !(await t.has('Three reviewers are reading')));

  // The window comes back as it was.
  await t.restart(); await t.sees('Show the time until');
  await t.real(); await t.click('Close', '.ctl button').catch(() => {}); await t.sleep(1200); t.check('notes its place when it closes', existsSync(`${t.home}/window.json`)); t.errors.length = 0;
  if (!existsSync(`${t.home}/window.json`)) return;
  const f = JSON.parse(readFileSync(`${t.home}/window.json`, 'utf8')); writeFileSync(`${t.home}/window.json`, JSON.stringify({ ...f, width: 1000, height: 700, full: false }));
  await t.restart(); await t.real(); const w = await t.js('Math.round(innerWidth * devicePixelRatio)'); t.check('and comes back with the same size', Math.abs(w - 1000) < 3, String(w));
};
