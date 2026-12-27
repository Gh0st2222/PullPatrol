// A pull request of one's own: GitHub takes no request for changes there, so what the review found can be copied for any other AI.
import { fits } from './fit.mjs';
export const options = { world: (edit) => edit((w) => { w.pulls.find((p) => p.number === 12).viewerDidAuthor = true; }) };
export default async (t) => {
  await t.sees('Show the time until'); t.check('the window may write to the clipboard', await t.js("isSecureContext && navigator.permissions.query({ name: 'clipboard-write' }).then((x) => x.state === 'granted')"));
  // The clipboard of whoever runs the tests stays as it is.
  await t.js("window.C = null; navigator.clipboard.writeText = (x) => { window.C = x; return Promise.resolve(); }; 1");
  const off = () => t.js("[...document.querySelectorAll('footer .btn')].find((b) => b.innerText === 'Copy the problems')?.disabled");
  await t.click('Show the time until', '.item .open'); await t.sees('What the author says'); t.check('before a review there is nothing to copy', await off() === true); await t.key('x'); t.check('and no dialog opens', !(await t.js("!!document.querySelector('.sheet')")) && (await t.js('C')) === null);
  t.check('"Request changes" is gone on an own one', !(await t.js("[...document.querySelectorAll('footer .btn')].some((b) => b.innerText === 'Request changes')")));
  await t.key('r'); await t.sees('The AI would ask for changes', 30000); await t.shot('o1-own'); await t.click('Copy the problems', 'footer .btn'); await t.sees('Copied, with'); await t.shot('o2-copied');
  const c = await t.js('C');
  const at = ['ann/tide-clock#12', 'lovely addition', '## Has to be fixed', '### 1. ', '`src/format.js`, line', '## Should be fixed', 'Not certain, so check it first'].map((x) => c.indexOf(x));
  t.check('it holds the text, the place and the problems, the worst first', at.every((x, i) => x >= 0 && (i === 0 || x > at[i - 1])), String(at));
  t.check('what the lead dropped is not in it', !c.includes('works-3') && (c.match(/^### /gm) ?? []).length === (await t.js("document.querySelectorAll('.opinion .line, .line .kind').length ? [...document.querySelectorAll('.line .kind')].length : 0")), c.match(/^### .*/gm)?.join(' | '));
  // A remark of one's own goes along, and the key does the same as the button.
  await t.click('Changes', '.tabs button'); await t.until("document.querySelector('.files .plus')"); await t.js("document.querySelector('.files .l.add .plus').click()"); await t.type('Say it in fewer words.'); await t.click('Keep it'); await t.js('window.C = null; 1'); await t.key('x'); await t.until('window.C'); t.check('own remarks go along', (await t.js('C')).includes('## Remarks of mine') && (await t.js('C')).includes('Say it in fewer words.'));
  // Without a lead nothing is sorted out, so the small notes are there as well.
  await t.lost('lead!'); await t.click('Overview', '.tabs button'); await t.key('r'); await t.sees('This review is only half finished', 60000); await t.js('window.C = null; 1'); await t.key('x'); await t.until('window.C'); t.check('small notes come last', (await t.js('C')).indexOf('## Good to know') > (await t.js('C')).indexOf('## Should be fixed'));
  await fits(t, 'an own pull request');
  t.check('nothing was sent to GitHub', t.posted().length === 0);
  // The small buttons at pieces of code.
  await t.js("(() => { window.C = null; const d = document.createElement('div'); d.innerHTML = '<div class=\"code\"><button data-copy>x</button><pre><code>npm <b>test</b></code></pre></div>'; document.querySelector('main').append(d); d.querySelector('button').click(); d.remove(); })()"); await t.sleep(100); t.check('code can be copied', (await t.js('C')) === 'npm test');
};
