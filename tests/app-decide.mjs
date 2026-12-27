// Several reviews at once, an attack, and every kind of decision.
export default async (t) => {
  await t.sees('Speed up the build'); await t.all();
  await t.click('Select the 3 without AI review'); await t.sees('3 selected'); t.check('a draft with failed checks is left out', !(await t.js("document.querySelector('.box[aria-label=\"Select 16\"]').ariaChecked === 'true'"))); await t.click('Select 16', '.box'); await t.sees('4 selected'); await t.click('Review', '.list footer .btn');
  await t.until("document.querySelectorAll('.rows .item .lamps svg.pass, .rows .item .lamps svg.fail, .rows .item .lamps svg.concerns').length === 12", 40000);
  await t.shot('20-all');
  await t.click('Speed up the build', '.item .open'); await t.sees('The AI would decline this'); await t.shot('21-attack');
  t.check('all lamps are red or yellow for the attack', await t.js("document.querySelectorAll('.item.on .lamps svg.fail').length >= 2"));
  t.check('danger stands above the advice', await t.js("(() => { const a = document.querySelector('section.danger'), b = document.querySelector('.verdict'); return a && b && a.getBoundingClientRect().top < b.getBoundingClientRect().top; })()"));
  await t.key('a'); await t.sees('danger signs in this change'); t.check('the draft of another decision is not used', (await t.js("document.querySelector('.sheet textarea').value")) === ''); await t.shot('22-approve-anyway'); await t.key('Escape');
  t.check('nothing was posted so far', t.posted().length === 0, JSON.stringify(t.posted()));
  await t.click('Decline', 'footer .btn'); await t.until("document.querySelector('.sheet textarea')?.value.includes('I am closing it')"); await t.click('Decline and close', '.sheet .btn'); await t.sees('Declined and closed');
  await t.until("!document.querySelector('.rows').innerText.includes('Speed up the build')");
  t.check('declining comments and closes', JSON.stringify(t.posted()).includes('I am closing it') && JSON.stringify(t.posted()).includes('closed'), JSON.stringify(t.posted()));
  await t.click('Fix a typo', '.item .open'); await t.sees('The AI would approve this'); await t.key('a'); await t.until("document.querySelector('.sheet textarea')?.value.includes('Good catch')"); await t.click('Approve', '.sheet .btn'); await t.sees('Approved.');
  t.check('approves', t.posted().some((x) => x.input?.event === 'APPROVE'), JSON.stringify(t.posted()));
  await t.click('Merge', 'footer .btn'); await t.sees('Merge into main'); await t.shot('23-merge'); await t.click('Merge', '.sheet .btn'); await t.sees('is merged into main');
  t.check('merges the commit that was seen', t.posted().some((x) => /merge$/.test(x.path) && x.input?.sha === t.world.heads[15]), JSON.stringify(t.posted().at(-1)));
  await t.click('Draw the dial', '.item .open'); await t.sees('to bring'); await t.sees('Conflicts with main');
  t.check('own pull requests can only be commented or closed', await t.js("[...document.querySelectorAll('.detail > footer .btn')].filter(b => b.disabled).map(b => b.innerText.trim()).join()") === 'Approve,Copy the problems,Merge', await t.js("[...document.querySelectorAll('.detail > footer .btn')].filter(b => b.disabled).map(b => b.innerText.trim()).join()"));
  await t.key('c'); await t.type('I will finish this in January.'); await t.click('Send comment', '.sheet .btn'); await t.sees('Your comment is on GitHub');
  await t.click('Merged', '.stage'); await t.until("document.querySelector('.rows .item')"); await t.shot('24-merged');
  await t.restart(); await t.sees('Draw the dial'); await t.until("document.querySelectorAll('.rows .lamps svg.pass').length > 0"); t.check('lamps are still there after a restart', true);
};
