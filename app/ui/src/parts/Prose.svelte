<script lang="ts">
  import { github, shots } from '../lib/html';
  import { app } from '../lib/store.svelte';
  /** A text from GitHub. Pictures open in the viewer, and videos play right here. */
  let { html, none = '' }: { html: string; none?: string } = $props();
  const clean = $derived(github(html));
  function click(e: MouseEvent) {
    const img = (e.target as HTMLElement).closest('img[data-url]');
    if (!img || img.classList.contains('emoji')) return;
    e.preventDefault();
    const all = shots(html);
    app.look(all, all.findIndex((s) => s.url === img.getAttribute('data-url')));
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
{#if html.trim()}<div class="md" onclick={click}>{@html clean}</div>{:else if none}<p class="faint">{none}</p>{/if}

<style>
  .md :global(.emoji) { display: inline; width: 1.2em; height: 1.2em; border: 0; margin: 0 1px; vertical-align: -0.2em; cursor: inherit; }
</style>
