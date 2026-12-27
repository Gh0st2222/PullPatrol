<script lang="ts">
  import { app } from '../lib/store.svelte';
  import type { Issue, Need, Pull, Work } from '../lib/types';
  import { after, checking, choiceTone, commits, issueStanding, parts, signs, standing, workStanding, type Standing, type Tone } from '../lib/state';
  import { ago, choiceName, look, lookIssue } from '../lib/words';
  import Icon from './Icon.svelte';
  import Lamps from './Lamps.svelte';
  import Sign from './Sign.svelte';

  const none = (ids: string[]) => ids.map((id) => ({ id, grade: null }));
  const three = none(['works', 'safe', 'fits']), triple = none(['real', 'clear', 'fits']);
  let find = $state('');
  let only = $state<Record<string, string>>({ pulls: 'all', issues: 'all' });
  let box = $state<HTMLDivElement>();
  // What was typed for one list means nothing in another.
  $effect(() => { void [app.view, app.name]; find = ''; });
  const kind = $derived(app.view === 'issues' ? 'issues' : 'pulls'), other = $derived(app.view === 'agents' || app.view === 'inbox');
  /** What the search on GitHub found takes the place of the list. */
  const hits = $derived(!other && app.found?.kind === kind ? app.found : null);
  const source = $derived(hits ? hits.page : app[kind]);
  const picked = $derived(hits || app.shown[kind] !== 'open' ? 'all' : only[kind]);
  const q = $derived(find.trim().toLowerCase());
  const has = (x: Pull | Issue) => !!hits || !q || `${x.number} ${x.title} ${x.author} ${x.labels.map((l) => l.name).join(' ')}`.toLowerCase().includes(q.replace(/^#/, ''));
  const push = $derived(['ADMIN', 'MAINTAIN', 'WRITE'].includes(app.repo?.permission ?? '')), me = $derived(app.account.user ?? '');
  const agentOn = (n: number) => app.works.find((w) => w.repo === app.name && w.issue === n);

  // What the AI says is one question, and how something stands is another. The filters ask the first, the parts of the list show the second.
  const lamp = (p: Pull) => look(app.reviews[p.number], p);
  const good = (p: Pull) => lamp(p) === 'fresh' && app.reviews[p.number].verdict?.choice === 'approve';
  const troubled = (p: Pull) => ['fresh', 'old'].includes(lamp(p)) && app.reviews[p.number].verdict?.choice !== 'approve';
  const fitsPull: Record<string, (p: Pull) => boolean> = { all: () => true, new: (p) => ['none', 'old'].includes(lamp(p)), bad: troubled, good };
  const read = (i: Issue) => lookIssue(app.triages[i.number]);
  const fitsIssue: Record<string, (i: Issue) => boolean> = { all: () => true, new: (i) => read(i) === 'none', work: (i) => read(i) === 'fresh' && app.triages[i.number].next === 'work', other: (i) => read(i) === 'fresh' && app.triages[i.number].next !== 'work' };
  const named = (source_: (Pull | Issue)[], names: [string, string][], fits: Record<string, (x: any) => boolean>): [string, string, number][] => names.map(([id, name]) => [id, name, source_.filter((x) => has(x) && fits[id](x)).length]);
  const filters = $derived(kind === 'pulls'
    ? named(source?.items ?? [], [['all', 'All'], ['new', 'No AI review'], ['bad', 'Problems'], ['good', 'Good to go']], fitsPull)
    : named(source?.items ?? [], [['all', 'All'], ['new', 'Not read by AI'], ['work', 'Ready'], ['other', 'Need an answer']], fitsIssue));
  const pulls = $derived(kind !== 'pulls' || other ? [] : ((source?.items ?? []) as Pull[]).filter((p) => has(p) && fitsPull[picked](p)));
  const issues = $derived(kind !== 'issues' || other ? [] : ((source?.items ?? []) as Issue[]).filter((i) => has(i) && fitsIssue[picked](i)));
  const works = $derived(app.works.filter((w) => !q || `${w.title} ${w.repo} ${w.issue}`.toLowerCase().includes(q)));
  const needs = $derived(app.inbox.filter((n) => !q || `${n.title} ${n.repo} ${n.number} ${n.who} ${n.why}`.toLowerCase().includes(q)));
  const nid = (n: Need) => `${n.repo}#${n.number}${n.work}`;
  const states = $derived(kind === 'pulls' ? [['open', 'Open'], ['merged', 'Merged'], ['closed', 'Closed']] : [['open', 'Open'], ['closed', 'Closed']]);

  type Row = { id: number | string; s: Standing; x: any };
  const rows = $derived<Row[]>(app.view === 'inbox' ? needs.map((n) => ({ id: nid(n), x: n, s: { id: n.state, group: n.group, tone: (signs[n.state] ?? signs.new)[0], icon: n.state === 'new' && n.kind === 'issue' ? 'issue' : (signs[n.state] ?? signs.new)[1], text: n.why, more: '' } }))
    : app.view === 'agents' ? works.map((w) => ({ id: w.id, x: w, s: workStanding(w, app.asks(w).length > 0) }))
    : app.view === 'pulls' ? pulls.map((p) => ({ id: p.number, x: p, s: standing(p, app.reviews[p.number], push) }))
    : issues.map((i) => ({ id: i.number, x: i, s: issueStanding(i, app.triages[i.number], agentOn(i.number), me) })));
  /** Parts only help where things stand differently: not among closed ones, and not in what a search found. */
  const split = $derived(other || (!hits && app.shown[kind] === 'open'));
  const groups = $derived<{ id: string; name: string; tone: Tone; rows: Row[] }[]>(split ? parts[app.view].map(([id, name, tone]) => ({ id, name, tone, rows: rows.filter((r) => r.s.group === id) })).filter((g) => g.rows.length) : [{ id: '', name: '', tone: 'calm', rows }]);
  let shut = $state<Record<string, boolean>>((() => { try { return JSON.parse(localStorage.getItem('shut') ?? '{}'); } catch { return {}; } })());
  const closed = (id: string) => !!shut[`${app.view}:${id}`] && !q;
  function fold(id: string) { shut[`${app.view}:${id}`] = !shut[`${app.view}:${id}`]; try { localStorage.setItem('shut', JSON.stringify(shut)); } catch { /* It just opens again next time. */ } }
  const ids = $derived(groups.flatMap((g) => (closed(g.id) ? [] : g.rows.map((r) => r.id))));
  const chosen = $derived(app.view === 'inbox' ? (app.need ? nid(app.need) : '') : app.sel[app.view]);
  const unseen = $derived(kind === 'pulls' ? pulls.filter(fitsPull.new).map((p) => p.number) : issues.filter(fitsIssue.new).map((i) => i.number));

  const open = (id: number | string) => (app.view === 'inbox' ? app.tend(needs.find((n) => nid(n) === id)!) : app.view === 'agents' ? (app.sel.agents = id as string) : app.view === 'pulls' ? app.openPull(id as number) : app.openIssue(id as number));
  function key(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey || app.sheet || app.gallery || document.querySelector('[role=dialog]') || /^(INPUT|TEXTAREA|SELECT|VIDEO)$/.test((e.target as HTMLElement).tagName)) return;
    const step = { j: 1, k: -1, ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step && !(e.key.startsWith('Arrow') && !box?.contains(e.target as Node))) {
      e.preventDefault();
      const at = ids.indexOf(chosen), to = ids[at < 0 ? 0 : Math.min(ids.length - 1, Math.max(0, at + step))];
      if (to !== undefined) { open(to); requestAnimationFrame(() => box?.querySelector('.on')?.scrollIntoView({ block: 'nearest' })); }
    }
    if (e.key === 'Escape') app.marked = [];
  }
  const trouble = $derived(other ? '' : hits ? hits.trouble : app.trouble[kind]);
  const wide = () => { if (find.trim()) app.search(kind, find.trim()); };
  const leave = () => { app.found = null; find = ''; };
</script>

<svelte:window onkeydown={key} />

{#snippet chip(tone: Tone, text: string, icon = '')}<span class="chip tone-{tone}">{#if icon}<Icon name={icon} size={12} />{/if}<span class="cut">{text}</span></span>{/snippet}

{#snippet checked(state: string)}{@const c = checking[state]}{#if c}{@render chip(c[0], c[2], c[1])}{/if}{/snippet}

{#snippet help()}<button class="icon" aria-label="What the signs mean" title="What the signs mean (?)" onclick={() => (app.sheet = 'legend')}><Icon name="question" size={15} /></button>{/snippet}

{#snippet pull(p: Pull, s: Standing)}
  {@const r = app.reviews[p.number]}{@const l = lamp(p)}{@const live = p.state === 'open'}
  {@const later = l === 'old' ? after(p, r.head) : p.reviewed && p.reviewed !== p.head ? after(p, p.reviewed) : -1}
  {#if live && ((l === 'fresh' && r.verdict && (!p.mine || r.error)) || p.conflicts || (p.checks && s.id !== 'checks') || (p.newcomer && !p.mine) || (later >= 0 && s.tone !== 'news') || (p.draft && p.decision === 'changes'))}
    <span class="chips">
      {#if l === 'fresh' && r.verdict && (!p.mine || r.error)}{@render chip(r.error ? 'calm' : choiceTone[r.verdict.choice], `AI: ${r.error ? 'half finished' : choiceName[r.verdict.choice].toLowerCase()}`)}{/if}
      {#if later >= 0 && s.tone !== 'news'}{@render chip('news', commits(later), 'commit')}{/if}
      {#if p.draft && p.decision === 'changes'}{@render chip('bad', 'Changes asked', 'diff')}{/if}
      {@render checked(s.id === 'checks' ? '' : p.checks)}
      {#if p.conflicts && s.id !== 'conflict'}{@render chip('bad', 'Conflicts', 'split')}{/if}
      {#if p.newcomer && !p.mine}{@render chip('calm', 'New here', 'person')}{/if}
    </span>
  {/if}
  <span class="sub"><span>#{p.number}</span><span class="cut" class:strong={p.mine}>{p.mine ? 'You' : p.author}</span><span>{ago(p.updated)}</span><span class="n" title="Lines added and removed">+{p.added} −{p.removed}</span><Lamps items={l === 'none' ? three : r.axes} look={l} /></span>
{/snippet}

{#snippet issue(i: Issue)}
  {@const t = app.triages[i.number]}{@const l = lookIssue(t)}
  {#if i.labels.length}<span class="chips">{#each i.labels.slice(0, 3) as x}<span class="chip tone-calm"><i class="hue" style:background="#{x.color}"></i><span class="cut">{x.name}</span></span>{/each}</span>{/if}
  <span class="sub"><span>#{i.number}</span><span class="cut" class:strong={i.mine}>{i.mine ? 'You' : i.author}</span><span>{ago(i.updated)}</span>{#if i.votes}<span>👍 {i.votes}</span>{/if}{#if i.comments}<span class="with"><Icon name="comment" size={12} />{i.comments}</span>{/if}<Lamps items={l === 'none' ? triple : t.answers} look={l} /></span>
{/snippet}

{#snippet work(w: Work)}
  {@const c = app.checks[w.id]}
  {#if w.stage === 'opened' && !w.over && w.pr_checks && w.pr_news !== 'Its checks fail'}<span class="chips">{@render checked(w.pr_checks)}</span>{/if}
  <span class="sub"><span class="cut">{w.repo}#{w.issue}</span><span>{ago(w.updated)}</span>{#if w.pr_number}<span>Pull request #{w.pr_number}</span>{/if}<Lamps items={c ? c.axes : three} look={!c || !['running', 'done'].includes(c.state) ? 'none' : c.state === 'running' ? 'running' : 'fresh'} /></span>
{/snippet}

{#snippet need(n: Need)}
  {#if n.ai || n.draft || (n.checks && n.state !== 'checks')}<span class="chips">{#if n.draft}{@render chip('calm', 'Draft', 'draft')}{/if}{#if n.ai}{@render chip(choiceTone[n.ai], `AI: ${choiceName[n.ai].toLowerCase()}`)}{/if}{@render checked(n.state === 'checks' ? '' : n.checks)}</span>{/if}
  <span class="sub"><span class="cut">{n.repo}#{n.number}</span>{#if n.at}<span>{ago(n.at)}</span>{/if}</span>
{/snippet}

<section class="list" aria-label="List">
  <header>
    {#if app.view === 'agents'}<h2 class="grow">Agents</h2>{@render help()}
    {:else if app.view === 'inbox'}<h2 class="grow">Needs you</h2>{@render help()}<button class="icon" aria-label="Look again" title={app.looked.at ? `Looked ${ago(app.looked.at)}` : 'Look again'} onclick={() => app.lookNow()}><span class:spin={app.looking}><Icon name="reload" size={15} /></span></button>
    {:else if hits}<h2 class="grow cut">“{hits.text}” on GitHub</h2><button class="btn small" onclick={leave}>Back to the list</button>
    {:else}
      <div class="states" role="group" aria-label="State">{#each states as [id, name]}<button class:on={app.shown[kind] === id} aria-pressed={app.shown[kind] === id} onclick={() => app.show(kind, id)}>{name}</button>{/each}</div>
      <span class="grow"></span>
      {@render help()}
      <button class="icon" aria-label="Reload" title="Reload (F5)" onclick={() => app.reload()}><span class:spin={app.loading[kind]}><Icon name="reload" size={15} /></span></button>
    {/if}
  </header>
  <div class="find"><Icon name="search" size={14} /><input id="find" placeholder={app.view === 'inbox' ? 'Find in the inbox' : app.view === 'agents' ? 'Find an agent' : `Find ${kind === 'pulls' ? 'a pull request' : 'an issue'}`} bind:value={find} spellcheck="false" onkeydown={(e) => { if (e.key === 'Escape') { leave(); e.currentTarget.blur(); } if (e.key === 'Enter' && !other) wide(); }} /></div>
  {#if !other && !hits && app.shown[kind] === 'open'}
    <div class="only" role="group" aria-label="What the AI says">{#each filters as [id, name, n]}<button class:on={only[kind] === id} aria-pressed={only[kind] === id} title={id === 'all' ? 'Everything' : `By what the AI says: ${name.toLowerCase()}`} onclick={() => (only[kind] = id)}>{name}{#if n}<small>{n}</small>{/if}</button>{/each}</div>
  {/if}

  <div class="rows" class:marking={app.marked.length > 0} bind:this={box}>
    {#if app.view === 'inbox' && app.looked.trouble}<p class="late">GitHub didn't answer the last time: {app.looked.trouble}</p>{/if}
    {#if !other && trouble}
      <div class="empty"><b>GitHub didn't answer</b><span class="select">{trouble}</span><button class="btn small" onclick={() => (hits ? wide() : app.load(kind))}>Try again</button></div>
    {:else if !other && !source}
      {#each { length: 6 } as _, i}<div class="ghost pulse" style:animation-delay="{i * 90}ms"><i></i><i></i></div>{/each}
    {:else}
      {#each groups as g (`${app.view}:${g.id}`)}<section class="part" aria-label={g.name || undefined}>
        {#if g.id}
          <div class="group tone-{g.tone}"><h3><button class="fold" aria-expanded={!closed(g.id)} title={closed(g.id) ? 'Unfold' : 'Fold'} onclick={() => fold(g.id)}><i class="dot" aria-hidden="true"></i>{g.name}</button></h3><span class="count">{g.rows.length}</span><span class="grow"></span>
            {#if app.view === 'inbox' && g.id === 'new' && g.rows.length > 1}<button class="link faint" onclick={() => app.aside(g.rows.map((r) => r.x))}>Put all aside</button>{/if}<span class="chev faint" aria-hidden="true"><Icon name={closed(g.id) ? 'right' : 'down'} size={13} /></span></div>
        {/if}
        {#if !closed(g.id)}
          {#each g.rows as { id, s, x } (id)}
            {@const n = id as number}{@const busy = app.view === 'agents' ? s.group === 'busy' : app.view === 'pulls' ? lamp(x) === 'running' : app.view === 'issues' && read(x) === 'running'}
            <div class="item" class:need={app.view === 'inbox'} class:on={chosen === id} class:quiet={s.id === 'draft'} class:marked={!other && app.marked.includes(n)}>
              <span class="lead"><Sign tone={s.tone} icon={s.icon} {busy} /></span>
              {#if !other}<button class="box" role="checkbox" aria-checked={app.marked.includes(n)} aria-label="Select {id}" title="Select" onclick={() => app.mark(n)}><i>{#if app.marked.includes(n)}<Icon name="check" size={13} />{/if}</i></button>{/if}
              <button class="open" onclick={(e) => (!other && (e.ctrlKey || e.shiftKey) ? app.mark(n) : open(id))}>
                <span class="title">{x.title}</span>
                {#if (busy && !other) || !split || !s.id.match(/^(new|issue)$/)}<span class="how tone-{s.tone}">{busy && !other ? 'The AI is reading it' : s.text}</span>{/if}
                {#if app.view === 'inbox'}{@render need(x)}{:else if app.view === 'agents'}{@render work(x)}{:else if app.view === 'pulls'}{@render pull(x, s)}{:else}{@render issue(x)}{/if}
              </button>
              {#if app.view === 'inbox'}<button class="icon off" title="Not now. It comes back when something changes" aria-label="Put {x.title} aside" onclick={() => app.aside([x])}><Icon name="archive" size={14} /></button>{/if}
            </div>
          {/each}
        {/if}
      </section>{/each}
      {#if !rows.length}
        <div class="empty">
          {#if app.view === 'inbox'}{#if app.inbox.length}<b>Nothing matches</b>{:else if !app.looked.at}<b class="pulse">Asking GitHub</b>{:else}<b>Nothing needs you</b>This list covers all your repositories: agents that wait for you, reviews to decide, answers to give, and what is new.{/if}
          {:else if app.view === 'agents'}{#if app.works.length}<b>Nothing matches</b>{:else}<b>No agents yet</b>Open an issue and choose “Give to an agent”. It writes the fix, tests it, and you decide what happens with it.{/if}
          {:else if hits}<b>GitHub found nothing</b>Nothing in {app.name} matches, open or closed.{:else if source?.items.length}<b>Nothing matches</b><button class="link" onclick={() => { find = ''; only[kind] = 'all'; }}>Show all</button>{:else}<b>{kind === 'pulls' ? 'No pull requests here' : 'No issues here'}</b>{app.shown[kind] === 'open' ? 'All tracks are clear.' : ''}{/if}
        </div>
      {/if}
      {#if !other && source?.next && (hits || !q)}<button class="btn small more" disabled={app.loading[kind]} onclick={() => (hits ? app.search(kind, hits.text, true) : app.load(kind, true))}>{app.loading[kind] ? 'Loading' : `Show more of ${source.total}`}</button>{/if}
      {#if !other && q && !hits}<button class="btn small more" onclick={wide}><Icon name="search" size={13} />Search all of GitHub’s {kind === 'pulls' ? 'pull requests' : 'issues'} here</button>{/if}
    {/if}
  </div>

  {#if !other && app.shown[kind] === 'open'}
    {#if app.marked.length}
      <footer>
        <b>{app.marked.length} selected</b><span class="grow"></span>
        {#if kind === 'pulls'}<button class="btn main small" onclick={() => app.review($state.snapshot(app.marked))}>Review</button>
        {:else}<button class="btn small" onclick={() => app.triage($state.snapshot(app.marked))}>Look into</button><button class="btn main small" onclick={() => app.claim($state.snapshot(app.marked))}>Give to agents</button>{/if}
        <button class="icon" aria-label="Clear the selection" onclick={() => (app.marked = [])}><Icon name="close" size={14} /></button>
      </footer>
    {:else if unseen.length > 1 && !hits}
      <footer><button class="btn small quiet all" onclick={() => (app.marked = unseen.slice(0, 20))}>Select the {Math.min(20, unseen.length)} {app.view === 'issues' ? 'not read by AI' : 'without AI review'}</button></footer>
    {/if}
  {/if}
</section>

<style>
  .list { display: flex; flex-direction: column; min-height: 0; min-width: 0; border-top: 1px solid var(--line); border-left: 1px solid var(--line); }
  header { display: flex; align-items: center; height: 50px; padding: 0 9px 0 12px; } h2 { font-size: 1.1em; padding-left: 3px; }
  .states { display: flex; gap: 2px; padding: 3px; border-radius: 9px; background: var(--raise); } .states button { color: var(--soft); font-weight: 600; padding: 3px 11px; border-radius: 6px; } .states button:hover { color: var(--text); } .states .on { color: var(--text); background: var(--press); }
  .find { display: flex; align-items: center; gap: 8px; margin: 0 12px 8px; height: 32px; padding: 0 10px; border: 1px solid var(--line); border-radius: var(--radius); color: var(--faint); background: var(--bg); } .find:focus-within { border-color: var(--soft); }
  .find input { flex: 1; min-width: 0; border: 0; background: none; color: var(--text); user-select: text; }
  .only { display: flex; gap: 3px; padding: 0 12px 9px; flex-wrap: wrap; } .only button { height: 25px; padding: 0 8px; border-radius: 6px; color: var(--soft); font-size: 0.93em; } .only button:hover { background: var(--hover); } .only .on { background: var(--press); color: var(--text); } .only small { color: var(--faint); margin-left: 5px; font-size: 0.93em; font-variant-numeric: tabular-nums; }
  .rows { flex: 1; overflow-y: auto; min-height: 0; padding: 0 8px 10px; }
  .group { position: sticky; top: 0; z-index: 2; display: flex; align-items: center; gap: 8px; height: 36px; margin: 0 -8px; padding: 0 16px 0 18px; background: var(--side); border-top: 1px solid var(--line); } .part:has(.item) + .part { margin-top: 12px; }
  .group h3 { font: 650 0.93em var(--sans); letter-spacing: 0; color: var(--text); } .fold { display: flex; align-items: center; gap: 11px; height: 26px; } .fold::before { content: ''; position: absolute; inset: 0; } .group .link { position: relative; font-size: 0.93em; } .group:hover .chev { color: var(--text); } .dot { width: 9px; height: 9px; border-radius: 50%; background: var(--t); margin-left: 9px; }
  .count { min-width: 20px; height: 19px; padding: 0 6px; border-radius: 10px; background: var(--tw); color: var(--t); font-size: 0.82em; font-weight: 650; display: grid; place-items: center; font-variant-numeric: tabular-nums; } .chev { display: grid; }
  .item { position: relative; border-radius: 9px; } .item + .item { margin-top: 2px; } .item:hover { background: var(--hover); } .item.on { background: var(--press); }
  .open { display: block; width: 100%; padding: 10px 12px 11px 50px; border-radius: 9px; } .lead { position: absolute; left: 11px; top: 12px; pointer-events: none; }
  .title { font-weight: 600; line-height: 1.38; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; overflow-wrap: anywhere; } .quiet .title { color: var(--soft); font-weight: 550; }
  .how { display: block; margin-top: 1px; color: var(--t); font-weight: 600; font-size: 0.95em; line-height: 1.45; overflow-wrap: anywhere; }
  .chips { display: flex; flex-wrap: wrap; gap: 5px; margin: 6px 0 3px; } .sub { display: flex; flex-wrap: wrap; align-items: center; gap: 0 10px; white-space: nowrap; margin-top: 3px; font-size: 0.9em; color: var(--faint); } .on .sub, .on .only small { color: var(--soft); } .strong { color: var(--text); } .n { font-variant-numeric: tabular-nums; } .sub .cut { flex: 1 1 3em; max-width: max-content; min-width: 0; } .sub > :global(.lamps) { margin-left: auto; }
  .list { container: list / inline-size; } @container list (max-width: 24em) { .sub .n { display: none; } .sub { gap: 0 8px; } }
  .with { display: inline-flex; align-items: center; gap: 4px; } .hue { width: 8px; height: 8px; border-radius: 50%; flex: none; box-shadow: 0 0 0 1px var(--line-strong); }
  /* The sign makes way for the box as soon as somebody wants to select something. */
  .box { position: absolute; left: 0; top: 0; bottom: 0; width: 46px; display: grid; justify-items: center; align-content: start; padding: 12px 0 0 4px; z-index: 1; } .box i { width: 28px; height: 28px; border-radius: 8px; display: grid; place-items: center; background: var(--press); opacity: 0; } .box i::before { content: ''; grid-area: 1 / 1; width: 15px; height: 15px; border: 1.5px solid var(--soft); border-radius: 4px; } .box i > :global(svg) { grid-area: 1 / 1; }
  .item:hover .box i, .box:focus-visible i, .marking .box i { opacity: 1; } .box:hover i::before { border-color: var(--text); } .marked .box i { color: var(--button-text); background: var(--accent-wash); } .marked .box i::before { background: var(--button); border-color: var(--button); } .item:hover:has(.box) .lead, .marking .lead, .item:has(.box:focus-visible) .lead { opacity: 0; } .on .box i { background: var(--press); }
  .more { margin: 12px auto; display: flex; max-width: 100%; height: auto; min-height: 27px; padding: 3px 9px; white-space: normal; }
  .late { padding: 4px 9px 8px; color: var(--mid); font-size: 0.93em; overflow-wrap: anywhere; }
  .off { position: absolute; right: 6px; top: 6px; opacity: 0; background: var(--press); } .need:hover .off, .off:focus-visible { opacity: 1; }
  .ghost { padding: 13px 14px; } .ghost i { display: block; height: 11px; border-radius: 4px; background: var(--hover); } .ghost i + i { width: 45%; margin-top: 8px; }
  footer { display: flex; align-items: center; gap: 7px; padding: 8px 9px 8px 14px; border-top: 1px solid var(--line); min-height: 46px; } footer .all { margin: 0 auto; }
  .icon > span { display: grid; } .spin { animation: spin 0.9s linear infinite; } @keyframes spin { to { transform: rotate(1turn); } }
</style>
