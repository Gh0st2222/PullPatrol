//! Pictures and videos for the window, under http://pp.localhost. The page itself may not load anything from the web.
//!
//! `/media?u=<address at GitHub>` and `/blob?repo=<owner/name>&sha=<commit>&path=<file>`

use crate::App;
use patrol_core::gh::Slug;
use patrol_core::media;
use std::borrow::Cow;
use std::io::{Read, Seek, SeekFrom};
use tauri::http::{Request, Response};
use tauri::{AppHandle, Manager};

type Out = Response<Cow<'static, [u8]>>;

/// One answer holds at most this much. The player asks for the next part by itself.
const PART: u64 = 4 * 1024 * 1024;

pub async fn answer(app: &AppHandle, r: Request<Vec<u8>>) -> Out {
    match find(app, &r).await {
        Ok(o) => o,
        Err(e) => Response::builder().status(404).header("content-type", "text/plain; charset=utf-8").body(Cow::Owned(e.to_string().into_bytes())).unwrap(),
    }
}

/// Percent signs in an address, and nothing else.
fn plain(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        match (b[i], s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(c)) => {
                out.push(c);
                i += 3;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into()
}

async fn find(app: &AppHandle, r: &Request<Vec<u8>>) -> anyhow::Result<Out> {
    let query = r.uri().query().unwrap_or("");
    let get = |k: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|(n, _)| *n == k).map(|(_, v)| plain(v)).unwrap_or_default();
    let range = r.headers().get("range").and_then(|v| v.to_str().ok()).map(String::from);
    match r.uri().path() {
        "/media" => {
            let (path, kind) = media::fetch(&get("u"), None).await?;
            let mut f = std::fs::File::open(path)?;
            let all = f.metadata()?.len();
            let (from, to) = part(range.as_deref(), all)?;
            let mut data = vec![0; (to - from) as usize];
            f.seek(SeekFrom::Start(from))?;
            f.read_exact(&mut data)?;
            Ok(reply(kind, data, range.is_some().then_some((from, to, all))))
        }
        "/blob" => {
            let (slug, path) = (Slug::parse(&get("repo"))?, get("path"));
            let patrol = app.state::<App>().patrol.clone();
            let data = patrol.blob(&slug, &get("sha"), &path).await?;
            let kind = media::sniff(&data).filter(|_| media::is_media(&path)).ok_or_else(|| anyhow::anyhow!("This isn't a picture or a video."))?;
            let all = data.len() as u64;
            let (from, to) = part(range.as_deref(), all)?;
            Ok(reply(kind, data[from as usize..to as usize].to_vec(), range.is_some().then_some((from, to, all))))
        }
        _ => anyhow::bail!("There is nothing here."),
    }
}

/// First byte and the one after the last, for a header such as "bytes=100-".
fn part(range: Option<&str>, all: u64) -> anyhow::Result<(u64, u64)> {
    let Some(r) = range.and_then(|r| r.strip_prefix("bytes=")).and_then(|r| r.split(',').next()) else { return Ok((0, all)) };
    let (a, b) = r.split_once('-').unwrap_or((r, ""));
    let (from, to) = match (a.trim().parse::<u64>(), b.trim().parse::<u64>()) {
        (Ok(a), Ok(b)) => (a, (b + 1).min(all)),
        (Ok(a), _) => (a, all),
        (_, Ok(last)) => (all.saturating_sub(last), all),
        _ => (0, all),
    };
    anyhow::ensure!(from < to, "This part doesn't exist.");
    Ok((from, to.min(from + PART)))
}

fn reply(kind: &str, data: Vec<u8>, part: Option<(u64, u64, u64)>) -> Out {
    let mut r = Response::builder()
        .header("content-type", kind)
        .header("accept-ranges", "bytes")
        .header("cache-control", "private, max-age=300")
        .header("x-content-type-options", "nosniff")
        // An SVG is a document. If one is ever opened as such, it can do nothing.
        .header("content-security-policy", "default-src 'none'; style-src 'unsafe-inline'; sandbox");
    if let Some((from, to, all)) = part {
        r = r.status(206).header("content-range", format!("bytes {from}-{}/{all}", to - 1));
    }
    r.body(Cow::Owned(data)).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_of_a_video() {
        assert_eq!(part(None, 10).unwrap(), (0, 10));
        assert_eq!(part(Some("bytes=0-"), 10).unwrap(), (0, 10));
        assert_eq!(part(Some("bytes=2-4"), 10).unwrap(), (2, 5));
        assert_eq!(part(Some("bytes=-3"), 10).unwrap(), (7, 10));
        assert_eq!(part(Some("bytes=0-"), PART * 3).unwrap(), (0, PART));
        assert!(part(Some("bytes=10-"), 10).is_err());
    }

    #[test]
    fn addresses_are_read_as_they_were() {
        assert_eq!(plain("https%3A%2F%2Fa%2Fb%3Fx%3D1%26y%3D%C3%BC%"), "https://a/b?x=1&y=ü%");
    }
}
