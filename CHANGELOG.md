# Changes

## 0.2.0

- Updates: PullPatrol tells you when a new version is out, shows what is new, and installs it with one click. The download is compared with what GitHub says about it.
- Two builds in one installer: processors with AVX2 get their own.
- All remarks on lines are ticked at first, also the ones the AI wasn't certain about.
- On your own pull requests, **Copy the problems** copies what a review found, with file, line, reason and suggested code, for any other AI.
- "Say that an AI helped" is off unless you switch it on. It is switched off once for everyone who comes from 0.1.0.
- Fixed: the key of an AI service couldn't be typed in, because a grey area covered the settings.
- Fixed: dialogs covered the title bar, some didn't close with Escape, and marking text in the settings could close them.
- Fixed: the Copy button on pieces of code did nothing.
- Menus, dialogs and lists fit in small windows and with large text. In a narrow window the list and the open item take turns.
- Menus have a search and show the whole price of a model.
- Faster: large changes open at once and are drawn piece by piece, and the list is there sooner after the start.

## 0.1.0

The first version.

- Pull requests: three AI reviewers and a lead, warning signs found by code, plain words about what a change does, and approve, request changes, comment, decline, merge and reopen from one bar.
- Remarks of your own on lines, AI remarks you can reword, and suggested code the author takes over with one click.
- What is new since your last review, and which earlier problems are solved.
- Questions to the AI about a change.
- Issues: whether they are real, clear and fitting, where the cause is, and agents that fix and test them. Agents go on when their pull request gets comments, failed checks or conflicts.
- An inbox over all repositories, a search over everything on GitHub, regular looks at GitHub and Windows notifications.
- Reviews of new pull requests by themselves, off at first.
- Costs with a limit per month, space with a limit and a button to clean up.
