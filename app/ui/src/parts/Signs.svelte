<script lang="ts">
  import type { Wire } from '../lib/types';
  import Icon from './Icon.svelte';
  /** Warning signs found by plain code, so they can't be talked away. */
  let { wires, jump }: { wires: Wire[]; jump: (path: string, line: number) => void } = $props();
  const danger = $derived(wires.filter((w) => w.level === 'danger').length);
  const tone = { danger: 'bad', caution: 'mid', info: 'soft' } as const;
  let all = $state(false);
  const few = $derived(all ? wires : wires.slice(0, Math.max(4, danger)));
</script>

{#if wires.length}
  <section class:danger={danger > 0} aria-label="Warning signs">
    <h3><Icon name="warn" />{danger ? 'Look at this before anything else' : wires.some((w) => w.level === 'caution') ? 'Warning signs' : 'Worth knowing'}</h3>
    {#each few as w}
      <div class="sign">
        <i class={tone[w.level]} aria-hidden="true"></i>
        <div><b>{w.title}</b>{#if w.path}<button class="path" onclick={() => jump(w.path, w.line)}>{w.path}{w.line ? `:${w.line}` : ''}</button>{/if}{#if w.explain}<p>{w.explain}</p>{/if}</div>
      </div>
    {/each}
    {#if wires.length > few.length}<button class="link soft" onclick={() => (all = true)}>Show {wires.length - few.length} more</button>{/if}
  </section>
{/if}

<style>
  section { border: 1px solid var(--line-strong); border-radius: 11px; padding: 12px 16px 14px; margin-bottom: 20px; } .danger { border-color: var(--bad); background: var(--bad-wash); }
  h3 { display: flex; align-items: center; gap: 8px; font-size: 1.05em; margin-bottom: 4px; } .danger h3 { color: var(--bad); }
  .sign { display: flex; gap: 11px; padding: 6px 0; } .sign > div { min-width: 0; } b { font-weight: 600; margin-right: 9px; } p { color: var(--soft); }
  i { width: 8px; height: 8px; border-radius: 2px; background: currentColor; flex: none; margin-top: 7px; } i.bad { transform: rotate(45deg); }
</style>
