//! Runs `git` and `gh`, without a window and without anyone to answer a question.

use anyhow::{anyhow, bail};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub const QUICK: Duration = Duration::from_secs(45);
/// Very large projects take a while the first time.
pub const LONG: Duration = Duration::from_secs(3600);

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

/// Hears each line a program writes about its progress.
pub type Watch<'a> = &'a (dyn Fn(&str) + Send + Sync);

pub async fn run(exe: &str, dir: Option<&Path>, args: &[&str], input: Option<&[u8]>, limit: Duration) -> anyhow::Result<Ran> {
    run_with(exe, dir, args, input, limit, &[], None).await
}

pub async fn run_with(exe: &str, dir: Option<&Path>, args: &[&str], input: Option<&[u8]>, limit: Duration, env: &[(&str, &str)], watch: Option<Watch<'_>>) -> anyhow::Result<Ran> {
    let mut cmd = tokio::process::Command::new(exe);
    cmd.args(args);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    cmd.env("GH_PROMPT_DISABLED", "1").env("GH_NO_UPDATE_NOTIFIER", "1").env("NO_COLOR", "1").env("GH_PAGER", "cat").env_remove("GH_FORCE_TTY").env_remove("GH_REPO");
    cmd.env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never").env("GIT_EDITOR", "true").env("GIT_PAGER", "cat").env("LC_ALL", "C");
    // Set by a surrounding hook or shell, these would send git to another repository.
    cmd.env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE").env_remove("GHOST_API_KEY");
    cmd.envs(env.iter().copied());
    cmd.stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(ghost_core::util::NO_WINDOW);
    let name = Path::new(exe).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let work = async {
        let mut child = cmd.spawn().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound && dir.is_none_or(Path::is_dir) { anyhow!("{name} isn't installed") } else { e.into() })?;
        // Written on the side, because a program that answers before it has read everything would block both.
        let feed = child.stdin.take().zip(input.map(<[u8]>::to_vec)).map(|(mut pipe, data)| tokio::spawn(async move { pipe.write_all(&data).await }));
        let (mut out, mut err) = (vec![], vec![]);
        let (mut a, mut b) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
        let listen = async {
            let (mut part, mut line) = ([0u8; 4096], vec![]);
            loop {
                let n = b.read(&mut part).await?;
                if n == 0 {
                    break;
                }
                for c in &part[..n] {
                    // Git writes a carriage return after each step of its progress, and those aren't worth keeping.
                    if watch.is_some() && matches!(c, b'\r' | b'\n') {
                        if let Some(w) = watch {
                            w(String::from_utf8_lossy(&line).trim());
                        }
                        if *c == b'\n' {
                            err.append(&mut line);
                            err.push(b'\n');
                        }
                        line.clear();
                    } else {
                        line.push(*c);
                    }
                }
            }
            err.append(&mut line);
            std::io::Result::Ok(())
        };
        let (read, heard) = tokio::join!(a.read_to_end(&mut out), listen);
        read?;
        heard?;
        let status = child.wait().await?;
        if let Some(f) = feed {
            let _ = f.await;
        }
        anyhow::Ok(Ran { ok: status.success(), out, err: String::from_utf8_lossy(&err).into_owned() })
    };
    tokio::time::timeout(limit, work).await.map_err(|_| anyhow!("{name} took longer than {} seconds", limit.as_secs()))?
}

/// GitHub's sign-in from `gh`, for Git. Small clones fetch old versions of files when they are first asked for, so every call may need it.
pub fn sign_in() -> Vec<String> {
    let exe = which(&gh_exe()).unwrap_or_else(|| PathBuf::from(gh_exe()));
    vec!["-c".into(), "credential.https://github.com.helper=".into(), "-c".into(), format!("credential.https://github.com.helper=!'{}' auth git-credential", exe.to_string_lossy().replace('\\', "/"))]
}

pub async fn git_with(dir: &Path, args: &[&str], input: Option<&[u8]>, limit: Duration, env: &[(&str, &str)], watch: Option<Watch<'_>>) -> anyhow::Result<Ran> {
    let sign = sign_in();
    let mut all = vec!["-c", "core.quotepath=false", "-c", "core.longpaths=true"];
    all.extend(sign.iter().map(String::as_str));
    all.extend(args);
    run_with("git", Some(dir), &all, input, limit, env, watch).await
}

pub async fn git(dir: &Path, args: &[&str]) -> anyhow::Result<String> {
    git_bytes(dir, args, QUICK).await.map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// Only what is here already. Without this, a question about an unknown commit would make Git ask the network.
pub async fn git_here(dir: &Path, args: &[&str]) -> anyhow::Result<String> {
    git_with(dir, args, None, QUICK, &[("GIT_NO_LAZY_FETCH", "1")], None).await?.text()
}

pub async fn git_bytes(dir: &Path, args: &[&str], limit: Duration) -> anyhow::Result<Vec<u8>> {
    git_with(dir, args, None, limit, &[], None).await?.bytes()
}

/// For everything that goes over the network and may take long.
pub async fn git_net(dir: &Path, args: &[&str]) -> anyhow::Result<String> {
    git_with(dir, args, None, LONG, &[], None).await?.text()
}

fn which(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    if p.is_absolute() {
        return Some(p.into());
    }
    std::env::split_paths(&std::env::var_os("PATH")?).flat_map(|d| [d.join(format!("{name}.exe")), d.join(name)]).find(|f| f.is_file())
}
