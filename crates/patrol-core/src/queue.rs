//! What waits for a reviewer, in the order in which it is taken. The user can change that order, and take things out again.

use ghost_core::config::write_atomic;
use ghost_core::util::{home, id, now_ms};
use serde::{Deserialize, Serialize};

/// How something shall be reviewed.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Wish {
    /// What the reviewers should look at in particular.
    pub text: String,
    /// All of it again, although only a part is new.
    pub whole: bool,
    /// Also when a teammate has reviewed this version, or is doing it.
    pub own: bool,
    /// At once, whatever else is going on.
    pub now: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Item {
    pub id: String,
    /// "pull" or "issue"
    pub kind: String,
    pub repo: String,
    pub number: u64,
    pub title: String,
    pub wish: Wish,
    /// Starts only when the project's checks have passed.
    pub checks: bool,
    pub at: i64,
    /// Why it isn't its turn, although a reviewer is free: "checks" still run, "failed" for checks that didn't pass, or "team" when a teammate is reviewing the same version. Empty when it only waits for its turn.
    pub hold: String,
    /// The teammate it waits for.
    pub who: String,
}

impl Item {
    pub fn new(kind: &str, repo: &str, number: u64, title: &str, wish: Wish) -> Self {
        Self { id: id("q"), kind: kind.into(), repo: repo.into(), number, title: title.into(), wish, at: now_ms(), ..Default::default() }
    }
    pub fn is(&self, kind: &str, repo: &str, number: u64) -> bool {
        self.kind == kind && self.number == number && self.repo.eq_ignore_ascii_case(repo)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Queue {
    pub items: Vec<Item>,
    /// Nothing is taken from it: "user" has stopped it, "restart" after PullPatrol was closed, or "limit" when the month's money is spent. Empty when it runs.
    pub paused: String,
    /// How many reviewers are at work.
    #[serde(skip)]
    pub busy: usize,
}

impl Queue {
    pub fn load() -> Self {
        let mut q: Queue = std::fs::read(home().join("queue.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        // Nothing costs money by itself after a start. One click lets it go on.
        q.paused = if q.items.is_empty() { "" } else { "restart" }.into();
        q
    }
    pub fn save(&self) {
        if let Ok(v) = serde_json::to_vec(self) {
            let _ = std::fs::create_dir_all(home()).and_then(|_| write_atomic(&home().join("queue.json"), &v).map_err(std::io::Error::other));
        }
    }
    /// Adds something, unless it waits already. Then only the wish is newer.
    pub fn add(&mut self, item: Item) {
        match self.items.iter_mut().find(|i| i.is(&item.kind, &item.repo, item.number)) {
            Some(i) => (i.wish, i.checks) = (item.wish, item.checks && i.checks),
            None => self.items.push(item),
        }
    }
    /// Takes the first one out that may start, if a reviewer is free. `limit` reviewers work at the same time.
    pub fn next(&mut self, limit: usize) -> Option<Item> {
        // What the user wants at once doesn't wait for a free one, nor for the others.
        let i = match self.items.iter().position(|i| i.wish.now) {
            Some(i) => i,
            None if !self.paused.is_empty() || self.busy >= limit => return None,
            None => self.items.iter().position(|i| i.hold.is_empty())?,
        };
        self.busy += 1;
        Some(self.items.remove(i))
    }
    /// Moves something by so many places.
    pub fn shift(&mut self, id: &str, by: i64) {
        if let Some(i) = self.items.iter().position(|x| x.id == id) {
            let to = (i as i64 + by).clamp(0, self.items.len() as i64 - 1) as usize;
            let x = self.items.remove(i);
            self.items.insert(to, x);
        }
    }
    pub fn remove(&mut self, id: &str) {
        self.items.retain(|i| i.id != id);
        if self.items.is_empty() {
            self.paused.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(n: u64) -> Item {
        Item::new("pull", "a/b", n, "T", Wish::default())
    }

    #[test]
    fn takes_them_in_turn() {
        let mut q = Queue::default();
        (1..=5).for_each(|n| q.add(item(n)));
        q.add(item(3));
        assert_eq!(q.items.len(), 5, "nothing waits twice");
        q.items[0].hold = "checks".into();
        assert_eq!(q.next(2).unwrap().number, 2, "one that is held up lets the others pass");
        assert_eq!(q.next(2).unwrap().number, 3);
        assert!(q.next(2).is_none(), "both reviewers are at work");
        // Now is now.
        q.items[2].wish.now = true;
        assert_eq!((q.next(2).unwrap().number, q.busy), (5, 3));
        q.busy = 0;
        q.paused = "user".into();
        assert!(q.next(2).is_none());
        q.paused.clear();
        assert_eq!(q.next(2).unwrap().number, 4);
        assert!(q.next(2).is_none(), "its checks still run");
    }

    #[test]
    fn the_order_can_be_changed() {
        let mut q = Queue::default();
        (1..=4).for_each(|n| q.add(item(n)));
        let id = q.items[3].id.clone();
        q.shift(&id, -2);
        assert_eq!(q.items.iter().map(|i| i.number).collect::<Vec<_>>(), [1, 4, 2, 3]);
        q.shift(&id, -9);
        q.shift(&id, 1);
        assert_eq!(q.items.iter().map(|i| i.number).collect::<Vec<_>>(), [1, 4, 2, 3]);
        q.shift(&id, 99);
        assert_eq!(q.items.last().unwrap().number, 4);
        q.paused = "restart".into();
        let ids: Vec<String> = q.items.iter().map(|i| i.id.clone()).collect();
        ids.iter().for_each(|i| q.remove(i));
        assert!(q.items.is_empty() && q.paused.is_empty());
    }
}
