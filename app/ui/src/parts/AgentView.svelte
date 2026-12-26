<script lang="ts">
  import { render } from '../lib/md';
  import { app } from '../lib/store.svelte';
  import type { DiffFile, Work } from '../lib/types';
  import { ago, many, model, money, stageName } from '../lib/words';
  import AskCard from './AskCard.svelte';
  import Files from './Files.svelte';
  import Icon from './Icon.svelte';
  import Opinion from './Opinion.svelte';
  import Steps from './Steps.svelte';

  type Tab = 'result' | 'steps' | 'files' | 'review';
  const w = $derived(app.works.find((x) => x.id === app.sel.agents));
  const log = $derived(w && app.logs[w.session]), r = $derived(w && app.checks[w.id]);
  const busy = $derived(!!w && ['queued', 'preparing', 'working', 'checking'].includes(w.stage));
  const asks = $derived(log?.asks ?? []);
  let tab = $state<Tab>('steps'), files = $state<DiffFile[] | null>(null), sheet = $state<'pull' | 'discard' | null>(null);
  let note = $state(''), title = $state(''), body = $state(''), draft = $state(false), sending = $state(false), error = $state('');
  // Every stage, and how far this one is.
  const track: [string, string[]][] = [['Copy', ['queued', 'preparing']], ['Work', ['working']], ['Review', ['checking']], ['Your turn', ['ready', 'nothing', 'failed', 'stopped']], ['Pull request', ['opened']]];
  const at = $derived(w ? track.findIndex((t) => t[1].includes(w.stage)) : 0);

  let last = '', stage = '';
  $effect(() => {
    const id = w?.id ?? '', session = w?.session, s = w?.stage ?? '';
    if (id !== last) { last = id; stage = ''; files = null; sheet = null; note = ''; tab = ['ready', 'opened', 'nothing'].includes(s) ? 'result' : 'steps'; }
    if (id && s !== stage) {
      const from = stage;
      stage = s;
      if (from && s === 'ready') tab = 'result';
      if (from && s === 'checking' && tab === 'steps') tab = 'review';
      if (from && s === 'working') tab = 'steps';
      files = null;
      if (session) app.loadLog(id);
    }
  });
  $effect(() => { if (tab === 'files' && !files && w && w.files.length) app.do<DiffFile[]>('work_diff', { id: w.id }).then((f) => (files = f ?? [])); });

  function jump(path: string, line: number) { tab = 'files'; app.goto = { path, line }; }
  async function back() { const n = note; note = ''; if ((await app.do('send_back', { id: w!.id, note: n })) === undefined) note = n; }
  function offer() { title = w!.pr_title; body = w!.pr_body; draft = false; error = ''; sheet = 'pull'; }
  async function open() {
    sending = true;
    error = '';
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const x = await invoke<Work>('open_pull', { id: w!.id, title, body, draft });
      sheet = null;
      app.say(`Pull request #${x.pr_number} is open.`);
      if (x.repo === app.name) app.load('pulls');
    } catch (e) { error = String(e); }
    sending = false;
  }
</script>

{#if !w}
  <div class="empty mid-page"><b>{app.works.length ? 'Choose an agent' : 'Nobody is at work'}</b>Give an issue to an agent, and you can watch here what it does, answer its questions, and decide about the result.</div>
{:else}
  <header>
    <div class="title"><h1 class="select">{w.title}</h1><button class="icon" title="Open the issue on GitHub" aria-label="Open the issue on GitHub" onclick={() => app.link(w.url)}><Icon name="link" /></button></div>
    <p class="by"><span>{w.feature ? 'Feature request' : 'Issue'} {w.repo}#{w.issue}</span>{#if w.files.length}<span class="n"><span class="ok">+{w.added}</span> <span class="bad">−{w.removed}</span></span>{/if}<span class="faint">{model(w.model)}{money(w.cost) ? `, ${money(w.cost)}` : ''}</span><span class="faint">{ago(w.updated)}</span></p>
    <ol class="track" aria-label="Progress">{#each track as [name], i}<li class:done={i < at} class:now={i === at} class:pulse={i === at && busy} aria-current={i === at ? 'step' : undefined}><i></i>{name}</li>{/each}</ol>
    <div class="tabs" role="tablist">
      {#if w.report}<button role="tab" aria-selected={tab === 'result'} class:on={tab === 'result'} onclick={() => (tab = 'result')}>Result</button>{/if}
      <button role="tab" aria-selected={tab === 'steps'} class:on={tab === 'steps'} onclick={() => (tab = 'steps')}>Steps</button>
      {#if w.files.length}<button role="tab" aria-selected={tab === 'files'} class:on={tab === 'files'} onclick={() => (tab = 'files')}>Changes<small>{w.files.length}</small></button>{/if}
      {#if r}<button role="tab" aria-selected={tab === 'review'} class:on={tab === 'review'} onclick={() => (tab = 'review')}>Review<small>{r.state === 'done' ? r.findings.filter((f) => f.status !== 'dropped').length || '' : ''}</small></button>{/if}
    </div>
  </header>

  <div class="body" role="tabpanel">
    {#if asks[0]}{#key asks[0].id}<AskCard ask={asks[0]} session={w.session} more={asks.length - 1} />{/key}{/if}
    {#if w.error}<p class="trouble select"><Icon name="warn" />{w.error}</p>{/if}
    {#each w.notes as n}<p class="trouble soft select"><Icon name="warn" />{n}</p>{/each}
    {#if tab === 'result'}
      {#if w.stage === 'ready' && r?.state === 'done' && r.verdict && r.verdict.choice !== 'approve'}<p class="trouble soft"><Icon name="warn" /><span>The reviewers are not happy yet: {r.verdict.why} <button class="link" onclick={() => (tab = 'review')}>See why</button></span></p>{/if}
      <h2 class="select">{w.pr_title}</h2>
      <div class="md">{@html render(w.files.length ? w.pr_body : w.pr_body.replace(/\s*Closes #\d+$/, ''))}</div>
      {#if w.ran.length}
        <section><h3>What really ran</h3><p class="faint">From the log, not from what the agent says.</p>
          <ul>{#each w.ran as x}<li><b class={x.ok ? 'ok' : 'bad'} title={x.ok ? 'Worked' : 'Failed'}>{x.ok ? '✓' : '✕'}</b><span><span class="select mono">{x.command}</span>{#if x.about}<small>{x.about}{x.ok ? '' : `, exit code ${x.exit ?? 'unknown'}`}</small>{/if}</span></li>{/each}</ul></section>
      {:else}<p class="soft">It ran no commands, so nothing was tested.</p>{/if}
    {:else if tab === 'files'}{#if files}<Files {files} findings={r?.findings ?? []} repo={w.repo} before={w.from} after={w.head} />{:else}<p class="faint pulse">Loading</p>{/if}
    {:else if tab === 'review' && r}<Opinion {r} look={r.state === 'running' ? 'running' : 'fresh'} {jump} work />{#if r.error}<p class="bad select">{r.error}</p>{/if}
    {:else}
      {#if log?.plan.length}<ul class="plan">{#each log.plan as p}<li class={p.status}><i></i>{p.text}</li>{/each}</ul>{/if}
      {#if log}<Steps entries={log.entries} running={log.running} text={log.text} dir={w.dir} />{/if}
      {#if busy}<p class="faint pulse" role="status">{stageName[w.stage]}</p>{:else if !log}<p class="faint">There are no steps yet.</p>{/if}
    {/if}
  </div>

  <footer>
    {#if w.stage === 'opened'}<span class="grow soft">Pull request #{w.pr_number} is open.</span><button class="btn" onclick={() => (sheet = 'discard')}>Clean up</button>
      <button class="btn main" onclick={() => { if (w.repo === app.name) { app.go('pulls'); app.openPull(w.pr_number); } else app.link(w.pr_url); }}>Show it</button>
    {:else}
      {#if !busy || w.stage === 'working'}
        <form onsubmit={(e) => { e.preventDefault(); if (note.trim()) back(); }}><input class="field" bind:value={note} placeholder={w.stage === 'working' ? 'Tell the agent something' : 'What should it change?'} aria-label="Note for the agent" />{#if note.trim()}<button class="btn">{w.stage === 'working' ? 'Send' : 'Send back'}</button>{/if}</form>
      {:else}<span class="grow soft">{stageName[w.stage]}</span>{/if}
      {#if busy}<button class="btn" onclick={() => app.do('stop', { id: w.id })}><Icon name="stop" size={13} />Stop</button>
      {:else}
        <button class="icon" title="Open its folder" aria-label="Open its folder" onclick={() => app.do('open_folder', { id: w.id })}><Icon name="folder" /></button>
        <button class="btn quiet" onclick={() => (sheet = 'discard')}>Throw away</button>
        {#if w.stage === 'stopped' || w.stage === 'failed'}<button class="btn" onclick={back}>Go on</button>{/if}
        {#if w.files.length}<button class="btn" class:main={w.stage === 'ready'} onclick={offer}><Icon name="pull" size={14} />Open pull request</button>{/if}
      {/if}
    {/if}
  </footer>

  {#if sheet === 'pull'}
    <div class="back"><div class="sheet" role="dialog" aria-label="Open pull request" tabindex="-1" onkeydown={(e) => { if (e.key === 'Escape') sheet = null; if (e.key === 'Enter' && e.ctrlKey) open(); }}>
      <h2>Open a pull request</h2><p class="soft" style="margin: 2px 0 13px">{w.repo}, from <span class="mono">{w.branch}</span> into <span class="mono">{w.base}</span></p>
      <input class="field" bind:value={title} aria-label="Title" /><textarea class="field" rows="12" bind:value={body} aria-label="Description" style="margin-top: 9px"></textarea>
      <button class="check" role="switch" aria-checked={draft} style="margin-top: 8px" onclick={() => (draft = !draft)}><i class="sw" class:on={draft}></i><span>As a draft</span></button>
      {#if error}<p class="bad select" role="alert">{error}</p>{/if}
      <div class="acts" style="margin-top: 13px"><button class="btn main" disabled={sending || !title.trim()} onclick={open}>{sending ? 'Pushing the branch' : 'Open pull request'}</button><button class="btn" onclick={() => (sheet = null)}>Cancel</button><span class="faint grow">This pushes the branch to GitHub as {app.account.user}.</span></div>
    </div></div>
  {:else if sheet === 'discard'}
    <div class="back"><div class="sheet" role="dialog" aria-label="Throw away" tabindex="-1" style="width: 450px" onkeydown={(e) => e.key === 'Escape' && (sheet = null)}>
      <h2>{w.stage === 'opened' ? 'Clean up this agent?' : 'Throw this work away?'}</h2>
      <p class="soft" style="margin: 7px 0 17px">{w.stage === 'opened' ? 'Its copy of the repository and its steps are deleted here. The pull request on GitHub stays.' : `Its copy of the repository${w.files.length ? `, with changes in ${many(w.files.length, 'file')},` : ''} is deleted for good. ${w.stage !== 'queued' ? 'The issue on GitHub stays as it is.' : ''}`}</p>
      <!-- svelte-ignore a11y_autofocus -->
      <div class="acts"><button class="btn danger" onclick={() => { app.do('discard', { id: w.id }); sheet = null; }}>{w.stage === 'opened' ? 'Clean up' : 'Throw away'}</button><button class="btn" autofocus onclick={() => (sheet = null)}>Keep it</button></div>
    </div></div>
  {/if}
{/if}

<style>
  .mid-page { margin: auto; max-width: 420px; }
  .track { display: flex; list-style: none; margin: 3px 0 12px; padding: 0; } .track li { position: relative; flex: 1; padding-top: 15px; color: var(--faint); font-size: 0.93em; } .track i { position: absolute; left: 0; top: 3px; width: 8px; height: 8px; border-radius: 50%; border: 1.5px solid var(--line-strong); background: var(--bg); z-index: 1; } .track li:not(:last-child)::before { content: ''; position: absolute; left: 8px; right: 0; top: 6.5px; height: 1.5px; background: var(--line-strong); }
  .track .done { color: var(--soft); } .track .done i { background: var(--soft); border-color: var(--soft); } .track .done::before { background: var(--soft) !important; } .track .now { color: var(--text); font-weight: 600; } .track .now i { background: var(--text); border-color: var(--text); }
  .trouble { display: flex; gap: 9px; margin-bottom: 13px; overflow-wrap: anywhere; } .trouble :global(svg) { color: var(--mid); flex: none; margin-top: 3px; }
  h2 { font-size: 1.2em; margin-bottom: 9px; } .md { max-width: 82ch; } section { margin-top: 20px; } h3 { font-size: 1.08em; } section ul { list-style: none; margin: 8px 0 0; padding: 0; } section li { display: flex; gap: 11px; padding: 6px 0; border-top: 1px solid var(--line); } section li > span { min-width: 0; white-space: pre-wrap; overflow-wrap: anywhere; } section small { display: block; color: var(--faint); }
  .plan { list-style: none; margin: 0 0 15px; padding: 11px 15px; border: 1px solid var(--line); border-radius: 9px; } .plan li { display: flex; align-items: center; gap: 10px; padding: 2px 0; color: var(--soft); } .plan i { width: 9px; height: 9px; border-radius: 50%; border: 1.5px solid var(--line-strong); flex: none; } .plan .done { color: var(--faint); } .plan .done i { background: var(--faint); border-color: var(--faint); } .plan .doing { color: var(--text); } .plan .doing i { border-color: var(--text); background: var(--text); }
  form { display: flex; gap: 8px; flex: 1 1 220px; }
</style>
