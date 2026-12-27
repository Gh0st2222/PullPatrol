//! What PullPatrol keeps on the drive, and what of it can go.

use crate::proc::git_here;
use ghost_core::util::home;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Part {
    /// "repos", "work", "undo", "media" or "rest"
    pub id: String,
    pub bytes: u64,
    /// The largest first.
    pub items: Vec<(String, u64)>,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct Use {
    pub total: u64,
    pub parts: Vec<Part>,
}

/// The size of everything below a folder. Links aren't followed, so nothing is counted twice or outside.
pub fn size(p: &Path) -> u64 {
    std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| match e.metadata() {
        Ok(m) if m.is_dir() => size(&e.path()),
        Ok(m) if m.is_file() => m.len(),
        _ => 0,
    }).sum()
}

fn below(p: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()
}
fn name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// The clones by "owner/name".
pub fn clones() -> Vec<(String, PathBuf)> {
    below(&home().join("repos")).iter().flat_map(|o| below(o).into_iter().map(move |r| (format!("{}/{}", name(o), name(&r)), r))).filter(|(n, _)| !n.contains(".gone")).collect()
}

/// `works` gives the folders of the agents a name.
pub fn measure(works: &[(String, String)]) -> Use {
    let part = |id: &str, mut items: Vec<(String, u64)>| {
        items.retain(|i| i.1 > 0);
        items.sort_by_key(|i| std::cmp::Reverse(i.1));
        Part { id: id.into(), bytes: items.iter().map(|i| i.1).sum(), items }
    };
    let one = |n: &str| vec![(String::new(), size(&home().join(n)))];
    let all = size(&home());
    let mut parts = vec![
        part("repos", clones().into_iter().map(|(n, p)| (n, size(&p))).collect()),
        part("work", below(&home().join("work")).iter().map(|p| { let id = name(p); (works.iter().find(|w| w.0 == id).map_or(id, |w| w.1.clone()), size(p)) }).collect()),
        part("undo", one("shadow")),
        part("media", one("media")),
    ];
    let known: u64 = parts.iter().map(|p| p.bytes).sum();
    parts.push(part("rest", vec![(String::new(), all.saturating_sub(known))]));
    Use { total: all, parts }
}

/// Folders that a build makes and can make again. Only those, because a project can also ignore what somebody wrote by hand.
const BUILT: &[&str] = &["node_modules", "target", "dist", "build", "out", ".next", ".nuxt", ".svelte-kit", ".output", ".venv", "venv", "__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache", ".tox", ".gradle", ".cache", ".turbo", ".parcel-cache", ".dart_tool", ".terraform", "bin", "obj", "coverage", "DerivedData", "Pods", "vendor", "deps", "_build", "zig-cache", ".zig-cache", "cmake-build-debug", "cmake-build-release"];

/// Deletes the build folders in an agent's copy. Git has to ignore them, or they stay.
pub async fn drop_builds(dir: &Path) -> anyhow::Result<()> {
    let list = git_here(dir, &["ls-files", "--others", "--ignored", "--exclude-standard", "--directory", "-z"]).await?;
    let gone: Vec<PathBuf> = list.split('\0').filter_map(|p| p.strip_suffix('/')).filter(|p| BUILT.contains(&p.rsplit('/').next().unwrap_or(p))).map(|p| dir.join(p)).collect();
    tokio::task::spawn_blocking(move || gone.iter().for_each(|p| { let _ = std::fs::remove_dir_all(p); })).await?;
    Ok(())
}

/// Deletes what an interrupted delete or clone has left behind, and copies that belong to no work any more.
pub fn sweep(has_work: impl Fn(&str) -> bool) {
    let old = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a > Duration::from_secs(2 * 3600));
    for r in below(&home().join("repos")).iter().flat_map(|o| below(o)) {
        let n = name(&r);
        if (n.contains(".gone") || n.contains(".part")) && old(&r) {
            let _ = std::fs::remove_dir_all(r);
        }
    }
    for w in below(&home().join("work")) {
        let n = name(&w);
        if n.starts_with("work_") && !has_work(&n) && old(&w) {
            let _ = std::fs::remove_dir_all(&w);
        } else {
            below(&w).into_iter().filter(|p| name(p).ends_with(".gone")).for_each(|p| { let _ = std::fs::remove_dir_all(p); });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc::git;

    #[tokio::test]
    async fn only_build_folders_go() {
        let d = tempfile::tempdir().unwrap();
        let put = |p: &str| { let f = d.path().join(p); std::fs::create_dir_all(f.parent().unwrap()).unwrap(); std::fs::write(f, "x").unwrap() };
        put("web/node_modules/a/index.js");
        put("target/debug/app.exe");
        put("notes/mine.txt");
        put(".env");
        // Not ignored, so it belongs to the project.
        put("src/build/plan.rs");
        std::fs::write(d.path().join(".gitignore"), "node_modules\n/target\nnotes\n.env\n").unwrap();
        git(d.path(), &["init", "-q"]).await.unwrap();
        assert!(size(d.path()) > 5);
        drop_builds(d.path()).await.unwrap();
        let there = |p: &str| d.path().join(p).exists();
        assert!(!there("web/node_modules") && !there("target") && there("notes/mine.txt") && there(".env") && there("src/build/plan.rs"));
    }
}
