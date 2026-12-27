//! What needs the user, across all repositories.

use crate::gh::{Issue, Now, Pull};
use crate::review::{Review, State};
use crate::work::{Stage, Work};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Need {
    /// "agents", "reviews", "yours", "answers" or "new"
    pub group: String,
    /// "pull", "issue" or "work"
    pub kind: String,
    pub repo: String,
    pub number: u64,
    /// The claimed work, if it is about one.
    pub work: String,
    pub title: String,
    /// Why it is here, in a few words.
    pub why: String,
    /// Something is wrong, and not only waiting.
    pub bad: bool,
    pub who: String,
    pub avatar: String,
    /// When it last changed, in milliseconds.
    pub at: i64,
}

impl Need {
    /// What it is about, and its state. One that was put aside comes back when the state changes.
    pub fn key(&self) -> String {
        format!("{}#{}{}", self.repo, self.number, self.work)
    }
    pub fn stamp(&self) -> String {
        format!("{}:{}", self.at, self.why)
    }
}

pub fn ms(iso: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(iso).map(|t| t.timestamp_millis()).unwrap_or(0)
}
fn of_the_project(role: &str) -> bool {
    matches!(role, "OWNER" | "MEMBER" | "COLLABORATOR")
}

/// Why a pull request needs its author, if it does.
fn own(p: &Pull, can_push: bool) -> Option<(&'static str, bool)> {
    if p.decision == "changes" {
        Some(("Changes are asked for", true))
    } else if p.checks == "bad" {
        Some(("Its checks fail", true))
    } else if p.conflicts {
        Some(("It conflicts with its base branch", true))
    } else if p.decision == "approved" && can_push && !p.draft && p.checks != "run" {
        Some(("Approved, ready to merge", false))
    } else {
        None
    }
}

fn pull(p: &Pull, can_push: bool, review: Option<&Review>) -> Option<(&'static str, &'static str, bool)> {
    if p.mine {
        return own(p, can_push).map(|(why, bad)| ("yours", why, bad));
    }
    if p.asked {
        return Some(("reviews", "Your review is asked for", false));
    }
    if p.draft {
        return None;
    }
    if !p.reviewed.is_empty() {
        return if p.reviewed != p.head {
            Some(("reviews", "New commits since your review", false))
        } else if p.decision == "approved" && can_push && p.checks != "bad" && !p.conflicts {
            Some(("reviews", "Approved, not merged yet", false))
        } else {
            None
        };
    }
    match review {
        Some(r) if r.state == State::Done && r.sent.is_empty() => Some(if r.head == p.head { ("reviews", "The AI is done, your decision is missing", false) } else { ("reviews", "New commits since the AI looked", false) }),
        Some(_) => None,
        None if can_push && p.decision != "approved" && p.decision != "changes" => Some(("new", "Nobody has looked at it yet", false)),
        None => None,
    }
}

fn issue(i: &Issue, can_push: bool, me: &str) -> Option<(&'static str, String)> {
    if i.mine {
        return (!i.last_by.is_empty() && i.last_by != me).then(|| ("answers", format!("{} has answered you", i.last_by)));
    }
    if !can_push || !i.assignees.is_empty() && !i.assignees.iter().any(|a| a == me) {
        return None;
    }
    if i.last_by.is_empty() {
        return Some(("new", "No answer yet".into()));
    }
    (i.last_by != me && !of_the_project(&i.last_role)).then(|| ("answers", format!("{} wrote last", i.last_by)))
}

/// `me` is the signed-in account. `asks` are the works whose agent waits for an answer. `aside` is what the user put away, with its state then.
pub fn needs(now: &[Now], reviews: &[Review], works: &[Work], me: &str, asks: &[String], aside: &BTreeMap<String, String>) -> Vec<Need> {
    let mut out = vec![];
    for w in works {
        let why = if asks.contains(&w.id) {
            ("agents", "The agent has a question", false)
        } else {
            match w.stage {
                Stage::Ready if w.pr_number > 0 => ("agents", "Has new commits for its pull request", false),
                Stage::Ready => ("agents", "Its work is ready for you", false),
                Stage::Nothing => ("agents", "Found nothing to change", false),
                Stage::Failed => ("agents", "The agent couldn't go on", true),
                _ => continue,
            }
        };
        out.push(Need { group: why.0.into(), kind: "work".into(), repo: w.repo.clone(), number: w.issue, work: w.id.clone(), title: w.title.clone(), why: why.1.into(), bad: why.2, at: w.updated, ..Default::default() });
    }
    for n in now {
        let can_push = matches!(n.permission.as_str(), "ADMIN" | "MAINTAIN" | "WRITE");
        for p in &n.pulls {
            let by = works.iter().find(|w| w.repo == n.name && w.pr_number == p.number);
            if by.is_some_and(|w| w.stage != Stage::Opened) {
                continue;
            }
            let review = reviews.iter().filter(|r| r.repo == n.name && r.number == p.number && r.work.is_empty()).max_by_key(|r| r.started);
            let Some((group, why, bad)) = pull(p, can_push, review) else { continue };
            out.push(Need { group: group.into(), kind: if by.is_some() { "work" } else { "pull" }.into(), repo: n.name.clone(), number: p.number, work: by.map(|w| w.id.clone()).unwrap_or_default(), title: p.title.clone(), why: why.into(), bad, who: p.author.clone(), avatar: p.avatar.clone(), at: ms(&p.updated) });
        }
        for i in &n.issues {
            // An agent or a pull request takes care of it already.
            if !i.pulls.is_empty() || works.iter().any(|w| w.repo == n.name && w.issue == i.number && !w.is_over()) {
                continue;
            }
            let Some((group, why)) = issue(i, can_push, me) else { continue };
            out.push(Need { group: group.into(), kind: "issue".into(), repo: n.name.clone(), number: i.number, title: i.title.clone(), why, who: i.author.clone(), avatar: i.avatar.clone(), at: ms(&i.updated), ..Default::default() });
        }
    }
    out.retain(|n| aside.get(&n.key()).is_none_or(|s| *s != n.stamp()));
    out.sort_by_key(|n| (["agents", "reviews", "yours", "answers", "new"].iter().position(|g| *g == n.group), std::cmp::Reverse(n.at)));
    out
}

/// Whether `there` is a later version than `here`. Both like "1.4.0", with or without a "v".
pub fn newer(there: &str, here: &str) -> bool {
    let parts = |s: &str| s.trim().trim_start_matches('v').split(['.', '-', '+']).map_while(|p| p.parse::<u64>().ok()).collect::<Vec<_>>();
    // A version still in the making, such as 1.0.0-beta, isn't offered.
    !there.contains('-') && !parts(there).is_empty() && parts(there) > parts(here)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_what_needs_somebody() {
        let p = |n: u64, f: fn(&mut Pull)| { let mut p = Pull { number: n, head: "b".into(), author: "piet".into(), updated: "2026-12-26T10:00:00Z".into(), ..Default::default() }; f(&mut p); p };
        let i = |n: u64, f: fn(&mut Issue)| { let mut i = Issue { number: n, author: "joan".into(), ..Default::default() }; f(&mut i); i };
        let now = Now {
            name: "a/b".into(),
            permission: "WRITE".into(),
            pulls: vec![p(1, |_| {}), p(2, |p| p.draft = true), p(3, |p| p.asked = true), p(4, |p| p.reviewed = "a".into()), p(5, |p| p.reviewed = "b".into()), p(6, |p| (p.mine, p.checks) = (true, "bad".into())), p(7, |_| {}), p(8, |p| p.mine = true), p(9, |p| (p.mine, p.decision) = (true, "approved".into()))],
            issues: vec![i(20, |_| {}), i(21, |i| (i.last_by, i.last_role) = ("me".into(), "OWNER".into())), i(22, |i| (i.last_by, i.last_role) = ("joan".into(), "NONE".into())), i(23, |i| i.pulls = vec![1]), i(24, |_| {}), i(25, |i| i.assignees = vec!["ann".into()])],
        };
        let r = Review { repo: "a/b".into(), number: 7, head: "b".into(), state: State::Done, ..Default::default() };
        let works = [Work { id: "w1".into(), repo: "a/b".into(), issue: 24, stage: Stage::Ready, ..Default::default() }, Work { id: "w2".into(), repo: "a/b".into(), issue: 30, pr_number: 6, stage: Stage::Opened, ..Default::default() }];
        let list = |now: &Now, aside: &BTreeMap<String, String>| needs(std::slice::from_ref(now), std::slice::from_ref(&r), &works, "me", &[], aside);
        let all = list(&now, &Default::default());
        assert_eq!(all.iter().map(|n| (n.group.as_str(), n.number)).collect::<Vec<_>>(), [("agents", 24), ("reviews", 3), ("reviews", 4), ("reviews", 7), ("yours", 6), ("yours", 9), ("answers", 22), ("new", 1), ("new", 20)]);
        assert!(all[4].kind == "work" && all[4].bad && all[4].work == "w2");
        // Put aside until something changes.
        let aside = BTreeMap::from([(all[7].key(), all[7].stamp())]);
        assert!(!list(&now, &aside).iter().any(|n| n.number == 1));
        let mut later = now.clone();
        later.pulls[0].updated = "2026-12-27T10:00:00Z".into();
        assert!(list(&later, &aside).iter().any(|n| n.number == 1));
        // Somebody who only reads along isn't told about everything that is new.
        later.permission = "READ".into();
        assert!(list(&later, &aside).iter().all(|n| n.group != "new"));
    }

    #[test]
    fn versions_are_numbers() {
        assert!(newer("v0.10.0", "0.9.3") && newer("1.0", "0.9.9") && !newer("0.1.0", "0.1.0") && !newer("v0.2.0-beta", "0.1.0") && !newer("nightly", "0.1.0"));
    }
}
