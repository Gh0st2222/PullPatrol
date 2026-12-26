//! Everything the interface can ask for, and the jobs that run behind it.

use crate::diff::{self, File};
use crate::gh::{self, Issue, IssuePage, Page, Pull, PullPage, Repo, Slug};
use crate::mirror::{Mirror, Range};
use crate::post::{self, Remark};
use crate::proc::git;
use crate::review::{self, Choice, Finding, Material, Review, Sent, State, Weight};
use crate::store::{self, Book, Choices, Key};
use crate::triage::{self, Triage};
use crate::tripwire::{self, Wire};
use crate::work::{self, Stage, Work};
use crate::{media, rules};
use anyhow::{anyhow, bail, ensure};
use ghost_core::config::Mode;
use ghost_core::engine::{Event, Kind};
use ghost_core::util::now_ms;
use ghost_core::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, Semaphore};
use tokio_util::sync::CancellationToken;

/// Something changed that the interface shows.
#[derive(Serialize, Clone, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum News {
    Review { review: Box<Review> },
    Triage { triage: Box<Triage> },
    Work { work: Box<Work> },
    WorkGone { id: String },
    /// From an agent that works on an issue.
    Agent { event: Box<Event> },
}

type Sink = Arc<dyn Fn(News) + Send + Sync>;

/// What ended, for the job that waits for it.
#[derive(Default)]
struct Ends(Mutex<HashMap<String, mpsc::UnboundedSender<bool>>>);

pub struct Patrol {
    pub engine: Arc<Engine>,
    book: Mutex<Book>,
    reviews: Mutex<BTreeMap<String, Review>>,
    triages: Mutex<BTreeMap<Key, Triage>>,
    works: Mutex<BTreeMap<String, Work>>,
    /// Running jobs by the id of what they work on.
    cancels: Mutex<HashMap<String, CancellationToken>>,
    ends: Arc<Ends>,
    review_seats: Arc<Semaphore>,
    agent_seats: Arc<Semaphore>,
    /// Diffs that were looked at, by repository and commits.
    diffs: Mutex<Vec<(String, Arc<Vec<File>>)>>,
    /// Open issues as last seen, to find doubles.
    issues: Mutex<HashMap<String, Vec<Issue>>>,
    sink: Sink,
}

/// How issues are claimed.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Claim {
    pub numbers: Vec<u64>,
    /// Assign the issue to the account on GitHub.
    pub assign: bool,
    /// Say in a comment that somebody works on it.
    pub tell: bool,
    pub note: String,
    /// "ask" or "auto"
    pub mode: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Reply {
    pub choice: Choice,
    pub body: String,
    pub remarks: Vec<Remark>,
    /// The commit the user looked at.
    pub head: String,
}

const SIGNED: &str = "\n\n<sub>Written with the help of an AI in <a href=\"https://github.com/Gh0st2222/PullPatrol\">PullPatrol</a></sub>";

impl Patrol {
    pub fn new(sink: Sink) -> Arc<Self> {
        let ends: Arc<Ends> = Default::default();
        let (out, over) = (sink.clone(), ends.clone());
        let engine = Engine::new(Arc::new(move |e: Event| {
            if let Kind::Ended { ok } = &e.kind {
                if let Some(tx) = over.0.lock().unwrap().get(&e.session) {
                    let _ = tx.send(*ok);
                }
            }
            // Frames and thoughts come many times a second, and nobody looks at them here.
            if !matches!(e.kind, Kind::Browser { .. } | Kind::ScreenFrame { .. } | Kind::Reasoning { .. } | Kind::Windows { .. } | Kind::Screen { .. } | Kind::Output { .. } | Kind::Writing { .. }) {
                out(News::Agent { event: Box::new(e) });
            }
        }));
        let book = Book::load();
        let (r, a) = (book.choices.reviews.clamp(1, 8), book.choices.agents.clamp(1, 8));
        Arc::new(Self {
            engine,
            book: Mutex::new(book),
            reviews: Mutex::new(store::reviews()),
            triages: Mutex::new(store::triages()),
            works: Mutex::new(store::works()),
            cancels: Default::default(),
            ends,
            review_seats: Arc::new(Semaphore::new(r)),
            agent_seats: Arc::new(Semaphore::new(a)),
            diffs: Default::default(),
            issues: Default::default(),
            sink,
        })
    }

    // ---- what is remembered

    pub fn book(&self) -> Book {
        self.book.lock().unwrap().clone()
    }
    pub fn choices(&self) -> Choices {
        self.book.lock().unwrap().choices.clone()
    }
    pub fn set_choices(&self, mut c: Choices) -> anyhow::Result<()> {
        (c.reviews, c.agents) = (c.reviews.clamp(1, 8), c.agents.clamp(1, 8));
        let mut b = self.book.lock().unwrap();
        for (seats, old, new) in [(&self.review_seats, b.choices.reviews, c.reviews), (&self.agent_seats, b.choices.agents, c.agents)] {
            if new > old {
                seats.add_permits(new - old);
            } else if old > new {
                // Seats in use are taken away when they become free.
                let (s, n) = (seats.clone(), (old - new) as u32);
                tokio::spawn(async move { if let Ok(p) = s.acquire_many(n).await { p.forget() } });
            }
        }
        b.choices = c;
        b.save()
    }
    fn keep_repo(&self, r: Repo) -> anyhow::Result<()> {
        let mut b = self.book.lock().unwrap();
        match b.repos.iter_mut().find(|x| x.name.eq_ignore_ascii_case(&r.name)) {
            Some(x) => *x = r,
            None => b.repos.push(r),
        }
        b.save()
    }
    pub async fn add_repo(&self, name: &str) -> anyhow::Result<Repo> {
        let r = gh::repo(&Slug::parse(name)?).await?;
        self.keep_repo(r.clone())?;
        self.open_repo(&r.name)?;
        // Cloned ahead, so that the first review doesn't have to wait for it.
        let m = Mirror::at(&Slug::parse(&r.name)?);
        tokio::spawn(async move { m.ready().await });
        Ok(r)
    }
    pub async fn refresh_repo(&self, name: &str) -> anyhow::Result<Repo> {
        let r = gh::repo(&Slug::parse(name)?).await?;
        self.keep_repo(r.clone())?;
        Ok(r)
    }
    pub fn open_repo(&self, name: &str) -> anyhow::Result<()> {
        let mut b = self.book.lock().unwrap();
        b.open = name.into();
        b.save()
    }
    pub fn remove_repo(&self, name: &str) -> anyhow::Result<()> {
        ensure!(!self.works.lock().unwrap().values().any(|w| w.repo.eq_ignore_ascii_case(name) && w.busy()), "Agents still work on issues of this repository. Stop them first.");
        let mut b = self.book.lock().unwrap();
        b.repos.retain(|r| !r.name.eq_ignore_ascii_case(name));
        if b.open.eq_ignore_ascii_case(name) {
            b.open = b.repos.first().map(|r| r.name.clone()).unwrap_or_default();
        }
        b.save()
    }
    async fn repo(&self, slug: &Slug) -> anyhow::Result<Repo> {
        let name = slug.to_string();
        let known = self.book.lock().unwrap().repos.iter().find(|r| r.name.eq_ignore_ascii_case(&name)).cloned();
        match known {
            Some(r) => Ok(r),
            None => gh::repo(slug).await,
        }
    }

    /// The newest review of a pull request.
    pub fn review_of(&self, repo: &str, number: u64) -> Option<Review> {
        self.reviews.lock().unwrap().values().filter(|r| r.number == number && r.repo == repo && r.work.is_empty()).max_by_key(|r| r.started).cloned()
    }
    pub fn review(&self, id: &str) -> Option<Review> {
        self.reviews.lock().unwrap().get(id).cloned()
    }
    pub fn reviews_in(&self, repo: &str) -> Vec<Review> {
        self.reviews.lock().unwrap().values().filter(|r| r.repo == repo).cloned().collect()
    }
    pub fn triages_in(&self, repo: &str) -> Vec<Triage> {
        self.triages.lock().unwrap().values().filter(|t| t.repo == repo).cloned().collect()
    }
    pub fn works(&self) -> Vec<Work> {
        let mut w: Vec<Work> = self.works.lock().unwrap().values().cloned().collect();
        w.sort_by_key(|w| std::cmp::Reverse(w.created));
        w
    }
    pub fn work(&self, id: &str) -> anyhow::Result<Work> {
        self.works.lock().unwrap().get(id).cloned().ok_or_else(|| anyhow!("This work isn't there any more."))
    }
    /// How many jobs run now.
    pub fn running(&self) -> usize {
        self.cancels.lock().unwrap().len()
    }

    fn tell_review(&self, r: &Review) {
        self.reviews.lock().unwrap().insert(r.id.clone(), r.clone());
        (self.sink)(News::Review { review: Box::new(r.clone()) });
    }
    fn tell_triage(&self, t: &Triage) {
        self.triages.lock().unwrap().insert((t.repo.clone(), t.number), t.clone());
        (self.sink)(News::Triage { triage: Box::new(t.clone()) });
    }
    /// Changes the work, saves it and shows it.
    fn change_work(&self, id: &str, f: impl FnOnce(&mut Work)) -> anyhow::Result<Work> {
        let w = {
            let mut all = self.works.lock().unwrap();
            let w = all.get_mut(id).ok_or_else(|| anyhow!("This work isn't there any more."))?;
            f(w);
            w.updated = now_ms();
            w.clone()
        };
        store::save_work(&w)?;
        (self.sink)(News::Work { work: Box::new(w.clone()) });
        Ok(w)
    }

    // ---- reading GitHub

    pub async fn pulls(&self, slug: &Slug, state: &str, after: Option<&str>) -> anyhow::Result<Page<Pull>> {
        gh::pulls(slug, state, after).await
    }
    pub async fn issues(&self, slug: &Slug, state: &str, after: Option<&str>) -> anyhow::Result<Page<Issue>> {
        let p = gh::issues(slug, state, after).await?;
        if state == "open" {
            let mut all = self.issues.lock().unwrap();
            let known = all.entry(slug.to_string()).or_default();
            if after.is_none() {
                known.clear();
            }
            known.extend(p.items.iter().cloned());
        }
        Ok(p)
    }
    pub async fn pull_page(&self, slug: &Slug, number: u64) -> anyhow::Result<PullPage> {
        gh::pull_page(slug, number).await
    }

    /// The diff of a pull request. The local clone is quickest when it has the commits. Otherwise GitHub is asked, so nobody waits for a clone.
    pub async fn pull_diff(&self, slug: &Slug, number: u64, base: &str, head: &str) -> anyhow::Result<Arc<Vec<File>>> {
        let key = format!("{slug}#{number}@{head}");
        if let Some(d) = self.cached(&key) {
            return Ok(d);
        }
        let m = Mirror::at(slug);
        let onto = format!("refs/remotes/origin/{base}");
        let files = if m.has(head).await && m.commit(&onto).await.is_ok() {
            m.diff(&m.range(&onto, head).await?).await?
        } else {
            match gh::raw(&format!("repos/{slug}/pulls/{number}"), "application/vnd.github.diff").await {
                Ok(b) => diff::parse(&String::from_utf8_lossy(&b)),
                // GitHub gives out no diff above a certain size.
                Err(_) => m.diff(&m.pull(number, base).await?).await?,
            }
        };
        Ok(self.remember(key, files))
    }
    fn cached(&self, key: &str) -> Option<Arc<Vec<File>>> {
        self.diffs.lock().unwrap().iter().find(|(k, _)| k == key).map(|(_, d)| d.clone())
    }
    fn remember(&self, key: String, files: Vec<File>) -> Arc<Vec<File>> {
        let d = Arc::new(files);
        let mut all = self.diffs.lock().unwrap();
        all.retain(|(k, _)| *k != key);
        all.push((key, d.clone()));
        let n = all.len();
        all.drain(..n.saturating_sub(24));
        d
    }
    pub fn wires(&self, files: &[File], page: &PullPage) -> Vec<Wire> {
        tripwire::look(files, &format!("{}\n{}", page.pull.title, page.text))
    }

    /// A file at a commit, for the viewer.
    pub async fn blob(&self, slug: &Slug, sha: &str, path: &str) -> anyhow::Result<Vec<u8>> {
        let m = Mirror::at(slug);
        if m.has(sha).await {
            return m.file(sha, path).await?.ok_or_else(|| anyhow!("The file isn't in this version."));
        }
        ensure!(sha.len() >= 7 && sha.bytes().all(|b| b.is_ascii_hexdigit()), "This isn't a commit.");
        let path: String = crate::mirror::clean(path)?.bytes().map(|b| if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
        gh::raw(&format!("repos/{slug}/contents/{path}?ref={sha}"), "application/vnd.github.raw").await
    }

    // ---- reviews

    fn model(&self, wanted: &str) -> anyhow::Result<String> {
        let s = self.engine.settings();
        ensure!(s.ready(), "No AI service is connected yet. Open Settings and connect one.");
        let m = s.full(if wanted.is_empty() { &s.model } else { wanted });
        ensure!(m.split_once(':').is_some_and(|(of, _)| s.usable(of)), "The model {m} comes from a service that isn't connected. Choose another one in Settings.");
        Ok(m)
    }

    fn begin(&self, id: &str) -> CancellationToken {
        let c = CancellationToken::new();
        self.cancels.lock().unwrap().insert(id.into(), c.clone());
        c
    }
    fn end(&self, id: &str) {
        self.cancels.lock().unwrap().remove(id);
    }
    /// Stops a review, a triage or an agent.
    pub fn stop(&self, id: &str) {
        if let Some(c) = self.cancels.lock().unwrap().get(id) {
            c.cancel();
        }
        if let Ok(w) = self.work(id) {
            self.engine.stop(&w.session);
        }
    }
    pub fn stop_all(&self) {
        self.cancels.lock().unwrap().values().for_each(CancellationToken::cancel);
        self.engine.stop_all();
    }

    /// Starts a review of a pull request and returns at once.
    pub fn start_review(self: &Arc<Self>, slug: &Slug, number: u64, title: &str, wish: &str) -> anyhow::Result<Review> {
        let model = self.model(&self.choices().review_model)?;
        let repo = slug.to_string();
        let old = self.review_of(&repo, number);
        if let Some(r) = old.as_ref().filter(|r| r.state == State::Running) {
            return Ok(r.clone());
        }
        let mut r = Review::new(&repo, number, title, &model);
        r.step = "Waiting for its turn".into();
        self.tell_review(&r);
        let cancel = self.begin(&r.id);
        let (me, slug, r2, wish) = (self.clone(), slug.clone(), r.clone(), wish.to_string());
        tokio::spawn(async move {
            let id = r2.id.clone();
            let done = me.review_pull(&slug, r2, &wish, cancel).await;
            me.end(&id);
            // A review that didn't get anywhere doesn't replace one that did.
            if done.state == State::Done {
                let gone: Vec<String> = me.reviews.lock().unwrap().values().filter(|x| x.number == number && x.repo == done.repo && x.work.is_empty() && x.id != done.id).map(|x| x.id.clone()).collect();
                for g in gone {
                    me.reviews.lock().unwrap().remove(&g);
                    store::drop_review(&g);
                }
            }
            let _ = store::save_review(&done);
        });
        Ok(r)
    }

    async fn review_pull(self: &Arc<Self>, slug: &Slug, mut r: Review, wish: &str, cancel: CancellationToken) -> Review {
        let seat = tokio::select! { s = self.review_seats.clone().acquire_owned() => s.ok(), _ = cancel.cancelled() => None };
        let begin = async {
            ensure!(seat.is_some(), "Stopped.");
            r.step = "Fetching the change".into();
            self.tell_review(&r);
            let page = gh::pull_page(slug, r.number).await?;
            let m = Mirror::at(slug);
            let range = tokio::select! { x = m.pull(r.number, &page.pull.base) => x?, _ = cancel.cancelled() => bail!("Stopped.") };
            let see = self.choices().pictures && self.engine.model(&r.model).vision;
            let pictures = if see { media::for_model(&page.html, slug).await } else { vec![] };
            let p = page.pull;
            let material = Material { title: p.title, description: page.text, author: p.author, newcomer: p.newcomer, said: page.said, closes: page.closes, failing: page.checks.into_iter().filter(|c| c.state == "bad").map(|c| c.name).collect(), pictures, wish: wish.into() };
            anyhow::Ok((m, range, material))
        };
        match begin.await {
            Ok((m, range, material)) => review::run(review::Job { engine: &self.engine, mirror: &m, range, material, cancel, tell: &|r| self.tell_review(r) }, r).await,
            Err(e) => {
                (r.state, r.error) = if cancel.is_cancelled() { (State::Stopped, String::new()) } else { (State::Failed, e.to_string()) };
                r.axes.iter_mut().for_each(|a| a.state = State::Stopped);
                (r.finished, r.step) = (now_ms(), String::new());
                self.tell_review(&r);
                r
            }
        }
    }

    // ---- issues

    pub fn start_triage(self: &Arc<Self>, slug: &Slug, number: u64) -> anyhow::Result<()> {
        let model = self.model(&self.choices().review_model)?;
        let key = (slug.to_string(), number);
        if self.triages.lock().unwrap().get(&key).is_some_and(|t| t.state == State::Running) {
            return Ok(());
        }
        let mut t = Triage::new(&key.0, &Issue { number, ..Default::default() }, &model);
        t.step = "Waiting for its turn".into();
        let cancel = self.begin(&t.id);
        let before = self.triages.lock().unwrap().get(&key).cloned();
        if let Some(b) = &before {
            t.title.clone_from(&b.title);
        }
        self.tell_triage(&t);
        let (me, slug) = (self.clone(), slug.clone());
        tokio::spawn(async move {
            let id = t.id.clone();
            let done = me.triage(&slug, t, cancel).await;
            me.end(&id);
            let _ = store::save_triage(&done);
        });
        Ok(())
    }

    async fn triage(self: &Arc<Self>, slug: &Slug, mut t: Triage, cancel: CancellationToken) -> Triage {
        let seat = tokio::select! { s = self.review_seats.clone().acquire_owned() => s.ok(), _ = cancel.cancelled() => None };
        let begin = async {
            ensure!(seat.is_some(), "Stopped.");
            let page = gh::issue_page(slug, t.number).await?;
            let see = self.choices().pictures && self.engine.model(&t.model).vision;
            let pictures = if see { media::for_model(&page.html, slug).await } else { vec![] };
            anyhow::Ok((self.repo(slug).await?, page, pictures))
        };
        match begin.await {
            Ok((repo, page, pictures)) => {
                (t.title, t.seen, t.step) = (page.issue.title.clone(), page.issue.updated.clone(), "Reading the issue".into());
                self.tell_triage(&t);
                let others = self.issues.lock().unwrap().get(&slug.to_string()).cloned().unwrap_or_default();
                triage::run(triage::Job { engine: &self.engine, mirror: &Mirror::at(slug), page: &page, labels: &repo.labels, others: &others, branch: &repo.branch, pictures, cancel, tell: &|t| self.tell_triage(t) }, t).await
            }
            Err(e) => {
                (t.state, t.error) = if cancel.is_cancelled() { (State::Stopped, String::new()) } else { (State::Failed, e.to_string()) };
                (t.finished, t.step) = (now_ms(), String::new());
                self.tell_triage(&t);
                t
            }
        }
    }

    // ---- claimed issues

    /// Starts an agent for each issue. Returns what was started.
    pub async fn claim(self: &Arc<Self>, slug: &Slug, c: Claim) -> anyhow::Result<Vec<Work>> {
        ensure!(!c.numbers.is_empty(), "Choose an issue first.");
        ensure!(c.numbers.len() <= 20, "Claim at most 20 issues at once.");
        let model = self.model(&self.choices().work_model)?;
        let repo = self.repo(slug).await?;
        let mut out = vec![];
        for n in &c.numbers {
            let name = slug.to_string();
            if self.works.lock().unwrap().values().any(|w| w.repo == name && w.issue == *n && !matches!(w.stage, Stage::Opened | Stage::Nothing)) {
                ensure!(c.numbers.len() > 1, "An agent already has this issue. You find it under Agents.");
                continue;
            }
            let page = gh::issue_page(slug, *n).await?;
            let t = self.triages.lock().unwrap().get(&(name.clone(), *n)).cloned();
            let labelled = page.issue.labels.iter().any(|l| ["feature", "enhancement", "request", "idea"].iter().any(|w| l.name.to_lowercase().contains(w)));
            let feature = t.as_ref().filter(|t| t.state == State::Done).map_or(labelled, |t| t.kind == "feature");
            let mut w = Work::new(&name, &page, feature, &model);
            w.base = repo.branch.clone();
            self.works.lock().unwrap().insert(w.id.clone(), w.clone());
            let w = self.change_work(&w.id, |_| {})?;
            let cancel = self.begin(&w.id);
            let (me, slug, c, repo, id) = (self.clone(), slug.clone(), c.clone(), repo.clone(), w.id.clone());
            tokio::spawn(async move {
                let seat = tokio::select! { s = me.agent_seats.clone().acquire_owned() => s.ok(), _ = cancel.cancelled() => None };
                let done = async {
                    ensure!(seat.is_some(), "Stopped.");
                    let first = me.prepare(&slug, &id, &page, t.as_ref(), &c, &repo).await?;
                    me.drive(&slug, &id, first, &cancel).await
                };
                me.close_work(&id, done.await, &cancel);
            });
            out.push(w);
        }
        ensure!(!out.is_empty(), "Agents already have all of these issues. You find them under Agents.");
        Ok(out)
    }

    fn close_work(&self, id: &str, done: anyhow::Result<()>, cancel: &CancellationToken) {
        self.end(id);
        if let Err(e) = done {
            let _ = self.change_work(id, |w| {
                (w.stage, w.error) = if cancel.is_cancelled() { (Stage::Stopped, String::new()) } else { (Stage::Failed, e.to_string()) };
            });
        }
    }

    /// Makes the copy and the session. Returns the first message for the agent.
    async fn prepare(&self, slug: &Slug, id: &str, page: &IssuePage, t: Option<&Triage>, c: &Claim, repo: &Repo) -> anyhow::Result<String> {
        let w = self.change_work(id, |w| w.stage = Stage::Preparing)?;
        let m = Mirror::at(slug);
        let from = m.branch(&w.base).await?;
        let dir = w.folder().join(&slug.name);
        let branch = m.copy(&dir, &w.branch_name(), &from).await?;
        let mut notes = vec![];
        // Only after the copy exists, so nobody is told about work that can't begin.
        if c.assign {
            if let Err(e) = post::assign(slug, w.issue, &repo.viewer).await {
                notes.push(format!("The issue couldn't be assigned to you: {e}"));
            }
        }
        if c.tell {
            if let Err(e) = post::comment(slug, w.issue, "I'm working on this.").await {
                notes.push(format!("The comment couldn't be posted: {e}"));
            }
        }
        let live = self.engine.create(&dir, Some(match c.mode.as_str() { "ask" => Mode::Ask, _ => Mode::Auto }))?;
        self.engine.change_meta(&live.id, |x| x.model = w.model.clone())?;
        let w = self.change_work(id, |w| {
            (w.dir, w.branch, w.from, w.session, w.notes) = (dir.to_string_lossy().into(), branch, from.clone(), live.id.clone(), notes);
        })?;
        let rules = rules::read(&m, &from, &[]).await?;
        Ok(work::task(&w, page, t.filter(|t| t.state == State::Done), &rules, &c.note))
    }

    /// Lets the agent work, commits what it did, and has it reviewed. Goes around again when the reviewers confirm a blocker.
    async fn drive(self: &Arc<Self>, slug: &Slug, id: &str, mut message: String, cancel: &CancellationToken) -> anyhow::Result<()> {
        let mut refused = false;
        loop {
            let w = self.change_work(id, |w| {
                w.stage = Stage::Working;
                w.error.clear();
            })?;
            self.wait_for_agent(&w, std::mem::take(&mut message), cancel).await?;
            // Read again: the title comes from the report that was just written.
            if let Err(e) = commit(&self.work(id)?).await {
                // Usually a hook of the project that found something. The agent can repair that, once.
                ensure!(!refused, "The changes couldn't be committed. {e}");
                refused = true;
                message = format!("Your changes couldn't be committed. This is what Git said:\n\n{e}\n\nFix what it complains about, then write your report again.");
                continue;
            }
            let m = Mirror { slug: slug.clone(), dir: PathBuf::from(&w.dir) };
            let range = Range { onto: w.from.clone(), base: w.from.clone(), head: m.commit("HEAD").await? };
            let files = m.diff(&range).await?;
            let w = self.change_work(id, |w| {
                (w.files, w.added, w.removed) = (files.iter().map(|f| f.path.clone()).collect(), files.iter().map(|f| f.added).sum(), files.iter().map(|f| f.removed).sum());
                w.head.clone_from(&range.head);
                w.review.clear();
                w.stage = if files.is_empty() { Stage::Nothing } else if self.choices().self_review { Stage::Checking } else { Stage::Ready };
            })?;
            if w.stage != Stage::Checking {
                return Ok(());
            }
            let r = self.review_work(&w, &m, range, cancel).await?;
            ensure!(!cancel.is_cancelled(), "Stopped.");
            let blocked = r.findings.iter().any(|f| f.status == "confirmed" && f.weight == Weight::Blocker);
            match review::to_fix(&r).filter(|_| blocked && w.rounds == 0 && self.choices().send_back) {
                Some(list) => {
                    self.change_work(id, |w| w.rounds += 1)?;
                    message = format!("Three reviewers have looked at your change, and a fourth has checked what they found. This is what is left:\n\n{list}\n\nLook at each point in the code. Fix what is right, with a test where that makes sense. If a point is wrong, leave the code and say why. Then run the checks again and write your whole report again, for the change as it is now.");
                }
                None => {
                    self.change_work(id, |w| w.stage = Stage::Ready)?;
                    return Ok(());
                }
            }
        }
    }

    async fn wait_for_agent(self: &Arc<Self>, w: &Work, message: String, cancel: &CancellationToken) -> anyhow::Result<()> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        self.ends.0.lock().unwrap().insert(w.session.clone(), tx);
        let live = self.engine.open(&w.session)?;
        let work = async {
            self.engine.send(&w.session, message, vec![])?;
            let mut ok = rx.recv().await.unwrap_or(false);
            // The agent can stop talking while a long test run goes on, and is woken when that ends.
            let since = Instant::now();
            while ok && !cancel.is_cancelled() && live.processes().iter().any(|p| p["running"] == true) && since.elapsed() < Duration::from_secs(1800) {
                match tokio::time::timeout(Duration::from_secs(5), rx.recv()).await {
                    Ok(Some(o)) => ok = o,
                    Ok(None) => break,
                    Err(_) => {}
                }
            }
            anyhow::Ok(ok)
        };
        let done = tokio::select! {
            r = work => r,
            _ = cancel.cancelled() => Err(anyhow!("Stopped.")),
        };
        self.ends.0.lock().unwrap().remove(&w.session);
        if cancel.is_cancelled() {
            self.engine.stop(&w.session);
        }
        let _ = self.engine.clear_jobs(&w.session);
        let (entries, cost) = live.peek(|s| (s.entries.clone(), s.meta.total.cost));
        self.change_work(&w.id, |w| {
            w.read_log(&entries);
            w.cost = cost;
        })?;
        ensure!(!cancel.is_cancelled(), "Stopped.");
        if !done? {
            let why = entries.iter().rev().find_map(|e| if let ghost_core::Entry::Error { text, .. } = e { Some(text.clone()) } else { None });
            bail!("{}", why.unwrap_or_else(|| "The agent stopped before it was done.".into()));
        }
        Ok(())
    }

    async fn review_work(self: &Arc<Self>, w: &Work, m: &Mirror, range: Range, cancel: &CancellationToken) -> anyhow::Result<Review> {
        let model = self.model(&self.choices().review_model)?;
        let mut r = Review::new(&w.repo, 0, &w.title, &model);
        r.work.clone_from(&w.id);
        self.tell_review(&r);
        self.change_work(&w.id, |x| x.review.clone_from(&r.id))?;
        let page = gh::issue_page(&Slug::parse(&w.repo)?, w.issue).await?;
        let material = Material {
            title: w.pr_title.clone(),
            description: w.pr_body.clone(),
            author: "an AI agent".into(),
            newcomer: false,
            said: vec![],
            closes: vec![gh::Linked { number: w.issue, title: page.issue.title, text: page.text }],
            failing: vec![],
            pictures: vec![],
            wish: format!("An AI agent wrote this. Its report may claim more than is true. These commands really ran:\n{}", w.ran.iter().rev().take(25).rev().map(|r| format!("- {} ({})", ghost_core::util::clip(r.command.lines().next().unwrap_or(""), 160), if r.ok { "worked" } else { "failed" })).collect::<Vec<_>>().join("\n")),
        };
        let done = review::run(review::Job { engine: &self.engine, mirror: m, range, material, cancel: cancel.clone(), tell: &|r| self.tell_review(r) }, r).await;
        let old: Vec<String> = self.reviews.lock().unwrap().values().filter(|x| x.work == w.id && x.id != done.id).map(|x| x.id.clone()).collect();
        for g in old {
            self.reviews.lock().unwrap().remove(&g);
            store::drop_review(&g);
        }
        store::save_review(&done)?;
        Ok(done)
    }

    /// Sends the agent back to work with a note, or lets it go on after it was stopped.
    pub fn send_back(self: &Arc<Self>, id: &str, note: &str) -> anyhow::Result<()> {
        let w = self.work(id)?;
        ensure!(w.stage != Stage::Opened, "The pull request is open already.");
        if w.stage == Stage::Working {
            // It reads the note before its next step.
            return self.engine.send(&w.session, note.into(), vec![]);
        }
        ensure!(!w.busy(), "This work is still being checked. Wait until that is done.");
        ensure!(!w.session.is_empty() && PathBuf::from(&w.dir).is_dir(), "This work never got its copy of the repository. Throw it away and claim the issue again.");
        self.model(&w.model)?;
        let cancel = self.begin(id);
        let message = if note.trim().is_empty() { "Go on where you stopped. Look at the state of the files first. At the end, write your whole report again.".into() } else { format!("The maintainer looked at your work and says:\n\n{}\n\nChange what is needed, run the checks again, and write your whole report again for the change as it is then.", note.trim()) };
        let (me, id, slug) = (self.clone(), id.to_string(), Slug::parse(&w.repo)?);
        self.change_work(&id, |w| (w.stage, w.error) = (Stage::Queued, String::new()))?;
        tokio::spawn(async move {
            let seat = tokio::select! { s = me.agent_seats.clone().acquire_owned() => s.ok(), _ = cancel.cancelled() => None };
            let done = async {
                ensure!(seat.is_some(), "Stopped.");
                me.drive(&slug, &id, message, &cancel).await
            };
            me.close_work(&id, done.await, &cancel);
        });
        Ok(())
    }

    pub async fn work_diff(&self, id: &str) -> anyhow::Result<Arc<Vec<File>>> {
        let w = self.work(id)?;
        ensure!(!w.dir.is_empty(), "There is nothing to see yet.");
        let m = Mirror { slug: Slug::parse(&w.repo)?, dir: PathBuf::from(&w.dir) };
        Ok(Arc::new(m.diff(&Range { onto: w.from.clone(), base: w.from.clone(), head: m.commit("HEAD").await? }).await?))
    }

    pub async fn open_pull(&self, id: &str, title: &str, body: &str, draft: bool) -> anyhow::Result<Work> {
        let w = self.work(id)?;
        ensure!(!w.busy(), "The agent is still at work.");
        ensure!(w.pr_number == 0, "The pull request is open already.");
        ensure!(!w.files.is_empty(), "There is no change to send.");
        let slug = Slug::parse(&w.repo)?;
        let repo = self.repo(&slug).await?;
        let body = self.signed(body);
        let offer = post::Offer { dir: &PathBuf::from(&w.dir), branch: &w.branch, base: &w.base, title, body: &body, draft, fork_of: (!repo.can_push()).then_some(repo.viewer.as_str()) };
        let (number, url) = post::offer(&slug, offer).await?;
        self.change_work(id, |w| {
            (w.pr_title, w.pr_number, w.pr_url, w.stage) = (title.trim().into(), number, url, Stage::Opened);
            w.error.clear();
        })
    }

    /// Takes the work and its copy away. A branch that was pushed stays on GitHub.
    pub async fn discard(&self, id: &str) -> anyhow::Result<()> {
        let w = self.work(id)?;
        self.stop(id);
        for _ in 0..100 {
            if !self.cancels.lock().unwrap().contains_key(id) && !self.engine.open(&w.session).is_ok_and(|l| l.is_running()) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        if !w.session.is_empty() {
            let _ = self.engine.clear_jobs(&w.session);
        }
        if !w.dir.is_empty() {
            Mirror::at(&Slug::parse(&w.repo)?).drop_copy(&PathBuf::from(&w.dir), &w.branch).await?;
        }
        if !w.session.is_empty() {
            let _ = self.engine.delete(&w.session, false).await;
        }
        let _ = std::fs::remove_dir_all(w.folder());
        let gone: Vec<String> = self.reviews.lock().unwrap().values().filter(|r| r.work == id).map(|r| r.id.clone()).collect();
        for g in gone {
            self.reviews.lock().unwrap().remove(&g);
            store::drop_review(&g);
        }
        self.works.lock().unwrap().remove(id);
        store::drop_work(id);
        (self.sink)(News::WorkGone { id: id.into() });
        Ok(())
    }

    // ---- sending to GitHub

    fn signed(&self, body: &str) -> String {
        let b = body.trim();
        if b.is_empty() || !self.choices().signature { b.into() } else { format!("{b}{SIGNED}") }
    }

    fn note_sent(&self, slug: &Slug, number: u64, what: &str, url: &str) {
        let sent = Sent { what: what.into(), at: now_ms(), url: url.into() };
        if let Some(mut r) = self.review_of(&slug.to_string(), number) {
            r.sent.push(sent.clone());
            self.tell_review(&r);
            let _ = store::save_review(&r);
        }
        let t = self.triages.lock().unwrap().get(&(slug.to_string(), number)).cloned();
        if let Some(mut t) = t {
            t.sent.push(sent);
            self.tell_triage(&t);
            let _ = store::save_triage(&t);
        }
    }

    /// The user's decision about a pull request.
    pub async fn reply(&self, slug: &Slug, number: u64, r: Reply) -> anyhow::Result<String> {
        // An approval may say nothing. Then nothing is added to it either.
        let body = self.signed(&r.body);
        if r.choice == Choice::Decline {
            let url = post::close(slug, number, &body, "").await?;
            self.note_sent(slug, number, "declined", &url);
            return Ok(url);
        }
        let files = if r.remarks.is_empty() { Default::default() } else { self.cached(&format!("{slug}#{number}@{}", r.head)).ok_or_else(|| anyhow!("Reload the pull request and try again."))? };
        let url = post::review(slug, number, &r.head, r.choice, &body, &r.remarks, &files).await?;
        self.note_sent(slug, number, match r.choice { Choice::Approve => "approved", Choice::RequestChanges => "changes", _ => "commented" }, &url);
        Ok(url)
    }
    pub async fn merge(&self, slug: &Slug, number: u64, head: &str, how: &str) -> anyhow::Result<()> {
        post::merge(slug, number, head, how).await?;
        self.note_sent(slug, number, "merged", "");
        Ok(())
    }
    pub async fn comment(&self, slug: &Slug, number: u64, body: &str) -> anyhow::Result<String> {
        let url = post::comment(slug, number, &self.signed(body)).await?;
        self.note_sent(slug, number, "commented", &url);
        Ok(url)
    }
    pub async fn close_issue(&self, slug: &Slug, number: u64, body: &str, reason: &str) -> anyhow::Result<()> {
        let url = post::close(slug, number, &self.signed(body), reason).await?;
        self.note_sent(slug, number, "closed", &url);
        Ok(())
    }

    /// Findings as remarks on lines.
    pub fn remark(f: &Finding) -> Value {
        let fix = if f.fix.is_empty() { String::new() } else { format!("\n\n{}", f.fix) };
        json!({"path": f.path, "line": f.line, "end": f.end, "text": format!("**{}**\n\n{}{fix}", f.title.trim_end_matches('.'), f.explain)})
    }

    /// Services the Ghost app has a key for and this one doesn't.
    pub fn from_ghost(&self) -> Vec<Value> {
        let s = self.engine.settings();
        ghost_core::services::known().filter(|k| !k.keyless && !s.usable(&k.id) && ghost_core::config::Settings::ghost_key(k).is_some()).map(|k| json!({"id": k.id, "name": k.name})).collect()
    }
    pub async fn take_from_ghost(&self, id: &str) -> anyhow::Result<String> {
        let service = ghost_core::services::find(id).ok_or_else(|| anyhow!("There is no such service."))?;
        let key = ghost_core::config::Settings::ghost_key(&service).ok_or_else(|| anyhow!("Ghost has no key for {}.", service.name))?;
        self.engine.connect(service, &key).await
    }
}

/// Commits what the agent changed. Nothing to commit is fine.
async fn commit(w: &Work) -> anyhow::Result<()> {
    let dir = PathBuf::from(&w.dir);
    git(&dir, &["add", "-A"]).await?;
    if git(&dir, &["status", "--porcelain"]).await?.trim().is_empty() {
        return Ok(());
    }
    let title = if w.pr_title.is_empty() { format!("Work on issue {}", w.issue) } else { w.pr_title.clone() };
    let r = crate::proc::run("git", Some(&dir), &["commit", "-q", "-m", &title], None, crate::proc::LONG).await?;
    if !r.ok && (r.err.contains("tell me who you are") || r.err.contains("empty ident")) {
        bail!("Git doesn't know who you are yet. Run these once in a terminal, with your own details: git config --global user.name \"Your Name\" and git config --global user.email \"you@example.com\".");
    }
    r.text().map(|_| ())
}
