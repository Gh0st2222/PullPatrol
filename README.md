# PullPatrol

A Windows app that looks after the pull requests and issues of your GitHub repositories. AI reviewers read every change and explain it in plain words, agents fix issues and test the fix, and you decide with one click.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/pictures/review-light.png">
  <img alt="A reviewed pull request. Three lamps say that it doesn't work yet, is safe, and fits with one concern. Below stands what it adds and changes, and at the bottom are the buttons Approve, Request changes, Comment, Decline and Merge." src="docs/pictures/review-dark.png">
</picture>

## Three lamps for every change

Three reviewers look at a pull request without seeing each other's answers, and each lights one lamp:

- **Works:** does it do what it says, also at the edges? Is it tested?
- **Safe:** can it harm your users, your data or your build? Does it break anyone?
- **Fits:** does it follow the rules and the style of this repository?

Dark lamps mean that no AI has looked yet. Rings mean that there are newer commits than the review. A fourth reader, the lead, then checks each finding against the code and drops the wrong ones, so you don't read three times as many false alarms. You can see what was dropped, and why.

The reviewers follow what your repository says in `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md` and similar files. They are read from the branch a change goes into, so a pull request can't rewrite the rules it is judged by.

## Warning signs that can't be talked away

Some signs are found by plain code, before any AI: downloads that run at once, secrets being collected, install scripts, more rights for a workflow, hidden characters, removed tests, or a description that gives orders to an AI reviewer. While a serious one stands, PullPatrol never recommends an approval.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/pictures/danger-light.png">
  <img alt="A pull request called Speed up the build. A red box lists that its description talks to an AI, that it downloads something and runs it at once, and that it takes all environment variables. The AI would decline it." src="docs/pictures/danger-dark.png">
</picture>

## Decide fast

**Approve**, **Request changes**, **Comment**, **Decline** and **Merge** are always at the bottom, and each has a key. The text for the author is already written, with remarks on the right lines. You read it, change it, and send it. Nothing is ever posted without your click.

Select several pull requests, and they are reviewed together.

## Pictures and videos, right there

Pictures and videos from descriptions, comments and changed files play inside the app. Compare a picture before and after side by side or laid over each other, zoom in, and step through a video frame by frame.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/pictures/viewer-light.png">
  <img alt="The viewer shows a picture of a tide clock before and after the change, side by side." src="docs/pictures/viewer-dark.png">
</picture>

## Give issues to agents

For issues the lamps say whether something is **Real**, **Clear** and **Fits** the project. You also see where in the code it happens, how it could be solved, what is missing, and which other issue says the same.

Then give one or several to agents, bugs and feature requests alike. Each works in its own copy of the repository. It shows the problem with a test, fixes it, and runs the project's checks. The three reviewers look at the result, and what they confirm goes back to the agent once. You get the report, the changes, and a list of the commands that really ran. Send it back with a note, open the pull request, or throw it away.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/pictures/agent-light.png">
  <img alt="An agent has fixed the issue Clock shows 24:00 instead of 00:00. The report says what was wrong, what changed and how it was tested. Below stands which commands really ran." src="docs/pictures/agent-dark.png">
</picture>

## Start

You need Windows 10 or 11, [Git](https://git-scm.com/downloads/win), [GitHub CLI](https://cli.github.com), and a key for an AI service, or models on your own computer with Ollama or LM Studio. There is no finished download yet, so [build it](docs/BUILDING.md) first. The first screen helps with the rest.

| Key | |
|---|---|
| `1` `2` `3` | Pull requests, issues, agents |
| `J` `K` | Next and previous |
| `R` | Review a pull request, look into an issue |
| `A` `X` `C` | Approve, request changes, comment |
| `F` | Give an issue to an agent |
| `/` | Find |

There is also `patrol` for the terminal, for example `patrol review owner/repo#12`. It prints the review and posts nothing. It ends with 0 if it would approve and with 3 if not.

## What you should know

- **What the AI service sees.** Changes, the files the reviewers open, descriptions, comments and pictures go to the service you chose. PullPatrol has no server of its own and collects nothing. Names and prices of models come from models.dev, and agents may look things up on the web.
- **Your GitHub account.** PullPatrol works through `gh` and never sees your token.
- **Reviews run nothing.** Reviewers only read. They have no terminal, no network and no way to post.
- **Agents do run code.** To test a fix, an agent runs commands from the repository on your computer, with your rights. That isn't a sandbox. Risky commands ask first, and you can have every command ask.
- **An AI can be wrong.** Three green lamps are advice, not a guarantee.

This is the first version. It has no reviews that start by themselves, it can't change someone else's pull request, and it only knows GitHub and Windows.

## Licence

[PolyForm Noncommercial 1.0.0, plus permission to use it at work](LICENSE.md), the same as [Ghost](https://github.com/Gh0st2222/ghost-harness), whose agent engine it is built on. Free for noncommercial use, for your job and for paid work for clients. [Selling PullPatrol itself](COMMERCIAL.md) needs an agreement. [Contributions](CONTRIBUTING.md) are welcome.
