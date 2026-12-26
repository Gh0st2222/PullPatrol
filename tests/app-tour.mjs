// The whole way of a maintainer: look through pull requests, have them reviewed, decide, and give an issue to an agent.
export default async (t) => {
  await t.sees('Show the time until high water');
  t.check('all rows are dark at first', await t.js("document.querySelectorAll('.rows .lamps svg.dark.none').length") === 12);
  await t.shot('01-start');
  await t.click('Show the time until high water');
  await t.sees('No AI has looked at this yet');
  await t.until("document.querySelector('.md video')?.readyState >= 1");
  await t.until("document.querySelector('.md img')?.naturalWidth > 0");
  t.check('pictures and videos from the description load', true);
  await t.shot('02-pull');
  await t.click('Show the time until high water', '.item .open');
  await t.speed(8); await t.key('r'); await t.sees('Three reviewers are reading'); await t.sleep(500); await t.shot('03-running'); await t.speed(1);
  await t.sees('The AI would ask for changes');
  t.check('the lamps say fail, pass, concerns', (await t.js("[...document.querySelectorAll('.item.on .lamps svg')].map(s => s.classList[0]).join()")) === 'fail,pass,concerns');
  await t.shot('04-reviewed');
  await t.click('src/format.js:11'); await t.until("document.querySelector('[data-line=\"11\"]')"); await t.sleep(500); await t.shot('05-files');
  t.check('findings stand at their line', await t.js("document.querySelector('.mark.blocker')?.innerText.includes('hours are rounded up')"));
  t.check('pictures have both versions', await t.js("document.querySelectorAll('.media figure').length") === 2);
  await t.click('Media'); await t.sleep(400); await t.shot('06-media');
  t.check('collects three files', await t.js("document.querySelectorAll('.shots button').length") === 3);
  await t.click('demo.mp4', '.shots button'); await t.until("document.querySelector('.viewer video')?.currentTime > 0.1"); await t.js("document.querySelector('.viewer video').pause()"); await t.shot('07-video');
  const at = await t.js("document.querySelector('.viewer video').currentTime"); await t.click('One frame on'); await t.sleep(200);
  t.check('steps through a video', (await t.js("document.querySelector('.viewer video').currentTime")) > at);
  await t.key('Escape'); await t.click('docs/screen.png', '.shots button'); await t.sleep(400); await t.shot('08-compare');
  await t.click('Lay over each other'); await t.sleep(300); await t.shot('09-overlay'); await t.key('Escape');
  t.check('the viewer closes', !(await t.js("!!document.querySelector('.viewer')")));
  await t.click('Conversation'); await t.sees('Nice, I wanted this'); await t.click('Overview');
  await t.key('x'); await t.until("document.querySelector('.sheet textarea')?.value.includes('lovely addition')"); await t.shot('10-compose');
  await t.click('Ask for changes', '.sheet .btn'); await t.sees('Your request is on GitHub');
  const r = t.posted()[0];
  t.check('sends the review for the seen commit', r.path.endsWith('pulls/12/reviews') && r.input.event === 'REQUEST_CHANGES' && r.input.commit_id === t.world.heads[12], JSON.stringify(r));
  t.check('with remarks on lines', r.input.comments.some((c) => c.path === 'src/format.js' && c.line === 11) && r.input.body.includes('CHANGELOG.md'), JSON.stringify(r.input));
  t.check('and says that an AI helped', r.input.body.includes('help of an AI'));
  await t.sees('You asked for changes'); await t.shot('11-sent');

  await t.click('Speed up the build'); await t.sees('Look at this before anything else'); await t.shot('12-danger');
};
