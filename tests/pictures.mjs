// Makes the pictures of the README. Usage: THEME=night SCALE=1.5 node tests/app.mjs <PullPatrol.exe> <scratch> tests/pictures.mjs
const theme = process.env.THEME ?? 'night', name = theme === 'day' ? 'light' : 'dark';
export const options = { settings: { theme } };
export default async (t) => {
  await t.size(1280, 800); await t.sees('Speed up the build'); await t.all();
  await t.click('Select the'); await t.click('Review', '.list footer .btn'); await t.until("document.querySelectorAll('.rows .lamps svg:is(.pass, .fail, .concerns)').length === 9", 40000);
  await t.click('Show the time until', '.item .open'); await t.sees('The AI would ask for changes'); await t.until("document.querySelector('.by img')?.naturalWidth"); await t.shot(`review-${name}`);
  await t.key('i'); await t.sleep(1500); await t.shot(`inbox-${name}`); await t.key('1'); await t.click('Show the time until', '.item .open'); await t.sees('The AI would ask for changes');
  await t.click('Media', '.tabs button'); await t.sleep(400); await t.click('docs/screen.png', '.shots button'); await t.sleep(400); await t.shot(`viewer-${name}`); await t.key('Escape');
  await t.click('Speed up the build', '.item .open'); await t.sees('The AI would decline this'); await t.shot(`danger-${name}`);
  await t.key('2'); await t.click('Clock shows 24:00', '.item .open'); await t.sees('What marlow says'); await t.key('r'); await t.sees('How it could be solved', 30000); await t.key('f'); await t.click('Start', '.sheet .btn');
  await t.until("document.querySelector('.track .now')?.innerText.trim() === 'Your turn'", 60000); await t.sees('What really ran'); await t.shot(`agent-${name}`);
};
