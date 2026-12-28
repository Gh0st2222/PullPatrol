# PullPatrol - plan

A desktop app for looking after the pull requests and issues of GitHub repositories, with AI reviewers and AI agents that do the reading, checking and fixing. You decide, and one click sends the decision.

Everything that does work is Rust. The window is drawn by the WebView2 that ships with Windows, through Tauri, because diffs, rich text, pictures and video need a browser engine to look right. The interface is Svelte 5 and TypeScript. The agent engine comes from [Ghost](https://github.com/Gh0st2222/ghost-harness).

## What was asked, and what it became

| Asked | In the app |
|---|---|
| A part for pull requests, a part for issues | Two lists with the same shape, and a third for the agents' work |
| See at a glance whether the AI reviewed something | Three lamps on every row. Dark means nobody looked, a ring means the review is older than the newest commit |
| Reviews on three axes | Three reviewers that don't see each other's answers: **Works**, **Safe**, **Fits**. A fourth, the lead, checks every finding again before you see it |
| Say in plain words what a pull request adds, changes and removes | The top of the Overview, written for someone who hasn't read the code |
| Clear warning signs | Two kinds. Tripwires are found by code, without AI, so they can't be talked out of anything. Findings come from the reviewers |
| Approve, request changes, comment, decline, fast | Buttons with the text already written. You see and edit it before it goes out |
| Respect the instructions of the repository | Read from the base branch and given to every reviewer and agent. The app shows which files it followed |
| Pictures and videos inside the app | A Media tab, a viewer with zoom, video with frame steps, and before and after for pictures in the diff |
| Claim one or several issues and have an agent fix and test them | Select issues, press Claim. Each gets its own agent, its own copy of the repository and its own branch |
| Feature requests too | Same path, with other instructions: agree with the project's design first, then build it with tests |

## Structure

```
crates/patrol-core    GitHub, local clones, tripwires, reviewers, triage, claimed work, media, storage
crates/patrol-cli     the same reviews in a terminal, also used for tests
crates/ghost-core     agent engine, model services and formats, tools, permissions   (from Ghost)
crates/ghost-browser  the agent's private browser                                    (from Ghost)
crates/ghost-screen   the agent's hidden screen                                      (from Ghost)
app/src-tauri         desktop shell
app/ui                interface
```

GitHub goes through its own `gh`. The sign-in, the rights and the limits there are already right, and PullPatrol never holds a token.

## A review, step by step

1. **Fetch.** The repository is cloned once into PullPatrol's folder, and the pull request is fetched as a commit. Nothing is checked out and nothing from it is run.
2. **Tripwires.** Plain code looks for keys, invisible characters, changed workflows, install scripts, downloads that run at once, programs, removed tests and text that talks to an AI.
3. **Three reviewers.** Each gets the same material and one question.
   - *Works:* does it do what it says, also at the edges? Is it tested?
   - *Safe:* can it harm users, data or the project's supply chain? Does it break anyone?
   - *Fits:* does it follow the rules and the style of this repository, and is it the right size?
4. **The lead** reads the code behind every finding and keeps, corrects or drops it. Then it writes the plain summary, a recommendation and a draft for the author.
5. **The recommendation passes through rules in code.** The lead can't recommend an approval while a blocker stands, a reviewer didn't finish, part of the change wasn't read, or a serious tripwire is open.
6. **You decide.** Nothing is ever posted by itself.

Issues get one reader instead of three, because there is no change to attack yet. It answers three questions, so the lamps mean the same thing there: is it **Real**, is it **Clear**, does it **Fit**?

## A claimed issue, step by step

1. A copy of the repository is made on a new branch. If you want, the issue is assigned to you on GitHub.
2. The agent reads the project's instructions, reproduces the problem with a failing test where that is possible, fixes the cause, and runs the project's checks.
3. PullPatrol commits the result. The same three reviewers and the lead look at it. If they confirm a blocker, the agent gets one round to fix it.
4. You see the summary, the diff, the commands that really ran with their results, and the review. Send it back with a note, open the pull request, or throw it away.

## Second look at this plan

Problems found on rereading, and what changed:

1. *A pull request could rewrite the rules it is reviewed by.* Instructions are read from the base branch, never from the pull request, and changing them trips a wire.
2. *Descriptions, comments and code are written by strangers and can carry instructions for an AI.* Reviewers get tools that only read Git objects. They have no shell, no network and no way to post, so the worst a hidden instruction can do is spoil an opinion. Tripwires don't read opinions at all.
3. *Three reviewers find three times as many false alarms.* That is what the lead is for. Dropped findings stay visible in a fold, with the reason.
4. *An approval can outlive what was approved.* A review belongs to one commit. When new ones arrive, the lamps turn into rings, and approving or merging is refused until you have seen that.
5. *"Reviewed" can hide that half of a large change was never read.* The app counts which files were really shown to a reviewer and says so.
6. *Four runs for each review cost money.* All of them begin with exactly the same text, and the second and third start once the first has begun to answer, so most services charge the cached price for it.
7. *Loading a picture tells its server that someone looked.* Only GitHub's own hosts are asked, and GitHub already passes foreign pictures through its own proxy. The page itself can't load anything from the web.
8. *GitHub doesn't let you approve your own pull request.* The app knows and says so, instead of showing an error after the click.
9. *An agent's "all tests pass" is a claim.* The list of commands and results comes from the log, not from its words.
10. *Claiming is visible to others.* The dialog says exactly what will be changed on GitHub, before the click.
11. *You may not have the right to push, or the project's rules allow no new branch of that name.* Then the branch goes to your fork.
12. *An agent that fixes an issue has to run code from the repository.* That isn't a sandbox, and the app says so. Risky commands ask first.

Before the first release came a third look, at living with it for months:

13. *What someone typed was gone after Escape.* Unsent texts are kept until they are sent, also over a restart.
14. *Copies pile up.* An agent's copy goes when its pull request is merged or closed, unless it holds something that was never pushed. Clones come without old file versions, and the ones unused for longest go above a limit.
15. *A second review started from zero.* It now says what is new and which earlier problems are solved. An earlier blocker that is still open holds back an approval like a new one.
16. *An agent stopped where the discussion begins.* It goes on with the comments the user picks, failed checks and conflicts. Comments are untrusted text, so they can point out mistakes but not give permission.
17. *Nobody presses reload.* GitHub is asked every few minutes, with one request for four repositories. Open lists change in place, and an open dialog is left alone.
18. *Reviews that start by themselves spend money unseen.* They are off at first, count only pull requests opened after switching them on, start three at a time, and stop at the monthly limit.

And from using it every day:

19. *A question at the top of a long page is a question nobody sees.* What an agent asks for stands above the bar at the bottom, always in view, and a note says so on every other page.
20. *Ten times the same yes is no longer a decision.* One agent can be trusted with all its commands. The two things that can't be undone, a lost drive and a secret that got out, still ask.
21. *A log is read from its end.* Agents and answers open at the newest line and follow it, until somebody scrolls up to read.

And from looking after a repository with somebody else:

22. *"Your turn" held too much.* A list is opened with a question: what is to review, was it delivered, what can be merged. Each has a stage of its own with its number at the left, and the numbers and the lists come from the same place, so they can't disagree. What an AI is reading stays in its stage and is shown once more under Being reviewed, because "was it delivered?" must not get another answer while somebody acts on it.
23. *Two people paid for the same review.* A team shares reviews, what is being read, and notes through a private repository, because every user has GitHub already and nobody has to run a server. Before a review starts, it is reserved with a file that can be created only once. A teammate who is gone blocks nobody: a reservation runs out, and one can always review anyway.
24. *What teammates share is written by others.* It is read as text, with a limit for its size, and can't trigger anything.
25. *A second look cost as much as the first.* The reviewers get the difference to the version they know, their findings from then, and the tools to read the rest. If nearly everything was written anew, they start over. If the change is the same, nothing is read.
26. *Reviews of changes that don't build are wasted.* The queue waits for the checks.
27. *A missing check looks like nothing at all.* GitHub waits for a yes that nobody is asked for. The list counts what is held back, and one click starts it. A change of the workflows needs a second look first, because it decides what runs.

Left out so that nothing is half done: other platforms than Windows, GitLab, and an agent that pushes to someone else's pull request.

## Design

**Idea: the signal box.** Someone looks after many tracks and has to see the state of each without reading. So each colour has one meaning everywhere: green is good or ready, red has to be fixed, amber waits or is a concern, blue is new since you looked, and purple, the colour of the brand, is what you decide and the next step. What nobody has touched is plain, and drafts are grey with a dashed frame. A colour never carries a meaning alone: each state has a sign and a sentence, a passed lamp has a tick, a concern a bar, a failure a cross. The signs are drawn and not emojis, because emojis bring their own colours, which would work against these.

Lists are split into stages, in the order in which something goes through them. `lib/state.ts` decides where something belongs, `lib/board.svelte.ts` counts and sorts it for the lists and the numbers, and `watch.rs` does the same for the inbox.

**Brand:** electric purple `#9D17FF`, white, obsidian `#0D0E12` and slate `#1E2028`. Names and headings are in Outfit, code in JetBrains Mono, longer text in Hanken Grotesk. The pictures are in `docs/brand`: the logo, the badge for icons, and the logo with the name. The app has smaller copies of them.

- Three columns: where you are, the list, and the one you're looking at. The decision bar stays at the bottom of the third, always in the same place.
- Text for people first, code second. File names and lines are links into the diff.
- Every action has a key: `R` review, `A` approve, `X` request changes, `C` comment, `J` and `K` to move.

## Distribution

One installer for Windows, for the current user only, from the GitHub releases of the repository. It needs `git` and `gh`, and the first screen helps with both. The app looks for a newer release, and downloads, checks and starts its installer after a click.

## Order of work

Each step ends with a check.

1. Core: parsing, tripwires, rules and the read-only tools, with unit tests.
2. Reviewers, triage and claimed work against a scripted model and a stand-in for GitHub.
3. The real window, driven by a script, looked at in both themes and at small and large sizes.
4. The real GitHub, with a private repository made for this.
5. Release build and installer.
