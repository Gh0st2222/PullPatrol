<script lang="ts">
  /** The name as the brand writes it. */
  let { size = '1em' }: { size?: string } = $props();
</script>

<b data-tauri-drag-region style="font-size: {size}">Pull<i data-tauri-drag-region>Patrol</i></b>

<style>
  b { font-family: var(--head); font-weight: 700; letter-spacing: -0.015em; line-height: 1; } i { font-style: normal; color: var(--brand); }
</style>
