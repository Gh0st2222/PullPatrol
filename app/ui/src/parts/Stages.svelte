<script lang="ts">
  import { board } from '../lib/board.svelte';
  import { app, type View } from '../lib/store.svelte';
  import { stages } from '../lib/state';
  /** The stages of a list with their numbers: one click shows only what is there. */
  let { view, done }: { view: View; done?: () => void } = $props();
  const kind = $derived(view === 'pulls' || view === 'issues' ? view : null);
  const at = $derived(kind && app.shown[kind] !== 'open' ? app.shown[kind] : app.stage[view]);
  const list = $derived(stages[view].filter((s) => s.id !== 'team' || app.teams.length));
  const go = (id: string) => { app.goto_stage(view, id); done?.(); };
</script>

{#snippet line(id: string, name: string, tone: string, n?: number)}
  <button class="stage tone-{tone}" class:on={at === id} class:nil={!n && n !== undefined} aria-current={at === id ? 'true' : undefined} onclick={() => go(id)}><i class="dot" aria-hidden="true"></i><span class="grow cut">{name}</span>{#if n !== undefined}<span class="num">{n}</span>{/if}</button>
{/snippet}

<div class="stages" role="group" aria-label="Stages">
  {#each list as s (s.id)}
    {#if s.head}<h4>{s.head}</h4>{/if}
    {@render line(s.id, s.name, s.tone, kind && app.shown[kind] !== 'open' ? undefined : board.count(view, s.id))}
  {/each}
  <h4>Everything</h4>
  {@render line('all', kind ? 'All open' : 'All', 'calm', kind && app.shown[kind] !== 'open' ? undefined : board.count(view, 'all'))}
  {#if view === 'pulls'}{@render line('merged', 'Merged', 'calm')}{/if}
  {#if kind}{@render line('closed', 'Closed', 'calm')}{/if}
</div>

<style>
  .stages { display: flex; flex-direction: column; gap: 1px; } h4 { margin: 9px 0 2px 12px; font: 600 0.82em var(--sans); color: var(--faint); } h4:first-child { margin-top: 4px; }
  .stage { display: flex; align-items: center; gap: 9px; flex: none; min-height: 28px; padding: 2px 10px 2px 13px; border-radius: 7px; color: var(--soft); font-size: 0.96em; } .stage:hover { background: var(--hover); color: var(--text); } .stage.on { background: var(--press); color: var(--text); font-weight: 600; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--t); flex: none; } .num { min-width: 1.5em; text-align: right; font-variant-numeric: tabular-nums; font-weight: 600; color: var(--text); }
  /* What is empty stays where it is, so that nothing moves, but it steps back. */
  .nil:not(.on) { color: var(--faint); } .nil .num { color: var(--faint); font-weight: 400; } .nil .dot { background: none; border: 1.5px solid var(--faint); }
</style>
