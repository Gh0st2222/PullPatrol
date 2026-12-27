<script lang="ts">
  import { app } from '../lib/store.svelte';
  import { many } from '../lib/words';
  import Icon from './Icon.svelte';
  /** Other open pull requests that want to solve the same issue or change the same files. */
  let { number }: { number: number } = $props();
  const all = $derived(app.overlaps[number] ?? []);
</script>

{#if all.length}
  <section aria-label="Overlaps">
    <h3><Icon name="warn" size={15} />{all.length === 1 ? 'Another pull request gets in its way' : `${all.length} other pull requests get in its way`}</h3>
    {#each all.slice(0, 4) as c (c.number)}<button onclick={() => app.follow({ repo: app.name, number: c.number, kind: 'pull' })}><b>#{c.number} {c.title}</b><small>{c.mine ? 'Yours' : `By ${c.who}`}{c.draft ? ', a draft' : ''}. {c.issue ? `Both solve issue #${c.issue}. ` : ''}{c.same ? `Both change ${c.files.slice(0, 2).join(' and ')}${c.same > 2 ? ` and ${many(c.same - 2, 'more file')}` : ''}.` : ''}</small></button>{/each}
    <p class="faint">Whichever is merged first, the other one may have to be changed.</p>
  </section>
{/if}

<style>
  section { border: 1px solid color-mix(in srgb, var(--mid) 40%, var(--line)); border-radius: 11px; padding: 11px 15px 12px; margin-bottom: 18px; } h3 { display: flex; align-items: center; gap: 8px; font-size: 1.03em; margin-bottom: 4px; } h3 :global(svg) { color: var(--mid); flex: none; }
  button { display: block; width: 100%; padding: 5px 0; } button:hover b { text-decoration: underline; text-underline-offset: 3px; } b { font-weight: 600; } small { display: block; color: var(--soft); font-size: 0.95em; overflow-wrap: anywhere; } p { font-size: 0.93em; margin-top: 3px; }
</style>
