<script lang="ts">
  import { media } from '../lib/html';
  import { inline } from '../lib/md';
  import { app } from '../lib/store.svelte';
  import { issueStanding } from '../lib/state';
  import { ago, axisAsk, axisName, gradeName, kindName, lookIssue, model, money, nextName, sentName, standName, grab } from '../lib/words';
  import Around from './Around.svelte';
  import Icon from './Icon.svelte';
  import Lamps from './Lamps.svelte';
  import Prose from './Prose.svelte';
  import Say from './Say.svelte';
  import Begin from './Begin.svelte';
  import Sheet from './Sheet.svelte';
  import Stand from './Stand.svelte';
  import Talk from './Talk.svelte';

  const page = $derived(app.issue), i = $derived(page?.issue);
  const t = $derived(i && app.triages[i.number]);
  const look = $derived(lookIssue(t));
  const newer = $derived(look === 'fresh' && t && i && t.seen && i.updated > t.seen && !t.sent.length);
  const open = $derived(i?.state === 'open');
  const w = $derived(i && app.works.find((w) => w.repo === app.name && w.issue === i.number));
  const s = $derived(i ? issueStanding(i, t, w, app.account.user ?? '', app.mates('agent', i.number)[0]?.name) : null);
  const sort = $derived(['ADMIN', 'MAINTAIN', 'WRITE', 'TRIAGE'].includes(app.repo?.permission ?? ''));
  const labels = $derived((t?.labels ?? []).filter((l) => !i?.labels.some((x) => x.name === l)));
  const effort: Record<string, string> = { small: 'Small', medium: 'Medium', large: 'Large' };
  let sheet = $state<'comment' | 'close' | null>(null), text = $state(''), kept = '', reason = $state('completed'), busy = $state(false), error = $state('');
  let last = 0;
  $effect(() => { if (app.sel.issues !== last) { last = app.sel.issues; sheet = null; } });

  function ask(s: 'comment' | 'close') {
    if (!open || (s === 'close' && !sort && !i?.mine)) return;
    sheet = s;
    error = '';
    reason = t?.next === 'close' && t.kind !== 'bug' || t?.twins.length ? 'not_planned' : 'completed';
    kept = `${s}:${app.name}#${i!.number}`;
    text = app.drafts[kept] ?? '';
    if (!text) text = look === 'fresh' && (s === 'comment' ? t!.next !== 'close' : t!.next === 'close') ? t!.draft : '';
  }
  async function send() {
    if (busy || (sheet === 'comment' && !text.trim())) return;
    busy = true;
    error = '';
    const number = i!.number;
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      if (sheet === 'close') await invoke('close_issue', { repo: app.name, number, body: text, reason }); else await invoke('comment', { repo: app.name, number, body: text });
      app.say(sheet === 'close' ? `#${number} is closed.` : 'Your comment is on GitHub.');
      app.keep(kept, null);
      sheet = null;
      app.after('issues', number);
    } catch (e) { error = String(e); }
    busy = false;
  }
  async function also(cmd: string, more = {}) { if ((await app.do(cmd, { repo: app.name, number: i!.number, ...more })) !== undefined) app.after('issues', i!.number); }
  function key(e: KeyboardEvent) {
    if (!i || !open || e.ctrlKey || e.altKey || e.metaKey || app.sheet || app.gallery || document.querySelector('[role=dialog]') || /^(INPUT|TEXTAREA|SELECT|VIDEO)$/.test((e.target as HTMLElement).tagName)) return;
    if (e.key === 'r' && look !== 'running') app.triage([i.number]);
    else if (e.key === 'f' && !w) { e.preventDefault(); app.claim([i.number]); }
    else if (e.key === 'c') { e.preventDefault(); ask('comment'); }
  }
</script>

<svelte:window onkeydown={key} />

{#if app.pageTrouble.issues}
  <div class="empty"><b>This couldn't be opened</b><span class="select">{app.pageTrouble.issues}</span><button class="btn" onclick={() => app.openIssue(app.sel.issues, true)}>Try again</button></div>
{:else if !app.sel.issues}
  <Begin view="issues" />
{:else if !page || !i}
  <div class="wait"><i class="pulse"></i><i class="pulse"></i></div>
{:else}
  <header>
    <div class="title"><h1 class="select">{i.title}</h1><button class="icon" title="Open on GitHub" aria-label="Open on GitHub" onclick={() => app.link(i.url)}><Icon name="link" /></button>{#if app.team && open && !app.given('issue', i.number)}<button class="btn small" title="Pass it on to a teammate" onclick={() => (app.handing = { kind: 'issue', number: i.number, title: i.title })}>Hand over</button>{/if}</div>
    <p class="by" style="padding-bottom: 11px; border-bottom: 1px solid var(--line); margin-bottom: 0">
      <span class="badge tone-{open ? 'good' : 'act'}"><Icon name={open ? 'issue' : 'check'} size={13} />{open ? 'Open' : 'Closed'}</span>
      <span>{#if i.avatar}<img src={media(i.avatar)} alt="" onerror={(e) => ((e.currentTarget as HTMLElement).style.display = 'none')} />{/if}<b>{i.mine ? 'You' : i.author}</b> opened this {ago(i.created)}</span><span class="faint">#{i.number}</span>
      {#if i.votes}<span class="faint">👍 {i.votes}</span>{/if}
      {#if i.assignees.length}<span class="faint">Assigned to {i.assignees.join(', ')}</span>{/if}
      {#each i.labels as l}<span class="tag"><i class="hue" style:background="#{l.color}"></i>{l.name}</span>{/each}
    </p>
  </header>

  <div class="body">
    {#if open}<Around kind="issue" number={i.number} />{/if}
    {#each t?.sent ?? [] as s}<p class="sent soft"><Icon name="check" size={13} />{sentName[s.what] ?? s.what} {ago(s.at)}</p>{/each}
    {#if w}
      <button class="agent" onclick={() => { app.sel.agents = w.id; app.go('agents'); }}><Icon name="bolt" /><span class="grow"><b>{standName(w)}</b><small>An agent has this issue{w.pr_number ? `. Its pull request is #${w.pr_number}` : ''}</small></span><Icon name="right" size={14} /></button>
    {/if}
    {#if s && open && !w && s.part !== 'team' && !(s.id === 'issue' && look === 'running') && !(t && look === 'fresh' && s.text === nextName[t.next])}<Stand {s} />{/if}
    {#if t && look === 'fresh'}
      <div class="verdict">
        <h2>{nextName[t.next]}</h2><p>{@html inline(t.why)}</p>
        {#if newer}<p class="soft">Something was added to the issue since then.</p>{/if}
      </div>
    {/if}
    {#if t && look !== 'none'}
      <div class="axes">
        {#each t.answers as a (a.id)}
          <div class="axis"><div class="name"><Lamps items={[a]} look={look === 'running' ? 'running' : 'fresh'} size={18} /><b>{axisName[a.id]}</b></div>
            <p class:soft={look === 'running'}>{look === 'running' ? axisAsk[a.id === 'fits' ? 'fits_issue' : a.id] : ''}{#if look !== 'running'}{@html inline(a.why || (a.grade ? gradeName[a.grade] : ''))}{/if}</p></div>
        {/each}
      </div>
      {#if look === 'running'}<p class="faint now pulse" role="status">{t.step}</p>{/if}
    {/if}
    {#if t && look === 'fresh'}
      <section>
        <p class="big select">{@html inline(t.summary)}</p>
        <p class="facts"><span><small>Kind</small>{kindName[t.kind]}</span>{#if t.kind === 'bug'}<span><small>Severity</small><b class={['critical', 'high'].includes(t.severity) ? 'bad' : ''}>{t.severity[0].toUpperCase() + t.severity.slice(1)}</b></span>{/if}{#if t.plan.length}<span><small>Effort</small>{effort[t.effort]}</span>{/if}</p>
      </section>
      {#if t.twins.length}<section><h3>Looks like the same thing as</h3>{#each t.twins as x}<button class="twin" onclick={() => app.openIssue(x.number)}><span class="faint">#{x.number}</span> {x.title}<small>{x.why}</small></button>{/each}</section>{/if}
      <div class="two">
        {#if t.plan.length}<section><h3>How it could be solved</h3><ol class="select">{#each t.plan as x}<li>{@html inline(x)}</li>{/each}</ol></section>{/if}
        {#if t.places.length}<section><h3>Where in the code</h3>{#each t.places as x}<p class="place select"><span class="path">{x.path}{x.line ? `:${x.line}` : ''}</span>{@html inline(x.why)}</p>{/each}</section>{/if}
        {#if t.missing.length}<section><h3>What is missing</h3><ul class="select">{#each t.missing as x}<li>{@html inline(x)}</li>{/each}</ul></section>{/if}
      </div>
      {#if labels.length && sort && open}<p class="label"><span class="soft">Suggested labels</span>{#each labels as l}<span class="tag">{l}</span>{/each}<button class="btn small" onclick={() => also('label', { labels })}>Add {labels.length === 1 ? 'it' : 'them'}</button></p>{/if}
      <p class="faint foot">Read {ago(t.finished)} by {model(t.model)}{#if t.model.startsWith('patrolpro:')} · Included in PullPatrol Pro{:else if money(t.usage.cost)}{`, for ${money(t.usage.cost)}`}{/if}. Nothing was run for this.</p>
    {:else if look === 'none' && open}
      <div class="none"><div><h2>No AI has looked at this yet</h2><p class="soft">{t?.state === 'failed' ? `The last try didn't work out: ${t.error}` : 'It can read the code and say whether this is real, where it happens, and what is missing.'}</p><button class="btn" class:main={!app.mates('agent', i.number).length} onclick={() => app.triage([i.number])}>Look into it <kbd>R</kbd></button></div></div>
    {/if}
    <section><h3>What {i.author} says</h3><Prose html={page.html} none="There is no description." /></section>
    <section><h3>Conversation</h3><Say number={i.number} kind="issues" /><Talk said={page.said} author={i.author} /></section>
  </div>

  <footer>
    {#if open}
      {#if look === 'running'}<button class="btn" onclick={() => app.do('stop', { id: t!.id })}><Icon name="stop" size={13} />Stop</button>
      {:else}<button class="btn" title="Look into it (R)" onclick={() => app.triage([i.number])}>{look === 'none' ? 'Look into it' : 'Look again'}</button>{/if}
      <span class="grow"></span>
      {#if !i.assignees.includes(app.account.user ?? '')}{#if sort}<button class="btn quiet" onclick={() => also('assign')}>Assign to me</button>{/if}{/if}
      <button class="btn" class:main={look === 'fresh' && (t!.next === 'ask' || t!.next === 'discuss')} title="Comment (C)" onclick={() => ask('comment')}>Comment</button>
      {#if sort || i.mine}<button class="btn" class:main={look === 'fresh' && t!.next === 'close'} onclick={() => ask('close')}>Close</button>{/if}
      {#if !w}<button class="btn" class:main={look === 'fresh' && t!.next === 'work'} title="Give to an agent (F)" onclick={() => app.claim([i.number])}><Icon name="bolt" size={14} />Give to an agent</button>{/if}
    {:else}<span class="grow"></span>{#if sort}<button class="btn" onclick={() => also('reopen')}>Open it again</button>{/if}{/if}
  </footer>

  {#if sheet}
    <Sheet label={sheet === 'close' ? 'Close this issue' : 'Comment'} close={() => (sheet = null)} {send}>
      <h2>{sheet === 'close' ? 'Close this issue' : 'Comment on this issue'}</h2>
      <p class="soft" style="margin: 2px 0 13px">#{i.number} {i.title}</p>
      <textarea class="field" rows="7" use:grab bind:value={text} oninput={() => app.keep(kept, text)} placeholder={sheet === 'close' ? 'Say why (optional)' : 'What do you want to say?'} aria-label="Message"></textarea>
      {#if sheet === 'close'}<div class="why" role="radiogroup" aria-label="Reason">{#each [['completed', 'It is done'], ['not_planned', "It won't be done"]] as [id, name]}<button role="radio" aria-checked={reason === id} class:on={reason === id} onclick={() => (reason = id)}>{name}</button>{/each}</div>{/if}
      {#if error}<p class="bad select" role="alert">{error}</p>{/if}
      <div class="acts" style="margin-top: 15px"><button class="btn main" disabled={busy || (sheet === 'comment' && !text.trim())} onclick={send}>{busy ? 'Sending' : sheet === 'close' ? 'Close issue' : 'Send comment'}</button><button class="btn" onclick={() => (sheet = null)}>Cancel</button><span class="faint grow">Posted to GitHub as {app.account.user}.</span></div>
    </Sheet>
  {/if}
{/if}

<style>
  .mid-page { margin: auto; max-width: 430px; } .mid-page h2 { font-size: 1.3em; color: var(--text); margin-bottom: 22px; } .wait { padding: 30px; } .wait i { display: block; height: 14px; border-radius: 5px; background: var(--hover); margin-bottom: 13px; width: 60%; }
  .hue { width: 8px; height: 8px; border-radius: 50%; margin-right: 6px; } .sent { display: flex; align-items: center; gap: 7px; margin-bottom: 11px; }
  .agent { display: flex; align-items: center; gap: 13px; width: 100%; padding: 11px 15px; border: 1px solid var(--line-strong); border-radius: 11px; margin-bottom: 16px; } .agent:hover { background: var(--hover); } .agent b, .agent small { display: block; } b { font-weight: 600; } small { color: var(--faint); font-size: 0.93em; }
  .verdict { padding: 14px 17px 15px; border-radius: 11px; background: var(--raise); margin-bottom: 14px; } .verdict h2, .none h2 { font-size: 1.2em; }
  .axes { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); border: 1px solid var(--line); border-radius: 11px; margin-bottom: 20px; } .axis { padding: 13px 16px 14px; line-height: 1.45; } .axis + .axis { border-left: 1px solid var(--line); } .name { display: flex; align-items: center; gap: 9px; margin-bottom: 6px; font-size: 1.05em; }
  .now { margin: -10px 0 20px; font-size: 0.93em; } .none { padding: 18px 20px 20px; border: 1px solid var(--line); border-radius: 11px; margin-bottom: 22px; } .none p { margin: 3px 0 13px; } .none kbd { color: inherit; border-color: currentColor; opacity: 0.6; }
  section { margin-bottom: 21px; } h3 { font-size: 1.08em; margin-bottom: 7px; } .big { font-size: 1.1em; line-height: 1.5; max-width: 74ch; margin-bottom: 11px; }
  .facts { display: flex; gap: 30px; } .facts small { display: block; } .two { display: grid; grid-template-columns: repeat(auto-fit, minmax(250px, 1fr)); gap: 0 30px; }
  ol, ul { margin: 0; padding-left: 19px; } li { margin: 3px 0; } li::marker { color: var(--faint); } .place { margin-bottom: 6px; } .place .path { display: block; }
  .twin { display: block; padding: 3px 0; } .twin:hover { text-decoration: underline; text-underline-offset: 3px; } .twin small { margin-left: 9px; }
  .label { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; margin-bottom: 16px; } .foot { font-size: 0.93em; margin-bottom: 22px; }
  .why { display: flex; gap: 7px; margin-top: 11px; } .why button { height: 31px; padding: 0 12px; border: 1px solid var(--line-strong); border-radius: var(--radius); color: var(--soft); } .why .on { background: var(--press); color: var(--text); border-color: var(--text); }
  @container detail (max-width: 44em) { .axes { grid-template-columns: 1fr; } .axis + .axis { border-left: 0; border-top: 1px solid var(--line); } }
</style>
