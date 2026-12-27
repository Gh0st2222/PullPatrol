<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { app } from '../lib/store.svelte';
  import badge from '../brand/badge.png';
  import Icon from './Icon.svelte';
  import Name from './Name.svelte';
  const w = getCurrentWindow();
  let full = $state(false);
  $effect(() => {
    const see = async () => (full = await w.isMaximized());
    see();
    addEventListener('resize', see);
    return () => removeEventListener('resize', see);
  });
</script>

<header data-tauri-drag-region>
  <img src={badge} width="34" height="34" alt="" data-tauri-drag-region /><Name size="1.55em" />
  <div class="grow" data-tauri-drag-region></div>
  {#each Object.entries(app.fetching).slice(0, 1) as [repo, how]}<span class="soft get cut" role="status" data-tauri-drag-region>Getting {repo.split('/')[1]}: {how}</span>{/each}
  {#if app.update}<button class="btn main small new" title="See what is new, and install it" onclick={() => (app.sheet = 'update')}>Update to {app.update.version}</button>{/if}
  {#if app.account.user}<span class="faint who" data-tauri-drag-region>{app.account.user}</span>{/if}
  <div class="ctl">
    <button aria-label="Minimize" onclick={() => w.minimize()}><Icon name="min" /></button>
    <button aria-label={full ? 'Restore' : 'Maximize'} onclick={() => w.toggleMaximize()}><Icon name={full ? 'restore' : 'max'} /></button>
    <button aria-label="Close" class="x" onclick={() => w.close()}><Icon name="close" /></button>
  </div>
</header>

<style>
  header { display: flex; align-items: center; gap: 11px; height: var(--bar); padding-left: 13px; flex: none; }
  /* A ring as in the brand guide, so that the dark badge stands out on a dark bar. */
  img { border-radius: 50%; box-shadow: 0 0 0 1.5px var(--line-strong); flex: none; }
  .get { margin-right: 8px; font-variant-numeric: tabular-nums; min-width: 0; } .new { margin-right: 8px; } .who { margin-right: 8px; }
  .ctl { display: flex; align-self: stretch; }
  .ctl button { width: 44px; display: grid; place-items: center; color: var(--soft); }
  .ctl button:hover { background: var(--hover); color: var(--text); }
  .ctl .x:hover { background: #c42b1c; color: #fff; }
</style>
