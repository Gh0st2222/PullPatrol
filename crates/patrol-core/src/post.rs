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
    /// The line is one that the change removes, counted as before the change.
    pub old: bool,
    /// New text for exactly these lines, which the author can take over with one click.
    pub replace: Option<String>,
}

/// GitHub's own form for a proposal. The fence has to be longer than any inside of it.
fn proposal(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    format!("\n\n{fence}suggestion\n{text}\n{fence}")
}

/// Sorts remarks into those GitHub can attach to a line, and the text for those it can't.
pub fn place(remarks: &[Remark], files: &[File]) -> (Vec<Value>, String) {
    let (mut on, mut off) = (vec![], String::new());
    for r in remarks {
        let f = files.iter().find(|f| f.path == r.path && !f.binary);
        let end = r.end.max(r.line);
        let with = |exact: bool| match &r.replace { Some(t) if exact => format!("{}{}", r.text.trim_end(), proposal(t)), _ => r.text.clone() };
        match f {
            Some(f) if r.old && f.shows_old(r.line) => on.push(json!({"path": r.path, "line": r.line, "side": "LEFT", "body": r.text})),
            Some(f) if !r.old && r.line > 0 && f.shows_range(r.line, end) => on.push(json!({"path": r.path, "start_line": r.line, "start_side": "RIGHT", "line": end, "side": "RIGHT", "body": with(true)})),
            Some(f) if !r.old && r.line > 0 && f.shows(r.line) => on.push(json!({"path": r.path, "line": r.line, "side": "RIGHT", "body": with(end == r.line)})),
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

/// Deletes the branch of a merged pull request. Not when another one builds on it, because GitHub would close that.
pub async fn drop_branch(slug: &Slug, branch: &str) -> anyhow::Result<()> {
    let on_it = rest("GET", &format!("repos/{slug}/pulls?state=open&per_page=1&base={}", crate::gh::encode(branch)), None).await?;
    if let Some(n) = on_it.as_array().and_then(|a| a.first()).and_then(|p| p["number"].as_u64()) {
        bail!("Pull request #{n} builds on it.");
    }
    match rest("DELETE", &format!("repos/{slug}/git/refs/heads/{}", crate::gh::encode(branch)), None).await {
        // The repository may do this by itself after a merge.
        Err(e) if e.to_string().contains("Reference does not exist") => Ok(()),
        done => done.map(|_| ()),
    }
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
    /// The signed-in account. Without the right to push, the branch goes to its fork.
    pub me: &'a str,
    pub can_push: bool,
}

/// GitHub's words for a rule that lets nobody make a branch of this name. A push that was stopped because of a secret is another matter, and no fork is a way around that.
fn no_new_branch(e: &str) -> bool {
    e.contains("creations being restricted") && !e.to_lowercase().contains("push protection")
}

/// The fork of this account. Asking for one that exists gives back that one.
async fn fork(slug: &Slug) -> anyhow::Result<String> {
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
    Ok(name)
}

/// Pushes a branch that has no pull request yet. A name the app didn't choose must not be that of a branch that is there already.
async fn push_new(dir: &Path, to: &str, branch: &str) -> anyhow::Result<()> {
    let base = std::env::var("PULLPATROL_GIT").unwrap_or_else(|_| "https://github.com".into());
    let (url, what, unless) = (format!("{base}/{to}.git"), format!("HEAD:refs/heads/{branch}"), format!("--force-with-lease=refs/heads/{branch}:"));
    let mut args = vec!["push", "-q"];
    if !branch.starts_with(crate::work::BRANCH) {
        args.push(&unless);
    }
    args.extend(["--", &url, &what]);
    git_net(dir, &args).await.map(|_| ()).map_err(|e| if e.to_string().contains("stale info") { anyhow::anyhow!("{to} has another branch with the name {branch} already. Rename the one in the agent's folder first.") } else { e })
}

/// Pushes new commits to the branch of a pull request that is open already. Never over somebody else's.
pub async fn push(dir: &Path, to: &str, branch: &str) -> anyhow::Result<()> {
    let base = std::env::var("PULLPATROL_GIT").unwrap_or_else(|_| "https://github.com".into());
    git_net(dir, &["push", "-q", "--", &format!("{base}/{to}.git"), &format!("HEAD:refs/heads/{branch}")]).await.map(|_| ()).map_err(|e| {
        let e = e.to_string();
        if ["fetch first", "non-fast-forward", "[rejected]"].iter().any(|w| e.contains(w)) { anyhow::anyhow!("Somebody else has pushed to this branch meanwhile. Let the agent go on once more, then it takes that in.") } else { anyhow::anyhow!("The commits couldn't be pushed. {e}") }
    })
}

/// Pushes the branch and opens a pull request. Returns its number, its address and the repository the branch is in.
pub async fn offer(slug: &Slug, o: Offer<'_>) -> anyhow::Result<(u64, String, String)> {
    ensure!(!o.title.trim().is_empty(), "Write a title first.");
    ensure!(o.branch != o.base, "The work is on {} itself. A pull request needs a branch of its own.", o.base);
    let mut to = if o.can_push { slug.to_string() } else { fork(slug).await? };
    if let Err(e) = push_new(o.dir, &to, o.branch).await {
        // The right to push doesn't mean that every branch may be made. Nobody can fork what is their own.
        ensure!(o.can_push && !slug.owner.eq_ignore_ascii_case(o.me) && no_new_branch(&e.to_string()), "The branch couldn't be pushed. {e}");
        to = fork(slug).await.map_err(|f| anyhow::anyhow!("The rules of {slug} don't allow a new branch with the name {}, and there is no fork to push it to. {f}", o.branch))?;
        push_new(o.dir, &to, o.branch).await.map_err(|e| anyhow::anyhow!("The rules of {slug} don't allow a new branch with the name {}, and it couldn't be pushed to {to} either. {e}", o.branch))?;
    }
    let from = if to == slug.to_string() { o.branch.to_string() } else { format!("{}:{}", o.me, o.branch) };
    let v = rest("POST", &format!("repos/{slug}/pulls"), Some(json!({"title": o.title.trim(), "head": from, "base": o.base, "body": o.body.trim(), "draft": o.draft, "maintainer_can_modify": true}))).await?;
    Ok((v["number"].as_u64().unwrap_or(0), s(&v["html_url"]), to))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remarks_go_where_github_takes_them() {
        let files = crate::diff::parse("diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -3,3 +3,4 @@\n one\n+two\n three\n four\n");
        let r = |path: &str, line, end, text: &str| Remark { path: path.into(), line, end, text: text.into(), ..Default::default() };
        let (on, off) = place(&[r("a.rs", 4, 4, "here"), r("a.rs", 4, 6, "range"), r("a.rs", 4, 40, "too long"), r("a.rs", 90, 90, "far\naway"), r("b.rs", 0, 0, "file"), r("", 0, 0, "all")], &files);
        assert_eq!(on.len(), 3);
        assert_eq!((on[0]["line"].as_u64(), on[0]["start_line"].is_null()), (Some(4), true));
        assert_eq!((on[1]["start_line"].as_u64(), on[1]["line"].as_u64()), (Some(4), Some(6)));
        assert_eq!(on[2]["line"], 4);
        assert_eq!(off, "\n- `a.rs:90`: far\n  away\n- `b.rs`: file\n- all");
    }

    #[test]
    fn only_a_rule_about_names_leads_to_the_fork() {
        assert!(no_new_branch("remote: error: GH013: Repository rule violations found for refs/heads/patrol/issue-7.\nremote: - Cannot create ref due to creations being restricted."));
        assert!(!no_new_branch("remote: error: GH013: Repository rule violations found for refs/heads/x.\nremote: - GITHUB PUSH PROTECTION\nremote: - Push cannot contain secrets"));
        assert!(!no_new_branch("remote: - Cannot create ref due to creations being restricted.\nremote: - GITHUB PUSH PROTECTION") && !no_new_branch("fatal: unable to access"));
    }

    #[test]
    fn proposals_only_stand_on_their_exact_lines() {
        let files = crate::diff::parse("diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -3,4 +3,4 @@\n one\n-zwei\n+two\n three\n four\n");
        let r = |line, end, old, replace: Option<&str>| Remark { path: "a.rs".into(), line, end, old, text: "Better".into(), replace: replace.map(Into::into) };
        let (on, off) = place(&[r(4, 4, false, Some("2")), r(4, 40, false, Some("2")), r(4, 4, true, None), r(90, 90, false, Some("2")), r(4, 5, false, Some("a\n```\nb"))], &files);
        assert_eq!(on[0]["body"], "Better\n\n```suggestion\n2\n```");
        assert_eq!((on[1]["body"].as_str(), on[2]["side"].as_str(), on.len()), (Some("Better"), Some("LEFT"), 4));
        assert_eq!(on[3]["body"], "Better\n\n````suggestion\na\n```\nb\n````");
        assert!(off.contains("`a.rs:90`: Better") && !off.contains("suggestion"));
    }
}
