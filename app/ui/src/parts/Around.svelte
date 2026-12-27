<script lang="ts">
  import { waiting } from '../lib/board.svelte';
  import { app } from '../lib/store.svelte';
  import type { Pull } from '../lib/types';
  import type { Standing, Tone } from '../lib/state';
  import { ago } from '../lib/words';
  import Stand from './Stand.svelte';
  /** What others are doing with it, and whether it waits for a reviewer. Below the title, so that nobody does the same thing twice. */
  let { kind, number, p }: { kind: 'pull' | 'issue'; number: number; p?: Pull } = $props();
  const say = (tone: Tone, icon: string, text: string, more = ''): Standing => ({ id: '', group: '', part: '', tone, icon, text, more });
  const note = $derived(app.handed(kind, number));
  const given = $derived(app.given(kind, number));
  const at = $derived(app.waits(kind, number)), q = $derived(app.queue.items[at]);
  const reader = $derived(p ? app.reader(p) : app.mates('issue', number).find((m) => m.b.stage === 'run')?.name);
  const later = $derived(app.mates(kind === 'pull' ? 'review' : 'issue', number).find((m) => m.b.stage === 'queue')?.name);
  const agent = $derived(kind === 'issue' ? app.mates('agent', number)[0] : undefined);
  /** The user's own AI at work is shown further down, with all it does. */
  const own = $derived(kind === 'pull' ? app.reviews[number]?.state === 'running' : app.triages[number]?.state === 'running');
  const more = $derived(!q ? '' : q.hold === 'checks' ? 'It starts when they pass.' : q.hold === 'team' ? 'If that covers this version, yours isn’t needed.' : app.queue.paused ? '' : 'It starts when a reviewer is free.');
</script>

{#if note}<Stand s={say('act', 'person', `${note.from} handed this to you`, `${note.text ? `“${note.text}” ` : ''}${ago(note.at)}`)}><button class="btn small" title="Takes it off your inbox" onclick={() => app.do('put_down', { id: note.id })}>Done with it</button></Stand>{/if}
{#if given}<Stand s={say('wait', 'person', `You handed this to ${given.to} ${ago(given.at)}`, given.text ? `“${given.text}”` : 'It comes back to your inbox when they are done with it.')}><button class="btn small" title="Takes it out of their inbox, and it is yours again" onclick={() => app.do('put_down', { id: given.id })}>Take it back</button></Stand>{/if}
{#if q && !own}<Stand s={say(q.hold === 'failed' ? 'bad' : q.hold ? 'wait' : 'calm', 'clock', waiting(q, at, p), more)}>
  {#if app.queue.paused && !q.hold}<button class="btn small" onclick={() => app.do('queue_pause', { on: false })}>Go on with the queue</button>{/if}
  <button class="btn small" onclick={() => app.do('queue_now', { id: q.id })}>{q.hold === 'failed' || q.hold === 'team' ? 'Review anyway' : 'Start now'}</button><button class="btn small quiet" onclick={() => app.do('queue_drop', { id: q.id })}>Take it out</button></Stand>
{:else if reader && !own}<Stand s={say('calm', 'eye', `The AI of ${reader} is reading this right now`, kind === 'pull' ? 'You get to see the review here as soon as it is done, so you don’t need one of your own.' : '')}>{#if kind === 'pull'}<button class="btn small" onclick={() => app.review([number], { own: true, now: true })}>Review anyway</button>{/if}</Stand>
{:else if later && !own}<Stand s={say('calm', 'clock', `It waits in the queue of ${later} too`)} />{/if}
{#if agent}<Stand s={say('calm', 'person', `An agent of ${agent.name} works on this`, `Since ${ago(agent.b.since)}${agent.b.pull ? `, as pull request #${agent.b.pull}` : ''}.`)} />{/if}
