<script lang="ts">
  import logo from './brand/logo.webp';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { app } from './lib/store.svelte';
  import AgentView from './parts/AgentView.svelte';
  import Claim from './parts/Claim.svelte';
  import Icon from './parts/Icon.svelte';
  import HandOver from './parts/HandOver.svelte';
  import Legend from './parts/Legend.svelte';
  import IssueView from './parts/IssueView.svelte';
  import List from './parts/List.svelte';
  import PullView from './parts/PullView.svelte';
  import Pops from './parts/Pops.svelte';
  import Rail from './parts/Rail.svelte';
  import Repos from './parts/Repos.svelte';
  import RunChecks from './parts/RunChecks.svelte';
  import Settings from './parts/Settings.svelte';
  import Plans from './parts/Plans.svelte';
  import Sheet from './parts/Sheet.svelte';
  import Update from './parts/Update.svelte';
  import Titlebar from './parts/Titlebar.svelte';
  import Viewer from './parts/Viewer.svelte';
  import Welcome from './parts/Welcome.svelte';

  onMount(() => { matchMedia('(prefers-color-scheme: light)').addEventListener('change', () => app.dress()); app.start().finally(() => requestAnimationFrame(() => invoke('ready'))); });

  /** The little line that tells people PullPatrol Pro exists; put away for good with its ×. */
  let promo = $state(localStorage.promo !== 'off');
  function hidePromo() { promo = false; localStorage.promo = 'off'; }

  /** The inbox shows what was chosen there with the same views. */
  const shows = $derived(app.view !== 'inbox' ? app.view : !app.need ? '' : app.need.kind === 'work' ? 'agents' : app.need.kind === 'issue' ? 'issues' : 'pulls');

  /** Where there is no room for both, the list makes way for what was chosen from it. */
  const chosen = $derived(app.view === 'inbox' ? !!app.need : !!app.sel[app.view]);

  /** Links lead to the browser, pictures into the viewer. */
  function click(e: MouseEvent) {
    const a = (e.target as HTMLElement).closest?.('a');
    if (!a) return;
    e.preventDefault();
    const to = a.getAttribute('href') ?? '';
    if (a.querySelector('img[data-url]')) return;
    const own = to.match(/^https:\/\/github\.com\/([\w.-]+\/[\w.-]+)\/(pull|issues)\/(\d+)$/);
    if (own && own[1].toLowerCase() === app.name.toLowerCase()) {
      const kind = own[2] === 'pull' ? 'pulls' : 'issues';
      app.go(kind);
      app.reveal = +own[3];
      return void (kind === 'pulls' ? app.openPull(+own[3]) : app.openIssue(+own[3]));
    }
    if (/^https?:/.test(to)) app.link(to);
  }
  function key(e: KeyboardEvent) {
    const at = e.target as HTMLElement;
    if (e.ctrlKey && e.key === ',') return void (app.sheet = 'settings');
    if (e.ctrlKey && e.key.toLowerCase() === 'r' || e.key === 'F5') { e.preventDefault(); return void (app.name && app.reload()); }
    if (e.ctrlKey || e.altKey || e.metaKey || app.sheet || app.gallery || document.querySelector('[role=dialog]') || /^(INPUT|TEXTAREA|SELECT|VIDEO)$/.test(at.tagName)) return;
    if (e.key === '1' || e.key === '2' || e.key === '3') app.go((['pulls', 'issues', 'agents'] as const)[+e.key - 1]);
    if (e.key === 'i') app.go('inbox');
    if (e.key === '?') app.sheet = 'legend';
    if (e.key === '/') { e.preventDefault(); document.querySelector<HTMLInputElement>('#find')?.focus(); }
  }
</script>

<svelte:window onclick={click} onauxclick={(e) => e.preventDefault()} onkeydown={key} oncontextmenu={(e) => { if (!(e.target as HTMLElement).closest('.select, input, textarea')) e.preventDefault(); }} />

<div class="shell">
  <Titlebar />
  {#if app.booted}
    {#if !app.ready && app.sheet !== 'settings'}
      <Welcome />
    {:else}
      <main class:chosen>
        <Rail />
        <List />
        <section class="detail" aria-label="Details">
          {#if promo && !app.pro}
            <div class="promo" aria-label="PullPatrol Pro">
              <span class="spark" aria-hidden="true"><Icon name="bolt" size={14} /></span>
              <span class="copy"><b>PullPatrol Pro</b> — DeepSeek V4.1 Flash 1214 included, about $110+ of AI a month, from $20.</span>
              <button class="btn main small" onclick={() => (app.sheet = 'plans')}>See plans</button>
              <button class="icon" aria-label="Hide this" title="Hide" onclick={hidePromo}><Icon name="close" size={12} /></button>
            </div>
          {/if}
          <button class="to-list" onclick={() => app.leave()}><Icon name="left" size={14} />Back to the list</button>
          {#if shows === 'pulls'}<PullView />{:else if shows === 'issues'}<IssueView />{:else if shows === 'agents'}<AgentView />{:else}<div class="empty" style="margin: auto; max-width: 420px"><img src={logo} width="170" height="120" alt="" style="margin-bottom: 18px" /><b>Choose something</b>The inbox collects what waits for you in all your repositories. The box at the right of a row puts it aside until something changes.</div>{/if}
        </section>
      </main>
    {/if}
  {/if}
</div>

{#if app.sheet === 'settings'}<Settings />{:else if app.sheet === 'plans'}<Plans />{:else if app.sheet === 'repos'}<Repos />{:else if app.sheet === 'claim'}<Claim />{:else if app.sheet === 'update'}<Update />{:else if app.sheet === 'checks'}<RunChecks />
{:else if app.sheet === 'legend'}<Sheet label="What the signs mean" close={() => (app.sheet = null)} width={470}><h2 style="margin-bottom: 16px">What the signs mean</h2><Legend kind={shows === 'issues' || shows === 'agents' ? shows : 'pulls'} /><div class="acts" style="margin-top: 20px"><button class="btn" onclick={() => (app.sheet = null)}>Close</button></div></Sheet>{/if}
<Pops seen={shows === 'agents' ? app.sel.agents : ''} />
{#if app.handing}<HandOver />{/if}
{#if app.gallery}<Viewer />{/if}
{#if app.closing}
  <Sheet label="Close PullPatrol" close={() => (app.closing = 0)} width={440}>
    <h2>Work is still going on</h2>
    <p class="soft" style="margin: 8px 0 18px">{app.closing === 1 ? 'A review or an agent is' : `${app.closing} reviews and agents are`} still running. If you close now, they stop. An agent's files stay, and you can let it go on later.</p>
    <div class="acts"><button class="btn main" onclick={() => (app.closing = 0)}>Keep going</button><button class="btn" onclick={() => app.do('quit')}>Stop and close</button></div>
  </Sheet>
{/if}
{#if app.toast}<div class="toast" class:bad={app.toast.bad} role="status"><span class="select">{app.toast.text}</span><button class="icon" aria-label="Dismiss" onclick={() => (app.toast = null)}>×</button></div>{/if}

<style>
  .shell { height: 100%; display: flex; flex-direction: column; background: var(--side); container: shell / inline-size; }
  main { flex: 1; min-height: 0; display: grid; grid-template: minmax(0, 1fr) / 14.6em minmax(21em, 27.4em) minmax(0, 1fr); }
  .to-list { display: none; align-items: center; gap: 6px; flex: none; height: 34px; padding: 0 14px; color: var(--soft); font-weight: 550; } .to-list:hover { color: var(--text); }
  .detail { min-width: 0; min-height: 0; background: var(--bg); border-left: 1px solid var(--line); border-top: 1px solid var(--line); display: flex; flex-direction: column; }
  .promo { display: flex; align-items: center; gap: 10px; flex: none; margin: 10px 12px 0; padding: 6px 6px 6px 9px; border: 1px solid color-mix(in srgb, var(--brand) 42%, var(--line)); border-radius: 11px; background: linear-gradient(90deg, var(--accent-wash), transparent 72%), var(--raise); }
  .promo .spark { width: 25px; height: 25px; border-radius: 7px; display: grid; place-items: center; flex: none; background: var(--brand); color: #fff; }
  .promo .copy { flex: 1; min-width: 0; color: var(--soft); font-size: 0.93em; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .promo .copy b { color: var(--text); font-weight: 600; }
  .promo .btn { height: 28px; padding: 0 11px; }
  .promo .icon { width: 26px; height: 26px; }
  .toast { position: fixed; z-index: 80; left: 50%; top: 8px; transform: translateX(-50%); max-width: min(560px, calc(100vw - 400px)); display: flex; align-items: center; gap: 10px; padding: 7px 7px 7px 15px; background: var(--float); border: 1px solid var(--line-strong); border-radius: 10px; box-shadow: var(--shadow); overflow-wrap: anywhere; }
  .toast.bad { border-color: var(--bad); color: var(--text); }
  @container shell (max-width: 77em) { main { grid-template-columns: 56px minmax(18.5em, 23em) minmax(0, 1fr); } }
  @container shell (max-width: 57em) { main { grid-template-columns: 56px minmax(0, 1fr); } main.chosen > :global(.list), main:not(.chosen) > .detail { display: none; } .to-list { display: flex; } }
</style>
