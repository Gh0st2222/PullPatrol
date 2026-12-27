// The list, the inbox and the pages with every state in them, in many sizes.
import { fits, full } from './fit.mjs';
import { states } from './app-states.mjs';
export const options = { world: (edit) => { full(edit); states(edit); edit((w) => { const p = w.pulls.find((p) => p.number === 31); p.author.login = 'a-contributor-with-a-really-long-name-39c'; p.commits.nodes = [{ commit: { statusCheckRollup: { state: 'PENDING' } } }]; p.last.nodes[0].commit.statusCheckRollup.contexts.nodes.push({ name: 'end-to-end', status: 'QUEUED', conclusion: null, detailsUrl: 'u' }); }); }, watch: 2, limit: 280, settings: { theme: 'day' } };
export default async (t) => {
  await t.sees('Show the moon'); await fits(t, 'what is to review'); await t.all(); await t.sees('Beep when the water is high'); await fits(t, 'a list with every state');
  await t.click('Beep when', '.item .open'); await t.sees('You asked for changes'); await fits(t, 'a pull request with an answer in commits'); await t.click('Conversation', '.tabs button'); await fits(t, 'its conversation');
  for (const x of ['Use a bigger font', 'round case', 'Draw the tide']) { await t.click(x, '.item .open'); await t.until(`document.querySelector('.detail h1')?.innerText.includes(${JSON.stringify(x)})`); await fits(t, `the page of “${x}”`); }
  await t.key('?'); await t.sees('What the signs mean'); await fits(t, 'the legend'); await t.key('Escape'); await t.until("!document.querySelector('.sheet')");
  await t.key('2'); await t.sees('doesnt work'); await fits(t, 'the issues');
  await t.key('i'); await t.sees('Needs you'); await t.until("document.querySelectorAll('.need').length > 6"); await fits(t, 'a full inbox');
};
