// Looks at whatever is open in several window and text sizes, and reports what is cut off, covered, outside, on top of something else, or scrolls sideways.
export const sizes = [[2560, 1400], [1440, 900], [1081, 700], [900, 640], [720, 520]];
export const texts = [12, 14, 18];
/** Runs inside the page. */
function audit() {
  const out = [], seen = new Set();
  const name = (e) => `${e.tagName.toLowerCase()}${typeof e.className === 'string' && e.className ? '.' + e.className.replace(/svelte-\w+/g, '').trim().split(/\s+/).join('.') : ''} "${(e.innerText || e.ariaLabel || e.placeholder || e.value || '').trim().replace(/\s+/g, ' ').slice(0, 34)}"`;
  const say = (what, e, more = '') => { const k = `${what}: ${name(e)}${more}`; if (!seen.has(k)) { seen.add(k); out.push(k); } };
  const shown = (e) => { const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none' && e.checkVisibility({ contentVisibilityAuto: true }); };
  const layer = [...document.querySelectorAll('.viewer, .cover, .menu:popover-open')].filter((e) => getComputedStyle(e).position === 'fixed').at(-1), root = layer ?? document.body;
  const all = [...root.querySelectorAll('*')].filter((e) => !e.closest('svg') && shown(e));
  const acts = all.filter((e) => e.matches('button, input, select, textarea, summary, a[href], [role=button]'));
  const scrolls = (s) => /auto|scroll/.test(s);
  for (const e of all) {
    const s = getComputedStyle(e);
    // Something scrolls sideways that shouldn't. Code and tables may.
    if (e.scrollWidth > e.clientWidth + 1 && e.clientWidth && !e.closest('.code, pre, .table') && !e.matches('input, textarea, select, .code')) {
      if (scrolls(s.overflowX) && s.overflowX !== 'visible') say('scrolls sideways', e, ` by ${e.scrollWidth - e.clientWidth}`);
      else if (/hidden|clip/.test(s.overflowX) && s.textOverflow !== 'ellipsis' && s.webkitLineClamp === 'none' && !e.matches('html, body')) say('cut off inside', e, ` by ${e.scrollWidth - e.clientWidth}`);
      else if (e.matches('button, .tag, .chip, .badge')) say('text sticks out of', e, ` by ${e.scrollWidth - e.clientWidth}`);
    }
    if (e.matches('.btn, .tag, .chip, .badge, .group h3, .tabs button, .set nav button, nav .item, .only button, .states button, .seg button') && !e.querySelector('small:not(.tabs small)')) {
      const range = document.createRange(); range.selectNodeContents(e);
      const lines = new Set([...range.getClientRects()].filter((r) => r.width > 1 && r.height > 6).map((r) => Math.round((r.top + r.height / 2) / 8))); if (lines.size > 1 && Math.max(...lines) - Math.min(...lines) > 1) say('breaks into two lines', e);
    }
    if (e.scrollHeight > e.clientHeight + 2 && s.overflowY === 'hidden' && s.webkitLineClamp === 'none' && e.clientHeight && !e.matches('html, body, .cut') && !e.querySelector('.cut') ) say('cut off below', e, ` by ${e.scrollHeight - e.clientHeight}`);
  }
  const visible = [];
  for (const e of acts) {
    let r = e.getBoundingClientRect(), clip = { l: 0, t: 0, r: innerWidth, b: innerHeight }, can = false;
    for (let p = e.parentElement; p; p = p.parentElement) {
      const s = getComputedStyle(p); if (s.overflowX === 'visible' && s.overflowY === 'visible') continue;
      const q = p.getBoundingClientRect(); if (scrolls(s.overflowY) || scrolls(s.overflowX)) can = true;
      clip = { l: Math.max(clip.l, q.left), t: Math.max(clip.t, q.top), r: Math.min(clip.r, q.right), b: Math.min(clip.b, q.bottom) };
    }
    // The buttons of a dialog stay in view, and the rest scrolls behind them.
    const foot = e.closest('.acts') ? null : e.closest('.sheet, .card')?.querySelector(':scope > .acts:last-child');
    if (foot) { const b = foot.getBoundingClientRect().top; if (r.bottom > b && clip.b > b) { can = true; clip.b = b; } }
    if (r.left < clip.l - 1 || r.right > clip.r + 1) { if (!e.closest('.code')) say('sticks out sideways', e, ` ${Math.round(Math.max(clip.l - r.left, r.right - clip.r))}`); }
    if (!can && (r.top < clip.t - 1 || r.bottom > clip.b + 1)) say('outside and not reachable', e);
    if (can && (r.top < clip.t || r.bottom > clip.b)) { e.scrollIntoView({ block: 'center', inline: 'nearest' }); r = e.getBoundingClientRect(); }
    if (r.width < 14 || r.height < 14) { if (!e.closest('.md') && !e.matches('input[type=checkbox], input[type=range], .link') && !e.querySelector('img')) say('too small to hit', e, ` ${Math.round(r.width)}x${Math.round(r.height)}`); }
    const at = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
    if (at && at !== e && !e.contains(at) && !at.contains(e) && !e.disabled && !at.closest('.toast, .pops, .newest')) say('covered', e, ` by ${name(at)}`);
    visible.push([e, clip]);
  }
  // Two things to click on that share the same place.
  const rs = visible.map(([e, c]) => { const r = e.getBoundingClientRect(); return [e, { left: Math.max(r.left, c.l), right: Math.min(r.right, c.r), top: Math.max(r.top, c.t), bottom: Math.min(r.bottom, c.b) }]; });
  // Nothing may push the whole window away: neither the page nor a part of it that isn't meant to scroll.
  for (const e of [document.documentElement, ...document.querySelectorAll('body, #app, .shell, main, .detail, .list')]) if (e.scrollTop || e.scrollLeft) { say('was pushed away', e, ` by ${e.scrollTop + e.scrollLeft}`); e.scrollTop = e.scrollLeft = 0; }
  for (let i = 0; i < rs.length; i++) for (let j = i + 1; j < Math.min(rs.length, i + 40); j++) {
    const [a, p] = rs[i], [b, q] = rs[j]; if (a.contains(b) || b.contains(a) || a.closest('.item') && a.closest('.item') === b.closest('.item') || a.closest('.code') || !a.closest('.group') !== !b.closest('.group') || a.closest('.toast') || b.closest('.toast') || a.closest('.pops, .newest') || b.closest('.pops, .newest')) continue;
    if (Math.min(p.right, q.right) - Math.max(p.left, q.left) > 2 && Math.min(p.bottom, q.bottom) - Math.max(p.top, q.top) > 2) say('on top of each other', a, ` and ${name(b)}`);
  }
  return out;
}
/** Checks what is open now in every size. Each fault is reported once, with the sizes it shows up in. */
export async function fits(t, what) {
  const found = new Map();
  for (const [w, h] of sizes) for (const fs of texts) {
    await t.size(w, h); await t.js(`document.documentElement.style.setProperty('--fs', '${fs}px'); new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))`);
    for (const x of await t.js(`(${audit})()`)) { const k = x.replace(/ (by )?\d+(x\d+)?$/, ''); found.set(k, [...(found.get(k) ?? []), `${w}/${fs}`]); }
    if (process.env.FIT_SHOTS && fs === 14) await t.shot(`${what.replace(/\W+/g, '-')}-${w}`);
  }
  await t.size(1440, 900); await t.js("document.documentElement.style.setProperty('--fs', '14px')");
  t.check(`${what} fits`, !found.size, '\n' + [...found].map(([k, at]) => `       ${k}  [${at.length > 5 ? `${at.length} sizes, ${at[0]} to ${at.at(-1)}` : at.join(' ')}]`).join('\n'));
}
/** Data that is longer and fuller than what one would like. */
export const full = (edit) => edit((w) => {
  const p = w.pulls.find((p) => p.number === 12), i = w.issues.find((i) => i.number === 21);
  p.title = 'Show the time until high water, with translations for every language and a very/long/path/to/some/file.generated.tsx that nobody can break';
  p.author.login = 'a-contributor-with-a-really-long-name-39c'; p.baseRefName = 'main'; p.headRefName = 'feature/a-branch-name-that-somebody-generated-from-the-title-of-an-issue-12345';
  i.title = 'Clock shows 24:00 instead of 00:00 when high water is exactly at midnight in the Europe/Amsterdam time zone after the change to summer time';
  i.labels.nodes.push(...['priority: critical', 'needs investigation by a maintainer', 'area/very-long-component-name'].map((name) => ({ name, color: 'fbca04' })));
  w.pulls.find((p) => p.number === 16).last.nodes[0].commit.statusCheckRollup.contexts.nodes.push(...['build (windows-latest, 24.x, release, x86_64-pc-windows-msvc)', 'end-to-end / browsers (firefox)'].map((name) => ({ name, status: 'COMPLETED', conclusion: 'FAILURE', detailsUrl: 'https://github.com/ann/tide-clock/actions/runs/7/job/3' })));
});
