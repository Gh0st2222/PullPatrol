<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { app } from '../lib/store.svelte';
  import type { Busy, Team } from '../lib/types';
  import { ago } from '../lib/words';
  import Icon from './Icon.svelte';
  /** People who look after the same repositories: make a team, join one, and choose what is shared. */
  type Doors = { invites: { id: number; room: string; by: string }[]; rooms: string[] };
  type Members = { people: string[]; invited: string[]; others: string[] };
  let doors = $state<Doors | null>(null), members = $state<Record<string, Members>>({});
  let making = $state(false), name = $state('pullpatrol-team'), type = $state(''), who = $state<Record<string, string>>({}), busy = $state(''), error = $state(''), leaving = $state('');
  let picked = $state<string[]>(app.name ? [app.name] : []);
  const shares = (r: string) => app.teams.find((t) => t.repos.includes(r));
  const known = (room: string) => app.teams.some((t) => t.room.toLowerCase() === room.toLowerCase());
  const rooms = $derived((doors?.rooms ?? []).filter((r) => !known(r)));
  $effect(() => { invoke<Doors>('team_doors').then((d) => (doors = d)).catch((e) => { doors = { invites: [], rooms: [] }; error = String(e); }); });
  $effect(() => { for (const t of app.teams) if (!members[t.room]) load(t.room); });
  async function load(room: string) { const m = await invoke<Members>('team_members', { room }).catch(() => null); if (m) members[room] = m; }
  /** Everything here asks GitHub, one thing at a time, and says what went wrong next to it. */
  async function run<T>(what: string, cmd: string, args: Record<string, unknown>): Promise<boolean> {
    if (busy) return false;
    busy = what;
    error = '';
    try { await invoke<T>(cmd, args); app.teams = await invoke<Team[]>('teams'); return true; } catch (e) { error = String(e); return false; } finally { busy = ''; }
  }
  async function make() { if (await run('make', 'team_make', { name: name.trim(), repos: $state.snapshot(picked) })) making = false; }
  async function join(room: string, invite = 0) { if (await run(room, 'team_join', { room: room.trim(), invite, repos: $state.snapshot(picked).filter((r) => !shares(r)) })) { type = ''; if (doors) doors.invites = doors.invites.filter((i) => i.id !== invite); } }
  async function invite(room: string, login: string) { if (login.trim() && (await run(login, 'team_invite', { room, who: login }))) { who[room] = ''; app.say(`${login.trim()} was asked on GitHub, and finds the invitation here in their PullPatrol.`); load(room); } }
  const toggle = (t: Team, r: string) => run(r, 'team_repos', { room: t.room, repos: t.repos.includes(r) ? t.repos.filter((x) => x !== r) : [...$state.snapshot(t.repos), r] });
  const does = (b: Busy) => `${b.kind === 'review' ? 'Reviewing' : b.kind === 'issue' ? 'Reading issue' : 'Agent on'} ${b.repo}#${b.number}`;
  const doing = (t: Team, n: string) => t.people.filter((p) => p.name.toLowerCase() === n.toLowerCase()).flatMap((p) => p.busy.filter((b) => b.stage !== 'queue'));
  const seen = (t: Team, n: string) => Math.max(0, ...t.people.filter((p) => p.name.toLowerCase() === n.toLowerCase()).map((p) => p.at));
</script>

{#snippet choose()}
  <p class="soft">What to share there</p>
  {#each app.repos as r (r.name)}{@const other = shares(r.name)}<button class="check" role="switch" aria-checked={picked.includes(r.name)} disabled={!!other} onclick={() => (picked = picked.includes(r.name) ? picked.filter((x) => x !== r.name) : [...picked, r.name])}><i class="sw" class:on={picked.includes(r.name) && !other}></i><span>{r.name}{#if other}<small>Shared with {other.room}</small>{:else if !r.private}<small>Public</small>{:else}<small>Private. Everybody in the team can read its reviews</small>{/if}</span></button>{/each}
{/snippet}

<p>Look after repositories together. Everybody sees what the others are reviewing and reads their reviews, so the same version isn't paid for twice. You can also hand things over.</p>
{#if error}<p class="bad select" role="alert">{error}</p>{/if}

{#each doors?.invites ?? [] as i (i.id)}
  <div class="offer"><Icon name="person" /><span class="grow"><b>{i.by} invites you to a team</b><small>{i.room}</small></span><button class="btn main small" disabled={!!busy} onclick={() => join(i.room, i.id)}>{busy === i.room ? 'Joining' : 'Join'}</button></div>
{/each}
{#each rooms as r (r)}
  <div class="offer"><Icon name="person" /><span class="grow"><b>You can join a team</b><small>{r}</small></span><button class="btn small" disabled={!!busy} onclick={() => join(r)}>{busy === r ? 'Joining' : 'Join'}</button></div>
{/each}

{#each app.teams as t (t.room)}
  {@const m = members[t.room]}
  <h3>{t.room}</h3>
  {#if t.trouble}<p class="mid select">GitHub didn't answer the last time: {t.trouble}</p>{/if}
  <ul class="people">
    {#each m?.people ?? [t.me, ...new Set(t.people.map((p) => p.name))].filter((n, i, all) => all.indexOf(n) === i) as n (n)}
      {@const now = doing(t, n)}{@const last = seen(t, n)}
      <li><i class="dot" class:on={now.length > 0}></i><span class="grow"><b>{n === t.me ? `${n} (you)` : n}</b><small>{now.length ? now.slice(0, 3).map(does).join(', ') : n === t.me ? '' : last ? `Last seen ${ago(last)}` : "Hasn't opened this team in PullPatrol yet"}</small></span></li>
    {/each}
    {#each m?.invited ?? [] as n (n)}<li><i class="dot"></i><span class="grow"><b>{n}</b><small>Invited, hasn't answered yet</small></span></li>{/each}
    {#each m?.others ?? [] as n (n)}<li><i class="dot"></i><span class="grow"><b class="soft">{n}</b><small>Can write to a repository you share</small></span><button class="btn small" disabled={!!busy} onclick={() => invite(t.room, n)}>{busy === n ? 'Asking' : 'Invite'}</button></li>{/each}
  </ul>
  <form onsubmit={(e) => { e.preventDefault(); invite(t.room, who[t.room] ?? ''); }}><input class="field" bind:value={who[t.room]} placeholder="Invite somebody by their GitHub name" aria-label="GitHub name" spellcheck="false" /><button class="btn" disabled={!!busy || !who[t.room]?.trim()}>Invite</button></form>
  <p class="soft top">What you share there</p>
  {#each app.repos as r (r.name)}{@const other = shares(r.name)}<button class="check" role="switch" aria-checked={t.repos.includes(r.name)} disabled={!!busy} onclick={() => toggle(t, r.name)}><i class="sw" class:on={t.repos.includes(r.name)}></i><span>{r.name}{#if other && other !== t}<small>Shared with {other.room} now</small>{/if}</span></button>{/each}
  {#if leaving === t.room}<div class="acts"><span class="soft grow">Leave the team on this computer? Its repository stays on GitHub.</span><button class="btn small danger" onclick={async () => { await run('leave', 'team_leave', { room: t.room }); leaving = ''; }}>Leave</button><button class="btn small" onclick={() => (leaving = '')}>Stay</button></div>
  {:else}<div class="acts"><button class="btn small quiet" onclick={() => app.link(`https://github.com/${t.room}`)}>See it on GitHub</button><button class="btn small quiet" onclick={() => (leaving = t.room)}>Leave the team</button></div>{/if}
{/each}

{#if making}
  <h3>A new team</h3>
  <label><span>Its name</span><input class="field" bind:value={name} spellcheck="false" /></label>
  {@render choose()}
  <p class="faint">This creates the private repository {app.account.user}/{name.trim()} on GitHub. PullPatrol keeps there who reviews what, the finished reviews, and what is handed over. Nobody outside the team can read it.</p>
  <div class="acts"><button class="btn main" disabled={!!busy || !name.trim()} onclick={make}>{busy === 'make' ? 'Creating it' : 'Create the team'}</button><button class="btn" onclick={() => (making = false)}>Cancel</button></div>
{:else}
  {#if app.teams.length}<h3>Another team</h3>{:else if doors && !doors.invites.length && !rooms.length}<p class="faint">You have no invitation yet. Make a team and invite the others, or ask them to invite you.</p>{:else if !doors}<p class="faint pulse">Asking GitHub for invitations</p>{/if}
  <div class="acts"><button class="btn" class:main={!app.teams.length && !!doors && !doors.invites.length && !rooms.length} onclick={() => (making = true)}>Make a team</button>
    <form class="grow" onsubmit={(e) => { e.preventDefault(); join(type); }}><input class="field" bind:value={type} placeholder="Or join one: owner/name" aria-label="Team to join" spellcheck="false" /><button class="btn" disabled={!!busy || !type.includes('/')}>Join</button></form></div>
{/if}
<p class="faint foot">What stays with you: what a review cost, your own rules and drafts, and which model you use for agents. Whoever is in the team can write to its repository, so invite only people you trust.</p>

<style>
  p { max-width: 66ch; margin-top: 8px; } h3 { font-size: 1.1em; margin: 24px 0 7px; overflow-wrap: anywhere; } .top { margin-top: 14px; } .check { width: 100%; margin-top: 3px; } .check:disabled { opacity: 0.6; }
  .offer { display: flex; align-items: center; gap: 12px; margin-top: 13px; padding: 11px 14px; border: 1px solid var(--act); border-radius: 11px; } b { font-weight: 600; } small { display: block; color: var(--faint); overflow-wrap: anywhere; } .offer .grow, li .grow { min-width: 0; overflow-wrap: anywhere; }
  .people { list-style: none; margin: 0; padding: 0; } li { display: flex; align-items: center; gap: 12px; padding: 6px 0; border-top: 1px solid var(--line); } li:first-child { border-top: 0; } .dot { width: 9px; height: 9px; border-radius: 50%; border: 1.5px solid var(--faint); flex: none; } .dot.on { background: var(--ok); border-color: var(--ok); }
  form { display: flex; gap: 8px; } form .field { max-width: 340px; min-width: 0; } .people + form { margin-top: 8px; } .acts { margin-top: 13px; } .acts form { min-width: 15em; } label { display: flex; align-items: center; gap: 14px; } label .field { max-width: 300px; } .foot { margin-top: 24px; }
</style>
