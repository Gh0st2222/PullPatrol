// Dialogs and menus: they open where they should, close with Escape and with a click next to them, keep the keyboard inside, and leave the title bar free.
export default async (t) => {
  const open = () => t.js("!!document.querySelector('.sheet')"), at = (x, y) => t.mouse('mouseMoved', [x, y]).then(() => t.mouse('mousePressed', [x, y])).then(() => t.mouse('mouseReleased', [x, y])).then(() => t.sleep(120));
  await t.sees('Show the time until'); await t.all(); await t.click('Fix a typo', '.item .open'); await t.sees('to bring');
  for (const x of ['Merge', 'Approve', 'Request changes', 'Comment', 'Decline']) {
    await t.click(x, '.detail > footer .btn'); t.check(`${x} opens`, await open()); await t.key('Escape'); t.check(`${x} closes with Escape`, !(await open()));
    await t.click(x, '.detail > footer .btn'); await at(700, 80); t.check(`${x} closes with a click next to it`, !(await open()));
  }
  await t.click('Merge', '.detail > footer .btn'); await t.sleep(100);
  t.check('the title bar stays free', await t.js("['Minimize', 'Maximize', 'Close'].every((n) => { const b = document.querySelector(`header button[aria-label=${n}]`), r = b.getBoundingClientRect(); return b.contains(document.elementFromPoint(r.x + 9, r.y + 9)); })"));
  for (let i = 0; i < 9; i++) await t.key('Tab'); t.check('Tab stays in the dialog', await t.js("!!document.activeElement.closest('.sheet')")); await t.key('Escape');

  // Marking text and letting go outside must not close anything.
  await t.click('Settings', 'nav .item'); await t.sees('AI services'); await t.click('tide-clock', '.set nav button'); await t.js("document.querySelector('.set textarea').focus()"); await t.type('Be strict.');
  const box = await t.js("(() => { const r = document.querySelector('.set textarea').getBoundingClientRect(); return [r.x + 60, r.y + 20]; })()"); await t.mouse('mouseMoved', box); await t.mouse('mousePressed', box); await t.mouse('mouseMoved', [20, 500], { buttons: 1 }); await t.mouse('mouseReleased', [20, 500]); await t.sleep(150);
  t.check('marking text does not close the settings', await open());

  // A service: its page is a page of the settings, and nothing covers the field for the key.
  await t.click('AI', '.set nav button'); await t.sees('AI services'); await t.click('Anthropic', '.kinds button'); await t.sees('Get a key'); await t.shot('m1-service');
  t.check('the key can be typed in', await t.js("(() => { const i = document.querySelector('.set input[type=password]'), r = i.getBoundingClientRect(); return document.elementFromPoint(r.x + 20, r.y + 9) === i && document.activeElement === i; })()"));
  await t.click('Anthropic', '.set .return'); await t.sees('Add another');

  // The menu of models.
  const pick = "document.querySelector('.set .pick')", menu = "document.querySelector('.menu:popover-open')";
  await t.until(pick); const before = await t.js(`${pick}.innerText`); await t.js(`${pick}.scrollIntoView({ block: 'end' })`); await t.click('Model:', '.set .pick'); await t.until(menu); await t.sleep(150); await t.shot('m2-models');
  t.check('the menu lies inside the window', await t.js(`(() => { const r = ${menu}.getBoundingClientRect(); return r.top >= 0 && r.left >= 0 && r.bottom <= innerHeight && r.right <= innerWidth && r.height > 60; })()`));
  await t.key('Escape'); t.check('Escape closes the menu only', !(await t.js(`!!${menu}`)) && await open());
  await t.click('Model:', '.set .pick'); await t.until(menu); await t.key('ArrowDown'); await t.key('Enter'); await t.sleep(400); t.check('chooses with the keyboard', await t.js(`${pick}.innerText`) !== before, await t.js(`${pick}.innerText`));
  await t.click('Model:', '.set .pick'); await t.until(menu); await at(700, 150); t.check('a click elsewhere closes the menu only', !(await t.js(`!!${menu}`)) && await open());
  await t.click('Reviews and agents', '.set nav button'); await t.click('Language:', '.set .pick'); await t.until(menu); await t.js("document.querySelector('.menu input').focus()"); await t.type('fran'); await t.sleep(100); await t.shot('m3-language'); await t.key('Enter'); await t.sleep(300);
  t.check('finds and keeps the language', JSON.parse((await import('node:fs')).readFileSync(`${t.home}/patrol.json`, 'utf8')).choices.language === 'Français');
  await t.key('Escape'); t.check('Escape closes the settings', !(await open()));

  // The repositories open under their button.
  await t.click('tide-clock', 'nav .repo'); await t.sees('Repositories'); await t.sleep(400); await t.shot('m4-repositories');
  t.check('the repositories open under their button', await t.js("(() => { const a = document.querySelector('nav .repo').getBoundingClientRect(), b = document.querySelector('.sheet').getBoundingClientRect(); return b.top >= a.bottom && b.top - a.bottom < 16 && Math.abs(a.left - b.left) < 4; })()"));
  await at(1200, 700); t.check('and close with a click elsewhere', !(await open()));

  // With little room the list makes way, and there is a way back.
  await t.size(720, 520); await t.sleep(200); await t.shot('m5-narrow'); t.check('a chosen one has the room for itself', await t.js("getComputedStyle(document.querySelector('.list')).display") === 'none'); await t.click('Back to the list'); await t.sleep(150); t.check('the way back works', await t.js("getComputedStyle(document.querySelector('.list')).display !== 'none' && getComputedStyle(document.querySelector('.detail')).display === 'none'"));
};
