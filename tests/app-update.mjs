// A newer version: it is announced, described, downloaded, compared with what GitHub says, and only then started. And the settings around it.
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
const file = Buffer.alloc(3_000_000, 'not a program '), sum = createHash('sha256').update(file).digest('hex');
let port, broken = false, slow = true;
const server = createServer(async (q, r) => {
  r.writeHead(200, { 'content-length': file.length });
  for (let i = 0; i < file.length; i += 100_000) { r.write(broken && i === 0 ? Buffer.alloc(100_000, 'x') : file.subarray(i, i + 100_000)); if (slow) await new Promise((x) => setTimeout(x, 40)); }
  r.end();
});
await new Promise((r) => server.listen(0, '127.0.0.1', () => { port = server.address().port; r(); })); server.unref();
const name = 'PullPatrol_9.1.0_x64-setup.exe', base = `http://127.0.0.1:${port}/`;
const release = { tag_name: 'v9.1.0', html_url: 'https://github.com/Gh0st2222/PullPatrol/releases/tag/v9.1.0', body: '**New:** updates with one click.\n\n- Faster start\n- Menus that fit', assets: [{ name, state: 'uploaded', size: file.length, digest: `sha256:${sum}`, browser_download_url: base + name }] };
export const options = { env: () => ({ PULLPATROL_RELEASES: base, PULLPATROL_FRESH: '2' }), choices: { updates: false }, world: (edit) => edit((w) => { w.release = { ...release, tag_name: 'v0.0.9' }; }) };
export default async (t) => {
  await t.sees('Show the time until'); await t.all(); await t.sleep(700); t.check('asks for nothing when that is switched off', !(await t.has('Update to')));
  await t.click('Settings', 'nav .item'); await t.click('Reviews and agents', '.set nav button');
  t.check('does not say that an AI helped, unless asked to', await t.js("[...document.querySelectorAll('.set [role=switch]')].find((b) => b.innerText.includes('an AI helped')).ariaChecked") === 'false');
  await t.click('Updates', '.set nav button'); await t.click('Look for a new version'); await t.sees('This is the newest version'); await t.shot('u1-newest');
  t.check('how often is only asked where it looks by itself', !(await t.has('Minutes between two looks'))); await t.click('Look for new versions by itself'); await t.sees('Minutes between two looks');
  const field = "document.querySelector('.set .every input')"; t.check('every five minutes at first', await t.js(`${field}.value`) === '5');
  for (const [typed, kept] of [['12', 12], ['0', 1], ['99999', 1440]]) { await t.js(`(() => { const i = ${field}; i.value = '${typed}'; i.dispatchEvent(new Event('change', { bubbles: true })); })()`); await t.until(`${field}.value === '${kept}'`); const saved = () => JSON.parse(readFileSync(`${t.home}/patrol.json`, 'utf8')).choices.update_minutes; for (let i = 0; i < 40 && saved() !== kept; i++) await t.sleep(50); t.check(`${typed} minutes become ${kept}`, await t.js(`${field}.value`) === String(kept) && saved() === kept, await t.js(`${field}.value`)); }
  // A version that comes out while the window is open is found without a click, and says so once.
  await t.key('Escape'); t.edit((w) => { w.release = release; }); await t.sees('PullPatrol 9.1.0 is out', 8000); t.check('a new version is found while the window is open', await t.has('Update to 9.1.0')); await t.shot('u0-popup');
  await t.click('Later', '.pop .btn'); await t.sleep(2600); t.check('and put off until later', !(await t.js("!!document.querySelector('.pop')")) && await t.has('Update to 9.1.0'));
  await t.click('Settings', 'nav .item'); await t.sees('Version 9.1.0 is out'); await t.shot('u2-found');
  await t.key('Escape'); await t.restart(); await t.sees('Update to 9.1.0'); t.check('is found by itself after a start', true);
  t.check('Windows announces it', t.notices().some((n) => n.title === 'PullPatrol 9.1.0 is out'), JSON.stringify(t.notices()));
  await t.size(1440, 900); await t.click('Update to 9.1.0', 'header button'); await t.sees('Faster start'); await t.shot('u3-what-is-new');
  // A file that isn't the one GitHub describes is never started.
  broken = true; await t.click('Update now'); await t.sees('Downloading, '); await t.shot('u4-loading'); await t.sees('is not the file that GitHub describes'); t.check('a wrong file is thrown away', !readdirSync(`${t.home}/update`).length); await t.shot('u5-wrong');
  broken = false; slow = false; await t.click('Try again'); await t.sees("The installer couldn't be started", 15000); t.check('the right file is kept, and started', existsSync(`${t.home}/update/${name}`));
  await t.key('Escape'); t.check('Escape closes it', !(await t.js("!!document.querySelector('.sheet')")));
  await t.restart(); await t.sees('Update to 9.1.0'); t.check('the old installer is cleaned up', !existsSync(`${t.home}/update`));
  // While something is running it asks first.
  await t.size(1440, 900); await t.speed(30); await t.click('Show the time until', '.item .open'); await t.sees('What the author says'); await t.key('r'); await t.sees('Three reviewers are reading'); await t.click('Update to 9.1.0', 'header button'); await t.click('Update now'); await t.sees('still running and would stop'); t.check('asks before it stops a review', !existsSync(`${t.home}/update`)); await t.shot('u6-running');
};
