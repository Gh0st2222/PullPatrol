<script lang="ts">
  import { app } from '../lib/store.svelte';
  let { number, kind }: { number: number; kind: 'pulls' | 'issues' } = $props();
  let text = $state(''), busy = $state(false);
  async function send() {
    if (!text.trim() || busy) return;
    busy = true;
    if ((await app.do('comment', { repo: app.name, number, body: text })) !== undefined) { text = ''; app.after(kind, number); }
    busy = false;
  }
</script>

<div class="say">
  <textarea class="field" rows="3" bind:value={text} placeholder="Write a comment" aria-label="Write a comment" onkeydown={(e) => e.key === 'Enter' && e.ctrlKey && send()}></textarea>
  <button class="btn" disabled={!text.trim() || busy} onclick={send}>{busy ? 'Sending' : 'Send to GitHub'}</button>
</div>

<style>.say { max-width: 82ch; margin-top: 14px; display: grid; gap: 8px; justify-items: start; }</style>
