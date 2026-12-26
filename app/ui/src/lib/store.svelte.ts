import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Account, Ask, DiffFile, Entry, Issue, IssuePage, Model, Page, Pull, PullPage, Repo, Review, Service, Settings, Shot, Triage, Wire, Work } from './types';

export type View = 'pulls' | 'issues' | 'agents';
type Log = { entries: Entry[]; asks: Ask[]; plan: { text: string; status: string }[]; running: { call: string; name: string; args: any } | null; text: string };

class App {
  booted = $state(false);
  account = $state<Account>({ gh: true, git: true, user: null, trouble: null });
  settings = $state<Settings | null>(null);
  repos = $state<Repo[]>([]);
  name = $state('');
  version = $state('');
  repo = $derived(this.repos.find((r) => r.name === this.name));

  view = $state<View>('pulls');
  sheet = $state<'settings' | 'repos' | 'claim' | null>(null);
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
  pageTrouble = $state('');
  diffTrouble = $state('');
  /** A line the changes view should show. */
  goto = $state<{ path: string; line: number } | null>(null);

  services = $state<Service[]>([]);
  models = $state<Model[]>([]);
  gallery = $state<{ shots: Shot[]; at: number } | null>(null);
  toast = $state<{ text: string; bad: boolean; id: number } | null>(null);
  closing = $state(0);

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

  async start() {
    await listen<any>('news', (e) => this.hear(e.payload));
    await listen<number>('closing', (e) => (this.closing = e.payload));
    const b = await this.do<any>('boot');
    if (b) {
      this.account = b.account;
      this.version = b.version;
      this.repos = b.book.repos;
      this.works = b.works;
      this.take(b.settings);
      this.name = b.book.open || b.book.repos[0]?.name || '';
    }
    this.booted = true;
    if (this.account.user && this.name) this.reload();
  }
  take(s: Settings | undefined) {
    if (!s) return;
    this.settings = s;
    document.documentElement.dataset.theme = s.theme === 'day' || s.theme === 'paper' ? 'day' : 'night';
    document.documentElement.style.setProperty('--fs', `${s.text_size || 14}px`);
  }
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
  }
  /** One thing an agent did. Asks are kept for all agents, the rest only for those that were opened. */
  private step(e: any) {
    let l = this.logs[e.session];
    if (!l) {
      if (e.kind !== 'ask') return;
      l = this.logs[e.session] = { entries: [], asks: [], plan: [], running: null, text: '' };
    }
    if (e.kind === 'entry') {
      l.text = '';
      if (e.entry.type === 'tool' && l.running?.call === e.entry.call_id) l.running = null;
      if (!l.entries.some((x) => x.id === e.entry.id)) l.entries.push(e.entry);
    } else if (e.kind === 'text') l.text += e.text;
    else if (e.kind === 'clear') l.text = '';
    else if (e.kind === 'running') l.running = e;
    else if (e.kind === 'plan') l.plan = e.steps;
    else if (e.kind === 'ask') l.asks = [...l.asks.filter((a) => a.id !== e.ask.id), e.ask];
    else if (e.kind === 'answered') l.asks = l.asks.filter((a) => a.id !== e.ask);
    else if (e.kind === 'ended') { l.running = null; l.text = ''; }
  }
  asks(w: Work) { return this.logs[w.session]?.asks ?? []; }
  async loadLog(id: string) {
    const r = await this.do<{ log: any; review: Review | null }>('work_log', { id }), w = this.works.find((w) => w.id === id);
    if (!r || !w) return;
    if (r.review) this.checks[id] = r.review;
    if (r.log) this.logs[w.session] = { entries: r.log.entries, asks: r.log.asks, plan: r.log.meta.plan ?? [], running: null, text: '' };
  }

  // ---- lists

  async load(kind: 'pulls' | 'issues', more = false) {
    const repo = this.name, state = this.shown[kind], old = this[kind];
    this.loading[kind] = true;
    this.trouble[kind] = '';
    try {
      const p = await invoke<Page<any>>(kind, { repo, state, after: more ? old?.next : null });
      if (repo !== this.name || state !== this.shown[kind]) return;
      const items = more ? [...(old?.items ?? []), ...p.items.filter((x) => !old?.items.some((o: any) => o.number === x.number))] : p.items;
      this[kind] = { ...p, items } as any;
    } catch (e) {
      if (repo === this.name) this.trouble[kind] = String(e);
    }
    this.loading[kind] = false;
  }
  async reload() {
    const repo = this.name;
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
    this.pulls = this.issues = this.page = this.issue = this.files = null;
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
  go(view: View) { this.view = view; this.marked = []; }
  show(kind: 'pulls' | 'issues', state: string) { this.shown[kind] = state; this[kind] = null; this.marked = []; this.load(kind); }
  mark(n: number) { this.marked = this.marked.includes(n) ? this.marked.filter((x) => x !== n) : [...this.marked, n]; }

  // ---- one of them

  async openPull(number: number, again = false) {
    if (!again && this.sel.pulls === number && this.page?.pull.number === number) return;
    this.sel.pulls = number;
    const repo = this.name, mine = () => repo === this.name && this.sel.pulls === number;
    if (this.page?.pull.number !== number) { this.page = null; this.files = null; this.wires = []; this.goto = null; }
    this.pageTrouble = this.diffTrouble = '';
    try {
      const page = await invoke<PullPage>('pull', { repo, number });
      if (!mine()) return;
      this.page = page;
      const i = this.pulls?.items.findIndex((p) => p.number === number) ?? -1;
      if (i >= 0) this.pulls!.items[i] = page.pull;
      const d = await invoke<{ files: DiffFile[]; wires: Wire[] }>('pull_diff', { repo, page });
      if (mine()) { this.files = d.files; this.wires = d.wires; }
    } catch (e) {
      if (mine()) this.page ? (this.diffTrouble = String(e)) : (this.pageTrouble = String(e));
    }
  }
  async openIssue(number: number, again = false) {
    if (!again && this.sel.issues === number && this.issue?.issue.number === number) return;
    this.sel.issues = number;
    const repo = this.name, mine = () => repo === this.name && this.sel.issues === number;
    if (this.issue?.issue.number !== number) this.issue = null;
    this.pageTrouble = '';
    try {
      const page = await invoke<IssuePage>('issue', { repo, number });
      if (!mine()) return;
      this.issue = page;
      const i = this.issues?.items.findIndex((p) => p.number === number) ?? -1;
      if (i >= 0) this.issues!.items[i] = page.issue;
    } catch (e) {
      if (mine()) this.pageTrouble = String(e);
    }
  }
  /** After something was sent: the page as GitHub has it now, and the lists. */
  async after(kind: 'pulls' | 'issues', n: number) {
    await (kind === 'pulls' ? this.openPull(n, true) : this.openIssue(n, true));
    this.load(kind);
  }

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
