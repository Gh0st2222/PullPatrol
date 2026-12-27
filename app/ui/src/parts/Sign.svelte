<script lang="ts">
  import type { Tone } from '../lib/state';
  import Icon from './Icon.svelte';
  /** The sign of a state: its shape and its colour, always the same everywhere. */
  let { tone, icon, size = 28, busy = false }: { tone: Tone; icon: string; size?: number; busy?: boolean } = $props();
</script>

<span class="sign tone-{tone}" class:pulse={busy} class:draft={icon === 'draft'} style:width="{size}px" style:height="{size}px" aria-hidden="true"><Icon name={icon} size={Math.round(size * 0.58)} /></span>

<style>
  .sign { display: grid; place-items: center; flex: none; border-radius: 8px; color: var(--t); background: var(--tw); } .draft { background: none; border: 1.5px dashed var(--faint); } .sign :global(svg) { stroke-width: 1.5; }
</style>
