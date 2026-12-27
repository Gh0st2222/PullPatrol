<script lang="ts">
  import { app } from '../lib/store.svelte';
  import type { Issue, Need, Pull } from '../lib/types';
  import { ago, choiceName, look, lookIssue, nextName, standName } from '../lib/words';
  import Icon from './Icon.svelte';
  import Lamps from './Lamps.svelte';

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
  const picked = $derived(hits ? 'all' : only[kind]);
  const has = (x: Pull | Issue) => {
    const q = find.trim().toLowerCase().replace(/^#/, '');
    return !!hits || !q || `${x.number} ${x.title} ${x.author} ${x.labels.map((l) => l.name).join(' ')}`.toLowerCase().includes(q);
  };
  const lamp = (p: Pull) => look(app.reviews[p.number], p);
  const good = (p: Pull) => lamp(p) === 'fresh' && app.reviews[p.number].verdict?.choice === 'approve';
  const troubled = (p: Pull) => ['fresh', 'old'].includes(lamp(p)) && !good(p) && app.reviews[p.number].verdict?.choice !== 'approve';
  const filters = $derived(kind === 'pulls'
    ? [['all', 'All'], ['new', 'Not reviewed'], ['bad', 'With problems'], ['good', 'Good to go']]
    : [['all', 'All'], ['new', 'Not looked at'], ['work', 'Ready'], ['other', 'Need an answer']]);
  const pulls = $derived(kind !== 'pulls' ? [] : ((source?.items ?? []) as Pull[]).filter((p) => has(p) && (picked === 'all' || (picked === 'new' && ['none', 'old'].includes(lamp(p))) || (picked === 'bad' && troubled(p)) || (picked === 'good' && good(p)))));
  const issues = $derived(kind !== 'issues' ? [] : ((source?.items ?? []) as Issue[]).filter((i) => {
    const t = app.triages[i.number], l = lookIssue(t);
    return has(i) && (picked === 'all' || (picked === 'new' && l === 'none') || (l === 'fresh' && (picked === 'work' ? t.next === 'work' : picked === 'other' && t.next !== 'work')));
  }));
  const works = $derived(app.works.filter((w) => !find.trim() || `${w.title} ${w.repo} ${w.issue}`.toLowerCase().includes(find.trim().toLowerCase())));
  const groups: [string, string][] = [['agents', 'Your agents'], ['reviews', 'Your decision'], ['yours', 'Your pull requests'], ['answers', 'Your answer'], ['new', 'New']];
  const needs = $derived(app.inbox.filter((n) => !find.trim() || `${n.title} ${n.repo} ${n.number} ${n.who} ${n.why}`.toLowerCase().includes(find.trim().toLowerCase())));
  const nid = (n: Need) => `${n.repo}#${n.number}${n.work}`;
  const states = $derived(kind === 'pulls' ? [['open', 'Open'], ['merged', 'Merged'], ['closed', 'Closed']] : [['open', 'Open'], ['closed', 'Closed']]);
  const ids = $derived<(number | string)[]>(app.view === 'inbox' ? needs.map(nid) : app.view === 'agents' ? works.map((w) => w.id) : app.view === 'pulls' ? pulls.map((p) => p.number) : issues.map((i) => i.number));
  const agentOn = (n: number) => app.works.find((w) => w.repo === app.name && w.issue === n);
  const unseen = $derived(kind === 'pulls' ? pulls.filter((p) => ['none', 'old'].includes(lamp(p))).map((p) => p.number) : issues.filter((i) => lookIssue(app.triages[i.number]) === 'none').map((i) => i.number));

  const open = (id: number | string) => (app.view === 'inbox' ? app.tend(needs.find((n) => nid(n) === id)!) : app.view === 'agents' ? (app.sel.agents = id as string) : app.view === 'pulls' ? app.openPull(id as number) : app.openIssue(id as number));
  function key(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey || app.sheet || app.gallery || document.querySelector('[role=dialog]') || /^(INPUT|TEXTAREA|SELECT|VIDEO)$/.test((e.target as HTMLElement).tagName)) return;
    const step = { j: 1, k: -1, ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step && !(e.key.startsWith('Arrow') && !box?.contains(e.target as Node))) {
      e.preventDefault();
      const at = ids.indexOf(app.view === 'inbox' ? (app.need ? nid(app.need) : '') : app.sel[app.view]), to = ids[at < 0 ? 0 : Math.min(ids.length - 1, Math.max(0, at + step))];
      if (to !== undefined) { open(to); requestAnimationFrame(() => box?.querySelector('.on')?.scrollIntoView({ block: 'nearest' })); }
    }
    if (e.key === 'Escape') app.marked = [];
  }
  const trouble = $derived(other ? '' : hits ? hits.trouble : app.trouble[kind]);
  const wide = () => { if (find.trim()) app.search(kind, find.trim()); };
  const shut = () => { app.found = null; find = ''; };
</script>

<svelte:window onkeydown={key} />

{#snippet row(id: number, on: boolean, body: any, x: any)}
  <div class="item" class:on class:marked={app.marked.includes(id)}>
    <button class="box" role="checkbox" aria-checked={app.marked.includes(id)} aria-label="Select {id}" onclick={() => app.mark(id)}><i>{#if app.marked.includes(id)}<Icon name="check" size={12} />{/if}</i></button>
    <button class="open" onclick={(e) => (e.ctrlKey || e.shiftKey ? app.mark(id) : open(id))}>{@render body(x)}</button>
  </div>
{/snippet}

{#snippet pull(p: Pull)}
  {@const r = app.reviews[p.number]}{@const l = lamp(p)}
  <span class="top"><Lamps items={l === 'none' ? three : r.axes} look={l} /><span class="title">{p.title}</span></span>
  <span class="sub"><span>#{p.number}</span><span class="cut">{p.author}</span><span>{ago(p.updated)}</span></span>
  {#if p.draft || p.conflicts || p.checks === 'bad' || p.decision === 'approved' || p.decision === 'changes' || p.newcomer || l === 'fresh' || l === 'old'}
    <span class="sub">
      {#if l === 'fresh' && r.verdict && p.state === 'open'}<span class={r.verdict.choice === 'approve' ? 'ok' : r.verdict.choice === 'comment' ? 'mid' : 'bad'}>AI: {r.error ? 'half finished' : choiceName[r.verdict.choice].toLowerCase()}</span>{/if}
      {#if l === 'old' && p.state === 'open'}<span>New commits since the review</span>{/if}
      {#if p.decision === 'approved'}<span class="ok">Approved</span>{:else if p.decision === 'changes'}<span>Changes asked</span>{/if}
      {#if p.draft}<span>Draft</span>{/if}{#if p.conflicts}<span class="mid">Conflicts</span>{/if}{#if p.checks === 'bad'}<span class="bad">Checks fail</span>{/if}{#if p.newcomer}<span>New here</span>{/if}
    </span>
  {/if}
{/snippet}

{#snippet issue(i: Issue)}
  {@const t = app.triages[i.number]}{@const l = lookIssue(t)}{@const w = agentOn(i.number)}
  <span class="top"><Lamps items={l === 'none' ? triple : t.answers} look={l} /><span class="title">{i.title}</span></span>
  <span class="sub"><span>#{i.number}</span><span class="cut">{i.author}</span><span>{ago(i.updated)}</span>{#if i.votes}<span>👍 {i.votes}</span>{/if}{#if i.comments}<span class="with"><Icon name="comment" size={12} />{i.comments}</span>{/if}</span>
  {#if l === 'fresh' || w || i.pulls.length || i.assignees.length || i.labels.length}
    <span class="sub">
      {#if w}<span class="with strong"><Icon name="bolt" size={12} />{standName(w)}</span>{:else if l === 'fresh'}<span class="strong">{nextName[t.next]}</span>{/if}
      {#if i.pulls.length}<span>Pull request #{i.pulls[0]}</span>{/if}
      {#if i.assignees.length}<span class="with"><Icon name="person" size={12} />{i.assignees.join(', ')}</span>{/if}
      {#each i.labels.slice(0, 3) as x}<span class="with"><i class="hue" style:background="#{x.color}"></i>{x.name}</span>{/each}
    </span>
  {/if}
{/snippet}

<section class="list" aria-label="List">
  <header>
    {#if app.view === 'agents'}<h2 class="grow">Agents</h2>
    {:else if app.view === 'inbox'}<h2 class="grow">Needs you</h2><button class="icon" aria-label="Look again" title={app.looked.at ? `Looked ${ago(app.looked.at)}` : 'Look again'} onclick={() => app.lookNow()}><span class:spin={app.looking}><Icon name="reload" size={15} /></span></button>
    {:else if hits}<h2 class="grow cut">“{hits.text}” on GitHub</h2><button class="btn small" onclick={shut}>Back to the list</button>
    {:else}
      <div class="states" role="group" aria-label="State">{#each states as [id, name]}<button class:on={app.shown[kind] === id} aria-pressed={app.shown[kind] === id} onclick={() => app.show(kind, id)}>{name}</button>{/each}</div>
      <span class="grow"></span>
      <button class="icon" aria-label="Reload" title="Reload (F5)" onclick={() => app.reload()}><span class:spin={app.loading[kind]}><Icon name="reload" size={15} /></span></button>
    {/if}
  </header>
  <div class="find"><Icon name="search" size={14} /><input id="find" placeholder={app.view === 'inbox' ? 'Find in the inbox' : app.view === 'agents' ? 'Find an agent' : `Find ${kind === 'pulls' ? 'a pull request' : 'an issue'}`} bind:value={find} spellcheck="false" onkeydown={(e) => { if (e.key === 'Escape') { shut(); e.currentTarget.blur(); } if (e.key === 'Enter' && !other) wide(); }} /></div>
  {#if !other && !hits && app.shown[kind] === 'open'}
    <div class="only" role="group" aria-label="Filter">{#each filters as [id, name]}<button class:on={only[kind] === id} aria-pressed={only[kind] === id} onclick={() => (only[kind] = id)}>{name}</button>{/each}</div>
  {/if}

  <div class="rows" bind:this={box}>
    {#if app.view === 'inbox'}
      {#if app.looked.trouble}<p class="late">GitHub didn't answer the last time: {app.looked.trouble}</p>{/if}
      {#each groups as [id, name] (id)}
        {@const all = needs.filter((n) => n.group === id)}
        {#if all.length}
          <div class="group"><h3>{name}</h3>{#if id === 'new' && all.length > 1}<button class="link faint" onclick={() => app.aside(all)}>Put all aside</button>{/if}</div>
          {#each all as n (nid(n))}
            <div class="item need" class:on={app.need && nid(app.need) === nid(n)}>
              <button class="open plain" onclick={() => app.tend(n)}>
                <span class="top"><span class="what"><Icon name={n.kind === 'work' ? 'bolt' : n.kind === 'issue' ? 'issue' : 'pull'} size={15} /></span><span class="title">{n.title}</span></span>
                <span class="sub near"><span class={n.bad ? 'bad' : 'strong'}>{n.why}</span></span>
                <span class="sub near"><span class="cut">{n.repo}#{n.number}</span>{#if n.at}<span>{ago(n.at)}</span>{/if}</span>
              </button>
              <button class="icon off" title="Not now. It comes back when something changes" aria-label="Put {n.title} aside" onclick={() => app.aside([n])}><Icon name="check" size={14} /></button>
            </div>
          {/each}
        {/if}
      {/each}
      {#if !needs.length}<div class="empty">{#if app.inbox.length}<b>Nothing matches</b>{:else if !app.looked.at}<b class="pulse">Asking GitHub</b>{:else}<b>Nothing needs you</b>This list covers all your repositories: agents that wait for you, reviews to decide, answers to give, and what is new.{/if}</div>{/if}
    {:else if app.view === 'agents'}
      {#each works as w (w.id)}
        {@const c = app.checks[w.id]}{@const asks = app.asks(w).length}
        <div class="item" class:on={app.sel.agents === w.id}><button class="open plain" onclick={() => (app.sel.agents = w.id)}>
          <span class="top"><Lamps items={c ? c.axes : three} look={!c || !['running', 'done'].includes(c.state) ? 'none' : c.state === 'running' ? 'running' : 'fresh'} /><span class="title">{w.title}</span></span>
          <span class="sub"><span class:strong={asks || w.stage === 'ready' || !!w.pr_news} class:pulse={!asks && ['working', 'checking', 'preparing'].includes(w.stage)}>{asks ? 'Has a question for you' : standName(w)}</span></span>
          <span class="sub"><span class="cut">{w.repo}#{w.issue}</span><span>{ago(w.updated)}</span>{#if w.pr_number}<span>Pull request #{w.pr_number}</span>{/if}</span>
        </button></div>
      {:else}<div class="empty"><b>No agents yet</b>Open an issue and choose “Give to an agent”. It writes the fix, tests it, and you decide what happens with it.</div>{/each}
    {:else if trouble}
      <div class="empty"><b>GitHub didn't answer</b><span class="select">{trouble}</span><br /><br /><button class="btn small" onclick={() => (hits ? wide() : app.load(kind))}>Try again</button></div>
    {:else if !source}
      {#each { length: 6 } as _, i}<div class="ghost pulse" style:animation-delay="{i * 90}ms"><i></i><i></i></div>{/each}
    {:else}
      {#if kind === 'pulls'}{#each pulls as p (p.number)}{@render row(p.number, app.sel.pulls === p.number, pull, p)}{/each}
      {:else}{#each issues as i (i.number)}{@render row(i.number, app.sel.issues === i.number, issue, i)}{/each}{/if}
      {#if !ids.length}
        <div class="empty">{#if hits}<b>GitHub found nothing</b>Nothing in {app.name} matches, open or closed.{:else if source.items.length}<b>Nothing matches</b><button class="link" onclick={() => { find = ''; only[kind] = 'all'; }}>Show all</button>{:else}<b>{kind === 'pulls' ? 'No pull requests here' : 'No issues here'}</b>{app.shown[kind] === 'open' ? 'All tracks are clear.' : ''}{/if}</div>
      {/if}
      {#if source.next && (hits || !find.trim())}<button class="btn small more" disabled={app.loading[kind]} onclick={() => (hits ? app.search(kind, hits.text, true) : app.load(kind, true))}>{app.loading[kind] ? 'Loading' : `Show more of ${source.total}`}</button>{/if}
      {#if find.trim() && !hits}<button class="btn small more" onclick={wide}><Icon name="search" size={13} />Search all of GitHub’s {kind === 'pulls' ? 'pull requests' : 'issues'} here</button>{/if}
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
      <footer><button class="btn small quiet all" onclick={() => (app.marked = unseen.slice(0, 20))}>Select the {Math.min(20, unseen.length)} nobody has looked at</button></footer>
    {/if}
  {/if}
</section>

<style>
  .list { display: flex; flex-direction: column; min-height: 0; min-width: 0; border-top: 1px solid var(--line); border-left: 1px solid var(--line); }
  header { display: flex; align-items: center; height: 46px; padding: 0 9px 0 14px; } h2 { font-size: 1.1em; }
  .states { display: flex; gap: 14px; } .states button { color: var(--faint); font-weight: 600; padding: 4px 0; } .states button:hover { color: var(--text); } .states .on { color: var(--text); }
  .find { display: flex; align-items: center; gap: 8px; margin: 0 12px 8px; height: 32px; padding: 0 10px; border: 1px solid var(--line); border-radius: var(--radius); color: var(--faint); background: var(--bg); } .find:focus-within { border-color: var(--soft); }
  .find input { flex: 1; min-width: 0; border: 0; background: none; color: var(--text); user-select: text; }
  .only { display: flex; gap: 3px; padding: 0 12px 9px; flex-wrap: wrap; } .only button { height: 25px; padding: 0 9px; border-radius: 6px; color: var(--soft); font-size: 0.93em; } .only button:hover { background: var(--hover); } .only .on { background: var(--press); color: var(--text); }
  .rows { flex: 1; overflow-y: auto; min-height: 0; padding: 0 6px 8px; }
  .item { position: relative; border-radius: 8px; } .item + .item { margin-top: 1px; } .item:hover { background: var(--hover); } .item.on { background: var(--press); }
  .open { display: block; width: 100%; padding: 9px 11px 10px 32px; border-radius: 8px; } .open.plain { padding-left: 11px; }
  .box { position: absolute; left: 0; top: 0; bottom: 0; width: 32px; display: grid; justify-items: center; padding-top: 12px; align-content: start; z-index: 1; }
  .box i { width: 15px; height: 15px; border: 1.3px solid var(--line-strong); border-radius: 4px; display: grid; place-items: center; } .on .box i { border-color: var(--faint); } .box:hover i { border-color: var(--text); } .marked .box i { background: var(--button); border-color: var(--button); color: var(--button-text); }
  .top { display: flex; gap: 10px; } .top :global(.lamps) { margin-top: 4px; }
  .title { font-weight: 550; line-height: 1.4; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; overflow-wrap: anywhere; }
  .sub { display: flex; flex-wrap: wrap; gap: 0 11px; margin: 2px 0 0 55px; font-size: 0.9em; color: var(--faint); } .strong { color: var(--text); }
  .with { display: inline-flex; align-items: center; gap: 4px; } .hue { width: 8px; height: 8px; border-radius: 50%; border: 1px solid var(--line-strong); }
  .more { margin: 10px auto; display: flex; max-width: 100%; height: auto; min-height: 27px; padding: 3px 9px; white-space: normal; }
  .group { display: flex; align-items: center; justify-content: space-between; padding: 13px 9px 5px; } .group h3 { font-size: 0.93em; color: var(--soft); } .group:first-child { padding-top: 3px; } .late { padding: 4px 9px 8px; color: var(--mid); font-size: 0.93em; overflow-wrap: anywhere; }
  .what { color: var(--faint); margin-top: 1px; flex: none; } .sub.near { margin-left: 26px; } .off { position: absolute; right: 5px; top: 5px; opacity: 0; background: var(--press); } .need:hover .off, .off:focus-visible { opacity: 1; }
  .ghost { padding: 13px 14px; } .ghost i { display: block; height: 11px; border-radius: 4px; background: var(--hover); } .ghost i + i { width: 45%; margin-top: 8px; }
  footer { display: flex; align-items: center; gap: 7px; padding: 8px 9px 8px 14px; border-top: 1px solid var(--line); min-height: 46px; } footer .all { margin: 0 auto; }
  .spin { display: block; animation: spin 0.9s linear infinite; } @keyframes spin { to { transform: rotate(1turn); } }
</style>
