<script lang="ts">
  import type { Review } from '../lib/types';
  import { ago, axisAsk, axisName, choiceName, many, model, money, took, type Look } from '../lib/words';
  import { inline } from '../lib/md';
  import { app } from '../lib/store.svelte';
  import Icon from './Icon.svelte';
  import Lamps from './Lamps.svelte';
  import Sign from './Sign.svelte';
  import type { Tone } from '../lib/state';
  /** What the reviewers and the lead found, in the order someone needs it: the advice, the three answers, the change in words, the findings. */
  let { r, look, jump, work = false }: { r: Review; look: Look; jump: (path: string, line: number) => void; work?: boolean } = $props();
  const standing = $derived(r.findings.filter((f) => f.status !== 'dropped'));
  const dropped = $derived(r.findings.filter((f) => f.status === 'dropped'));
  /** The heaviest first, whatever the order in which they were found. */
  const weights = [['blocker', 'bad', 'Has to be fixed', 'close'], ['warning', 'wait', 'Should be fixed', 'warn'], ['note', 'calm', 'Good to know', 'bookmark']] as const;
  const parts = $derived(weights.map(([id, tone, name, icon]) => ({ id, tone, name, icon, all: standing.filter((f) => f.weight === id) })).filter((g) => g.all.length));
  const mark = $derived<[Tone, string]>(r.error ? ['calm', 'warn'] : r.verdict?.choice === 'approve' ? ['good', 'check'] : r.verdict?.choice === 'comment' ? ['wait', 'comment'] : r.verdict?.choice === 'decline' ? ['bad', 'closed'] : ['bad', 'diff']);
  const tone = $derived(r.verdict?.choice === 'approve' ? 'ok' : r.verdict?.choice === 'comment' ? 'mid' : 'bad');
  const says = $derived(!r.verdict ? '' : r.error ? 'This review is only half finished' : work ? { approve: 'The reviewers would take this', request_changes: 'The reviewers want changes', comment: 'The reviewers have a question', decline: 'The reviewers wouldn’t take this' }[r.verdict.choice] : { approve: 'The AI would approve this', request_changes: 'The AI would ask for changes', comment: 'The AI would only comment', decline: 'The AI would decline this' }[r.verdict.choice]);
  const order = ['open', 'unsure', '', 'solved'];
  const solved = $derived(r.earlier.filter((x) => x.now === 'solved').length);
  let whole = $state(false);
</script>

{#if r.by && !work}<p class="from"><Icon name="person" size={14} /><span><b>Review by {r.by}</b>, whose AI read this version. It cost you nothing. To have a second opinion, run your own below.</span></p>{/if}
{#if r.verdict}
  <div class="verdict {tone}" class:old={look === 'old'}>
    <Sign tone={look === 'old' ? 'calm' : mark[0]} icon={mark[1]} size={36} /><div>
    <h2>{says}</h2>
    <p>{@html inline(r.verdict.why)}</p>
    {#if r.verdict.held}<p class="held">{r.verdict.held}</p>{/if}
    {#if r.error}<p class="held">{r.error}</p>{/if}
    {#if look === 'old'}<p class="held"><b>There are newer commits.</b> This is about an older version of the change.</p>{/if}
  </div></div>
{/if}

<div class="axes">
  {#each r.axes as a (a.id)}
    <div class="axis">
      <div class="name"><Lamps items={[a]} look={r.state === 'running' && !a.grade ? 'running' : a.grade ? (look === 'old' ? 'old' : 'fresh') : 'none'} size={18} /><b>{axisName[a.id]}</b></div>
      {#if a.state === 'running'}<p class="soft">{axisAsk[a.id]}</p><p class="faint step cut" title={a.step}>{a.step || 'Reading the change'}</p>
      {:else if a.state === 'waiting'}<p class="soft">{axisAsk[a.id]}</p><p class="faint">Starts in a moment</p>
      {:else if a.state === 'done'}<p>{@html inline(a.headline)}</p>
        {#if a.checked.length}<details><summary>What was looked at</summary><ul>{#each a.checked as c}<li>{@html inline(c)}</li>{/each}</ul></details>{/if}
      {:else}<p class="soft">{a.error || 'No answer'}</p>{/if}
    </div>
  {/each}
</div>
{#if r.state === 'running'}<p class="faint now pulse" role="status">{r.step}{r.step.startsWith('Fetching') && app.fetching[r.repo] ? `, ${app.fetching[r.repo]}` : ''}</p>{/if}

{#if r.light && r.state !== 'running'}<p class="faint now">A short review, because the change is small. You can switch that off in the settings.</p>{/if}

{#if r.since && r.state !== 'running'}
  <section class="since">
    <h3>Since the last review{#if r.earlier.length}<span class="solved" class:ok={solved === r.earlier.length}>{solved} of {r.earlier.length} solved</span>{/if}</h3>
    {#if r.kept}<p class="soft">So the review from before still holds. Nothing had to be read again.</p>{:else if r.again}<p class="soft">Only what is new was read, with everything in mind that was found before.</p>{/if}
    {#if r.since.lost}<p class="soft">The version from {ago(r.since.at)} isn't there any more, so nobody can say exactly what is new.</p>
    {:else if !r.since.files.length && !r.since.gone.length}<p class="soft">There are new commits, but the change itself is the same.</p>
    {:else}<p class="soft">Different from the version reviewed {ago(r.since.at)}: {[...r.since.files, ...r.since.gone].slice(0, 5).join(', ')}{r.since.files.length + r.since.gone.length > 5 ? ` and ${r.since.files.length + r.since.gone.length - 5} more` : ''}</p>{/if}
    {#if r.earlier.length}<ul>{#each [...r.earlier].sort((a, b) => order.indexOf(a.now) - order.indexOf(b.now)) as x (x.id)}
      <li><span class="now {x.now === 'solved' ? 'ok' : x.now === 'open' ? 'bad' : 'soft'}">{x.now === 'solved' ? 'Solved' : x.now === 'open' ? 'Still open' : 'Not certain'}</span><span class="select"><b>{@html inline(x.title)}</b>{#if x.why}<small>{@html inline(x.why)}</small>{/if}</span></li>
    {/each}</ul>{/if}
  </section>
{/if}

{#if r.brief}
  <section>
    <h3>What this does</h3>
    <p class="big select">{@html inline(r.brief.summary)}</p>
    <div class="moves">
      {#each [['adds', '+', 'Adds', 'ok'], ['changes', '~', 'Changes', 'mid'], ['removes', '−', 'Removes', 'bad']] as [k, sign, name, hue]}
        {@const l = r.brief[k as 'adds']}
        {#if l.length}<div><h4><i class={hue} aria-hidden="true">{sign}</i>{name}</h4><ul class="select">{#each l as x}<li>{@html inline(x)}</li>{/each}</ul></div>{/if}
      {/each}
    </div>
    {#if r.brief.impact}<p class="select"><b>Who will notice:</b> {@html inline(r.brief.impact)}</p>{/if}
    {#if r.brief.mismatch}<p class="select mis"><Icon name="warn" size={14} /><span><b>The description and the code disagree:</b> {@html inline(r.brief.mismatch)}</span></p>{/if}
    {#if r.brief.try_it.length}<details><summary>How to try it yourself</summary><ol class="select">{#each r.brief.try_it as x}<li>{@html inline(x)}</li>{/each}</ol></details>{/if}
  </section>
{/if}

{#if r.findings.length && r.state !== 'running'}
  <section>
    <h3>{standing.length ? many(standing.length, 'finding') : 'Nothing left after checking'}</h3>
    {#each parts as g (g.id)}
    <h4 class="weight tone-{g.tone}"><Icon name={g.icon} size={14} />{g.name}<span>{g.all.length}</span></h4>
    {#each g.all as f (f.id)}
      <article class="tone-{g.tone}">
        <div class="line"><span class="chip tone-calm">{axisName[f.axis]}</span>{#if f.status === 'unsure'}<span class="faint" title={f.why}>{r.error ? 'Not checked' : 'Not certain'}</span>{/if}</div>
        <h4 class="select">{@html inline(f.title)}</h4>
        <p class="select">{@html inline(f.explain)}</p>
        {#if f.fix}<p class="select soft">{@html inline(f.fix)}</p>{/if}
        {#if f.replace !== null && f.replace !== undefined}<pre class="select" title="Goes along as a suggestion the author can take over with one click">{f.replace || '(these lines go away)'}</pre>{/if}
        {#if f.path}<button class="path" onclick={() => jump(f.path, f.line)}>{f.path}{f.line ? `:${f.line}` : ''}</button>{/if}
      </article>
    {/each}
    {/each}
    {#if dropped.length}
      <button class="fold" aria-expanded={whole} onclick={() => (whole = !whole)}><Icon name={whole ? 'down' : 'right'} size={12} />{many(dropped.length, 'suspicion')} turned out to be wrong</button>
      {#if whole}{#each dropped as f (f.id)}<article class="gone"><h4 class="select">{@html inline(f.title)}</h4><p class="select">{@html inline(f.why)}</p></article>{/each}{/if}
    {/if}
  </section>
{/if}

{#if r.unread.length && r.state === 'done'}
  <p class="soft note"><b>{many(r.unread.length, 'file')} not read by a reviewer:</b> {r.unread.slice(0, 6).join(', ')}{r.unread.length > 6 ? ` and ${r.unread.length - 6} more` : ''}</p>
{/if}
{#if r.state === 'done'}
  <p class="faint foot">Reviewed {ago(r.finished)} by {model(r.model)} in {took(r.started, r.finished)}{#if r.model.startsWith('patrolpro:')} · Included in PullPatrol Pro{:else if money(r.usage.cost)}{`, for ${money(r.usage.cost)}`}{/if}. {r.rules.length ? `It followed ${r.rules.map((x) => x.path).join(', ')}.` : 'This repository has no written rules.'}</p>
{/if}

<style>
  .from { display: flex; gap: 10px; margin-bottom: 11px; color: var(--soft); } .from b { color: var(--text); } .from :global(svg) { flex: none; margin-top: 4px; } .solved { margin-left: 11px; font: 600 0.86em var(--sans); color: var(--mid); } .solved.ok { color: var(--ok); }
  .verdict { display: flex; gap: 14px; } .verdict > div { min-width: 0; } .weight { display: flex; align-items: center; gap: 8px; margin: 15px 0 8px; color: var(--t); font-weight: 650; } .weight span { min-width: 20px; padding: 0 6px; border-radius: 10px; background: var(--tw); font-size: 0.86em; text-align: center; }
  .verdict { padding: 14px 17px 15px; border-radius: 11px; margin-bottom: 14px; } .verdict h2 { font-size: 1.22em; } .verdict p { margin-top: 3px; }
  .verdict.ok { background: var(--ok-wash); } .verdict.mid { background: var(--mid-wash); } .verdict.bad { background: var(--bad-wash); }
  .verdict.ok, .verdict.mid, .verdict.bad { color: var(--text); } .verdict.old { background: var(--raise); }
  .verdict .held { color: var(--soft); }
  .axes { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); border: 1px solid var(--line); border-radius: 11px; margin-bottom: 22px; }
  .axis { padding: 13px 16px 14px; min-width: 0; } .axis + .axis { border-left: 1px solid var(--line); }
  .name { display: flex; align-items: center; gap: 9px; margin-bottom: 6px; font-size: 1.05em; }
  .axis p { line-height: 1.45; } .step { font-size: 0.93em; }
  p.now { margin: -12px 0 20px; font-size: 0.93em; }
  .since ul { list-style: none; padding: 0; margin-top: 8px; } .since li { display: grid; grid-template-columns: 84px 1fr; gap: 12px; padding: 6px 0; border-top: 1px solid var(--line); } .since .now { font-weight: 600; } .since b { font-weight: 550; } .since small { display: block; color: var(--faint); font-size: 0.95em; }
  article pre { margin: 5px 0 6px; padding: 9px 12px; border: 1px solid var(--line); border-radius: 7px; background: var(--side); font: 0.86em/1.55 var(--mono); overflow-x: auto; }
  section { margin-bottom: 24px; } h3 { font-size: 1.08em; margin-bottom: 8px; }
  .big { font-size: 1.1em; line-height: 1.5; margin-bottom: 13px; max-width: 74ch; }
  .moves { display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 12px 24px; margin-bottom: 13px; }
  h4 { margin: 0; font-weight: 600; } .moves h4 { display: flex; align-items: center; gap: 7px; margin-bottom: 3px; } .moves i { font: 700 1.05em var(--mono); width: 11px; }
  ul, ol { margin: 0; padding-left: 18px; } li { margin: 2px 0; } li::marker { color: var(--faint); }
  details { margin-top: 9px; } summary { color: var(--soft); cursor: pointer; } summary:hover { color: var(--text); } details ul, details ol { margin-top: 5px; color: var(--soft); }
  .mis { display: flex; gap: 8px; margin-top: 9px; } .mis :global(svg) { color: var(--mid); margin-top: 4px; flex: none; }
  article { padding: 11px 15px 12px; border: 1px solid var(--line); border-radius: 10px; margin-bottom: 9px; max-width: 86ch; } article:not(.gone) { border-color: color-mix(in srgb, var(--t) 34%, var(--line)); } article h4 { font-size: 1.04em; margin: 2px 0; } article p { margin-bottom: 3px; }
  .line { display: flex; gap: 11px; font-size: 0.92em; align-items: center; margin-bottom: 5px; }
  .gone { color: var(--faint); } .fold { display: flex; align-items: center; gap: 6px; color: var(--faint); padding: 6px 0; } .fold:hover { color: var(--text); }
  .note { margin-bottom: 10px; overflow-wrap: anywhere; } .foot { font-size: 0.93em; margin-bottom: 22px; }
  @container detail (max-width: 44em) { .axes { grid-template-columns: 1fr; } .axis + .axis { border-left: 0; border-top: 1px solid var(--line); } }
</style>
