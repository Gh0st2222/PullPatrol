<script lang="ts">
  import { app } from '../lib/store.svelte';
  let busy = $state('');
  /** Only looks at what Ghost has connected here. It is copied when the user says so. */
  async function take(id: string, name: string) {
    busy = id;
    if (await app.do('take_from_ghost', { id })) app.say(`${name} is connected.`);
    await app.refresh();
    busy = '';
  }
</script>

{#each app.settings?.ghost ?? [] as g (g.id)}
  <div class="take"><span class="grow">You use {g.name} in Ghost.</span><button class="btn small" disabled={!!busy} onclick={() => take(g.id, g.name)}>{busy === g.id ? 'Checking' : 'Use it here too'}</button></div>
{/each}

<style>.take { display: flex; align-items: center; gap: 12px; padding: 9px 12px; border-radius: var(--radius); background: var(--raise); margin-bottom: 12px; }</style>
