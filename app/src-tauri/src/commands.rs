//! What the interface can ask for.

use crate::App;
use patrol_core::diff::File;
use patrol_core::gh::{self, Account, Issue, IssuePage, Page, Pull, PullPage, Repo, Slug};
use patrol_core::ghost_core::config::Mode;
use patrol_core::ghost_core::engine::Answer;
use patrol_core::ghost_core::services::Service;
use patrol_core::patrol::{Claim, Reply};
use patrol_core::review::Review;
use patrol_core::store::Choices;
use patrol_core::work::Work;
use patrol_core::{media, post, Patrol};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_opener::OpenerExt;

type Res<T> = Result<T, String>;

fn e(x: impl std::fmt::Display) -> String {
    format!("{x:#}")
}
fn slug(s: &str) -> Res<Slug> {
    Slug::parse(s).map_err(e)
}

pub fn all() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        boot, ready, quit, account, sign_in, my_repos, add_repo, open_repo, refresh_repo, remove_repo, pulls, issues, opinions, pull, pull_diff, issue, review, triage, stop, reply, merge, comment, close_issue, reopen, label, assign, claim, work_diff, work_log,
        send_back, answer, set_mode, open_pull, discard, choices, prefer, services, connect, disconnect, models, take_from_ghost, open_link, open_folder, save_media
    ]
}

fn settings(p: &Patrol) -> Value {
    let s = p.engine.settings();
    json!({"ready": s.ready(), "model": s.model, "effort": s.effort, "theme": s.theme, "text_size": s.text_size, "choices": p.choices(), "ghost": p.from_ghost()})
}

#[tauri::command]
async fn boot(app: State<'_, App>) -> Res<Value> {
    let (p, account) = (&app.patrol, gh::account().await);
    Ok(json!({"account": account, "book": p.book(), "settings": settings(p), "works": p.works(), "version": env!("CARGO_PKG_VERSION"), "home": patrol_core::ghost_core::util::home()}))
}

/// The window stays hidden until the interface has drawn itself, so it never flashes white.
#[tauri::command]
async fn ready(w: WebviewWindow) -> Res<()> {
    w.show().map_err(e)
}
#[tauri::command]
async fn quit(app: AppHandle) {
    app.exit(0);
}

// ---- GitHub

#[tauri::command]
async fn account() -> Res<Account> {
    Ok(gh::account().await)
}
/// Opens a terminal with GitHub's own sign-in. PullPatrol never sees the password or the token.
#[tauri::command]
async fn sign_in() -> Res<()> {
    std::process::Command::new("cmd").args(["/c", "start", "Sign in to GitHub", "cmd", "/k", "gh auth login --hostname github.com --git-protocol https --web && echo. && echo Done. You can close this window."]).spawn().map(|_| ()).map_err(e)
}
#[tauri::command]
async fn my_repos() -> Res<Vec<Value>> {
    gh::my_repos().await.map_err(e)
}
#[tauri::command]
async fn add_repo(app: State<'_, App>, name: String) -> Res<Repo> {
    app.patrol.add_repo(&name).await.map_err(e)
}
#[tauri::command]
async fn open_repo(app: State<'_, App>, name: String) -> Res<()> {
    app.patrol.open_repo(&name).map_err(e)
}
#[tauri::command]
async fn refresh_repo(app: State<'_, App>, name: String) -> Res<Repo> {
    app.patrol.refresh_repo(&name).await.map_err(e)
}
#[tauri::command]
async fn remove_repo(app: State<'_, App>, name: String) -> Res<Value> {
    app.patrol.remove_repo(&name).map_err(e)?;
    Ok(json!(app.patrol.book()))
}
#[tauri::command]
async fn pulls(app: State<'_, App>, repo: String, state: String, after: Option<String>) -> Res<Page<Pull>> {
    app.patrol.pulls(&slug(&repo)?, &state, after.as_deref()).await.map_err(e)
}
#[tauri::command]
async fn issues(app: State<'_, App>, repo: String, state: String, after: Option<String>) -> Res<Page<Issue>> {
    app.patrol.issues(&slug(&repo)?, &state, after.as_deref()).await.map_err(e)
}
/// All reviews and triages of a repository that are stored here.
#[tauri::command]
async fn opinions(app: State<'_, App>, repo: String) -> Res<Value> {
    Ok(json!({"reviews": app.patrol.reviews_in(&repo), "triages": app.patrol.triages_in(&repo)}))
}
#[tauri::command]
async fn pull(app: State<'_, App>, repo: String, number: u64) -> Res<PullPage> {
    app.patrol.pull_page(&slug(&repo)?, number).await.map_err(e)
}
#[tauri::command]
async fn pull_diff(app: State<'_, App>, repo: String, page: PullPage) -> Res<Value> {
    let files = app.patrol.pull_diff(&slug(&repo)?, page.pull.number, &page.pull.base, &page.pull.head).await.map_err(e)?;
    Ok(json!({"files": *files, "wires": app.patrol.wires(&files, &page)}))
}
#[tauri::command]
async fn issue(repo: String, number: u64) -> Res<IssuePage> {
    gh::issue_page(&slug(&repo)?, number).await.map_err(e)
}

// ---- opinions and answers

#[tauri::command]
async fn review(app: State<'_, App>, repo: String, number: u64, title: String, wish: String) -> Res<Review> {
    app.patrol.start_review(&slug(&repo)?, number, &title, &wish).map_err(e)
}
#[tauri::command]
async fn triage(app: State<'_, App>, repo: String, numbers: Vec<u64>) -> Res<()> {
    numbers.iter().try_for_each(|n| app.patrol.start_triage(&slug(&repo)?, *n).map_err(e))
}
#[tauri::command]
async fn stop(app: State<'_, App>, id: String) -> Res<()> {
    app.patrol.stop(&id);
    Ok(())
}
#[tauri::command]
async fn reply(app: State<'_, App>, repo: String, number: u64, reply: Reply) -> Res<String> {
    app.patrol.reply(&slug(&repo)?, number, reply).await.map_err(e)
}
#[tauri::command]
async fn merge(app: State<'_, App>, repo: String, number: u64, head: String, how: String) -> Res<()> {
    app.patrol.merge(&slug(&repo)?, number, &head, &how).await.map_err(e)
}
#[tauri::command]
async fn comment(app: State<'_, App>, repo: String, number: u64, body: String) -> Res<String> {
    app.patrol.comment(&slug(&repo)?, number, &body).await.map_err(e)
}
#[tauri::command]
async fn close_issue(app: State<'_, App>, repo: String, number: u64, body: String, reason: String) -> Res<()> {
    app.patrol.close_issue(&slug(&repo)?, number, &body, &reason).await.map_err(e)
}
#[tauri::command]
async fn reopen(repo: String, number: u64) -> Res<()> {
    post::reopen(&slug(&repo)?, number).await.map_err(e)
}
#[tauri::command]
async fn label(repo: String, number: u64, labels: Vec<String>) -> Res<()> {
    post::label(&slug(&repo)?, number, &labels).await.map_err(e)
}
#[tauri::command]
async fn assign(app: State<'_, App>, repo: String, number: u64) -> Res<()> {
    let me = app.patrol.book().repos.into_iter().find(|r| r.name == repo).map(|r| r.viewer).ok_or("This repository isn't in your list.")?;
    post::assign(&slug(&repo)?, number, &me).await.map_err(e)
}

// ---- agents

#[tauri::command]
async fn claim(app: State<'_, App>, repo: String, claim: Claim) -> Res<Vec<Work>> {
    app.patrol.claim(&slug(&repo)?, claim).await.map_err(e)
}
#[tauri::command]
async fn work_diff(app: State<'_, App>, id: String) -> Res<Arc<Vec<File>>> {
    app.patrol.work_diff(&id).await.map_err(e)
}
/// The agent's session with all its steps, and the reviewers' opinion of its work.
#[tauri::command]
async fn work_log(app: State<'_, App>, id: String) -> Res<Value> {
    let w = app.patrol.work(&id).map_err(e)?;
    let log = if w.session.is_empty() { Value::Null } else { app.patrol.engine.snapshot(&w.session).map_err(e)? };
    Ok(json!({"log": log, "review": app.patrol.review(&w.review)}))
}
#[tauri::command]
async fn send_back(app: State<'_, App>, id: String, note: String) -> Res<()> {
    app.patrol.send_back(&id, &note).map_err(e)
}
#[tauri::command]
async fn answer(app: State<'_, App>, session: String, ask: String, answer: Answer) -> Res<()> {
    app.patrol.engine.answer(&session, &ask, answer).map_err(e)
}
#[tauri::command]
async fn set_mode(app: State<'_, App>, session: String, mode: Mode) -> Res<()> {
    let live = app.patrol.engine.open(&session).map_err(e)?;
    app.patrol.engine.set_mode(&live, mode);
    Ok(())
}
#[tauri::command]
async fn open_pull(app: State<'_, App>, id: String, title: String, body: String, draft: bool) -> Res<Work> {
    app.patrol.open_pull(&id, &title, &body, draft).await.map_err(e)
}
#[tauri::command]
async fn discard(app: State<'_, App>, id: String) -> Res<()> {
    app.patrol.discard(&id).await.map_err(e)
}

// ---- settings

#[tauri::command]
async fn choices(app: State<'_, App>, choices: Choices) -> Res<Value> {
    app.patrol.set_choices(choices).map_err(e)?;
    Ok(settings(&app.patrol))
}
/// Theme, text size, the model for everything, and how much it thinks. Only what is given changes.
#[tauri::command]
async fn prefer(app: State<'_, App>, change: Value) -> Res<Value> {
    let text = |k: &str| change[k].as_str().map(String::from);
    app.patrol.engine.update_settings(|s| {
        text("theme").into_iter().for_each(|v| s.theme = v);
        text("model").into_iter().for_each(|v| s.model = v);
        text("effort").into_iter().for_each(|v| s.effort = v);
        change["text_size"].as_u64().into_iter().for_each(|v| s.text_size = v.clamp(12, 18) as u8);
    }).map_err(e)?;
    Ok(settings(&app.patrol))
}
#[tauri::command]
async fn services(app: State<'_, App>) -> Res<Vec<Value>> {
    Ok(app.patrol.engine.services())
}
#[tauri::command]
async fn connect(app: State<'_, App>, service: Service, key: String) -> Res<String> {
    app.patrol.engine.connect(service, &key).await.map_err(e)
}
#[tauri::command]
async fn disconnect(app: State<'_, App>, id: String) -> Res<()> {
    app.patrol.engine.disconnect(&id).await.map_err(e)
}
#[tauri::command]
async fn models(app: State<'_, App>) -> Res<Value> {
    let m = app.patrol.engine.refresh_models().await;
    Ok(json!({"models": m, "settings": settings(&app.patrol)}))
}
#[tauri::command]
async fn take_from_ghost(app: State<'_, App>, id: String) -> Res<String> {
    app.patrol.take_from_ghost(&id).await.map_err(e)
}

// ---- outside of the window

#[tauri::command]
async fn open_link(app: AppHandle, url: String) -> Res<()> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Only web addresses are opened.".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(e)
}
/// The folder an agent works in.
#[tauri::command]
async fn open_folder(app: AppHandle, state: State<'_, App>, id: String) -> Res<()> {
    let w = state.patrol.work(&id).map_err(e)?;
    if !Path::new(&w.dir).is_dir() {
        return Err("The folder isn't there.".into());
    }
    app.opener().open_path(w.dir, None::<&str>).map_err(e)
}
/// Keeps a picture or a video where the user wants it.
#[tauri::command]
async fn save_media(state: State<'_, App>, url: Option<String>, repo: String, sha: String, path: String, to: String) -> Res<()> {
    match url {
        Some(u) => std::fs::copy(media::fetch(&u, None).await.map_err(e)?.0, to).map(|_| ()).map_err(e),
        None => std::fs::write(to, state.patrol.blob(&slug(&repo)?, &sha, &path).await.map_err(e)?).map_err(e),
    }
}
