<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/store.svelte';
  import type { PullPage, Review, Settings } from '../lib/types';
  let { page, r, danger, close }: { page: PullPage; r: Review | undefined; danger: number; close: () => void } = $props();
  const p = $derived(page.pull);
  const ways: Record<string, [string, string]> = { squash: ['As one commit', 'All commits become one. The history stays short.'], merge: ['With a merge commit', 'All commits stay as they are.'], rebase: ['One after the other', 'The commits are put on top of the branch.'] };
  const can = $derived(app.repo?.merges ?? []);
  let how = $state(untrack(() => can[0] ?? 'merge')), drop = $state(untrack(() => app.settings!.choices.drop_branch)), busy = $state(false), error = $state('');
  const old = $derived(r?.state !== 'done' || r.head !== p.head);
  /** Only a branch in this repository can go, and never the main one. */
  const mayDrop = $derived(!p.fork && p.branch !== app.repo?.branch);
  async function go() {
    busy = true;
    error = '';
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const more = await invoke<string>('merge', { repo: app.name, number: p.number, head: p.head, how, branch: mayDrop && drop ? p.branch : '' });
      const { number, base } = p;
      if (mayDrop && drop !== app.settings!.choices.drop_branch) app.do<Settings>('choices', { choices: { ...$state.snapshot(app.settings!.choices), drop_branch: drop } }).then((s) => app.take(s));
      app.say(`#${number} is merged into ${base}.${more ? ` ${more}` : ''}`, !!more);
      close();
      app.after('pulls', number);
    } catch (e) { error = String(e); }
    busy = false;
  }
</script>

<div class="back"><div class="sheet" role="dialog" aria-label="Merge" tabindex="-1" style="width: 500px" onkeydown={(e) => e.key === 'Escape' && close()}>
  <h2>Merge into {p.base}</h2>
  <p class="soft" style="margin: 2px 0 12px">#{p.number} {p.title}, by {p.author}</p>
  {#if danger}<p class="bad">This change has {danger === 1 ? 'a danger sign' : `${danger} danger signs`}.</p>{/if}
  {#if p.checks === 'bad'}<p class="bad">Some checks of the build server fail.</p>{:else if p.checks === 'run'}<p class="mid">Checks are still running.</p>{/if}
  {#if old}<p class="mid">No AI has reviewed this version.</p>{:else if r?.verdict && r.verdict.choice !== 'approve'}<p class="mid">The AI review doesn't recommend it: {r.verdict.why}</p>{/if}
  <div class="ways" role="radiogroup" aria-label="How">{#each can as w}<button role="radio" aria-checked={how === w} class:on={how === w} onclick={() => (how = w)}><b>{ways[w][0]}</b><small>{ways[w][1]}</small></button>{/each}</div>
  {#if mayDrop}<button class="check" role="switch" aria-checked={drop} onclick={() => (drop = !drop)}><i class="sw" class:on={drop}></i><span>Delete the branch <span class="mono">{p.branch}</span> afterwards</span></button>{/if}
  {#if error}<p class="bad select" role="alert">{error}</p>{/if}
  <div class="acts"><button class="btn main" disabled={busy || !can.length} onclick={go}>{busy ? 'Merging' : 'Merge'}</button><button class="btn" onclick={close}>Cancel</button><span class="faint grow">Merges exactly the commit you are looking at.</span></div>
</div></div>

<style>
  .ways { display: grid; gap: 7px; margin: 12px 0 9px; } .acts { margin-top: 12px; } .ways button { padding: 9px 13px; border: 1px solid var(--line-strong); border-radius: var(--radius); } .ways button:hover { background: var(--hover); } .ways .on { border-color: var(--accent); background: var(--accent-wash); }
  b { font-weight: 600; display: block; } small { color: var(--soft); font-size: 0.95em; } p.bad { margin-bottom: 4px; } .acts .faint { font-size: 0.93em; }
</style>
