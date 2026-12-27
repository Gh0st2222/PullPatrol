// The first start, settings, both themes and small windows.
export const options = { fresh: true };
export default async (t) => {
  await t.sees('A repository to look after'); await t.shot('50-welcome');
  await t.js("document.querySelector('.page input').focus()"); await t.type('ann/tide-clock'); await t.sleep(300); await t.key('Enter'); await t.sees('Show the time until high water'); await t.click('Show the time until high water'); await t.sees('What the author says');
  await t.key('r'); await t.sees('The AI would ask for changes', 30000);
  await t.click('Settings'); await t.sees('AI services'); await t.sleep(500); await t.shot('51-settings');
  await t.click('Look and keys', '.set nav button'); await t.click('Day'); await t.until("document.documentElement.dataset.theme === 'day'"); await t.shot('52-settings-day'); await t.key('Escape'); await t.shot('53-day');
  await t.click('Changes', '.tabs button'); await t.sleep(400); await t.shot('54-day-files'); await t.click('Overview', '.tabs button');
  for (const [w, h] of [[1100, 720], [820, 700], [720, 520]]) { await t.size(w, h); await t.sleep(200); { const wide = await t.js("[...document.querySelectorAll('main *, .titlebar *')].filter(e => e.getBoundingClientRect().right > innerWidth + 1 && e.getClientRects().length).map(e => e.tagName + '.' + e.className + ' ' + e.textContent.trim().slice(0, 20)).slice(0, 4).join(' / ')"); t.check(`nothing is cut off at ${w}`, !wide, wide); } await t.shot(`55-${w}`); }
  await t.size(1440, 900); await t.click('tide-clock', '.rail button, aside button, nav button'); await t.sees('Repositories'); await t.shot('56-repos'); await t.key('Escape');
  await t.key(','); t.check('settings are kept', JSON.parse((await import('node:fs')).readFileSync(`${t.home}/settings.json`, 'utf8')).theme === 'day');
};
