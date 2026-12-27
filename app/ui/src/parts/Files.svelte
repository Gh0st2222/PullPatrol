<script lang="ts">
  import { untrack } from 'svelte';
  import { blob, isPicture, isVideo } from '../lib/html';
  import { inline, highlightLines, language } from '../lib/md';
  import { app } from '../lib/store.svelte';
  import type { DiffFile, Finding, Remark, Shot, Wire } from '../lib/types';
  import { base, many } from '../lib/words';
  import Icon from './Icon.svelte';
  import Note from './Note.svelte';
  /** All changed files. `before` and `after` are commits, for pictures in both versions. */
  let { files, findings = [], wires = [], repo, before, after, notes }: { files: DiffFile[]; findings?: Finding[]; wires?: Wire[]; repo: string; before: string; after: string; /** Where the user's own remarks are kept. Without it, none can be made. */ notes?: string } = $props();
  let shut = $state<Record<string, boolean>>({});
  let box = $state<HTMLDivElement>();
  const kinds: Record<string, string> = { added: 'New', removed: 'Removed', renamed: 'Renamed' };
  const long = (f: DiffFile) => f.added + f.removed > 700 || /(\.lock|lock\.(json|yaml)|\.min\.\w+|\.map|\.snap|go\.sum)$/.test(f.path);
  const open = (f: DiffFile) => !(shut[f.path] ?? long(f));
  const size = (f: DiffFile) => f.hunks.reduce((n, h) => n + h.lines.length + 1, 0);
  /** A large change is drawn piece by piece, so that the window never stands still. The first files are there at once. */
  let drawn = $state<Record<string, boolean>>({});
  const next = (room: number) => { for (const f of files) { if (drawn[f.path] || !open(f)) continue; drawn[f.path] = true; if ((room -= size(f)) <= 0) return true; } return false; };
  $effect.pre(() => {
    void files;
    let id = 0;
    const more = () => { if (next(400)) id = requestIdleCallback(more, { timeout: 250 }); };
    untrack(() => { if (next(700)) id = requestIdleCallback(more, { timeout: 250 }); });
    return () => cancelIdleCallback(id);
  });
  const colours = new Map<DiffFile, string[][]>();
  /** Coloured line by line, once. Each version is coloured as a whole, so that comments over several lines come out right. */
  function lines(f: DiffFile): string[][] {
    let c = colours.get(f);
    if (!c) {
      const l = language(f.path) ?? '';
      c = f.hunks.map((h) => {
        const now = highlightLines(h.lines.filter((x) => x.kind !== '-').map((x) => x.text).join('\n'), l), was = highlightLines(h.lines.filter((x) => x.kind !== '+').map((x) => x.text).join('\n'), l);
        let a = 0, b = 0;
        return h.lines.map((x) => (x.kind === '-' ? was[b++] : x.kind === '+' ? now[a++] : (b++, now[a++])) ?? '');
      });
      colours.set(f, c);
    }
    return c;
  }
  const mine = $derived(notes ? app.remarks(notes) : []);
  /** The remark being written, and which of the kept ones it replaces. */
  let pen = $state<{ r: Remark; at: number } | null>(null);
  function write(f: DiffFile, old: boolean, line: number, more: boolean) {
    const p = pen?.r;
    // Both ends have to be in the same piece of the diff, or GitHub refuses the remark.
    if (more && p && p.path === f.path && !old && !p.old && f.hunks.some((h) => [p.line, line].every((n) => h.lines.some((l) => l.kind !== '-' && l.new === n)))) pen = { at: pen!.at, r: { ...p, line: Math.min(p.line, line), end: Math.max(p.end, line) } };
    else pen = { at: -1, r: { path: f.path, line, end: line, old, text: '' } };
  }
  function keep(r: Remark) { const all = [...mine]; if (pen!.at < 0) all.push(r); else all[pen!.at] = r; app.keep(notes!, all); pen = null; }
  const drop = (i: number) => app.keep(notes!, mine.filter((_, k) => k !== i));
  const textOf = (f: DiffFile, r: Remark) => f.hunks.flatMap((h) => h.lines).filter((l) => l.kind !== '-' && l.new >= r.line && l.new <= r.end).map((l) => l.text).join('\n');
  const under = (r: Remark, path: string, l: { kind: string; old: number; new: number }) => r.path === path && (r.old ? l.kind === '-' && l.old === r.line : l.kind !== '-' && l.new === r.end);
  const within = (path: string, l: { kind: string; new: number }) => !!pen && pen.r.path === path && !pen.r.old && l.kind !== '-' && l.new >= pen.r.line && l.new <= pen.r.end;

  const on = (path: string, line: number) => findings.filter((f) => f.path === path && f.status !== 'dropped' && (f.end || f.line) === line);
  const signs = (path: string, line: number) => wires.filter((w) => w.path === path && w.line === line && w.level !== 'info');
  const shows = (f: DiffFile, line: number) => f.hunks.some((h) => h.lines.some((l) => l.kind !== '-' && l.new === line));
  /** What is about a file but not about a line that is shown. */
  const loose = (f: DiffFile) => findings.filter((x) => x.path === f.path && x.status !== 'dropped' && !shows(f, x.end || x.line));
  const shot = (f: DiffFile): Shot => ({ src: blob(repo, f.kind === 'removed' ? before : after, f.path), video: isVideo(f.path), name: f.path, blob: { sha: f.kind === 'removed' ? before : after, path: f.path }, before: before && f.kind !== 'added' && f.kind !== 'removed' && !isVideo(f.path) ? blob(repo, before, f.from || f.path) : undefined });
  const pictures = $derived(files.filter((f) => f.binary && (isPicture(f.path) || isVideo(f.path))).map(shot));

  $effect(() => {
    const g = app.goto;
    if (!g || !box) return;
    shut[g.path] = false;
    drawn[g.path] = true;
    requestAnimationFrame(() => {
      const f = box?.querySelector(`[data-path="${CSS.escape(g.path)}"]`), l = g.line ? f?.querySelector(`[data-line="${g.line}"]`) : null;
      (l ?? f)?.scrollIntoView({ block: l ? 'center' : 'start' });
      l?.classList.add('here');
      setTimeout(() => l?.classList.remove('here'), 2400);
      app.goto = null;
    });
  });
</script>

<div class="files" bind:this={box}>
  {#if files.length > 1}
    <details class="index"><summary>{many(files.length, 'file')}</summary>
      {#each files as f (f.path)}<button class="path" onclick={() => (app.goto = { path: f.path, line: 0 })}><span class="grow">{f.path}</span><span class="ok">+{f.added}</span><span class="bad">−{f.removed}</span></button>{/each}
    </details>
  {/if}
  {#each files as f (f.path)}
    {@const media = isPicture(f.path) || isVideo(f.path)}
    <article data-path={f.path}>
      <header>
        <button class="fold" aria-expanded={open(f)} onclick={() => { shut[f.path] = open(f); drawn[f.path] = true; }}><Icon name={open(f) ? 'down' : 'right'} size={13} /><span class="mono name">{f.from && f.from !== f.path ? `${f.from} → ` : ''}{f.path}</span></button>
        {#if kinds[f.kind]}<span class="tag">{kinds[f.kind]}</span>{/if}
        {#if !f.binary}<span class="ok n">+{f.added}</span><span class="bad n">−{f.removed}</span>{/if}
      </header>
      {#if open(f)}
        {#each loose(f) as x}<div class="mark"><b>{@html inline(x.title)}.</b> {@html inline(x.explain)}</div>{/each}
        {#if media && (f.binary || f.path.endsWith('.svg'))}
          {@const s = shot(f)}
          <div class="media">
            {#if s.video}<!-- svelte-ignore a11y_media_has_caption --><video src={s.src} controls preload="metadata"></video>
            {:else}
              {#if s.before}<figure><button aria-label="Compare both versions of {base(f.path)}" onclick={() => app.look(pictures.length ? pictures : [s], pictures.findIndex((p) => p.name === f.path))}><img src={s.before} alt="Before" loading="lazy" /></button><figcaption>Before</figcaption></figure>{/if}
              <figure><button aria-label="Look at {base(f.path)}" onclick={() => app.look(pictures.length ? pictures : [s], pictures.findIndex((p) => p.name === f.path))}><img src={s.src} alt="After" loading="lazy" /></button><figcaption>{f.kind === 'removed' ? 'Removed' : s.before ? 'After' : 'New'}</figcaption></figure>
            {/if}
          </div>
        {/if}
        {#if f.binary && !media}<p class="faint quiet">This file isn't text, so there is nothing to show.</p>
        {:else if !f.hunks.length && !f.binary}<p class="faint quiet">{f.kind === 'renamed' ? 'Only the name changed.' : f.mode ? 'Only the rights of the file changed.' : 'The file is empty.'}</p>{/if}
        {#if f.hunks.length && !drawn[f.path]}<div class="code" style:height="{size(f) * 1.6}em"></div>
        {:else if f.hunks.length}
          {@const c = lines(f)}
          <div class="code select">
            {#each f.hunks as h, i}
              {#if i || h.lines[0]?.new > 1}<div class="gap">{h.around || '⋯'}</div>{/if}
              {#each h.lines as l, k}
                <div class="l {l.kind === '+' ? 'add' : l.kind === '-' ? 'del' : ''}" class:picked={within(f.path, l)} data-line={l.kind === '-' ? undefined : l.new}>{#if notes}<button class="plus" tabindex="-1" aria-label="Write a remark on line {l.kind === '-' ? l.old : l.new}" title="Write a remark" onclick={(e) => write(f, l.kind === '-', l.kind === '-' ? l.old : l.new, e.shiftKey)}>+</button>{/if}<i>{l.kind === '+' ? '' : l.old || ''}</i><i>{l.kind === '-' ? '' : l.new || ''}</i><u aria-hidden="true">{l.kind === ' ' ? '' : l.kind === '-' ? '−' : l.kind}</u><code>{@html c[i][k] || ' '}</code></div>
                {#if l.kind !== '-'}
                  {#each signs(f.path, l.new) as w}<div class="mark {w.level}"><b>{w.title}.</b> {w.explain}</div>{/each}
                  {#each on(f.path, l.new) as x}<div class="mark {x.weight}"><b>{@html inline(x.title)}.</b> {@html inline(x.explain + (x.fix ? ` ${x.fix}` : ''))}{#if x.replace !== null}<pre class="select">{x.replace}</pre>{/if}</div>{/each}
                {/if}
                {#each mine as r, i}{#if under(r, f.path, l) && pen?.at !== i}<div class="mark own"><small>Your remark{r.end > r.line ? `, lines ${r.line} to ${r.end}` : ''}. Not sent yet</small>{#if r.text}<p>{r.text}</p>{/if}{#if r.replace != null}<pre class="select">{r.replace}</pre>{/if}<span class="acts"><button class="link" onclick={() => (pen = { at: i, r: $state.snapshot(r) })}>Change</button><button class="link" onclick={() => drop(i)}>Remove</button></span></div>{/if}{/each}
                {#if pen && under(pen.r, f.path, l)}<div class="mark own">{#key `${pen.at}:${pen.r.path}`}<Note r={pen.r} own={textOf(f, pen.r)} save={keep} close={() => (pen = null)} />{/key}</div>{/if}
              {/each}
            {/each}
          </div>
        {/if}
      {/if}
    </article>
  {/each}
</div>

<style>
  .index { margin-bottom: 14px; } summary { color: var(--soft); cursor: pointer; font-weight: 550; } .index button { display: flex; gap: 10px; width: 100%; padding: 2px 0 2px 15px; }
  article { border: 1px solid var(--line); border-radius: 9px; margin-bottom: 14px; overflow: clip; scroll-margin-top: 10px; content-visibility: auto; contain-intrinsic-size: auto 260px; }
  header { display: flex; align-items: center; gap: 11px; min-height: 38px; padding: 0 13px 0 5px; background: var(--raise); position: sticky; top: calc(-1 * var(--pad, 20px)); z-index: 1; }
  .fold { display: flex; align-items: center; gap: 7px; flex: 1; min-width: 0; padding: 7px; } .fold:hover .name { text-decoration: underline; text-underline-offset: 3px; } .name { overflow-wrap: anywhere; } .n { font: 0.86em var(--mono); }
  .code { font: 0.86em/1.58 var(--mono); padding: 5px 0; overflow-x: auto; }
  .l { display: flex; min-width: max-content; } .l i { width: 46px; flex: none; text-align: right; padding-right: 9px; color: var(--faint); font-style: normal; user-select: none; opacity: 0.8; } .l u { width: 17px; flex: none; text-align: center; text-decoration: none; color: var(--faint); user-select: none; }
  code { font: inherit; white-space: pre; tab-size: 4; padding-right: 20px; } .add { background: var(--add-wash); } .del { background: var(--del-wash); } .add u { color: var(--add); } .del u { color: var(--del); }
  .l { position: relative; } .plus { position: absolute; left: 3px; top: 1px; width: 18px; height: 18px; border-radius: 5px; display: none; place-items: center; background: var(--button); color: var(--button-text); font: 600 14px/1 var(--sans); z-index: 1; } .l:hover .plus { display: grid; } .l.picked { box-shadow: inset 3px 0 0 var(--text); }
  .mark.own { background: var(--float); border-color: var(--soft); width: min(660px, 90%); } .own small { color: var(--faint); font-size: 0.93em; } .own p { white-space: pre-wrap; } .own .acts { margin-top: 4px; gap: 14px; color: var(--soft); } .mark pre { margin: 7px 0 2px; padding: 7px 10px; border-radius: 6px; background: var(--side); font: 0.88em/1.5 var(--mono); overflow-x: auto; }
  .l:global(.here) { outline: 1.5px solid var(--text); outline-offset: -1px; }
  .gap { color: var(--faint); padding: 4px 13px 4px 109px; margin: 4px 0; background: var(--side); }
  .mark { position: sticky; left: 0; margin: 5px 12px 7px 109px; max-width: 660px; padding: 8px 12px; border-radius: 7px; background: var(--raise); border: 1px solid var(--line-strong); font: 400 var(--fs) / 1.5 var(--sans); white-space: normal; overflow-wrap: anywhere; }
  .mark.blocker, .mark.danger { background: var(--bad-wash); border-color: var(--bad); } .mark.warning, .mark.caution { background: var(--mid-wash); border-color: var(--mid); }
  .quiet { padding: 11px 15px; } article > .mark { position: static; margin: 11px 13px 4px; }
  .media { display: flex; gap: 14px; padding: 14px; flex-wrap: wrap; } figure { margin: 0; flex: 1 1 220px; min-width: 0; max-width: 560px; } figure button { display: block; width: 100%; cursor: zoom-in; } figcaption { color: var(--faint); margin-top: 5px; font-size: 0.93em; }
  img { display: block; max-width: 100%; max-height: 380px; border: 1px solid var(--line); border-radius: 6px; background: repeating-conic-gradient(var(--raise) 0 25%, var(--bg) 0 50%) 0 0 / 18px 18px; } video { max-width: 100%; max-height: 440px; border-radius: 6px; background: #000; }
</style>
