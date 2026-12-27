# Building and testing

You need Windows 10 or 11 with:

- [Rust](https://rustup.rs) 1.95 or newer, with the Visual Studio C++ build tools it asks for
- [Node.js](https://nodejs.org) 22 or newer
- [Git](https://git-scm.com/downloads/win) and [GitHub CLI](https://cli.github.com)

```powershell
.\build.ps1
```

builds the interface, the app, the installer and the terminal tool. You find them in `target\release`: `PullPatrol.exe`, `patrol.exe` and `bundle\nsis\PullPatrol_<version>_x64-setup.exe`. The installer isn't signed, so Windows asks before it starts it.

The app is built twice, once for all 64-bit processors and once for those with AVX2 (in `target\avx2`). The installer carries both and keeps the one that suits the processor. It needs no AVX2 itself. With `/NOAVX2` it takes the version for all.

The app finds a new version by its release on GitHub: a tag like `v0.2.0` that isn't a draft or a pre-release, with the installer under the name it was built with.

While you work on it:

```powershell
npm run build --prefix app/ui
cargo run -p patrol-app
```

## Where things are

| Folder | |
|---|---|
| `crates/patrol-core` | GitHub, local clones, warning signs, reviewers, issues, agents' work, media, storage |
| `crates/patrol-cli` | `patrol`, the same reviews in a terminal |
| `crates/ghost-*` | The agent engine, its browser and its hidden screen, from [Ghost](https://github.com/Gh0st2222/ghost-harness) 0.1.7 (commit 9135e1b), with small changes such as a prompt for claimed issues |
| `app/src-tauri` | The window, and the door for pictures and videos |
| `app/ui` | The interface, in Svelte |

PullPatrol keeps its settings, reviews and clones in the folder `.pullpatrol` of your user folder.

## Tests

```powershell
cargo test
npm run check --prefix app/ui
bash tests/all.sh C:/some/empty/folder
```

The last one builds a small Git repository with good, bad and hostile pull requests, and drives the real window and the terminal tool with it. `fake-gh.mjs` stands in for GitHub and `fake-model.mjs` for the AI service, so it costs nothing and posts nothing. The model also checks what it is sent, for example that the rules of the repository are there and that text from strangers is marked as such. Each script leaves pictures of the window in its folder.

`node tests/playground.mjs owner/repo C:/some/empty/folder` fills an empty repository of yours, with Actions switched off, with the same pull requests and issues, for trying things on the real GitHub.

`node tools/licences.mjs` writes `THIRD-PARTY.txt` again after a dependency has changed. With `check` behind it, it only says whether the file is up to date.

These variables help with tests:

| Variable | |
|---|---|
| `PULLPATROL_HOME` | Another folder for everything PullPatrol keeps |
| `PULLPATROL_GH`, `PULLPATROL_GIT` | Another `gh`, and a folder with repositories to clone from instead of GitHub |
| `PULLPATROL_QUIET` | Keeps the window off the screen |
| `PULLPATROL_WATCH` | Seconds between two looks at GitHub |
| `PULLPATROL_TEAM` | Seconds between two looks at the repository of a team |
| `PULLPATROL_FRESH` | Seconds between two looks for a newer version |
| `PULLPATROL_NOTICES` | A file that gets the notifications instead of Windows |
| `GHOST_BASE_URL`, `GHOST_API_KEY` | Another address and key for the AI service |
