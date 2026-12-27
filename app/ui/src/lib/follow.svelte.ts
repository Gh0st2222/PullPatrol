/** Keeps the newest end of something in view while it grows. Whoever scrolls up is left alone, until they come back down. */
export class Follow {
  /** Far enough up that a way back to the end helps. */
  away = $state(false);
  private box: HTMLElement | undefined;
  private see: ResizeObserver | undefined;
  private stick = true;
  private was = 0;

  /** For the element that scrolls. */
  frame = (box: HTMLElement) => {
    this.box = box;
    // What is inside may have been there first.
    if (this.see) { this.see.observe(box); this.end(); }
    const moved = () => {
      const gap = this.gap(), up = box.scrollTop < this.was - 1;
      this.was = box.scrollTop;
      if (gap < 50) this.stick = true; else if (up) this.stick = false;
      this.away = gap > 160;
    };
    box.addEventListener('scroll', moved, { passive: true });
    return { destroy: () => { box.removeEventListener('scroll', moved); if (this.box === box) this.box = undefined; } };
  };
  /** For what grows inside of it. It opens at its end. */
  content = (inner: HTMLElement) => {
    this.stick = true;
    const see = (this.see = new ResizeObserver(() => { if (this.stick) this.end(); else this.away = this.gap() > 160; }));
    see.observe(inner);
    if (this.box) see.observe(this.box);
    // A step that was opened by hand stays where it is, though it makes the content longer.
    const hold = (e: Event) => { if ((e.target as HTMLElement).closest('button[aria-expanded], summary')) { this.stick = false; setTimeout(() => (this.stick ||= this.gap() < 50), 150); } };
    inner.addEventListener('click', hold, true);
    this.end();
    return { destroy: () => { see.disconnect(); if (this.see === see) this.see = undefined; inner.removeEventListener('click', hold, true); this.away = false; } };
  };
  down = () => { this.stick = true; this.box?.scrollTo({ top: this.box.scrollHeight, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' }); };
  private gap() { const b = this.box; return b ? b.scrollHeight - b.scrollTop - b.clientHeight : 0; }
  private end() { if (this.box) { this.box.scrollTop = this.box.scrollHeight; this.was = this.box.scrollTop; this.away = false; } }
}
