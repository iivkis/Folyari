<script lang="ts">
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import type { Snippet } from 'svelte';
  type Props = HTMLButtonAttributes & { variant?: 'primary' | 'secondary'; children: Snippet };
  let { variant = 'primary', type = 'button', children, ...rest }: Props = $props();
</script>
<button {...rest} {type} class:secondary={variant === 'secondary'}>{@render children()}</button>
<style>
  button { display: inline-flex; align-items: center; justify-content: center; gap: var(--space-2); min-width: 0; min-height: var(--row-height); padding: 6px var(--space-3); background: var(--accent); color: var(--on-accent); border: 1px solid var(--accent-edge); border-radius: var(--radius-control); font-weight: 600; font-size: 13px; line-height: 1.3; overflow-wrap: anywhere; cursor: pointer; transition: background var(--transition-fast); }
  button:hover:not(:disabled) { background: var(--accent-hover); }
  button:active:not(:disabled) { border-color: var(--accent-light); }
  button:focus-visible { outline: 2px solid var(--border-focus); outline-offset: -2px; }
  .secondary { background: var(--surface-input); color: var(--text-primary); border-color: var(--border-subtle); }
  .secondary:hover:not(:disabled) { background: var(--surface-hover); }
  .secondary[aria-pressed="true"] { background: var(--surface-selected); border-color: var(--accent-light); color: var(--accent-light); }
  .secondary[aria-pressed="true"]:hover:not(:disabled) { background: var(--surface-selected); border-color: var(--border-focus); }
  button:disabled { opacity: .48; cursor: not-allowed; }
</style>
