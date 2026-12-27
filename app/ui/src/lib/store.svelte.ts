import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Account, Ask, DiffFile, Entry, Issue, IssuePage, Model, Need, Own, Page, Pull, PullPage, Remark, Repo, Review, Service, Settings, Shot, Since, Talk, Triage, Wire, Work } from './types';

export type View = 'inbox' | 'pulls' | 'issues' | 'agents';
export type SettingsPage = 'ai' | 'work' | 'repo' | 'news' | 'money' | 'space' | 'look' | 'about';
/** A newer version, and what its download page says about it. */
export type Update = { version: string; url: string; notes: string; size: number };
type Log = { entries: Entry[]; asks: Ask[]; plan: { text: string; status: string }[]; running: { call: string; name: string; args: any } | null; text: string; /** Its commands run without a question. */ trust: boolean };

class App {
  booted = $state(false);
  account = $state<Account>({ gh: true, git: true, user: null, trouble: null });
  settings = $state<Settings | null>(null);
  repos = $state<Repo[]>([]);
  name = $state('');
  version = $state('');
  repo = $derived(this.repos.find((r) => r.name === this.name));

  view = $state<View>('pulls');
  sheet = $state<'settings' | 'repos' | 'claim' | 'update' | 'legend' | null>(null);
  pulls = $state<Page<Pull> | null>(null);
  issues = $state<Page<Issue> | null>(null);
  shown = $state({ pulls: 'open', issues: 'open' });
  loading = $state({ pulls: false, issues: false });
  trouble = $state({ pulls: '', issues: '' });
  sel = $state<{ pulls: number; issues: number; agents: string }>({ pulls: 0, issues: 0, agents: '' });
  marked = $state<number[]>([]);

  /** The newest review of each pull request and the newest triage of each issue, by number. */
  reviews = $state<Record<number, Review>>({});
  triages = $state<Record<number, Triage>>({});
  /** Reviews of what agents wrote, by the id of the work. */
  checks = $state<Record<string, Review>>({});
  works = $state<Work[]>([]);
  logs = $state<Record<string, Log>>({});

  page = $state<PullPage | null>(null);
  files = $state<DiffFile[] | null>(null);
  wires = $state<Wire[]>([]);
  issue = $state<IssuePage | null>(null);
  /** Why the chosen one couldn't be opened. */
  pageTrouble = $state({ pulls: '', issues: '' });
  diffTrouble = $state('');
  /** A line the changes view should show. */
  goto = $state<{ path: string; line: number } | null>(null);

  services = $state<Service[]>([]);
  models = $state<Model[]>([]);
  gallery = $state<{ shots: Shot[]; at: number } | null>(null);
  toast = $state<{ text: string; bad: boolean; id: number } | null>(null);
  closing = $state(0);

  /** Everything that needs the user, from all repositories, and which of it is open. */
  inbox = $state<Need[]>([]);
  need = $state<Need | null>(null);
  looked = $state({ at: 0, trouble: '' });
  looking = $state(false);
  /** What a search on GitHub found. It stands in for the list until it is closed. */
  found = $state<{ kind: 'pulls' | 'issues'; text: string; page: Page<any> | null; trouble: string } | null>(null);
  /** The commit a change branched off from. */
  base = $state('');
  talk = $state<Talk | null>(null);
  /** Unsent texts, by what they are for. They outlive a closed dialog and a restart. */
  drafts = $state<Record<string, any>>({});
  /** Downloads that run, by repository. */
  fetching = $state<Record<string, string>>({});
  update = $state<Update | null>(null);
  /** Which popups were put off: versions, and questions of agents. Until PullPatrol starts again. */
  later = $state<string[]>([]);
  /** How much of it is here, from 0 to 1. */
  got = $state(0);
  /** Built for processors with AVX2. */
  fast = $state(false);
  page_of = $state<SettingsPage>('ai');

  ready = $derived(this.account.git && this.account.gh && !!this.account.user && !!this.settings?.ready && this.repos.length > 0);
  claims = $state<number[]>([]);

  /** Asks the core, and shows what went wrong. Gives undefined then. */
  async do<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T | undefined> {
    try { return await invoke<T>(cmd, args); } catch (e) { this.say(String(e), true); }
  }
  say(text: string, bad = false) {
    const id = Date.now() + Math.random();
    this.toast = { text, bad, id };
    setTimeout(() => { if (this.toast?.id === id) this.toast = null; }, bad ? 9000 : 4000);
  }

  async copy(text: string, done = 'Copied.') {
    try { await navigator.clipboard.writeText(text); this.say(done); return true; } catch { this.say("Windows didn't let PullPatrol copy that. Try it again.", true); return false; }
  }

  async start() {
    // The buttons in rendered texts have no code of their own.
    document.addEventListener('click', (e) => { const b = (e.target as HTMLElement).closest?.('[data-copy]'); if (b) this.copy(b.closest('.code')?.querySelector('pre')?.textContent ?? ''); });
    await listen<any>('news', (e) => this.hear(e.payload));
    await listen<any>('goto', (e) => this.follow(e.payload));
    await listen<number>('closing', (e) => (this.closing = e.payload));
    const b = await this.do<any>('boot');
    if (b) {
      this.account = b.account;
      this.version = b.version;
      this.fast = b.fast;
      this.update = b.update;
      if (b.guess) this.greet();
      this.repos = b.book.repos;
      this.works = b.works;
      this.drafts = b.drafts;
      this.take(b.settings);
      this.name = b.book.open || b.book.repos[0]?.name || '';
    }
    this.booted = true;
    if (this.account.user && this.name) this.reload();
  }
  /** The window opened with the account of the last time. Is it still the one? Without an answer nothing changes. */
  private async greet() { const a = await invoke<Account>('account').catch(() => null); if (a && (a.user || !a.trouble || !a.git)) this.account = a; }
  take(s: Settings | undefined) {
    if (!s) return;
    this.settings = s;
    this.dress();
    document.documentElement.style.setProperty('--fs', `${s.text_size || 14}px`);
  }
  /** Night, day, or whatever Windows is set to. */
  dress() {
    const t = this.settings?.theme, day = t === 'system' ? matchMedia('(prefers-color-scheme: light)').matches : t === 'day' || t === 'paper';
    document.documentElement.dataset.theme = day ? 'day' : 'night';
  }
  settle(page: SettingsPage) { this.page_of = page; this.sheet = 'settings'; }
  async own(change: Partial<Own>) { this.take(await this.do<Settings>('set_own', { repo: this.name, own: { instructions: '', auto: false, since: 0, ...$state.snapshot(this.settings?.own[this.name] ?? {}), ...change } })); }

  private saving: Record<string, ReturnType<typeof setTimeout>> = {};
  /** Keeps an unsent text. Null forgets it. */
  keep(key: string, value: any) {
    const empty = value === null || value === '' || (Array.isArray(value) && !value.length);
    if (empty) delete this.drafts[key]; else this.drafts[key] = value;
    clearTimeout(this.saving[key]);
    this.saving[key] = setTimeout(() => { delete this.saving[key]; invoke('draft', { key, value: empty ? null : $state.snapshot(this.drafts[key]) }).catch(() => {}); }, empty ? 0 : 300);
  }
  lines(number: number) { return `lines:${this.name}#${number}`; }
  remarks(key: string): Remark[] { return this.drafts[key] ?? []; }

  async prefer(change: Record<string, unknown>) { this.take(await this.do<Settings>('prefer', { change })); }
  async loadServices() { this.services = (await this.do<Service[]>('services')) ?? []; }
  async loadModels() {
    const r = await this.do<{ models: Model[]; settings: Settings }>('models');
    if (r) { this.models = r.models; this.take(r.settings); }
  }
  /** After a service was connected or disconnected. */
  async refresh() { await Promise.all([this.loadServices(), this.loadModels()]); }

  hear(n: any) {
    if (n.type === 'review') {
      const r: Review = n.review;
      if (r.work) this.checks[r.work] = r;
      else if (r.repo === this.name && (!this.reviews[r.number] || this.reviews[r.number].started <= r.started)) this.reviews[r.number] = r;
    } else if (n.type === 'triage') {
      if (n.triage.repo === this.name) this.triages[n.triage.number] = n.triage;
    } else if (n.type === 'work') {
      const i = this.works.findIndex((w) => w.id === n.work.id);
      if (i < 0) this.works.unshift(n.work); else this.works[i] = n.work;
    } else if (n.type === 'work_gone') {
      this.works = this.works.filter((w) => w.id !== n.id);
      if (this.sel.agents === n.id) this.sel.agents = '';
    } else if (n.type === 'agent') this.step(n.event);
    else if (n.type === 'talk') { if (this.talk?.repo === n.talk.repo && this.talk?.number === n.talk.number) this.talk = n.talk; }
    else if (n.type === 'fetching') { if (n.how) this.fetching[n.repo] = n.how; else delete this.fetching[n.repo]; }
    else if (n.type === 'update') this.update = n.update;
    else if (n.type === 'update_part') this.got = n.part;
    else if (n.type === 'looked') this.catchUp(n);
    if (n.type === 'work' || n.type === 'work_gone' || (n.type === 'review' && n.review.state !== 'running') || (n.type === 'agent' && ['ask', 'answered'].includes(n.event.kind))) this.sort();
  }
  private sorting: ReturnType<typeof setTimeout> | undefined;
  /** Asks for the inbox again, once for everything that happens at the same moment. */
  sort() { clearTimeout(this.sorting); this.sorting = setTimeout(async () => { this.inbox = await invoke<Need[]>('inbox').catch(() => this.inbox); }, 250); }
  /** Looks at once. The answer comes as news, and without one the sign must not turn for ever. */
  lookNow() { this.looking = true; setTimeout(() => (this.looking = false), 30000); this.do('look_now'); }
  /** GitHub was looked at. Lists change in place, and nothing is taken away from under somebody's hands. */
  private catchUp(n: { at: number; trouble: string; changed: string[] }) {
    this.looked = { at: n.at, trouble: n.trouble };
    this.looking = false;
    this.sort();
    if (!n.changed.includes(this.name) || !this.pulls || !this.issues) return;
    for (const kind of ['pulls', 'issues'] as const) if (this.shown[kind] === 'open' && !this.loading[kind]) this.load(kind, false, true);
    if (document.querySelector('[role=dialog]')) return;
    if (this.sel.pulls && this.page?.pull.state === 'open') this.openPull(this.sel.pulls, true);
    if (this.sel.issues && this.issue?.issue.state === 'open') this.openIssue(this.sel.issues, true);
  }
  /** Goes to where a notification or a row of the inbox leads. */
  async follow(to: { repo?: string; number?: number; work?: string; session?: string; kind?: string }) {
    if (!to.repo && !to.work && !to.session) { if (this.update) this.sheet = 'update'; return; }
    const w = this.works.find((w) => w.id === to.work || (to.session && w.session === to.session));
    if (w) { this.sel.agents = w.id; this.go('agents'); return; }
    if (!to.repo || !to.number) return;
    await this.use(to.repo);
    this.go(to.kind === 'issue' ? 'issues' : 'pulls');
    if (to.kind === 'issue') this.openIssue(to.number); else this.openPull(to.number);
  }
  /** Opens a row of the inbox next to it. */
  async tend(n: Need) {
    this.need = n;
    if (n.kind === 'work') { this.sel.agents = n.work; return; }
    await this.use(n.repo);
    if (n.kind === 'issue') this.openIssue(n.number); else this.openPull(n.number);
  }
  async aside(list: Need[]) { await this.do('put_aside', { keys: list.map((n) => `${n.repo}#${n.number}${n.work}`) }); if (this.need && list.includes(this.need)) this.need = null; this.sort(); }
  /** One thing an agent did. Asks are kept for all agents, the rest only for those that were opened. */
  private step(e: any) {
    let l = this.logs[e.session];
    if (!l) {
      if (e.kind !== 'ask') return;
      l = this.logs[e.session] = { entries: [], asks: [], plan: [], running: null, text: '', trust: false };
    }
    if (e.kind === 'entry') {
      l.text = '';
      if (e.entry.type === 'tool' && l.running?.call === e.entry.call_id) l.running = null;
      if (!l.entries.some((x) => x.id === e.entry.id)) l.entries.push(e.entry);
    } else if (e.kind === 'text') l.text += e.text;
    else if (e.kind === 'clear') l.text = '';
    else if (e.kind === 'running') l.running = e;
    else if (e.kind === 'plan') l.plan = e.steps;
    else if (e.kind === 'meta') l.trust = !!e.meta.trust;
    else if (e.kind === 'ask') l.asks = [...l.asks.filter((a) => a.id !== e.ask.id), e.ask];
    else if (e.kind === 'answered') l.asks = l.asks.filter((a) => a.id !== e.ask);
    else if (e.kind === 'ended') { l.running = null; l.text = ''; }
  }
  asks(w: Work) { return this.logs[w.session]?.asks ?? []; }
  async loadLog(id: string) {
    const r = await this.do<{ log: any; review: Review | null }>('work_log', { id }), w = this.works.find((w) => w.id === id);
    if (!r || !w) return;
    if (r.review) this.checks[id] = r.review;
    if (r.log) this.logs[w.session] = { entries: r.log.entries, asks: r.log.asks, plan: r.log.meta.plan ?? [], running: null, text: '', trust: !!r.log.meta.trust };
  }

  // ---- lists

  /** `quiet` keeps what is there until the answer comes, and also when none comes. */
  async load(kind: 'pulls' | 'issues', more = false, quiet = false) {
    const repo = this.name, state = this.shown[kind], old = this[kind];
    this.loading[kind] = true;
    this.trouble[kind] = '';
    try {
      const p = await invoke<Page<any>>(kind, { repo, state, after: more ? old?.next : null });
      if (repo !== this.name || state !== this.shown[kind]) return;
      const items = more ? [...(old?.items ?? []), ...p.items.filter((x) => !old?.items.some((o: any) => o.number === x.number))] : p.items;
      // Pages that were loaded further down stay.
      if (quiet && old && old.items.length > 50) this[kind] = { ...old, total: p.total, items: [...items, ...(old.items as any[]).slice(50).filter((o) => !items.some((x) => x.number === o.number))] } as any;
      else this[kind] = { ...p, items } as any;
    } catch (e) {
      if (repo === this.name && !quiet) this.trouble[kind] = String(e);
    }
    this.loading[kind] = false;
  }
  async search(kind: 'pulls' | 'issues', text: string, more = false) {
    const old = more ? this.found?.page : null, repo = this.name;
    if (!more) this.found = { kind, text, page: null, trouble: '' };
    try {
      const p = await invoke<Page<any>>('search', { repo, pulls: kind === 'pulls', text, after: old?.next ?? null });
      if (repo === this.name && this.found?.text === text && this.found.kind === kind) this.found.page = { ...p, items: [...(old?.items ?? []), ...p.items] };
    } catch (e) { if (this.found?.text === text) this.found.trouble = String(e); }
  }
  async reload() {
    const repo = this.name;
    invoke('look_now').catch(() => {});
    this.load('pulls');
    this.load('issues');
    const o = await this.do<{ reviews: Review[]; triages: Triage[] }>('opinions', { repo });
    if (o && repo === this.name) {
      for (const r of o.reviews) if (!r.work && (!this.reviews[r.number] || this.reviews[r.number].started < r.started)) this.reviews[r.number] = r;
      for (const t of o.triages) this.triages[t.number] = t;
    }
    if (this.sel.pulls) this.openPull(this.sel.pulls, true);
    if (this.sel.issues) this.openIssue(this.sel.issues, true);
    invoke<Repo>('refresh_repo', { name: repo }).then((r) => { const i = this.repos.findIndex((x) => x.name === r.name); if (i >= 0) this.repos[i] = r; }).catch(() => {});
  }
  async use(name: string) {
    this.sheet = null;
    if (name === this.name) return;
    this.name = name;
    this.pulls = this.issues = this.page = this.issue = this.files = this.found = null;
    this.reviews = {};
    this.triages = {};
    this.marked = [];
    this.sel = { pulls: 0, issues: 0, agents: this.sel.agents };
    this.do('open_repo', { name });
    this.reload();
  }
  async add(name: string) {
    const r = await this.do<Repo>('add_repo', { name });
    if (!r) return false;
    const i = this.repos.findIndex((x) => x.name === r.name);
    if (i < 0) this.repos.push(r); else this.repos[i] = r;
    this.name = this.name === r.name ? '' : this.name;
    await this.use(r.name);
    return true;
  }
  /** Asks GitHub now. Null means there is nothing newer, undefined that nobody answered. */
  async checkUpdate() { const u = await this.do<Update | null>('update_check'); if (u !== undefined) this.update = u; return u; }
  /** Back from one thing to the list it came from. */
  leave() { if (this.view === 'inbox') this.need = null; else if (this.view === 'agents') this.sel.agents = ''; else this.sel[this.view] = 0; }
  go(view: View) { this.view = view; this.marked = []; this.found = null; }
  show(kind: 'pulls' | 'issues', state: string) { this.shown[kind] = state; this[kind] = null; this.marked = []; this.found = null; this.load(kind); }
  mark(n: number) { this.marked = this.marked.includes(n) ? this.marked.filter((x) => x !== n) : [...this.marked, n]; }

  // ---- one of them

  async openPull(number: number, again = false) {
    if (!again && this.sel.pulls === number && this.page?.pull.number === number) return;
    this.sel.pulls = number;
    const repo = this.name, mine = () => repo === this.name && this.sel.pulls === number;
    if (this.page?.pull.number !== number) { this.page = null; this.files = null; this.base = ''; this.wires = []; this.goto = null; this.talk = null; }
    this.pageTrouble.pulls = this.diffTrouble = '';
    try {
      const page = await invoke<PullPage>('pull', { repo, number });
      if (!mine()) return;
      this.page = page;
      const i = this.pulls?.items.findIndex((p) => p.number === number) ?? -1;
      if (i >= 0) this.pulls!.items[i] = page.pull;
      if (!this.talk) invoke<Talk>('talk', { repo, number }).then((t) => { if (mine() && !this.talk) this.talk = t; }).catch(() => {});
      const d = await invoke<{ base: string; files: DiffFile[]; wires: Wire[] }>('pull_diff', { repo, page });
      if (mine()) { this.files = d.files; this.base = d.base; this.wires = d.wires; }
    } catch (e) {
      if (mine()) this.page ? (this.diffTrouble = String(e)) : (this.pageTrouble.pulls = String(e));
    }
  }
  async openIssue(number: number, again = false) {
    if (!again && this.sel.issues === number && this.issue?.issue.number === number) return;
    this.sel.issues = number;
    const repo = this.name, mine = () => repo === this.name && this.sel.issues === number;
    if (this.issue?.issue.number !== number) this.issue = null;
    this.pageTrouble.issues = '';
    try {
      const page = await invoke<IssuePage>('issue', { repo, number });
      if (!mine()) return;
      this.issue = page;
      const i = this.issues?.items.findIndex((p) => p.number === number) ?? -1;
      if (i >= 0) this.issues!.items[i] = page.issue;
    } catch (e) {
      if (mine()) this.pageTrouble.issues = String(e);
    }
  }
  /** After something was sent: the page as GitHub has it now, and the lists. */
  async after(kind: 'pulls' | 'issues', n: number) {
    await (kind === 'pulls' ? this.openPull(n, true) : this.openIssue(n, true));
    this.load(kind);
    invoke('look_now').catch(() => {});
  }
  since(from: string) { return this.do<{ since: Since; files: DiffFile[] }>('pull_since', { repo: this.name, number: this.page!.pull.number, base: this.page!.pull.base, from }); }

  async review(numbers: number[], wish = '') {
    if (!this.settings?.ready) return void (this.sheet = 'settings');
    for (const number of numbers) {
      const title = this.pulls?.items.find((p) => p.number === number)?.title ?? this.page?.pull.title ?? '';
      const r = await this.do<Review>('review', { repo: this.name, number, title, wish });
      if (r && !this.reviews[number]?.id.includes(r.id)) this.reviews[number] = r;
    }
    this.marked = [];
  }
  async triage(numbers: number[]) {
    if (!this.settings?.ready) return void (this.sheet = 'settings');
    await this.do('triage', { repo: this.name, numbers });
    this.marked = [];
  }
  claim(numbers: number[]) { this.claims = numbers; this.sheet = this.settings?.ready ? 'claim' : 'settings'; }
  look(shots: Shot[], at = 0) { if (shots.length) this.gallery = { shots, at: Math.max(0, at) }; }
  link(url: string) { if (url) this.do('open_link', { url }); }
}

export const app = new App();
