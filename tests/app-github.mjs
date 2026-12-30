// Signing in to GitHub on the first screen: GitHub's own sign-in in the browser with a one-time code shown in the
// window — no terminal window opens, and the window notices the moment GitHub confirms.
import { readFileSync } from 'node:fs';
export const options = { fresh: true, world: (edit) => edit((w) => { w.signedOut = true; delete w.token; }) };
export default async (t) => {
  await t.until("document.querySelector('li.now')?.innerText.includes('Sign in with GitHub')");
  const now = await t.js("document.querySelector('li.now')?.innerText ?? ''");
  t.check('the first screen offers GitHub sign-in in the browser, not in a terminal', now.includes("GitHub's own sign-in opens in your browser") && !now.includes('A terminal opens'), now);
  await t.shot('g1-welcome');

  const t0 = Date.now();
  await t.click('Sign in with GitHub', '.page button');
  await t.until("document.querySelector('[aria-label=\"Code\"]')?.innerText.trim() === 'ABCD-EFGH'", 8000);
  t.check('the one-time code GitHub gave is shown in the window', (await t.js("document.querySelector('[aria-label=\"Code\"]')?.innerText.trim() ?? ''")) === 'ABCD-EFGH');
  t.check('the code is shown within a few seconds', Date.now() - t0 < 8000, `${Date.now() - t0} ms`);
  await t.shot('g2-code');

  await t.until("document.body.innerText.includes('Signed in as ann')", 30000);
  const after = await t.js("document.querySelector('li.now')?.innerText ?? ''");
  t.check('once GitHub confirms, the window moves on by itself', after.includes('An AI service') || after.includes('A repository to look after'), after);
  const gh = JSON.parse(readFileSync(`${t.home}/gh.json`, 'utf8'));
  t.check('the login is stored for gh (and git) without a terminal', gh.token === 'gho_fake_github_token' && !gh.signedOut, JSON.stringify({ token: gh.token ?? null, signedOut: gh.signedOut ?? false }));
  t.check('the sign-in finished quickly, not minutes', Date.now() - t0 < 25000, `${Date.now() - t0} ms`);
  await t.shot('g3-signed-in');
};
