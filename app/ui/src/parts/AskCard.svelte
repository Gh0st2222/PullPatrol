<script lang="ts">
  import { highlight, inline } from '../lib/md';
  import { app } from '../lib/store.svelte';
  import type { Ask } from '../lib/types';
  import Icon from './Icon.svelte';
  /** The agent waits for an answer or for permission. It stands above the footer on every page of the agent, however far that is scrolled. */
  let { ask, session, more }: { ask: Ask; session: string; more: number } = $props();
  const question = $derived(ask.kind === 'question');
  const options = $derived<{ label: string; detail?: string }[]>((ask.view?.options ?? []).map((o: any) => (typeof o === 'string' ? { label: o } : o)));
  const many = $derived(!!ask.view?.multiple);
  let picked = $state<string[]>([]), note = $state(''), refusing = $state(false);
  const go = (allow: boolean, always = false, text = note.trim(), trust = false) => app.do('answer', { session, ask: ask.id, answer: { allow, always, trust, note: text } });
  function pick(l: string) {
    if (!many) return go(true, false, l + (note.trim() ? `. ${note.trim()}` : ''));
    picked = picked.includes(l) ? picked.filter((x) => x !== l) : [...picked, l];
  }
  const own = () => go(true, false, [picked.join(', '), note.trim()].filter(Boolean).join('. '));
</script>

<div class="card" role="group" aria-label={ask.title}>
  <h3 class="select"><Icon name="question" size={16} />{ask.title}</h3>
  {#if ask.reason}<p>{ask.reason}.{more > 0 ? ` ${more} more waiting.` : ''}</p>{/if}
  {#if ask.view?.patch || ask.detail}<pre class="select">{@html highlight(ask.view?.patch ?? ask.detail, ask.view?.patch ? 'diff' : ask.kind === 'command' ? 'powershell' : undefined)}</pre>{/if}
  {#if question}
    <div class="opts">{#each options as o}<button class:on={picked.includes(o.label)} onclick={() => pick(o.label)}><b>{o.label}</b>{#if o.detail}<span>{@html inline(o.detail)}</span>{/if}</button>{/each}</div>
    <div class="acts"><input class="field grow" placeholder="Or answer in your own words" bind:value={note} onkeydown={(e) => e.key === 'Enter' && note.trim() && own()} />{#if note.trim() || picked.length}<button class="btn main" onclick={own}>Answer</button>{/if}<button class="btn quiet" onclick={() => go(false)}>Skip</button></div>
  {:else if refusing}
    <!-- svelte-ignore a11y_autofocus -->
    <div class="acts"><input class="field grow" autofocus placeholder="What should it do instead? (optional)" bind:value={note} onkeydown={(e) => { if (e.key === 'Enter') go(false); if (e.key === 'Escape') refusing = false; }} /><button class="btn" onclick={() => go(false)}>Refuse</button></div>
  {:else}
    <div class="acts"><button class="btn main" onclick={() => go(true)}>Allow once</button>{#if ask.trust}<button class="btn" title={ask.sites ? 'This agent runs its commands without asking from now on and may contact any website, although it has seen something secret. You can take it back above' : 'This agent runs its commands without asking from now on. It still asks before it could erase a drive, before it shows a secret to the AI, and once it has seen one, before it contacts a website. You can take it back above'} onclick={() => go(true, false, '', true)}>Always allow for this agent</button>{/if}{#if ask.always}<button class="btn" onclick={() => go(true, true)}><span class="cut">{ask.always}</span></button>{/if}<button class="btn quiet" onclick={() => (refusing = true)}>Refuse</button></div>
  {/if}
</div>

<style>
  .card { flex: 0 1 auto; display: flex; flex-direction: column; min-height: 0; max-height: min(62vh, 480px); padding: 13px 26px 14px; border-top: 2px solid var(--act); background: var(--raise); } .card > * { flex: none; } h3 { display: flex; gap: 8px; font-size: 1.1em; overflow-wrap: anywhere; } h3 :global(svg) { flex: none; margin-top: 4px; color: var(--act); } p { margin-top: 2px; color: var(--soft); }
  .card > pre, .card > .opts { flex: 0 1 auto; min-height: 44px; overflow: auto; } pre { margin: 11px 0 0; padding: 9px 13px; border: 1px solid var(--line); border-radius: var(--radius); background: var(--side); font: 0.86em/1.6 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; }
  .acts { margin-top: 12px; } .btn { max-width: 100%; } .acts .field { height: 32px; min-width: 180px; }
  .opts { display: grid; gap: 6px; margin-top: 11px; } .opts button { padding: 8px 12px; border: 1px solid var(--line-strong); border-radius: var(--radius); } .opts button:hover, .opts .on { background: var(--hover); border-color: var(--soft); } b { font-weight: 600; display: block; } .opts span { color: var(--soft); }
  @container detail (max-width: 44em) { .card { padding: 10px 14px 11px; } }
  /* With little room the buttons stay, and the rest scrolls behind them. */
  @media (max-height: 640px) { .card { overflow: auto; padding-bottom: 0; } .card > pre, .card > .opts { flex: none; max-height: 30vh; margin-top: 7px; min-height: 0; } pre { padding: 5px 11px; } .card > .acts { position: sticky; bottom: 0; margin-top: 0; padding: 8px 0 9px; background: var(--raise); gap: 6px; } .acts .btn { height: 28px; padding: 0 10px; } }
</style>
