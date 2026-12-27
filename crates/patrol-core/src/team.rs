//! People who look after the same repositories see what the others are doing, and use each other's reviews.
//!
//! There is no server. A team is a small private repository on GitHub that its people can write to, here called a room:
//!
//! - `people/<name>/<computer>.json`: what somebody is doing. Only that computer writes it.
//! - `claims/<repository>/<number>/<commit>.json`: somebody reviews this version. GitHub creates a file only once, so two people can't both get it.
//! - `reviews/<repository>/<number>/<commit>/<name>.json`: a finished review.
//! - `notes/<name>/<id>.json`: something that was handed over to somebody.
//!
//! Whatever comes from a room was written on another computer. It is read as data: cut to size, shown as text, and it never makes this program post or start anything.

use crate::gh::{self, Slug};
use crate::review::{Finding, Review, State};
use anyhow::{bail, ensure};
use base64::Engine as _;
use futures_util::future::join_all;
use ghost_core::config::write_atomic;
use ghost_core::history::Usage;
use ghost_core::util::{clip, home, id, now_ms};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

/// The name a new room gets.
pub const NAME: &str = "pullpatrol-team";
const MARK: &str = "pullpatrol.json";
/// The kind of files in the room. A later version that writes others counts up.
const FORMAT: u64 = 1;
const MINUTE: i64 = 60_000;
/// Somebody who works says so every few minutes. Without a word for this long, the program was closed or the computer is off.
const QUIET: i64 = 12 * MINUTE;
/// Larger files aren't read.
const LARGE: u64 = 1_500_000;

/// A team this computer belongs to, as it is kept in the settings.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Room {
    /// Its repository, "owner/name".
    pub name: String,
    /// The repositories whose work the user shares there.
    pub repos: Vec<String>,
}

impl Room {
    pub fn has(&self, repo: &str) -> bool {
        self.repos.iter().any(|r| r.eq_ignore_ascii_case(repo))
    }
}

/// Something somebody is doing.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Busy {
    pub id: String,
    /// "review" of a pull request, "issue" that is being looked into, or "agent" on an issue
    pub kind: String,
    pub repo: String,
    pub number: u64,
    pub title: String,
    pub head: String,
    /// "queue", "run", or the stage of an agent's work
    pub stage: String,
    pub since: i64,
    /// The pull request of an agent.
    pub pull: u64,
    /// Files an agent has changed.
    pub files: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Person {
    pub name: String,
    pub device: String,
    pub at: i64,
    pub busy: Vec<Busy>,
}

impl Person {
    /// What still counts. A review ends with the program, but an agent's work stays for days until somebody decides about it.
    fn current(mut self, seen: i64, now: i64) -> Self {
        let quiet = now - seen;
        self.at = seen;
        self.busy.retain(|b| quiet < if b.kind == "agent" && !matches!(b.stage.as_str(), "queued" | "preparing" | "working" | "checking") { 4 * 24 * 60 * MINUTE } else { QUIET });
        self
    }
}

/// Something handed over to somebody.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Note {
    pub id: String,
    pub from: String,
    pub to: String,
    /// "pull" or "issue"
    pub kind: String,
    pub repo: String,
    pub number: u64,
    pub title: String,
    pub text: String,
    pub at: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
struct Claim {
    id: String,
    by: String,
    device: String,
    at: i64,
}

/// A room as the window shows it.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Team {
    pub room: String,
    /// The user's own account.
    pub me: String,
    pub repos: Vec<String>,
    /// Everybody but this computer.
    pub people: Vec<Person>,
    pub notes: Vec<Note>,
    /// Why it couldn't be read the last time.
    pub trouble: String,
    pub at: i64,
}

#[derive(Default)]
struct Known {
    tag: String,
    /// Path and version of everything in the room.
    files: BTreeMap<String, String>,
    /// The versions that were read, and when a new one was first seen.
    read: HashMap<String, (String, i64)>,
    people: HashMap<String, Person>,
    notes: HashMap<String, Note>,
    trouble: String,
    at: i64,
    /// What this computer said last, and when.
    said: Option<(Vec<Busy>, i64)>,
    /// Claims of this computer, with their versions.
    claims: HashMap<String, String>,
}

/// What came of the wish to review something.
#[derive(Debug, PartialEq)]
pub enum Got {
    Mine,
    /// This teammate is reviewing the same version.
    Theirs(String),
    /// The room couldn't be asked. That doesn't keep anybody from working.
    Unknown,
}

#[derive(Default)]
pub struct Teams {
    known: Mutex<HashMap<String, Known>>,
    /// Reviews of others, by their id.
    reviews: Mutex<BTreeMap<String, Review>>,
}

enum Put {
    Done(String),
    /// Somebody else was there first.
    Taken,
}

fn path_of(room: &str, path: &str) -> String {
    format!("repos/{room}/contents/{}", gh::encode(path))
}

/// Writes a file. Without `sha` it has to be a new one.
async fn put(room: &str, path: &str, v: &impl Serialize, sha: Option<&str>) -> anyhow::Result<Put> {
    let text = base64::engine::general_purpose::STANDARD.encode(serde_json::to_vec(v)?);
    for turn in 0.. {
        let mut body = json!({"message": "PullPatrol", "content": text});
        if let Some(s) = sha {
            body["sha"] = json!(s);
        }
        match gh::rest("PUT", &path_of(room, path), Some(body)).await {
            Ok(v) => return Ok(Put::Done(gh::s(&v["content"]["sha"]))),
            Err(e) => {
                let why = e.to_string();
                if why.contains("wasn't supplied") || why.contains("does not match") {
                    return Ok(Put::Taken);
                }
                // Somebody wrote another file at the same moment. That is over in the next one.
                if turn >= 6 || !(why.contains("but expected") || why.contains("Conflict") || why.contains("HTTP 409")) {
                    return Err(e);
                }
                tokio::time::sleep(Duration::from_millis(150 + now_ms() as u64 % 400 + 150 * turn)).await;
            }
        }
    }
    unreachable!()
}

/// A file with its version, as it is right now. None if it isn't there.
async fn get<T: DeserializeOwned>(room: &str, path: &str) -> anyhow::Result<Option<(T, String)>> {
    let v = match gh::rest("GET", &path_of(room, path), None).await {
        Ok(v) => v,
        Err(e) if e.to_string().contains("Not Found") => return Ok(None),
        Err(e) => return Err(e),
    };
    let text: String = gh::s(&v["content"]).split_whitespace().collect();
    Ok(Some((serde_json::from_slice(&base64::engine::general_purpose::STANDARD.decode(text)?)?, gh::s(&v["sha"]))))
}

/// Writes a file, whatever is there.
async fn set(room: &str, path: &str, v: &impl Serialize, sha: Option<String>) -> anyhow::Result<String> {
    let mut sha = sha;
    for _ in 0..3 {
        match put(room, path, v, sha.as_deref()).await? {
            Put::Done(s) => return Ok(s),
            Put::Taken => sha = get::<Value>(room, path).await?.map(|(_, s)| s),
        }
    }
    bail!("The team's repository {room} keeps changing. PullPatrol tries again in a moment.")
}

async fn remove(room: &str, path: &str, sha: &str) -> anyhow::Result<()> {
    for turn in 0..5u64 {
        match gh::rest("DELETE", &path_of(room, path), Some(json!({"message": "PullPatrol", "sha": sha}))).await {
            Err(e) if e.to_string().contains("but expected") => tokio::time::sleep(Duration::from_millis(200 + 150 * turn)).await,
            Err(e) if e.to_string().contains("Not Found") => return Ok(()),
            r => return r.map(|_| ()),
        }
    }
    Ok(())
}

/// Names become parts of paths.
fn safe(s: &str) -> bool {
    !s.is_empty() && s.len() <= 100 && !s.starts_with('.') && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

fn cache() -> PathBuf {
    home().join("team")
}

/// A file by its version. It never changes, so it is asked for once.
async fn blob(room: &str, sha: &str, keep: bool) -> anyhow::Result<Vec<u8>> {
    ensure!(safe(sha), "This isn't a version.");
    let at = cache().join(format!("{sha}.json"));
    if let Some(b) = std::fs::read(&at).ok().filter(|_| keep) {
        return Ok(b);
    }
    let b = gh::raw(&format!("repos/{room}/git/blobs/{sha}"), "application/vnd.github.raw+json").await?;
    if keep {
        let _ = std::fs::create_dir_all(cache()).and_then(|_| write_atomic(&at, &b).map_err(std::io::Error::other));
    }
    Ok(b)
}

/// What others get to see of a review. What it cost, and what the user did with it, is nobody's business.
fn to_share(r: &Review) -> Review {
    Review { usage: Usage::default(), sent: vec![], step: String::new(), by: String::new(), ..r.clone() }
}

/// A review from another computer. Where it belongs is told by its path, not by what stands in it, and every text has a length that can be shown.
fn from_other(b: &[u8], repo: &str, number: u64, head: &str, by: &str) -> Option<Review> {
    let mut r: Review = serde_json::from_slice(b).ok()?;
    if r.state != State::Done || r.verdict.is_none() || r.head != head || r.axes.len() > 5 {
        return None;
    }
    let short = |s: &mut String, n: usize| *s = clip(s, n);
    (r.id, r.repo, r.number, r.by) = (format!("team-{by}-{number}-{}", clip(head, 12)).replace('…', ""), repo.into(), number, by.into());
    (r.work, r.step, r.sent, r.usage) = Default::default();
    short(&mut r.title, 300);
    short(&mut r.model, 120);
    short(&mut r.error, 500);
    short(&mut r.draft, 20_000);
    // The clock of the other computer can be wrong, but nothing was finished in the future.
    (r.started, r.finished) = (r.started.min(now_ms()), r.finished.min(now_ms()));
    let known = |s: &str, all: &[&str], or: &str| if all.contains(&s) { s.to_string() } else { or.into() };
    for a in &mut r.axes {
        a.id = known(&a.id, &crate::review::AXES, "works");
        short(&mut a.headline, 1_000);
        short(&mut a.error, 500);
        a.checked.truncate(12);
        a.checked.iter_mut().for_each(|c| *c = clip(c, 400));
    }
    r.findings.truncate(80);
    for f in &mut r.findings {
        let Finding { id, axis, title, explain, path, fix, replace, status, why, .. } = f;
        (*axis, *status) = (known(axis, &crate::review::AXES, "works"), known(status, &["confirmed", "unsure", "dropped"], "unsure"));
        short(id, 60);
        short(title, 300);
        for t in [explain, fix, why] {
            short(t, 4_000);
        }
        short(path, 500);
        *replace = replace.take().filter(|t| t.len() < 4_000);
    }
    r.earlier.truncate(40);
    for e in &mut r.earlier {
        (e.axis, e.now) = (known(&e.axis, &crate::review::AXES, "works"), known(&e.now, &["solved", "open", "unsure"], "unsure"));
        short(&mut e.title, 300);
        short(&mut e.explain, 4_000);
        short(&mut e.why, 4_000);
        short(&mut e.path, 500);
    }
    if let Some(b) = &mut r.brief {
        for t in [&mut b.summary, &mut b.impact, &mut b.mismatch] {
            short(t, 3_000);
        }
        for l in [&mut b.adds, &mut b.changes, &mut b.removes, &mut b.try_it] {
            l.truncate(12);
            l.iter_mut().for_each(|t| *t = clip(t, 600));
        }
    }
    if let Some(v) = &mut r.verdict {
        short(&mut v.why, 1_500);
        short(&mut v.held, 500);
    }
    r.unread.truncate(500);
    r.rules.truncate(30);
    r.wires.truncate(60);
    Some(r)
}

fn person(b: &[u8], name: &str, device: &str) -> Option<Person> {
    let mut p: Person = serde_json::from_slice(b).ok()?;
    (p.name, p.device) = (name.into(), device.into());
    p.busy.retain(|b| Slug::parse(&b.repo).is_ok());
    p.busy.truncate(60);
    for b in &mut p.busy {
        b.title = clip(&b.title, 300);
        b.stage = clip(&b.stage, 20);
        b.files.truncate(100);
    }
    Some(p)
}

fn note(b: &[u8], to: &str, id: &str) -> Option<Note> {
    let mut n: Note = serde_json::from_slice(b).ok()?;
    ensure_ok(Slug::parse(&n.repo).is_ok() && safe(&n.from) && matches!(n.kind.as_str(), "pull" | "issue"))?;
    (n.id, n.to, n.title, n.text) = (id.into(), to.into(), clip(&n.title, 300), clip(&n.text, 2_000));
    Some(n)
}
fn ensure_ok(b: bool) -> Option<()> {
    b.then_some(())
}

impl Teams {
    fn with<T>(&self, room: &str, f: impl FnOnce(&mut Known) -> T) -> T {
        f(self.known.lock().unwrap().entry(room.to_lowercase()).or_default())
    }

    /// Everything others have shared and that belongs to these repositories.
    pub fn reviews(&self) -> Vec<Review> {
        self.reviews.lock().unwrap().values().cloned().collect()
    }
    pub fn view(&self, room: &Room, me: &str, device: &str) -> Team {
        let now = now_ms();
        self.with(&room.name, |k| {
            let mut people: Vec<Person> = k.people.iter().filter(|(_, p)| !(p.name.eq_ignore_ascii_case(me) && p.device == device)).map(|(path, p)| p.clone().current(k.read.get(path).map_or(p.at, |r| r.1), now)).collect();
            people.sort_by(|a, b| b.at.cmp(&a.at).then(a.name.cmp(&b.name)));
            let mut notes: Vec<Note> = k.notes.values().filter(|n| n.to.eq_ignore_ascii_case(me) || n.from.eq_ignore_ascii_case(me)).cloned().collect();
            notes.sort_by_key(|n| std::cmp::Reverse(n.at));
            Team { room: room.name.clone(), me: me.into(), repos: room.repos.clone(), people, notes, trouble: k.trouble.clone(), at: k.at }
        })
    }
    /// The teammate who is reviewing this version, or who doesn't say which.
    pub fn reviewer(&self, room: &Room, me: &str, device: &str, repo: &str, number: u64, head: &str) -> Option<String> {
        let t = self.view(room, me, device);
        t.people.iter().find(|p| p.busy.iter().any(|b| b.kind == "review" && b.stage == "run" && b.number == number && b.repo.eq_ignore_ascii_case(repo) && (b.head.is_empty() || head.is_empty() || b.head == head))).map(|p| p.name.clone())
    }

    /// Reads what is new in the room. Returns the reviews that weren't known before. `wanted` tells which pull requests matter here.
    pub async fn read(&self, room: &Room, me: &str, wanted: &(dyn Fn(&str, u64) -> bool + Sync)) -> anyhow::Result<Vec<Review>> {
        let done = self.look(room, me, wanted).await;
        self.with(&room.name, |k| match &done {
            Ok(_) => (k.trouble, k.at) = (String::new(), now_ms()),
            Err(e) => k.trouble = e.to_string(),
        });
        done
    }

    async fn look(&self, room: &Room, me: &str, wanted: &(dyn Fn(&str, u64) -> bool + Sync)) -> anyhow::Result<Vec<Review>> {
        let tag = self.with(&room.name, |k| k.tag.clone());
        if let Some((tag, v)) = gh::tagged(&format!("repos/{}/git/trees/HEAD?recursive=1", room.name), &tag).await? {
            let files: BTreeMap<String, String> = v["tree"].as_array().into_iter().flatten().filter(|f| f["type"] == "blob" && f["size"].as_u64().unwrap_or(0) <= LARGE).map(|f| (gh::s(&f["path"]), gh::s(&f["sha"]))).collect();
            self.with(&room.name, |k| {
                k.people.retain(|p, _| files.contains_key(p));
                k.notes.retain(|p, _| files.contains_key(p));
                k.read.retain(|p, _| files.contains_key(p));
                (k.tag, k.files) = (tag, files);
            });
        }
        // Also without news: a pull request can matter that didn't before.
        let folders: HashMap<String, &String> = room.repos.iter().filter_map(|r| Some((Slug::parse(r).ok()?.file(), r))).collect();
        let todo: Vec<(String, String)> = self.with(&room.name, |k| k.files.iter().filter(|(p, sha)| k.read.get(*p).is_none_or(|r| r.0 != **sha)).filter(|(p, _)| match p.split('/').collect::<Vec<_>>()[..] {
            ["people", name, file] | ["notes", name, file] => safe(name) && safe(file),
            ["reviews", repo, n, head, file] => safe(head) && safe(file) && folders.get(repo).zip(n.parse().ok()).is_some_and(|(r, n)| wanted(r, n)),
            _ => false,
        }).map(|(p, s)| (p.clone(), s.clone())).collect());
        let (mut new, mut trouble) = (vec![], None);
        for some in todo.chunks(6) {
            let got = join_all(some.iter().map(|(p, sha)| blob(&room.name, sha, p.starts_with("reviews/")))).await;
            for ((path, sha), b) in some.iter().zip(got) {
                let b = match b { Ok(b) => b, Err(e) => { trouble = Some(e); continue } };
                let parts: Vec<&str> = path.trim_end_matches(".json").split('/').collect();
                self.with(&room.name, |k| {
                    let before = k.read.insert(path.clone(), (sha.clone(), now_ms()));
                    match parts[..] {
                        ["people", name, device] => if let Some(p) = person(&b, name, device) {
                            // The first time nobody knows how old it is, so its own clock has to do.
                            if before.is_none() {
                                k.read.insert(path.clone(), (sha.clone(), p.at.min(now_ms())));
                            }
                            k.people.insert(path.clone(), p);
                        },
                        ["notes", to, id] => if let Some(n) = note(&b, to, id) { k.notes.insert(path.clone(), n); },
                        _ => {}
                    }
                });
                if let ["reviews", repo, n, head, by] = parts[..] {
                    if let Some(r) = folders.get(repo).and_then(|repo| from_other(&b, repo, n.parse().ok()?, head, by)) {
                        // What this account has shared itself is only news on its other computers.
                        let own = r.by.eq_ignore_ascii_case(me);
                        self.reviews.lock().unwrap().insert(r.id.clone(), r.clone());
                        if !own {
                            new.push(r);
                        }
                    }
                }
            }
        }
        match trouble { Some(e) if new.is_empty() => Err(e), _ => Ok(new) }
    }

    /// Tells the others what this computer is doing, if that has changed, or if they haven't heard for a while.
    pub async fn say(&self, room: &Room, me: &str, device: &str, busy: Vec<Busy>) -> anyhow::Result<()> {
        let path = format!("people/{me}/{device}.json");
        let (quiet, sha) = self.with(&room.name, |k| (match &k.said { Some((b, at)) => *b == busy && (busy.is_empty() || now_ms() - at < 4 * MINUTE), None => false }, k.files.get(&path).cloned()));
        if quiet {
            return Ok(());
        }
        let sha = set(&room.name, &path, &Person { name: me.into(), device: device.into(), at: now_ms(), busy: busy.clone() }, sha).await?;
        self.with(&room.name, |k| {
            k.files.insert(path, sha);
            k.said = Some((busy, now_ms()));
        });
        Ok(())
    }

    fn claim_path(repo: &str, number: u64, head: &str) -> anyhow::Result<String> {
        ensure!(safe(head), "This isn't a commit.");
        Ok(format!("claims/{}/{number}/{head}.json", Slug::parse(repo)?.file()))
    }
    /// Wants to review a version. Only one gets it, because GitHub creates the same file only once.
    pub async fn claim(&self, room: &Room, me: &str, device: &str, repo: &str, number: u64, head: &str, own: bool) -> Got {
        let work = async {
            let path = Self::claim_path(repo, number, head)?;
            let mine = Claim { id: id("c"), by: me.into(), device: device.into(), at: now_ms() };
            let keep = |sha: String| self.with(&room.name, |k| k.claims.insert(path.clone(), sha));
            if let Put::Done(sha) = put(&room.name, &path, &mine, None).await? {
                keep(sha);
                return anyhow::Ok(Got::Mine);
            }
            let Some((c, sha)) = get::<Claim>(&room.name, &path).await? else { return Ok(Got::Unknown) };
            let here = c.by.eq_ignore_ascii_case(me) && c.device == device;
            // Whoever has it says so in their own file, a moment later. If they don't, they have closed the program in the middle of it.
            let alive = now_ms() - c.at.min(now_ms()) < 3 * MINUTE || self.reviewer(room, me, device, repo, number, head).is_some_and(|p| p.eq_ignore_ascii_case(&c.by));
            if own {
                return Ok(Got::Unknown);
            }
            if !here && alive {
                return Ok(Got::Theirs(clip(&c.by, 60)));
            }
            Ok(match put(&room.name, &path, &mine, Some(&sha)).await? {
                Put::Done(sha) => { keep(sha); Got::Mine }
                Put::Taken => Got::Unknown,
            })
        };
        work.await.unwrap_or_else(|e| {
            self.with(&room.name, |k| k.trouble = e.to_string());
            Got::Unknown
        })
    }
    /// The review is over, one way or the other.
    pub async fn release(&self, room: &Room, repo: &str, number: u64, head: &str) {
        let Ok(path) = Self::claim_path(repo, number, head) else { return };
        if let Some(sha) = self.with(&room.name, |k| k.claims.remove(&path)) {
            let _ = remove(&room.name, &path, &sha).await;
        }
    }

    pub async fn share(&self, room: &Room, me: &str, r: &Review) -> anyhow::Result<()> {
        ensure!(safe(&r.head) && safe(me), "This isn't a commit.");
        let path = format!("reviews/{}/{}/{}/{me}.json", Slug::parse(&r.repo)?.file(), r.number, r.head);
        let sha = self.with(&room.name, |k| k.files.get(&path).cloned());
        let sha = set(&room.name, &path, &to_share(r), sha).await?;
        self.with(&room.name, |k| {
            k.read.insert(path.clone(), (sha.clone(), now_ms()));
            k.files.insert(path, sha);
        });
        Ok(())
    }

    pub async fn hand_over(&self, room: &Room, n: Note) -> anyhow::Result<()> {
        ensure!(safe(&n.to), "Choose somebody of the team.");
        let (path, n) = (format!("notes/{}/{}.json", n.to, n.id), Note { text: clip(n.text.trim(), 2_000), ..n });
        let sha = set(&room.name, &path, &n, None).await?;
        self.with(&room.name, |k| {
            k.read.insert(path.clone(), (sha.clone(), now_ms()));
            k.files.insert(path.clone(), sha);
            k.notes.insert(path, n);
        });
        Ok(())
    }
    /// Done with it, or taken back.
    pub async fn put_down(&self, room: &Room, id: &str) -> anyhow::Result<()> {
        let Some((path, sha)) = self.with(&room.name, |k| k.notes.iter().find(|(_, n)| n.id == id).and_then(|(p, _)| Some((p.clone(), k.files.get(p)?.clone())))) else { return Ok(()) };
        remove(&room.name, &path, &sha).await?;
        self.with(&room.name, |k| {
            k.notes.remove(&path);
            k.files.remove(&path);
        });
        Ok(())
    }

    /// Takes away what this account wrote about versions nobody needs any more, a few at a time.
    pub async fn tidy(&self, room: &Room, me: &str, open: &HashSet<(String, u64)>) {
        let own = format!("/{me}.json");
        let old: Vec<(String, String)> = self.with(&room.name, |k| {
            let all: Vec<(&String, &String)> = k.files.iter().filter(|(p, _)| p.starts_with("reviews/") && p.ends_with(&own)).collect();
            all.iter().filter(|(p, _)| {
                let parts: Vec<&str> = p.split('/').collect();
                room.repos.iter().find(|r| Slug::parse(r).is_ok_and(|s| s.file() == parts[1])).is_some_and(|r| parts[2].parse().is_ok_and(|n| !open.contains(&(r.to_lowercase(), n))))
            }).take(10).map(|(p, s)| (p.to_string(), s.to_string())).collect()
        });
        for (path, sha) in old {
            if remove(&room.name, &path, &sha).await.is_ok() {
                self.with(&room.name, |k| k.files.remove(&path));
            }
        }
        let keep: HashSet<String> = self.known.lock().unwrap().values().flat_map(|k| k.files.values().cloned()).collect();
        for f in std::fs::read_dir(cache()).into_iter().flatten().flatten() {
            if !keep.contains(f.file_name().to_string_lossy().trim_end_matches(".json")) {
                let _ = std::fs::remove_file(f.path());
            }
        }
    }

    /// Reviews of a repository that isn't shared any more, or of a team that was left.
    pub fn forget(&self, room: Option<&str>, repo: &str) {
        if let Some(r) = room {
            self.known.lock().unwrap().remove(&r.to_lowercase());
        }
        self.reviews.lock().unwrap().retain(|_, r| !r.repo.eq_ignore_ascii_case(repo));
    }
}

// ---- making and joining

/// Creates a private repository for a new team.
pub async fn make(name: &str) -> anyhow::Result<String> {
    ensure!(safe(name), "Use letters, digits and hyphens for the name.");
    let v = gh::rest("POST", "user/repos", Some(json!({"name": name, "description": "What a PullPatrol team is working on. PullPatrol writes this by itself.", "private": true, "auto_init": true, "has_issues": false, "has_projects": false, "has_wiki": false}))).await?;
    let room = gh::s(&v["full_name"]);
    ensure!(!room.is_empty(), "GitHub didn't say whether the team's repository was created.");
    for turn in 0..5u64 {
        match set(&room, MARK, &json!({"format": FORMAT}), None).await {
            Ok(_) => break,
            // The first commit takes GitHub a moment.
            Err(_) if turn < 4 => tokio::time::sleep(Duration::from_millis(500 + 500 * turn)).await,
            Err(e) => return Err(e),
        }
    }
    Ok(room)
}

/// Makes sure that this is a team's repository, and that strangers can't read it.
pub async fn check(room: &Slug) -> anyhow::Result<String> {
    let r = gh::repo(room).await?;
    ensure!(r.private, "{} is public, so everybody could read the reviews. A team needs a private repository.", r.name);
    ensure!(r.can_push(), "You may read {}, but not write to it. Ask its owner to let you.", r.name);
    let Some((v, _)) = get::<Value>(&r.name, MARK).await? else { bail!("{} isn't a PullPatrol team.", r.name) };
    ensure!(v["format"].as_u64().unwrap_or(0) <= FORMAT, "This team uses a newer version of PullPatrol. Update yours first.");
    Ok(r.name)
}

/// Teams this account was invited to, and those it could join right away.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Doors {
    pub invites: Vec<Invite>,
    pub rooms: Vec<String>,
}
#[derive(Serialize, Clone, Debug, Default)]
pub struct Invite {
    pub id: u64,
    pub room: String,
    pub by: String,
}

pub async fn doors() -> anyhow::Result<Doors> {
    let (a, b) = tokio::join!(gh::rest("GET", "user/repository_invitations?per_page=100", None), gh::rest("GET", "user/repos?per_page=100&sort=pushed&visibility=private", None));
    let ours = |v: &Value| v["name"].as_str().is_some_and(|n| n.to_lowercase().starts_with(NAME));
    Ok(Doors {
        invites: a?.as_array().into_iter().flatten().filter(|i| ours(&i["repository"])).map(|i| Invite { id: i["id"].as_u64().unwrap_or(0), room: gh::s(&i["repository"]["full_name"]), by: gh::s(&i["inviter"]["login"]) }).collect(),
        rooms: b?.as_array().into_iter().flatten().filter(|r| ours(r)).map(|r| gh::s(&r["full_name"])).collect(),
    })
}
pub async fn accept(id: u64) -> anyhow::Result<()> {
    gh::rest("PATCH", &format!("user/repository_invitations/{id}"), None).await.map(|_| ())
}

/// Who may write to the room, and who was asked and hasn't answered yet.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Members {
    pub people: Vec<String>,
    pub invited: Vec<String>,
    /// People who can write to the shared repositories and aren't in the team.
    pub others: Vec<String>,
}

pub async fn members(room: &Room) -> anyhow::Result<Members> {
    let logins = |v: Value, key: &str| -> Vec<String> { v.as_array().into_iter().flatten().filter(|p| p["type"] != "Bot").map(|p| gh::s(if key.is_empty() { &p["login"] } else { &p[key]["login"] })).filter(|l| safe(l)).collect() };
    let people = logins(gh::rest("GET", &format!("repos/{}/collaborators?per_page=100", room.name), None).await?, "");
    // Only the owner may see who was asked.
    let invited = gh::rest("GET", &format!("repos/{}/invitations?per_page=100", room.name), None).await.map(|v| logins(v, "invitee")).unwrap_or_default();
    let mut others = vec![];
    for some in join_all(room.repos.iter().take(6).map(|r| async move { gh::rest("GET", &format!("repos/{r}/collaborators?per_page=100&permission=push"), None).await })).await {
        others.extend(some.map(|v| logins(v, "")).unwrap_or_default());
    }
    others.sort();
    others.dedup();
    others.retain(|o| !people.contains(o) && !invited.contains(o));
    others.truncate(12);
    Ok(Members { people, invited, others })
}
pub async fn invite(room: &str, who: &str) -> anyhow::Result<()> {
    let who = who.trim().trim_start_matches('@');
    ensure!(safe(who), "Write the name of a GitHub account.");
    gh::rest("PUT", &format!("repos/{}/collaborators/{who}", Slug::parse(room)?), Some(json!({"permission": "push"}))).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::Verdict;

    #[test]
    fn a_review_from_elsewhere_is_only_data() {
        let mut r = Review::new("a/b", 1, "T", "m");
        (r.state, r.head, r.verdict) = (State::Done, "abc".into(), Some(Verdict::default()));
        r.sent = vec![Default::default()];
        r.usage.cost = 3.0;
        r.work = "w1".into();
        r.findings = vec![Finding { status: "sure".into(), axis: "../x".into(), explain: "x".repeat(9_000), ..Default::default() }];
        let out = serde_json::to_vec(&to_share(&r)).unwrap();
        assert!(!String::from_utf8_lossy(&out).contains("\"cost\":3"), "what it cost stays here");
        let x = from_other(&out, "ann/clock", 7, "abc", "piet").unwrap();
        assert_eq!((x.repo.as_str(), x.number, x.by.as_str(), x.id.as_str(), x.work.as_str()), ("ann/clock", 7, "piet", "team-piet-7-abc", ""));
        assert!(x.findings[0].explain.len() < 4_100 && x.findings[0].status == "unsure" && x.findings[0].axis == "works" && x.sent.is_empty());
        // A review of another version, or one that isn't finished, isn't taken.
        assert!(from_other(&out, "ann/clock", 7, "abd", "piet").is_none());
        r.state = State::Running;
        assert!(from_other(&serde_json::to_vec(&r).unwrap(), "a/b", 1, "abc", "piet").is_none() && from_other(b"[]", "a/b", 1, "abc", "piet").is_none());
        assert!(note(br#"{"from":"ann","kind":"pull","repo":"../..","number":1}"#, "me", "n1").is_none());
        assert_eq!(note(br#"{"from":"ann","to":"zoe","kind":"pull","repo":"a/b","number":1}"#, "me", "n1").unwrap().to, "me");
        assert!(safe("ann-1") && !safe("..") && !safe("a/b") && !safe(""));
    }

    #[test]
    fn whoever_is_gone_holds_nothing_up() {
        let p = Person { name: "piet".into(), busy: vec![Busy { kind: "review".into(), ..Default::default() }, Busy { kind: "agent".into(), stage: "ready".into(), ..Default::default() }, Busy { kind: "agent".into(), stage: "working".into(), ..Default::default() }], ..Default::default() };
        let now = 100 * 24 * 60 * MINUTE;
        assert_eq!(p.clone().current(now - 5 * MINUTE, now).busy.len(), 3);
        assert_eq!(p.clone().current(now - 30 * MINUTE, now).busy.iter().map(|b| b.stage.as_str()).collect::<Vec<_>>(), ["ready"]);
        assert!(p.current(now - 5 * 24 * 60 * MINUTE, now).busy.is_empty());
    }
}
