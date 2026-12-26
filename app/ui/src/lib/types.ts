export type Grade = 'pass' | 'concerns' | 'fail';
export type State = 'waiting' | 'running' | 'done' | 'failed' | 'stopped';
export type Choice = 'approve' | 'request_changes' | 'comment' | 'decline';
export type Weight = 'note' | 'warning' | 'blocker';
export interface Label { name: string; color: string }
export interface Repo { name: string; about: string; private: boolean; branch: string; permission: string; viewer: string; merges: string[]; labels: Label[] }
export interface Pull { number: number; title: string; url: string; state: string; draft: boolean; author: string; avatar: string; newcomer: boolean; mine: boolean; branch: string; base: string; head: string; decision: string; conflicts: boolean; checks: string; added: number; removed: number; files: number; comments: number; labels: Label[]; created: string; updated: string }
export interface Issue { number: number; title: string; url: string; state: string; author: string; avatar: string; mine: boolean; labels: Label[]; assignees: string[]; comments: number; votes: number; pulls: number[]; created: string; updated: string }
export interface Page<T> { items: T[]; next: string | null; total: number }
export interface Said { author: string; avatar: string; role: string; kind: string; html: string; text: string; at: string; url: string; path: string; line: number }
export interface Check { name: string; state: string; url: string }
export interface PullPage { pull: Pull; html: string; text: string; said: Said[]; checks: Check[]; closes: { number: number; title: string; text: string }[]; commits: number }
export interface IssuePage { issue: Issue; html: string; text: string; said: Said[] }
export interface Wire { level: 'info' | 'caution' | 'danger'; title: string; explain: string; path: string; line: number }
export interface Line { kind: string; old: number; new: number; text: string }
export interface DiffFile { path: string; from: string; kind: string; added: number; removed: number; binary: boolean; mode: string; hunks: { around: string; lines: Line[] }[] }
export interface Axis { id: string; state: State; grade: Grade | null; headline: string; checked: string[]; step: string; steps: number; error: string }
export interface Finding { id: string; axis: string; weight: Weight; title: string; explain: string; path: string; line: number; end: number; fix: string; status: string; why: string }
export interface Brief { summary: string; adds: string[]; changes: string[]; removes: string[]; impact: string; try_it: string[]; mismatch: string }
export interface Sent { what: string; at: number; url: string }
export interface Usage { input: number; cached: number; output: number; cost: number }
export interface Review { id: string; repo: string; number: number; work: string; title: string; base: string; head: string; started: number; finished: number; model: string; state: State; step: string; error: string; axes: Axis[]; findings: Finding[]; wires: Wire[]; rules: { path: string; about: string }[]; brief: Brief | null; verdict: { choice: Choice; why: string; held: string } | null; draft: string; unread: string[]; files: number; usage: Usage; sent: Sent[] }
export interface Triage { id: string; repo: string; number: number; title: string; seen: string; started: number; finished: number; model: string; state: State; step: string; error: string; answers: { id: string; grade: Grade | null; why: string }[]; kind: string; summary: string; severity: string; effort: string; places: { path: string; line: number; why: string }[]; plan: string[]; missing: string[]; labels: string[]; twins: { number: number; title: string; why: string }[]; next: string; why: string; draft: string; usage: Usage; sent: Sent[] }
export type Stage = 'queued' | 'preparing' | 'working' | 'checking' | 'ready' | 'nothing' | 'failed' | 'stopped' | 'opened';
export interface Work { id: string; repo: string; issue: number; title: string; url: string; feature: boolean; stage: Stage; error: string; notes: string[]; dir: string; branch: string; base: string; from: string; head: string; session: string; model: string; report: string; ran: { about: string; command: string; ok: boolean; exit: number | null }[]; added: number; removed: number; files: string[]; review: string; rounds: number; pr_title: string; pr_body: string; pr_number: number; pr_url: string; cost: number; created: number; updated: number }
export interface Ask { id: string; call: string; kind: string; title: string; detail: string; reason: string; view: any; always: string }
export interface Call { id: string; name: string; args: string }
export interface Entry { type: string; id: string; ts: number; text?: string; auto?: boolean; calls?: Call[]; call_id?: string; name?: string; ok?: boolean; output?: string; view?: any }
export interface Choices { review_model: string; work_model: string; reviews: number; agents: number; self_review: boolean; send_back: boolean; assign: boolean; tell_issue: boolean; signature: boolean; pictures: boolean }
export interface Settings { ready: boolean; model: string; effort: string; theme: string; text_size: number; choices: Choices; ghost: { id: string; name: string }[] }
export interface Service { id: string; name: string; about: string; url: string; api: 'chat' | 'responses' | 'messages'; keys: string; keyless: boolean; connected: boolean; own: boolean }
export interface Model { id: string; name: string; context: number; vision: boolean; efforts: string[]; price_in: number; price_out: number; priced: boolean; featured: boolean }
export interface Account { gh: boolean; git: boolean; user: string | null; trouble: string | null }
/** A picture or a video to look at. `before` is the same file in its old version. */
export interface Shot { src: string; video: boolean; name: string; before?: string; url?: string; blob?: { sha: string; path: string } }
