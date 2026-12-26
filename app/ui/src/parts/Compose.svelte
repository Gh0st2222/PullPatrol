<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '../lib/store.svelte';
  import type { Choice, Finding, PullPage, Review } from '../lib/types';
  import { inline } from '../lib/md';
  import { axisName, many } from '../lib/words';
  /** The last look before something is posted on GitHub. */
  let { page, choice, r, danger, close }: { page: PullPage; choice: Choice; r: Review | undefined; danger: number; close: () => void } = $props();
  const p = $derived(page.pull);
  const usable = $derived(r?.state === 'done' && r.head === p.head ? r : undefined);
  const offered = $derived<Finding[]>(choice === 'decline' ? [] : (usable?.findings ?? []).filter((f) => f.status === 'confirmed' || f.status === 'unsure'));
  // The draft was written for one advice. For another decision it would say the wrong thing.
  const fits = $derived(usable?.verdict?.choice === choice || (choice === 'comment' && usable?.verdict?.choice !== 'approve'));
  let body = $state(''), picks = $state<string[]>([]), busy = $state(false), error = $state(''), area = $state<HTMLTextAreaElement>();
  onMount(() => {
    body = usable && fits ? usable.draft : '';
    picks = offered.filter((f) => f.status === 'confirmed' && (choice !== 'approve' || f.weight === 'note') && f.weight !== (choice === 'approve' ? 'blocker' : 'note')).map((f) => f.id);
    area?.focus();
    area?.setSelectionRange(0, 0);
  });
  const words: Record<Choice, [string, string]> = {
    approve: ['Approve this pull request', 'Approve'], request_changes: ['Ask for changes', 'Ask for changes'], comment: ['Comment without a decision', 'Send comment'], decline: ['Decline this pull request', 'Decline and close'],
  };
  const need = $derived(choice === 'approve' || choice === 'decline' ? true : !!body.trim() || picks.length > 0);
  async function send() {
    if (busy || !need) return;
    busy = true;
    error = '';
    const remarks = offered.filter((f) => picks.includes(f.id)).map((f) => ({ path: f.path, line: f.line, end: f.end, text: `**${f.title.replace(/\.$/, '')}**\n\n${f.explain}${f.fix ? `\n\n${f.fix}` : ''}` }));
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      await invoke('reply', { repo: app.name, number: p.number, reply: { choice, body, remarks, head: p.head } });
      const number = p.number;
      // Said before closing: the choice is gone with the sheet.
      app.say({ approve: 'Approved.', request_changes: 'Your request is on GitHub.', comment: 'Your comment is on GitHub.', decline: 'Declined and closed.' }[choice]);
      close();
      app.after('pulls', number);
    } catch (e) { error = String(e); }
    busy = false;
  }
</script>

<div class="back"><div class="sheet" role="dialog" aria-label={words[choice][0]} tabindex="-1" onkeydown={(e) => { if (e.key === 'Escape') close(); if (e.key === 'Enter' && e.ctrlKey) send(); }}>
  <h2>{words[choice][0]}</h2>
  <p class="soft top">#{p.number} {p.title}, by {p.author}</p>
  {#if choice === 'approve'}
    {#if danger}<p class="hint bad">There {danger === 1 ? 'is a danger sign' : `are ${danger} danger signs`} in this change. Approve only if you looked at {danger === 1 ? 'it' : 'them'} yourself.</p>{/if}
    {#if p.checks === 'bad'}<p class="hint mid">Some checks of the build server fail.</p>{/if}
    {#if !usable}<p class="hint mid">{r?.state === 'done' ? 'The AI review is older than the newest commits.' : 'No AI has reviewed this version.'}</p>{/if}
  {/if}
  <textarea class="field" rows="8" bind:this={area} bind:value={body} placeholder={choice === 'approve' ? 'Say something nice (optional)' : choice === 'decline' ? 'Say why (optional, but kind)' : 'What should the author know?'} aria-label="Message"></textarea>
  {#if offered.length}
    <h3>Remarks on lines</h3>
    <div class="picks">
      {#each offered as f (f.id)}
        <label><input type="checkbox" checked={picks.includes(f.id)} onchange={() => (picks = picks.includes(f.id) ? picks.filter((x) => x !== f.id) : [...picks, f.id])} /><span><b>{@html inline(f.title)}</b><small>{f.path ? `${f.path}${f.line ? `:${f.line}` : ''}` : axisName[f.axis]}{f.status === 'unsure' ? ', not certain' : ''}</small></span></label>
      {/each}
    </div>
  {/if}
  {#if error}<p class="hint bad select" role="alert">{error}</p>{/if}
  <div class="acts">
    <button class="btn main" disabled={busy || !need} onclick={send}>{busy ? 'Sending' : words[choice][1]}</button><button class="btn" onclick={close}>Cancel</button>
    <span class="faint grow">Posted to GitHub as {app.account.user}{picks.length ? `, with ${many(picks.length, 'remark')}` : ''}{body.trim() && app.settings?.choices.signature ? `${picks.length ? ' and' : ', with'} a line that says AI helped` : ''}.</span>
  </div>
</div></div>

<style>
  .top { margin: 2px 0 13px; } h3 { font-size: 1em; margin: 15px 0 5px; } textarea { min-height: 120px; }
  .hint { margin-bottom: 9px; } .picks { max-height: 220px; overflow: auto; border: 1px solid var(--line); border-radius: var(--radius); }
  label { display: flex; gap: 10px; padding: 7px 12px; } label + label { border-top: 1px solid var(--line); } label:hover { background: var(--hover); } input { accent-color: var(--text); margin-top: 4px; } b { font-weight: 550; display: block; } small { color: var(--faint); font-size: 0.92em; }
  .acts { margin-top: 17px; } .acts .faint { font-size: 0.93em; flex-basis: 240px; }
</style>
