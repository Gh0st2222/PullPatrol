//! The instructions of a repository: for people, for AI tools and for reviews. Always read from the branch a change goes into,
//! because a pull request could otherwise rewrite the rules it is judged by.

use crate::mirror::Mirror;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Rule {
    pub path: String,
    /// What it's for, in a few words.
    pub about: String,
    #[serde(skip)]
    pub text: String,
}

/// The most specific first, since room is limited.
const PLACES: &[(&str, &str)] = &[
    ("PULLPATROL.md", "Instructions for PullPatrol"),
    (".github/PULLPATROL.md", "Instructions for PullPatrol"),
    ("AGENTS.md", "Instructions for AI agents"),
    ("CLAUDE.md", "Instructions for Claude"),
    ("GEMINI.md", "Instructions for Gemini"),
    (".github/copilot-instructions.md", "Instructions for Copilot"),
    (".cursorrules", "Instructions for Cursor"),
    ("CONTRIBUTING.md", "Guide for contributors"),
    (".github/CONTRIBUTING.md", "Guide for contributors"),
    ("docs/CONTRIBUTING.md", "Guide for contributors"),
    (".github/PULL_REQUEST_TEMPLATE.md", "Form for pull requests"),
    (".github/pull_request_template.md", "Form for pull requests"),
    ("PULL_REQUEST_TEMPLATE.md", "Form for pull requests"),
    ("docs/pull_request_template.md", "Form for pull requests"),
];
/// Enough for the longest guide that people still read, and little enough to leave room for the change.
const EACH: usize = 14_000;
const ALL: usize = 48_000;

/// `touched` are the files of the change. Folders on the way to them can have instructions of their own.
pub async fn read(m: &Mirror, sha: &str, touched: &[String]) -> anyhow::Result<Vec<Rule>> {
    let files = m.files(sha).await?;
    let there = |p: &str| files.iter().find(|f| f.eq_ignore_ascii_case(p)).cloned();
    let mut wanted: Vec<(String, String)> = PLACES.iter().filter_map(|(p, about)| Some((there(p)?, about.to_string()))).collect();
    let mut folders: Vec<&str> = touched.iter().flat_map(|t| t.match_indices('/').map(|(i, _)| &t[..i])).collect();
    folders.sort();
    folders.dedup();
    for d in folders {
        for n in ["AGENTS.md", "CLAUDE.md"] {
            if let Some(p) = there(&format!("{d}/{n}")) {
                wanted.push((p, format!("Instructions for {d}")));
            }
        }
    }
    let (mut out, mut room): (Vec<Rule>, usize) = (vec![], ALL);
    for (path, about) in wanted {
        if room < 500 || out.iter().any(|r| r.path == path) {
            continue;
        }
        let Some(text) = m.text(sha, &path).await? else { continue };
        let text = ghost_core::util::clip_middle(text.trim(), EACH.min(room));
        // Several tools often get the same text under different names, or a file that only points to another.
        if text.is_empty() || out.iter().any(|r| r.text == text) {
            continue;
        }
        room = room.saturating_sub(text.len());
        out.push(Rule { path, about, text });
    }
    Ok(out)
}

pub fn section(rules: &[Rule]) -> String {
    if rules.is_empty() {
        return "This repository has no written instructions. Judge by the code around the change.".into();
    }
    rules.iter().map(|r| format!("## {} ({})\n\n{}", r.path, r.about, r.text)).collect::<Vec<_>>().join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_change_cant_bring_its_own_rules() {
        let d = tempfile::tempdir().unwrap();
        let m = crate::mirror::tests::sample(d.path()).await;
        let r = m.range("main", "work").await.unwrap();
        let rules = read(&m, &r.onto, &["src/tide.js".into()]).await.unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].text, "Every function needs a test.");
        assert!(section(&rules).contains("AGENTS.md") && section(&[]).contains("no written"));
    }
}
