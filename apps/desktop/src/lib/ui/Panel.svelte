<script lang="ts">
  import type { Snippet } from 'svelte';
  let { children, labelledby }: { children: Snippet; labelledby: string } = $props();
</script>
<section aria-labelledby={labelledby}>{@render children()}</section>
<style>
  section { width: 100%; padding: clamp(24px, 4vw, 40px); border: 1px solid var(--border-subtle); border-radius: var(--radius-panel); background: var(--surface-panel); box-shadow: var(--shadow-panel); }
</style>
