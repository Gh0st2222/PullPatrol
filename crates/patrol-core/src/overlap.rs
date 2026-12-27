//! Pull requests that get in each other's way: they solve the same issue, or change the same files.

use crate::gh::Pull;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Another pull request, and what the two have in common.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Clash {
    pub number: u64,
    pub title: String,
    pub who: String,
    pub mine: bool,
    pub draft: bool,
    /// The issue both want to solve, or 0.
    pub issue: u64,
    /// Files both change, the first few, and how many there are.
    pub files: Vec<String>,
    pub same: usize,
}

/// Files that nearly everybody touches say nothing about two changes.
fn dull(path: &str) -> bool {
    let p = path.to_lowercase();
    let name = p.rsplit('/').next().unwrap_or(&p);
    ["changelog", "changes.", "readme", "news.", "authors", "contributors"].iter().any(|w| name.starts_with(w)) || [".lock", "-lock.json", "-lock.yaml", ".sum", ".snap", ".min.js"].iter().any(|w| name.ends_with(w))
}

/// For every pull request the others it overlaps with, the closest ones first.
pub fn find(pulls: &[Pull], files: &HashMap<u64, Vec<String>>) -> BTreeMap<u64, Vec<Clash>> {
    let mut by: HashMap<&str, usize> = HashMap::new();
    for p in pulls {
        files.get(&p.number).into_iter().flatten().for_each(|f| *by.entry(f).or_default() += 1);
    }
    // In a project where everything is wired up in one file, that file is in every change.
    let crowd = (pulls.len() / 8).max(4);
    let sets: Vec<BTreeSet<&str>> = pulls.iter().map(|p| files.get(&p.number).into_iter().flatten().map(String::as_str).filter(|f| !dull(f) && by[f] <= crowd).collect()).collect();
    let mut out: BTreeMap<u64, Vec<Clash>> = BTreeMap::new();
    for (i, a) in pulls.iter().enumerate() {
        for (j, b) in pulls.iter().enumerate().skip(i + 1) {
            let issue = a.closes.iter().find(|n| b.closes.contains(n)).copied().unwrap_or(0);
            let same: Vec<&str> = sets[i].intersection(&sets[j]).copied().collect();
            // One file in common is a coincidence between two large changes, but not between two small ones.
            let close = same.len() >= 3 || (!same.is_empty() && same.len() * 2 >= sets[i].len().min(sets[j].len()));
            if issue == 0 && !close {
                continue;
            }
            let files: Vec<String> = if close { same.iter().take(6).map(|f| f.to_string()).collect() } else { vec![] };
            for (me, other) in [(a, b), (b, a)] {
                out.entry(me.number).or_default().push(Clash { number: other.number, title: other.title.clone(), who: other.author.clone(), mine: other.mine, draft: other.draft, issue, files: files.clone(), same: if close { same.len() } else { 0 } });
            }
        }
    }
    for l in out.values_mut() {
        l.sort_by_key(|c| (c.issue == 0, std::cmp::Reverse(c.same), c.number));
        l.truncate(6);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_what_gets_in_the_way() {
        let p = |n: u64, closes: &[u64]| Pull { number: n, closes: closes.to_vec(), author: "ann".into(), ..Default::default() };
        let pulls = [p(1, &[9]), p(2, &[9]), p(3, &[]), p(4, &[]), p(5, &[])];
        let f = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let files = HashMap::from([(1, f(&["a.rs", "CHANGELOG.md"])), (2, f(&["b.rs", "CHANGELOG.md"])), (3, f(&["a.rs", "x.rs", "y.rs", "z.rs"])), (4, f(&["x.rs", "1.rs", "2.rs", "3.rs"])), (5, f(&["CHANGELOG.md", "Cargo.lock"]))]);
        let c = find(&pulls, &files);
        assert_eq!((c[&1][0].number, c[&1][0].issue, c[&1][0].same), (2, 9, 0), "the same issue comes first");
        assert_eq!((c[&1][1].number, c[&1][1].files.as_slice()), (3, &["a.rs".to_string()][..]));
        // One of four files is a coincidence, and everybody writes into the changelog.
        assert!(c[&3].iter().all(|x| x.number != 4) && !c.contains_key(&4) && !c.contains_key(&5));
    }

    #[test]
    fn a_file_everybody_changes_says_nothing() {
        let pulls: Vec<Pull> = (1..=6).map(|n| Pull { number: n, ..Default::default() }).collect();
        let files = (1..=6).map(|n| (n, vec!["src/main.rs".to_string()])).collect();
        assert!(find(&pulls, &files).is_empty());
    }
}
