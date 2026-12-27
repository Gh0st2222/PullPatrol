//! Newer versions of the app: what GitHub offers, the download, and the check that it is the right file.

use crate::{gh, watch};
use anyhow::{bail, ensure, Context};
use futures_util::StreamExt;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

const REPO: &str = "Gh0st2222/PullPatrol";

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Update {
    pub version: String,
    /// Its page on GitHub.
    pub url: String,
    pub notes: String,
    pub size: u64,
    #[serde(skip)]
    file: String,
    /// The SHA-256 GitHub has worked out for the installer.
    #[serde(skip)]
    sum: String,
}

fn folder() -> PathBuf {
    ghost_core::util::home().join("update")
}

/// Where installers come from. The tests have a server of their own.
fn source() -> String {
    std::env::var("PULLPATROL_RELEASES").unwrap_or_else(|_| format!("https://github.com/{REPO}/releases/download/"))
}

/// The newest release, if it is newer than `here` and its installer is there.
fn read(v: &Value, here: &str, source: &str) -> Option<Update> {
    let version = gh::s(&v["tag_name"]).trim_start_matches('v').to_string();
    if !watch::newer(&version, here) {
        return None;
    }
    let name = format!("PullPatrol_{version}_x64-setup.exe");
    let a = v["assets"].as_array()?.iter().find(|a| a["name"] == name.as_str() && a["state"] == "uploaded")?;
    let (file, sum) = (gh::s(&a["browser_download_url"]), gh::s(&a["digest"]).strip_prefix("sha256:")?.to_lowercase());
    let sound = file.starts_with(source) && sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit());
    sound.then(|| Update { version, url: gh::s(&v["html_url"]), notes: gh::s(&v["body"]), size: a["size"].as_u64().unwrap_or(0), file, sum })
}

/// Asks GitHub. None when there is nothing newer.
pub async fn newest() -> anyhow::Result<Option<Update>> {
    Ok(read(&gh::rest("GET", &format!("repos/{REPO}/releases/latest"), None).await?, env!("CARGO_PKG_VERSION"), &source()))
}

/// Downloads the installer and compares it with the sum GitHub gives. `tell` hears how much is there, from 0 to 1.
pub async fn download(u: &Update, tell: impl Fn(f64)) -> anyhow::Result<PathBuf> {
    let dir = folder();
    tokio::fs::create_dir_all(&dir).await?;
    let (part, whole) = (dir.join("download.part"), dir.join(format!("PullPatrol_{}_x64-setup.exe", u.version)));
    let client = reqwest::Client::builder().user_agent("pullpatrol").https_only(u.file.starts_with("https:")).connect_timeout(Duration::from_secs(15)).read_timeout(Duration::from_secs(40)).build()?;
    let r = client.get(&u.file).send().await.context("The update couldn't be downloaded")?.error_for_status().context("The update couldn't be downloaded")?;
    let (mut from, mut to, mut sum, mut got, mut said) = (r.bytes_stream(), tokio::fs::File::create(&part).await?, Sha256::new(), 0u64, 0u64);
    while let Some(b) = from.next().await {
        let b = b.context("The download was interrupted")?;
        got += b.len() as u64;
        ensure!(got <= u.size, "The download is larger than it should be, so it was thrown away.");
        sum.update(&b);
        to.write_all(&b).await?;
        let now = got * 100 / u.size.max(1);
        if now != said {
            said = now;
            tell(now as f64 / 100.0);
        }
    }
    to.flush().await?;
    drop(to);
    let sum: String = sum.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != u.size || sum != u.sum {
        let _ = tokio::fs::remove_file(&part).await;
        bail!("The download is not the file that GitHub describes, so it was thrown away. Try again.");
    }
    tokio::fs::rename(&part, &whole).await?;
    Ok(whole)
}

/// An installer is needed once.
pub fn clean() {
    let _ = std::fs::remove_dir_all(folder());
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_sound_installer_is_offered() {
        let from = "https://github.com/Gh0st2222/PullPatrol/releases/download/";
        let v = |name: &str, url: &str, digest: &str| json!({"tag_name": "v0.3.0", "html_url": "https://github.com/x", "body": "New", "assets": [{"name": "patrol.exe", "state": "uploaded"}, {"name": name, "state": "uploaded", "size": 9, "digest": digest, "browser_download_url": url}]});
        let (name, sum) = ("PullPatrol_0.3.0_x64-setup.exe", format!("sha256:{}", "ab".repeat(32)));
        let good = v(name, &format!("{from}v0.3.0/{name}"), &sum);
        assert_eq!(read(&good, "0.2.0", from).map(|u| (u.version, u.size)), Some(("0.3.0".into(), 9)));
        assert!(read(&good, "0.3.0", from).is_none(), "the same version");
        assert!(read(&v(name, "https://evil.invalid/x.exe", &sum), "0.2.0", from).is_none(), "from elsewhere");
        assert!(read(&v(name, &format!("{from}v0.3.0/{name}"), ""), "0.2.0", from).is_none(), "without a sum");
        assert!(read(&v("PullPatrol_0.3.0_arm64-setup.exe", &format!("{from}x"), &sum), "0.2.0", from).is_none(), "for other computers");
    }
}
