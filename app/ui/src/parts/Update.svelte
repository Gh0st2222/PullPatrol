<script lang="ts">
  import { render } from '../lib/md';
  import { app } from '../lib/store.svelte';
  import { size } from '../lib/words';
  import Sheet from './Sheet.svelte';
  /** What is new, and the way to it: download, check, install, start again. */
  const u = $derived(app.update);
  let busy = $state<'' | 'get' | 'run'>(''), error = $state(''), work = $state(0);
  const close = () => { if (!busy) app.sheet = null; };
  async function go() {
    if (busy) return;
    error = '';
    const { invoke } = await import('@tauri-apps/api/core');
    try {
      if (!work && (work = await invoke<number>('running'))) return;
      busy = 'get'; app.got = 0;
      await invoke('update_get');
      busy = 'run';
      await invoke('update_run');
    } catch (e) { error = String(e); busy = ''; }
  }
</script>

<Sheet label="Update" {close} width={620}>
  {#if u}
    <h2>PullPatrol {u.version} is out</h2>
    <p class="soft top">You have {app.version}. The update is {size(u.size)}, and your reviews, agents and settings stay as they are.</p>
    <div class="md new">{@html render(u.notes || 'There is no description of what is new.')}</div>
    {#if busy}<div class="bar" role="progressbar" aria-label="Download" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(app.got * 100)}><i style:width="{busy === 'run' ? 100 : app.got * 100}%"></i></div>{/if}
    {#if work && !busy}<p class="mid note">{work === 1 ? 'A review or an agent is' : `${work} reviews and agents are`} still running and would stop. An agent can go on afterwards.</p>{/if}
    {#if error}<p class="bad note select" role="alert">{error} <button class="link" onclick={() => app.link(u.url)}>Open the download page</button></p>{/if}
    <div class="acts">
      <button class="btn main" disabled={!!busy} onclick={go}>{busy === 'get' ? `Downloading, ${Math.round(app.got * 100)}%` : busy === 'run' ? 'Installing' : work ? 'Stop them and update' : error ? 'Try again' : 'Update now'}</button>
      <button class="btn" disabled={!!busy} onclick={close}>Later</button>
      <span class="faint grow">PullPatrol closes, and comes back after a few seconds.</span>
    </div>
  {:else}<h2>There is nothing new</h2><p class="soft top">PullPatrol {app.version} is the newest version.</p><div class="acts"><button class="btn" onclick={close}>Close</button></div>{/if}
</Sheet>

<style>
  .top { margin: 3px 0 13px; } .new { max-height: 46vh; overflow: auto; padding: 13px 16px; border: 1px solid var(--line); border-radius: var(--radius); background: var(--bg); font-size: 1em; }
  .bar { height: 6px; margin-top: 14px; border-radius: 3px; background: var(--press); overflow: hidden; } .bar i { display: block; height: 100%; background: var(--brand); transition: width 0.2s; } .note { margin-top: 11px; }
</style>
