//! Reads pull requests and issues from GitHub, through GitHub's own `gh`, which also keeps the sign-in.

use crate::proc::{gh_exe, run, LONG, QUICK};
use anyhow::{anyhow, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::OnceLock;

/// "owner/name", checked, because it becomes part of paths and addresses.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(try_from = "String", into = "String")]
pub struct Slug {
    pub owner: String,
    pub name: String,
}

impl TryFrom<String> for Slug {
    type Error = anyhow::Error;
    fn try_from(s: String) -> anyhow::Result<Self> {
        Slug::parse(&s)
    }
}
impl From<Slug> for String {
    fn from(s: Slug) -> String {
        s.to_string()
    }
}
impl std::fmt::Display for Slug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

impl Slug {
    /// Takes "owner/name" and every address that leads to a repository on GitHub.
    pub fn parse(s: &str) -> anyhow::Result<Self> {
        let s = s.trim();
        let rest = match ["https://github.com/", "http://github.com/", "https://www.github.com/", "github.com/", "git@github.com:", "ssh://git@github.com/"].iter().find_map(|p| s.strip_prefix(p)) {
            Some(r) => r,
            None if s.contains("://") || s.contains('@') => bail!("Only repositories on github.com work for now."),
            None => s,
        };
        let mut parts = rest.trim_matches('/').split(['/', '?', '#']);
        let (owner, name) = (parts.next().unwrap_or(""), parts.next().unwrap_or("").trim_end_matches(".git"));
        let fits = |p: &str| !p.is_empty() && p.len() <= 100 && !p.starts_with(['-', '.']) && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
        // A repository may be called ".github".
        ensure!(fits(owner) && (fits(name) || name == ".github"), "Write it as owner/name, or paste the address of the repository.");
        Ok(Self { owner: owner.into(), name: name.into() })
    }
    /// For file names. Two underscores can't be mistaken, since GitHub names have no such separator in the owner.
    pub fn file(&self) -> String {
        format!("{}__{}", self.owner, self.name).to_lowercase()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Repo {
    pub name: String,
    pub about: String,
    pub private: bool,
    pub branch: String,
    /// "ADMIN", "MAINTAIN", "WRITE", "TRIAGE", "READ" or empty.
    pub permission: String,
    /// The signed-in account.
    pub viewer: String,
    /// "squash", "merge" and "rebase", as far as the project allows them.
    pub merges: Vec<String>,
    pub labels: Vec<Label>,
}

impl Repo {
    pub fn can_push(&self) -> bool {
        matches!(self.permission.as_str(), "ADMIN" | "MAINTAIN" | "WRITE")
    }
    pub fn can_triage(&self) -> bool {
        self.can_push() || self.permission == "TRIAGE"
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Label {
    pub name: String,
    pub color: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Check {
    pub name: String,
    /// "ok", "bad", "run" or "skip".
    pub state: String,
    pub url: String,
}

/// A row in the list of pull requests.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Pull {
    pub number: u64,
    pub title: String,
    pub url: String,
    /// "open", "merged" or "closed".
    pub state: String,
    pub draft: bool,
    pub author: String,
    pub avatar: String,
    /// The first one from this person.
    pub newcomer: bool,
    /// Opened by the signed-in account.
    pub mine: bool,
    pub branch: String,
    pub base: String,
    pub head: String,
    /// "approved", "changes", "waiting" or empty.
    pub decision: String,
    pub conflicts: bool,
    /// "ok", "bad", "run" or empty.
    pub checks: String,
    /// How many of the checks are done, and how many there are. Both 0 if GitHub didn't say.
    pub checks_done: u64,
    pub checks_all: u64,
    pub added: u64,
    pub removed: u64,
    pub files: u64,
    pub comments: u64,
    pub labels: Vec<Label>,
    pub created: String,
    pub updated: String,
    /// The branch is in another repository.
    pub fork: bool,
    /// The signed-in account was asked for a review.
    pub asked: bool,
    /// The commit this account last wrote a review for.
    pub reviewed: String,
    /// What that review said: "approved", "changes", "comment" or empty. And when.
    pub my_word: String,
    pub my_word_at: String,
    /// What people with a say in the project think of it, each one's newest word.
    pub opinions: Vec<Word>,
    /// The newest commits, the last one at the end.
    pub recent: Vec<Commit>,
    /// Who wrote the newest comment, and when.
    pub last_by: String,
    pub last_at: String,
    /// Issues it says it solves.
    pub closes: Vec<u64>,
}

/// Somebody's decision about a pull request.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Word {
    pub by: String,
    /// "approved" or "changes".
    pub what: String,
    pub at: String,
    /// The commit it was about.
    pub head: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Commit {
    pub sha: String,
    pub at: String,
    pub title: String,
    pub by: String,
}

impl Pull {
    /// How many commits came after this one. None if that can't be said, because the branch was rewritten or it is too long ago.
    pub fn after(&self, sha: &str) -> Option<usize> {
        self.recent.iter().rposition(|c| c.sha == sha).map(|i| self.recent.len() - 1 - i)
    }
    /// The newest request for changes that is still standing.
    pub fn wanted(&self) -> Option<&Word> {
        self.opinions.iter().filter(|w| w.what == "changes").max_by(|a, b| a.at.cmp(&b.at))
    }
    /// Commits came after the changes were asked for.
    pub fn answered(&self) -> bool {
        self.decision == "changes" && self.wanted().is_some_and(|w| !w.head.is_empty() && w.head != self.head)
    }
}

/// A row in the list of issues.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub url: String,
    /// "open" or "closed".
    pub state: String,
    pub author: String,
    pub avatar: String,
    pub mine: bool,
    pub labels: Vec<Label>,
    pub assignees: Vec<String>,
    pub comments: u64,
    pub votes: u64,
    /// Open or merged pull requests that say they close it.
    pub pulls: Vec<u64>,
    pub created: String,
    pub updated: String,
    /// Who wrote the newest comment, and what they are to the project.
    pub last_by: String,
    pub last_role: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Page<T> {
    pub items: Vec<T>,
    /// Where the next page starts. None at the end.
    pub next: Option<String>,
    pub total: u64,
}

/// Something somebody said, in the order of time.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Said {
    pub author: String,
    pub avatar: String,
    /// "OWNER", "MEMBER", "CONTRIBUTOR" and so on, as GitHub calls it.
    pub role: String,
    /// "comment", "approved", "changes", "dismissed" or "line".
    pub kind: String,
    pub html: String,
    pub text: String,
    pub at: String,
    pub url: String,
    /// For remarks on a line.
    pub path: String,
    pub line: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Linked {
    pub number: u64,
    pub title: String,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct PullPage {
    pub pull: Pull,
    pub html: String,
    pub text: String,
    pub said: Vec<Said>,
    pub checks: Vec<Check>,
    /// Issues this pull request closes.
    pub closes: Vec<Linked>,
    pub commits: u64,
    /// The commits themselves, the newest hundred.
    pub log: Vec<Commit>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct IssuePage {
    pub issue: Issue,
    pub html: String,
    pub text: String,
    pub said: Vec<Said>,
}

pub fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
fn n(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}
fn list(v: &Value) -> &[Value] {
    v["nodes"].as_array().map_or(&[], Vec::as_slice)
}

/// Whether `gh` keeps a GitHub login for this run. Asked locally: no network and the token is not handed out.
pub async fn has_login() -> bool {
    auth_token().await.is_some()
}

/// Signs `gh` out of GitHub: the same login PullPatrol uses for repositories and for the Pro account, so one sign-out
/// covers both. False when nobody was signed in or `gh` refused.
pub async fn sign_out() -> bool {
    let gh = gh_exe();
    // With one account on this computer, GitHub's own sign-out needs no name. With more, it has to be told which.
    if matches!(run(&gh, None, &["auth", "logout", "--hostname", "github.com"], None, QUICK).await, Ok(r) if r.ok) {
        return true;
    }
    let user = match run(&gh, None, &["api", "user", "--jq", ".login"], None, QUICK).await {
        Ok(r) if r.ok => String::from_utf8_lossy(&r.out).trim().to_string(),
        _ => return false,
    };
    if user.is_empty() {
        return false;
    }
    matches!(run(&gh, None, &["auth", "logout", "--hostname", "github.com", "--user", user.as_str()], None, QUICK).await, Ok(r) if r.ok)
}

/// The token of the GitHub login `gh` keeps for this computer, if there is one. It is used once to sign the Pro
/// account in with the same GitHub account — the gateway checks it with GitHub and keeps nothing of it.
pub(crate) async fn auth_token() -> Option<String> {
    // `gh auth token` hands out the token Windows keeps for gh even when GH_CONFIG_DIR points to a folder without a
    // login (a review copy, a run with its own folders). Without a hosts.yml there, this gh has no login.
    if let Ok(dir) = std::env::var("GH_CONFIG_DIR") {
        if !dir.trim().is_empty() && !std::path::Path::new(&dir).join("hosts.yml").is_file() {
            return None;
        }
    }
    let r = run(&gh_exe(), None, &["auth", "token"], None, QUICK).await.ok()?;
    if !r.ok {
        return None;
    }
    let t = String::from_utf8_lossy(&r.out).trim().to_string();
    (!t.is_empty() && !t.contains(char::is_whitespace)).then_some(t)
}

// ---- signing in to GitHub from the window, without a terminal (OAuth device flow)

/// GitHub CLI's own OAuth app (a public client id — the same one `gh auth login` uses), with the same scopes, so the
/// token works for every `gh` call and for git exactly like a login made in a terminal would.
const GITHUB_CLIENT: &str = "178c6fc778ccc68e1d6a";
const GITHUB_SCOPES: &str = "repo read:org gist";

/// Where GitHub is. `PULLPATROL_GITHUB` points tests at their stand-in.
fn github() -> String {
    std::env::var("PULLPATROL_GITHUB").ok().map(|s| s.trim().trim_end_matches('/').to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "https://github.com".into())
}

fn http_client() -> &'static reqwest::Client {
    static HTTP: OnceLock<reqwest::Client> = OnceLock::new();
    HTTP.get_or_init(reqwest::Client::new)
}

/// A GitHub sign-in started by the window: the code the user types on GitHub and what the app keeps asking about.
#[derive(Clone, Debug, Serialize)]
pub struct DeviceStart {
    /// The one-time code to show, like "ABCD-1234".
    pub user_code: String,
    /// Where it is typed: https://github.com/login/device
    pub verification_uri: String,
    /// Seconds between two polls.
    pub interval: u64,
    /// How long the code lives, in seconds.
    pub expires_in: u64,
    #[serde(skip)]
    pub device_code: String,
}

/// How a sign-in is going, as the window is told.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SignInPoll {
    Pending,
    SlowDown,
    Done,
    Denied,
    Expired,
    Failed { message: String },
}

/// Asks GitHub for a one-time code. The user types it on github.com in the browser; nothing is stored in `gh` yet.
pub async fn device_start() -> anyhow::Result<DeviceStart> {
    let http = http_client();
    let r = http.post(format!("{}/login/device/code", github())).header("Accept", "application/json").form(&[("client_id", GITHUB_CLIENT), ("scope", GITHUB_SCOPES)]).send().await.map_err(|e| anyhow!("GitHub could not be reached: {e}"))?;
    let v: Value = r.json().await.unwrap_or_default();
    let code = s(&v["device_code"]);
    if code.is_empty() {
        let why = v["error_description"].as_str().or(v["error"].as_str()).unwrap_or("no answer");
        bail!("GitHub did not start a sign-in: {why}");
    }
    Ok(DeviceStart { user_code: s(&v["user_code"]), verification_uri: s(&v["verification_uri"]), interval: n(&v["interval"]).clamp(1, 60), expires_in: n(&v["expires_in"]).max(60), device_code: code })
}

/// One poll of the sign-in. `Ok(token)` once the user allowed it on GitHub; otherwise what to tell the window.
pub async fn device_poll(device_code: &str) -> Result<String, SignInPoll> {
    let http = http_client();
    let r = http.post(format!("{}/login/oauth/access_token", github())).header("Accept", "application/json").form(&[("client_id", GITHUB_CLIENT), ("device_code", device_code), ("grant_type", "urn:ietf:params:oauth:grant-type:device_code")]).send().await.map_err(|e| SignInPoll::Failed { message: format!("GitHub is not reachable right now: {e}") })?;
    let v: Value = r.json().await.unwrap_or_default();
    let token = s(&v["access_token"]);
    if !token.is_empty() {
        return Ok(token);
    }
    Err(match s(&v["error"]).as_str() {
        "authorization_pending" => SignInPoll::Pending,
        "slow_down" => SignInPoll::SlowDown,
        "access_denied" => SignInPoll::Denied,
        "expired_token" => SignInPoll::Expired,
        other => SignInPoll::Failed { message: v["error_description"].as_str().map(String::from).unwrap_or_else(|| if other.is_empty() { "GitHub sent no answer.".into() } else { format!("GitHub said: {other}") }) },
    })
}

/// Hands the token to `gh` the way a login in a terminal would (stored for this computer's gh config) and makes
/// sure git's credential helper answers with it. Nothing of the token is printed or logged.
pub async fn store_login(token: &str) -> anyhow::Result<()> {
    let gh = gh_exe();
    let r = run(&gh, None, &["auth", "login", "--hostname", "github.com", "--with-token"], Some(token.as_bytes()), QUICK).await?;
    if !r.ok {
        bail!("gh didn't accept the GitHub login: {}", ghost_core::util::clip(r.err.trim(), 300));
    }
    // Best effort: gh's own git credential helper is what pushes and clones use.
    let _ = run(&gh, None, &["auth", "setup-git", "--hostname", "github.com"], None, QUICK).await;
    Ok(())
}

/// Who is signed in, or why nobody is.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Account {
    pub gh: bool,
    pub git: bool,
    pub user: Option<String>,
    pub trouble: Option<String>,
}

pub async fn account() -> Account {
    let gh = gh_exe();
    let (git, user) = tokio::join!(run("git", None, &["--version"], None, QUICK), run(&gh, None, &["api", "user", "--jq", ".login"], None, QUICK));
    let mut a = Account { git: git.is_ok_and(|r| r.ok), ..Default::default() };
    match user {
        Err(e) if e.to_string().contains("isn't installed") => {}
        Err(e) => (a.gh, a.trouble) = (true, Some(e.to_string())),
        Ok(r) if r.ok => (a.gh, a.user) = (true, Some(String::from_utf8_lossy(&r.out).trim().to_string())),
        Ok(r) => {
            a.gh = true;
            // Not being signed in is a state of its own, not trouble.
            if !["gh auth login", "HTTP 401", "GH_TOKEN"].iter().any(|w| r.err.contains(w)) {
                a.trouble = Some(ghost_core::util::clip(r.err.trim(), 300));
            }
        }
    }
    a
}

/// A call to GitHub's REST interface. The body travels through standard input, so nothing has to be escaped.
pub async fn rest(method: &str, path: &str, body: Option<Value>) -> anyhow::Result<Value> {
    let mut args = vec!["api", "-X", method, path, "-H", "X-GitHub-Api-Version: 2022-11-28"];
    let data = body.map(|b| b.to_string().into_bytes());
    if data.is_some() {
        args.extend(["--input", "-"]);
    }
    let r = run(&gh_exe(), None, &args, data.as_deref(), LONG).await?;
    if !r.ok {
        bail!("{}", refusal(&r.out, &r.err));
    }
    Ok(serde_json::from_slice(&r.out).unwrap_or(Value::Null))
}

/// Asks only for what is new. None means that nothing has changed since the answer with this tag, and such a question doesn't count towards GitHub's limit.
pub async fn tagged(path: &str, tag: &str) -> anyhow::Result<Option<(String, Value)>> {
    let known = format!("If-None-Match: {tag}");
    let mut args = vec!["api", "-i", path, "-H", "X-GitHub-Api-Version: 2022-11-28"];
    if !tag.is_empty() {
        args.extend(["-H", &known]);
    }
    let r = run(&gh_exe(), None, &args, None, QUICK).await?;
    let text = String::from_utf8_lossy(&r.out).replace("\r\n", "\n");
    let (head, body) = text.split_once("\n\n").unwrap_or(("", &text));
    if head.lines().next().is_some_and(|l| l.contains(" 304")) {
        return Ok(None);
    }
    if !r.ok {
        bail!("{}", refusal(body.as_bytes(), &r.err));
    }
    let tag = head.lines().find_map(|l| l.split_once(':').filter(|(k, _)| k.eq_ignore_ascii_case("etag"))).map(|(_, v)| v.trim().to_string()).unwrap_or_default();
    Ok(Some((tag, serde_json::from_str(body)?)))
}

/// The same for things that aren't JSON: diffs and files.
pub async fn raw(path: &str, accept: &str) -> anyhow::Result<Vec<u8>> {
    let r = run(&gh_exe(), None, &["api", path, "-H", &format!("Accept: {accept}")], None, LONG).await?;
    if !r.ok {
        bail!("{}", refusal(&r.out, &r.err));
    }
    Ok(r.out)
}

/// What GitHub complains about, as a sentence. The details are more useful than "Validation Failed".
fn refusal(out: &[u8], err: &str) -> String {
    let v: Value = serde_json::from_slice(out).unwrap_or_default();
    let more: Vec<String> = v["errors"].as_array().into_iter().flatten().filter_map(|e| e.as_str().or(e["message"].as_str()).map(String::from)).collect();
    let said = match (v["message"].as_str(), more.is_empty()) {
        (Some(_), false) => more.join(" "),
        (Some(m), true) => m.to_string(),
        _ => err.trim().trim_start_matches("gh: ").to_string(),
    };
    ghost_core::util::clip(if said.is_empty() { "GitHub refused without saying why." } else { &said }, 500)
}

pub async fn graphql(query: &str, vars: Value) -> anyhow::Result<Value> {
    let body = json!({"query": query, "variables": vars}).to_string();
    let r = run(&gh_exe(), None, &["api", "graphql", "--input", "-"], Some(body.as_bytes()), LONG).await?;
    let v: Value = serde_json::from_slice(&r.out).unwrap_or_default();
    // Parts can fail alone, for example checks that this account may not see. What did come is still good.
    if v["data"].as_object().is_some_and(|d| d.values().any(|x| !x.is_null())) {
        return Ok(v["data"].clone());
    }
    let why = v["errors"][0]["message"].as_str().map(String::from).unwrap_or_else(|| refusal(&r.out, &r.err));
    Err(anyhow!(why))
}

const REPO: &str = "query($o:String!,$n:String!){viewer{login} repository(owner:$o,name:$n){nameWithOwner description isPrivate viewerPermission mergeCommitAllowed squashMergeAllowed rebaseMergeAllowed defaultBranchRef{name} labels(first:100,orderBy:{field:NAME,direction:ASC}){nodes{name color}}}}";

pub async fn repo(slug: &Slug) -> anyhow::Result<Repo> {
    let d = graphql(REPO, json!({"o": slug.owner, "n": slug.name})).await?;
    let r = &d["repository"];
    ensure!(r.is_object(), "GitHub knows no repository {slug}, or this account may not see it.");
    let merges = [("squashMergeAllowed", "squash"), ("mergeCommitAllowed", "merge"), ("rebaseMergeAllowed", "rebase")];
    Ok(Repo {
        name: s(&r["nameWithOwner"]),
        about: s(&r["description"]),
        private: r["isPrivate"] == true,
        branch: s(&r["defaultBranchRef"]["name"]),
        permission: s(&r["viewerPermission"]),
        viewer: s(&d["viewer"]["login"]),
        merges: merges.iter().filter(|(k, _)| r[*k] == true).map(|(_, m)| m.to_string()).collect(),
        labels: labels(&r["labels"]),
    })
}

/// Repositories the account can push to, the ones that changed last first.
pub async fn my_repos() -> anyhow::Result<Vec<Value>> {
    let q = "query{viewer{repositories(first:60,affiliations:[OWNER,COLLABORATOR,ORGANIZATION_MEMBER],ownerAffiliations:[OWNER,COLLABORATOR,ORGANIZATION_MEMBER],orderBy:{field:PUSHED_AT,direction:DESC},isArchived:false){nodes{nameWithOwner description isPrivate pullRequests(states:OPEN){totalCount} issues(states:OPEN){totalCount}}}}}";
    let d = graphql(q, json!({})).await?;
    Ok(list(&d["viewer"]["repositories"]).iter().map(|r| json!({"name": r["nameWithOwner"], "about": r["description"], "private": r["isPrivate"], "pulls": r["pullRequests"]["totalCount"], "issues": r["issues"]["totalCount"]})).collect())
}

fn labels(v: &Value) -> Vec<Label> {
    list(v).iter().map(|l| Label { name: s(&l["name"]), color: s(&l["color"]) }).collect()
}

fn login(v: &Value) -> String {
    // Deleted accounts have no author at all.
    v["login"].as_str().unwrap_or("ghost").to_string()
}

const PULL: &str = "number title url state isDraft author{login avatarUrl(size:64)} authorAssociation viewerDidAuthor headRefName baseRefName headRefOid mergeable reviewDecision additions deletions changedFiles comments{totalCount} labels(first:12){nodes{name color}} createdAt updatedAt commits(last:1){totalCount nodes{commit{statusCheckRollup{state contexts(first:1){checkRunCount checkRunCountsByState{state count} statusContextCount statusContextCountsByState{state count}}}}}} solves:closingIssuesReferences(first:5){nodes{number}} isCrossRepository viewerLatestReview{state submittedAt commit{oid}} viewerLatestReviewRequest{id} opinions:latestOpinionatedReviews(first:10,writersOnly:true){nodes{state submittedAt author{login} commit{oid}}} recent:commits(last:20){nodes{commit{oid committedDate}}} newest:comments(last:1){nodes{author{login} createdAt}}";

fn word(state: &Value) -> &'static str {
    match state.as_str() { Some("APPROVED") => "approved", Some("CHANGES_REQUESTED") => "changes", Some("COMMENTED") => "comment", _ => "" }
}

fn commit(v: &Value) -> Commit {
    let c = &v["commit"];
    Commit { sha: s(&c["oid"]), at: s(&c["committedDate"]), title: s(&c["messageHeadline"]), by: c["author"]["user"]["login"].as_str().or(c["author"]["name"].as_str()).unwrap_or("").into() }
}

/// How many checks have come to a result, and how many there are.
fn count(v: &Value) -> (u64, u64) {
    let going = |v: &Value| v.as_array().into_iter().flatten().filter(|c| matches!(c["state"].as_str(), Some("IN_PROGRESS" | "QUEUED" | "PENDING" | "WAITING" | "REQUESTED" | "EXPECTED"))).map(|c| n(&c["count"])).sum::<u64>();
    let all = n(&v["checkRunCount"]) + n(&v["statusContextCount"]);
    (all.saturating_sub(going(&v["checkRunCountsByState"]) + going(&v["statusContextCountsByState"])), all)
}

fn pull(v: &Value) -> Pull {
    let up = &v["commits"]["nodes"][0]["commit"]["statusCheckRollup"];
    let (rollup, (checks_done, checks_all)) = (up["state"].as_str(), count(&up["contexts"]));
    let opinions: Vec<Word> = list(&v["opinions"]).iter().map(|r| Word { by: login(&r["author"]), what: word(&r["state"]).into(), at: s(&r["submittedAt"]), head: s(&r["commit"]["oid"]) }).filter(|w| matches!(w.what.as_str(), "approved" | "changes")).collect();
    let newest = list(&v["newest"]).first();
    Pull {
        number: n(&v["number"]),
        title: s(&v["title"]),
        url: s(&v["url"]),
        state: s(&v["state"]).to_lowercase(),
        draft: v["isDraft"] == true,
        author: login(&v["author"]),
        avatar: s(&v["author"]["avatarUrl"]),
        newcomer: matches!(v["authorAssociation"].as_str(), Some("FIRST_TIME_CONTRIBUTOR" | "FIRST_TIMER" | "NONE")),
        mine: v["viewerDidAuthor"] == true,
        branch: s(&v["headRefName"]),
        base: s(&v["baseRefName"]),
        head: s(&v["headRefOid"]),
        // Without rules for the branch GitHub may decide nothing, though somebody has said what they think.
        decision: match v["reviewDecision"].as_str() { Some("APPROVED") => "approved", Some("CHANGES_REQUESTED") => "changes", Some("REVIEW_REQUIRED") => "waiting", _ if opinions.iter().any(|w| w.what == "changes") => "changes", _ if !opinions.is_empty() => "approved", _ => "" }.into(),
        conflicts: v["mergeable"] == "CONFLICTING",
        checks: match rollup { Some("SUCCESS") => "ok", Some("FAILURE" | "ERROR") => "bad", Some("PENDING" | "EXPECTED") => "run", _ => "" }.into(),
        checks_done,
        checks_all,
        added: n(&v["additions"]),
        removed: n(&v["deletions"]),
        files: n(&v["changedFiles"]),
        comments: n(&v["comments"]["totalCount"]),
        labels: labels(&v["labels"]),
        created: s(&v["createdAt"]),
        updated: s(&v["updatedAt"]),
        fork: v["isCrossRepository"] == true,
        asked: v["viewerLatestReviewRequest"].is_object(),
        reviewed: s(&v["viewerLatestReview"]["commit"]["oid"]),
        my_word: word(&v["viewerLatestReview"]["state"]).into(),
        my_word_at: s(&v["viewerLatestReview"]["submittedAt"]),
        opinions,
        recent: list(&v["recent"]).iter().map(commit).collect(),
        last_by: newest.map(|c| login(&c["author"])).unwrap_or_default(),
        last_at: newest.map(|c| s(&c["createdAt"])).unwrap_or_default(),
        closes: list(&v["solves"]).iter().map(|i| n(&i["number"])).collect(),
    }
}

fn page<T>(v: &Value, f: impl Fn(&Value) -> T) -> Page<T> {
    let next = (v["pageInfo"]["hasNextPage"] == true).then(|| s(&v["pageInfo"]["endCursor"]));
    Page { items: list(v).iter().map(f).collect(), next, total: n(&v["totalCount"]) }
}

/// `state` is "open", "merged" or "closed".
pub async fn pulls(slug: &Slug, state: &str, after: Option<&str>) -> anyhow::Result<Page<Pull>> {
    let states = match state { "merged" => "MERGED", "closed" => "CLOSED", _ => "OPEN" };
    let q = format!("query($o:String!,$n:String!,$a:String){{repository(owner:$o,name:$n){{pullRequests(first:50,after:$a,states:[{states}],orderBy:{{field:UPDATED_AT,direction:DESC}}){{totalCount pageInfo{{hasNextPage endCursor}} nodes{{{PULL}}}}}}}}}");
    let d = graphql(&q, json!({"o": slug.owner, "n": slug.name, "a": after})).await?;
    Ok(page(&d["repository"]["pullRequests"], pull))
}

const ISSUE: &str = "number title url state author{login avatarUrl(size:64)} viewerDidAuthor assignees(first:8){nodes{login}} comments{totalCount} reactions(content:THUMBS_UP){totalCount} labels(first:12){nodes{name color}} createdAt updatedAt closedByPullRequestsReferences(first:5,includeClosedPrs:false){nodes{number}} newest:comments(last:1){nodes{author{login} authorAssociation}}";

fn issue(v: &Value) -> Issue {
    Issue {
        number: n(&v["number"]),
        title: s(&v["title"]),
        url: s(&v["url"]),
        state: s(&v["state"]).to_lowercase(),
        author: login(&v["author"]),
        avatar: s(&v["author"]["avatarUrl"]),
        mine: v["viewerDidAuthor"] == true,
        labels: labels(&v["labels"]),
        assignees: list(&v["assignees"]).iter().map(login).collect(),
        comments: n(&v["comments"]["totalCount"]),
        votes: n(&v["reactions"]["totalCount"]),
        pulls: list(&v["closedByPullRequestsReferences"]).iter().map(|p| n(&p["number"])).collect(),
        created: s(&v["createdAt"]),
        updated: s(&v["updatedAt"]),
        last_by: list(&v["newest"]).first().map(|c| login(&c["author"])).unwrap_or_default(),
        last_role: list(&v["newest"]).first().map(|c| s(&c["authorAssociation"])).unwrap_or_default(),
    }
}

pub async fn issues(slug: &Slug, state: &str, after: Option<&str>) -> anyhow::Result<Page<Issue>> {
    let states = if state == "closed" { "CLOSED" } else { "OPEN" };
    let q = format!("query($o:String!,$n:String!,$a:String){{repository(owner:$o,name:$n){{issues(first:50,after:$a,states:[{states}],orderBy:{{field:UPDATED_AT,direction:DESC}}){{totalCount pageInfo{{hasNextPage endCursor}} nodes{{{ISSUE}}}}}}}}}");
    let d = graphql(&q, json!({"o": slug.owner, "n": slug.name, "a": after})).await?;
    Ok(page(&d["repository"]["issues"], issue))
}

/// What is open in a repository right now, for the watch over all of them.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Now {
    pub name: String,
    pub permission: String,
    pub pulls: Vec<Pull>,
    pub issues: Vec<Issue>,
    /// All open pull requests are in the list, and not only the newest.
    pub whole: bool,
}

/// So many open pull requests are followed. Beyond that only the newest are.
const MOST: usize = 200;

/// The newest open pull requests and issues of several repositories in one question. Those this account can't see any more are left out.
pub async fn overview(all: &[Slug]) -> anyhow::Result<Vec<Now>> {
    // The names are checked, so they can stand in the text.
    let parts: Vec<String> = all.iter().enumerate().map(|(i, r)| format!("r{i}:repository(owner:\"{}\",name:\"{}\"){{nameWithOwner viewerPermission pullRequests(first:50,states:[OPEN],orderBy:{{field:UPDATED_AT,direction:DESC}}){{pageInfo{{hasNextPage endCursor}} nodes{{{PULL}}}}} issues(first:50,states:[OPEN],orderBy:{{field:UPDATED_AT,direction:DESC}}){{nodes{{{ISSUE}}}}}}}", r.owner, r.name)).collect();
    let d = graphql(&format!("query{{{}}}", parts.join(" ")), json!({})).await?;
    let mut out = vec![];
    for (i, slug) in all.iter().enumerate() {
        let r = &d[format!("r{i}")];
        if !r.is_object() {
            continue;
        }
        let first = page(&r["pullRequests"], pull);
        let (mut pulls, mut next) = (first.items, first.next);
        while let Some(after) = next.take().filter(|_| pulls.len() < MOST) {
            let more = self::pulls(slug, "open", Some(&after)).await?;
            // One that was changed meanwhile has moved to the front and comes twice.
            pulls.extend(more.items.into_iter().filter(|p| !pulls.iter().any(|o| o.number == p.number)).collect::<Vec<_>>());
            next = more.next;
        }
        out.push(Now { name: s(&r["nameWithOwner"]), permission: s(&r["viewerPermission"]), whole: next.is_none() && pulls.len() < MOST, pulls, issues: list(&r["issues"]).iter().map(issue).collect() });
    }
    Ok(out)
}

/// Which files some pull requests change, a hundred of each at most. Asked for once for every version.
pub async fn touched(slug: &Slug, numbers: &[u64]) -> anyhow::Result<Vec<(u64, Vec<String>)>> {
    let parts: Vec<String> = numbers.iter().map(|n| format!("p{n}:pullRequest(number:{n}){{files(first:100){{nodes{{path}}}}}}")).collect();
    let d = graphql(&format!("query($o:String!,$n:String!){{repository(owner:$o,name:$n){{{}}}}}", parts.join(" ")), json!({"o": slug.owner, "n": slug.name})).await?;
    Ok(numbers.iter().map(|n| (*n, list(&d["repository"][format!("p{n}")]["files"]).iter().map(|f| s(&f["path"])).collect())).collect())
}

#[derive(Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum Found {
    Pulls(Page<Pull>),
    Issues(Page<Issue>),
}

/// Words for GitHub's search. It stays in this repository, whatever is typed.
fn terms(slug: &Slug, pulls: bool, text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().filter(|w| !["repo:", "org:", "user:", "is:pr", "is:issue", "type:"].iter().any(|p| w.trim_start_matches('-').to_lowercase().starts_with(p))).collect();
    format!("repo:{slug} is:{} sort:updated-desc {}", if pulls { "pr" } else { "issue" }, words.join(" "))
}

/// Looks through all pull requests or issues of a repository, open or not, with everything GitHub's own search understands.
pub async fn search(slug: &Slug, pulls: bool, text: &str, after: Option<&str>) -> anyhow::Result<Found> {
    ensure!(!text.trim().is_empty(), "Write what to look for.");
    let what = if pulls { format!("... on PullRequest{{{PULL}}}") } else { format!("... on Issue{{{ISSUE}}}") };
    let q = format!("query($q:String!,$a:String){{search(query:$q,type:ISSUE,first:25,after:$a){{totalCount:issueCount pageInfo{{hasNextPage endCursor}} nodes{{{what}}}}}}}");
    let d = graphql(&q, json!({"q": terms(slug, pulls, text), "a": after})).await?;
    Ok(if pulls { Found::Pulls(page(&d["search"], pull)) } else { Found::Issues(page(&d["search"], issue)) })
}

/// Percent signs for a part of an address.
pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Where a change branched off, as GitHub sees it.
pub async fn fork_point(slug: &Slug, number: u64, base: &str, head: &str) -> anyhow::Result<String> {
    let common = async |a: &str| anyhow::Ok(s(&rest("GET", &format!("repos/{slug}/compare/{}...{head}?per_page=1", encode(a)), None).await?["merge_base_commit"]["sha"]));
    let mut sha = common(base).await?;
    if sha == head {
        // It was merged, so the branch has all of it. GitHub remembers where the branch stood before.
        let was = s(&rest("GET", &format!("repos/{slug}/pulls/{number}"), None).await?["base"]["sha"]);
        sha = common(&was).await?;
    }
    ensure!(!sha.is_empty(), "GitHub didn't say where the change begins.");
    Ok(sha)
}

/// The part of a failed check's log that says what went wrong. None if there is no log to read.
pub async fn failure(slug: &Slug, check: &Check) -> Option<String> {
    let job: String = check.url.split("/job/").nth(1)?.chars().take_while(char::is_ascii_digit).collect();
    if job.is_empty() {
        return None;
    }
    let log = raw(&format!("repos/{slug}/actions/jobs/{job}/logs"), "application/vnd.github+json").await.ok()?;
    Some(tail_of(&String::from_utf8_lossy(&log)))
}

/// The lines before the last error. Each line of GitHub's logs begins with a long time stamp.
fn tail_of(log: &str) -> String {
    let lines: Vec<&str> = log.lines().map(|l| match l.split_once(' ') { Some((t, rest)) if t.len() > 20 && t.ends_with('Z') => rest, _ => l }).filter(|l| !l.starts_with("##[group]") && !l.starts_with("##[endgroup]")).collect();
    let end = lines.iter().rposition(|l| l.starts_with("##[error]")).map_or(lines.len(), |i| i + 1);
    ghost_core::util::clip_middle(&lines[end.saturating_sub(120)..end].join("\n"), 9_000)
}

const SAID: &str = "author{login avatarUrl(size:64)} authorAssociation body bodyHTML createdAt url";

fn said(v: &Value, kind: &str) -> Said {
    Said {
        author: login(&v["author"]),
        avatar: s(&v["author"]["avatarUrl"]),
        role: s(&v["authorAssociation"]),
        kind: kind.into(),
        html: s(&v["bodyHTML"]),
        text: s(&v["body"]),
        at: s(&v["createdAt"]),
        url: s(&v["url"]),
        path: s(&v["path"]),
        line: v["line"].as_u64().or(v["originalLine"].as_u64()).unwrap_or(0),
    }
}

fn checks(v: &Value) -> Vec<Check> {
    list(v).iter().map(|c| {
        // A check run has a status and a conclusion, the older commit status only a state.
        let old = c["context"].is_string();
        let how = if old { s(&c["state"]) } else if c["status"] == "COMPLETED" { s(&c["conclusion"]) } else { "PENDING".into() };
        let state = match how.as_str() { "SUCCESS" => "ok", "PENDING" | "EXPECTED" | "" => "run", "NEUTRAL" | "SKIPPED" => "skip", _ => "bad" };
        Check { name: s(if old { &c["context"] } else { &c["name"] }), state: state.into(), url: s(if old { &c["targetUrl"] } else { &c["detailsUrl"] }) }
    }).collect()
}

pub async fn pull_page(slug: &Slug, number: u64) -> anyhow::Result<PullPage> {
    let q = format!("query($o:String!,$n:String!,$i:Int!){{repository(owner:$o,name:$n){{pullRequest(number:$i){{{PULL} body bodyHTML thread:comments(last:100){{nodes{{{SAID}}}}} reviews(last:50){{nodes{{state {SAID} comments(first:50){{nodes{{{SAID} path line originalLine}}}}}}}} closingIssuesReferences(first:10){{nodes{{number title body}}}} log:commits(last:100){{nodes{{commit{{oid committedDate messageHeadline author{{name user{{login}}}}}}}}}} last:commits(last:1){{nodes{{commit{{statusCheckRollup{{contexts(first:100){{nodes{{... on CheckRun{{name status conclusion detailsUrl}} ... on StatusContext{{context state targetUrl}}}}}}}}}}}}}}}}}}}}");
    let d = graphql(&q, json!({"o": slug.owner, "n": slug.name, "i": number})).await?;
    let v = &d["repository"]["pullRequest"];
    ensure!(v.is_object(), "There is no pull request {number} in {slug}.");
    let mut all: Vec<Said> = list(&v["thread"]).iter().map(|c| said(c, "comment")).collect();
    for r in list(&v["reviews"]) {
        let kind = match r["state"].as_str() { Some("APPROVED") => "approved", Some("CHANGES_REQUESTED") => "changes", Some("DISMISSED") => "dismissed", Some("PENDING") => continue, _ => "comment" };
        // A review that only holds remarks on lines has no text of its own.
        if kind != "comment" || !s(&r["body"]).is_empty() {
            all.push(said(r, kind));
        }
        all.extend(list(&r["comments"]).iter().map(|c| said(c, "line")));
    }
    all.sort_by(|a, b| a.at.cmp(&b.at));
    Ok(PullPage {
        pull: pull(v),
        html: s(&v["bodyHTML"]),
        text: s(&v["body"]),
        said: all,
        checks: checks(&v["last"]["nodes"][0]["commit"]["statusCheckRollup"]["contexts"]),
        closes: list(&v["closingIssuesReferences"]).iter().map(|i| Linked { number: n(&i["number"]), title: s(&i["title"]), text: s(&i["body"]) }).collect(),
        commits: n(&v["commits"]["totalCount"]),
        log: list(&v["log"]).iter().map(commit).collect(),
    })
}

pub async fn issue_page(slug: &Slug, number: u64) -> anyhow::Result<IssuePage> {
    let q = format!("query($o:String!,$n:String!,$i:Int!){{repository(owner:$o,name:$n){{issue(number:$i){{{ISSUE} body bodyHTML thread:comments(last:100){{nodes{{{SAID}}}}}}}}}}}");
    let d = graphql(&q, json!({"o": slug.owner, "n": slug.name, "i": number})).await?;
    let v = &d["repository"]["issue"];
    ensure!(v.is_object(), "There is no issue {number} in {slug}.");
    Ok(IssuePage { issue: issue(v), html: s(&v["bodyHTML"]), text: s(&v["body"]), said: list(&v["thread"]).iter().map(|c| said(c, "comment")).collect() })
}

/// Where the newest commit of a pull request is now, and whether it's still open.
pub async fn head(slug: &Slug, number: u64) -> anyhow::Result<(String, String)> {
    let v = rest("GET", &format!("repos/{slug}/pulls/{number}"), None).await?;
    Ok((s(&v["head"]["sha"]), s(&v["state"])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_addresses() {
        for a in ["ann/tide-clock", " https://github.com/ann/tide-clock.git ", "git@github.com:ann/tide-clock.git", "https://github.com/ann/tide-clock/pull/12", "github.com/ann/tide-clock?tab=readme", "ssh://git@github.com/ann/tide-clock"] {
            assert_eq!(Slug::parse(a).unwrap().to_string(), "ann/tide-clock", "{a}");
        }
        for a in ["", "ann", "ann/", "../x", "ann/..", "a b/c", "https://gitlab.com/ann/x", "-x/y", "ann/-x", "https://github.com.evil.org/a/b", "a@b/c"] {
            assert!(Slug::parse(a).is_err(), "{a}");
        }
        assert_eq!(Slug::parse("ann/.github").unwrap().file(), "ann__.github");
    }

    #[test]
    fn reads_a_pull_request() {
        let p = pull(&json!({"number": 7, "state": "OPEN", "author": null, "authorAssociation": "FIRST_TIME_CONTRIBUTOR", "mergeable": "CONFLICTING", "reviewDecision": "CHANGES_REQUESTED",
            "solves": {"nodes": [{"number": 3}]}, "commits": {"nodes": [{"commit": {"statusCheckRollup": {"state": "FAILURE", "contexts": {"checkRunCount": 4, "checkRunCountsByState": [{"state": "IN_PROGRESS", "count": 1}, {"state": "SUCCESS", "count": 3}], "statusContextCount": 1, "statusContextCountsByState": [{"state": "PENDING", "count": 1}]}}}}]}, "labels": {"nodes": [{"name": "bug", "color": "ff0000"}]}}));
        assert_eq!((p.number, p.author.as_str(), p.state.as_str(), p.decision.as_str(), p.checks.as_str()), (7, "ghost", "open", "changes", "bad"));
        assert_eq!((p.checks_done, p.checks_all, p.closes.as_slice()), (3, 5, &[3u64][..]));
        assert!(p.newcomer && p.conflicts && !p.mine && p.labels[0].name == "bug");
        // Nobody protects the branch, so GitHub decides nothing. The word of a maintainer still counts, and so does what was pushed after it.
        let c = |sha: &str| json!({"commit": {"oid": sha}});
        let p = pull(&json!({"headRefOid": "c3", "reviewDecision": null, "recent": {"nodes": [c("c1"), c("c2"), c("c3")]}, "opinions": {"nodes": [{"state": "CHANGES_REQUESTED", "author": {"login": "ann"}, "submittedAt": "2026-12-26T10:00:00Z", "commit": {"oid": "c1"}}, {"state": "DISMISSED"}]}}));
        assert_eq!((p.decision.as_str(), p.opinions.len(), p.wanted().unwrap().by.as_str(), p.after("c1"), p.after("x"), p.answered()), ("changes", 1, "ann", Some(2), None, true));
        let c = checks(&json!({"nodes": [{"name": "test", "status": "COMPLETED", "conclusion": "TIMED_OUT"}, {"name": "lint", "status": "QUEUED"}, {"context": "deploy", "state": "SUCCESS", "targetUrl": "u"}]}));
        assert_eq!(c.iter().map(|c| c.state.as_str()).collect::<Vec<_>>(), ["bad", "run", "ok"]);
    }

    #[test]
    fn a_search_stays_in_its_repository() {
        let r = Slug::parse("ann/tide-clock").unwrap();
        assert_eq!(terms(&r, true, " high repo:evil/x -org:evil water is:issue label:bug "), "repo:ann/tide-clock is:pr sort:updated-desc high water label:bug");
        assert_eq!(encode("feature/a#b c"), "feature/a%23b%20c");
    }

    #[test]
    fn logs_end_at_the_error() {
        let t = tail_of("2026-12-26T10:00:00.1234567Z ##[group]Run npm test\n2026-12-26T10:00:01.1234567Z not ok 1\n2026-12-26T10:00:02.1234567Z ##[error]Process completed with exit code 1.\n2026-12-26T10:00:03.1234567Z Cleaning up\n");
        assert_eq!(t, "not ok 1\n##[error]Process completed with exit code 1.");
    }

    #[test]
    fn refusals_say_what_is_wrong() {
        assert_eq!(refusal(br#"{"message":"Validation Failed","errors":["Can not approve your own pull request"]}"#, ""), "Can not approve your own pull request");
        assert_eq!(refusal(br#"{"message":"Not Found"}"#, "x"), "Not Found");
        assert_eq!(refusal(b"", "gh: no connection"), "no connection");
    }
}
