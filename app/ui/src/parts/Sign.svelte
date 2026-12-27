<script lang="ts">
  import type { Tone } from '../lib/state';
  import Icon from './Icon.svelte';
  /** The sign of a state: its shape and its colour, always the same everywhere. */
  let { tone, icon, size = 28, busy = false }: { tone: Tone; icon: string; size?: number; busy?: boolean } = $props();
</script>

<span class="sign tone-{tone}" class:busy class:draft={icon === 'draft'} style:width="{size}px" style:height="{size}px" aria-hidden="true"><Icon name={icon} size={Math.round(size * 0.58)} /></span>

<style>
  .busy { position: relative; } .busy::after { content: ''; position: absolute; inset: -2px; border-radius: 10px; border: 2px solid transparent; border-top-color: var(--t); animation: turn 1.6s linear infinite; border-radius: 50%; } @keyframes turn { to { transform: rotate(1turn); } } @media (prefers-reduced-motion: reduce) { .busy::after { animation-duration: 8s; } }
  .sign { display: grid; place-items: center; flex: none; border-radius: 8px; color: var(--t); background: var(--tw); } .draft { background: none; border: 1.5px dashed var(--faint); } .sign :global(svg) { stroke-width: 1.5; }
</style>
