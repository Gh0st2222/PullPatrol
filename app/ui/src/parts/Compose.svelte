<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { app } from '../lib/store.svelte';
  import type { Choice, Finding, PullPage, Remark, Review } from '../lib/types';
  import { inline } from '../lib/md';
  import { axisName, many } from '../lib/words';
  import Icon from './Icon.svelte';
  /** The last look before something is posted on GitHub. */
  let { page, choice, r, danger, close }: { page: PullPage; choice: Choice; r: Review | undefined; danger: number; close: () => void } = $props();
  const p = $derived(page.pull);
  const usable = $derived(r?.state === 'done' && r.head === p.head ? r : undefined);
  const offered = $derived<Finding[]>(choice === 'decline' ? [] : (usable?.findings ?? []).filter((f) => f.status === 'confirmed' || f.status === 'unsure'));
  // The draft was written for one advice. For another decision it would say the wrong thing.
  const fits = $derived(usable?.verdict?.choice === choice || (choice === 'comment' && usable?.verdict?.choice !== 'approve'));
  const words: Record<Choice, [string, string]> = {
    approve: ['Approve this pull request', 'Approve'], request_changes: ['Ask for changes', 'Ask for changes'], comment: ['Comment without a decision', 'Send comment'], decline: ['Decline this pull request', 'Decline and close'],
  };

  type Row = { id: string; title: string; place: string; unsure: boolean; on: boolean; text: string; replace: string | null; from?: Finding };
  let body = $state(''), rows = $state<Row[]>([]), editing = $state(''), busy = $state(false), error = $state(''), area = $state<HTMLTextAreaElement>(), kept = $state(false);
  /** The user's own remarks from the changes. */
  let own = $state<(Remark & { on: boolean })[]>([]);
  onMount(() => {
    const key = `${choice}:${app.name}#${p.number}`, d = app.drafts[key];
    const said = (f: Finding) => `**${f.title.replace(/\.$/, '')}**\n\n${f.explain}${f.fix ? `\n\n${f.fix}` : ''}`;
    const start = (f: Finding) => f.status === 'confirmed' && (choice !== 'approve' || f.weight === 'note') && f.weight !== (choice === 'approve' ? 'blocker' : 'note');
    // What was changed here before counts, as long as it is about the same review.
    const same = d?.review === (usable?.id ?? '') ? d : null;
    body = d?.body ?? (usable && fits ? usable.draft : '');
    rows = offered.map((f) => ({ id: f.id, title: f.title, place: f.path ? `${f.path}${f.line ? `:${f.line}` : ''}` : axisName[f.axis], unsure: f.status === 'unsure', on: same?.on?.includes(f.id) ?? start(f), text: same?.texts?.[f.id]?.text ?? said(f), replace: same?.texts?.[f.id] ? same.texts[f.id].replace : (f.replace ?? null), from: f }));
    own = choice === 'decline' ? [] : app.remarks(app.lines(p.number)).map((x) => ({ ...$state.snapshot(x), on: true }));
    kept = !!d;
    // The text has to be in the field before the cursor can stand in front of it.
    tick().then(() => { area?.focus(); area?.setSelectionRange(0, 0); });
  });
  function keep() {
    kept = true;
    app.keep(`${choice}:${app.name}#${p.number}`, { review: usable?.id ?? '', body, on: rows.filter((x) => x.on).map((x) => x.id), texts: Object.fromEntries(rows.map((x) => [x.id, { text: x.text, replace: x.replace }])) });
  }
  const count = $derived(rows.filter((x) => x.on).length + own.filter((x) => x.on).length);
  const need = $derived(choice === 'approve' || choice === 'decline' ? true : !!body.trim() || count > 0);
  async function send() {
    if (busy || !need) return;
    busy = true;
    error = '';
    const remarks = [...rows.filter((x) => x.on).map((x) => ({ path: x.from!.path, line: x.from!.line, end: x.from!.end, old: false, text: x.text, replace: x.replace })), ...own.filter((x) => x.on).map(({ on, ...x }) => $state.snapshot(x))];
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      await invoke('reply', { repo: app.name, number: p.number, reply: { choice, body, remarks, head: p.head } });
      const number = p.number;
      // The other decisions are no longer open, so their texts go too.
      for (const c of Object.keys(words)) app.keep(`${c}:${app.name}#${number}`, null);
      app.keep(app.lines(number), own.filter((x) => !x.on).map(({ on, ...x }) => $state.snapshot(x)));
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
  <textarea class="field" rows="8" bind:this={area} bind:value={body} oninput={keep} placeholder={choice === 'approve' ? 'Say something nice (optional)' : choice === 'decline' ? 'Say why (optional, but kind)' : 'What should the author know?'} aria-label="Message"></textarea>
  {#if rows.length || own.length}
    <h3>Remarks on lines</h3>
    <div class="picks">
      {#each own as x, i}
        <div class="one"><label><input type="checkbox" bind:checked={x.on} /><span><b>{x.text.split('\n')[0] || 'Other code'}</b><small>{x.path}:{x.line}, written by you{x.replace != null ? ', with suggested code' : ''}</small></span></label></div>
      {/each}
      {#each rows as x (x.id)}
        <div class="one"><label><input type="checkbox" checked={x.on} onchange={() => { x.on = !x.on; keep(); }} /><span><b>{@html inline(x.title)}</b><small>{x.place}{x.unsure ? ', not certain' : ''}{x.replace !== null ? ', with suggested code' : ''}</small></span></label>
          <button class="icon" title="Change the text" aria-label="Change the text of {x.title}" aria-expanded={editing === x.id} onclick={() => (editing = editing === x.id ? '' : x.id)}><Icon name="pencil" size={13} /></button>
          {#if editing === x.id}
            <div class="edit"><textarea class="field" rows="5" bind:value={x.text} oninput={() => { x.on = true; keep(); }} aria-label="Text of the remark"></textarea>
              {#if x.replace !== null}<small>Suggested code, for the author to take over with one click</small><textarea class="field mono" rows={Math.min(10, Math.max(2, x.replace.split('\n').length))} bind:value={x.replace} oninput={keep} spellcheck="false" aria-label="Suggested code"></textarea><button class="btn small quiet" onclick={() => { x.replace = null; keep(); }}>Without the suggestion</button>{/if}</div>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
  {#if error}<p class="hint bad select" role="alert">{error}</p>{/if}
  <div class="acts">
    <button class="btn main" disabled={busy || !need} onclick={send}>{busy ? 'Sending' : words[choice][1]}</button><button class="btn" onclick={close}>{kept ? 'Later' : 'Cancel'}</button>
    <span class="faint grow">Posted to GitHub as {app.account.user}{count ? `, with ${many(count, 'remark')}` : ''}{body.trim() && app.settings?.choices.signature ? `${count ? ' and' : ', with'} a line that says AI helped` : ''}.{kept ? ' Your text is kept until you send it.' : ''}</span>
  </div>
</div></div>

<style>
  .top { margin: 2px 0 13px; } h3 { font-size: 1em; margin: 15px 0 5px; } textarea { min-height: 120px; }
  .hint { margin-bottom: 9px; } .picks { max-height: 300px; overflow: auto; border: 1px solid var(--line); border-radius: var(--radius); }
  .one { display: flex; flex-wrap: wrap; align-items: center; padding-right: 7px; } .one + .one { border-top: 1px solid var(--line); } .one:hover { background: var(--hover); }
  label { display: flex; gap: 10px; padding: 7px 12px; flex: 1; min-width: 0; } input { accent-color: var(--brand); margin-top: 4px; } b { font-weight: 550; display: block; overflow-wrap: anywhere; } small { color: var(--faint); font-size: 0.92em; overflow-wrap: anywhere; }
  .edit { flex: 1 0 100%; display: grid; gap: 7px; justify-items: start; padding: 2px 5px 12px 36px; } .edit textarea { min-height: 60px; } .mono { white-space: pre; overflow-x: auto; }
  .acts { margin-top: 17px; } .acts .faint { font-size: 0.93em; flex-basis: 240px; }
</style>
