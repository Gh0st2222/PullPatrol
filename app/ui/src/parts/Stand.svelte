<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Standing } from '../lib/state';
  import Sign from './Sign.svelte';
  /** One line under the title: how it stands, since when, and the next step. */
  let { s, children }: { s: Standing; children?: Snippet } = $props();
</script>

<div class="stand tone-{s.tone}">
  <Sign tone={s.tone} icon={s.icon} size={30} />
  <p><b>{s.text}</b>{#if s.more}<span>{s.more}</span>{/if}</p>
  {@render children?.()}
</div>

<style>
  .stand { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; padding: 8px 12px 8px 9px; margin: 0 0 11px; border-radius: 10px; background: var(--tw); }
  p { flex: 1 1 15em; min-width: 0; overflow-wrap: anywhere; line-height: 1.4; } b { color: var(--t); font-weight: 650; margin-right: 9px; } span { color: var(--soft); }
</style>
