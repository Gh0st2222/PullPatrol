<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  /** Every dialog. Escape and a click next to it close it, Tab stays inside, and the title bar stays free to move the window. */
  let { label, close, send, width = 680, away = true, menu = false, plain = false, children }: { label: string; close: () => void; send?: () => void; width?: number; /** Whether a click next to it closes it. Not where that would lose a text. */ away?: boolean; /** Opens under the button at the top left. */ menu?: boolean; plain?: boolean; children: Snippet } = $props();
  let cover = $state<HTMLDivElement>(), box = $state<HTMLDivElement>(), outside = false;
  onMount(() => {
    const before = document.activeElement as HTMLElement | null;
    if (!box!.contains(before)) box!.focus({ preventScroll: true });
    return () => { if (before?.isConnected) before.focus({ preventScroll: true }); };
  });
  function key(e: KeyboardEvent) {
    // Only the uppermost one listens, and only if nothing inside it has taken the key.
    if (e.defaultPrevented || [...document.querySelectorAll('.cover')].at(-1) !== cover || document.querySelector('.viewer')) return;
    if (e.key === 'Escape') { e.preventDefault(); close(); }
    else if (e.key === 'Enter' && e.ctrlKey && send) { e.preventDefault(); send(); }
    else if (e.key === 'Tab') {
      const all = [...box!.querySelectorAll<HTMLElement>('button, input, select, textarea, summary, [tabindex="0"]')].filter((x) => !(x as HTMLButtonElement).disabled && x.tabIndex >= 0 && x.getClientRects().length);
      const at = document.activeElement as HTMLElement, first = all[0], last = all.at(-1);
      if (!first || !last) return;
      if (!box!.contains(at) || (e.shiftKey ? at === first || at === box : at === last)) { e.preventDefault(); (e.shiftKey ? last : first).focus(); }
    }
  }
</script>

<svelte:window onkeydown={key} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="cover" class:menu bind:this={cover} onpointerdown={(e) => (outside = e.target === cover)} onclick={(e) => { if (away && outside && e.target === cover) close(); outside = false; }}>
  <div class="sheet" class:plain role="dialog" aria-modal="true" aria-label={label} tabindex="-1" style:width="{width}px" bind:this={box}>{@render children()}</div>
</div>
