//! Everything that changes something on GitHub. Each function is called by a click, never by a model.

use crate::diff::File;
use crate::gh::{head, rest, s, Slug};
use crate::proc::git_net;
use crate::review::Choice;
use anyhow::{bail, ensure};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;

/// A remark on a line, chosen from the findings.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Remark {
    pub path: String,
    pub line: u32,
    pub end: u32,
    pub text: String,
}

/// Sorts remarks into those GitHub can attach to a line, and the text for those it can't.
pub fn place(remarks: &[Remark], files: &[File]) -> (Vec<Value>, String) {
    let (mut on, mut off) = (vec![], String::new());
    for r in remarks {
        let f = files.iter().find(|f| f.path == r.path && !f.binary);
        let end = r.end.max(r.line);
        match f {
            Some(f) if r.line > 0 && f.shows_range(r.line, end) => on.push(json!({"path": r.path, "start_line": r.line, "start_side": "RIGHT", "line": end, "side": "RIGHT", "body": r.text})),
            Some(f) if r.line > 0 && f.shows(r.line) => on.push(json!({"path": r.path, "line": r.line, "side": "RIGHT", "body": r.text})),
            _ => {
                let at = match (r.path.is_empty(), r.line) { (true, _) => String::new(), (_, 0) => format!("`{}`: ", r.path), (_, n) => format!("`{}:{n}`: ", r.path) };
                off.push_str(&format!("\n- {at}{}", r.text.trim().replace('\n', "\n  ")));
            }
        }
    }
    (on, off)
}

/// Sends a review. `seen` is the commit the user looked at. An approval is refused when there is a newer one.
pub async fn review(slug: &Slug, number: u64, seen: &str, choice: Choice, body: &str, remarks: &[Remark], files: &[File]) -> anyhow::Result<String> {
    let event = match choice {
        Choice::Approve => "APPROVE",
        Choice::RequestChanges => "REQUEST_CHANGES",
        Choice::Comment => "COMMENT",
        Choice::Decline => bail!("Declining is not a review."),
    };
    if choice == Choice::Approve {
        still_there(slug, number, seen).await?;
    }
    let (on, off) = place(remarks, files);
    let body = format!("{}{}", body.trim(), if off.is_empty() { off } else { format!("\n{off}") });
    ensure!(choice == Choice::Approve || !body.trim().is_empty() || !on.is_empty(), "Write something first.");
    let v = rest("POST", &format!("repos/{slug}/pulls/{number}/reviews"), Some(json!({"commit_id": seen, "event": event, "body": body.trim(), "comments": on}))).await?;
    Ok(s(&v["html_url"]))
}

async fn still_there(slug: &Slug, number: u64, seen: &str) -> anyhow::Result<()> {
    let (now, state) = head(slug, number).await?;
    ensure!(state == "open", "This pull request isn't open any more.");
    ensure!(now == seen, "There are newer commits than the ones you looked at. Nothing was sent. Reload and look at them first.");
    Ok(())
}

/// Merges exactly the commit the user looked at. GitHub refuses if there is a newer one.
pub async fn merge(slug: &Slug, number: u64, seen: &str, how: &str) -> anyhow::Result<()> {
    ensure!(["squash", "merge", "rebase"].contains(&how), "There is no such way to merge.");
    still_there(slug, number, seen).await?;
    let v = rest("PUT", &format!("repos/{slug}/pulls/{number}/merge"), Some(json!({"sha": seen, "merge_method": how}))).await?;
    ensure!(v["merged"] == true, "GitHub didn't merge it. {}", s(&v["message"]));
    Ok(())
}

/// A comment on an issue or a pull request.
pub async fn comment(slug: &Slug, number: u64, body: &str) -> anyhow::Result<String> {
    ensure!(!body.trim().is_empty(), "Write something first.");
    let v = rest("POST", &format!("repos/{slug}/issues/{number}/comments"), Some(json!({"body": body.trim()}))).await?;
    Ok(s(&v["html_url"]))
}

/// Closes an issue or a pull request, after a comment if there is one. `reason` is "completed", "not_planned" or empty.
pub async fn close(slug: &Slug, number: u64, body: &str, reason: &str) -> anyhow::Result<String> {
    let url = if body.trim().is_empty() { String::new() } else { comment(slug, number, body).await? };
    let mut change = json!({"state": "closed"});
    if ["completed", "not_planned"].contains(&reason) {
        change["state_reason"] = json!(reason);
    }
    let done = rest("PATCH", &format!("repos/{slug}/issues/{number}"), Some(change)).await;
    done.map(|_| url.clone()).map_err(|e| if url.is_empty() { e } else { anyhow::anyhow!("The comment was posted, but closing didn't work: {e}") })
}

pub async fn reopen(slug: &Slug, number: u64) -> anyhow::Result<()> {
    rest("PATCH", &format!("repos/{slug}/issues/{number}"), Some(json!({"state": "open"}))).await.map(|_| ())
}

pub async fn label(slug: &Slug, number: u64, labels: &[String]) -> anyhow::Result<()> {
    ensure!(!labels.is_empty(), "Choose a label first.");
    rest("POST", &format!("repos/{slug}/issues/{number}/labels"), Some(json!({"labels": labels}))).await.map(|_| ())
}

/// Assigns the issue. GitHub ignores the wish in silence when the account has no right to it, so the answer is checked.
pub async fn assign(slug: &Slug, number: u64, user: &str) -> anyhow::Result<()> {
    let v = rest("POST", &format!("repos/{slug}/issues/{number}/assignees"), Some(json!({"assignees": [user]}))).await?;
    let there = v["assignees"].as_array().into_iter().flatten().any(|a| a["login"].as_str().is_some_and(|l| l.eq_ignore_ascii_case(user)));
    ensure!(there, "This account may not be assigned to issues here.");
    Ok(())
}

pub struct Offer<'a> {
    pub dir: &'a Path,
    pub branch: &'a str,
    pub base: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub draft: bool,
    /// Without the right to push, the branch goes to a fork of this account.
    pub fork_of: Option<&'a str>,
}

/// Pushes the branch and opens a pull request.
pub async fn offer(slug: &Slug, o: Offer<'_>) -> anyhow::Result<(u64, String)> {
    ensure!(!o.title.trim().is_empty(), "Write a title first.");
    ensure!(o.branch != o.base, "The work is on {} itself. A pull request needs a branch of its own.", o.base);
    let base = std::env::var("PULLPATROL_GIT").unwrap_or_else(|_| "https://github.com".into());
    let (to, from) = match o.fork_of {
        None => (slug.to_string(), o.branch.to_string()),
        Some(me) => {
            // Asking for a fork that exists gives back that one.
            let v = rest("POST", &format!("repos/{slug}/forks"), Some(json!({"default_branch_only": true}))).await?;
            let name = s(&v["full_name"]);
            ensure!(!name.is_empty(), "GitHub didn't make a fork.");
            // It takes a moment until a new one can be written to.
            for _ in 0..20 {
                if rest("GET", &format!("repos/{name}/branches?per_page=1"), None).await.is_ok_and(|v| v.as_array().is_some_and(|a| !a.is_empty())) {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            }
            (name, format!("{me}:{}", o.branch))
        }
    };
    git_net(o.dir, &["push", "-q", "--", &format!("{base}/{to}.git"), &format!("HEAD:refs/heads/{}", o.branch)]).await.map_err(|e| anyhow::anyhow!("The branch couldn't be pushed. {e}"))?;
    let v = rest("POST", &format!("repos/{slug}/pulls"), Some(json!({"title": o.title.trim(), "head": from, "base": o.base, "body": o.body.trim(), "draft": o.draft, "maintainer_can_modify": true}))).await?;
    Ok((v["number"].as_u64().unwrap_or(0), s(&v["html_url"])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remarks_go_where_github_takes_them() {
        let files = crate::diff::parse("diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -3,3 +3,4 @@\n one\n+two\n three\n four\n");
        let r = |path: &str, line, end, text: &str| Remark { path: path.into(), line, end, text: text.into() };
        let (on, off) = place(&[r("a.rs", 4, 4, "here"), r("a.rs", 4, 6, "range"), r("a.rs", 4, 40, "too long"), r("a.rs", 90, 90, "far\naway"), r("b.rs", 0, 0, "file"), r("", 0, 0, "all")], &files);
        assert_eq!(on.len(), 3);
        assert_eq!((on[0]["line"].as_u64(), on[0]["start_line"].is_null()), (Some(4), true));
        assert_eq!((on[1]["start_line"].as_u64(), on[1]["line"].as_u64()), (Some(4), Some(6)));
        assert_eq!(on[2]["line"], 4);
        assert_eq!(off, "\n- `a.rs:90`: far\n  away\n- `b.rs`: file\n- all");
    }
}
