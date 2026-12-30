<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy } from 'svelte';
  import { app } from '../lib/store.svelte';
  import type { Account } from '../lib/types';
  import logo from '../brand/logo.webp';
  import Connect from './Connect.svelte';
  import FromGhost from './FromGhost.svelte';
  import Icon from './Icon.svelte';
  import Repos from './Repos.svelte';
  type Started = { user_code: string; verification_uri: string; interval: number; expires_in: number };
  type Poll = { state: 'pending' | 'slow_down' | 'done' | 'denied' | 'expired' | 'failed'; message?: string };
  let looking = $state(false), asked = $state(false);
  /** A sign-in started from here: the code to type on GitHub and where. The window keeps asking GitHub by itself. */
  let device = $state<{ code: string; url: string } | null>(null);
  let starting = $state(false), problem = $state('');
  let timer: ReturnType<typeof setInterval> | null = null;
  const stop = () => {
    if (timer) {
      clearInterval(timer);
      timer = null;
    }
  };
  onDestroy(stop);
  const tools = $derived(app.account.git && app.account.gh), signed = $derived(!!app.account.user), ai = $derived(!!app.settings?.ready);
  const at = $derived(!tools ? 0 : !signed ? 1 : !ai ? 2 : 3);
  async function look() {
    looking = true;
    const a = await app.do<Account>('account');
    if (a) app.account = a;
    looking = false;
    if (a?.user) {
      stop();
      device = null;
    }
    if (a?.user && !app.acct) void app.githubAccount();
  }
  /** GitHub's own sign-in, without a terminal: the code shows here, GitHub opens in the browser, and the window asks GitHub until it is done. */
  async function signIn() {
    if (starting || device) return;
    starting = true;
    problem = '';
    asked = true;
    try {
      const d = await invoke<Started>('sign_in_start');
      device = { code: d.user_code, url: d.verification_uri };
      app.link(d.verification_uri);
      stop();
      timer = setInterval(ask, Math.max(2, Math.round(d.interval || 5)) * 1000);
    } catch (e) {
      problem = String(e);
    }
    starting = false;
  }
  /** One poll of that sign-in. On `done` the login is already stored for `gh` and git, and the page moves on by itself. */
  async function ask() {
    if (!device) return stop();
    try {
      const r = await invoke<Poll>('sign_in_poll');
      if (r.state === 'pending' || r.state === 'slow_down') return;
      stop();
      if (r.state === 'done') {
        device = null;
        await look();
        return;
      }
      device = null;
      problem = r.state === 'denied' ? 'The sign-in was cancelled on GitHub. Try again.' : r.state === 'expired' ? 'The code expired. Try again to get a new one.' : r.message || 'The sign-in did not finish. Try again.';
    } catch (e) {
      stop();
      device = null;
      problem = String(e);
    }
  }
  function cancel() {
    stop();
    device = null;
  }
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
        {#if at === 1}
          {#if device}
            <p class="soft">Type this code on GitHub in the browser that just opened. This window goes on by itself.</p>
            <div class="code mono" aria-label="Code">{device.code}</div>
            <p class="small">The page didn't open? <button class="link" onclick={() => app.link(device!.url)}>Open it again</button> · <button class="link" onclick={() => app.copy(device!.code, 'Code copied.')}>Copy the code</button></p>
            <p class="small pulse">Waiting for you to finish in the browser…</p>
            <div class="acts"><button class="btn" disabled={looking} onclick={look}>Look again</button><button class="btn quiet" onclick={cancel}>Cancel</button></div>
          {:else}
            <p class="soft">GitHub's own sign-in opens in your browser — no terminal, and PullPatrol never sees your password.</p>
            {#if problem}<p class="bad" role="status">{problem}</p>{/if}
            {#if app.account.trouble}<p class="bad select">{app.account.trouble}</p>{/if}
            <div class="acts"><button class="btn main" disabled={starting} onclick={signIn}>{starting ? 'Starting…' : 'Sign in with GitHub'}</button><button class="btn" disabled={looking} onclick={look}>Look again</button></div>
          {/if}
        {/if}</div></li>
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
  .code { display: inline-block; font-size: 1.8em; letter-spacing: 0.16em; padding: 10px 24px; margin: 4px 0 8px; border: 1px dashed var(--line-strong); border-radius: 12px; background: var(--raise); user-select: all; }
  .small { color: var(--soft); font-size: 0.93em; margin: 0 0 4px; } .link { text-decoration: underline; text-underline-offset: 3px; color: var(--soft); } .link:hover { color: var(--text); }
  .bad { color: var(--danger); }
</style>
