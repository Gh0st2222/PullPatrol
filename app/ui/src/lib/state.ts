import type { Choice, Issue, Pull, Review, Triage, Work } from './types';
import { ago, lookIssue, look, nextName, standName } from './words';
import { problems } from './problems';

/** What a colour means, everywhere: blue is news, purple is a decision of yours, green can be merged, red has to be fixed, amber waits for somebody, plain is untouched, grey is quiet. */
export type Tone = 'news' | 'act' | 'good' | 'bad' | 'wait' | 'new' | 'calm';
/** How something stands: its sign, in which part of the list it belongs, and what to say about it. */
export interface Standing { id: string; group: string; tone: Tone; icon: string; text: string; more: string }

/** The sign of each state. No colour stands alone: each has a shape and words too. */
export const signs: Record<string, [Tone, string]> = {
  back: ['news', 'commit'], news: ['news', 'commit'], again: ['news', 'commit'], replied: ['news', 'comment'], answer: ['news', 'comment'],
  asked: ['act', 'eye'], decide: ['act', 'eye'], question: ['act', 'question'], ready: ['act', 'bolt'], nothing: ['act', 'bolt'], ask: ['act', 'comment'], discuss: ['act', 'question'], close: ['act', 'archive'],
  merge: ['good', 'merge'], work: ['good', 'play'],
  changes: ['bad', 'diff'], checks: ['bad', 'close'], conflict: ['bad', 'split'], fix: ['bad', 'pencil'], failed: ['bad', 'warn'],
  waiting: ['wait', 'clock'], new: ['new', 'pull'], issue: ['new', 'issue'], draft: ['calm', 'draft'], agent: ['wait', 'bolt'], taken: ['wait', 'pull'], person: ['wait', 'person'],
  merged: ['act', 'merge'], closed: ['calm', 'closed'], shut: ['calm', 'check'],
};
const stand = (id: string, group: string, text: string, more = ''): Standing => ({ id, group, text, more, tone: signs[id][0], icon: signs[id][1] });

/** What the project's own build server says about the newest commit. */
export const checking: Record<string, [Tone, string, string]> = { run: ['wait', 'clock', 'Being checked'], bad: ['bad', 'close', 'Checks fail'], ok: ['good', 'check', 'Checks pass'] };

/** The parts of each list, in the order in which they matter. */
export const parts: Record<'pulls' | 'issues' | 'agents' | 'inbox', [string, string, Tone][]> = {
  pulls: [['turn', 'Your turn', 'act'], ['merge', 'Ready to merge', 'good'], ['new', 'Not reviewed yet', 'new'], ['wait', 'Waiting for others', 'wait'], ['draft', 'Drafts', 'calm']],
  issues: [['turn', 'Your turn', 'act'], ['ready', 'Ready to be worked on', 'good'], ['new', 'Not looked at yet', 'new'], ['busy', 'Being worked on', 'wait'], ['wait', 'Waiting for others', 'wait']],
  agents: [['turn', 'Your turn', 'act'], ['busy', 'At work', 'wait'], ['open', 'Pull request is open', 'good'], ['over', 'Finished', 'calm']],
  inbox: [['agents', 'Your agents', 'act'], ['reviews', 'Your decision', 'act'], ['yours', 'Your pull requests', 'bad'], ['answers', 'Your answer', 'news'], ['new', 'New', 'new']],
};

/** How many commits came after this one. Zero if nobody can say, because the branch was rewritten. */
export const after = (p: Pull, sha: string) => { const i = p.recent.findLastIndex((c) => c.sha === sha); return i < 0 ? 0 : p.recent.length - 1 - i; };
export const commits = (n: number) => (n === 1 ? '1 new commit' : n ? `${n} new commits` : 'New commits');
const low = (s: string) => s[0].toLowerCase() + s.slice(1);
/** The newest request for changes by somebody with a say in the project. */
export const wanted = (p: Pull) => p.opinions.filter((w) => w.what === 'changes').sort((a, b) => b.at.localeCompare(a.at))[0];
const pushed = (p: Pull) => { const c = p.recent.at(-1); return c ? `Newest commit: ${ago(c.at)}.` : ''; };

/** How a pull request stands, seen by the signed-in account. `push` means it may merge. */
export function standing(p: Pull, r: Review | undefined, push: boolean): Standing {
  if (p.state === 'merged') return stand('merged', 'over', 'Merged', `This is part of ${p.base} now.`);
  if (p.state === 'closed') return stand('closed', 'over', 'Closed', 'It was closed without being merged.');
  const seen = look(r, p), n = p.reviewed && p.reviewed !== p.head ? after(p, p.reviewed) : -1, want = wanted(p);
  const found = seen === 'fresh' ? problems(r).length : 0, likes = seen === 'fresh' && r!.verdict?.choice === 'approve' && !r!.error;
  if (p.draft) return stand('draft', 'draft', 'Draft', p.mine ? 'Nobody is asked to look at it before you mark it as ready.' : `${p.author} is still working on it.`);
  const approved = () => {
    const by = p.opinions.filter((w) => w.what === 'approved').map((w) => w.by).join(' and ') || 'Somebody', more = `${by} approved it.`;
    if (p.checks === 'bad') return stand(p.mine ? 'checks' : 'waiting', p.mine ? 'turn' : 'wait', 'Approved, but checks fail', more);
    if (p.conflicts) return stand(p.mine ? 'conflict' : 'waiting', p.mine ? 'turn' : 'wait', `Approved, but it conflicts with ${p.base}`, more);
    if (p.checks === 'run') return stand('waiting', 'wait', 'Approved, still being checked', more);
    return push ? stand('merge', 'merge', 'Approved, ready to merge', more) : stand('waiting', 'wait', 'Approved, waiting to be merged', more);
  };
  if (p.mine) {
    if (p.decision === 'changes') {
      if (want && want.head !== p.head && want.head) return stand('waiting', 'wait', `Waiting for ${want.by} to look again`, `You pushed ${low(commits(after(p, want.head)))} after the request for changes. ${pushed(p)}`);
      return stand('changes', 'turn', want ? `${want.by} asked for changes` : 'Changes are asked for', want ? `That was ${ago(want.at)}, and nothing was pushed since.` : '');
    }
    if (p.checks === 'bad' && p.decision !== 'approved') return stand('checks', 'turn', 'Checks fail', 'It can be merged once they pass.');
    if (p.conflicts && p.decision !== 'approved') return stand('conflict', 'turn', `Conflicts with ${p.base}`, `Take ${p.base} into your branch and solve them.`);
    if (p.decision === 'approved') return approved();
    if (seen === 'old') return stand('again', 'turn', `${commits(after(p, r!.head))} since the AI looked`, 'Review it again to see what is solved.');
    if (seen === 'fresh' && !likes) return stand('fix', 'turn', found ? `The AI found ${found === 1 ? 'a problem' : `${found} problems`}` : 'The AI is not sure about it', 'Copy the problems for the AI that writes your code, or fix them yourself.');
    if (p.decision === 'waiting') return stand('waiting', 'wait', 'Waiting for a review', 'The project wants somebody else to approve it.');
    if (likes) return p.checks === 'run' ? stand('waiting', 'wait', 'Still being checked', 'The AI would approve it.') : push ? stand('merge', 'merge', 'Nothing stands against merging', 'The AI would approve it, and nobody asked for changes.') : stand('waiting', 'wait', 'Waiting to be merged');
    return stand('new', 'new', 'Not reviewed yet', 'Let the AI look at it before others do.');
  }
  if (n >= 0 && p.my_word === 'changes') return stand('back', 'turn', `${p.author} pushed ${low(commits(n))} after your request`, `You asked for changes ${ago(p.my_word_at)}. ${pushed(p)}`);
  if (p.asked) return stand('asked', 'turn', 'Your review is asked for', n >= 0 ? `There ${n === 1 ? 'is 1 new commit' : `are ${low(commits(n))}`} since your last one.` : '');
  if (n >= 0) return stand('news', 'turn', `${commits(n)} since your review`, `You ${p.my_word === 'approved' ? 'approved' : 'commented on'} an older version ${ago(p.my_word_at)}. ${pushed(p)}`);
  if (p.my_word === 'changes' && p.decision !== 'approved') {
    if (p.last_by === p.author && p.last_at > p.my_word_at) return stand('replied', 'turn', `${p.author} answered your request`, `They wrote ${ago(p.last_at)}. There are no new commits yet.`);
    return stand('waiting', 'wait', `Waiting for ${p.author}`, `You asked for changes ${ago(p.my_word_at)}, and nothing was pushed since.`);
  }
  if (p.decision === 'approved') return approved();
  if (p.decision === 'changes' && want) return want.head && want.head !== p.head
    ? stand('back', 'turn', `${p.author} pushed ${low(commits(after(p, want.head)))} after ${want.by}'s request`, pushed(p))
    : stand('waiting', 'wait', `Waiting for ${p.author}`, `${want.by} asked for changes ${ago(want.at)}, and nothing was pushed since.`);
  if (p.my_word) return p.my_word === 'approved' ? stand('waiting', 'wait', 'You approved it', 'It waits for somebody else.') : stand('waiting', 'wait', `Waiting for ${p.author}`, `You commented ${ago(p.my_word_at)}.`);
  if (seen === 'old') return stand('again', 'turn', `${commits(after(p, r!.head))} since the AI looked`, 'Review it again to see what is solved.');
  if (seen === 'fresh') return r!.sent.length ? stand('waiting', 'wait', `Waiting for ${p.author}`, 'You have answered.') : stand('decide', 'turn', 'Your decision is missing', 'The AI is done. What you think counts.');
  return stand('new', 'new', 'Nobody has looked at it yet', p.newcomer ? `It is the first one from ${p.author} here.` : '');
}

/** How an issue stands. `w` is the agent that has it, `me` the signed-in account. */
export function issueStanding(i: Issue, t: Triage | undefined, w: Work | undefined, me: string): Standing {
  if (i.state === 'closed') return stand('shut', 'over', 'Closed');
  const fresh = lookIssue(t) === 'fresh' ? t! : undefined, other = !!i.last_by && i.last_by !== me && (i.mine || !['OWNER', 'MEMBER', 'COLLABORATOR'].includes(i.last_role));
  if (w && !w.over) {
    if (['ready', 'nothing', 'failed', 'stopped'].includes(w.stage)) return stand(w.stage === 'failed' ? 'failed' : 'ready', 'turn', `Agent: ${standName(w).toLowerCase()}`);
    return stand('agent', 'busy', w.stage === 'opened' ? `Pull request #${w.pr_number} is open` : standName(w));
  }
  if (i.pulls.length) return stand('taken', 'busy', `Pull request #${i.pulls[0]} is open for it`);
  const next = fresh && !fresh.sent.length && !(other && i.updated > fresh.seen) ? fresh.next : '';
  if (next === 'work') return stand('work', 'ready', nextName.work);
  if (next) return stand(next, 'turn', nextName[next] ?? 'Needs a decision from you');
  if (other) return stand('answer', 'turn', i.mine ? `${i.last_by} has answered you` : `${i.last_by} wrote last`);
  if (i.assignees.length && !i.assignees.includes(me)) return stand('person', 'busy', `${i.assignees.join(', ')} has it`);
  if (i.last_by || i.mine || fresh) return stand('waiting', 'wait', i.mine ? 'Waiting for an answer' : `Waiting for ${i.author}`);
  return stand('issue', 'new', 'No answer yet');
}

/** How a claimed work stands. `asks` means its agent has a question. */
export function workStanding(w: Work, asks: boolean): Standing {
  if (asks) return stand('question', 'turn', 'Has a question for you');
  if (w.over) return stand(w.over === 'merged' ? 'merged' : 'closed', 'over', standName(w));
  if (w.stage === 'ready' || w.stage === 'nothing') return stand('ready', 'turn', standName(w));
  if (w.stage === 'failed') return stand('failed', 'turn', standName(w));
  if (w.stage === 'stopped') return stand('waiting', 'turn', standName(w));
  if (w.stage === 'opened') return w.pr_news ? stand(w.pr_news === 'Approved' ? 'merge' : 'changes', 'turn', w.pr_news) : stand('taken', 'open', standName(w));
  return stand('agent', 'busy', standName(w));
}

export const choiceTone: Record<Choice, Tone> = { approve: 'good', comment: 'wait', request_changes: 'bad', decline: 'bad' };
