<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { app } from '../lib/store.svelte';
  import { grab } from '../lib/words';
  import Sheet from './Sheet.svelte';
  /** Passes a pull request or an issue on to a teammate. */
  const h = app.handing!, team = app.team!;
  let people = $state<string[]>([...new Set(team.people.map((p) => p.name))].filter((n) => n !== team.me)), to = $state(''), text = $state(''), busy = $state(false), error = $state(''), asked = $state(false);
  const close = () => (app.handing = null);
  onMount(async () => {
    const m = await invoke<{ people: string[] }>('team_members', { room: team.room }).catch(() => null);
    if (m) people = m.people.filter((n) => n.toLowerCase() !== team.me.toLowerCase());
    if (people.length === 1) to = people[0];
    asked = true;
  });
  async function go() {
    if (busy || !to) return;
    busy = true;
    error = '';
    try { await invoke('hand_over', { repo: app.name, number: h.number, kind: h.kind, title: h.title, to, text }); app.say(`#${h.number} is with ${to} now.`); close(); } catch (e) { error = String(e); }
    busy = false;
  }
</script>

<Sheet label="Hand over" {close} send={go} width={500} away={!text.trim()}>
  <h2>Hand this to a teammate</h2>
  <p class="soft" style="margin: 2px 0 13px">#{h.number} {h.title}</p>
  <div class="who" role="radiogroup" aria-label="To whom">{#each people as n}<button role="radio" aria-checked={to === n} class:on={to === n} onclick={() => (to = n)}>{n}</button>{/each}</div>
  {#if !people.length}<p class="faint" class:pulse={!asked}>{asked ? 'Nobody else is in this team yet. Invite somebody in the settings, under Team.' : 'Asking who is in the team'}</p>{/if}
  <textarea class="field" rows="3" use:grab bind:value={text} placeholder="What should they do or know? (optional)" aria-label="Message"></textarea>
  {#if error}<p class="bad select" role="alert">{error}</p>{/if}
  <div class="acts" style="margin-top: 14px"><button class="btn main" disabled={busy || !to} onclick={go}>{busy ? 'Sending' : to ? `Hand it to ${to}` : 'Hand it over'}</button><button class="btn" onclick={close}>Cancel</button></div>
  <p class="faint" style="margin-top: 11px">It moves from your inbox to theirs until they are done with it. Nothing appears on GitHub.</p>
</Sheet>

<style>
  .who { display: flex; flex-wrap: wrap; gap: 7px; margin-bottom: 11px; } .who button { min-height: 32px; padding: 3px 13px; border: 1px solid var(--line-strong); border-radius: var(--radius); color: var(--soft); overflow-wrap: anywhere; } .who button:hover { background: var(--hover); } .who .on { background: var(--accent-wash); color: var(--text); border-color: var(--accent); }
</style>
