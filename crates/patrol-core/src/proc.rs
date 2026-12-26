//! Runs `git` and `gh`, without a window and without anyone to answer a question.

use anyhow::{anyhow, bail};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

pub const QUICK: Duration = Duration::from_secs(45);
pub const LONG: Duration = Duration::from_secs(1200);

pub struct Ran {
    pub ok: bool,
    pub out: Vec<u8>,
    pub err: String,
}

impl Ran {
    /// The output, or the program's own words as the error.
    pub fn bytes(self) -> anyhow::Result<Vec<u8>> {
        if self.ok {
            return Ok(self.out);
        }
        let both = format!("{}\n{}", self.err.trim(), String::from_utf8_lossy(&self.out).trim());
        let said = both.trim();
        bail!("{}", if said.is_empty() { "It failed without saying why".into() } else { ghost_core::util::clip(said, 900) })
    }
    pub fn text(self) -> anyhow::Result<String> {
        Ok(String::from_utf8_lossy(&self.bytes()?).into_owned())
    }
}

/// The path of GitHub's own program. Tests put a stand-in here.
pub fn gh_exe() -> String {
    std::env::var("PULLPATROL_GH").unwrap_or_else(|_| "gh".into())
}

pub async fn run(exe: &str, dir: Option<&Path>, args: &[&str], input: Option<&[u8]>, limit: Duration) -> anyhow::Result<Ran> {
    let mut cmd = tokio::process::Command::new(exe);
    cmd.args(args);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    cmd.env("GH_PROMPT_DISABLED", "1").env("GH_NO_UPDATE_NOTIFIER", "1").env("NO_COLOR", "1").env("GH_PAGER", "cat").env_remove("GH_FORCE_TTY").env_remove("GH_REPO");
    cmd.env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never").env("GIT_EDITOR", "true").env("GIT_PAGER", "cat").env("LC_ALL", "C");
    // Set by a surrounding hook or shell, these would send git to another repository.
    cmd.env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE").env_remove("GHOST_API_KEY");
    cmd.stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(ghost_core::util::NO_WINDOW);
    let name = Path::new(exe).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let work = async {
        let mut child = cmd.spawn().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound && dir.is_none_or(Path::is_dir) { anyhow!("{name} isn't installed") } else { e.into() })?;
        // Written on the side, because a program that answers before it has read everything would block both.
        let feed = child.stdin.take().zip(input.map(<[u8]>::to_vec)).map(|(mut pipe, data)| tokio::spawn(async move { pipe.write_all(&data).await }));
        let out = child.wait_with_output().await?;
        if let Some(f) = feed {
            let _ = f.await;
        }
        anyhow::Ok(out)
    };
    let o = tokio::time::timeout(limit, work).await.map_err(|_| anyhow!("{name} took longer than {} seconds", limit.as_secs()))??;
    Ok(Ran { ok: o.status.success(), out: o.stdout, err: String::from_utf8_lossy(&o.stderr).into_owned() })
}

pub async fn git(dir: &Path, args: &[&str]) -> anyhow::Result<String> {
    git_bytes(dir, args, QUICK).await.map(|b| String::from_utf8_lossy(&b).into_owned())
}

pub async fn git_bytes(dir: &Path, args: &[&str], limit: Duration) -> anyhow::Result<Vec<u8>> {
    let mut all = vec!["-c", "core.quotepath=false", "-c", "core.longpaths=true"];
    all.extend(args);
    run("git", Some(dir), &all, None, limit).await?.bytes()
}

/// Git with GitHub's sign-in from `gh`, for everything that goes over the network.
pub async fn git_net(dir: &Path, args: &[&str]) -> anyhow::Result<String> {
    let exe = which(&gh_exe()).unwrap_or_else(|| PathBuf::from(gh_exe()));
    let helper = format!("credential.https://github.com.helper=!'{}' auth git-credential", exe.to_string_lossy().replace('\\', "/"));
    let mut all = vec!["-c", "core.quotepath=false", "-c", "core.longpaths=true", "-c", "credential.https://github.com.helper=", "-c", &helper];
    all.extend(args);
    run("git", Some(dir), &all, None, LONG).await?.text()
}

fn which(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    if p.is_absolute() {
        return Some(p.into());
    }
    std::env::split_paths(&std::env::var_os("PATH")?).flat_map(|d| [d.join(format!("{name}.exe")), d.join(name)]).find(|f| f.is_file())
}
