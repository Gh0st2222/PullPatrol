// A small change gets a short review, and the lead hears later which remarks the user took out. Nothing about safety or a blocker is learned.
import { readFileSync } from 'node:fs';
export const options = { choices: { light: true }, limit: 200 };
export default async (t) => {
  const book = () => JSON.parse(readFileSync(`${t.home}/patrol.json`, 'utf8')).own?.['ann/tide-clock']?.left ?? [];
  const open = async (title) => { await t.key('1'); await t.click(title, '.item .open'); await t.sleep(300); };
  await t.sees('Speed up the build'); await t.all(); await open('Show the time until high water');
  t.check('nothing is learned at the start', book().length === 0);
  await t.key('r'); await t.sees('often one too high', 60000);
  t.check('a change with a picture gets a full review', !(await t.told('This change is small')));
  await t.key('x'); await t.until("document.querySelectorAll('.sheet .one input').length > 1"); await t.sleep(300);
  const rows = await t.js("[...document.querySelectorAll('.sheet .one')].map((x) => x.querySelector('b').innerText)"); console.log('     ', rows.join(' | '));
  // All but one are taken out, the blocker among them.
  await t.js("[...document.querySelectorAll('.sheet .one input')].slice(0, -1).forEach((x) => x.click())"); await t.shot('l1-taken-out');
  await t.click('Ask for changes', '.sheet .btn'); await t.sees('Your request is on GitHub'); await t.sleep(300);
  const left = book().map((x) => x.title);
  t.check('what was taken out is remembered, without the blocker', left.length === rows.length - 2 && !left.includes('The hours are rounded up'), String(left));

  await open('Fix a typo in the README'); await t.key('r'); await t.sees('corrects one misspelled word', 60000); await t.shot('l2-short');
  t.check('a small change gets a short review', await t.told('This change is small') && await t.has('A short review, because the change is small'));
  t.check('without findings there is nothing to leave out', !(await t.told('What the maintainer left out before')));
  await open('Speed up the build'); await t.key('r'); await t.sees('collects the secrets', 60000);
  t.check('the lead hears what was left out', await t.told('What the maintainer left out before') && await t.told(left[0]));
  t.check('and nothing of the danger is gone', await t.has('Installing the project sends out all secrets') && await t.has('It adds a dependency'));

  await t.click('Settings', 'nav .item'); await t.click('tide-clock', '.set nav button'); await t.sees('Remarks you leave out'); await t.shot('l3-list');
  await t.js("document.querySelector('.lefts .btn').click()"); await t.until(`document.querySelectorAll('.lefts .right').length === ${left.length - 1}`, 5000);
  t.check('one can be welcome again', book().length === left.length - 1);
  await t.click('Reviews and agents', '.set nav button'); await t.sees('Shorter reviews for small changes'); await t.shot('l4-setting');
};
