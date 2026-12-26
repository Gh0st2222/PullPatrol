<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '../lib/store.svelte';
  import type { Choices, Settings } from '../lib/types';
  import Connect from './Connect.svelte';
  import FromGhost from './FromGhost.svelte';
  import Icon from './Icon.svelte';
  const s = $derived(app.settings!), c = $derived(s.choices);
  onMount(() => { app.loadModels(); });
  async function set(change: Partial<Choices>) { app.take(await app.do<Settings>('choices', { choices: { ...$state.snapshot(c), ...change } })); }
  const efforts = $derived(app.models.find((m) => m.id === s.model)?.efforts ?? []);
  const sorted = $derived([...app.models].sort((a, b) => +b.featured - +a.featured || a.name.localeCompare(b.name)));
  const price = (m: (typeof app.models)[0]) => (m.priced ? ` ($${m.price_in} in, $${m.price_out} out per million)` : '');
  const flips: [keyof Choices, string, string][] = [
    ['self_review', "Review the agents' work", 'The three reviewers look at every fix before you do'],
    ['send_back', 'Send blockers back once', 'The agent gets one round to repair what the reviewers confirmed'],
    ['pictures', 'Show pictures to the AI', 'From descriptions, if the model can see'],
    ['signature', 'Say that an AI helped', 'Adds a small line under what you post'],
  ];
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (app.sheet = null)} />

{#snippet pick(value: string, change: (v: string) => void, name: string, none = '')}
  <select class="field" aria-label={name} {value} onchange={(e) => change(e.currentTarget.value)}>
    {#if none}<option value="">{none}</option>{/if}
    {#if value && !app.models.some((m) => m.id === value)}<option {value}>{value.split(':').pop()}</option>{/if}
    {#each sorted as m (m.id)}<option value={m.id}>{m.name}{price(m)}</option>{/each}
  </select>
{/snippet}

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="back" onclick={(e) => e.target === e.currentTarget && (app.sheet = null)}>
  <div class="sheet" role="dialog" aria-label="Settings" style="width: 720px; padding-bottom: 26px">
    <div class="acts"><h2 class="grow">Settings</h2><button class="icon" aria-label="Close" onclick={() => (app.sheet = null)}><Icon name="close" /></button></div>

    <section><h3>AI services</h3><FromGhost /><Connect /></section>

    {#if s.ready}
      <section><h3>Models</h3>
        <label><span>For everything</span>{@render pick(s.model, (model) => app.prefer({ model }), 'Model')}</label>
        <label><span>For reviews</span>{@render pick(c.review_model, (review_model) => set({ review_model }), 'Model for reviews', 'The same')}</label>
        <label><span>For agents</span>{@render pick(c.work_model, (work_model) => set({ work_model }), 'Model for agents', 'The same')}</label>
        {#if efforts.length}<label><span>How much it thinks</span><select class="field" value={s.effort} onchange={(e) => app.prefer({ effort: e.currentTarget.value })}>{#if !efforts.includes(s.effort)}<option value={s.effort}>{s.effort}</option>{/if}{#each efforts as x}<option value={x}>{x[0].toUpperCase() + x.slice(1)}</option>{/each}</select></label>{/if}
      </section>
    {/if}

    <section><h3>Reviews and agents</h3>
      {#each flips as [k, name, about]}<button class="check" role="switch" aria-checked={!!c[k]} onclick={() => set({ [k]: !c[k] })}><i class="sw" class:on={c[k]}></i><span>{name}<small>{about}</small></span></button>{/each}
      <label><span>Reviews at the same time</span><input class="field few" type="number" min="1" max="8" value={c.reviews} onchange={(e) => set({ reviews: +e.currentTarget.value || 1 })} /></label>
      <label><span>Agents at the same time</span><input class="field few" type="number" min="1" max="8" value={c.agents} onchange={(e) => set({ agents: +e.currentTarget.value || 1 })} /></label>
    </section>

    <section><h3>Look</h3>
      <div class="seg" role="radiogroup" aria-label="Theme">{#each [['night', 'Night'], ['day', 'Day']] as [id, name]}{@const on = (s.theme === 'day' || s.theme === 'paper') === (id === 'day')}<button role="radio" aria-checked={on} class:on onclick={() => app.prefer({ theme: id })}>{name}</button>{/each}</div>
      <label><span>Text size</span><input class="field few" type="number" min="12" max="18" value={s.text_size} onchange={(e) => app.prefer({ text_size: +e.currentTarget.value || 14 })} /></label>
    </section>

    <section><h3>Keys</h3><div class="keys">{#each [['1 2 3', 'Pull requests, issues, agents'], ['J K', 'Next and previous'], ['R', 'Review, or look into it'], ['A', 'Approve'], ['X', 'Request changes'], ['C', 'Comment'], ['F', 'Give an issue to an agent'], ['/', 'Find'], ['F5', 'Reload']] as [k, what]}<span><kbd>{k}</kbd>{what}</span>{/each}</div></section>
    <p class="faint">PullPatrol {app.version}. Built on <button class="link" onclick={() => app.link('https://github.com/Gh0st2222/ghost-harness')}>Ghost</button>. Free for noncommercial use and for your own work. <button class="link" onclick={() => app.link('https://github.com/Gh0st2222/PullPatrol')}>Source and licence</button></p>
  </div>
</div>

<style>
  section { padding: 17px 0 13px; border-bottom: 1px solid var(--line); } section + p { margin-top: 15px; } h3 { font-size: 1.06em; margin-bottom: 9px; }
  label { display: flex; align-items: center; gap: 14px; margin-top: 7px; } label > span { flex: 0 0 190px; } select.field { max-width: 400px; } .few { width: 74px; } .check { width: 100%; }
  .seg { display: inline-flex; border: 1px solid var(--line-strong); border-radius: 7px; overflow: hidden; } .seg button { height: 30px; padding: 0 16px; color: var(--soft); } .seg .on { background: var(--press); color: var(--text); font-weight: 550; }
  .keys { display: grid; grid-template-columns: repeat(auto-fill, minmax(210px, 1fr)); gap: 6px 18px; } .keys kbd { display: inline-block; min-width: 26px; text-align: center; margin-right: 10px; }
</style>
