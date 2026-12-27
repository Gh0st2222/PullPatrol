import type { Finding, Pull, Remark, Review } from './types';

/** The names the review uses, in the order they matter. */
const kinds = [['blocker', 'Has to be fixed'], ['warning', 'Should be fixed'], ['note', 'Good to know']] as const;
export const problems = (r: Review | undefined) => (r?.findings ?? []).filter((f) => f.status === 'confirmed' || f.status === 'unsure');

/** Longer than any row of backticks inside, so that the code can't end its own block. */
function code(text: string) {
  const fence = '`'.repeat(Math.max(3, ...[...text.matchAll(/`+/g)].map((m) => m[0].length + 1)));
  return `${fence}\n${text.replace(/\n$/, '')}\n${fence}`;
}
const place = (path: string, line: number, end: number) => (path ? `\`${path}\`${line ? (end > line ? `, lines ${line} to ${end}` : `, line ${line}`) : ''}` : '');
function one(f: Finding, n: number) {
  return [`### ${n}. ${f.title}`, place(f.path, f.line, f.end), f.explain, f.fix && `How to fix it: ${f.fix}`, f.replace !== null && `Suggested code for ${f.end > f.line ? 'these lines' : 'this line'}:\n\n${f.replace === '' ? 'Nothing. Take it out.' : code(f.replace)}`, f.status === 'unsure' && `Not certain, so check it first.${f.why ? ` ${f.why}` : ''}`].filter(Boolean).join('\n\n');
}
/** Everything a request for changes would say, as one text that any other AI can work with. */
export function brief(repo: string, p: Pull, r: Review | undefined, own: Remark[]) {
  let n = 0;
  const all = problems(r);
  return [
    `Fix the problems below in the pull request "${p.title}", ${repo}#${p.number}. Its branch is \`${p.branch}\`, and the lines are those of commit ${p.head.slice(0, 10)}.\n\n${p.url}`,
    r?.verdict && r.verdict.choice !== 'approve' && r.draft.trim(),
    ...kinds.map(([id, name]) => { const l = all.filter((f) => f.weight === id); return l.length > 0 && `## ${name}\n\n${l.map((f) => one(f, ++n)).join('\n\n')}`; }),
    own.length > 0 && `## Remarks of mine\n\n${own.map((x) => [`### ${++n}. ${place(x.path, x.line, x.end)}${x.old ? ' of the old version' : ''}`, x.text, x.replace != null && `Suggested code:\n\n${code(x.replace)}`].filter(Boolean).join('\n\n')).join('\n\n')}`,
  ].filter(Boolean).join('\n\n') + '\n';
}
