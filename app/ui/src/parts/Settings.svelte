<script lang="ts">
  import { onMount } from 'svelte';
  import { app, type SettingsPage } from '../lib/store.svelte';
  import type { Choices, Settings } from '../lib/types';
  import { base, money, size } from '../lib/words';
  import Connect from './Connect.svelte';
  import FromGhost from './FromGhost.svelte';
  import Icon from './Icon.svelte';
  import Pick from './Pick.svelte';
  import Sheet from './Sheet.svelte';
  import TeamPage from './TeamPage.svelte';
  type Sum = { today: number; month: number; before: number; repos: [string, number][]; kinds: [string, number][] };
  type Saved = { team: number; same: number; again: number; tokens: number; cost: number };
  type Use = { total: number; parts: { id: string; bytes: number; items: [string, number][] }[] };
  const s = $derived(app.settings!), c = $derived(s.choices), page = $derived(app.page_of);
  onMount(() => { app.loadModels(); });
  async function set(change: Partial<Choices>) { app.take(await app.do<Settings>('choices', { choices: { ...$state.snapshot(c), ...change } })); }
  const efforts = $derived(app.models.find((m) => m.id === s.model)?.efforts ?? []);
  const sorted = $derived([...app.models].sort((a, b) => +b.featured - +a.featured || a.name.localeCompare(b.name)));
  /** The models to choose from. `none` is the way back to the one for everything. */
  const models = (value: string, none = '') => [...(none ? [{ id: '', name: none }] : []), ...(value && !app.models.some((m) => m.id === value) ? [{ id: value, name: value.split(':').pop()! }] : []), ...sorted.map((m) => ({ id: m.id, name: m.name, more: m.priced ? `$${m.price_in} in, $${m.price_out} out` : '' }))];
  type Flip = [keyof Choices, string, string];
  const work: Flip[] = [
    ['wait_checks', 'Wait for the checks of the project', 'A review starts when they pass, and not at all by itself when they fail. You can always start it at once'],
    ['self_review', "Review the agents' work", 'The three reviewers look at every fix before you do'],
    ['send_back', 'Send blockers back once', 'The agent gets one round to repair what the reviewers confirmed'],
    ['pictures', 'Show pictures to the AI', 'From descriptions, if the model can see'],
    ['signature', 'Say that an AI helped', 'Adds a small line under what you post'],
  ];
  const news: Flip[] = [
    ['notify', 'Tell me through Windows', 'When a review is finished, an agent has a question, its work is ready, or there is a new version. Only while this window is not in front'],
  ];
  const fresh: Flip[] = [['updates', 'Look for new versions by itself', 'When PullPatrol starts, and every few minutes after that. Nothing is installed without you']];
  let looking = $state(false), newest = $state(false);
  async function look() { looking = true; newest = false; newest = (await app.checkUpdate()) === null; looking = false; }
  const pages = $derived<[SettingsPage, string][]>([['ai', 'AI'], ['work', 'Reviews and agents'], ...(app.name ? [['repo', base(app.name)] as [SettingsPage, string]] : []), ['team', 'Team'], ['news', 'Notifications'], ['money', 'Costs'], ['space', 'Space'], ['look', 'Look and keys'], ['about', 'Updates']]);

  const languages = ['Deutsch', 'Español', 'Français', 'Italiano', 'Nederlands', 'Polski', 'Português', 'Türkçe', 'Українська', '日本語', '한국어', '中文'];
  let other = $state(false);
  const own = $derived(s.own[app.name] ?? { instructions: '', auto: false, since: 0 }), rights = $derived(s.allowed[app.name] ?? []);
  let rule = $state(''), was = '';
  $effect(() => { if (was !== app.name) { was = app.name; rule = own.instructions; } });
  // What was typed counts, also when the window is closed right away.
  const keepRule = () => { if (rule.trim() !== own.instructions.trim()) app.own({ instructions: rule.trim() }); };
  const close = () => { if (page === 'repo') keepRule(); app.sheet = null; };

  let sum = $state<Sum | null>(null), saved = $state<Saved | null>(null), use = $state<Use | null>(null), cleaning = $state(false), freed = $state<number | null>(null);
  $effect(() => { if (page === 'money') { app.do<Sum>('spending').then((x) => (sum = x ?? null)); app.do<Saved>('savings').then((x) => (saved = x ?? null)); } if (page === 'space') { freed = null; app.do<Use>('storage').then((x) => (use = x ?? null)); } });
  async function clean() { cleaning = true; const n = await app.do<number>('clean'); freed = n ?? null; use = (await app.do<Use>('storage')) ?? use; cleaning = false; }
  const tokens = (n: number) => (n < 1e6 ? `${Math.round(n / 1e3)},000` : `${(n / 1e6).toFixed(1)} million`);
  const dollars = (n: number) => money(n) || '$0';
  const kinds: Record<string, string> = { review: 'Reviews', issue: 'Reading issues', agent: 'Agents', question: 'Questions' };
  const parts: Record<string, [string, string]> = { repos: ['Copies of repositories', 'Old file versions are fetched only when they are needed'], work: ['Work of agents', 'Deleted when the pull request is merged or closed'], undo: ['Undo steps of agents', 'Deleted together with the work'], media: ['Pictures and videos', 'Kept for quick viewing, the oldest go first'], rest: ['Reviews, settings and the rest', ''] };
  const full = $derived(use && c.space ? Math.min(100, (use.total / (c.space * 1e9)) * 100) : 0);
</script>

{#snippet pick(value: string, change: (v: string) => void, name: string, none = '')}<Pick {value} {change} {name} items={models(value, none)} note="Prices are for a million tokens" />{/snippet}
{#snippet flips(list: Flip[])}
  {#each list as [k, name, about]}<button class="check" role="switch" aria-checked={!!c[k]} onclick={() => set({ [k]: !c[k] })}><i class="sw" class:on={c[k]}></i><span>{name}<small>{about}</small></span></button>{/each}
{/snippet}

<Sheet label="Settings" {close} width={900} plain>
  <div class="set">
    <nav aria-label="Settings"><h2>Settings</h2>{#each pages as [id, name]}<button class:on={page === id} aria-current={page === id ? 'page' : undefined} onclick={() => { if (page === 'repo') keepRule(); app.page_of = id; }}><span class="cut">{name}</span></button>{/each}</nav>
    <header><h2 class="grow cut">{page === 'repo' ? app.name : pages.find(([id]) => id === page)?.[1]}</h2><button class="icon" aria-label="Close" title="Close (Esc)" onclick={close}><Icon name="close" /></button></header>
    {#key page}<div class="now">
      {#if page === 'ai'}
        <h3>AI services</h3><FromGhost /><Connect />
        {#if s.ready}
          <h3>Models</h3>
          <div class="line"><span>For everything</span>{@render pick(s.model, (model) => app.prefer({ model }), 'Model')}</div>
          <div class="line"><span>For reviews</span>{@render pick(c.review_model, (review_model) => set({ review_model }), 'Model for reviews', 'The same')}</div>
          <div class="line"><span>For agents</span>{@render pick(c.work_model, (work_model) => set({ work_model }), 'Model for agents', 'The same')}</div>
          {#if efforts.length}<div class="line"><span>How much it thinks</span><Pick name="How much it thinks" value={s.effort} items={[...new Set([...efforts, s.effort])].filter(Boolean).map((x) => ({ id: x, name: x[0].toUpperCase() + x.slice(1) }))} change={(effort) => app.prefer({ effort })} /></div>{/if}
        {/if}
      {:else if page === 'work'}
        {@render flips(work)}
        <label><span>Reviews at the same time</span><input class="field few" type="number" min="1" max="8" value={c.reviews} onchange={(e) => set({ reviews: +e.currentTarget.value || 1 })} /></label>
        <label><span>Agents at the same time</span><input class="field few" type="number" min="1" max="8" value={c.agents} onchange={(e) => set({ agents: +e.currentTarget.value || 1 })} /></label>
        <h3>Language</h3>
        <div class="line"><span>The AI explains things in</span>
          {#if other || (c.language && !languages.includes(c.language))}<input class="field" value={c.language} placeholder="Any language" aria-label="Language" onchange={(e) => { other = false; set({ language: e.currentTarget.value.trim() }); }} />
          {:else}<Pick name="Language" value={c.language} items={[{ id: '', name: 'English' }, ...languages.map((l) => ({ id: l, name: l })), { id: '?', name: 'Another one' }]} change={(l) => { if (l === '?') other = true; else set({ language: l }); }} />{/if}</div>
        <p class="faint">For what you read here. Texts that go to GitHub stay in the language of the project.</p>
      {:else if page === 'repo'}
        <label class="tall"><span>What the AI should always keep in mind here</span><textarea class="field" rows="6" bind:value={rule} onblur={keepRule} placeholder="For example: we support Windows 10, so no newer functions. Be strict about public names."></textarea></label>
        <p class="faint">Reviewers and agents get this on top of the project's own rules. It stays on this computer.</p>
        <button class="check" role="switch" aria-checked={own.auto} onclick={() => app.own({ auto: !own.auto })}><i class="sw" class:on={own.auto}></i><span>Review new pull requests by itself<small>From now on, while PullPatrol is open. This costs what a review costs. Nothing is posted without you</small></span></button>
        {#if own.auto && !c.watch}<p class="mid">This needs regular looks at GitHub, and they are switched off under Notifications.</p>{/if}
        <h3>Commands agents may always run here</h3>
        {#each rights as r (r)}<div class="right"><code class="select">{r}</code><button class="btn small" onclick={async () => app.take(await app.do<Settings>('forbid', { repo: app.name, command: r }))}>Ask again</button></div>
        {:else}<p class="faint">None yet. When an agent asks for a command, you can allow it for good, and it appears here.</p>{/each}
      {:else if page === 'team'}<TeamPage />
      {:else if page === 'news'}
        {@render flips(news)}
        <div class="line"><span>Look at GitHub</span><Pick name="Look at GitHub" value={String(c.watch)} items={[[2, 'Every 2 minutes'], [5, 'Every 5 minutes'], [15, 'Every 15 minutes'], [60, 'Every hour'], [0, 'Only when I ask']].map(([n, name]) => ({ id: String(n), name: String(name) }))} change={(n) => set({ watch: +n })} /></div>
      {:else if page === 'money'}
        <h3>What the AI has cost</h3>
        {#if sum}
          <div class="sums"><span><small>Today</small><b>{dollars(sum.today)}</b></span><span><small>This month</small><b>{dollars(sum.month)}</b></span><span><small>Last month</small><b>{dollars(sum.before)}</b></span></div>
          {#if sum.month > 0}<div class="two">
            <table><tbody>{#each sum.kinds as [k, n]}<tr><td>{kinds[k] ?? k}</td><td>{dollars(n)}</td></tr>{/each}</tbody></table>
            <table><tbody>{#each sum.repos.slice(0, 8) as [k, n]}<tr><td class="cut">{k}</td><td>{dollars(n)}</td></tr>{/each}</tbody></table>
          </div>{/if}
          <p class="faint">Counted from the prices of the models. With a flat plan you pay less than this says, and models without a known price count as free.</p>
        {:else}<p class="faint pulse">Adding it up</p>{/if}
        {#if saved}<h3>What it didn't have to cost this month</h3>
          {#if saved.team + saved.same + saved.again}<p><b class="big">{dollars(saved.cost)}</b> <span class="soft">and about {tokens(saved.tokens)} tokens</span></p>
            <table class="less"><tbody>{#each [['Reviews of teammates used', saved.team], ['Only what was new was read', saved.again], ['Nothing had changed', saved.same]] as [k, n]}{#if n}<tr><td>{k}</td><td>{n}</td></tr>{/if}{/each}</tbody></table>
            <p class="faint">Compared with a full review of your own.</p>
          {:else}<p class="faint">Nothing yet. It counts when a teammate's review is used instead of your own, and when only new commits are read instead of everything.</p>{/if}{/if}
        <h3>Limit</h3>
        <label><span>At most per month, in dollars</span><input class="field few" type="number" min="0" step="1" value={c.limit || ''} placeholder="None" onchange={(e) => set({ limit: Math.max(0, +e.currentTarget.value || 0) })} /></label>
        <p class="faint">Nothing new starts once this is reached. What already runs is finished, so it can end a little above.</p>
      {:else if page === 'space'}
        {#if use}
          <p><b class="big">{size(use.total)}</b>{#if c.space}&nbsp;<span class="soft">of {c.space} GB</span>{/if}</p>
          {#if c.space}<div class="bar" class:over={full >= 100} role="meter" aria-label="Space used" aria-valuenow={Math.round(full)} aria-valuemin="0" aria-valuemax="100"><i style:width="{full}%"></i></div>{/if}
          {#each use.parts as p (p.id)}
            <details><summary><span class="grow">{parts[p.id]?.[0] ?? p.id}</span><span class="soft">{size(p.bytes)}</span></summary>{#if parts[p.id]?.[1]}<p class="faint">{parts[p.id][1]}</p>{/if}{#each p.items.slice(0, 10) as [n, b]}<div class="it"><span class="cut">{n}</span><span class="faint">{size(b)}</span></div>{/each}</details>
          {/each}
          <div class="acts clean"><button class="btn" disabled={cleaning} onclick={clean}>{cleaning ? 'Cleaning' : 'Clean now'}</button><span class="faint grow">{freed === null ? 'Deletes what can be fetched or built again. Work that waits for you, reviews and settings stay.' : freed > 0 ? `${size(freed)} are free again.` : 'There was nothing to clean.'}</span></div>
        {:else}<p class="faint pulse">Measuring</p>{/if}
        <label><span>Use at most, in GB</span><input class="field few" type="number" min="0" max="500" value={c.space || ''} placeholder="None" onchange={(e) => set({ space: Math.max(0, Math.round(+e.currentTarget.value || 0)) })} /></label>
        <p class="faint">Above this, the copies of repositories you haven't used for the longest time are deleted. They are fetched again when you need them.</p>
      {:else if page === 'look'}
        <h3>Look</h3>
        <div class="seg" role="radiogroup" aria-label="Theme">{#each [['system', 'Like Windows'], ['night', 'Night'], ['day', 'Day']] as [id, name]}{@const on = id === (s.theme === 'system' ? 'system' : s.theme === 'day' || s.theme === 'paper' ? 'day' : 'night')}<button role="radio" aria-checked={on} class:on onclick={() => app.prefer({ theme: id })}>{name}</button>{/each}</div>
        <label><span>Text size</span><input class="field few" type="number" min="12" max="18" value={s.text_size} onchange={(e) => app.prefer({ text_size: +e.currentTarget.value || 14 })} /></label>
        <h3>Keys</h3><div class="keys">{#each [['I', 'Inbox'], ['1 2 3', 'Pull requests, issues, agents'], ['J K', 'Next and previous'], ['R', 'Review, or look into it'], ['A', 'Approve'], ['X', 'Request changes'], ['C', 'Comment'], ['F', 'Give an issue to an agent'], ['/', 'Find'], ['?', 'What the signs mean'], ['F5', 'Reload']] as [k, what]}<span><kbd>{k}</kbd>{what}</span>{/each}</div>
      {:else}
        <p><b class="big">PullPatrol {app.version}</b>{#if app.fast}<span class="soft">, the version for processors with AVX2</span>{/if}</p>
        {#if app.update}<p>Version {app.update.version} is out.</p><div class="acts"><button class="btn main" onclick={() => (app.sheet = 'update')}>See what is new</button></div>
        {:else}<div class="acts"><button class="btn" disabled={looking} onclick={look}>{looking ? 'Asking GitHub' : 'Look for a new version'}</button>{#if newest}<span class="ok" role="status">This is the newest version.</span>{/if}</div>{/if}
        {@render flips(fresh)}
        {#if c.updates}<label class="every"><span>Minutes between two looks</span><input class="field few" type="number" min="1" max="1440" value={c.update_minutes} onchange={(e) => set({ update_minutes: e.currentTarget.value.trim() ? Math.min(1440, Math.max(1, Math.round(+e.currentTarget.value) || 1)) : 5 }).then(() => { if (e.target) (e.target as HTMLInputElement).value = String(c.update_minutes); })} /></label>{/if}
        <p class="faint foot">Built on <button class="link" onclick={() => app.link('https://github.com/Gh0st2222/ghost-harness')}>Ghost</button>. Free for noncommercial use and for your own work. <button class="link" onclick={() => app.link('https://github.com/Gh0st2222/PullPatrol')}>Source and licence</button>, <button class="link" onclick={() => app.link('https://github.com/Gh0st2222/PullPatrol/blob/main/THIRD-PARTY.txt')}>what it is made of</button></p>
      {/if}
    </div>{/key}
  </div>
</Sheet>

<style>
  .set { height: 100%; display: grid; grid-template: auto minmax(0, 1fr) / 14em minmax(0, 1fr); overflow: hidden; }
  header { display: flex; align-items: center; gap: 12px; padding: 13px 14px 9px 26px; }
  nav { grid-row: span 2; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; padding: 19px 10px; border-right: 1px solid var(--line); background: var(--side); } nav h2 { margin: 0 11px 12px; } nav button { display: flex; min-height: 33px; flex: none; align-items: center; padding: 0 11px; border-radius: 7px; color: var(--soft); font-weight: 550; } nav button:hover { background: var(--hover); color: var(--text); } nav .on { background: var(--press); color: var(--text); }
  .now { overflow: auto; padding: 6px 26px 28px; }
  h3 { font-size: 1.1em; margin-bottom: 9px; } .now > h3:not(:first-child) { margin-top: 26px; }
  label, .line { display: flex; align-items: center; gap: 14px; margin-top: 8px; } label > span, .line > span { flex: 0 0 14.3em; } .line > :global(.field) { max-width: 420px; flex: 1; } label.tall { display: grid; gap: 6px; } label > input.field:not(.few) { max-width: 380px; } .now > .acts { margin: 13px 0 15px; } .few { width: 82px; flex: none; } .check { width: 100%; margin-top: 5px; } p { margin-top: 8px; max-width: 66ch; }
  .seg { display: inline-flex; border: 1px solid var(--line-strong); border-radius: 7px; overflow: hidden; } .seg button { height: 30px; padding: 0 16px; color: var(--soft); } .seg .on { background: var(--press); color: var(--text); font-weight: 550; }
  .keys { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 6px 18px; } .keys kbd { display: inline-block; min-width: 26px; text-align: center; margin-right: 10px; } .foot { margin-top: 26px; }
  .right { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 6px 0; border-top: 1px solid var(--line); } .right code { overflow-wrap: anywhere; }
  .sums { display: flex; gap: 40px; margin-bottom: 13px; } .sums small { display: block; color: var(--faint); } .sums b, .big { font-size: 1.45em; font-weight: 600; font-variant-numeric: tabular-nums; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 0 34px; } table { border-collapse: collapse; width: 100%; table-layout: fixed; align-self: start; } td { padding: 5px 0; border-top: 1px solid var(--line); color: var(--soft); } td:last-child { text-align: right; width: 92px; font-variant-numeric: tabular-nums; }
  .less { max-width: 420px; }
  .bar { height: 7px; border-radius: 4px; background: var(--press); overflow: hidden; margin: 6px 0 13px; } .bar i { display: block; height: 100%; background: var(--soft); } .bar.over i { background: var(--mid); }
  details { border-top: 1px solid var(--line); } summary { display: flex; gap: 12px; padding: 8px 0; cursor: pointer; list-style: none; } details p { margin: 0 0 6px; } .it { display: flex; justify-content: space-between; gap: 14px; padding: 2px 0 2px 14px; } .it:last-child { padding-bottom: 9px; } .clean { padding: 13px 0 10px; border-top: 1px solid var(--line); }
  @container cover (max-width: 58em) { .set { grid-template-columns: 11em minmax(0, 1fr); } header { padding-left: 18px; } .now { padding: 6px 18px 22px; } label:not(:has(.few)), .line { flex-wrap: wrap; gap: 5px 14px; } label:not(:has(.few)) > span, .line > span { flex: 1 0 100%; } .line > :global(.field) { flex: 1 1 100%; } .two { grid-template-columns: 1fr; } }
</style>
