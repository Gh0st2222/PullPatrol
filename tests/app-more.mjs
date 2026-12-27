// What a maintainer does around a review: unsent texts, own remarks, better words, what is new, questions, search, and opening something again.
export const options = { settings: { theme: 'day' } };
export default async (t) => {
  const area = "document.querySelector('.sheet textarea')";
  await t.sees('Show the time until high water'); await t.all(); await t.click('Show the time until high water', '.item .open'); await t.sees('What the author says');
  // Both versions of a picture are there before any review.
  await t.click('Changes', '.tabs button'); await t.until("document.querySelectorAll('.media figure').length === 2"); t.check('edited pictures have both versions without a review', true);
  await t.until("[...document.querySelectorAll('.media img')].every((i) => i.naturalWidth > 0)");

  // A remark of one's own, over two lines, with other code.
  const plus = (line) => t.js(`document.querySelector('[data-path="src/format.js"] [data-line="${line}"] .plus').click()`);
  await plus(10); await t.sees('On line 10');
  await t.js(`document.querySelector('[data-path="src/format.js"] [data-line="12"] .plus').dispatchEvent(new MouseEvent('click', { bubbles: true, shiftKey: true }))`); await t.sees('On lines 10 to 12');
  await t.js("document.querySelector('.note textarea').focus()"); await t.type('This part reads oddly.'); await t.click('Suggest other code');
  t.check('a suggestion starts with the lines that are there', (await t.js("document.querySelector('.note textarea.mono').value")).startsWith('  const left = then - now;\n'), await t.js("document.querySelector('.note textarea.mono').value"));
  await t.shot('60-note'); await t.click('Without a suggestion'); await t.click('Keep it'); await t.sees('Not sent yet'); await t.sees('1 remark of yours waits'); await t.shot('61-own-remark');

  await t.key('r'); await t.click('Overview', '.tabs button'); await t.sees('The AI would ask for changes', 30000); await t.sees('Use Math.floor(left / 60)');
  t.check('shows the corrected line', await t.has('const hours = Math.floor(left / 60);'));
  // What was typed is still there after Escape, and after a restart.
  await t.key('x'); await t.until(`${area}?.value.includes('lovely addition')`); await t.type('Dear Marlow, '); await t.shot('62-compose');
  await t.click('Change the text of The hours are rounded up', '.sheet button'); await t.js("(() => { const a = document.querySelector('.edit textarea'); a.focus(); a.select(); })()"); await t.type('Please round down here.'); await t.sleep(500); await t.shot('63-reword');
  await t.key('Escape'); await t.until(`!${area}`); await t.key('x'); t.check('a text survives Escape', (await t.js(`${area}.value`)).startsWith('Dear Marlow, '));
  await t.sleep(500); await t.restart(); await t.size(1440, 900); await t.sees('Show the time until high water'); await t.click('Show the time until high water', '.item .open'); await t.sees('The AI would ask for changes');
  await t.key('x'); await t.until(`${area}?.value.startsWith('Dear Marlow, ')`); t.check('and a restart', true);
  await t.click('Ask for changes', '.sheet .btn.main'); await t.sees('Your request is on GitHub');
  const sent = t.posted()[0].input, own = sent.comments.find((c) => c.body.includes('reads oddly')), ai = sent.comments.find((c) => c.body.includes('Please round down here.'));
  t.check('the own remark spans its lines', own?.start_line === 10 && own?.line === 12 && own?.side === 'RIGHT', JSON.stringify(own));
  t.check('the new words went out, with a suggestion', ai?.line === 11 && ai.body.includes('```suggestion\n  const hours = Math.floor(left / 60);\n```'), JSON.stringify(sent.comments));
  await t.key('c'); t.check('sent texts are forgotten', !(await t.js(`${area}.value`)).includes('Dear Marlow')); await t.key('Escape');

  // The author pushes. What is new, and which problems are solved?
  const head = t.world.push(12, 'Round down', { 'src/format.js': ['Math.round(left / 60)', 'Math.floor(left / 60)'], 'test/format.test.js': ["'in 10 min');", "'in 10 min');\n  assert.equal(until(755, 860), 'in 1 h 45 min');"] });
  t.edit((w) => { const p = w.pulls.find((p) => p.number === 12); p.headRefOid = head; p.reviewDecision = null; p.updatedAt = new Date().toISOString(); });
  await t.key('F5'); await t.sees('There are newer commits'); await t.click('Changes', '.tabs button'); await t.click('New since your review'); await t.until("document.querySelectorAll('.files article').length === 2");
  t.check('shows only what is new', await t.js("document.querySelectorAll('.files .l.add').length") === 2 && await t.js("document.querySelectorAll('.files .l.del').length") === 1, await t.js("document.querySelector('.files').innerText.slice(0, 400)")); await t.shot('64-since');
  await t.click('Overview', '.tabs button'); await t.key('r'); await t.sees('Since the last review', 30000); await t.sees('Still open');
  t.check('two problems are solved, one is open', await t.js("[...document.querySelectorAll('.since .now')].map((x) => x.innerText).join()") === 'Still open,Solved,Solved', await t.js("[...document.querySelectorAll('.since .now')].map((x) => x.innerText).join()")); await t.shot('65-second');

  // A question.
  await t.click('Ask', '.tabs button'); await t.sees('Only you see this'); await t.js("document.querySelector('.talk textarea').focus()"); await t.type('Why is this wrong?'); await t.key('Enter'); await t.sees('turns 1.75 into 2'); await t.shot('66-ask');
  t.check('a question posts nothing', t.posted().length === 1);

  // The search goes over everything on GitHub.
  await t.key('Escape'); await t.js("document.querySelector('#find').focus()"); await t.type('cobol'); await t.sees('Nothing matches'); await t.key('Enter'); await t.sees('on GitHub'); await t.sees('Rewrite everything in COBOL'); await t.shot('67-search');
  await t.click('Rewrite everything in COBOL', '.item .open'); await t.sees('closed without being merged'); await t.click('Open it again', '.detail footer .btn'); await t.sees('#8 is open again');
  t.check('opens it again', t.posted().some((p) => p.method === 'PATCH' && p.input.state === 'open')); await t.click('Back to the list'); await t.sees('Rewrite everything in COBOL');

  // Merging takes the branch along.
  await t.click('Fix a typo', '.item .open'); await t.sees('to bring'); await t.click('Merge', 'footer .btn'); await t.sees('Delete the branch patch-15'); await t.shot('68-merge'); await t.click('Merge', '.sheet .btn.main'); await t.sees('is merged into main');
  t.check('and deletes the branch', t.posted().some((p) => p.method === 'DELETE' && p.path.endsWith('git/refs/heads/patch-15')), JSON.stringify(t.posted().slice(-2)));
};
