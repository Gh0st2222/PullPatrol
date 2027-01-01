<script lang="ts">
  import { board } from '../lib/board.svelte';
  import { app, type View } from '../lib/store.svelte';
  import { base } from '../lib/words';
  import Icon from './Icon.svelte';
  import Stages from './Stages.svelte';
  const busy = $derived(board.agents.filter((r) => r.work && r.s.group === 'busy').length);
  const turn = $derived(board.agents.filter((r) => r.work && (r.s.id === 'question' || r.s.id === 'ready' || r.s.id === 'failed')).length);
  const items = $derived<[View, string, string, number | undefined, string][]>([
    ['inbox', 'inbox', 'Inbox', undefined, 'I'],
    ['pulls', 'pull', 'Pull requests', app.shown.pulls === 'open' ? app.pulls?.total : undefined, '1'],
    ['issues', 'issue', 'Issues', app.shown.issues === 'open' ? app.issues?.total : undefined, '2'],
    ['agents', 'bolt', 'Agents', app.works.length || undefined, '3'],
  ]);
</script>

<nav aria-label="Main">
  <button class="repo" onclick={() => (app.sheet = 'repos')} title="{app.name}. Change the repository">
    <span class="mark" aria-hidden="true">{base(app.name).slice(0, 1).toUpperCase()}</span>
    <span class="wide names"><b class="cut">{base(app.name)}</b><small class="cut">{app.name.split('/')[0]}</small></span>
    <span class="wide faint"><Icon name="down" size={13} /></span>
  </button>
  <div class="views">
    {#each items as [id, icon, name, n, k] (id)}
      <button class="item" class:on={app.view === id} aria-current={app.view === id ? 'page' : undefined} onclick={() => app.go(id)} title="{name} ({k})">
        <Icon name={icon} /><span class="wide grow names">{name}{#if app.view !== id && board.busy(id)}<small class="cut">{board.busy(id, true)}</small>{/if}</span>
        {#if board.busy(id).includes(' being ')}<span class="dot ai pulse" title={board.busy(id)}></span>{/if}
        {#if id === 'inbox' && board.inbox.length}<span class="turn" title="{board.inbox.length} waiting for you">{board.inbox.length}</span>
        {:else if id === 'agents' && turn}<span class="turn" title="{turn} waiting for you">{turn}</span>
        {:else if id === 'agents' && busy}<span class="dot pulse" title="{busy} at work"></span>
        {:else if n !== undefined}<span class="wide n">{n}</span>{/if}
      </button>
    {/each}
  </div>
  <!-- Below the four, so that these never move and none is pushed out of a low window. -->
  <div class="sub">{#key app.view}{#if app.view !== 'inbox'}<div class="wide"><Stages view={app.view} /></div>{/if}{/key}</div>
  {#if !app.pro}
    <button class="promo" aria-label="PullPatrol Pro: see plans" title="PullPatrol Pro: DeepSeek V4.1 Flash 1214 included, from $20 a month" onclick={() => (app.sheet = 'plans')}>
      <span class="spark" aria-hidden="true"><Icon name="bolt" size={13} /></span><b class="wide">PullPatrol Pro</b>
      <small class="wide">DeepSeek V4.1 Flash 1214 included, about $110+ of AI a month, from $20.</small><span class="wide go">See plans</span>
    </button>
  {/if}
  {#if app.acct}
    {@const u = app.acct.user}
    {@const face = app.pic(u.picture)}
    <div class="me" title={[u.name, u.username && `@${u.username}`, u.email].filter(Boolean).join(' · ')}>
      <span class="face" aria-hidden="true">{#if face}<img src={face} alt="" />{:else}{(u.username || u.name || u.email || '?').trim().charAt(0).toUpperCase()}{/if}</span>
      <span class="wide who"><b class="cut">{u.username || u.name || u.email}</b>{#if u.email}<small class="cut">{u.email}</small>{/if}</span>
      <button class="icon out wide" aria-label="Sign out" title="Sign out" onclick={() => app.signOutAccount()}><Icon name="exit" size={15} /></button>
    </div>
  {:else}
    <button class="item sign" onclick={() => (app.sheet = 'plans')} title="Sign in to PullPatrol Pro"><Icon name="person" /><span class="wide">Sign in</span></button>
  {/if}
  <button class="item" onclick={() => (app.sheet = 'settings')} title="Settings (Ctrl+,)"><Icon name="gear" /><span class="wide">Settings</span></button>
</nav>

<style>
  nav { display: flex; flex-direction: column; gap: 2px; padding: 4px 9px 11px; min-height: 0; }
  .views { flex: none; display: flex; flex-direction: column; gap: 2px; } .sub { flex: 1; min-height: 0; overflow: hidden auto; margin: 0 -9px; padding: 0 9px 9px; } .sub:has(> *) { margin-top: 9px; padding-top: 4px; border-top: 1px solid var(--line); } .sub:has(> *) + .item { margin-top: 5px; }
  .repo { display: flex; align-items: center; gap: 10px; padding: 7px 8px; margin-bottom: 11px; border-radius: 9px; border: 1px solid var(--line); } .repo:hover { background: var(--hover); }
  .mark { width: 26px; height: 26px; border-radius: 6px; display: grid; place-items: center; background: var(--press); font-weight: 650; flex: none; }
  .names { flex: 1; min-width: 0; line-height: 1.25; } .names b, .names small { display: block; } .names b { font-weight: 600; } small { color: var(--faint); font-size: 0.86em; }
  .item { display: flex; align-items: center; gap: 10px; flex: none; min-height: 34px; padding: 3px 10px; border-radius: 7px; color: var(--soft); font-weight: 550; }
  .item:hover { background: var(--hover); color: var(--text); } .item.on { color: var(--text); } .item.on :global(svg) { color: var(--accent); } .item.on { background: var(--press); }
  .dot.ai { background: var(--soft); } .item .names { flex: 1; } .item small { font-weight: 400; margin-bottom: 1px; }
  .n { color: var(--faint); font-weight: 400; font-variant-numeric: tabular-nums; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--accent); flex: none; }
  .turn { min-width: 19px; height: 19px; padding: 0 5px; border-radius: 10px; background: var(--button); color: var(--button-text); font-size: 0.82em; font-weight: 650; display: grid; place-items: center; }
  /* Who is signed in: their picture, username and e-mail, with Sign out. Sits above Settings, like the way out. */
  .me { display: flex; align-items: center; gap: 9px; flex: none; min-height: 40px; margin: 4px 0 2px; padding: 4px 5px 4px 7px; border: 1px solid var(--line); border-radius: 9px; background: var(--raise); }
  .me:hover { border-color: var(--line-strong); }
  .face { width: 26px; height: 26px; flex: none; border-radius: 50%; display: grid; place-items: center; overflow: hidden; background: var(--accent-wash); color: var(--accent); font-weight: 650; font-size: 0.82em; }
  .face img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .who { flex: 1; min-width: 0; line-height: 1.25; } .who b, .who small { display: block; } .who b { font-weight: 600; } .who small { color: var(--faint); font-weight: 400; font-size: 0.84em; }
  .me .out { width: 24px; height: 24px; }
  .sign { color: var(--accent); }
  .promo { display: grid; grid-template-columns: auto 1fr; gap: 2px 9px; flex: none; margin: 6px 0 4px; padding: 9px 10px; text-align: left; border: 1px solid color-mix(in srgb, var(--brand) 38%, var(--line)); border-radius: 10px; background: linear-gradient(160deg, color-mix(in srgb, var(--brand) 11%, transparent), transparent 70%), var(--raise); }
  .promo:hover { border-color: var(--brand); } .spark { width: 22px; height: 22px; border-radius: 6px; display: grid; place-items: center; background: var(--brand); color: #fff; } .promo b { line-height: 22px; font-weight: 600; }
  .promo small { grid-column: span 2; color: var(--soft); font-size: 0.9em; line-height: 1.38; } .go { grid-column: span 2; font-weight: 550; font-size: 0.93em; color: var(--accent); } .promo:hover .go { text-decoration: underline; text-underline-offset: 3px; }
  @container shell (max-width: 77em) { .wide { display: none; } .repo, .item { justify-content: center; padding: 0; } .repo { border: 0; height: 36px; } .item { position: relative; } .item.on { background: var(--press); } .turn, .dot { position: absolute; top: 2px; right: 0; transform: scale(0.85); } .me { justify-content: center; padding: 4px; border-color: transparent; background: none; } .me .face { width: 28px; height: 28px; } .promo { grid-template-columns: auto; justify-content: center; padding: 6px 0; } .promo .wide { display: none; } }
</style>
