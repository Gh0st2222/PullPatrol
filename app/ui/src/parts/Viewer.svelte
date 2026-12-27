<script lang="ts">
  import { save } from '@tauri-apps/plugin-dialog';
  import { app } from '../lib/store.svelte';
  import { base } from '../lib/words';
  import Icon from './Icon.svelte';
  /** Pictures and videos over the whole window: zoom, move, compare with the version before, and step through a video. */
  const g = $derived(app.gallery!);
  const s = $derived(g.shots[g.at]);
  let zoom = $state(0), x = $state(0), y = $state(0), cut = $state(50), side = $state(true);
  let size = $state({ w: 0, h: 0 }), stage = $state<HTMLDivElement>(), video = $state<HTMLVideoElement>(), bad = $state(false), speed = $state(1);
  let room = $state({ w: 1, h: 1 });
  const fit = $derived(size.w ? Math.min(1, (room.w - 40) / (size.w * (s.before && side ? 2 : 1)), (room.h - 40) / size.h) : 1);
  const now = $derived(zoom || fit);
  $effect(() => { void s.src; zoom = x = y = 0; cut = 50; bad = false; size = { w: 0, h: 0 }; speed = 1; });
  $effect(() => { stage?.focus(); });
  $effect(() => { if (video) video.playbackRate = speed; });

  const close = () => (app.gallery = null);
  const go = (d: number) => (g.at = (g.at + d + g.shots.length) % g.shots.length);
  function set(to: number, at?: MouseEvent) {
    to = Math.min(16, Math.max(0.05, to));
    if (at && stage) {
      // What is under the mouse stays there.
      const r = stage.getBoundingClientRect(), dx = at.clientX - r.x - r.width / 2 - x, dy = at.clientY - r.y - r.height / 2 - y;
      x -= dx * (to / now - 1);
      y -= dy * (to / now - 1);
    }
    zoom = to;
  }
  const frame = (d: number) => { if (video) { video.pause(); video.currentTime = Math.max(0, video.currentTime + d / 30); } };
  function key(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === 'Escape') return close();
    if (s.video) {
      if (e.key === ',') frame(-1);
      if (e.key === '.') frame(1);
      if (e.key === ' ' && document.activeElement !== video) { e.preventDefault(); video?.paused ? video.play() : video?.pause(); }
    } else {
      if (e.key === '+' || e.key === '=') set(now * 1.25);
      if (e.key === '-') set(now / 1.25);
      if (e.key === '0') zoom = x = y = 0;
      if (e.key === '1') set(1);
    }
    if (g.shots.length > 1 && !(s.video && document.activeElement === video)) { if (e.key === 'ArrowRight') go(1); if (e.key === 'ArrowLeft') go(-1); }
  }
  let drag: { x: number; y: number } | null = null;
  const down = (e: PointerEvent) => { if (s.video || (e.target as HTMLElement).closest('input, button')) return; drag = { x: e.clientX - x, y: e.clientY - y }; stage?.setPointerCapture(e.pointerId); };
  const move = (e: PointerEvent) => { if (drag) { x = e.clientX - drag.x; y = e.clientY - drag.y; } };
  async function keep() {
    const to = await save({ defaultPath: /\.\w{3,4}$/.test(s.name) ? base(s.name) : s.video ? 'video.mp4' : 'picture.png' });
    if (to && (await app.do('save_media', { url: s.url ?? null, repo: app.name, sha: s.blob?.sha ?? '', path: s.blob?.path ?? '', to })) !== undefined) app.say('Saved.');
  }
  const seen = (e: Event) => { const i = e.currentTarget as HTMLImageElement; size = { w: i.naturalWidth || 600, h: i.naturalHeight || 400 }; };
</script>

<svelte:window onkeydowncapture={key} />

<div class="viewer" role="dialog" aria-label={s.name}>
  <header>
    <span class="cut grow">{s.name}{#if g.shots.length > 1}<small>{g.at + 1} of {g.shots.length}</small>{/if}</span>
    {#if s.video}
      <button class="icon" title="One frame back (,)" aria-label="One frame back" onclick={() => frame(-1)}><Icon name="left" /></button>
      <button class="icon" title="One frame on (.)" aria-label="One frame on" onclick={() => frame(1)}><Icon name="right" /></button>
      <button class="btn small" title="Speed" onclick={() => (speed = speed === 1 ? 0.5 : speed === 0.5 ? 0.25 : speed === 0.25 ? 2 : 1)}>{speed}×</button>
    {:else}
      {#if s.before}<button class="btn small" onclick={() => { side = !side; zoom = x = y = 0; }}>{side ? 'Lay over each other' : 'Side by side'}</button>{/if}
      <button class="btn small" title="Real size (1), or fitted (0)" onclick={() => (zoom ? (zoom = x = y = 0) : set(1))}>{Math.round(now * 100)}%</button>
    {/if}
    <button class="icon" title="Save a copy" aria-label="Save a copy" onclick={keep}><Icon name="save" /></button>
    {#if s.url}<button class="icon" title="Open in the browser" aria-label="Open in the browser" onclick={() => app.link(s.url!)}><Icon name="link" /></button>{/if}
    <button class="icon" title="Close (Esc)" aria-label="Close" onclick={close}><Icon name="close" /></button>
  </header>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex, a11y_click_events_have_key_events -->
  <div class="stage" role="group" tabindex="0" bind:this={stage} bind:clientWidth={room.w} bind:clientHeight={room.h} onwheel={(e) => { if (!s.video) { e.preventDefault(); set(now * (e.deltaY < 0 ? 1.15 : 1 / 1.15), e); } }} onpointerdown={down} onpointermove={move} onpointerup={() => (drag = null)} ondblclick={(e) => !s.video && (zoom ? (zoom = x = y = 0) : set(Math.max(1, fit * 2), e))} onclick={(e) => e.target === stage && !zoom && close()}>
    {#if bad}<p class="soft">This file couldn't be shown. {#if s.url}<button class="link" onclick={() => app.link(s.url!)}>Open it in the browser</button>{/if}</p>
    {:else if s.video}<!-- svelte-ignore a11y_media_has_caption --><video bind:this={video} src={s.src} controls autoplay onerror={() => (bad = true)}></video>
    {:else}
      <div class="pics" style:transform="translate({x}px, {y}px)">
        {#if s.before && side}
          <figure><img src={s.before} alt="Before" draggable="false" style:width="{size.w * now}px" /><figcaption>Before</figcaption></figure>
          <figure><img src={s.src} alt="After" draggable="false" style:width="{size.w * now}px" onload={seen} onerror={() => (bad = true)} /><figcaption>After</figcaption></figure>
        {:else}
          <div class="over" class:big={now >= 3}>
            <img src={s.src} alt={s.name} draggable="false" style:width="{size.w * now}px" onload={seen} onerror={() => (bad = true)} />
            {#if s.before}<img class="top" src={s.before} alt="Before" draggable="false" style:width="{size.w * now}px" style:clip-path="inset(0 {100 - cut}% 0 0)" /><b style:left="{cut}%"></b>{/if}
          </div>
        {/if}
      </div>
    {/if}
  </div>
  {#if s.before && !side}<label class="cutter"><span>Before</span><input type="range" min="0" max="100" bind:value={cut} aria-label="How much of the old version is shown" /><span>After</span></label>{/if}
  {#if g.shots.length > 1}
    <button class="step l" aria-label="Previous" onclick={() => go(-1)}><Icon name="left" size={20} /></button><button class="step r" aria-label="Next" onclick={() => go(1)}><Icon name="right" size={20} /></button>
  {/if}
</div>

<style>
  .viewer { position: fixed; inset: var(--bar) 0 0; z-index: 60; background: var(--side); display: flex; flex-direction: column; }
  header { display: flex; align-items: center; gap: 6px; height: 48px; padding: 0 12px 0 18px; border-bottom: 1px solid var(--line); } header span { font-weight: 600; } small { color: var(--faint); font-weight: 400; margin-left: 11px; }
  .stage { flex: 1; min-height: 0; overflow: hidden; display: grid; place-items: center; touch-action: none; outline: none; } .stage:active { cursor: grabbing; }
  .pics { display: flex; gap: 18px; width: max-content; } figure { margin: 0; } figcaption { text-align: center; color: var(--faint); margin-top: 7px; }
  img { display: block; max-width: none; background: repeating-conic-gradient(var(--raise) 0 25%, var(--bg) 0 50%) 0 0 / 20px 20px; user-select: none; } .big img { image-rendering: pixelated; }
  .over { position: relative; } .top { position: absolute; inset: 0; } .over b { position: absolute; top: 0; bottom: 0; width: 2px; margin-left: -1px; background: var(--text); }
  video { max-width: calc(100vw - 40px); max-height: calc(100vh - 182px); background: #000; border-radius: 6px; }
  .cutter { display: flex; align-items: center; justify-content: center; gap: 12px; height: 46px; color: var(--soft); } .cutter input { width: min(420px, 50vw); accent-color: var(--brand); }
  .step { position: absolute; top: 50%; width: 40px; height: 40px; border-radius: 50%; display: grid; place-items: center; background: var(--float); border: 1px solid var(--line-strong); } .step:hover { background: var(--hover); } .l { left: 16px; } .r { right: 16px; }
</style>
