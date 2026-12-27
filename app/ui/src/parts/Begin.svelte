<script lang="ts">
  import { board } from '../lib/board.svelte';
  import { app } from '../lib/store.svelte';
  import { stages } from '../lib/state';
  import Icon from './Icon.svelte';
  /** Nothing is open yet: where something waits, the most urgent first. */
  let { view }: { view: 'pulls' | 'issues' } = $props();
  const order = $derived(view === 'pulls' ? ['decide', 'delivered', 'merge', 'review', 'mine'] : ['answer', 'ready', 'new']);
  const about: Record<string, string> = { decide: 'The AI has read them, now you decide', delivered: 'New commits came after a request for changes', merge: 'Approved, and nothing stands against it', review: 'Nobody has looked at the newest version', mine: 'Those you have opened yourself', answer: 'Somebody wrote, or the AI suggests a next step', ready: 'Clear enough for you or an agent to start', new: 'Nobody has answered yet' };
  const all = $derived(order.map((id) => ({ s: stages[view].find((s) => s.id === id)!, n: board.count(view, id) })).filter((x) => x.n));
</script>

<div class="empty mid-page">
  <h2>{view === 'pulls' ? 'Choose a pull request' : 'Choose an issue'}</h2>
  {#each all as { s, n } (s.id)}<button class="tone-{s.tone}" onclick={() => app.goto_stage(view, s.id)}><b class="n">{n}</b><span class="grow"><b>{s.name}</b><small>{about[s.id]}</small></span><Icon name="right" size={14} /></button>{/each}
  <p class="faint"><button class="link" onclick={() => (app.sheet = 'legend')}>What the signs and colours mean</button> <kbd>?</kbd></p>
</div>

<style>
  .mid-page { margin: auto; width: min(430px, 100%); } h2 { font-size: 1.3em; color: var(--text); margin-bottom: 17px; } p { margin-top: 20px; } p kbd { margin-left: 5px; }
  div > button { display: flex; align-items: center; gap: 15px; width: 100%; padding: 9px 13px; border-radius: 9px; text-align: left; } div > button:hover { background: var(--hover); } b { display: block; font-weight: 600; color: var(--text); margin: 0; } small { display: block; color: var(--soft); font-size: 0.93em; }
  .n { min-width: 34px; padding: 4px 7px; border-radius: 8px; background: var(--tw); color: var(--t); text-align: center; font-variant-numeric: tabular-nums; }
</style>
