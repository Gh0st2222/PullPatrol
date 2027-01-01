# Changes

## 0.3.6

- **It learns what you leave out.** When you send a review and take a remark out of it, the lead hears about that the next time, and drops small findings of the same kind. You still see them under the dropped ones, with the reason. Blockers and anything about safety are never learned away. Settings, under the name of the repository, lists what it learned, and one click makes a remark welcome again.
- **Shorter reviews for small changes**, if you want them: at most three files and 80 lines, with no warning sign. The same three reviewers and the lead, with about half of the steps. Off until you switch it on in Settings → Reviews and agents.
- **Agents wait in one step.** An agent that waits for a server, a build or a line in a log does so with one command instead of asking again and again, which saves time and money. A long job no longer ends because of a pause.
- **Agents find what was condensed.** When a long conversation was shortened, the agent can look up the exact words from before instead of finding them out again.
- An edit of several places no longer fails as a whole because one of them changes nothing, and old build output no longer fills the folder of an agent without a word.
- AI services are asked at the same time instead of one after the other, and the models of the last time are there at once. One that doesn't answer no longer holds up the rest.
- Settings and conversations are written so that a power cut can't leave an empty file.
- PullPatrol Pro has its place in the rail, above your account.

## 0.3.5

- **One GitHub login.** The GitHub sign-in PullPatrol uses for repositories and the PullPatrol Pro account are the same login: when GitHub is already signed in, the account links by itself — no browser and no second sign-in. Finishing a GitHub sign-in on the Welcome page links the account at once.
- **Sign in with GitHub without a terminal.** On the first screen, **Sign in with GitHub** shows GitHub's one-time code right in the window and opens GitHub in your browser. The moment you allow it there, PullPatrol stores the login for `gh` and git by itself and the page moves on — no cmd window, and no waiting or retrying.
- **Sign out really signs out.** Sign out ends the Pro session, frees this computer's place in the plan, signs GitHub out too, and returns to the Welcome page — the repositories and reviews of that account leave the window. Signing in to GitHub again brings them back; a different GitHub account starts with nothing of the one before.
- **Your account at the bottom of the rail.** Profile picture (from GitHub or Google), username and e-mail, with a Sign out button; the plan card and the plans sheet show the same picture and name. A line at the top of the window tells about PullPatrol Pro and opens the plans; it stays there until a plan is connected and cannot be closed.
- **DeepSeek V4.1 Flash 1214 only.** PullPatrol Pro serves that one model on every plan, and the plans, docs and pricing page say so plainly.
- The plans sheet no longer flashes the signed-out strip while it loads, and the title bar no longer repeats the GitHub login.
- The "You use … in Ghost" hints in the AI service step come from what Ghost really has connected: OpenCode Go and pay as you go share one key, and pay as you go no longer appears as used when Ghost only uses Go.
- Changing plans says what the billing portal does: it opens in your browser where you pick the new plan; a higher plan applies at once, a lower one takes effect at the end of the period you already paid for.

## 0.3.4

- **PullPatrol Pro.** Four plans — Starter $20, Pro $50, Max $100, Max X2 $200 a month — with the AI included: DeepSeek V4.1 Flash 1214 on every plan, a monthly AI allowance worth roughly $110+ to $1,190+ at list prices (an approximation), no API key to set up, and one bill. Free with your own key stays exactly as it was. See [docs/PRO.md](docs/PRO.md).
- Connect in Settings → AI: **Subscribe or sign in** opens the four plans inside PullPatrol as cards — price, tagline, and what each plan includes and adds to the one before (2.6× the AI usage of Starter, 2 reviews + 2 agents at once, 15 repositories with auto-review, more computers), with the current plan marked. Picking one shows a code and opens checkout with that plan marked. **Upgrade** in the plan card opens the same cards; pick the plan you want and the billing portal opens in your browser to switch — a higher plan applies at once and usage carries over, a lower one takes effect at the end of the period you already paid for. **I use Pro on another device** takes a code from another computer (Settings → Costs → **Add a device**). Limits: 1/2/4/8 reviews and agents at once, 3/15/unlimited/unlimited repositories with auto-review, 1/2/3/5 computers.
- **Continue with Google or GitHub.** At the top of the plans dialog and beside the plan card's actions: sign in and the plan belongs to the account instead of one computer — picking a plan opens the checkout for the account, and every computer where you sign in to the same account joins the plan by itself (up to its computers). **Sign out** signs out of GitHub too, so the repositories and reviews of that account leave the window, and frees this computer's place in the plan.
- The plan card on the AI page and the Costs page shows how much of each limit is used (5 hours, week, month) as a simple bar and percentage — no money, like other AI services — with the renewal date, **Manage subscription** and **Add a device**. Each finished review shows `Included in PullPatrol Pro`. Dollar amounts appear only for your own API keys and local models; the Costs page counts those and never counts Pro turns.
- PullPatrol respects the plan's parallel limit itself, so the three reviewers of a review wait for each other on small plans instead of failing. The reviews and agents settings are capped at the plan's number.
- Limits are enforced on the gateway before every call (up to 20% of the weekly allowance in any 5 hours, 50% in any week, 100% in the month). Payments are non-refundable; cancelling stops the next renewal and the plan runs to the end of the period; unused AI does not roll over; chargebacks pause the plan at once.
- **Licence: Free for personal use. Pro for work.** The new PullPatrol Source Licence 1.0 makes work use depend on any PullPatrol Pro plan (or a written commercial licence). Personal use stays free.

## 0.3.3

- **Run checks.** GitHub holds back the checks of outsiders until somebody with write access starts them, and sometimes it starts none at all. The list says how many pull requests that is, and one button starts them all. You see why each one waits. Those that change the checks themselves are pointed out and not chosen for you, and the same goes for those that have to be closed and opened again. A single one can be started from its page.
- A pull request whose checks have only partly run says so.

## 0.3.2

- **Every list has stages**, with their numbers at the left. Pull requests go from To review and Your decision to Delivered, Not delivered yet, Ready to merge and Held up. Your own ones and drafts have places of their own. Issues and agents are split the same way.
- What waits for a review is split by its checks: pass, none, still being checked, or fail.
- **Being reviewed** and **Review queue** have places of their own, and each row says so too. Other pages show how many are being read and how many wait. Change the order, start one at once, take one out, or pause the queue. It is still there after a restart.
- **Reviews wait for the checks of the project**, so nothing is spent on a change that doesn't build. Those that start by themselves don't start when checks fail. You can switch this off.
- **Teams.** Look after repositories together with others who use PullPatrol: see what they are reviewing, read their reviews, and don't pay twice for the same version. Everything goes through a private repository on your GitHub, without a server. You make a team, invite others or join one in the settings.
- **Hand over** a pull request or an issue to a teammate, with a few words. It moves from your inbox to theirs until they are done with it.
- **A second look reads only what is new**, with everything in mind that was found before, and says how many problems are solved. If only the main branch was taken in, the earlier review still holds and costs nothing. You can also have everything read again.
- **Overlaps.** Pull requests that solve the same issue or change the same files say so, and lead to each other.
- The inbox uses the same names and rules as the lists, and shows everything you can merge, also what others approved.
- A review that failed says so in the list.
- With nothing open, the page shows where something waits for you.
- Darker colours for small text in the light theme. Short messages no longer cover the title of the page.
- Costs show what didn't have to be paid for, thanks to teammates and second looks.
- Fixed: after an agent had seen something secret, each command with a website offered only **Allow once**. **Always allow for this agent** is there too now, and its page no longer says that it runs commands without asking while it still does.

## 0.3.1

- What an agent asks for stands at the bottom of its page and stays in view, wherever you have scrolled to. On any other page a note tells you that an agent waits.
- **Always allow for this agent** is offered for every command, so one answer is enough. What could erase a drive or show a secret to the AI still asks, and **Ask again** takes it back.
- The page of an agent opens at its newest step and follows it. Scroll up to read in peace, and **Newest** brings you back. Answers under **Ask** do the same.
- Comments and events are listed newest first, with the field for your own comment on top.
- Pull requests say **Being checked**, **Checks fail** or **Checks pass**, in the lists, in the inbox, on their page and on agents that opened one. The Overview lists every single check. While checks run, PullPatrol looks every minute.
- PullPatrol looks for its own updates every 5 minutes, also while it is open, and shows a note when there is one. You choose how often in the settings.
- The explanation of signs and colours (`?`) covers agents too, and can be opened from the inbox and the agents.
- Fixed: an agent's pull request couldn't be opened when the project's rules allow no new branch of that name. The branch now goes to your fork.
- Fixed: when an agent's branch was renamed, PullPatrol still pushed it under the old name.
- Fixed: a request for changes could fail with "Reload the pull request" right after the start, or after looking at many others.
- Fixed: "Not on GitHub yet" could show all changes when you switched quickly.
- Fixed: comments that came since the last push weren't ticked when you let an agent continue.
- Fixed: when a pull request or an issue couldn't be opened, there was no way to try again.

## 0.3.0

- Lists are split by whose turn it is: Your turn, Ready to merge, Not reviewed yet, Waiting for others, Drafts. Issues, agents and the inbox have parts too. Each part can be folded and stays that way.
- Each row has a sign, a colour and a sentence that says how it stands, for example "joan pushed 2 new commits after your request". Press `?` to see what the signs and colours mean.
- Drafts have their own part, a dashed sign and a Draft badge.
- The page of a pull request says at the top whether it is open, a draft, merged or closed, what happened last, and offers the next step, such as **See what is new**. Below stand who approved or asked for changes, checks and conflicts.
- Commits stand between the comments of a conversation, so you see what was pushed after which request.
- Findings are sorted by weight, each in its own frame.
- Only the button for the next step is purple.
- Fixed: your own pull requests still said "Changes are asked for" after you had pushed the fix.
- Fixed: approvals and requests for changes didn't show in repositories without rules for branches.
- Fixed: the list and the page gave different times for the same pull request.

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
