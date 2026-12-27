<script lang="ts">
  import { app, type View } from '../lib/store.svelte';
  import { base } from '../lib/words';
  import Icon from './Icon.svelte';
  const busy = $derived(app.works.filter((w) => ['queued', 'preparing', 'working', 'checking'].includes(w.stage)).length);
  const turn = $derived(app.works.filter((w) => w.stage === 'ready' || w.stage === 'failed' || app.asks(w).length).length);
  /** What is new can wait. The rest is counted. */
  const needs = $derived(app.inbox.filter((n) => n.group !== 'new').length);
  const items = $derived<[View, string, string, number | undefined, string][]>([
    ['inbox', 'inbox', 'Inbox', undefined, 'I'],
    ['pulls', 'pull', 'Pull requests', app.shown.pulls === 'open' ? app.pulls?.total : undefined, '1'],
    ['issues', 'issue', 'Issues', app.shown.issues === 'open' ? app.issues?.total : undefined, '2'],
    ['agents', 'bolt', 'Agents', app.works.length || undefined, '3'],
  ]);
</script>

<nav aria-label="Main">
  <button class="repo" onclick={() => (app.sheet = 'repos')} title="{app.name}. Change the repository">
    <span class="mark" aria-hidden="true">{base(app.name).slice(0, 1).toUpperCase()}</span>
    <span class="wide names"><b class="cut">{base(app.name)}</b><small class="cut">{app.name.split('/')[0]}</small></span>
    <span class="wide faint"><Icon name="down" size={13} /></span>
  </button>
  {#each items as [id, icon, name, n, k] (id)}
    <button class="item" class:on={app.view === id} aria-current={app.view === id ? 'page' : undefined} onclick={() => app.go(id)} title="{name} ({k})">
      <Icon name={icon} /><span class="wide grow">{name}</span>
      {#if id === 'inbox' && needs}<span class="turn" title="{needs} waiting for you">{needs}</span>
      {:else if id === 'agents' && turn}<span class="turn" title="{turn} waiting for you">{turn}</span>
      {:else if id === 'agents' && busy}<span class="dot pulse" title="{busy} at work"></span>
      {:else if n !== undefined}<span class="wide n">{n}</span>{/if}
    </button>
  {/each}
  <div class="grow"></div>
  <button class="item" onclick={() => (app.sheet = 'settings')} title="Settings (Ctrl+,)"><Icon name="gear" /><span class="wide">Settings</span></button>
</nav>

<style>
  nav { display: flex; flex-direction: column; gap: 2px; padding: 4px 9px 11px; min-height: 0; }
  .repo { display: flex; align-items: center; gap: 10px; padding: 7px 8px; margin-bottom: 11px; border-radius: 9px; border: 1px solid var(--line); } .repo:hover { background: var(--hover); }
  .mark { width: 26px; height: 26px; border-radius: 6px; display: grid; place-items: center; background: var(--press); font-weight: 650; flex: none; }
  .names { flex: 1; min-width: 0; line-height: 1.25; } .names b, .names small { display: block; } .names b { font-weight: 600; } small { color: var(--faint); font-size: 0.86em; }
  .item { display: flex; align-items: center; gap: 10px; height: 34px; padding: 0 10px; border-radius: 7px; color: var(--soft); font-weight: 550; }
  .item:hover { background: var(--hover); color: var(--text); } .item.on { background: var(--press); color: var(--text); } .item.on :global(svg) { color: var(--accent); }
  .n { color: var(--faint); font-weight: 400; font-variant-numeric: tabular-nums; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--accent); flex: none; }
  .turn { min-width: 19px; height: 19px; padding: 0 5px; border-radius: 10px; background: var(--button); color: var(--button-text); font-size: 0.82em; font-weight: 650; display: grid; place-items: center; }
  @container shell (max-width: 77em) { .wide { display: none; } .repo, .item { justify-content: center; padding: 0; } .repo { border: 0; height: 36px; } .item { position: relative; } .turn, .dot { position: absolute; top: 2px; right: 0; transform: scale(0.85); } }
</style>
