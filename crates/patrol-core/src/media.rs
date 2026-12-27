//! Pictures and videos from GitHub, kept on disk. The page never loads anything from the web itself.
//!
//! Only GitHub's own hosts are asked. Pictures from elsewhere already come through GitHub's proxy, so no stranger's server learns who looked.

use anyhow::{bail, ensure};
use futures_util::StreamExt;
use reqwest::Url;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

/// GitHub's own limit for videos is 100 MB.
const LARGEST: usize = 110 * 1024 * 1024;
/// All together. The ones not looked at for the longest time go first.
const KEEP: u64 = 1024 * 1024 * 1024;

pub fn is_media(path: &str) -> bool {
    kind_of(path).is_some()
}

/// The type of a file by its name, for pictures and videos only.
pub fn kind_of(path: &str) -> Option<&'static str> {
    Some(match path.rsplit('.').next()?.to_ascii_lowercase().as_str() {
        "png" | "apng" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "svg" => "image/svg+xml",
        "mp4" | "m4v" | "mov" => "video/mp4",
        "webm" => "video/webm",
        _ => return None,
    })
}

/// The type by what is in it. What a server claims isn't trusted.
pub fn sniff(b: &[u8]) -> Option<&'static str> {
    let at = |i: usize, s: &[u8]| b.get(i..i + s.len()) == Some(s);
    Some(match () {
        _ if at(0, b"\x89PNG") => "image/png",
        _ if at(0, b"\xff\xd8\xff") => "image/jpeg",
        _ if at(0, b"GIF8") => "image/gif",
        _ if at(0, b"RIFF") && at(8, b"WEBP") => "image/webp",
        _ if at(4, b"ftypavif") || at(4, b"ftypavis") => "image/avif",
        // QuickTime files play as MP4 when they hold H.264, which is what phones and Macs record.
        _ if at(4, b"ftyp") => "video/mp4",
        _ if at(0, b"\x1a\x45\xdf\xa3") => "video/webm",
        _ if at(0, b"BM") => "image/bmp",
        _ if at(0, b"\0\0\x01\0") => "image/x-icon",
        _ if String::from_utf8_lossy(&b[..b.len().min(600)]).contains("<svg") => "image/svg+xml",
        _ => return None,
    })
}

/// Whether an address belongs to GitHub's file storage.
fn ours(u: &Url, first: bool) -> bool {
    let host = u.host_str().unwrap_or("");
    if u.scheme() != "https" || u.port().is_some() || !u.username().is_empty() {
        return false;
    }
    let files = host.ends_with(".githubusercontent.com") || host == "github.githubassets.com";
    // Attachments have an address on github.com and lead to a storage at Amazon.
    let attached = host == "github.com" && (u.path().starts_with("/user-attachments/") || u.path().split('/').any(|p| matches!(p, "assets" | "raw" | "files")) || repo_file(u).is_some());
    let store = host.starts_with("github-production-user-asset-") && host.ends_with(".s3.amazonaws.com");
    files || attached || !first && store
}

/// A file inside a repository, by the addresses people paste: the repository, and the reference and path in one.
fn repo_file(u: &Url) -> Option<(String, String)> {
    let p: Vec<&str> = u.path().trim_start_matches('/').split('/').collect();
    let (repo, rest) = match u.host_str()? {
        "github.com" if p.len() > 4 && (p[2] == "raw" || p[2] == "blob" && u.query().is_some_and(|q| q.contains("raw="))) => (&p[..2], &p[3..]),
        "raw.githubusercontent.com" if p.len() > 3 => (&p[..2], &p[2..]),
        _ => return None,
    };
    let rest = if rest.starts_with(&["refs", "heads"]) { &rest[2..] } else { rest };
    (rest.len() > 1).then(|| (repo.join("/"), rest.join("/")))
}

/// Files of a private repository are only given to someone who is signed in, so `gh` gets them.
async fn signed_in(repo: &str, rest: &str) -> anyhow::Result<Vec<u8>> {
    let slug = crate::gh::Slug::parse(repo)?;
    // A branch name can have slashes too, and nothing in the address says where it ends.
    let cuts: Vec<usize> = rest.match_indices('/').map(|(i, _)| i).take(3).collect();
    for i in cuts {
        if let Ok(b) = crate::gh::raw(&format!("repos/{slug}/contents/{}?ref={}", &rest[i + 1..], &rest[..i].replace('/', "%2F")), "application/vnd.github.raw").await {
            return Ok(b);
        }
    }
    bail!("GitHub doesn't have this file, or this account may not see it.")
}

fn test_host(u: &Url) -> bool {
    std::env::var("PULLPATROL_MEDIA").is_ok_and(|t| u.as_str().starts_with(&t))
}

fn client() -> &'static reqwest::Client {
    static C: OnceLock<reqwest::Client> = OnceLock::new();
    C.get_or_init(|| {
        let follow = reqwest::redirect::Policy::custom(|a| if a.previous().len() > 5 || !(ours(a.url(), false) || test_host(a.url())) { a.stop() } else { a.follow() });
        reqwest::Client::builder().user_agent("pullpatrol").redirect(follow).connect_timeout(Duration::from_secs(15)).read_timeout(Duration::from_secs(40)).build().expect("http client")
    })
}

fn folder() -> PathBuf {
    ghost_core::util::home().join("media")
}

/// Where a file is kept. Private files carry a pass in their address that changes every few minutes, which isn't part of the name.
fn place(u: &Url) -> PathBuf {
    let mut plain = u.clone();
    if u.host_str().is_some_and(|h| h.starts_with("private-")) {
        plain.set_query(None);
    }
    folder().join(Sha256::digest(plain.as_str().as_bytes()).iter().take(16).map(|b| format!("{b:02x}")).collect::<String>())
}

/// The file behind an address and its type.
///
/// Files of private repositories are fetched with the user's account. `only` limits that to one repository. It is set when
/// a model will see the file: a stranger could otherwise point to a picture in another private repository of the user.
pub async fn fetch(url: &str, only: Option<&crate::gh::Slug>) -> anyhow::Result<(PathBuf, &'static str)> {
    let u = Url::parse(url)?;
    ensure!(ours(&u, true) || test_host(&u), "Only files stored at GitHub are shown.");
    let path = place(&u);
    let read_start = |p: &PathBuf| {
        use std::io::Read;
        let mut b = vec![0; 1024];
        let n = std::fs::File::open(p).ok()?.read(&mut b).ok()?;
        sniff(&b[..n])
    };
    // What a branch holds can change under the same address.
    let file = repo_file(&u);
    let old = file.is_some() && path.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e > Duration::from_secs(300)));
    if let Some(kind) = read_start(&path).filter(|_| !old) {
        if file.is_some() {
            return Ok((path, kind));
        }
        let _ = std::fs::File::options().append(true).open(&path).and_then(|f| f.set_modified(std::time::SystemTime::now()));
        return Ok((path, kind));
    }
    let res = client().get(u).send().await?;
    let mut data = vec![];
    match file.filter(|(r, _)| only.is_none_or(|o| o.to_string().eq_ignore_ascii_case(r))) {
        Some((repo, rest)) if !res.status().is_success() => data = signed_in(&repo, &rest).await?,
        _ if !res.status().is_success() => bail!("GitHub answered with {}", res.status()),
        _ => {
            let mut body = res.bytes_stream();
            while let Some(part) = body.next().await {
                data.extend_from_slice(&part?);
                ensure!(data.len() <= LARGEST, "This file is too large to show.");
            }
        }
    }
    let kind = sniff(&data).ok_or_else(|| anyhow::anyhow!("This isn't a picture or a video."))?;
    std::fs::create_dir_all(folder())?;
    // Two may ask for the same file at the same time.
    let tmp = path.with_extension(ghost_core::util::id("part"));
    std::fs::write(&tmp, &data)?;
    std::fs::rename(&tmp, &path)?;
    Ok((path, kind))
}

/// Makes room when the folder has grown too large.
pub fn tidy() {
    trim(KEEP);
}

pub fn trim(keep: u64) {
    let mut all: Vec<_> = std::fs::read_dir(folder()).into_iter().flatten().flatten().filter_map(|e| { let m = e.metadata().ok()?; Some((m.modified().ok()?, m.len(), e.path())) }).collect();
    let mut total: u64 = all.iter().map(|f| f.1).sum();
    all.sort();
    for (_, size, path) in all {
        if total <= keep {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            total -= size;
        }
    }
}

/// Addresses of pictures and videos in a text that GitHub turned into HTML.
pub fn in_html(html: &str) -> Vec<String> {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| regex::Regex::new(r#"(?s)<(?:img|video|source)\b[^>]*?\ssrc="([^"]+)""#).unwrap());
    let mut out: Vec<String> = vec![];
    for c in r.captures_iter(html) {
        let u = c[1].replace("&amp;", "&");
        if !out.contains(&u) && Url::parse(&u).is_ok_and(|u| ours(&u, true) || test_host(&u)) && !u.contains("githubassets.com") {
            out.push(u);
        }
    }
    out
}

/// Pictures for a model that can see, at most four, scaled to what it takes.
pub async fn for_model(html: &str, repo: &crate::gh::Slug) -> Vec<String> {
    let mut out = vec![];
    for u in in_html(html).into_iter().take(8) {
        let Ok((path, kind)) = fetch(&u, Some(repo)).await else { continue };
        if !matches!(kind, "image/png" | "image/jpeg" | "image/webp" | "image/gif") {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let small = path.with_extension("small");
        let file = match ghost_core::engine::picture_for_model(&bytes) {
            Ok(Some(b)) if std::fs::write(&small, &b).is_ok() => small,
            Ok(None) => path,
            _ => continue,
        };
        out.push(file.to_string_lossy().into_owned());
        if out.len() == 4 {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_githubs_own_files() {
        let ok = |s: &str| ours(&Url::parse(s).unwrap(), true);
        for u in ["https://github.com/user-attachments/assets/1-2", "https://private-user-images.githubusercontent.com/1/2.mp4?jwt=x", "https://camo.githubusercontent.com/abc", "https://github.com/ann/clock/assets/1/2", "https://raw.githubusercontent.com/a/b/main/x.png", "https://avatars.githubusercontent.com/u/1?s=64"] {
            assert!(ok(u), "{u}");
        }
        for u in ["http://github.com/user-attachments/assets/1", "https://example.com/x.png", "https://githubusercontent.com.evil.io/x", "https://github.com/ann/clock", "https://github.com:8443/user-attachments/assets/1", "https://x@github.com/user-attachments/assets/1", "file:///c:/x.png", "https://github-production-user-asset-6210df.s3.amazonaws.com/1"] {
            assert!(!ok(u), "{u}");
        }
        assert!(ours(&Url::parse("https://github-production-user-asset-6210df.s3.amazonaws.com/1").unwrap(), false));
    }

    #[test]
    fn knows_files_in_repositories() {
        let f = |s: &str| repo_file(&Url::parse(s).unwrap()).map(|(a, b)| format!("{a} {b}"));
        assert_eq!(f("https://github.com/ann/clock/raw/main/docs/x.png").unwrap(), "ann/clock main/docs/x.png");
        assert_eq!(f("https://github.com/ann/clock/blob/main/x.png?raw=true").unwrap(), "ann/clock main/x.png");
        assert_eq!(f("https://raw.githubusercontent.com/ann/clock/refs/heads/main/x.png").unwrap(), "ann/clock main/x.png");
        assert!(f("https://github.com/ann/clock/blob/main/x.png").is_none() && f("https://github.com/user-attachments/assets/1").is_none());
    }

    #[test]
    fn a_new_pass_is_the_same_file() {
        let p = |s: &str| place(&Url::parse(s).unwrap());
        assert_eq!(p("https://private-user-images.githubusercontent.com/1/2.png?jwt=a"), p("https://private-user-images.githubusercontent.com/1/2.png?jwt=b"));
        assert_ne!(p("https://avatars.githubusercontent.com/u/1?s=64"), p("https://avatars.githubusercontent.com/u/1?s=20"));
    }

    #[test]
    fn finds_and_recognises_files() {
        let html = r#"<p><a><img width="3" alt="x" src="https://private-user-images.githubusercontent.com/1/2.png?jwt=a&amp;b=1"></a><img src="https://evil.io/x.png"><video src="https://github.com/user-attachments/assets/9" controls></video>"#;
        assert_eq!(in_html(html), ["https://private-user-images.githubusercontent.com/1/2.png?jwt=a&b=1", "https://github.com/user-attachments/assets/9"]);
        assert_eq!((sniff(b"\x89PNG\r\n"), sniff(b"\0\0\0\x18ftypqt  "), sniff(b"<html>")), (Some("image/png"), Some("video/mp4"), None));
        assert_eq!((kind_of("a/B.PNG"), kind_of("x.rs")), (Some("image/png"), None));
    }
}
