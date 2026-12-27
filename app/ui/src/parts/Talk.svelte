<script lang="ts">
  import { app } from '../lib/store.svelte';
  import { media } from '../lib/html';
  import type { Commit, Said } from '../lib/types';
  import type { Tone } from '../lib/state';
  import { ago, many } from '../lib/words';
  import Icon from './Icon.svelte';
  import Prose from './Prose.svelte';
  import Sign from './Sign.svelte';
  /** What was said, and what was pushed in between. The newest comes first. */
  let { said, log = [], author = '', jump }: { said: Said[]; log?: Commit[]; author?: string; jump?: (path: string, line: number) => void } = $props();
  const role: Record<string, string> = { OWNER: 'Owner', MEMBER: 'Member', COLLABORATOR: 'Collaborator', CONTRIBUTOR: 'Contributor', FIRST_TIME_CONTRIBUTOR: 'New here', FIRST_TIMER: 'New here' };
  const did: Record<string, [string, Tone, string]> = { approved: ['approved this', 'good', 'check'], changes: ['asked for changes', 'bad', 'diff'], dismissed: ['had a review that was dismissed', 'calm', 'close'] };
  type Push = { at: string; commits: Commit[] };
  type Step = { s?: Said; push?: Push };
  const steps = $derived.by<Step[]>(() => {
    const out: Step[] = [], left = [...log].sort((a, b) => Date.parse(a.at) - Date.parse(b.at));
    const take = (until: number) => { const c: Commit[] = []; while (left.length && Date.parse(left[0].at) <= until) c.push(left.shift()!); if (c.length) out.push({ push: { at: c.at(-1)!.at, commits: c } }); };
    for (const s of said) { take(Date.parse(s.at)); out.push({ s }); }
    take(Infinity);
    return out.reverse();
  });
</script>

{#if steps.length > 1}<p class="faint order">Newest first</p>{/if}
{#each steps as { s, push }}
  {#if push}
    <div class="push"><Sign tone="news" icon="commit" size={26} /><div>
      <p><b>{push.commits.at(-1)!.by || author || 'Somebody'}</b> <span class="news">pushed {many(push.commits.length, 'commit')}</span> <span class="faint">{ago(push.at)}</span></p>
      <ul>{#each push.commits.slice(-5).reverse() as c (c.sha)}<li><span class="mono faint">{c.sha.slice(0, 7)}</span> <span class="select">{c.title}</span></li>{/each}</ul>
      {#if push.commits.length > 5}<p class="faint">and {push.commits.length - 5} before</p>{/if}
    </div></div>
  {:else if s}
    <article class:plain={!did[s.kind]}>
      <header>
        {#if did[s.kind]}<Sign tone={did[s.kind][1]} icon={did[s.kind][2]} size={26} />{:else if s.avatar}<img src={media(s.avatar)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).style.visibility = 'hidden')} />{:else}<i></i>{/if}
        <b>{s.author}</b>{#if did[s.kind]}<span class="did tone-{did[s.kind][1]}">{did[s.kind][0]}</span>{/if}
        {#if s.author === app.account.user}<span class="chip tone-act">You</span>{:else if author && s.author === author}<span class="chip tone-calm">Author</span>{:else if role[s.role]}<span class="faint">{role[s.role]}</span>{/if}
        <button class="faint when" title="Open on GitHub" onclick={() => app.link(s.url)}>{ago(s.at)}</button>
      </header>
      <div class="text">{#if s.path}<button class="path" onclick={() => jump?.(s.path, s.line)}><Icon name="file" size={12} /> {s.path}{s.line ? `:${s.line}` : ''}</button>{/if}<Prose html={s.html} /></div>
    </article>
  {/if}
{/each}

<style>
  .order { font-size: 0.93em; margin-bottom: 8px; }
  article, .push { max-width: 82ch; margin-bottom: 11px; } article { border: 1px solid var(--line); border-radius: 10px; padding: 10px 14px 12px; }
  header { display: flex; align-items: center; gap: 9px; flex-wrap: wrap; } img, i { width: 26px; height: 26px; border-radius: 50%; } i { background: var(--press); } b { font-weight: 600; } .did { color: var(--t); font-weight: 600; } .text { padding-left: 35px; margin-top: 4px; } .text:not(:has(*)) { display: none; }
  .when:hover { color: var(--text); text-decoration: underline; } .path { display: block; margin-bottom: 5px; } .path :global(svg) { vertical-align: -1px; }
  .push { display: flex; gap: 9px; padding: 3px 15px; } .push > div { min-width: 0; padding-top: 2px; } .news { color: var(--news); font-weight: 600; } ul { list-style: none; margin: 3px 0 0; padding: 0; } li { overflow-wrap: anywhere; color: var(--soft); }
  @container detail (max-width: 44em) { .text { padding-left: 0; } }
</style>
