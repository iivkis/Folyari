<script lang="ts">
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import type { Snippet } from 'svelte';
  type Props = HTMLButtonAttributes & { variant?: 'primary' | 'secondary'; children: Snippet };
  let { variant = 'primary', type = 'button', children, ...rest }: Props = $props();
</script>
<button {...rest} {type} class:secondary={variant === 'secondary'}>{@render children()}</button>
<style>
  button { display: inline-flex; align-items: center; justify-content: center; gap: var(--space-2); min-height: 46px; padding: 10px var(--space-4); background: var(--accent); color: var(--on-accent); border: 1px solid transparent; border-radius: var(--radius-control); font-weight: 650; cursor: pointer; transition: background var(--transition-fast), transform var(--transition-fast); }
  button:hover:not(:disabled) { background: var(--accent-hover); }
  button:active:not(:disabled) { transform: translateY(1px); }
  .secondary { background: var(--surface-input); color: var(--text-primary); border-color: var(--border-subtle); }
  .secondary:hover:not(:disabled) { background: var(--surface-hover); }
  button:disabled { opacity: .48; cursor: not-allowed; }
</style>
