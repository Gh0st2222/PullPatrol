<script lang="ts">
  import { render } from '../lib/md';
  import { app } from '../lib/store.svelte';
  import type { PullPage } from '../lib/types';
  import type { Follow } from '../lib/follow.svelte';
  import { ago, money } from '../lib/words';
  /** Questions to the AI about this pull request. Nothing of it goes to GitHub. */
  let { page, follow }: { page: PullPage; follow: Follow } = $props();
  const p = $derived(page.pull), turns = $derived(app.talk?.number === p.number ? app.talk.turns : []);
  const busy = $derived(turns.find((t) => t.state === 'running'));
  const key = $derived(`ask:${app.name}#${p.number}`), text = $derived<string>(app.drafts[key] ?? '');
  const ideas = ['What could go wrong if I merge this?', 'Explain this as if I had never seen the code.', 'How can I try this by hand?'];
  async function ask(q: string) {
    if (!q.trim() || busy) return;
    if (!app.settings?.ready) return app.settle('ai');
    if ((await app.do('ask', { repo: app.name, number: p.number, text: q })) !== undefined) app.keep(key, null);
  }
  async function forget() { if ((await app.do('forget_talk', { repo: app.name, number: p.number })) !== undefined) app.talk = { repo: app.name, number: p.number, turns: [] }; }
</script>

<div class="talk" use:follow.content>
  {#if !turns.length}
    <p class="soft">Ask anything about this change. The AI looks into the code before it answers. Only you see this.</p>
    <div class="ideas">{#each ideas as q}<button class="btn small" onclick={() => ask(q)}>{q}</button>{/each}</div>
  {/if}
  {#each turns as t (t.id)}
    <article>
      <p class="q select">{t.ask}</p>
      {#if t.state === 'running'}<p class="faint pulse" role="status">{t.step || 'Reading the change'}{app.fetching[app.name] ? `, ${app.fetching[app.name]}` : ''}</p>
      {:else if t.state === 'done'}<div class="md">{@html render(t.answer)}</div><small class="faint">{ago(t.at)}{money(t.cost) ? `, ${money(t.cost)}` : ''}{t.head && t.head !== p.head ? ', about an older version' : ''}</small>
      {:else}<p class="bad select">{t.error || 'You stopped this answer.'}</p>{/if}
    </article>
  {/each}
  <form onsubmit={(e) => { e.preventDefault(); ask(text); }}>
    <textarea class="field" rows="2" value={text} placeholder={turns.length ? 'Ask more' : 'Your question'} aria-label="Your question" oninput={(e) => app.keep(key, e.currentTarget.value)} onkeydown={(e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); ask(text); } }}></textarea>
    <div class="acts">{#if busy}<button type="button" class="btn" onclick={() => app.do('stop', { id: busy.id })}>Stop</button>{:else}<button class="btn" disabled={!text.trim()}>Ask</button>{/if}{#if turns.length && !busy}<button type="button" class="btn quiet" onclick={forget}>Start over</button>{/if}</div>
  </form>
</div>

<style>
  .talk { max-width: 82ch; } .ideas { display: flex; flex-wrap: wrap; gap: 7px; margin: 11px 0 18px; } .ideas .btn { max-width: 100%; height: auto; min-height: 27px; padding: 3px 9px; white-space: normal; text-align: left; }
  article { padding: 0 0 18px; } .q { font-weight: 600; font-size: 1.06em; margin-bottom: 5px; white-space: pre-wrap; overflow-wrap: anywhere; } small { display: block; margin-top: 5px; }
  form { display: grid; gap: 8px; }
</style>
