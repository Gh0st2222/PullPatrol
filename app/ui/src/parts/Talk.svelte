<script lang="ts">
  import { app } from '../lib/store.svelte';
  import { media } from '../lib/html';
  import type { Said } from '../lib/types';
  import { ago } from '../lib/words';
  import Prose from './Prose.svelte';
  let { said, jump }: { said: Said[]; jump?: (path: string, line: number) => void } = $props();
  const role: Record<string, string> = { OWNER: 'Owner', MEMBER: 'Member', COLLABORATOR: 'Collaborator', CONTRIBUTOR: 'Contributor', FIRST_TIME_CONTRIBUTOR: 'New here', FIRST_TIMER: 'New here' };
  const did: Record<string, [string, string]> = { approved: ['approved this', 'ok'], changes: ['asked for changes', 'bad'], dismissed: ['had a review that was dismissed', 'faint'] };
</script>

{#each said as s}
  <article>
    <header>
      {#if s.avatar}<img src={media(s.avatar)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).style.visibility = 'hidden')} />{/if}
      <b>{s.author}</b>{#if did[s.kind]}<span class={did[s.kind][1]}>{did[s.kind][0]}</span>{/if}
      {#if role[s.role]}<span class="faint">{role[s.role]}</span>{/if}
      <button class="faint when" title="Open on GitHub" onclick={() => app.link(s.url)}>{ago(s.at)}</button>
    </header>
    {#if s.path}<button class="path" onclick={() => jump?.(s.path, s.line)}>{s.path}{s.line ? `:${s.line}` : ''}</button>{/if}
    <Prose html={s.html} />
  </article>
{/each}

<style>
  article { padding: 13px 0 15px; border-top: 1px solid var(--line); max-width: 82ch; } article:first-child { border-top: 0; }
  header { display: flex; align-items: center; gap: 8px; margin-bottom: 5px; flex-wrap: wrap; } img { width: 20px; height: 20px; border-radius: 50%; } b { font-weight: 600; }
  .when:hover { color: var(--text); text-decoration: underline; } .path { display: block; margin-bottom: 5px; }
</style>
