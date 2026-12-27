//! PullPatrol in a terminal. It shares its settings and its reviews with the app, and posts nothing.

use patrol_core::gh::{self, Slug};
use patrol_core::mirror::Mirror;
use patrol_core::queue::Wish;
use patrol_core::review::{Choice, Grade, Review, State, Weight};
use patrol_core::triage::Triage;
use patrol_core::tripwire::{Level, Wire};
use patrol_core::{News, Patrol};
use std::io::IsTerminal;
use std::sync::{Arc, Mutex};

const HELP: &str = "PullPatrol looks after pull requests and issues.

  patrol pulls  owner/repo            the open pull requests
  patrol issues owner/repo            the open issues
  patrol look   owner/repo#12         what a pull request touches, and its warning signs (no AI)
  patrol review owner/repo#12 [wish]  three AI reviewers and a lead look at a pull request
  patrol triage owner/repo#12         an AI looks at an issue: is it real, clear and fitting?

  --json   print the result as JSON

It uses your GitHub account through gh, and the AI service you connected in the app. It never posts anything.
A review ends with exit code 0 if it recommends approval, and with 3 if it doesn't.";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let json = args.iter().any(|a| a == "--json");
    args.retain(|a| a != "--json");
    let (cmd, on) = (args.first().map_or("help", String::as_str), args.get(1).cloned().unwrap_or_default());
    if matches!(cmd, "help" | "--help" | "-h") {
        return println!("{HELP}");
    }
    if matches!(cmd, "--version" | "-V" | "version") {
        return println!("patrol {}", env!("CARGO_PKG_VERSION"));
    }
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let code = rt.block_on(run(cmd, &on, &args.get(2..).unwrap_or_default().join(" "), json)).unwrap_or_else(|e| {
        eprintln!("{e:#}");
        1
    });
    std::process::exit(code);
}

fn place(s: &str) -> anyhow::Result<(Slug, u64)> {
    let s = s.trim().trim_end_matches('/');
    let cut = s.rsplit_once('#').or_else(|| s.rsplit_once("/pull/")).or_else(|| s.rsplit_once("/issues/"));
    match cut.map(|(r, n)| (r, n.trim().parse())) {
        Some((r, Ok(n))) => Ok((Slug::parse(r)?, n)),
        _ => anyhow::bail!("Write it like owner/repo#12, or paste the address from GitHub."),
    }
}

async fn run(cmd: &str, on: &str, rest: &str, json: bool) -> anyhow::Result<i32> {
    match cmd {
        "pulls" => {
            let p = gh::pulls(&Slug::parse(on)?, "open", None).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&p.items)?);
                return Ok(0);
            }
            for x in &p.items {
                println!("#{:<6} {}\n        {} · +{} -{} in {} files{}{}", x.number, x.title, x.author, x.added, x.removed, x.files, if x.draft { " · draft" } else { "" }, if x.conflicts { " · conflicts" } else { "" });
            }
            println!("{} open pull requests", p.total);
        }
        "issues" => {
            let p = gh::issues(&Slug::parse(on)?, "open", None).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&p.items)?);
                return Ok(0);
            }
            for x in &p.items {
                println!("#{:<6} {}\n        {} · {} comments", x.number, x.title, x.author, x.comments);
            }
            println!("{} open issues", p.total);
        }
        "look" => {
            let (slug, n) = place(on)?;
            let patrol = Patrol::new(Arc::new(|_| {}));
            let page = gh::pull_page(&slug, n).await?;
            let change = patrol.pull_diff(&slug, n, &page.pull.base, &page.pull.head).await?;
            let files = &change.files;
            let wires = patrol.wires(files, &page);
            if json {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({"pull": page.pull, "files": files, "wires": wires}))?);
                return Ok(0);
            }
            println!("{}\n", page.pull.title);
            for f in files {
                println!("  {:<8} +{:<5} -{:<5} {}", f.kind, f.added, f.removed, f.path);
            }
            println!();
            signs(&wires);
        }
        "review" => {
            let (slug, n) = place(on)?;
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let patrol = Patrol::new(Arc::new(move |e| if let News::Review { review } = e { let _ = tx.send(*review); }));
            patrol.want_review(&slug, n, "", Wish { text: rest.into(), own: true, now: true, ..Default::default() })?;
            let said = Mutex::new(String::new());
            while let Some(r) = rx.recv().await {
                if r.state == State::Running {
                    let line = format!("{}{}", r.step, r.axes.iter().map(|a| format!("  {}: {}", a.id, a.grade.map_or(a.step.clone(), |g| word(g).into()))).collect::<String>());
                    let mut last = said.lock().unwrap();
                    if std::io::stderr().is_terminal() && *last != line {
                        eprintln!("{line}");
                        *last = line;
                    }
                    continue;
                }
                while patrol.running() > 0 {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
                if json { println!("{}", serde_json::to_string_pretty(&r)?) } else { show(&r) }
                return Ok(match (r.state, r.verdict.map(|v| v.choice)) {
                    (State::Done, Some(Choice::Approve)) => 0,
                    (State::Done, _) => 3,
                    _ => 1,
                });
            }
        }
        "triage" => {
            let (slug, n) = place(on)?;
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let patrol = Patrol::new(Arc::new(move |e| if let News::Triage { triage } = e { let _ = tx.send(*triage); }));
            let _ = Mirror::at(&slug).ready().await?;
            let _ = patrol.issues(&slug, "open", None).await?;
            patrol.want_triage(&slug, n, true)?;
            while let Some(t) = rx.recv().await {
                if t.state == State::Running {
                    continue;
                }
                while patrol.running() > 0 {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
                if json { println!("{}", serde_json::to_string_pretty(&t)?) } else { show_triage(&t) }
                return Ok(i32::from(t.state != State::Done));
            }
        }
        _ => anyhow::bail!("There is no command \"{cmd}\".\n\n{HELP}"),
    }
    Ok(0)
}

fn word(g: Grade) -> &'static str {
    match g {
        Grade::Pass => "pass",
        Grade::Concerns => "concerns",
        Grade::Fail => "fail",
    }
}

fn signs(wires: &[Wire]) {
    if wires.is_empty() {
        return println!("No warning signs.");
    }
    println!("Warning signs");
    for w in wires {
        let l = match w.level { Level::Danger => "DANGER ", Level::Caution => "caution", Level::Info => "note   " };
        let at = if w.path.is_empty() { String::new() } else if w.line > 0 { format!(" ({}:{})", w.path, w.line) } else { format!(" ({})", w.path) };
        println!("  {l} {}{at}\n          {}", w.title, w.explain);
    }
}

fn list(name: &str, items: &[String]) {
    if !items.is_empty() {
        println!("{name}");
        items.iter().for_each(|i| println!("  - {i}"));
    }
}

fn show(r: &Review) {
    println!("{}#{} {}\n", r.repo, r.number, r.title);
    if r.state != State::Done {
        return println!("The review didn't finish. {}", r.error);
    }
    if let Some(b) = &r.brief {
        println!("{}\n", b.summary);
        list("Adds", &b.adds);
        list("Changes", &b.changes);
        list("Removes", &b.removes);
        println!();
    }
    for a in &r.axes {
        println!("  {:<6} {:<9} {}", a.id, a.grade.map_or("no answer", word), a.headline);
    }
    println!();
    signs(&r.wires);
    println!();
    for f in r.standing() {
        let w = match f.weight { Weight::Blocker => "blocker", Weight::Warning => "warning", Weight::Note => "note" };
        println!("  [{w}] {} ({}:{})\n      {}", f.title, f.path, f.line, f.explain);
    }
    if let Some(v) = &r.verdict {
        println!("\nRecommendation: {}\n{}", match v.choice { Choice::Approve => "approve", Choice::RequestChanges => "request changes", Choice::Comment => "comment", Choice::Decline => "decline" }, v.why);
        if !v.held.is_empty() {
            println!("{}", v.held);
        }
    }
}

fn show_triage(t: &Triage) {
    println!("{}#{} {}\n", t.repo, t.number, t.title);
    if t.state != State::Done {
        return println!("This didn't finish. {}", t.error);
    }
    println!("{}\n", t.summary);
    for a in &t.answers {
        println!("  {:<6} {:<9} {}", a.id, a.grade.map_or("no answer", word), a.why);
    }
    println!();
    list("Missing", &t.missing);
    list("Plan", &t.plan);
    println!("Next: {}. {}", t.next, t.why);
}
