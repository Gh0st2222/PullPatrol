import DOMPurify from 'dompurify';
import type { Shot } from './types';

const ours = (u: string) => /^https:\/\/([\w-]+\.)*githubusercontent\.com\/|^https:\/\/github\.com\/|^https:\/\/github\.githubassets\.com\/|^http:\/\/127\.0\.0\.1:\d+\/media\//.test(u);
/** Everything from the web goes through the app, which only asks GitHub. */
export const media = (u: string) => `http://pp.localhost/media?u=${encodeURIComponent(u)}`;
export const blob = (repo: string, sha: string, path: string) => `http://pp.localhost/blob?repo=${encodeURIComponent(repo)}&sha=${sha}&path=${encodeURIComponent(path)}`;
export const isPicture = (p: string) => /\.(a?png|jpe?g|gif|webp|avif|bmp|ico|svg)$/i.test(p);
export const isVideo = (p: string) => /\.(mp4|m4v|mov|webm)$/i.test(p);
const emoji = (src: string) => src.includes('github.githubassets.com');

const clean = DOMPurify();
clean.addHook('afterSanitizeAttributes', (n) => {
  if (n.nodeName === 'IMG' || n.nodeName === 'VIDEO' || n.nodeName === 'SOURCE') {
    const u = n.getAttribute('src') ?? '';
    n.removeAttribute('srcset');
    n.removeAttribute('poster');
    if (!ours(u)) return void n.removeAttribute('src');
    n.setAttribute('src', media(u));
    n.setAttribute('data-url', u);
    if (n.nodeName === 'IMG') {
      n.setAttribute('loading', 'lazy');
      if (emoji(u)) n.setAttribute('class', 'emoji');
    } else if (n.nodeName === 'VIDEO') {
      n.setAttribute('controls', '');
      n.setAttribute('preload', 'metadata');
      n.removeAttribute('autoplay');
    }
  }
});

const cache = new Map<string, string>();
/** GitHub's own HTML for a description or a comment, cleaned once more. */
export function github(html: string): string {
  let out = cache.get(html);
  if (out === undefined) {
    out = clean.sanitize(html, { FORBID_TAGS: ['style', 'form', 'iframe', 'audio', 'object', 'embed', 'svg'], FORBID_ATTR: ['style', 'id', 'autoplay', 'name'] });
    if (cache.size > 300) cache.delete(cache.keys().next().value!);
    cache.set(html, out);
  }
  return out;
}

/** Pictures and videos in such a text, in their order. */
export function shots(html: string): Shot[] {
  const doc = new DOMParser().parseFromString(html, 'text/html'), out: Shot[] = [];
  for (const n of doc.querySelectorAll('img, video')) {
    const u = n.getAttribute('src') ?? n.querySelector('source')?.getAttribute('src') ?? '';
    if (!ours(u) || emoji(u) || out.some((s) => s.url === u)) continue;
    const video = n.nodeName === 'VIDEO';
    const about = n.getAttribute('alt') || n.closest('details')?.querySelector('summary')?.textContent?.trim() || '';
    out.push({ src: media(u), video, name: about && !/^image$/i.test(about) ? about : video ? 'Video' : 'Picture', url: u });
  }
  return out;
}
