// The first start, the settings and the list of repositories, in many sizes.
import { fits } from './fit.mjs';
export const options = { fresh: true, limit: 280 };
export default async (t) => {
  await t.sees('A repository to look after'); await t.sleep(400); await fits(t, 'the first start');
  await t.js("document.querySelector('.page input').focus()"); await t.type('ann/tide-clock'); await t.sleep(300); await t.key('Enter'); await t.sees('Show the time until high water');
  await t.click('Settings', 'nav .item'); await t.sees('AI services'); await t.sleep(500);
  const pages = await t.js("[...document.querySelectorAll('.set nav button')].map((b) => b.innerText)");
  for (const p of pages) { await t.click(p, '.set nav button'); await t.sleep(500); await t.js("document.querySelectorAll('.set details').forEach((d) => (d.open = true))"); await fits(t, `the settings page ${p}`); }
  await t.click('AI', '.set nav button'); await t.click('Show all services'); await fits(t, 'all services');
  await t.click('Another server'); await fits(t, 'a service of your own'); await t.click('Another server', '.set .return');
  await t.click('Anthropic', '.kinds button'); await fits(t, 'a service'); await t.key('Escape');
  await t.click('tide-clock', 'nav .repo'); await t.sees('Repositories'); await t.sleep(400); await fits(t, 'the repositories');
  await t.click('Take ann/tide-clock off the list'); await fits(t, 'taking a repository off the list'); await t.key('Escape');
};
