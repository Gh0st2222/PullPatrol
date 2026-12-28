<script lang="ts">
  import { app } from '../lib/store.svelte';
  import type { Idle } from '../lib/types';
  import { many } from '../lib/words';
  import Icon from './Icon.svelte';
  import Sheet from './Sheet.svelte';
  /** Starts the checks of all pull requests where they haven't run, or of one. */
  const only = app.only, close = () => (app.sheet = null);
  // It stays as it was opened, so that nothing moves while the checks start.
  let all = $state<Idle[]>([]), asked = $state(false), off = $state<number[]>([]), on = $state<number[]>([]);
  const how = (i: Idle) => (i.held.length ? (i.ci.length || i.unseen ? 'look' : 'held') : i.conflicts ? 'stuck' : 'again');
  const kinds = [
    ['held', 'Held back by GitHub', 'They come from outside, so somebody with write access has to start them.'],
    ['look', 'Changes the checks themselves', 'Look at these files first. They decide what runs on the build servers.'],
    ['again', 'Never started', 'GitHub has no run for these. PullPatrol closes them and opens them again, which starts the checks. Everybody can see that on GitHub.'],
    ['stuck', "Can't start yet", 'They have conflicts, and GitHub starts nothing until those are solved.'],
  ] as const;
  const groups = $derived(kinds.map(([id, name, about]) => ({ id, name, about, list: all.filter((i) => how(i) === id) })).filter((g) => g.list.length));
  // One that was asked for alone is meant, whatever it takes. Of all together, only the harmless ones are chosen from the start.
  const chosen = (i: Idle) => how(i) !== 'stuck' && !app.begun[i.number] && (on.includes(i.number) || (!off.includes(i.number) && (!!only || how(i) === 'held')));
  const go = $derived(all.filter(chosen)), busy = $derived(all.some((i) => app.begun[i.number]?.how === 'run')), did = $derived(all.filter((i) => app.begun[i.number]?.how === 'ok').length);
  function flip(i: Idle) { const was = chosen(i); on = on.filter((n) => n !== i.number); off = off.filter((n) => n !== i.number); if (was) off.push(i.number); else on.push(i.number); }
  app.askIdle().then(() => { all = $state.snapshot(app.idle).filter((i) => !only || i.number === only); asked = true; });
  function start() { if (go.length && !busy) app.startChecks($state.snapshot(go)); }
</script>

<Sheet label="Run the checks" {close} send={start} width={620}>
  <h2>Run the checks</h2>
  {#if !asked}<p class="soft pulse" style="margin: 10px 0 4px">Asking GitHub why they haven't run</p>
  {:else if app.idleTrouble}<p class="bad select" role="alert" style="margin: 10px 0 14px">GitHub didn't answer: {app.idleTrouble}</p>
  {:else if !all.length}<p class="soft" style="margin: 10px 0 14px">{only ? 'Its checks have started, or the project has none.' : 'No pull request waits for its checks.'}</p>
  {:else}
    <p class="soft" style="margin: 3px 0 4px">Starting them runs the code of these pull requests on the project's build servers.</p>
    <div class="all">
      {#each groups as g (g.id)}
        <section aria-label={g.name}>
          <h3>{g.name} <span class="faint">{g.list.length}</span></h3><p class="soft">{g.about}</p>
          {#each g.list as i (i.number)}{@const b = app.begun[i.number]}
            <div class="one">
              {#if b}<span class="state tone-{b.how === 'ok' ? 'good' : b.how === 'bad' ? 'bad' : 'calm'}" class:pulse={b.how === 'run'}><Icon name={b.how === 'ok' ? 'check' : b.how === 'bad' ? 'close' : 'clock'} size={14} /></span>
              {:else}<input type="checkbox" id="c{i.number}" checked={chosen(i)} disabled={g.id === 'stuck' || busy} onchange={() => flip(i)} />{/if}
              <label for="c{i.number}"><span class="name">{i.title}</span><span class="sub">#{i.number} {i.author}{i.held.length ? `, ${i.held.join(', ')}` : ''}</span>
                {#if i.ci.length}<span class="sub wait">Changes {i.ci.join(', ')}</span>{:else if i.unseen}<span class="sub wait">Changes so many files that PullPatrol hasn't seen all of them</span>{/if}
                {#if b}<span class="sub select" class:bad={b.how === 'bad'}>{b.how === 'ok' ? 'Started' : b.how === 'bad' ? b.why : 'Starting'}</span>{/if}</label>
              <button class="link" onclick={() => { app.sheet = null; app.go('pulls'); app.reveal = i.number; app.openPull(i.number); }}>Show</button>
            </div>
          {/each}
        </section>
      {/each}
    </div>
  {/if}
  <div class="acts" style="margin-top: 15px">
    {#if go.length || busy}<button class="btn main" disabled={busy || !go.length} onclick={start}>{busy ? 'Starting' : go.length === 1 ? 'Run its checks' : `Run the checks of ${go.length}`}</button>{/if}
    <button class="btn" onclick={close}>{did && !go.length ? 'Done' : 'Close'}</button>
    {#if did}<span class="soft">{many(did, 'pull request')} started</span>{/if}
  </div>
</Sheet>

<style>
  .all { max-height: min(56vh, 520px); overflow: auto; margin: 0 -8px; padding: 0 8px; } section { padding-top: 15px; } h3 { font: 650 1em var(--sans); letter-spacing: 0; } section > p { margin: 1px 0 6px; font-size: 0.95em; }
  .one { display: flex; align-items: flex-start; gap: 11px; padding: 7px 8px; margin: 0 -8px; border-radius: 8px; } .one:hover { background: var(--hover); } .one input { margin: 3px 0 0; flex: none; width: 15px; height: 15px; accent-color: var(--button); } .state { flex: none; width: 15px; margin-top: 3px; color: var(--t); } label { flex: 1; min-width: 0; } .name { display: block; font-weight: 600; overflow-wrap: anywhere; } .sub { display: block; color: var(--soft); font-size: 0.93em; overflow-wrap: anywhere; } .sub.wait { color: var(--mid); } .sub.bad { color: var(--bad); }
</style>
