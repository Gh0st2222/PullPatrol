<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { app } from '../lib/store.svelte';
  import Icon from './Icon.svelte';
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
  <svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true"><path d="M5.500 4v10M5.500 9h2.600c2.300 0 3.700-1.300 3.700-3.500" fill="none" stroke="var(--faint)" stroke-width="1.500" /><circle cx="5.500" cy="4" r="2.200" fill="var(--ok)" /><circle cx="5.500" cy="14" r="2.200" fill="var(--bad)" /><circle cx="12" cy="5" r="2.200" fill="var(--mid)" /></svg>
  <b data-tauri-drag-region>PullPatrol</b>
  <div class="grow" data-tauri-drag-region></div>
  {#if app.account.user}<span class="faint who" data-tauri-drag-region>{app.account.user}</span>{/if}
  <div class="ctl">
    <button aria-label="Minimize" onclick={() => w.minimize()}><Icon name="min" /></button>
    <button aria-label={full ? 'Restore' : 'Maximize'} onclick={() => w.toggleMaximize()}><Icon name={full ? 'restore' : 'max'} /></button>
    <button aria-label="Close" class="x" onclick={() => w.close()}><Icon name="close" /></button>
  </div>
</header>

<style>
  header { display: flex; align-items: center; gap: 9px; height: 38px; padding-left: 15px; flex: none; }
  b { font-weight: 650; } .who { margin-right: 8px; }
  .ctl { display: flex; align-self: stretch; }
  .ctl button { width: 44px; display: grid; place-items: center; color: var(--soft); }
  .ctl button:hover { background: var(--hover); color: var(--text); }
  .ctl .x:hover { background: #c42b1c; color: #fff; }
</style>
