<script lang="ts">
  import type { Snippet } from 'svelte';
  let { tone = 'neutral', children }: { tone?: 'neutral' | 'success' | 'warning' | 'error'; children: Snippet } = $props();
</script>
<span class:success={tone === 'success'} class:warning={tone === 'warning'} class:error={tone === 'error'} role="status"><span class="dot" aria-hidden="true"></span>{@render children()}</span>
<style>
  span[role="status"] { display: inline-flex; align-items: center; gap: var(--space-2); font-size: 13px; color: var(--text-secondary); }
  span.success { color: var(--success); } span.warning { color: var(--warning); } span.error { color: var(--danger); }
  .dot { width: 6px; height: 6px; border-radius: var(--radius-control); background: currentColor; flex: none; }
</style>
