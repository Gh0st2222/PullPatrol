<script lang="ts">
  import { tick } from 'svelte';
  import Icon from './Icon.svelte';
  /** A menu to choose one thing from. It opens where there is room, and long ones can be searched. */
  type Item = { id: string; name: string; more?: string };
  let { value, items, change, name, note = '' }: { value: string; items: Item[]; change: (id: string) => void; name: string; note?: string } = $props();
  let open = $state(false), find = $state(''), at = $state(0), place = $state({ left: 0, width: 0, top: 0, bottom: 0, up: false, high: 0 });
  let button = $state<HTMLButtonElement>(), menu = $state<HTMLDivElement>(), typed = '', since = 0;
  const id = $props.id();
  const now = $derived(items.find((i) => i.id === value));
  const long = $derived(items.length > 12);
  const shown = $derived.by(() => { const q = find.trim().toLowerCase().split(/\s+/); return items.filter((i) => q.every((x) => `${i.name} ${i.id}`.toLowerCase().includes(x))); });
  async function show() {
    const r = button!.getBoundingClientRect(), under = innerHeight - r.bottom - 14, over = r.top - 14;
    const want = Math.min(400, items.length * 34 + (long ? 56 : 14) + (note ? 30 : 0)), up = under < want && over > under;
    const width = Math.min(Math.max(r.width, long ? 400 : 0), innerWidth - 16);
    place = { left: Math.max(8, Math.min(r.left, innerWidth - width - 8)), width, top: r.bottom + 4, bottom: innerHeight - r.top + 4, up, high: Math.max(120, Math.min(want, up ? over : under)) };
    find = '';
    at = Math.max(0, items.findIndex((i) => i.id === value));
    open = true;
    await tick();
    menu?.showPopover();
    (menu?.querySelector<HTMLElement>('input') ?? menu)?.focus({ preventScroll: true });
    see('center');
  }
  function hide(back = true) { if (!open) return; open = false; if (back) button?.focus({ preventScroll: true }); }
  const see = (block: ScrollLogicalPosition = 'nearest') => requestAnimationFrame(() => menu?.querySelector('.at')?.scrollIntoView({ block }));
  function take(i: Item | undefined) { if (!i) return; hide(); if (i.id !== value) change(i.id); }
  function key(e: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1, PageDown: 8, PageUp: -8 }[e.key];
    if (e.key === 'Escape') hide();
    else if (e.key === 'Tab') hide();
    else if (e.key === 'Enter' || (e.key === ' ' && !long)) take(shown[at]);
    else if (step) { at = Math.max(0, Math.min(shown.length - 1, at + step)); see(); }
    else if (e.key === 'Home' && !long) { at = 0; see(); }
    else if (e.key === 'End' && !long) { at = shown.length - 1; see(); }
    else if (!long && e.key.length === 1 && !e.ctrlKey && !e.altKey) {
      // Typing jumps to the first name that begins like that.
      typed = Date.now() - since > 900 ? e.key : typed + e.key; since = Date.now();
      const to = items.findIndex((i) => i.name.toLowerCase().startsWith(typed.toLowerCase())); if (to >= 0) { at = to; see(); }
    } else return;
    e.preventDefault();
    e.stopPropagation();
  }
  const out = (e: Event) => { if (open && !menu?.contains(e.target as Node) && !button?.contains(e.target as Node)) { hide(false); e.stopPropagation(); } };
</script>

<svelte:window onpointerdowncapture={out} onresize={() => hide(false)} onwheelcapture={out} />

<button type="button" class="field pick" bind:this={button} role="combobox" aria-haspopup="listbox" aria-expanded={open} aria-controls="{id}-list" aria-label="{name}: {now?.name ?? value}" onclick={() => (open ? hide() : show())} onkeydown={(e) => { if (!open && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) { e.preventDefault(); show(); } }}>
  <span class="grow cut">{now?.name ?? value}</span>{#if now?.more}<small>{now.more}</small>{/if}<Icon name="down" size={13} />
</button>
{#if open}
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="menu" popover="manual" bind:this={menu} tabindex="-1" onkeydown={key} role="dialog" aria-label={name} style:left="{place.left}px" style:width="{place.width}px" style:max-height="{place.high}px" style:top={place.up ? 'auto' : `${place.top}px`} style:bottom={place.up ? `${place.bottom}px` : 'auto'}>
    {#if long}<input class="field" bind:value={find} oninput={() => { at = 0; see(); }} placeholder="Find" spellcheck="false" aria-label="Find in {name}" />{/if}
    <div class="all" role="listbox" id="{id}-list" aria-label={name}>
      {#each shown as i, n (i.id)}
        <button type="button" role="option" tabindex="-1" aria-selected={i.id === value} class:at={n === at} onpointermove={() => (at = n)} onclick={() => take(i)}><i>{#if i.id === value}<Icon name="check" size={13} />{/if}</i><span class="grow cut" title={i.name}>{i.name}</span>{#if i.more}<small>{i.more}</small>{/if}</button>
      {:else}<p class="faint">Nothing matches</p>{/each}
    </div>
    {#if note}<p class="faint note">{note}</p>{/if}
  </div>
{/if}

<style>
  .pick { display: flex; align-items: center; gap: 9px; text-align: left; min-width: 0; } .pick:hover { background: var(--hover); } .pick[aria-expanded='true'] { border-color: var(--accent); } .pick :global(svg) { flex: none; color: var(--faint); }
  small { color: var(--faint); font-size: 0.93em; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .menu { position: fixed; inset: auto; margin: 0; flex-direction: column; padding: 5px; color: var(--text); background: var(--float); border: 1px solid var(--line-strong); border-radius: 10px; box-shadow: var(--shadow); font-size: var(--fs); overflow: hidden; } .menu:popover-open { display: flex; }
  .menu input { flex: none; margin-bottom: 5px; } .all { overflow-y: auto; min-height: 0; }
  .all button { display: flex; align-items: center; gap: 7px; width: 100%; min-height: 34px; padding: 4px 10px 4px 7px; border-radius: 6px; } .all .at { background: var(--press); } .all i { width: 15px; flex: none; color: var(--accent); display: grid; } p { padding: 9px 11px; } .note { flex: none; padding: 7px 11px 4px; font-size: 0.93em; }
</style>
