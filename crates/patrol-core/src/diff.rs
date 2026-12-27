//! A unified diff as data: for the interface, for the reviewers, and to know which lines can carry a remark.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Line {
    /// '+', '-' or ' '.
    pub kind: char,
    /// Line numbers before and after. 0 where the line doesn't exist.
    pub old: u32,
    pub new: u32,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Hunk {
    /// What git shows behind the numbers, usually the function around it.
    pub around: String,
    pub lines: Vec<Line>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct File {
    pub path: String,
    /// The earlier name, if it was renamed or copied.
    pub from: String,
    /// "added", "removed", "renamed" or "changed".
    pub kind: String,
    pub added: u32,
    pub removed: u32,
    pub binary: bool,
    /// The file mode changed, for example to executable.
    pub mode: String,
    pub hunks: Vec<Hunk>,
}

/// Git puts names with odd characters into quotes and writes them like in C.
fn unquote(s: &str) -> String {
    let s = s.trim_end_matches(['\t', '\r']);
    let Some(inner) = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else { return s.into() };
    let (mut out, mut b) = (vec![], inner.bytes().peekable());
    while let Some(c) = b.next() {
        if c != b'\\' {
            out.push(c);
            continue;
        }
        match b.next() {
            Some(b'n') => out.push(b'\n'),
            Some(b't') => out.push(b'\t'),
            Some(d @ b'0'..=b'7') => {
                let mut n = (d - b'0') as u32;
                for _ in 0..2 {
                    if let Some(d @ b'0'..=b'7') = b.peek().copied() {
                        n = n * 8 + (d - b'0') as u32;
                        b.next();
                    }
                }
                out.push(n as u8);
            }
            Some(o) => out.push(o),
            None => {}
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn side(s: &str, letter: &str) -> String {
    let u = unquote(s);
    u.strip_prefix(letter).map(String::from).unwrap_or(u)
}

fn start(part: &str) -> u32 {
    part.trim_start_matches(['-', '+']).split(',').next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

fn count(part: &str) -> u32 {
    part.split_once(',').map_or(1, |(_, n)| n.parse().unwrap_or(0))
}

/// Files whose change is another one than in an earlier version, and files that aren't changed any more.
/// `differ` are the files that differ between the two versions as they stand.
pub fn moved(before: &[File], now: &[File], differ: &[String]) -> (Vec<String>, Vec<String>) {
    let same = |a: &File, b: &File| a.kind == b.kind && a.binary == b.binary && a.mode == b.mode && a.deed() == b.deed() && !(a.binary && differ.contains(&a.path));
    let new = now.iter().filter(|f| !before.iter().any(|b| b.path == f.path && same(b, f))).map(|f| f.path.clone()).collect();
    let gone = before.iter().filter(|b| !now.iter().any(|f| f.path == b.path)).map(|b| b.path.clone()).collect();
    (new, gone)
}

pub fn parse(text: &str) -> Vec<File> {
    let mut files: Vec<File> = vec![];
    let (mut old, mut new, mut left, mut right) = (0u32, 0u32, 0u32, 0u32);
    for l in text.split('\n') {
        // Inside a hunk the first character decides. A removed line "-- x" looks like a header otherwise.
        if left > 0 || right > 0 {
            let Some(f) = files.last_mut() else { continue };
            let Some(h) = f.hunks.last_mut() else { continue };
            let (kind, text) = (l.chars().next().unwrap_or(' '), l.get(1..).unwrap_or(""));
            let text = text.strip_suffix('\r').unwrap_or(text).to_string();
            match kind {
                '+' => {
                    h.lines.push(Line { kind, old: 0, new, text });
                    (new, right, f.added) = (new + 1, right.saturating_sub(1), f.added + 1);
                }
                '-' => {
                    h.lines.push(Line { kind, old, new: 0, text });
                    (old, left, f.removed) = (old + 1, left.saturating_sub(1), f.removed + 1);
                }
                '\\' => {}
                _ => {
                    h.lines.push(Line { kind: ' ', old, new, text });
                    (old, new, left, right) = (old + 1, new + 1, left.saturating_sub(1), right.saturating_sub(1));
                }
            }
            continue;
        }
        if let Some(rest) = l.strip_prefix("diff --git ") {
            // Only needed for files without a text diff. Both names are the same there, or renames say them again.
            let half = rest.trim_end_matches('\r');
            let path = if half.starts_with('"') { half.split_once("\" ").map(|(_, b)| side(b, "b/")).unwrap_or_default() } else { half.get(half.len() / 2 + 1..).map(|b| side(b, "b/")).unwrap_or_default() };
            files.push(File { path, kind: "changed".into(), ..Default::default() });
            continue;
        }
        let Some(f) = files.last_mut() else { continue };
        if let Some(h) = l.strip_prefix("@@ ") {
            let (nums, around) = h.split_once(" @@").unwrap_or((h, ""));
            let mut p = nums.split(' ');
            let (a, b) = (p.next().unwrap_or(""), p.next().unwrap_or(""));
            (old, new, left, right) = (start(a), start(b), count(a), count(b));
            f.hunks.push(Hunk { around: around.trim().into(), lines: vec![] });
        } else if l.starts_with("new file mode") {
            f.kind = "added".into();
            if l.trim_end().ends_with("755") {
                f.mode = "executable".into();
            }
        } else if l.starts_with("deleted file mode") {
            f.kind = "removed".into();
        } else if l.starts_with("new mode") && l.trim_end().ends_with("755") {
            f.mode = "executable".into();
        } else if let Some(p) = l.strip_prefix("rename from ").or(l.strip_prefix("copy from ")) {
            (f.from, f.kind) = (unquote(p), "renamed".into());
        } else if let Some(p) = l.strip_prefix("rename to ").or(l.strip_prefix("copy to ")) {
            f.path = unquote(p);
        } else if l.starts_with("Binary files ") || l.starts_with("GIT binary patch") {
            f.binary = true;
        } else if let Some(p) = l.strip_prefix("+++ ").filter(|p| !p.starts_with("/dev/null")) {
            f.path = side(p, "b/");
        } else if let Some(p) = l.strip_prefix("--- ").filter(|p| !p.starts_with("/dev/null")) {
            if f.kind == "removed" {
                f.path = side(p, "a/");
            }
        }
    }
    files
}

impl File {
    /// For a reviewer: with the numbers it should cite. Added and kept lines carry the number after the change, removed ones the number before.
    pub fn numbered(&self) -> String {
        let mut out = format!("### {}", self.path);
        match self.kind.as_str() {
            "added" => out.push_str(" (new file)"),
            "removed" => out.push_str(" (removed)"),
            "renamed" => out.push_str(&format!(" (renamed from {})", self.from)),
            _ => {}
        }
        out.push_str(&format!(" +{} -{}{}\n", self.added, self.removed, if self.mode.is_empty() { "" } else { ", now executable" }));
        if self.binary {
            out.push_str("(not text)\n");
        }
        for h in &self.hunks {
            out.push_str(&format!("@@ {}\n", h.around));
            for l in &h.lines {
                let n = if l.kind == '-' { l.old } else { l.new };
                out.push_str(&format!("{n:>5} {} {}\n", l.kind, ghost_core::util::clip(&l.text, 1000)));
            }
        }
        out
    }

    /// Whether GitHub accepts a remark on this line: it has to be visible in the diff, on the side after the change.
    pub fn shows(&self, line: u32) -> bool {
        self.hunks.iter().any(|h| h.lines.iter().any(|l| l.kind != '-' && l.new == line))
    }
    pub fn shows_old(&self, line: u32) -> bool {
        self.hunks.iter().any(|h| h.lines.iter().any(|l| l.kind == '-' && l.old == line))
    }
    /// The text of some lines after the change, if the diff shows all of them in one piece.
    pub fn text_of(&self, from: u32, to: u32) -> Option<String> {
        self.hunks.iter().find_map(|h| {
            let l: Vec<&str> = h.lines.iter().filter(|l| l.kind != '-' && (from..=to).contains(&l.new)).map(|l| l.text.as_str()).collect();
            (from > 0 && l.len() as u32 == to.saturating_sub(from) + 1).then(|| l.join("\n"))
        })
    }
    /// What the change does to the file, without where it stands. The same after a rebase that changed nothing.
    fn deed(&self) -> Vec<(char, &str)> {
        self.hunks.iter().flat_map(|h| &h.lines).filter(|l| l.kind != ' ').map(|l| (l.kind, l.text.as_str())).collect()
    }
    /// The two ends of a remark have to be in the same piece of the diff.
    pub fn shows_range(&self, from: u32, to: u32) -> bool {
        from < to && self.hunks.iter().any(|h| [from, to].iter().all(|n| h.lines.iter().any(|l| l.kind != '-' && l.new == *n)))
    }
    pub fn additions(&self) -> impl Iterator<Item = &Line> {
        self.hunks.iter().flat_map(|h| &h.lines).filter(|l| l.kind == '+')
    }
    pub fn removals(&self) -> impl Iterator<Item = &Line> {
        self.hunks.iter().flat_map(|h| &h.lines).filter(|l| l.kind == '-')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: &str = "diff --git a/src/a.rs b/src/a.rs\nindex 1..2 100644\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -3,4 +3,5 @@ fn main() {\n one\n--- two\n+two\n+++ three\n four\n five\n\\ No newline at end of file\ndiff --git a/old name.txt b/new name.txt\nsimilarity index 90%\nrename from old name.txt\nrename to new name.txt\ndiff --git a/x.png b/x.png\nnew file mode 100755\nindex 0..1\nBinary files /dev/null and b/x.png differ\ndiff --git \"a/\\303\\244.md\" \"b/\\303\\244.md\"\ndeleted file mode 100644\n--- \"a/\\303\\244.md\"\n+++ /dev/null\n@@ -1 +0,0 @@\n-gone\r\n";

    #[test]
    fn reads_all_kinds_of_files() {
        let f = parse(D);
        assert_eq!(f.iter().map(|f| (f.path.as_str(), f.kind.as_str())).collect::<Vec<_>>(), [("src/a.rs", "changed"), ("new name.txt", "renamed"), ("x.png", "added"), ("ä.md", "removed")]);
        // Lines of code that look like headers stay lines of code.
        assert_eq!((f[0].added, f[0].removed, f[0].hunks[0].around.as_str()), (2, 1, "fn main() {"));
        assert_eq!(f[0].hunks[0].lines[1], Line { kind: '-', old: 4, new: 0, text: "-- two".into() });
        assert_eq!(f[0].hunks[0].lines[3], Line { kind: '+', old: 0, new: 5, text: "++ three".into() });
        assert!(f[2].binary && f[2].mode == "executable" && f[1].from == "old name.txt");
        assert_eq!(f[3].hunks[0].lines[0].text, "gone");
    }

    #[test]
    fn knows_where_a_remark_can_go() {
        let f = &parse(D)[0];
        assert!(f.shows(3) && f.shows(5) && f.shows(7) && !f.shows(8) && !f.shows(2));
        assert!(f.shows_range(3, 7) && !f.shows_range(3, 9) && !f.shows_range(5, 5));
        assert!(f.numbered().contains("    4 - -- two\n    4 + two\n"));
    }

    #[test]
    fn finds_what_is_new_since_an_earlier_version() {
        let p = |body: &str| parse(body);
        let a = p("diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -3,2 +3,3 @@\n one\n+two\n three\ndiff --git a/b.rs b/b.rs\n--- a/b.rs\n+++ b/b.rs\n@@ -1,1 +1,2 @@\n x\n+y\ndiff --git a/c.rs b/c.rs\n--- a/c.rs\n+++ b/c.rs\n@@ -1,1 +1,2 @@\n x\n+y\n");
        // The same change further down, another one in b.rs, and c.rs is as it was.
        let b = p("diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -30,2 +30,3 @@\n other\n+two\n three\ndiff --git a/b.rs b/b.rs\n--- a/b.rs\n+++ b/b.rs\n@@ -1,1 +1,2 @@\n x\n+z\n");
        assert_eq!(moved(&a, &b, &[]), (vec!["b.rs".to_string()], vec!["c.rs".to_string()]));
        assert_eq!((a[0].text_of(3, 5).as_deref(), a[0].text_of(4, 4).as_deref(), a[0].text_of(4, 9)), (Some("one\ntwo\nthree"), Some("two"), None));
    }
}
