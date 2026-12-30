<script lang="ts">
  import { app } from '../lib/store.svelte';
  import type { Account } from '../lib/types';
  import logo from '../brand/logo.webp';
  import Connect from './Connect.svelte';
  import FromGhost from './FromGhost.svelte';
  import Icon from './Icon.svelte';
  import Repos from './Repos.svelte';
  let looking = $state(false), asked = $state(false);
  const tools = $derived(app.account.git && app.account.gh), signed = $derived(!!app.account.user), ai = $derived(!!app.settings?.ready);
  const at = $derived(!tools ? 0 : !signed ? 1 : !ai ? 2 : 3);
  async function look() { looking = true; const a = await app.do<Account>('account'); if (a) app.account = a; looking = false; if (a?.user && !app.acct) void app.githubAccount(); }
  // While someone signs in outside of the app, look every few seconds whether it's done.
  $effect(() => {
    if (!asked || signed) return;
    const t = setInterval(look, 4000);
    return () => clearInterval(t);
  });
</script>

<div class="page">
  <div class="in">
    <img src={logo} width="190" height="134" alt="" />
    <h1>Pull requests and issues, looked after</h1>
    <p class="soft lead">Three AI reviewers read every change and light three lamps: does it work, is it safe, does it fit. You decide, and nothing is posted without you.</p>
    <ol>
      <li class:done={at > 0} class:now={at === 0}><i>{#if at > 0}<Icon name="check" size={13} />{/if}</i><div><h2>Git and GitHub CLI</h2>
        {#if at === 0}<p class="soft">PullPatrol works through these two programs. {!app.account.git && !app.account.gh ? 'Both are' : app.account.git ? 'GitHub CLI is' : 'Git is'} missing.</p>
          <div class="acts">{#if !app.account.git}<button class="btn" onclick={() => app.link('https://git-scm.com/downloads/win')}>Get Git</button>{/if}{#if !app.account.gh}<button class="btn" onclick={() => app.link('https://cli.github.com')}>Get GitHub CLI</button>{/if}<button class="btn main" disabled={looking} onclick={look}>{looking ? 'Looking' : 'Look again'}</button></div>
          <p class="faint">After installing, PullPatrol may have to be started again to find them.</p>{/if}</div></li>
      <li class:done={at > 1} class:now={at === 1}><i>{#if at > 1}<Icon name="check" size={13} />{/if}</i><div><h2>{signed ? `Signed in as ${app.account.user}` : 'Your GitHub account'}</h2>
        {#if at === 1}<p class="soft">A terminal opens with GitHub's own sign-in. PullPatrol never sees your password or a token.</p>{#if app.account.trouble}<p class="bad select">{app.account.trouble}</p>{/if}
          <div class="acts"><button class="btn main" onclick={() => { asked = true; app.do('sign_in'); }}>Sign in</button><button class="btn" disabled={looking} onclick={look}>Look again</button></div>{/if}</div></li>
      <li class:done={at > 2} class:now={at === 2}><i>{#if at > 2}<Icon name="check" size={13} />{/if}</i><div><h2>An AI service</h2>{#if at === 2}<FromGhost /><Connect first />{/if}</div></li>
      <li class:now={at === 3}><i></i><div><h2>A repository to look after</h2>{#if at === 3}<div class="last"><Repos inline /></div>{/if}</div></li>
    </ol>
  </div>
</div>

<style>
  .page { flex: 1; overflow: auto; background: var(--bg); border-top: 1px solid var(--line); } .in { width: min(640px, 92vw); margin: 0 auto; padding: 5vh 0 60px; } img { display: block; margin: 0 0 20px -4px; } h1 { font-size: 2em; letter-spacing: -0.02em; } .lead { font-size: 1.12em; margin: 8px 0 32px; max-width: 56ch; }
  ol { list-style: none; margin: 0; padding: 0; } li { position: relative; display: flex; gap: 17px; padding-bottom: 25px; } li:not(:last-child)::before { content: ''; position: absolute; left: 11px; top: 25px; bottom: 1px; width: 1.5px; background: var(--line-strong); }
  li > i { width: 23px; height: 23px; border-radius: 50%; border: 1.6px solid var(--line-strong); flex: none; display: grid; place-items: center; } .now > i { border-color: var(--accent); background: var(--accent-wash); } .done > i { background: var(--ok); border-color: var(--ok); color: var(--bg); } li > div { flex: 1; min-width: 0; }
  .last { margin-top: 10px; } h2 { font-size: 1.12em; line-height: 23px; color: var(--faint); } .now h2, .done h2 { color: var(--text); } p { margin: 5px 0 11px; } .acts + p { margin-top: 10px; } .now > div > :global(.take) { margin-top: 10px; }
</style>
