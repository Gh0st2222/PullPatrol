<script lang="ts">
  import { render } from '../lib/md';
  import { args, label, short } from '../lib/steps';
  import type { Entry } from '../lib/types';
  import Icon from './Icon.svelte';
  /** What an agent did, step by step. Each step opens to show what came out of it. */
  let { entries, running, text, dir }: { dir: string; entries: Entry[]; running: { call: string; name: string; args: any } | null; text: string } = $props();
  const results = $derived(new Map(entries.filter((e) => e.type === 'tool').map((e) => [e.call_id!, e])));
  let open = $state<Record<string, boolean>>({});
  const clip = (s: string) => (s.length > 6000 ? `${s.slice(0, 3000)}\n\n[…]\n\n${s.slice(-3000)}` : s);
  const ours = (t: string) => t.startsWith('Three reviewers') || t.startsWith("Your changes couldn't");
  /** Without the words that PullPatrol puts around a note for the agent. */
  const plain = (t: string) => t.replace('The maintainer looked at your work and says:\n\n', '').split('\n\nChange what is needed, run the checks again')[0];
</script>

<div class="steps">
  {#each entries as e, i (e.id)}
    {#if e.type === 'user'}
      {#if i > 0 && e.text && !e.auto}<div class="mine"><small>{ours(e.text) ? 'From PullPatrol' : 'From you'}</small><p class="select">{plain(e.text)}</p></div>{/if}
    {:else if e.type === 'assistant'}
      {#if e.text?.trim() && e.calls?.length}<div class="md">{@html render(e.text)}</div>{/if}
      {#each e.calls ?? [] as c (c.id)}
        {@const r = results.get(c.id)}{@const a = args(c)}{@const l = label(c.name, a.path ? { ...a, path: short(a.path, dir) } : a, r, !r)}
        {#if r || running?.call === c.id}
          <div class="step" class:bad={r && !r.ok}>
            <button aria-expanded={!!open[c.id]} disabled={!r} onclick={() => (open[c.id] = !open[c.id])}><Icon name={l.icon} size={14} /><span class="cut" class:pulse={!r}>{l.verb} <span class="mono">{l.what}</span></span>{#if r && !r.ok}<small>{r.view?.exit ? `exit code ${r.view.exit}` : 'failed'}</small>{/if}</button>
            {#if open[c.id] && r}<pre class="select">{#if c.name === 'shell'}<b>{a.command}</b>{'\n\n'}{/if}{clip(r.view?.patch ?? r.output ?? '')}</pre>{/if}
          </div>
        {/if}
      {/each}
    {:else if e.type === 'error'}<p class="bad select">{e.text}</p>
    {/if}
  {/each}
  {#if text.trim()}<div class="md">{@html render(text, false)}</div>{/if}
</div>

<style>
  .step button { display: flex; align-items: center; gap: 9px; width: 100%; min-height: 27px; padding: 2px 8px 2px 0; border-radius: 6px; color: var(--soft); } .step button:hover:not(:disabled) { color: var(--text); } .step button:disabled { opacity: 1; } .step :global(svg) { flex: none; color: var(--faint); }
  .step small { color: var(--bad); flex: none; } .md { margin: 9px 0 7px; max-width: 82ch; } .bad small { color: var(--mid); }
  pre { margin: 3px 0 9px 23px; padding: 9px 13px; border: 1px solid var(--line); border-radius: var(--radius); background: var(--side); max-height: 320px; overflow: auto; font: 0.84em/1.55 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; } pre b { color: var(--text); font-weight: 700; }
  .mine { margin: 11px 0; padding: 9px 13px; background: var(--raise); border-radius: 9px; max-width: 82ch; } .mine small { color: var(--faint); } .mine p { white-space: pre-wrap; overflow-wrap: anywhere; max-height: 260px; overflow: auto; }
</style>
