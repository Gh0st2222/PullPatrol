<script lang="ts">
  import { app } from '../lib/store.svelte';
  import { checking, signs, type Tone } from '../lib/state';
  import Icon from './Icon.svelte';
  import Lamps from './Lamps.svelte';
  import Sign from './Sign.svelte';
  /** What the colours and signs mean. */
  let { kind = 'pulls' }: { kind?: 'pulls' | 'issues' | 'agents' } = $props();
  const rows = $derived<[Tone, string, string, string][]>(kind === 'agents' ? [
    ['act', signs.question[1], 'Purple with a question mark: it waits for your answer', 'A question, or a command it wants to run'],
    ['act', signs.ready[1], 'Purple: its work is ready', 'You look at it and decide what happens with it'],
    ['bad', signs.failed[1], 'Red: something has to be done', 'It could not go on, or its pull request has a problem'],
    ['good', signs.merge[1], 'Green: approved', 'Its pull request can be merged'],
    ['wait', signs.taken[1], 'Amber: its pull request waits for somebody else', 'Nothing for you to do'],
    ['calm', signs.agent[1], 'Grey with a moving ring: at work', 'Nothing for you to do'],
  ] : [
    ['news', signs.back[1], 'Blue: something new came in', kind === 'pulls' ? 'Commits after your request or your review, or an answer to you' : 'Somebody wrote after you'],
    ['act', signs.decide[1], 'Purple: you decide', kind === 'pulls' ? 'Your review is asked for, or the AI is done' : 'Ask, answer or close'],
    ['bad', signs.fix[1], 'Red: has to be fixed', kind === 'pulls' ? 'Changes asked of you, failed checks, conflicts, problems the AI found' : 'An agent could not go on'],
    kind === 'pulls' ? ['good', signs.merge[1], 'Green: ready to merge', 'Nothing stands against it'] : ['good', signs.work[1], 'Green: ready to be worked on', 'Clear enough for you or an agent to start'],
    ['wait', signs.waiting[1], 'Amber: waits for somebody else', kind === 'pulls' ? 'You asked for changes, or a review is missing' : 'The author or a pull request has it'],
    ['calm', signs.reading[1], 'Grey with a moving ring: an AI reads it', 'Yours, or the one of a teammate'],
    ['new', kind === 'pulls' ? signs.new[1] : signs.issue[1], 'Plain: untouched', 'Nobody has looked at it yet'],
    ...(kind === 'pulls' ? [['calm', signs.draft[1], 'Grey with a dashed frame: a draft', 'The author is still working on it'] as [Tone, string, string, string]] : []),
  ]);
  const lamps = $derived(kind === 'pulls' ? ['works', 'safe', 'fits'] : ['real', 'clear', 'fits']);
</script>

<ul class="legend">
  {#each rows as [tone, icon, name, about]}<li><Sign {tone} {icon} busy={name.includes('ring')} /><span><b>{name}</b><small>{about}</small></span></li>{/each}
  <li><span class="three"><Lamps items={[{ id: lamps[0], grade: 'pass' }, { id: lamps[1], grade: 'concerns' }, { id: lamps[2], grade: 'fail' }]} look="fresh" /></span><span><b>Three lamps: what the AI found</b><small>{kind === 'pulls' ? 'Does it work, is it safe, does it fit. Rings: older than the newest commit' : 'Is it real, is it clear, does it fit. Dark: no AI has read it'}</small></span></li>
  {#if kind !== 'issues'}<li><span class="three">{#each Object.values(checking) as [tone, icon]}<i class="tone-{tone}"><Icon name={icon} size={14} /></i>{/each}</span><span><b>Being checked, checks fail, checks pass</b><small>What the project's own tests on GitHub say about the newest commit</small></span></li>{/if}
</ul>
{#if app.sheet !== 'legend'}<p class="faint keys"><kbd>J</kbd> <kbd>K</kbd> next and previous <kbd>?</kbd> this list</p>{/if}

<style>
  .legend { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; text-align: left; } li { display: grid; grid-template-columns: 58px minmax(0, 1fr); align-items: center; } li > :global(.sign) { justify-self: center; } i { color: var(--t); display: grid; } .three { justify-self: center; display: flex; }
  b { display: block; font-weight: 600; color: var(--text); margin: 0; } small { color: var(--soft); font-size: 0.93em; line-height: 1.4; display: block; } .keys { margin-top: 20px; } .keys kbd + kbd { margin-right: 4px; } .keys kbd:last-of-type { margin: 0 4px 0 14px; }
</style>
