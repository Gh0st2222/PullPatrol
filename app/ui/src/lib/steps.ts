import type { Call, Entry } from './types';

/** Half-written arguments still say what the step is about. */
export function args(c: Call): any {
  try { return JSON.parse(c.args); } catch { return {}; }
}
export interface Label { icon: string; verb: string; what: string }
const host = (u: string) => { try { return new URL(u).host; } catch { return u; } };

/** The path inside the working copy. Models often write the whole one. */
export function short(path: string, dir: string): string {
  const p = path.replaceAll('\\', '/'), d = dir.replaceAll('\\', '/').replace(/\/$/, '') + '/';
  return dir && p.toLowerCase().startsWith(d.toLowerCase()) ? p.slice(d.length) : path;
}

/** A step of the agent in words. */
export function label(name: string, a: any, r?: Entry, running = false): Label {
  const t = (done: string, doing: string) => (running ? doing : done), failed = r && !r.ok;
  switch (name) {
    case 'read': return { icon: 'file', verb: t('Read', 'Reading'), what: a.path ?? '' };
    case 'grep': return { icon: 'search', verb: t('Searched for', 'Searching for'), what: a.pattern ?? '' };
    case 'glob': return { icon: 'search', verb: t('Listed files', 'Listing files'), what: a.pattern ?? '' };
    case 'edit': return { icon: 'pencil', verb: failed ? "Couldn't edit" : t('Edited', 'Editing'), what: a.path ?? '' };
    case 'write': return { icon: 'pencil', verb: t(r?.view?.created ? 'Created' : 'Wrote', 'Writing'), what: a.path ?? '' };
    case 'shell': return { icon: 'terminal', verb: a.about || t('Ran a command', 'Running a command'), what: '' };
    case 'process': return { icon: 'terminal', verb: a.action === 'wait' ? t('Waited for a background command', 'Waiting for a background command') : t('Checked a background command', 'Watching a background command'), what: '' };
    case 'plan': return { icon: 'list', verb: 'Updated the plan', what: '' };
    case 'ask': return { icon: 'question', verb: t('Asked you', 'Asking you'), what: a.question ?? '' };
    case 'agent': return { icon: 'split', verb: t('Helper finished', 'Helper working'), what: a.title ?? '' };
    case 'skill': return { icon: 'book', verb: t('Read the guide', 'Reading the guide'), what: a.name ?? a.search ?? '' };
    case 'fetch': return { icon: 'globe', verb: t('Read', 'Reading'), what: host(a.url ?? '') };
    case 'search': return { icon: 'globe', verb: t('Searched the web for', 'Searching the web for'), what: a.query ?? '' };
    case 'browser': return { icon: 'globe', verb: 'Used its browser', what: a.url ? host(a.url) : '' };
    case 'screen': return { icon: 'window', verb: 'Used a program', what: '' };
    case 'recall': return { icon: 'search', verb: t('Looked back in its work', 'Looking back in its work'), what: a.find ? `for "${a.find}"` : '' };
    case 'remember': return { icon: 'bookmark', verb: 'Made a note', what: a.note ?? '' };
  }
  return { icon: 'plug', verb: name.replace(/^mcp__/, '').replace(/__/g, ' '), what: '' };
}
