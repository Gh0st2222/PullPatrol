<script lang="ts">
  import { grab } from '../lib/words';
  import { onMount } from 'svelte';
  import { app } from '../lib/store.svelte';
  import type { Repo } from '../lib/types';
  import Icon from './Icon.svelte';
  let { inline = false }: { inline?: boolean } = $props();
  let find = $state(''), mine = $state<{ name: string; about: string | null; private: boolean; pulls: number; issues: number }[] | null>(null), busy = $state('');
  onMount(async () => { mine = (await app.do<any[]>('my_repos')) ?? []; });
  const q = $derived(find.trim().toLowerCase());
  const here = $derived(app.repos.filter((r) => r.name.toLowerCase().includes(q)));
  const rest = $derived((mine ?? []).filter((m) => !app.repos.some((r) => r.name === m.name) && `${m.name} ${m.about ?? ''}`.toLowerCase().includes(q)));
  // Any repository on GitHub can be typed in, not only the own ones.
  const typed = $derived(/^(https?:\/\/github\.com\/)?[\w.-]+\/[\w.-]+/i.test(find.trim()) && ![...here, ...rest].some((r) => r.name.toLowerCase() === q));
  async function add(name: string) { busy = name; if (await app.add(name)) find = ''; busy = ''; }
  let leaving = $state('');
  async function remove(r: Repo) {
    leaving = '';
    const b = await app.do<{ repos: Repo[]; open: string }>('remove_repo', { name: r.name });
    if (!b) return;
    app.repos = b.repos;
    if (app.name === r.name && b.open) { app.use(b.open); app.sheet = 'repos'; } else if (!b.repos.length) { app.name = ''; app.sheet = null; }
  }
</script>

{#snippet body()}
  <input class="field" use:grab bind:value={find} placeholder="Find one, or type owner/name" spellcheck="false" aria-label="Find a repository" onkeydown={(e) => { if (e.key === 'Enter') { if (here[0] && !typed) app.use(here[0].name); else if (typed) add(find.trim()); else if (rest[0]) add(rest[0].name); } }} />
  <div class="all">
    {#if typed}<button class="row" disabled={!!busy} onclick={() => add(find.trim())}><Icon name="plus" size={14} /><span class="grow">{busy ? 'Looking for it' : `Add ${find.trim()}`}</span></button>{/if}
    {#if !inline}{#each here as r (r.name)}
      <div class="line"><button class="row" class:on={r.name === app.name} onclick={() => app.use(r.name)}><span class="grow cut"><b>{r.name}</b> <small>{r.about}</small></span></button><button class="icon" title="Take it off the list" aria-label="Take {r.name} off the list" onclick={() => (leaving = leaving === r.name ? '' : r.name)}><Icon name="close" size={13} /></button></div>
      {#if leaving === r.name}<div class="leave"><span class="soft">Take it off the list? Its copy on this computer and the AI reviews of it are deleted. Nothing changes on GitHub.</span><button class="btn small danger" onclick={() => remove(r)}>Take it off</button><button class="btn small" onclick={() => (leaving = '')}>Keep it</button></div>{/if}
    {/each}{/if}
    {#if rest.length && !inline}<h3>Yours on GitHub</h3>{/if}
    {#each rest as m (m.name)}<button class="row" disabled={!!busy} onclick={() => add(m.name)}><span class="grow cut"><b>{m.name}</b> <small>{m.about ?? ''}</small></span><small>{busy === m.name ? 'Adding' : [m.pulls && `${m.pulls} pull requests`, m.issues && `${m.issues} issues`].filter(Boolean).join(', ')}</small></button>{/each}
    {#if !mine}<p class="faint pulse" style="padding: 8px 9px">Asking GitHub for your repositories</p>{:else if !typed && !rest.length && (inline || !here.length)}<p class="faint" style="padding: 8px 9px">Nothing found. Type owner/name to add any repository.</p>{/if}
  </div>
{/snippet}

{#if inline}{@render body()}
{:else}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="back" onclick={(e) => e.target === e.currentTarget && (app.sheet = null)}><div class="sheet" role="dialog" aria-label="Repositories" tabindex="-1" style="width: 600px" onkeydown={(e) => e.key === 'Escape' && (app.sheet = null)}><h2 style="margin-bottom: 12px">Repositories</h2>{@render body()}</div></div>
{/if}

<style>
  .leave { display: flex; align-items: center; gap: 8px; padding: 6px 9px 11px; } .leave span { flex: 1; } .leave .btn { flex: none; }
  .all { max-height: min(420px, 55vh); overflow: auto; margin-top: 8px; } .line { display: flex; align-items: center; gap: 3px; } .line .row { flex: 1; min-width: 0; } b { font-weight: 550; } small { color: var(--faint); } h3 { font-size: 0.95em; color: var(--soft); margin: 13px 9px 4px; }
</style>
