//! What PullPatrol remembers: repositories, choices, and one file for each review, triage and claimed issue.

use crate::gh::Repo;
use crate::review::{Review, State};
use crate::triage::Triage;
use crate::work::{Stage, Work};
use ghost_core::config::write_atomic;
use ghost_core::util::home;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Choices {
    /// Models as "service:model". Empty for the one chosen for everything.
    pub review_model: String,
    pub work_model: String,
    /// How many reviews and how many agents may run at the same time.
    pub reviews: usize,
    pub agents: usize,
    /// The three reviewers look at an agent's work before the user does.
    pub self_review: bool,
    /// Blockers they confirm go back to the agent once.
    pub send_back: bool,
    /// What the claim dialog starts with.
    pub assign: bool,
    pub tell_issue: bool,
    /// A line under what is posted that says an AI helped.
    pub signature: bool,
    /// Show pictures from descriptions to a model that can see.
    pub pictures: bool,
}

impl Default for Choices {
    fn default() -> Self {
        Self { review_model: String::new(), work_model: String::new(), reviews: 2, agents: 2, self_review: true, send_back: true, assign: true, tell_issue: false, signature: true, pictures: true }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Book {
    pub repos: Vec<Repo>,
    /// The one that is open.
    pub open: String,
    pub choices: Choices,
}

fn file() -> PathBuf {
    home().join("patrol.json")
}

fn read<T: DeserializeOwned>(p: PathBuf) -> Option<T> {
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}

fn all<T: DeserializeOwned>(folder: &str) -> Vec<T> {
    std::fs::read_dir(home().join(folder)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).filter_map(read).collect()
}

fn write<T: Serialize>(folder: &str, id: &str, v: &T) -> anyhow::Result<()> {
    let d = home().join(folder);
    std::fs::create_dir_all(&d)?;
    write_atomic(&d.join(format!("{id}.json")), &serde_json::to_vec(v)?)
}

impl Book {
    pub fn load() -> Self {
        read(file()).unwrap_or_else(|| {
            if file().exists() {
                // Kept, so that nothing is lost for good.
                let _ = std::fs::copy(file(), home().join("patrol.broken.json"));
            }
            Self::default()
        })
    }
    pub fn save(&self) -> anyhow::Result<()> {
        std::fs::create_dir_all(home())?;
        write_atomic(&file(), &serde_json::to_vec_pretty(self)?)
    }
}

pub type Key = (String, u64);

/// The newest review of everything that has one. Older ones go when a new one is finished.
pub fn reviews() -> BTreeMap<String, Review> {
    all::<Review>("reviews").into_iter().map(|mut r| {
        // Nothing runs by itself after a restart.
        if r.state == State::Running {
            (r.state, r.error) = (State::Stopped, "PullPatrol was closed during this review.".into());
            r.step.clear();
            r.axes.iter_mut().filter(|a| matches!(a.state, State::Running | State::Waiting)).for_each(|a| a.state = State::Stopped);
        }
        (r.id.clone(), r)
    }).collect()
}
pub fn save_review(r: &Review) -> anyhow::Result<()> {
    write("reviews", &r.id, r)
}
pub fn drop_review(id: &str) {
    let _ = std::fs::remove_file(home().join("reviews").join(format!("{id}.json")));
}

pub fn triages() -> BTreeMap<Key, Triage> {
    all::<Triage>("triage").into_iter().map(|mut t| {
        if t.state == State::Running {
            (t.state, t.error) = (State::Stopped, "PullPatrol was closed meanwhile.".into());
            t.step.clear();
        }
        ((t.repo.clone(), t.number), t)
    }).collect()
}
pub fn save_triage(t: &Triage) -> anyhow::Result<()> {
    write("triage", &format!("{}__{}", t.repo.replace('/', "__").to_lowercase(), t.number), t)
}

pub fn works() -> BTreeMap<String, Work> {
    all::<Work>("works").into_iter().map(|mut w| {
        if w.busy() {
            (w.stage, w.error) = (Stage::Stopped, "PullPatrol was closed while the agent worked. Its files are still there.".into());
        }
        (w.id.clone(), w)
    }).collect()
}
pub fn save_work(w: &Work) -> anyhow::Result<()> {
    write("works", &w.id, w)
}
pub fn drop_work(id: &str) {
    let _ = std::fs::remove_file(home().join("works").join(format!("{id}.json")));
}
