//! Pull requests whose checks haven't run, why that is, and how they get started.
//!
//! GitHub holds the checks of outsiders back until somebody with write access approves them, because they run the code of a stranger.
//! And now and then it starts none at all. Closing a pull request and opening it again makes up for that.

use crate::gh::{graphql, rest, Slug};
use anyhow::{bail, ensure};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Idle {
    pub number: u64,
    pub title: String,
    pub author: String,
    pub head: String,
    /// The workflows GitHub holds back. If there are none, it hasn't started anything.
    pub held: Vec<String>,
    /// Files of the change that decide what the checks do.
    pub ci: Vec<String>,
    /// There are more files than were looked at, so `ci` may lack some.
    pub unseen: bool,
    /// Without a run, nothing starts before the conflicts are solved.
    pub conflicts: bool,
    #[serde(skip)]
    runs: Vec<u64>,
    #[serde(skip)]
    open: bool,
}

const ASKED: &str = "number title state author{login} headRefOid mergeable files(first:100){totalCount nodes{path}} tip:commits(last:1){nodes{commit{statusCheckRollup{state} checkSuites(first:100){nodes{conclusion workflowRun{databaseId event workflow{name}}}}}}}";
const MOST: usize = 300;

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().into()
}
fn nodes(v: &Value) -> &[Value] {
    v["nodes"].as_array().map_or(&[], |l| l)
}

/// How one stands, and whether any check at all has to do with it. `held` and `runs` are empty if nothing is held back.
fn read(v: &Value) -> (Idle, bool) {
    let tip = &v["tip"]["nodes"][0]["commit"];
    // The newest run of each workflow counts. Only those for the pull request itself: others answer to comments, for example.
    let mut last: Vec<(String, u64, &str)> = vec![];
    for s in nodes(&tip["checkSuites"]).iter().filter(|s| s["workflowRun"]["event"] == "pull_request") {
        let (name, id, how) = (text(&s["workflowRun"]["workflow"]["name"]), s["workflowRun"]["databaseId"].as_u64().unwrap_or(0), s["conclusion"].as_str().unwrap_or(""));
        match last.iter_mut().find(|l| l.0 == name) {
            Some(l) if l.1 < id => *l = (name, id, how),
            Some(_) => {}
            None => last.push((name, id, how)),
        }
    }
    let ran = !tip["statusCheckRollup"].is_null() || last.iter().any(|l| !matches!(l.2, "ACTION_REQUIRED" | "STARTUP_FAILURE"));
    last.retain(|l| l.2 == "ACTION_REQUIRED" && l.1 > 0);
    last.sort();
    let files: Vec<String> = nodes(&v["files"]).iter().map(|f| text(&f["path"])).collect();
    // GitHub lists files by their names. If the first hundred go beyond this folder, nothing of it is missing.
    let unseen = v["files"]["totalCount"].as_u64().unwrap_or(0) as usize > files.len() && !(files.is_sorted() && files.last().is_some_and(|f| f.as_str() > ".github0"));
    let i = Idle {
        number: v["number"].as_u64().unwrap_or(0),
        title: text(&v["title"]),
        author: v["author"]["login"].as_str().unwrap_or("ghost").into(),
        head: text(&v["headRefOid"]),
        ci: files.into_iter().filter(|f| f.starts_with(".github/workflows/") || f.starts_with(".github/actions/")).collect(),
        unseen,
        conflicts: v["mergeable"] == "CONFLICTING",
        held: last.iter().map(|l| l.0.clone()).collect(),
        runs: last.iter().map(|l| l.1).collect(),
        open: v["state"] == "OPEN",
    };
    (i, ran)
}

/// Those that wait. In a project without checks nothing is missing.
fn pick(all: Vec<(Idle, bool)>) -> Vec<Idle> {
    if !all.iter().any(|(i, ran)| *ran || !i.held.is_empty()) {
        return vec![];
    }
    all.into_iter().filter(|(i, ran)| !i.held.is_empty() || !ran).map(|(i, _)| i).collect()
}

/// All open pull requests of a repository with checks that haven't run.
pub async fn find(slug: &Slug) -> anyhow::Result<Vec<Idle>> {
    let q = format!("query($o:String!,$n:String!,$a:String){{repository(owner:$o,name:$n){{pullRequests(first:50,after:$a,states:[OPEN],orderBy:{{field:UPDATED_AT,direction:DESC}}){{pageInfo{{hasNextPage endCursor}} nodes{{{ASKED}}}}}}}}}");
    let (mut all, mut after): (Vec<(Idle, bool)>, _) = (vec![], None::<String>);
    loop {
        let d = graphql(&q, json!({"o": slug.owner, "n": slug.name, "a": after})).await?;
        let p = &d["repository"]["pullRequests"];
        for x in nodes(p).iter().map(read) {
            // One that was changed meanwhile has moved to the front and comes twice.
            if !all.iter().any(|(o, _)| o.number == x.0.number) {
                all.push(x);
            }
        }
        after = (p["pageInfo"]["hasNextPage"] == true && all.len() < MOST).then(|| text(&p["pageInfo"]["endCursor"]));
        if after.is_none() {
            return Ok(pick(all));
        }
    }
}

async fn one(slug: &Slug, number: u64) -> anyhow::Result<(Idle, bool)> {
    let q = format!("query($o:String!,$n:String!,$i:Int!){{repository(owner:$o,name:$n){{pullRequest(number:$i){{{ASKED}}}}}}}");
    let d = graphql(&q, json!({"o": slug.owner, "n": slug.name, "i": number})).await?;
    let p = &d["repository"]["pullRequest"];
    ensure!(p.is_object(), "GitHub didn't find it.");
    Ok(read(p))
}

async fn approve(slug: &Slug, i: &Idle) -> anyhow::Result<()> {
    for (id, name) in i.runs.iter().zip(&i.held) {
        if let Err(e) = rest("POST", &format!("repos/{slug}/actions/runs/{id}/approve"), None).await {
            bail!("GitHub didn't start \"{name}\": {e}");
        }
    }
    Ok(())
}

/// Starts the checks of one version. What was held back is approved. If there is nothing to approve and `again` is set, the pull request is closed and opened again.
/// Only the version that was looked at: whatever came after it may do something else.
pub async fn start(slug: &Slug, number: u64, head: &str, again: bool) -> anyhow::Result<()> {
    let same = |i: &Idle| {
        ensure!(i.open, "It isn't open any more.");
        ensure!(i.head == head, "It has new commits since you looked.");
        anyhow::Ok(())
    };
    let (i, ran) = one(slug, number).await?;
    same(&i)?;
    if !i.held.is_empty() {
        return approve(slug, &i).await;
    }
    if ran {
        return Ok(());
    }
    ensure!(!i.conflicts, "It has conflicts. GitHub starts no checks until they are solved.");
    ensure!(again, "GitHub holds nothing back here.");
    let at = format!("repos/{slug}/issues/{number}");
    rest("PATCH", &at, Some(json!({"state": "closed"}))).await?;
    // It must not stay closed because of one lost answer.
    let mut tries = 0;
    while let Err(e) = rest("PATCH", &at, Some(json!({"state": "open"}))).await {
        tries += 1;
        if tries == 4 {
            bail!("It is closed now, and opening it again didn't work: {e} Please open it on GitHub.");
        }
        tokio::time::sleep(Duration::from_secs(tries)).await;
    }
    // The new checks of an outsider are held back as well, and it takes GitHub a few seconds to make them.
    for wait in [1, 2, 3, 4, 5] {
        tokio::time::sleep(Duration::from_secs(wait)).await;
        let (i, ran) = one(slug, number).await?;
        same(&i)?;
        if !i.held.is_empty() {
            return approve(slug, &i).await;
        }
        if ran {
            return Ok(());
        }
    }
    bail!("It was closed and opened again, but GitHub has started nothing. Maybe none of the project's checks are meant for the files it changes.")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suite(name: &str, id: u64, event: &str, how: Value) -> Value {
        json!({"conclusion": how, "workflowRun": {"databaseId": id, "event": event, "workflow": {"name": name}}})
    }
    fn asked(number: u64, rollup: Value, suites: Value, files: &[&str], all: usize) -> (Idle, bool) {
        read(&json!({"number": number, "title": "x", "state": "OPEN", "author": null, "headRefOid": "a", "mergeable": "MERGEABLE",
            "files": {"totalCount": all, "nodes": files.iter().map(|f| json!({"path": f})).collect::<Vec<_>>()},
            "tip": {"nodes": [{"commit": {"statusCheckRollup": rollup, "checkSuites": {"nodes": suites}}}]}}))
    }

    #[test]
    fn finds_what_is_held_back() {
        let held = || json!("ACTION_REQUIRED");
        let (i, ran) = asked(1, Value::Null, json!([suite("build", 5, "pull_request", held()), suite("build", 9, "pull_request", held()), suite("lint", 6, "pull_request", held()),
            suite("moderator", 7, "pull_request_review_comment", held()), suite("labels", 8, "pull_request_target", json!("STARTUP_FAILURE")), json!({"conclusion": null, "workflowRun": null})]), &["src/a.rs"], 1);
        assert_eq!((i.held.as_slice(), i.runs.as_slice(), ran), (&["build".to_string(), "lint".into()][..], &[9, 6][..], false));
        // Held back at first and approved later: only the newest run counts.
        let (i, ran) = asked(2, json!({"state": "SUCCESS"}), json!([suite("build", 9, "pull_request", json!("SUCCESS")), suite("build", 5, "pull_request", held())]), &[], 0);
        assert!(i.held.is_empty() && ran);
        // Some have run, and one still waits.
        let (i, ran) = asked(3, json!({"state": "SUCCESS"}), json!([suite("build", 9, "pull_request", held())]), &[], 0);
        assert!(ran && pick(vec![(i, ran)]).len() == 1);
    }

    #[test]
    fn nothing_is_missing_without_checks() {
        let none = |n| asked(n, Value::Null, json!([]), &[], 0);
        assert!(pick(vec![none(1), none(2)]).is_empty());
        let good = asked(3, json!({"state": "SUCCESS"}), json!([]), &[], 0);
        assert_eq!(pick(vec![none(1), good]).iter().map(|i| i.number).collect::<Vec<_>>(), [1]);
        // Just started, and nothing is reported yet.
        let new = asked(4, Value::Null, json!([suite("build", 1, "pull_request", Value::Null)]), &[], 0);
        assert!(pick(vec![new]).is_empty());
    }

    #[test]
    fn sees_changes_of_the_checks_themselves() {
        let ci = |files: &[&str], all| { let i = asked(1, Value::Null, json!([]), files, all).0; (i.ci.len(), i.unseen) };
        assert_eq!(ci(&[".github/ISSUE_TEMPLATE.md", ".github/workflows/build.yml", "a.rs"], 3), (1, false));
        assert_eq!(ci(&[".gitignore", "a.rs"], 400), (0, false));
        assert_eq!(ci(&[".cargo/config.toml", ".github/a.md"], 400), (0, true));
    }
}
