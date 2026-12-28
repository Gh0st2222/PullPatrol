<script lang="ts">
  import { app } from '../lib/store.svelte';
  import type { Issue, Need, Pull, QueueItem, Work } from '../lib/types';
  import { board, checksSay, nid, paused, waiting, type Part, type Row } from '../lib/board.svelte';
  import { after, checking, choiceTone, commits, issueStanding, stages, standing, type Standing, type Tone } from '../lib/state';
  import { ago, base, choiceName, look, lookIssue, many } from '../lib/words';
  import Icon from './Icon.svelte';
  import Lamps from './Lamps.svelte';
  import Sign from './Sign.svelte';
  import Stages from './Stages.svelte';

  const none = (ids: string[]) => ids.map((id) => ({ id, grade: null }));
  const three = none(['works', 'safe', 'fits']), triple = none(['real', 'clear', 'fits']);
  let find = $state(''), only = $state('all'), picking = $state(false);
  let box = $state<HTMLDivElement>(), menu = $state<HTMLDivElement>();
  // What was typed for one list means nothing in another.
  $effect(() => { void [app.view, app.name]; find = ''; picking = false; });
  const kind = $derived(app.view === 'issues' ? 'issues' : 'pulls'), other = $derived(app.view === 'agents' || app.view === 'inbox');
  /** What the search on GitHub found takes the place of the list. */
  const hits = $derived(!other && app.found?.kind === kind ? app.found : null);
  const source = $derived(hits ? hits.page : app[kind]);
  const q = $derived(find.trim().toLowerCase());
  const lamp = (p: Pull) => look(app.reviews[p.number], p);

  const text = (r: Row) => { const x = r.pull ?? r.issue; return x ? `${x.number} ${x.title} ${x.author} ${x.labels.map((l) => l.name).join(' ')}` : r.work ? `${r.work.title} ${r.work.repo} ${r.work.issue}` : r.need ? `${r.need.title} ${r.need.repo} ${r.need.number} ${r.need.who} ${r.need.why}` : `${r.mate!.name} ${r.mate!.b.title} ${r.mate!.b.repo}`; };
  /** Among open ones there are stages. What is merged, closed or found by a search is one plain list. */
  const live = $derived(other || (!hits && app.shown[kind] === 'open'));
  /** Whoever looks for something looks everywhere. */
  const stage = $derived(!live ? '' : app.view === 'inbox' || q ? 'all' : app.stage[app.view]);
  const title = $derived(app.view === 'inbox' ? 'Needs you' : !live ? (app.shown[kind] === 'merged' ? 'Merged' : 'Closed') : q ? 'In all stages' : stage === 'all' ? (other ? 'All agents' : 'All open') : (stages[app.view].find((s) => s.id === stage)?.name ?? ''));
  const old = (x: any): Row => (app.view === 'pulls' ? { id: x.number, pull: x, s: standing(x, app.reviews[x.number], board.push) } : { id: x.number, issue: x, s: issueStanding(x, app.triages[x.number], undefined, board.me) });
  /** What the AI says about the newest version. Only where decisions are made, there it saves the most time. */
  const good = (r: Row) => !!r.pull && lamp(r.pull) === 'fresh' && app.reviews[r.pull.number].verdict?.choice === 'approve' && !app.reviews[r.pull.number].error;
  const verdicts = $derived(app.view === 'pulls' && (stage === 'decide' || stage === 'delivered') && !q);
  const fits = (r: Row) => !verdicts || only === 'all' || (only === 'good') === good(r);
  const here = $derived((live ? board.rows(app.view) : (source?.items ?? []).map(old)).filter((r) => (!q || !!hits || text(r).toLowerCase().includes(q.replace(/^#/, '')))));
  const inside = $derived(stage === 'all' || !live ? here : here.filter((r) => board.at(r, stage)));
  const parts = $derived<Part[]>(live ? board.parts(app.view, stage, here.filter(fits)) : [{ id: '', name: '', tone: 'calm', rows: here }]);
  /** The queue is one for all repositories, so it is shown as it is, and not split by anything. */
  const line = $derived(live && !other && stage === 'queue');

  let shut = $state<Record<string, boolean>>((() => { try { return JSON.parse(localStorage.getItem('shut') ?? '{}'); } catch { return {}; } })());
  const place = (id: string) => `${app.view}:${stage}:${id}`;
  const closed = (id: string) => !!shut[place(id)] && !q;
  function fold(id: string) { shut[place(id)] = !shut[place(id)]; try { localStorage.setItem('shut', JSON.stringify(shut)); } catch { /* It just opens again next time. */ } }
  const ids = $derived(parts.flatMap((g) => (closed(g.id) ? [] : g.rows.map((r) => r.id))));
  const chosen = $derived(app.view === 'inbox' ? (app.need ? nid(app.need) : '') : app.sel[app.view]);
  /** What is open at the right has gone on to another stage since it was opened here. */
  let from = $state({ id: 0 as number | string, place: '' });
  const moved = $derived.by(() => { const r = live && app.view !== 'inbox' && stage !== 'all' && from.place === `${app.view}:${stage}` && from.id === chosen ? here.find((r) => r.id === chosen && !board.at(r, stage)) : undefined; return r && stages[app.view].find((s) => s.id === (stage === 'queue' && r.doing ? 'now' : r.s.group)); });
  /** What can be marked at once: nobody has read it, and its checks don't fail. */
  const unseen = $derived(!live || other ? [] : inside.filter((r) => !r.doing && (r.pull ? ['none', 'old'].includes(lamp(r.pull)) && r.pull.checks !== 'bad' && !r.pull.draft : lookIssue(app.triages[r.issue!.number]) === 'none')).map((r) => r.id as number));

  /** Those that are left out because their checks fail. */
  const out = $derived(app.view === 'pulls' && live ? inside.filter((r) => !r.doing && !r.pull!.draft && r.pull!.checks === 'bad' && ['none', 'old'].includes(lamp(r.pull!))).length : 0);
  /** What the heading says already isn't repeated in every row. */
  const plain = (s: Standing) => ['new', 'issue', 'decide', 'merge', 'draft'].includes(s.id);

  // Something was opened from elsewhere: the list shows the stage where it is.
  $effect(() => {
    if (!app.reveal || app.view === 'inbox') return;
    const r = board.rows(app.view).find((r) => r.id === app.reveal);
    if (!r) return;
    app.reveal = 0;
    if (app.stage[app.view] !== 'all') app.goto_stage(app.view, r.s.group);
    requestAnimationFrame(() => box?.querySelector('.on')?.scrollIntoView({ block: 'nearest' }));
  });

  function open(r: Row) {
    from = { id: r.id, place: `${app.view}:${stage}` };
    if (r.need) app.tend(r.need);
    else if (r.work) app.sel.agents = r.work.id;
    else if (r.mate) app.follow({ repo: r.mate.b.repo, number: r.mate.b.pull || r.mate.b.number, kind: r.mate.b.pull ? 'pull' : 'issue' });
    else if (r.pull) app.openPull(r.pull.number);
    else app.openIssue(r.issue!.number);
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'Escape' && picking) { picking = false; return; }
    if (e.ctrlKey || e.altKey || e.metaKey || app.sheet || app.gallery || document.querySelector('[role=dialog]') || /^(INPUT|TEXTAREA|SELECT|VIDEO)$/.test((e.target as HTMLElement).tagName)) return;
    const step = { j: 1, k: -1, ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step && !(e.key.startsWith('Arrow') && !box?.contains(e.target as Node))) {
      e.preventDefault();
      const at = ids.indexOf(chosen), to = ids[at < 0 ? 0 : Math.min(ids.length - 1, Math.max(0, at + step))], r = here.find((r) => r.id === to);
      if (r && !r.mate) { open(r); requestAnimationFrame(() => box?.querySelector('.on')?.scrollIntoView({ block: 'nearest' })); }
    }
    if (e.key === 'Escape') app.marked = [];
  }
  const trouble = $derived(other ? '' : hits ? hits.trouble : app.trouble[kind]);
  const wide = () => { if (find.trim()) app.search(kind, find.trim()); };
  const leave = () => { app.found = null; find = ''; };
  const move = async (id: string, by: number) => { const q = await app.do<typeof app.queue>('queue_move', { id, by }); if (q) app.queue = q; };
  /** Where to go when nothing is left here. */
  const next = $derived(live && !other ? stages[app.view].find((s) => s.id !== stage && !s.across && !['draft', 'wait', 'mine'].includes(s.id) && board.count(app.view, s.id)) : undefined);
  async function fresh(repo: string, k: 'pulls' | 'issues') { await app.use(repo); app.go(k); app.goto_stage(k, k === 'pulls' ? 'review' : 'new'); }
</script>

<svelte:window onkeydown={key} onpointerdown={(e) => { if (picking && !menu?.contains(e.target as Node)) picking = false; }} />

{#snippet chip(tone: Tone, text: string, icon = '')}<span class="chip tone-{tone}">{#if icon}<Icon name={icon} size={12} />{/if}<span class="cut">{text}</span></span>{/snippet}

{#snippet checked(state: string, p?: Pull)}{@const c = checking[state]}{#if c}{@render chip(c[0], (p && checksSay(p)) || c[2], c[1])}{/if}{/snippet}

{#snippet help()}<button class="icon" aria-label="What the signs mean" title="What the signs mean (?)" onclick={() => (app.sheet = 'legend')}><Icon name="question" size={15} /></button>{/snippet}

{#snippet pull(p: Pull, s: Standing, part: string, doing: Row['doing'])}
  {@const r = app.reviews[p.number]}{@const l = lamp(p)}{@const mate = app.given('pull', p.number)}{@const broken = r?.state === 'failed' && !doing}{@const open = p.state === 'open'}{@const clash = app.overlaps[p.number]?.[0]}
  {@const later = l === 'old' ? after(p, r.head) : p.reviewed && p.reviewed !== p.head ? after(p, p.reviewed) : -1}
  {@const says = l === 'fresh' && r.verdict && (!p.mine || r.error)}
  <!-- The heading says how the checks stand. Only the ones that still run have more to tell. -->
  {@const kept = !!p.checks && app.idling.some((i) => i.number === p.number)}
  {@const checks = s.id === 'checks' || (part === p.checks && p.checks !== 'run') ? '' : p.checks}
  {#if open && (doing || mate || broken || says || p.conflicts || clash || checks || kept || (p.newcomer && !p.mine) || (later >= 0 && s.tone !== 'news') || (p.draft && p.decision === 'changes'))}
    <span class="chips">
      {@render marks(doing, mate?.to)}
      {#if broken}{@render chip('bad', 'Review failed', 'warn')}{/if}
      {#if says}{@render chip(r.error ? 'calm' : choiceTone[r.verdict!.choice], `AI: ${r.error ? 'half finished' : choiceName[r.verdict!.choice].toLowerCase()}${r.by ? `, by ${r.by}` : ''}`)}{/if}
      {#if later >= 0 && s.tone !== 'news'}{@render chip('news', commits(later), 'commit')}{/if}
      {#if p.draft && p.decision === 'changes'}{@render chip('bad', 'Changes asked', 'diff')}{/if}
      {@render checked(checks, p)}
      {#if kept}{@render chip('wait', 'Some checks not started', 'clock')}{/if}
      {#if p.conflicts && s.id !== 'conflict'}{@render chip('bad', 'Conflicts', 'split')}{/if}
      {#if clash}{@render chip('wait', clash.issue ? `Solves #${clash.issue} like #${clash.number}` : `Overlaps with #${clash.number}`, 'warn')}{/if}
      {#if p.newcomer && !p.mine}{@render chip('calm', 'New here', 'person')}{/if}
    </span>
  {/if}
  <span class="sub"><span>#{p.number}</span><span class="cut" class:strong={p.mine}>{p.mine ? 'You' : p.author}</span><span>{ago(p.updated)}</span><span class="n" title="Lines added and removed">+{p.added} −{p.removed}</span>{#if l !== 'none'}<Lamps items={r.axes} look={l} />{/if}</span>
{/snippet}

{#snippet marks(doing: Row['doing'], mate?: string)}{#if doing && stage !== doing.at}{@render chip(doing.tone, doing.text, doing.icon)}{/if}{#if mate}{@render chip('wait', `With ${mate}`, 'person')}{/if}{/snippet}

{#snippet issue(i: Issue, doing: Row['doing'])}
  {@const t = app.triages[i.number]}{@const l = lookIssue(t)}{@const mate = app.given('issue', i.number)}{@const broken = t?.state === 'failed' && !doing}
  {#if i.labels.length || doing || mate || broken}<span class="chips">{@render marks(doing, mate?.to)}{#if broken}{@render chip('bad', 'Reading it failed', 'warn')}{/if}{#each i.labels.slice(0, 3) as x}<span class="chip tone-calm"><i class="hue" style:background="#{x.color}"></i><span class="cut">{x.name}</span></span>{/each}</span>{/if}
  <span class="sub"><span>#{i.number}</span><span class="cut" class:strong={i.mine}>{i.mine ? 'You' : i.author}</span><span>{ago(i.updated)}</span>{#if i.votes}<span>👍 {i.votes}</span>{/if}{#if i.comments}<span class="with"><Icon name="comment" size={12} />{i.comments}</span>{/if}{#if l !== 'none'}<Lamps items={t.answers} look={l} />{/if}</span>
{/snippet}

{#snippet work(w: Work, part: string)}
  {@const c = app.checks[w.id]}
  {#if w.stage === 'opened' && !w.over && w.pr_checks && w.pr_checks !== part && w.pr_news !== 'Its checks fail'}<span class="chips">{@render checked(w.pr_checks)}</span>{/if}
  <span class="sub"><span class="cut">{w.repo}#{w.issue}</span><span>{ago(w.updated)}</span>{#if w.pr_number}<span>Pull request #{w.pr_number}</span>{/if}{#if c && ['running', 'done'].includes(c.state)}<Lamps items={c.axes} look={c.state === 'running' ? 'running' : 'fresh'} />{/if}</span>
{/snippet}

{#snippet need(n: Need)}
  {#if n.text}<span class="words cut">“{n.text}”</span>{/if}
  {#if n.ai || n.draft || (n.checks && n.state !== 'checks')}<span class="chips">{#if n.draft}{@render chip('calm', 'Draft', 'draft')}{/if}{#if n.ai}{@render chip(choiceTone[n.ai], `AI: ${choiceName[n.ai].toLowerCase()}`)}{/if}{@render checked(n.state === 'checks' ? '' : n.checks)}</span>{/if}
  <span class="sub"><span class="cut">{n.repo}#{n.number}</span>{#if n.at}<span>{ago(n.at)}</span>{/if}</span>
{/snippet}

{#snippet turns(q: QueueItem, at: number)}
  <span class="turns" role="group" aria-label="Place in the queue">
    <button class="icon" aria-label={q.hold === 'failed' || q.hold === 'team' ? 'Review anyway' : 'Start now'} title={q.hold === 'failed' || q.hold === 'team' ? 'Review it anyway' : 'Start now, whatever it waits for'} onclick={() => app.do('queue_now', { id: q.id })}><Icon name="play" size={14} /></button>
    <button class="icon" aria-label="Earlier" title="Earlier" disabled={at === 0} onclick={() => move(q.id, -1)}><Icon name="up" size={14} /></button>
    <button class="icon" aria-label="Later" title="Later" disabled={at === app.queue.items.length - 1} onclick={() => move(q.id, 1)}><span class="flip"><Icon name="up" size={14} /></span></button>
    <button class="icon" aria-label="Take it out of the queue" title="Take it out of the queue" onclick={() => app.do('queue_drop', { id: q.id })}><Icon name="close" size={14} /></button>
  </span>
{/snippet}

{#snippet queue()}
  {#if app.queue.paused}<div class="still"><p>{paused[app.queue.paused]}</p>{#if app.queue.paused === 'limit'}<button class="btn small" onclick={() => app.settle('money')}>Change the limit</button>{:else}<button class="btn small" onclick={() => app.do('queue_pause', { on: false })}><Icon name="play" size={12} />Go on with the queue</button>{/if}</div>
  {:else if app.queue.items.length}<div class="flow"><span class="grow">Read from top to bottom.</span><button class="link" title="What is being read is finished. Nothing new starts" onclick={() => app.do('queue_pause', { on: true })}>Pause</button></div>{/if}
  {#each app.queue.items as q, at (q.id)}
    {@const r = board.rows(q.kind === 'pull' ? 'pulls' : 'issues').find((r) => q.repo === app.name && r.id === q.number)}{@const p = r?.pull}{@const same = (q.kind === 'pull') === (app.view === 'pulls')}
    <div class="item queued" class:on={!!r && same && chosen === r.id}><span class="lead"><span class="pos">{at + 1}</span></span>
      <button class="open" onclick={() => (r && same ? open(r) : app.follow({ repo: q.repo, number: q.number, kind: q.kind }))}><span class="title">{q.title || `#${q.number}`}</span>
        {#if q.hold}<span class="how tone-{q.hold === 'failed' ? 'bad' : 'wait'}">{waiting(q, at, p)}</span>{/if}
        <span class="sub"><span class="cut">{same ? '' : q.kind === 'issue' ? 'Issue ' : 'Pull request '}{q.repo === app.name ? '' : q.repo}#{q.number}{p ? ` ${p.mine ? 'You' : p.author}` : ''}</span>{#if p}<span class="n">+{p.added} −{p.removed}</span>{/if}</span></button>
      {@render turns(q, at)}
    </div>
  {/each}
{/snippet}

<section class="list" aria-label="List">
  <header>
    {#if hits}<h2 class="grow cut">“{hits.text}” on GitHub</h2><button class="btn small" onclick={leave}>Back to the list</button>
    {:else}
      {#if app.view === 'inbox'}<h2 class="cut">{title}</h2>
      {:else}
        <h2 class="cut full">{title}</h2>
        <div class="picker" bind:this={menu}><button class="btn small" aria-haspopup="true" aria-expanded={picking} title="Go to another stage" onclick={() => (picking = !picking)}><span class="cut">{title}</span><Icon name="down" size={12} /></button>
          {#if picking}<div class="float"><Stages view={app.view} done={() => (picking = false)} /></div>{/if}</div>
      {/if}
      {#if live && inside.length}<span class="total">{inside.length}</span>{/if}
      <span class="grow"></span>
      {@render help()}
      {#if app.view === 'inbox'}<button class="icon" aria-label="Look again" title={app.looked.at ? `Looked ${ago(app.looked.at)}` : 'Look again'} onclick={() => app.lookNow()}><span class:spin={app.looking}><Icon name="reload" size={15} /></span></button>
      {:else if !other}<button class="icon" aria-label="Reload" title="Reload (F5)" onclick={() => app.reload()}><span class:spin={app.loading[kind]}><Icon name="reload" size={15} /></span></button>{/if}
    {/if}
  </header>
  <div class="find"><Icon name="search" size={14} /><input id="find" placeholder={app.view === 'inbox' ? 'Find in the inbox' : app.view === 'agents' ? 'Find an agent' : `Find ${kind === 'pulls' ? 'a pull request' : 'an issue'} in all stages`} bind:value={find} spellcheck="false" onkeydown={(e) => { if (e.key === 'Escape') { leave(); e.currentTarget.blur(); } if (e.key === 'Enter' && !other) wide(); }} /></div>
  {#if verdicts && inside.length > 1}
    <div class="only" role="group" aria-label="What the AI says">{#each [['all', 'All', inside.length], ['good', 'AI would approve', inside.filter(good).length], ['bad', 'The rest', inside.length - inside.filter(good).length]] as [id, name, n]}<button class:on={only === id} aria-pressed={only === id} onclick={() => (only = String(id))}>{name}<small>{n}</small></button>{/each}</div>
  {/if}

  <div class="rows" class:marking={app.marked.length > 0} bind:this={box}>
    {#if app.view === 'inbox' && app.looked.trouble}<p class="late">GitHub didn't answer the last time: {app.looked.trouble}</p>{/if}
    {#if !other && trouble}
      <div class="empty"><b>GitHub didn't answer</b><span class="select">{trouble}</span><button class="btn small" onclick={() => (hits ? wide() : app.load(kind))}>Try again</button></div>
    {:else if !other && !source}
      {#each { length: 6 } as _, i}<div class="ghost pulse" style:animation-delay="{i * 90}ms"><i></i><i></i></div>{/each}
    {:else}
      {#if moved}<button class="door" onclick={() => app.goto_stage(app.view, moved.id)}><Icon name="right" size={15} /><span class="grow">What you have open is in <b>{moved.name}</b> now</span><span class="link">Go there</span></button>{/if}
      {#if app.view === 'pulls' && live && !q && !line && app.idling.length}<div class="door calm"><span class="grow">Checks haven't run on <b>{app.idling.length}</b></span><button class="btn small" title="Shows why, and starts them" onclick={() => app.runChecks()}><Icon name="play" size={12} />Run checks</button></div>{/if}
      {#if line}{@render queue()}{/if}
      {#each line ? [] : parts as g (`${app.view}:${stage}:${g.id}`)}<section class="part" aria-label={g.name || undefined}>
        {#if g.id}
          <div class="group tone-{g.tone}"><h3><button class="fold" aria-expanded={!closed(g.id)} title={closed(g.id) ? 'Unfold' : 'Fold'} onclick={() => fold(g.id)}><i class="dot" aria-hidden="true"></i>{g.name}</button></h3><span class="count">{g.rows.length}</span><span class="grow"></span>
            <span class="chev faint" aria-hidden="true"><Icon name={closed(g.id) ? 'right' : 'down'} size={13} /></span></div>
        {/if}
        {#if !closed(g.id)}
          {#each g.rows as r (r.id)}
            {@const s = r.s}{@const n = r.id as number}{@const x = r.pull ?? r.issue ?? r.work ?? r.need ?? r.mate!.b}
            <div class="item" class:need={!!r.need} class:on={chosen === r.id} class:quiet={s.id === 'draft'} class:marked={!other && app.marked.includes(n)}>
              <span class="lead">{#if stage === 'now'}<Sign tone="calm" icon="eye" busy />{:else}<Sign tone={s.tone} icon={s.icon} busy={r.busy} />{/if}</span>
              {#if !other && live && !r.doing}<button class="box" role="checkbox" aria-checked={app.marked.includes(n)} aria-label="Select {r.id}" title="Select" onclick={() => app.mark(n)}><i>{#if app.marked.includes(n)}<Icon name="check" size={13} />{/if}</i></button>{/if}
              <button class="open" onclick={(e) => (!other && live && !r.doing && (e.ctrlKey || e.shiftKey) ? app.mark(n) : open(r))}>
                <span class="title">{x.title}</span>
                {#if stage === 'now' && r.doing}<span class="how tone-calm">{r.doing.text}</span>{:else if !live || r.need || !plain(s)}<span class="how tone-{s.tone}">{s.text}</span>{/if}
                {#if r.need}{@render need(r.need)}{:else if r.work}{@render work(r.work, g.id)}{:else if r.pull}{@render pull(r.pull, s, g.id, r.doing)}{:else if r.issue}{@render issue(r.issue, r.doing)}{:else}<span class="sub"><span class="cut">{r.mate!.b.repo}#{r.mate!.b.number}</span>{#if r.mate!.b.files.length}<span>{many(r.mate!.b.files.length, 'file')}</span>{/if}</span>{/if}
              </button>
              {#if r.need && !r.need.note}<button class="icon off" title="Not now. It comes back when something changes" aria-label="Put {x.title} aside" onclick={() => app.aside([r.need!])}><Icon name="archive" size={14} /></button>{/if}
              {#if r.need?.note}<button class="icon off" title="Done with it. It is taken off the list" aria-label="Done with {x.title}" onclick={() => app.do('put_down', { id: r.need!.note })}><Icon name="check" size={14} /></button>{/if}
            </div>
          {/each}
        {/if}
      </section>{/each}
      {#if app.view === 'inbox' && board.fresh.length && !q}
        <section class="part" aria-label="Not looked at yet"><div class="group tone-new"><h3><span class="fold"><i class="dot" aria-hidden="true"></i>Not looked at yet</span></h3></div>
          {#each board.fresh as f}<button class="door" onclick={() => fresh(f.repo, f.kind)}><Icon name={f.kind === 'pulls' ? 'pull' : 'issue'} size={15} /><span class="grow"><b>{many(f.n, f.kind === 'pulls' ? 'pull request' : 'issue')}</b> in <span>{base(f.repo)}</span></span><Icon name="right" size={13} /></button>{/each}
        </section>
      {/if}
      {#if !parts.some((g) => g.rows.length) && !(app.view === 'inbox' && board.fresh.length && !q) && !(line && app.queue.items.length)}
        <div class="empty">
          {#if app.view === 'inbox'}{#if board.inbox.length}<b>Nothing matches</b>{:else if !app.looked.at}<b class="pulse">Asking GitHub</b>{:else}<b>Nothing needs you</b>This list covers all your repositories: agents that wait for you, reviews to decide, answers to give, and what is new.{/if}
          {:else if app.view === 'agents' && !board.agents.length}<b>No agents yet</b>Open an issue and choose “Give to an agent”. It writes the fix, tests it, and you decide what happens with it.
          {:else if hits}<b>GitHub found nothing</b>Nothing in {app.name} matches, open or closed.
          {:else if q}<b>Nothing matches</b><button class="link" onclick={() => (find = '')}>Show all</button>
          {:else if !live || !here.length && !other}<b>{kind === 'pulls' ? 'No pull requests here' : 'No issues here'}</b>{live ? 'All tracks are clear.' : ''}
          {:else if inside.length}<b>Nothing matches</b><button class="link" onclick={() => (only = 'all')}>Show all</button>
          {:else}<b>{stages[app.view].find((s) => s.id === stage)?.none ?? 'Nothing here'}</b>{#if next}<button class="btn small" onclick={() => app.goto_stage(app.view, next.id)}>{next.name}: {board.count(app.view, next.id)}</button>{/if}{/if}
        </div>
      {/if}
      {#if !other && source?.next && !app.loading[kind] && (hits || !q)}<button class="btn small more" onclick={() => (hits ? app.search(kind, hits.text, true) : app.load(kind, true))}>{`Show more of ${source.total}`}</button>
      {:else if !other && source && app.loading[kind] && source.next}<p class="late pulse">Loading the rest</p>{/if}
      {#if !other && q && !hits}<button class="btn small more" onclick={wide}><Icon name="search" size={13} />Search all of GitHub’s {kind === 'pulls' ? 'pull requests' : 'issues'} here</button>{/if}
    {/if}
  </div>

  {#if !other && live}
    {#if app.marked.length}
      <footer>
        <b>{app.marked.length} selected</b><span class="grow"></span>
        {#if kind === 'pulls'}<button class="btn main small" onclick={() => app.review($state.snapshot(app.marked))}>Review</button>
        {:else}<button class="btn small" onclick={() => app.triage($state.snapshot(app.marked))}>Look into</button><button class="btn main small" onclick={() => app.claim($state.snapshot(app.marked))}>Give to agents</button>{/if}
        <button class="icon" aria-label="Clear the selection" onclick={() => (app.marked = [])}><Icon name="close" size={14} /></button>
      </footer>
    {:else if unseen.length > (out ? 0 : 1) && !hits && ['review', 'new', 'all'].includes(stage)}
      <footer><button class="btn small quiet all" onclick={() => (app.marked = unseen.slice(0, 20))}>Select the {Math.min(20, unseen.length)} {app.view === 'issues' ? 'not read by AI' : 'without AI review'}{#if out}<small>{out} left out, {out === 1 ? 'its' : 'their'} checks fail</small>{/if}</button></footer>
    {/if}
  {/if}
</section>

<style>
  .list { display: flex; flex-direction: column; min-height: 0; min-width: 0; border-top: 1px solid var(--line); border-left: 1px solid var(--line); }
  header { display: flex; align-items: center; height: 50px; padding: 0 9px 0 12px; } h2 { font-size: 1.1em; padding-left: 3px; min-width: 0; } .total { margin-left: 9px; color: var(--faint); font-weight: 600; font-variant-numeric: tabular-nums; }
  .picker { display: none; position: relative; min-width: 0; } .picker .btn { max-width: 100%; font-weight: 650; font-size: 1em; } .picker .float { position: absolute; top: calc(100% + 5px); left: 0; width: 232px; max-height: min(74vh, 520px); overflow: auto; z-index: 20; }
  @container shell (max-width: 77em) { .picker { display: block; } .full { display: none; } }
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
  /* The queue: a number instead of a sign, and what can be done about its order. */
  .pos { width: 28px; height: 28px; border-radius: 8px; display: grid; place-items: center; border: 1.5px solid var(--line-strong); color: var(--soft); font-weight: 650; font-variant-numeric: tabular-nums; } .queued .open { padding: 8px 12px 9px 50px; } .queued .title { -webkit-line-clamp: 1; line-clamp: 1; }
  /* Only the row somebody is at shows what can be done with it, so that a long queue stays short. */
  .turns { position: absolute; right: 6px; top: 7px; display: flex; gap: 1px; padding: 1px; border-radius: 8px; background: var(--float); border: 1px solid var(--line-strong); opacity: 0; } .queued:is(:hover, :focus-within, .on) .turns { opacity: 1; } @media (hover: none) { .turns { opacity: 1; } } .turns .icon { width: 27px; height: 26px; } .flip { transform: rotate(180deg); }
  .flow { display: flex; padding: 0 10px 7px 11px; color: var(--faint); font-size: 0.93em; } footer .all small { color: var(--faint); font-weight: 400; margin-left: 9px; } footer .all { height: auto; min-height: 27px; flex-wrap: wrap; justify-content: center; }
  .still { display: flex; flex-wrap: wrap; align-items: center; gap: 7px 12px; margin: 2px 4px 8px; padding: 9px 12px; border-radius: 9px; background: color-mix(in srgb, var(--mid) 13%, transparent); } .still p { flex: 1 1 12em; }
  .words { display: block; margin-top: 2px; color: var(--soft); } .door { display: flex; align-items: center; gap: 12px; width: 100%; padding: 9px 12px 9px 17px; border-radius: 9px; color: var(--soft); } .door.calm { padding: 5px 4px 8px 11px; } .door:not(.calm):hover { background: var(--hover); color: var(--text); } .door b { color: var(--text); font-weight: 600; } .door .grow { overflow-wrap: anywhere; }
  .more { margin: 12px auto; display: flex; max-width: 100%; height: auto; min-height: 27px; padding: 3px 9px; white-space: normal; }
  .late { padding: 4px 9px 8px; color: var(--mid); font-size: 0.93em; overflow-wrap: anywhere; }
  .off { position: absolute; right: 6px; top: 6px; opacity: 0; background: var(--press); } .need:hover .off, .off:focus-visible { opacity: 1; }
  .ghost { padding: 13px 14px; } .ghost i { display: block; height: 11px; border-radius: 4px; background: var(--hover); } .ghost i + i { width: 45%; margin-top: 8px; }
  footer { display: flex; align-items: center; gap: 7px; padding: 8px 9px 8px 14px; border-top: 1px solid var(--line); min-height: 46px; } footer .all { margin: 0 auto; }
  .icon > span { display: grid; } .spin { animation: spin 0.9s linear infinite; } @keyframes spin { to { transform: rotate(1turn); } }
</style>
