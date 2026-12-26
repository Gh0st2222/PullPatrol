<script lang="ts">
  import { blob, isPicture, isVideo } from '../lib/html';
  import { inline, highlightLines, language } from '../lib/md';
  import { app } from '../lib/store.svelte';
  import type { DiffFile, Finding, Shot, Wire } from '../lib/types';
  import { base, many } from '../lib/words';
  import Icon from './Icon.svelte';
  /** All changed files. `before` and `after` are commits, for pictures in both versions. */
  let { files, findings = [], wires = [], repo, before, after }: { files: DiffFile[]; findings?: Finding[]; wires?: Wire[]; repo: string; before: string; after: string } = $props();
  let shut = $state<Record<string, boolean>>({});
  let box = $state<HTMLDivElement>();
  const kinds: Record<string, string> = { added: 'New', removed: 'Removed', renamed: 'Renamed' };
  const long = (f: DiffFile) => f.added + f.removed > 700 || /(\.lock|lock\.(json|yaml)|\.min\.\w+|\.map|\.snap|go\.sum)$/.test(f.path);
  const open = (f: DiffFile) => !(shut[f.path] ?? long(f));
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
        <button class="fold" aria-expanded={open(f)} onclick={() => (shut[f.path] = open(f))}><Icon name={open(f) ? 'down' : 'right'} size={13} /><span class="mono name">{f.from && f.from !== f.path ? `${f.from} → ` : ''}{f.path}</span></button>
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
        {#if f.hunks.length}
          {@const c = lines(f)}
          <div class="code select">
            {#each f.hunks as h, i}
              {#if i || h.lines[0]?.new > 1}<div class="gap">{h.around || '⋯'}</div>{/if}
              {#each h.lines as l, k}
                <div class="l {l.kind === '+' ? 'add' : l.kind === '-' ? 'del' : ''}" data-line={l.kind === '-' ? undefined : l.new}><i>{l.kind === '+' ? '' : l.old || ''}</i><i>{l.kind === '-' ? '' : l.new || ''}</i><u aria-hidden="true">{l.kind === ' ' ? '' : l.kind === '-' ? '−' : l.kind}</u><code>{@html c[i][k] || ' '}</code></div>
                {#if l.kind !== '-'}
                  {#each signs(f.path, l.new) as w}<div class="mark {w.level}"><b>{w.title}.</b> {w.explain}</div>{/each}
                  {#each on(f.path, l.new) as x}<div class="mark {x.weight}"><b>{@html inline(x.title)}.</b> {@html inline(x.explain + (x.fix ? ` ${x.fix}` : ''))}</div>{/each}
                {/if}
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
  header { display: flex; align-items: center; gap: 11px; min-height: 38px; padding: 0 13px 0 5px; background: var(--raise); position: sticky; top: 0; z-index: 1; }
  .fold { display: flex; align-items: center; gap: 7px; flex: 1; min-width: 0; padding: 7px; } .fold:hover .name { text-decoration: underline; text-underline-offset: 3px; } .name { overflow-wrap: anywhere; } .n { font: 0.86em var(--mono); }
  .code { font: 0.86em/1.58 var(--mono); padding: 5px 0; overflow-x: auto; }
  .l { display: flex; min-width: max-content; } .l i { width: 46px; flex: none; text-align: right; padding-right: 9px; color: var(--faint); font-style: normal; user-select: none; opacity: 0.8; } .l u { width: 17px; flex: none; text-align: center; text-decoration: none; color: var(--faint); user-select: none; }
  code { font: inherit; white-space: pre; tab-size: 4; padding-right: 20px; } .add { background: var(--add-wash); } .del { background: var(--del-wash); } .add u { color: var(--add); } .del u { color: var(--del); }
  .l:global(.here) { outline: 1.5px solid var(--text); outline-offset: -1px; }
  .gap { color: var(--faint); padding: 4px 13px 4px 109px; margin: 4px 0; background: var(--side); }
  .mark { position: sticky; left: 0; margin: 5px 12px 7px 109px; max-width: 660px; padding: 8px 12px; border-radius: 7px; background: var(--raise); border: 1px solid var(--line-strong); font: 400 var(--fs) / 1.5 var(--sans); white-space: normal; overflow-wrap: anywhere; }
  .mark.blocker, .mark.danger { background: var(--bad-wash); border-color: var(--bad); } .mark.warning, .mark.caution { background: var(--mid-wash); border-color: var(--mid); }
  .quiet { padding: 11px 15px; } article > .mark { position: static; margin: 11px 13px 4px; }
  .media { display: flex; gap: 14px; padding: 14px; flex-wrap: wrap; } figure { margin: 0; flex: 1 1 220px; min-width: 0; max-width: 560px; } figure button { display: block; width: 100%; cursor: zoom-in; } figcaption { color: var(--faint); margin-top: 5px; font-size: 0.93em; }
  img { display: block; max-width: 100%; max-height: 380px; border: 1px solid var(--line); border-radius: 6px; background: repeating-conic-gradient(var(--raise) 0 25%, var(--bg) 0 50%) 0 0 / 18px 18px; } video { max-width: 100%; max-height: 440px; border-radius: 6px; background: #000; }
</style>
