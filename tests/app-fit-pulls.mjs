// Every page and dialog around pull requests, in many sizes.
import { fits, full } from './fit.mjs';
export const options = { world: full, limit: 280, settings: { theme: 'night' } };
export default async (t) => {
  await t.sees('Speed up the build'); await t.all(); await fits(t, 'the start');
  await t.click('Select 12', '.box'); await fits(t, 'a selection'); await t.click('Clear the selection');
  await t.click('Show the time until', '.item .open'); await t.sees('What the author says'); await fits(t, 'a pull request before the review');
  await t.key('r'); await t.sees('The AI would ask for changes', 30000); await fits(t, 'a reviewed pull request');
  await t.js("document.querySelectorAll('details').forEach((d) => (d.open = true))"); await fits(t, 'its details unfolded');
  for (const x of ['Changes', 'Conversation', 'Ask', 'Media']) { await t.click(x, '.tabs button'); await t.sleep(300); await fits(t, `the page ${x}`); }
  await t.click('Changes', '.tabs button'); await t.js("document.querySelector('.files .l.add .plus').click()"); await t.click('Suggest other code'); await fits(t, 'an own remark'); await t.type('Better words, please.'); await t.click('Keep it');
  for (const [k, x] of [['a', 'approve'], ['x', 'request changes'], ['c', 'comment']]) { await t.key(k); await t.until("document.querySelector('.sheet')"); await fits(t, `the dialog to ${x}`); await t.key('Escape'); }
  await t.key('x'); await t.click('Change the text of', '.sheet button'); await fits(t, 'a remark being changed'); await t.key('Escape');
  await t.click('Decline', 'footer .btn'); await fits(t, 'the dialog to decline'); await t.key('Escape');
  await t.click('Merge', 'footer .btn'); await fits(t, 'the dialog to merge'); await t.key('Escape');
  await t.click('Review with a wish', 'footer .btn'); await fits(t, 'the field for a wish'); await t.key('Escape');
  await t.click('Media', '.tabs button'); await t.click('screen.png', '.shots button'); await t.sleep(300); await fits(t, 'the viewer'); await t.click('Lay over each other'); await fits(t, 'the viewer with a slider'); await t.key('Escape');
  await t.click('Draw the dial', '.item .open'); await t.sees('First sketch'); await fits(t, 'a pull request with failed checks');
  await t.click('Speed up the build', '.item .open'); await t.sees('Look at this before'); await fits(t, 'a dangerous pull request');
  await t.js("document.querySelector('#find').focus()"); await t.type('cobol'); await t.sees('Nothing matches'); await fits(t, 'a search without hits'); await t.js("document.querySelector('#find').focus()"); await t.key('Enter'); await t.sees('COBOL'); await fits(t, 'a search on GitHub'); await t.click('Back to the list');
  await t.key('i'); await t.sees('Needs you'); await t.sleep(400); await fits(t, 'the inbox');
};
