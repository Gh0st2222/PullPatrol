import type { Choice, Grade, Pull, Review, Stage, Triage, Work } from './types';

const steps: [number, Intl.RelativeTimeFormatUnit][] = [[60, 'second'], [60, 'minute'], [24, 'hour'], [30, 'day'], [12, 'month'], [1e9, 'year']];
const rel = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });
/** "3 hours ago". Takes GitHub's dates and our own milliseconds. */
export function ago(t: string | number): string {
  let n = ((typeof t === 'number' ? t : Date.parse(t)) - Date.now()) / 1000;
  if (Math.abs(n) < 45) return 'just now';
  for (const [size, unit] of steps) {
    if (Math.abs(n) < size) return rel.format(Math.round(n), unit);
    n /= size;
  }
  return '';
}
/** Puts the cursor into a field that was just opened, also when a button had the focus before. */
export const grab = (n: HTMLElement) => n.focus();
export const many = (n: number, one: string, more = one + 's') => `${n.toLocaleString('en')} ${n === 1 ? one : more}`;
export const base = (p: string) => p.split('/').pop() ?? p;
export const money = (n: number) => (n === 0 ? '' : n < 0.01 ? 'under 1 cent' : `$${n.toFixed(2)}`);
export const model = (m: string) => m.split(':').slice(1).join(':') || m;
export const took = (a: number, b: number) => { const s = Math.max(1, Math.round((b - a) / 1000)); return s < 90 ? `${s} seconds` : `${Math.round(s / 60)} minutes`; };

export const axisName: Record<string, string> = { works: 'Works', safe: 'Safe', fits: 'Fits', real: 'Real', clear: 'Clear' };
export const axisAsk: Record<string, string> = {
  works: 'Does it do what it says?', safe: 'Could it do harm?', fits: 'Does it follow the project?',
  real: 'Does it really happen?', clear: 'Could someone start on it?', fits_issue: 'Does it belong here?',
};
export const gradeName: Record<Grade, string> = { pass: 'passed', concerns: 'has concerns', fail: 'failed' };
export const choiceName: Record<Choice, string> = { approve: 'Approve', request_changes: 'Request changes', comment: 'Comment', decline: 'Decline' };
export const stageName: Record<Stage, string> = { queued: 'Waiting for its turn', preparing: 'Making a copy of the repository', working: 'The agent is working', checking: 'Reviewers are checking the work', ready: 'Ready for you', nothing: 'Nothing had to change', failed: "Didn't work out", stopped: 'Stopped', opened: 'Pull request opened' };
export const sentName: Record<string, string> = { approved: 'You approved this', changes: 'You asked for changes', commented: 'You commented', declined: 'You declined this', merged: 'You merged this', closed: 'You closed this', reopened: 'You opened this again' };
/** Where a claimed issue stands, also after its pull request was opened. */
export const standName = (w: Work) => (w.over === 'merged' ? 'Merged' : w.over ? 'Closed without merging' : w.stage === 'ready' && w.pr_number ? 'Has an answer for you' : w.stage === 'opened' && w.pr_news ? w.pr_news : stageName[w.stage]);
export const size = (n: number) => (n < 1e6 ? `${Math.ceil(n / 1e3)} KB` : n < 1e9 ? `${(n / 1e6).toFixed(n < 1e7 ? 1 : 0)} MB` : `${(n / 1e9).toFixed(1)} GB`);

export type Look = 'none' | 'running' | 'old' | 'fresh';
/** Whether an AI has looked at a pull request, and whether that still counts. */
export const look = (r: Review | undefined, p: Pull): Look => (!r || (r.state !== 'running' && r.state !== 'done') ? 'none' : r.state === 'running' ? 'running' : r.head === p.head ? 'fresh' : 'old');
export const lookIssue = (t: Triage | undefined): Look => (!t || (t.state !== 'running' && t.state !== 'done') ? 'none' : t.state === 'running' ? 'running' : 'fresh');
export const nextName: Record<string, string> = { work: 'Ready to be worked on', ask: 'Ask the author first', close: 'Can be closed', discuss: 'Needs a decision from you' };
export const kindName: Record<string, string> = { bug: 'Bug', feature: 'Feature request', question: 'Question', docs: 'Documentation', chore: 'Upkeep', spam: 'Spam' };
