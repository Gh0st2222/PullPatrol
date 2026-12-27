// What goes wrong: new commits, no money, no network, hostile text, and closing in the middle of work.
export const options = { world: (edit) => edit((w) => {
  w.pulls.find((p) => p.number === 15).bodyHTML = '<p>Hello</p><img src=x onerror="window.hacked=1"><img src="https://evil.invalid/track.png"><script>window.hacked=1</script><style>body{display:none}</style><form action="https://evil.invalid"><input name=a></form><iframe src="https://evil.invalid"></iframe><a href="javascript:window.hacked=1">click</a>';
  w.pulls.find((p) => p.number === 15).title = '<img src=x onerror=window.hacked=1> Fix';
}) };
export default async (t) => {
  await t.sees('Show the time until'); await t.all();
  await t.click('onerror=window.hacked', '.item .open'); await t.sees('Hello'); await t.sleep(400); await t.click('click', '.md a').catch(() => {}); await t.sleep(200);
  t.check('text from strangers runs nothing', !(await t.js('window.hacked')));
  t.check('and loads nothing from elsewhere', !(await t.js("!!document.querySelector('.md form, .md iframe, .md style, .md script') || [...document.querySelectorAll('.md img')].some(i => i.src && !i.src.startsWith('http://pp.localhost/'))")));
  await t.shot('80-hostile');

  await t.down(true); await t.click('Show the time until', '.item .open'); await t.sees('What the author says'); await t.key('r'); await t.until("/balance is used up/.test(document.body.innerText)", 30000); await t.shot('81-no-money');
  t.check('a failed review lights no lamp', await t.js("document.querySelectorAll('.item.on .lamps svg:is(.pass, .fail, .concerns)').length") === 0);
  await t.down(false); await t.key('r'); await t.sees('The AI would ask for changes', 30000);

  // Reviewers that read on and on are brought to an end. Without a lead their findings are shown, but not as checked.
  await t.lost('works,safe'); await t.key('r'); await t.until("document.querySelector('.foot')?.innerText.includes('just now') && !document.body.innerText.includes('Stop the review')", 60000); await t.sees('The AI would ask for changes');
  t.check('an endless reader still hands in its report', !(await t.has('looked around')) && await t.has('It says too many hours'));
  await t.lost('lead!'); await t.key('r'); await t.sees('This review is only half finished', 60000); await t.shot('81-half');
  t.check('findings without a lead are shown as not checked', await t.has('Not checked') && await t.has('The hours are rounded up') && await t.has('AI: half finished'));
  t.check('and all of them are ticked, and marked as not certain', await (async () => { await t.key('x'); await t.until("document.querySelector('.sheet textarea')"); const n = await t.js("[...document.querySelectorAll('.sheet .one')].filter((x) => !x.querySelector('input').checked || !x.innerText.includes('not certain')).length + (document.querySelector('.sheet .one') ? 0 : 99)"); await t.shot('81-half-send'); await t.key('Escape'); return n === 0; })());
  await t.lost(''); await t.key('r'); await t.sees('The AI would ask for changes', 30000);

  // Someone pushes while the window still shows the old version.
  t.edit((w) => { w.pulls.find((p) => p.number === 12).headRefOid = t.world.heads[15]; });
  await t.key('a'); await t.click('Approve', '.sheet .btn'); await t.sees('There are newer commits'); await t.shot('82-newer');
  t.check('an approval for old commits is refused', t.posted().length === 0, JSON.stringify(t.posted()));
  await t.key('Escape'); await t.key('F5'); await t.sees('since the AI looked'); await t.sees('There are newer commits.'); await t.shot('83-old');
  t.check('the lamps are rings now', await t.js("document.querySelectorAll('.item.on .lamps svg.old').length") === 3);

  t.edit((w) => { w.offline = true; }); await t.key('2'); await t.key('F5'); await t.sees("GitHub didn't answer"); await t.shot('84-offline');
  t.edit((w) => { w.offline = false; }); await t.click('Try again'); await t.sees('Clock shows 24:00');

  await t.click('Clock shows 24:00', '.item .open'); await t.sees('What marlow says'); await t.speed(30); await t.key('f'); await t.click('Start', '.sheet .btn'); await t.sees("I'll find", 30000);
  await t.click('Close', '.titlebar button, header button[aria-label=Close]'); await t.sees('Work is still going on'); await t.shot('85-closing'); await t.click('Keep going'); t.check('it goes on', await t.has("I'll find"));
  await t.restart(); await t.speed(1); await t.key('3'); await t.click('Clock shows 24:00', '.item .open'); await t.sees('Go on'); await t.shot('86-stopped');
  await t.click('Go on', '.detail > footer .btn'); await t.until("document.querySelector('.track .now')?.innerText.trim() === 'Your turn'", 60000); t.check('an interrupted agent goes on', true); await t.shot('87-done');
};
