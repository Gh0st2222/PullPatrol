// The picture of the list with every state in it. Usage as with pictures.mjs.
import { states } from './app-states.mjs';
const theme = process.env.THEME ?? 'night', name = theme === 'day' ? 'light' : 'dark';
export const options = { world: states, settings: { theme } };
export default async (t) => {
  await t.size(1280, 800); await t.sees('Show the moon'); await t.all(); await t.click('Beep when', '.item .open'); await t.sees('You asked for changes'); await t.until("document.querySelector('.by img')?.naturalWidth"); await t.click('Conversation', '.tabs button'); await t.sees('It beeps all night'); await t.sleep(300); await t.shot(`list-${name}`);
};
