<script lang="ts">
  import { app } from '../lib/store.svelte';
  import Icon from './Icon.svelte';
  /** What should be noticed wherever somebody is: a newer version, and agents that wait for an answer. They are under the title bar, and gone with one click. */
  let { seen }: { /** The agent that is open, where its question is in view anyway. */ seen: string } = $props();
  const waits = $derived(app.works.filter((w) => w.id !== seen && app.asks(w).some((a) => !app.later.includes(a.id))));
  const u = $derived(app.update && !app.later.includes(app.update.version) ? app.update : null);
  const not = (ids: string[]) => app.later.push(...ids);
</script>

{#if (u || waits.length) && !app.sheet}
  <div class="pops">
    {#each waits.slice(0, 2) as w (w.id)}{@const a = app.asks(w)[0]}
      <div class="pop" role="status"><Icon name="question" size={18} /><div class="grow"><b>An agent waits for your answer</b><p class="two">{w.title}</p><p class="two">{a.title}</p><div class="acts"><button class="btn main small" onclick={() => { app.sel.agents = w.id; app.go('agents'); }}>Show it</button><button class="btn small" onclick={() => not(app.asks(w).map((x) => x.id))}>Later</button></div></div></div>
    {/each}
    {#if u}
      <div class="pop" role="status"><Icon name="get" size={18} /><div class="grow"><b>PullPatrol {u.version} is out</b><p>You have {app.version}.</p><div class="acts"><button class="btn main small" onclick={() => { not([u.version]); app.sheet = 'update'; }}>See what is new</button><button class="btn small" onclick={() => not([u.version])}>Later</button></div></div></div>
    {/if}
  </div>
{/if}

<style>
  .pops { position: fixed; z-index: 30; right: 14px; top: calc(var(--bar) + 10px); width: min(330px, calc(100vw - 28px)); display: grid; gap: 9px; }
  .pop { display: flex; gap: 12px; padding: 13px 15px 14px; background: var(--float); border: 1px solid var(--act); border-radius: 12px; box-shadow: var(--shadow); } .pop > :global(svg) { flex: none; margin-top: 2px; color: var(--act); }
  b { font-weight: 650; } p { color: var(--soft); overflow-wrap: anywhere; } .two { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; } .acts { margin-top: 10px; }
</style>
