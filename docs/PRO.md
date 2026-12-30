# PullPatrol Pro

PullPatrol is free with your own key: OpenCode, Anthropic, OpenAI, Google, Ollama, LM Studio or any compatible server. **PullPatrol Pro** is the same app with the AI included: one bill, no keys to juggle, DeepSeek V4.1 Flash 1214 on every plan, and clear usage limits you can see at a glance.

**[See the plans and subscribe →](https://pro.gh0sting.dev/)** — the pricing page of the Pro gateway.

## The four plans

| | **Starter** $20/mo | **Pro** $50/mo · *Most popular* | **Max** $100/mo | **Max X2** $200/mo |
|---|---|---|---|---|
| For | Your own projects | Maintainers with a queue | Busy repositories | Heavy queues and the biggest days |
| **AI included / month · approx.** | **≈ $110+ worth** | **≈ $290+ worth** | **≈ $590+ worth** | **≈ $1,190+ worth** |
| In any 5 hours | 10% of the month | 10% of the month | 10% of the month | 10% of the month |
| In any week (7 days) | 50% of the month | 50% of the month | 50% of the month | 50% of the month |
| Each month (billing period) | 100% | 100% | 100% | 100% |
| Model | DeepSeek V4.1 Flash 1214 | Same | Same | Same |
| Reviews at once | 1 | 2 | 4 | 8 |
| Agents at once | 1 | 2 | 4 | 8 |
| Repositories with auto-review | 3 | 15 | Unlimited | Unlimited |
| Computers | 1 | 2 | 3 | 5 |
| Commercial-use licence | ✓ | ✓ | ✓ | ✓ |

Plans differ **only** in how much AI you get and how much can run at once. Every plan includes **DeepSeek V4.1 Flash 1214**, the same model and the same routing, on every plan. The monthly AI included is worth roughly $110+ on Starter, $290+ on Pro, $590+ on Max and $1,190+ on Max X2 — an approximation based on list prices; how far it goes depends on the size and kind of your tasks. Pro's 2 reviews + 2 agents at once is PullPatrol's normal setting; Starter halves it; Max and Max X2 go up to 8.

A **repository with auto-review** is a repository where PullPatrol reviews new pull requests by itself (Settings → the repository → *Review new pull requests by itself*). Starter covers 3 such repositories, Pro 15, Max and Max X2 have no limit. Past the plan's number, the switch says so and stays off.

## How the allowance works

- Your plan includes a monthly amount of AI, shown as simple percentages — never as a running bill. Settings → Costs (and the AI page) shows the plan card with three bars — **5 hours**, **week** and **month** — and the percentage used of each limit, the way other AI services show usage. Each finished review that ran on Pro ends with `Reviewed … · Included in PullPatrol Pro`. Money in dollars appears only for services you pay for yourself: Costs → **What your own services cost** counts your own API keys and local models, and PullPatrol Pro use is not counted there.
- **Three limits**, all checked on the gateway before a call is sent, not in the app:
  - in any rolling **5 hours**: up to 20% of the weekly allowance (= 10% of the monthly allowance),
  - in any rolling **7 days**: up to 50% of the monthly allowance,
  - in the **billing period**: up to the full monthly allowance.
- **A call can never overshoot.** Before a call is forwarded, the gateway reserves its worst case and caps its output tokens so the call fits what is left of the tightest limit. Near a limit, calls get shorter answers; at the limit the call is refused with a message that says which window is full and when it frees up, and the review or agent shows it.
- **Your plan's parallel limit is respected by the app.** Reviews run three reviewers and a lead, so on a Starter plan the reviewers wait for each other instead of running into the gateway's limit. The "Reviews at the same time" and "Agents at the same time" settings are capped at the plan's number (Settings → Reviews and agents).
- **When AI pauses,** PullPatrol itself keeps working: switch reviews or agents to one of your own services (the free path never changes).
- **Usage does not roll over:** unused allowance is not credited, refunded or moved to the next month.

### A worked example (Starter)

Of your monthly allowance, any 5 hours may use at most **10%** of it (20% of a week's share) and any week at most **50%**. On the 10th the week is **85% used**, the last 5 hours **83% used**, and the month **53% used**. A new call arrives:

| Limit | Used | Left |
|---|---|---|
| 5 hours | 83% | **17%** |
| Week | 85% | 15% |
| Month | 53% | 47% |

The tightest is the 5-hour limit: 17% of it. The gateway reserves the call's worst case and caps its output tokens so the whole call fits in what is left of that limit; the answer comes back shorter than usual. A call that would need more than that (fewer than 256 output tokens fit) is refused before it is sent: the review or agent shows that the 5-hour limit is full and when it frees up — the oldest usage in the window drops out five hours after it was made. A review's three reviewers and its lead each hold their worst case until the gateway settles them on the real bill; on Starter (one request at once) they take turns, on Pro two run together, and Max and Max X2 run the whole review side by side.

## Paying, cancelling, refunds

- Payments and invoices are handled by our payment provider. **Manage subscription** in the plan card opens the billing portal: change plan, update the card, see invoices, cancel.
- **Upgrades** (for example Pro → Max) apply at once: the new allowance applies to the current month and what you already used counts against it.
- **Downgrades** and **cancellation** take effect at the end of the paid period. Cancelling stops the next renewal; the plan stays active until then.
- **All payments are non-refundable**, the same as Claude and other AI providers. Where consumer law gives a withdrawal right (for example in the EU or UK), you ask for the service to start immediately and the right of withdrawal ends once it has begun.
- **Failed payments and chargebacks pause the plan at once** until the matter is settled.

## Connecting

**Signing in (Google or GitHub).** At the top of the plans dialog, **Continue with Google** or **Continue with GitHub** opens the provider's sign-in page in your browser and signs PullPatrol in when you come back — nothing to copy. With an account the plan belongs to it: pick a plan while signed in and the checkout opens directly; when the payment goes through, the plan lands on your account and this computer connects itself. Every computer where you sign in to the same account joins the plan the same way, up to the plan's computers (1, 2, 3 or 5). The dialog shows "Signed in as … · Pro plan · 1 of 2 computers", and the plan card on the AI and Costs pages shows the account's email and **Sign out**. Google and GitHub logins with the same verified email are one account. PullPatrol only receives your name, email and profile picture.

**Paying without an account.** The same dialog works signed out: pick a plan, PullPatrol shows a code and opens the checkout page in your browser with that plan marked and the code already filled in. Pay there, and PullPatrol connects itself as you come back.

**First computer.** Settings → AI → PullPatrol Pro → **Subscribe or sign in** opens the PullPatrol Pro plans inside the app: four cards side by side — Starter, Pro, Max and Max X2 — with the price, what each one includes and what it adds to the plan before it. Pick one: PullPatrol shows a code and opens the checkout page in your browser with that plan marked and the code already filled in. Pay there, and PullPatrol connects itself as you come back.

**Changing plans.** With a plan, the same screen opens from **Upgrade** (on Max X2 the button says **Plans**) in the plan card on the AI or Costs page. Pick the plan you want: the billing portal opens in your browser, where you switch to it. A higher plan applies at once and usage carries over; a lower plan takes effect at the end of the period you already paid for. The card updates as soon as the payment provider confirms, and the plan you are on is marked as the current one.

**Another computer.** On a computer that already has Pro: Settings → Costs (or the AI page) → plan card → **Add a device** gives a code valid for 10 minutes. On the new computer: Settings → AI → PullPatrol Pro → **I use Pro on another device** → type the code. Each plan covers as many computers as its tier allows (1, 2, 3 or 5).

**Lost every computer?** Contact the owner from the email on your payment receipt; your next computer can be linked to the same subscription.

**Disconnecting:** **Manage subscription** is for billing. Signed in with an account, **Sign out** ends the session, frees this computer's place in the plan and stops using the plan here; sign in again to come back. Without an account, choosing the PullPatrol Pro service in the list and pressing **Disconnect** signs this computer out of Pro without cancelling the subscription.

## Teams

Team sharing works as before: reviews shared by a teammate who already paid are used and not paid for again. Each person who reviews or runs agents with Pro AI needs their own plan.

## Privacy

Pro requests pass through the Pro gateway to the model provider. The gateway keeps **usage in dollars**: model, token counts, cost, request id and time. It **never stores or logs your prompts, diffs, answers, issues or tool output**, and the owner's model key never reaches the app. Without Pro, PullPatrol talks only to the AI service you chose and to GitHub; nothing goes through the gateway.

## Licence

Every PullPatrol Pro plan includes a commercial-use licence for the person named on the subscription, on the plan's computers: **Free for personal use. Pro for work.** See the [licence](../LICENSE.md) for the full terms and [commercial use](../COMMERCIAL.md) for everything else.

## Questions

- **Why pay when PullPatrol is free?** The app stays free with your own key. Pro puts the AI on one bill: no key, no top-up, DeepSeek V4.1 Flash 1214 included, with your usage shown as simple percentages.
- **Can I still use OpenCode, OpenAI, Ollama or my own server with Pro?** Yes. Pro is one more service in the list; choose it for everything, for reviews, for agents, or switch back whenever you like.
- **Which models do I get?** DeepSeek V4.1 Flash 1214, on every plan. One model, no tiers of models.
- **What happens when my AI runs out?** AI on Pro pauses until the window resets (the message says when). Upgrade for more, or carry on with your own key.
- **Do you keep my prompts or diffs?** No. Usage is stored in dollars only.
- **How do I cancel?** Settings → Costs → plan card → Manage subscription. Cancelling stops the next renewal; the plan runs to the end of the period.
- **Refunds?** None — same as Claude and other AI providers.
- **Do my teammates need their own plan?** Team sharing works as before; each person reviewing with Pro AI needs a plan. Reviews shared by a teammate who already paid are not billed again.
- **How do I use Pro on several computers?** Add a device (above). Up to the plan's device count.

The gateway is run by the owner and shared with Ghost Pro. Questions about billing or the plans: open an issue or write from the email on your payment receipt.
