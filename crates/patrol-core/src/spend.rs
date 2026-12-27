//! What the AI has cost, by day, repository and kind of work, and the limit the user has set for a month.
//!
//! The file is read again each time, because the app and the terminal tool both write to it.

use chrono::{Datelike, Local, NaiveDate};
use ghost_core::config::write_atomic;
use ghost_core::util::home;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

/// Day, then "owner/name", then "review", "issue", "agent" or "question".
type Book = BTreeMap<String, BTreeMap<String, BTreeMap<String, f64>>>;

fn file() -> PathBuf {
    home().join("spent.json")
}
static GATE: Mutex<()> = Mutex::new(());

fn load() -> Book {
    std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn add(what: &str, repo: &str, cost: f64) {
    if cost <= 0.0 || !cost.is_finite() {
        return;
    }
    let _hold = GATE.lock().unwrap_or_else(|e| e.into_inner());
    let mut b = load();
    let today = Local::now().date_naive();
    *b.entry(today.to_string()).or_default().entry(repo.into()).or_default().entry(what.into()).or_default() += cost;
    let old = (today - chrono::Duration::days(400)).to_string();
    b.retain(|d, _| *d > old);
    if let Ok(v) = serde_json::to_vec(&b) {
        let _ = std::fs::create_dir_all(home()).and_then(|_| write_atomic(&file(), &v).map_err(std::io::Error::other));
    }
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Sum {
    pub today: f64,
    pub month: f64,
    pub before: f64,
    /// This month, the most expensive first.
    pub repos: Vec<(String, f64)>,
    pub kinds: Vec<(String, f64)>,
}

fn sum(b: &Book, today: NaiveDate) -> Sum {
    let month = |d: NaiveDate| (d.year(), d.month());
    let first = today.with_day(1).unwrap_or(today);
    let last = first.pred_opt().unwrap_or(first);
    let (mut s, mut repos, mut kinds) = (Sum::default(), BTreeMap::<String, f64>::new(), BTreeMap::<String, f64>::new());
    for (day, all) in b {
        let Ok(d) = day.parse::<NaiveDate>() else { continue };
        for (repo, by) in all {
            for (kind, c) in by {
                if month(d) == month(today) {
                    s.month += c;
                    *repos.entry(repo.clone()).or_default() += c;
                    *kinds.entry(kind.clone()).or_default() += c;
                } else if month(d) == month(last) {
                    s.before += c;
                }
                if d == today {
                    s.today += c;
                }
            }
        }
    }
    let sorted = |m: BTreeMap<String, f64>| {
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v
    };
    (s.repos, s.kinds) = (sorted(repos), sorted(kinds));
    s
}

pub fn overview() -> Sum {
    sum(&load(), Local::now().date_naive())
}

// ---- what didn't have to be paid

/// A review that wasn't needed, or a second look that was shorter than the first.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Saved {
    /// The day, as 2026-12-27.
    pub day: String,
    /// The pull request and its version. Each one is counted once.
    pub what: String,
    /// "team": a teammate's review was used. "same": nothing had changed. "again": only what was new was read.
    pub how: String,
    pub tokens: u64,
    pub cost: f64,
}

/// This month's savings: how many reviews of teammates were used, how many had nothing new, how many second looks, and what they come to.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Savings {
    pub team: usize,
    pub same: usize,
    pub again: usize,
    pub tokens: u64,
    pub cost: f64,
}

fn list() -> PathBuf {
    home().join("saved.json")
}
fn saved() -> Vec<Saved> {
    std::fs::read(list()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn save(how: &str, what: &str, tokens: u64, cost: f64) {
    let _hold = GATE.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = saved();
    if all.iter().any(|s| s.what == what) {
        return;
    }
    let today = Local::now().date_naive();
    let old = (today - chrono::Duration::days(400)).to_string();
    all.retain(|s| s.day > old);
    all.push(Saved { day: today.to_string(), what: what.into(), how: how.into(), tokens, cost: if cost.is_finite() { cost.max(0.0) } else { 0.0 } });
    if let Ok(v) = serde_json::to_vec(&all) {
        let _ = std::fs::create_dir_all(home()).and_then(|_| write_atomic(&list(), &v).map_err(std::io::Error::other));
    }
}

fn count(all: &[Saved], month: &str) -> Savings {
    let mut s = Savings::default();
    for x in all.iter().filter(|x| x.day.starts_with(month)) {
        match x.how.as_str() { "team" => s.team += 1, "same" => s.same += 1, _ => s.again += 1 }
        s.tokens += x.tokens;
        s.cost += x.cost;
    }
    s
}
pub fn savings() -> Savings {
    count(&saved(), &Local::now().date_naive().format("%Y-%m").to_string())
}

/// Whether something new may start. `limit` is in dollars for a calendar month, 0 for none.
pub fn check(limit: f64) -> anyhow::Result<()> {
    anyhow::ensure!(limit <= 0.0 || overview().month < limit, "Your limit of ${limit:.2} for this month is reached, so no AI work starts. You can change it in Settings under Costs.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn savings_are_counted_by_month() {
        let s = |day: &str, how: &str| Saved { day: day.into(), how: how.into(), tokens: 100, cost: 0.5, ..Default::default() };
        let c = count(&[s("2026-11-30", "team"), s("2026-12-01", "team"), s("2026-12-02", "same"), s("2026-12-02", "again")], "2026-12");
        assert_eq!(c, Savings { team: 1, same: 1, again: 1, tokens: 300, cost: 1.5 });
    }

    #[test]
    fn months_and_days_are_kept_apart() {
        let day = |x: f64| BTreeMap::from([("a/b".to_string(), BTreeMap::from([("review".to_string(), x), ("agent".to_string(), 2.0 * x)]))]);
        let b = Book::from([("2026-11-30".into(), day(9.0)), ("2026-12-31".into(), day(1.0)), ("2027-01-01".into(), day(0.1)), ("2027-01-05".into(), day(0.01)), ("broken".into(), day(5.0))]);
        let s = sum(&b, "2027-01-05".parse().unwrap());
        assert!((s.today - 0.03).abs() < 1e-9 && (s.month - 0.33).abs() < 1e-9 && (s.before - 3.0).abs() < 1e-9, "{s:?}");
        assert_eq!((s.repos.len(), s.kinds[0].0.as_str()), (1, "agent"));
    }
}
