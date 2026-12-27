// A computer without GitHub CLI, then with it but signed out, then without an AI service.
import { resolve } from 'node:path';
export const options = { fresh: true, world: (edit) => edit((w) => { w.signedOut = true; }), env: (dir) => ({ PULLPATROL_GH: `${dir}/nothing.exe`, GHOST_API_KEY: '' }) };
export default async (t) => {
  const now = () => t.js("document.querySelector('li.now')?.innerText ?? ''");
  await t.sees('Look again'); await t.shot('57-no-gh'); t.check('says that GitHub CLI is missing', /Git and GitHub CLI/.test(await now()), await now());
  t.env.PULLPATROL_GH = resolve('tests/fake-gh.cmd'); await t.restart(); await t.until("document.querySelector('li.now')?.innerText.includes('Sign in')"); await t.shot('58-signed-out');
  t.edit((w) => { delete w.signedOut; }); await t.click('Look again'); await t.until("document.querySelector('li.now')?.innerText.includes('An AI service')"); await t.shot('59-no-service'); t.check('then asks for an AI service', true);
};
