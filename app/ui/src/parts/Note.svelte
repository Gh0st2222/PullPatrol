<script lang="ts">
  import { grab } from '../lib/words';
  import { untrack } from 'svelte';
  import type { Remark } from '../lib/types';
  /** Writes a remark on a line, or changes one. */
  let { r, own = '', save, close }: { r: Remark; own?: string; save: (r: Remark) => void; close: () => void } = $props();
  let text = $state(untrack(() => r.text)), code = $state<string | null>(untrack(() => r.replace ?? null));
  const ready = $derived(!!text.trim() || code !== null);
  const done = () => { if (ready) save({ ...r, text: text.trim(), replace: code }); };
</script>

<div class="note" role="group" aria-label="Your remark">
  <small>{r.old ? 'On the removed line' : r.end > r.line ? 'On lines' : 'On line'} {r.line}{r.end > r.line ? ` to ${r.end}` : ''}{r.old ? '' : '. Shift and click another line for more than one'}</small>
  <textarea class="field" rows="3" use:grab bind:value={text} placeholder="What do you want to say about this?" aria-label="Your remark" onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); close(); } if (e.key === 'Enter' && e.ctrlKey) { e.stopPropagation(); done(); } }}></textarea>
  {#if code !== null}
    <small>These lines instead. The author can take them over with one click</small>
    <textarea class="field mono" rows={Math.min(12, Math.max(2, code.split('\n').length))} bind:value={code} spellcheck="false" aria-label="Suggested code"></textarea>
  {/if}
  <div class="acts"><button class="btn main small" disabled={!ready} onclick={done}>Keep it</button><button class="btn small" onclick={close}>Cancel</button>
    {#if !r.old}<button class="btn small quiet" onclick={() => (code = code === null ? own : null)}>{code === null ? 'Suggest other code' : 'Without a suggestion'}</button>{/if}</div>
</div>

<style>
  .note { display: grid; gap: 7px; } small { color: var(--faint); font: 400 0.93em/1.4 var(--sans); } textarea { font-family: var(--sans); } textarea.mono { font-family: var(--mono); white-space: pre; overflow-x: auto; }
</style>
