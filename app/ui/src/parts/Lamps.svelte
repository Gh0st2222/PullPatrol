<script lang="ts">
  import type { Grade } from '../lib/types';
  import { axisName, gradeName, type Look } from '../lib/words';
  /** Three lamps, one for each question. Dark: nobody looked. A ring: the change is newer than the review. */
  let { items, look, size = 13, down = false }: { items: { id: string; grade: Grade | null; busy?: boolean }[]; look: Look; size?: number; down?: boolean } = $props();
  const says = $derived(look === 'none' ? 'No AI has looked at this yet' : look === 'running' ? 'An AI is looking at this' : `${look === 'old' ? 'Looked at before the newest commits. ' : ''}${items.map((i) => `${axisName[i.id]} ${i.grade ? gradeName[i.grade] : 'has no answer'}`).join(', ')}`);
</script>

<span class="lamps" class:down role="img" aria-label={says} title={says}>
  {#each items as i (i.id)}
    {@const g = look === 'none' ? null : i.grade}
    <svg width={size} height={size} viewBox="0 0 14 14" class="{g ?? 'dark'} {look}" class:pulse={look === 'running' && !g}>
      <circle cx="7" cy="7" r="6" />
      {#if g === 'pass'}<path d="M4.200 7.200l2 2 3.700-4.200" />{:else if g === 'concerns'}<path d="M4.300 7h5.400" />{:else if g === 'fail'}<path d="M4.800 4.800l4.400 4.400M9.200 4.800l-4.400 4.400" />{/if}
    </svg>
  {/each}
</span>

<style>
  .lamps { display: inline-flex; gap: 3px; flex: none; } .down { flex-direction: column; }
  svg { fill: none; stroke-linecap: round; stroke-linejoin: round; stroke-width: 1.8; display: block; }
  .dark circle { stroke: var(--line-strong); stroke-width: 1.3; }
  .dark.running circle { stroke: var(--soft); fill: var(--press); }
  .pass circle { fill: var(--ok); } .concerns circle { fill: var(--mid); } .fail circle { fill: var(--bad); }
  path { stroke: var(--bg); }
  /* An old review keeps its shape and loses its light. */
  .old:not(.dark) circle { fill: none; stroke-width: 1.4; }
  .old.pass circle, .old.pass path { stroke: var(--ok); } .old.concerns circle, .old.concerns path { stroke: var(--mid); } .old.fail circle, .old.fail path { stroke: var(--bad); }
  .old path { stroke-width: 1.500; }
</style>
