<script lang="ts">
  import { shots } from '../lib/html';
  import { isPicture, isVideo, blob, media } from '../lib/html';
  import { app } from '../lib/store.svelte';
  import type { Choice, DiffFile, Shot, Since } from '../lib/types';
  import { ago, look as see, many, sentName, grab } from '../lib/words';
  import { brief, problems } from '../lib/problems';
  import Ask from './Ask.svelte';
  import Compose from './Compose.svelte';
  import Files from './Files.svelte';
  import Icon from './Icon.svelte';
  import Merge from './Merge.svelte';
  import Opinion from './Opinion.svelte';
  import Prose from './Prose.svelte';
  import Say from './Say.svelte';
  import Signs from './Signs.svelte';
  import Talk from './Talk.svelte';

  type Tab = 'about' | 'files' | 'talk' | 'ask' | 'media';
  let tab = $state<Tab>('about');
  let sheet = $state<Choice | 'merge' | null>(null);
  let wish = $state(''), asking = $state(false);
  const page = $derived(app.page), p = $derived(page?.pull);
  const r = $derived(p && app.reviews[p.number]);
  const look = $derived(p ? see(r, p) : 'none');
  const advice = $derived(look === 'fresh' ? r?.verdict?.choice : undefined);
  const danger = $derived(app.wires.filter((w) => w.level === 'danger').length);
  const open = $derived(p?.state === 'open');
  const push = $derived(['ADMIN', 'MAINTAIN', 'WRITE'].includes(app.repo?.permission ?? ''));
  const sort = $derived(push || app.repo?.permission === 'TRIAGE');
  const base = $derived(app.base || (r && r.head === p?.head ? r.base : ''));
  /** The version somebody has looked at before, if there are newer commits. */
  const seen = $derived.by<{ head: string; by: string } | null>(() => {
    if (!p) return null;
    if (p.reviewed && p.reviewed !== p.head) return { head: p.reviewed, by: 'your review' };
    if (r?.state === 'done' && r.head !== p.head) return { head: r.head, by: 'the AI looked' };
    return r?.since && !r.since.lost && r.since.head !== p.head ? { head: r.since.head, by: 'the review before' } : null;
  });
  let newer = $state<{ key: string; since: Since; files: DiffFile[] } | null>(null), onlyNew = $state(false), looking = $state(false);
  const newKey = $derived(p && seen ? `${app.name}#${p.number}:${seen.head}:${p.head}` : '');
  async function showNew() {
    onlyNew = true;
    if (!seen || newer?.key === newKey) return;
    looking = true;
    const key = newKey, d = await app.since(seen.head);
    looking = false;
    if (d && key === newKey) newer = { key, ...d }; else onlyNew = false;
  }
  const marks = $derived(p ? app.remarks(app.lines(p.number)).length : 0);
  const pictures = $derived.by<Shot[]>(() => {
    if (!page) return [];
    const own = shots(page.html), talk = page.said.flatMap((s) => shots(s.html).map((x) => ({ ...x, name: x.name === 'Picture' || x.name === 'Video' ? `From ${s.author}` : x.name })));
    const files = (app.files ?? []).filter((f) => f.kind !== 'removed' && (isPicture(f.path) || isVideo(f.path))).map((f) => ({ src: blob(app.name, page.pull.head, f.path), video: isVideo(f.path), name: f.path, blob: { sha: page.pull.head, path: f.path }, before: base && f.kind !== 'added' && !isVideo(f.path) ? blob(app.name, base, f.from || f.path) : undefined }));
    return [...own, ...talk, ...files].filter((s, i, all) => all.findIndex((x) => x.src === s.src) === i);
  });
  let last = 0;
  $effect(() => { if (app.sel.pulls !== last) { last = app.sel.pulls; tab = 'about'; sheet = null; asking = false; wish = ''; onlyNew = false; } });

  function jump(path: string, line: number) { tab = 'files'; onlyNew = false; app.goto = { path, line }; }
  function review() { if (p && look !== 'running') app.review([p.number], wish.trim()); asking = false; wish = ''; }
  /** Nobody can ask themselves for changes on GitHub. The same text can go to any AI instead. */
  const found = $derived(look === 'fresh' ? problems(r).length : 0);
  const copyable = $derived(!!p?.mine && found + marks > 0);
  function copy() { if (copyable) app.copy(brief(app.name, $state.snapshot(p!), look === 'fresh' ? $state.snapshot(r) : undefined, $state.snapshot(app.remarks(app.lines(p!.number)))), `Copied, with ${many(found + marks, 'problem')}. Paste it into any AI.`); }
  const act = (c: Choice | 'merge') => { if (p && open && !((c === 'approve' || c === 'request_changes') && p.mine)) sheet = c; };
  async function again() { const n = p!.number; if ((await app.do('reopen', { repo: app.name, number: n })) !== undefined) { app.say(`#${n} is open again.`); app.after('pulls', n); } }
  function key(e: KeyboardEvent) {
    if (!p || e.ctrlKey || e.altKey || e.metaKey || app.sheet || app.gallery || document.querySelector('[role=dialog]') || /^(INPUT|TEXTAREA|SELECT|VIDEO)$/.test((e.target as HTMLElement).tagName)) return;
    const c = ({ a: 'approve', x: 'request_changes', c: 'comment' } as const)[e.key];
    if (e.key === 'r' && open) review();
    else if (c === 'request_changes' && p.mine) copy();
    else if (c) { e.preventDefault(); act(c); }
  }
</script>

<svelte:window onkeydown={key} />

{#if app.pageTrouble}
  <div class="empty"><b>This couldn't be opened</b><span class="select">{app.pageTrouble}</span></div>
{:else if !app.sel.pulls}
  <div class="empty mid-page"><b>Choose a pull request</b>The three lamps next to each one show what an AI review found: does it work, is it safe, does it fit. Dark lamps mean that nobody has looked yet.</div>
{:else if !page || !p}
  <div class="wait"><i class="pulse"></i><i class="pulse"></i><i class="pulse"></i></div>
{:else}
  <header>
    <div class="title"><h1 class="select">{p.title}</h1><button class="icon" title="Open on GitHub" aria-label="Open on GitHub" onclick={() => app.link(p.url)}><Icon name="link" /></button></div>
    <p class="by">
      <span>{#if p.avatar}<img src={media(p.avatar)} alt="" onerror={(e) => ((e.currentTarget as HTMLElement).style.display = 'none')} />{/if}<b>{p.author}</b>{p.newcomer ? ', for the first time here,' : ''} wants to change <span class="mono">{p.base}</span></span>
      <span class="faint">#{p.number}, {ago(p.created)}</span><span class="faint">{many(page.commits, 'commit')}</span>
      <span class="n"><span class="ok">+{p.added}</span> <span class="bad">−{p.removed}</span></span>
      {#if p.draft}<span class="tag">Draft</span>{/if}{#if p.state === 'merged'}<span class="tag">Merged</span>{:else if p.state === 'closed'}<span class="tag">Closed</span>{/if}
      {#if p.conflicts}<span class="tag mid">Conflicts with {p.base}</span>{/if}
      {#each page.checks.filter((c) => c.state === 'bad').slice(0, 3) as c}<button class="tag bad" title="Open the log" onclick={() => app.link(c.url)}>{c.name} fails</button>{/each}
      {#if page.checks.length && page.checks.every((c) => c.state === 'ok' || c.state === 'skip')}<span class="tag"><span class="ok">✓</span>&nbsp;Checks pass</span>{/if}
    </p>
    <div class="tabs" role="tablist">
      <button role="tab" aria-selected={tab === 'about'} class:on={tab === 'about'} onclick={() => (tab = 'about')}>Overview</button>
      <button role="tab" aria-selected={tab === 'files'} class:on={tab === 'files'} onclick={() => (tab = 'files')}>Changes<small>{p.files}</small></button>
      <button role="tab" aria-selected={tab === 'talk'} class:on={tab === 'talk'} onclick={() => (tab = 'talk')}>Conversation<small>{page.said.length || ''}</small></button>
      <button role="tab" aria-selected={tab === 'ask'} class:on={tab === 'ask'} title="Ask the AI about this change" onclick={() => (tab = 'ask')}>Ask<small>{(app.talk?.number === p.number && app.talk.turns.length) || ''}</small></button>
      {#if pictures.length}<button role="tab" aria-selected={tab === 'media'} class:on={tab === 'media'} title="Pictures and videos" onclick={() => (tab = 'media')}>Media<small>{pictures.length}</small></button>{/if}
    </div>
  </header>

  <div class="body" role="tabpanel">
    {#if tab === 'about'}
      {#each r?.sent ?? [] as s}<p class="sent soft"><Icon name="check" size={13} />{sentName[s.what] ?? s.what} {ago(s.at)}{#if s.url}, <button class="link" onclick={() => app.link(s.url)}>see it</button>{/if}</p>{/each}
      {#if danger}<Signs wires={app.wires} {jump} />{/if}
      {#if r && look !== 'none'}<Opinion {r} {look} {jump} />
      {:else}
        <div class="none">
          <span class="dark" aria-hidden="true"><i></i><i></i><i></i></span>
          <div><h2>No AI has looked at this yet</h2>
            <p class="soft">{r?.state === 'failed' ? `The last try didn't work out: ${r.error}` : r?.state === 'stopped' ? 'The last review was stopped.' : 'Three reviewers check whether it works, whether it is safe, and whether it follows this project’s rules. A fourth checks what they found.'}</p>
            {#if open}<button class="btn main" onclick={review}>Review it <kbd>R</kbd></button>{/if}</div>
        </div>
      {/if}
      {#if !danger}<Signs wires={app.wires} {jump} />{/if}
      <section><h3>What the author says</h3><Prose html={page.html} none="The author didn't write a description." /></section>
      {#if page.closes.length}<section><h3>Solves</h3>{#each page.closes as c}<button class="closes" onclick={() => { app.go('issues'); app.openIssue(c.number); }}><Icon name="issue" size={14} /><span class="faint">#{c.number}</span>{c.title}</button>{/each}</section>{/if}
    {:else if tab === 'files'}
      {#if app.diffTrouble}<div class="empty"><b>The changes couldn't be loaded</b><span class="select">{app.diffTrouble}</span></div>
      {:else if !app.files}<div class="wait"><i class="pulse"></i><i class="pulse"></i></div>
      {:else}
        {#if seen || marks}<div class="scope">
          {#if seen}<div class="seg" role="radiogroup" aria-label="Which changes"><button role="radio" aria-checked={!onlyNew} class:on={!onlyNew} onclick={() => (onlyNew = false)}>Everything</button><button role="radio" aria-checked={onlyNew} class:on={onlyNew} onclick={showNew}>New since {seen.by}</button></div>{/if}
          {#if marks}<span class="soft">{many(marks, 'remark')} of yours {marks === 1 ? 'waits' : 'wait'}. {marks === 1 ? 'It goes' : 'They go'} along with your next {p.mine ? 'comment' : 'review or comment'}.</span>{/if}
        </div>{/if}
        {#if onlyNew && (looking || newer?.key !== newKey)}<p class="faint pulse">Comparing the two versions{app.fetching[app.name] ? `, ${app.fetching[app.name]}` : ''}</p>
        {:else if onlyNew && newer && !newer.files.length}<div class="empty"><b>Nothing new in the change itself</b>There are other commits, but they change the same things in the same way.</div>
        {:else}{#key onlyNew}<Files files={onlyNew && newer ? newer.files : app.files} findings={look === 'fresh' ? r!.findings : []} wires={onlyNew ? [] : app.wires} repo={app.name} before={onlyNew && seen ? seen.head : base} after={p.head} notes={open ? app.lines(p.number) : undefined} />{/key}{/if}
      {/if}
    {:else if tab === 'talk'}
      {#if page.said.length}<Talk said={page.said} {jump} />{:else}<p class="faint">Nobody has said anything yet.</p>{/if}
      <Say number={p.number} kind="pulls" />
    {:else if tab === 'ask'}{#key p.number}<Ask {page} />{/key}
    {:else}
      <div class="shots">
        {#each pictures as s, i}
          <button onclick={() => app.look(pictures, i)}>
            {#if s.video}<!-- svelte-ignore a11y_media_has_caption --><video src={s.src} preload="metadata"></video><b aria-hidden="true"><Icon name="play" size={18} /></b>{:else}<img src={s.src} alt="" loading="lazy" />{/if}
            <span class="cut">{s.name}</span>{#if s.before}<small class="faint">Before and after</small>{/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>

  {#if open}
    <footer>
      {#if look === 'running'}<button class="btn" onclick={() => app.do('stop', { id: r!.id })}><Icon name="stop" size={13} />Stop the review</button>
      {:else if asking}
        <form onsubmit={(e) => { e.preventDefault(); review(); }}><input class="field" use:grab bind:value={wish} placeholder="What should they look at in particular?" onkeydown={(e) => e.key === 'Escape' && (asking = false)} /><button class="btn main">Review</button></form>
      {:else}
        <span class="pair"><button class="btn" class:main={look === 'none' || look === 'old'} onclick={review} title="Review (R)">{look === 'none' ? 'Review' : 'Review again'}</button><button class="btn" class:main={look === 'none' || look === 'old'} aria-label="Review with a wish" title="Tell the reviewers what matters to you" onclick={() => (asking = true)}><Icon name="pencil" size={13} /></button></span>
      {/if}
      <span class="grow brk"></span>
      {#if !asking}
        <button class="btn" class:main={advice === 'approve' && !p.mine} disabled={p.mine} title={p.mine ? "GitHub doesn't let you approve your own pull request" : 'Approve (A)'} onclick={() => act('approve')}>Approve</button>
        {#if p.mine}<button class="btn" class:main={advice === 'request_changes'} disabled={!copyable} title={copyable ? 'Copy what the review found, for any other AI (X)' : look === 'fresh' ? 'The review found no problems' : look === 'old' ? 'The review is older than the newest commits' : 'There is nothing to copy before a review'} onclick={copy}>Copy the problems</button>
        {:else}<button class="btn" class:main={advice === 'request_changes'} title="Request changes (X)" onclick={() => act('request_changes')}>Request changes</button>{/if}
        <button class="btn" class:main={advice === 'comment'} title="Comment (C)" onclick={() => act('comment')}>Comment</button>
        {#if sort || p.mine}<button class="btn" class:main={advice === 'decline'} title="Close it without merging" onclick={() => act('decline')}>{p.mine ? 'Close' : 'Decline'}</button>{/if}
        {#if push}<i class="bar"></i><button class="btn" disabled={p.draft || p.conflicts} title={p.draft ? 'It is still a draft' : p.conflicts ? 'It has conflicts' : 'Merge'} onclick={() => act('merge')}><Icon name="merge" size={14} />Merge</button>{/if}
      {/if}
    </footer>
  {:else}
    <footer><span class="grow soft">{p.state === 'merged' ? `This is part of ${p.base}.` : 'This was closed without being merged.'}</span>{#if p.state === 'closed' && (sort || p.mine)}<button class="btn" onclick={again}>Open it again</button>{/if}</footer>
  {/if}
  {#if sheet === 'merge'}<Merge {page} {r} {danger} close={() => (sheet = null)} />{:else if sheet}<Compose {page} choice={sheet} {r} {danger} close={() => (sheet = null)} />{/if}
{/if}

<style>
  .scope { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 15px; margin-bottom: 14px; } .seg { display: inline-flex; border: 1px solid var(--line-strong); border-radius: 7px; overflow: hidden; } .seg button { height: 29px; padding: 0 13px; color: var(--soft); } .seg .on { background: var(--press); color: var(--text); font-weight: 550; }
  .mid-page { margin: auto; max-width: 420px; }
  .wait { padding: 30px; } .wait i { display: block; height: 13px; border-radius: 5px; background: var(--hover); margin-bottom: 13px; width: 70%; } .wait i:first-child { height: 22px; width: 50%; }
  .none { display: flex; gap: 20px; padding: 20px; border: 1px solid var(--line); border-radius: 11px; margin-bottom: 22px; } .none h2 { font-size: 1.15em; } .none p { margin: 3px 0 13px; max-width: 62ch; }
  .dark { display: flex; flex-direction: column; gap: 5px; } .dark i { width: 17px; height: 17px; border-radius: 50%; border: 1.6px solid var(--line-strong); }
  .none kbd { color: inherit; border-color: currentColor; opacity: 0.6; }
  .sent { display: flex; align-items: center; gap: 7px; margin-bottom: 11px; }
  section { margin-bottom: 24px; } h3 { font-size: 1.08em; margin-bottom: 8px; }
  .closes { display: flex; align-items: center; gap: 8px; padding: 4px 0; } .closes:hover { text-decoration: underline; text-underline-offset: 3px; }
  .shots { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 16px; }
  .shots button { position: relative; min-width: 0; cursor: zoom-in; } .shots img, .shots video { display: block; width: 100%; height: 150px; object-fit: cover; border: 1px solid var(--line); border-radius: 8px; background: var(--raise); margin-bottom: 6px; } .shots button:hover img, .shots button:hover video { border-color: var(--soft); } .shots .cut { display: block; }
  .shots b { position: absolute; top: 55px; left: calc(50% - 20px); width: 40px; height: 40px; border-radius: 50%; display: grid; place-items: center; background: rgb(0 0 0 / 0.65); color: #fff; }
  form { display: flex; gap: 8px; flex: 1 1 100%; } .pair { display: flex; } .pair .btn:first-child { border-radius: 8px 0 0 8px; } .pair .btn + .btn { border-radius: 0 8px 8px 0; padding: 0 9px; border-left: 1px solid var(--line-strong); }
</style>
