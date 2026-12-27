<script lang="ts">
  import { app } from '../lib/store.svelte';
  import type { PullPage } from '../lib/types';
  import { checking, type Tone } from '../lib/state';
  import { many } from '../lib/words';
  import Icon from './Icon.svelte';
  import Sign from './Sign.svelte';
  /** What the project's own build server says about the newest commit: the sum in one line, and each check below it. */
  let { checks, state, open = $bindable() }: { checks: PullPage['checks']; state: string; open: boolean } = $props();
  const how: Record<string, [Tone, string, string]> = { bad: ['bad', 'close', 'Fails'], run: ['wait', 'clock', 'Being checked'], ok: ['good', 'check', 'Passes'], skip: ['calm', 'right', 'Skipped'] };
  const order = ['bad', 'run', 'ok', 'skip'];
  const sorted = $derived([...checks].sort((a, b) => order.indexOf(a.state) - order.indexOf(b.state)));
  const n = (s: string) => checks.filter((c) => c.state === s).length;
  const top = $derived(checking[n('bad') ? 'bad' : n('run') ? 'run' : state] ?? checking.ok);
  const sum = $derived(n('ok') === checks.length ? many(n('ok'), 'check') : [n('bad') && `${many(n('bad'), 'check')} ${n('bad') === 1 ? 'fails' : 'fail'}`, n('run') && `${n('run')} still ${n('run') === 1 ? 'runs' : 'run'}`, n('ok') && `${n('ok')} ${n('ok') === 1 ? 'passes' : 'pass'}`, n('skip') && `${n('skip')} skipped`].filter(Boolean).join(', '));
</script>

<div class="checks tone-{top[0]}">
  <button class="top" aria-expanded={open} onclick={() => (open = !open)}><Sign tone={top[0]} icon={top[1]} size={24} busy={top[2] === 'Being checked'} /><b>{top[2]}</b><span class="soft grow">{sum}</span><Icon name={open ? 'down' : 'right'} size={13} /></button>
  {#if open}<ul>{#each sorted as c}<li><button class="tone-{how[c.state]?.[0] ?? 'calm'}" title="Open the log on GitHub" disabled={!c.url} onclick={() => app.link(c.url)}><Icon name={how[c.state]?.[1] ?? 'right'} size={13} /><span class="grow">{c.name}</span><small>{how[c.state]?.[2] ?? c.state}</small></button></li>{/each}</ul>{/if}
</div>

<style>
  .checks { border: 1px solid color-mix(in srgb, var(--t) 34%, var(--line)); border-radius: 10px; margin-bottom: 15px; overflow: hidden; } .top { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 11px; width: 100%; padding: 7px 13px 7px 8px; } .top:hover { background: var(--hover); } b { color: var(--t); font-weight: 650; } .top > :global(svg) { color: var(--faint); flex: none; }
  ul { list-style: none; margin: 0; padding: 3px 0 5px; border-top: 1px solid var(--line); max-height: 260px; overflow: auto; } li button { display: flex; align-items: center; gap: 11px; width: 100%; min-height: 28px; padding: 3px 13px; } li button:disabled { opacity: 1; } li button:hover:not(:disabled) { background: var(--hover); } li button :global(svg), small { color: var(--t); flex: none; } li .grow { overflow-wrap: anywhere; } small { font-weight: 600; }
</style>
