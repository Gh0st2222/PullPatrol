//! What the interface can ask for.

use crate::App;
use patrol_core::diff::File;
use patrol_core::gh::{self, Account, Found, Issue, IssuePage, Page, Pull, PullPage, Repo, Slug};
use patrol_core::ghost_core::engine::Answer;
use patrol_core::ghost_core::services::Service;
use patrol_core::patrol::{Claim, Fresh, GoOn, Reply};
use patrol_core::queue::{Queue, Wish};
use patrol_core::storage::Use;
use patrol_core::store::{Choices, Own};
use patrol_core::talk::Talk;
use patrol_core::team::{self, Team};
use patrol_core::idle::Idle;
use patrol_core::overlap::Clash;
use patrol_core::update::Update;
use patrol_core::watch::Need;
use patrol_core::work::Work;
use patrol_core::{media, post, spend, Patrol};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use tauri::{AppHandle, Manager, State, WebviewWindow};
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
        boot, ready, quit, running, update_check, update_get, update_run, account, sign_in_start, sign_in_poll, my_repos, add_repo, open_repo, refresh_repo, remove_repo, pulls, issues, opinions, pull, pull_diff, issue, review, triage, stop, reply, merge, comment, close_issue, reopen, label, assign, claim, work_diff, work_log,
        send_back, go_on, push_more, work_page, answer, trust, open_pull, discard, inbox, put_aside, look_now, search, pull_since, talk, ask, forget_talk, set_own, forbid, unlearn, draft, storage, clean, spending, savings, queue_move, queue_drop, queue_now, queue_pause, overlaps, idle_checks, start_checks, teams, team_doors, team_make, team_join, team_repos, team_leave, team_members, team_invite, hand_over, put_down, choices, prefer, services, connect, disconnect, models, take_from_ghost, open_link, open_folder, save_media,
        pro_begin, pro_poll, pro_pair_begin, pro_pair_redeem, pro_status, pro_plans, pro_portal, pro_revoke, pro_disconnect,
        account_status, account_start, account_poll, account_checkout, account_logout, account_github, account_avatar
    ]
}

fn settings(p: &Patrol) -> Value {
    let s = p.engine.settings();
    json!({"ready": s.ready(), "model": s.model, "effort": s.effort, "theme": s.theme, "text_size": s.text_size, "choices": p.choices(), "own": p.book().own, "allowed": p.allowed(), "ghost": p.from_ghost()})
}

#[tauri::command]
async fn boot(app: State<'_, App>) -> Res<Value> {
    let (p, book) = (&app.patrol, app.patrol.book());
    // Whoever was signed in the last time gets the window at once — but only while `gh` really keeps a login here:
    // after Sign out there is none, and the window opens straight on the greeting page.
    let known = book.repos.iter().find(|r| r.name == book.open).or(book.repos.first()).map(|r| r.viewer.clone()).filter(|v| !v.is_empty());
    let (account, guess) = match known {
        Some(user) if gh::has_login().await => (Account { git: true, gh: true, user: Some(user), trouble: None }, true),
        _ => (gh::account().await, false),
    };
    // Somebody else is signed in to GitHub than the repositories here belong to: what the old account left goes.
    if let Some(user) = account.user.as_deref() {
        p.claim_login(user);
    }
    let book = p.book();
    Ok(json!({"account": account, "guess": guess, "update": p.update(), "fast": cfg!(target_feature = "avx2"), "book": book, "settings": settings(p), "works": p.works(), "drafts": p.drafts(), "queue": p.queue(), "teams": p.teams(), "version": env!("CARGO_PKG_VERSION"), "home": patrol_core::ghost_core::util::home()}))
}

/// The window stays hidden until the interface has drawn itself, so it never flashes white.
#[tauri::command]
async fn ready(w: WebviewWindow) -> Res<()> {
    w.show().map_err(e)
}
#[tauri::command]
async fn quit(app: AppHandle) {
    leave(&app);
}
fn leave(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        crate::frame::keep(&w);
    }
    app.exit(0);
}
/// How many reviews and agents are at work.
#[tauri::command]
async fn running(app: State<'_, App>) -> Res<usize> {
    Ok(app.patrol.running())
}

// ---- newer versions

#[tauri::command]
async fn update_check(app: State<'_, App>) -> Res<Option<Update>> {
    app.patrol.check_update().await.map_err(e)
}
/// Downloads and checks the installer. The window hears how far it is.
#[tauri::command]
async fn update_get(app: State<'_, App>) -> Res<()> {
    let p = app.patrol.get_update().await.map_err(e)?;
    *app.installer.lock().unwrap() = Some(p);
    Ok(())
}
/// Starts the installer that was checked just before, and makes room for it. It opens the new version when it is done.
#[tauri::command]
async fn update_run(app: AppHandle) -> Res<()> {
    let p = app.state::<App>().installer.lock().unwrap().take().ok_or("The update has to be downloaded first.")?;
    std::process::Command::new(&p).args(["/P", "/R", "/UPDATE"]).spawn().map_err(|x| format!("The installer couldn't be started: {x}"))?;
    leave(&app);
    Ok(())
}

// ---- GitHub

#[tauri::command]
async fn account(app: State<'_, App>) -> Res<Account> {
    let a = gh::account().await;
    if let Some(user) = a.user.as_deref() {
        app.patrol.claim_login(user);
    }
    Ok(a)
}
/// Starts GitHub's own sign-in without a terminal: GitHub returns a one-time code the window shows and the browser
/// opens github.com. PullPatrol never sees the password.
#[tauri::command]
async fn sign_in_start(app: State<'_, App>) -> Res<patrol_core::gh::DeviceStart> {
    app.patrol.device_begin().await.map_err(e)
}
/// One poll of the sign-in started by `sign_in_start`. When GitHub confirms it, the login is stored for `gh` and git.
#[tauri::command]
async fn sign_in_poll(app: State<'_, App>) -> Res<patrol_core::gh::SignInPoll> {
    Ok(app.patrol.device_poll().await)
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
    app.patrol.remove_repo(&name).await.map_err(e)?;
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
    let c = app.patrol.pull_diff(&slug(&repo)?, page.pull.number, &page.pull.base, &page.pull.head).await.map_err(e)?;
    Ok(json!({"base": c.base, "files": c.files, "wires": app.patrol.wires(&c.files, &page)}))
}
/// What is new in a pull request since a commit somebody has looked at.
#[tauri::command]
async fn pull_since(app: State<'_, App>, repo: String, number: u64, base: String, from: String) -> Res<Fresh> {
    app.patrol.pull_since(&slug(&repo)?, number, &base, &from).await.map_err(e)
}
#[tauri::command]
async fn search(repo: String, pulls: bool, text: String, after: Option<String>) -> Res<Found> {
    gh::search(&slug(&repo)?, pulls, &text, after.as_deref()).await.map_err(e)
}
#[tauri::command]
async fn inbox(app: State<'_, App>) -> Res<Vec<Need>> {
    Ok(app.patrol.inbox())
}
#[tauri::command]
async fn put_aside(app: State<'_, App>, keys: Vec<String>) -> Res<()> {
    app.patrol.put_aside(&keys).map_err(e)
}
#[tauri::command]
async fn look_now(app: State<'_, App>) -> Res<()> {
    app.patrol.look_soon();
    Ok(())
}
#[tauri::command]
async fn issue(repo: String, number: u64) -> Res<IssuePage> {
    gh::issue_page(&slug(&repo)?, number).await.map_err(e)
}

// ---- opinions and answers

#[tauri::command]
async fn review(app: State<'_, App>, repo: String, number: u64, title: String, wish: Wish) -> Res<()> {
    app.patrol.want_review(&slug(&repo)?, number, &title, wish).map_err(e)
}
#[tauri::command]
async fn triage(app: State<'_, App>, repo: String, numbers: Vec<u64>) -> Res<()> {
    numbers.iter().try_for_each(|n| app.patrol.want_triage(&slug(&repo)?, *n, false).map_err(e))
}
#[tauri::command]
async fn queue_move(app: State<'_, App>, id: String, by: i64) -> Res<Queue> {
    app.patrol.queue_shift(&id, by);
    Ok(app.patrol.queue())
}
#[tauri::command]
async fn queue_drop(app: State<'_, App>, id: String) -> Res<()> {
    app.patrol.queue_drop(&id);
    Ok(())
}
#[tauri::command]
async fn queue_now(app: State<'_, App>, id: String) -> Res<()> {
    app.patrol.queue_now(&id);
    Ok(())
}
#[tauri::command]
async fn queue_pause(app: State<'_, App>, on: bool) -> Res<()> {
    app.patrol.queue_pause(on);
    Ok(())
}
/// Pull requests that get in each other's way.
#[tauri::command]
async fn overlaps(app: State<'_, App>, repo: String) -> Res<BTreeMap<u64, Vec<Clash>>> {
    Ok(app.patrol.overlaps(&repo))
}

/// Open pull requests with checks that haven't run.
#[tauri::command]
async fn idle_checks(repo: String) -> Res<Vec<Idle>> {
    patrol_core::idle::find(&slug(&repo)?).await.map_err(e)
}
#[tauri::command]
async fn start_checks(app: State<'_, App>, repo: String, number: u64, head: String, again: bool) -> Res<()> {
    app.patrol.start_checks(&slug(&repo)?, number, &head, again).await.map_err(e)
}

// ---- the team

#[tauri::command]
async fn teams(app: State<'_, App>) -> Res<Vec<Team>> {
    app.patrol.gather_soon();
    Ok(app.patrol.teams())
}
#[tauri::command]
async fn team_doors() -> Res<team::Doors> {
    team::doors().await.map_err(e)
}
#[tauri::command]
async fn team_make(app: State<'_, App>, name: String, repos: Vec<String>) -> Res<String> {
    app.patrol.make_team(&name, repos).await.map_err(e)
}
#[tauri::command]
async fn team_join(app: State<'_, App>, room: String, invite: u64, repos: Vec<String>) -> Res<String> {
    app.patrol.join_team(&room, invite, repos).await.map_err(e)
}
#[tauri::command]
async fn team_repos(app: State<'_, App>, room: String, repos: Vec<String>) -> Res<()> {
    app.patrol.share_repos(&room, repos).map_err(e)
}
#[tauri::command]
async fn team_leave(app: State<'_, App>, room: String) -> Res<()> {
    app.patrol.leave_team(&room).await.map_err(e)
}
#[tauri::command]
async fn team_members(app: State<'_, App>, room: String) -> Res<team::Members> {
    app.patrol.team_members(&room).await.map_err(e)
}
#[tauri::command]
async fn team_invite(room: String, who: String) -> Res<()> {
    team::invite(&room, &who).await.map_err(e)
}
#[tauri::command]
async fn hand_over(app: State<'_, App>, repo: String, number: u64, kind: String, title: String, to: String, text: String) -> Res<()> {
    app.patrol.hand_over(&repo, number, &kind, &title, &to, &text).await.map_err(e)
}
#[tauri::command]
async fn put_down(app: State<'_, App>, id: String) -> Res<()> {
    app.patrol.put_down(&id).await.map_err(e)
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
async fn merge(app: State<'_, App>, repo: String, number: u64, head: String, how: String, branch: String) -> Res<String> {
    app.patrol.merge(&slug(&repo)?, number, &head, &how, &branch).await.map_err(e)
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
async fn reopen(app: State<'_, App>, repo: String, number: u64) -> Res<()> {
    app.patrol.reopen(&slug(&repo)?, number).await.map_err(e)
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

#[tauri::command]
async fn talk(app: State<'_, App>, repo: String, number: u64) -> Res<Talk> {
    Ok(app.patrol.talk_about(&repo, number))
}
#[tauri::command]
async fn ask(app: State<'_, App>, repo: String, number: u64, text: String) -> Res<()> {
    app.patrol.ask(&slug(&repo)?, number, &text).map_err(e)
}
#[tauri::command]
async fn forget_talk(app: State<'_, App>, repo: String, number: u64) -> Res<()> {
    app.patrol.forget_talk(&repo, number).map_err(e)
}
/// An unsent text, or null to forget it.
#[tauri::command]
async fn draft(app: State<'_, App>, key: String, value: Value) -> Res<()> {
    app.patrol.keep_draft(&key, value).map_err(e)
}

// ---- agents

#[tauri::command]
async fn claim(app: State<'_, App>, repo: String, claim: Claim) -> Res<Vec<Work>> {
    app.patrol.claim(&slug(&repo)?, claim).await.map_err(e)
}
#[tauri::command]
async fn work_diff(app: State<'_, App>, id: String, new: bool) -> Res<Vec<File>> {
    app.patrol.work_diff(&id, new).await.map_err(e)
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
/// The pull request of an agent, as it is on GitHub now.
#[tauri::command]
async fn work_page(app: State<'_, App>, id: String) -> Res<PullPage> {
    let w = app.patrol.work(&id).map_err(e)?;
    app.patrol.pull_page(&slug(&w.repo)?, w.pr_number).await.map_err(e)
}
#[tauri::command]
async fn go_on(app: State<'_, App>, id: String, what: GoOn) -> Res<()> {
    app.patrol.go_on(&id, what).map_err(e)
}
#[tauri::command]
async fn push_more(app: State<'_, App>, id: String, answer: String) -> Res<Work> {
    app.patrol.push_more(&id, &answer).await.map_err(e)
}
#[tauri::command]
async fn answer(app: State<'_, App>, session: String, ask: String, answer: Answer) -> Res<()> {
    app.patrol.engine.answer(&session, &ask, answer).map_err(e)
}
#[tauri::command]
async fn trust(app: State<'_, App>, session: String, on: bool) -> Res<()> {
    let live = app.patrol.engine.open(&session).map_err(e)?;
    app.patrol.engine.trust(&live, on);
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

// ---- Pro subscription (PullPatrol Pro)

/// Starts linking this computer to a PullPatrol Pro plan. The interface opens `verification_uri` and shows `user_code`.
#[tauri::command]
async fn pro_begin(app: State<'_, App>) -> Res<patrol_core::ghost_core::pro::DeviceStart> {
    let name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Computer".into());
    app.patrol.engine.pro_begin(&name).await.map_err(e)
}

/// One poll of the device flow: `None` while waiting, the tier's name once linked and connected.
#[tauri::command]
async fn pro_poll(app: State<'_, App>, code: String) -> Res<Option<String>> {
    let tier = app.patrol.engine.pro_poll(&code).await.map_err(e)?;
    if tier.is_some() {
        app.patrol.sync_pro_limits();
    }
    Ok(tier)
}

/// A code to show on this computer so another one can join the same plan.
#[tauri::command]
async fn pro_pair_begin(app: State<'_, App>) -> Res<patrol_core::ghost_core::pro::PairStart> {
    app.patrol.engine.pro_pair_begin().await.map_err(e)
}

/// Joins the plan of another computer with the code it shows.
#[tauri::command]
async fn pro_pair_redeem(app: State<'_, App>, code: String) -> Res<()> {
    let name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Computer".into());
    app.patrol.engine.pro_pair_redeem(&code, &name).await.map_err(e)?;
    app.patrol.sync_pro_limits();
    Ok(())
}

/// The plan and its usage. Cached for 30 seconds unless `force` is set; the last known copy offline. Applies its parallel limits.
#[tauri::command]
async fn pro_status(app: State<'_, App>, force: Option<bool>) -> Res<Option<patrol_core::ghost_core::pro::ProMe>> {
    let me = app.patrol.engine.pro_status(30_000, force.unwrap_or(false)).await;
    if me.is_some() {
        app.patrol.sync_pro_limits();
    }
    Ok(me)
}

/// The plans (prices, limits, taglines) for the in-app plans dialog.
#[tauri::command]
async fn pro_plans(app: State<'_, App>) -> Res<patrol_core::ghost_core::pro::PlanList> {
    app.patrol.engine.pro_plans().await.map_err(e)
}

/// The billing portal's address (Manage subscription). `tier` is the plan the customer picked in the plans dialog.
#[tauri::command]
async fn pro_portal(app: State<'_, App>, tier: Option<String>) -> Res<String> {
    app.patrol.engine.pro_portal(tier.as_deref()).await.map_err(e)
}

/// Revokes this computer's token on the gateway and signs it out here.
#[tauri::command]
async fn pro_revoke(app: State<'_, App>) -> Res<()> {
    app.patrol.engine.pro_revoke().await.map_err(e)
}

/// Signs this computer out of Pro; the subscription keeps running until cancelled in the portal.
#[tauri::command]
async fn pro_disconnect(app: State<'_, App>) -> Res<()> {
    app.patrol.engine.pro_disconnect().await.map_err(e)
}

// ---- Pro account (Continue with Google / GitHub)

/// The signed-in account and its plans; None while signed out. Links this computer to the plan when the account has one.
#[tauri::command]
async fn account_status(app: State<'_, App>) -> Res<Option<patrol_core::ghost_core::account::AccountView>> {
    let view = app.patrol.engine.account_status().await.map_err(e)?;
    app.patrol.sync_pro_limits();
    Ok(view)
}

/// Starts "Continue with Google / GitHub": the interface opens `url` in the browser and polls `account_poll`.
#[tauri::command]
async fn account_start(app: State<'_, App>, provider: String) -> Res<patrol_core::ghost_core::account::AuthStart> {
    app.patrol.engine.account_start(&provider).await.map_err(e)
}

/// One poll of the sign-in: pending, signed in with the account and its plans, or why it failed.
#[tauri::command]
async fn account_poll(app: State<'_, App>, code: String) -> Res<patrol_core::ghost_core::account::AccountPoll> {
    let poll = app.patrol.engine.account_poll(&code).await;
    app.patrol.sync_pro_limits();
    Ok(poll)
}

/// Buys a plan for the signed-in account: the checkout page to open in the browser.
#[tauri::command]
async fn account_checkout(app: State<'_, App>, tier: String) -> Res<String> {
    app.patrol.engine.account_checkout(&tier).await.map_err(e)
}

/// Signs out of the account and stops using its plan on this computer. One login, one sign-out: GitHub goes too.
#[tauri::command]
async fn account_logout(app: State<'_, App>) -> Res<()> {
    let r = app.patrol.engine.account_logout().await.map_err(e);
    // The GitHub login PullPatrol uses is the same login as the account: signing out leaves nothing behind.
    let _ = gh::sign_out().await;
    r
}

/// Signs the Pro account in with the GitHub login PullPatrol already uses — no browser, no second GitHub sign-in.
/// Called quietly when the app starts and when the GitHub sign-in is done.
#[tauri::command]
async fn account_github(app: State<'_, App>) -> Res<Option<patrol_core::ghost_core::account::AccountView>> {
    let view = app.patrol.connect_github_account().await;
    if view.is_some() {
        app.patrol.sync_pro_limits();
    }
    Ok(view)
}

/// The account's picture as a `data:` address the interface can show; None when it can't be fetched.
#[tauri::command]
async fn account_avatar(app: State<'_, App>, url: String) -> Res<Option<String>> {
    Ok(app.patrol.engine.account_avatar(&url).await)
}

// ---- settings

#[tauri::command]
async fn choices(app: State<'_, App>, choices: Choices) -> Res<Value> {
    app.patrol.set_choices(choices).map_err(e)?;
    Ok(settings(&app.patrol))
}
#[tauri::command]
async fn set_own(app: State<'_, App>, repo: String, own: Own) -> Res<Value> {
    app.patrol.set_own(&repo, own).map_err(e)?;
    app.patrol.look_soon();
    Ok(settings(&app.patrol))
}
/// Takes back what an agent was always allowed to run.
#[tauri::command]
async fn forbid(app: State<'_, App>, repo: String, command: String) -> Res<Value> {
    app.patrol.forbid(&repo, &command).map_err(e)?;
    Ok(settings(&app.patrol))
}
/// Lets remarks through again that the user used to leave out.
#[tauri::command]
async fn unlearn(app: State<'_, App>, repo: String, id: String) -> Res<Value> {
    app.patrol.unlearn(&repo, &id).map_err(e)?;
    Ok(settings(&app.patrol))
}
#[tauri::command]
async fn storage(app: State<'_, App>) -> Res<Use> {
    Ok(app.patrol.storage().await)
}
/// Returns how many bytes are free again.
#[tauri::command]
async fn clean(app: State<'_, App>) -> Res<u64> {
    Ok(app.patrol.tidy(true).await)
}
#[tauri::command]
async fn spending() -> Res<spend::Sum> {
    Ok(spend::overview())
}
#[tauri::command]
async fn savings() -> Res<spend::Savings> {
    Ok(spend::savings())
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
    // The window tests click the same buttons; they must not open a browser on the desktop.
    if std::env::var_os("PULLPATROL_QUIET").is_some() {
        return Ok(());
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
