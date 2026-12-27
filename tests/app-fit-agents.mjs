// Every page and dialog around issues and agents, in many sizes.
import { fits, full } from './fit.mjs';
export const options = { world: full, limit: 280, settings: { theme: 'day' } };
export default async (t) => {
  await t.sees('Speed up the build'); await t.all(); await t.key('2'); await t.sees('Clock shows 24:00'); await fits(t, 'the issues');
  await t.click('Clock shows 24:00', '.item .open'); await t.sees('What marlow says'); await fits(t, 'an issue');
  await t.key('r'); await t.sees('How it could be solved', 30000); await fits(t, 'an issue that was looked into');
  await t.key('c'); await t.until("document.querySelector('.sheet')"); await fits(t, 'the dialog to comment'); await t.key('Escape');
  await t.click('Close', '.detail > footer .btn'); await fits(t, 'the dialog to close an issue'); await t.key('Escape');
  await t.key('f'); await t.until("document.querySelector('.sheet')"); await fits(t, 'the dialog for an agent'); await t.click('Start', '.sheet .btn.main'); await t.sees('What really ran', 60000); await t.until("document.querySelector('.track .now')?.innerText.trim() === 'Your turn'", 60000);
  await fits(t, 'the result of an agent');
  for (const x of ['Steps', 'Changes', 'Review']) { await t.click(x, '.tabs button'); await t.sleep(300); await fits(t, `the page ${x} of an agent`); }
  await t.click('Throw away', '.detail > footer .btn'); await t.sees('deleted for good'); await fits(t, 'the dialog to throw away'); await t.key('Escape');
  await t.click('Open pull request', '.detail > footer .btn'); await t.sees('This pushes'); await fits(t, 'the dialog for a pull request'); await t.click('Open pull request', '.sheet .btn.main'); await t.sees('is open.', 30000); await fits(t, 'an opened pull request');
  await t.click('Continue', '.detail > footer .btn'); await t.sleep(700); await fits(t, 'the dialog to continue'); await t.key('Escape');
  await t.key('2'); await t.click('Show heights in feet', '.item .open'); await t.sees('What joan says'); await t.key('f'); await t.click('Start', '.sheet .btn.main'); await t.sees('What should I build?', 60000); await fits(t, 'a question of an agent');
  await t.click('Nothing for now', '.card button'); await t.sees('git push origin HEAD', 30000); await fits(t, 'an agent that asks for a command');
  await t.click('Close', '.titlebar button, header button[aria-label=Close]'); await t.sees('Work is still going on'); await fits(t, 'the question before closing'); await t.click('Keep going');
};
