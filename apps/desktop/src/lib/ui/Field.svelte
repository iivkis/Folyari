<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';
  type Props = Omit<HTMLInputAttributes, 'value' | 'type'> & {
    id: string; label: string; value?: string; type?: 'text' | 'password'; invalid?: boolean; hint?: string;
  };
  let { id, label, value = $bindable(''), type = 'text', invalid = false, hint, ...rest }: Props = $props();
</script>
<div class="field">
  <label for={id}>{label}</label>
  <input {...rest} {id} {type} bind:value aria-invalid={invalid} aria-describedby={hint ? id + '-hint' : undefined} />
  {#if hint}<small id={id + '-hint'}>{hint}</small>{/if}
</div>
<style>
  .field { display: grid; gap: var(--space-2); }
  label { color: var(--text-secondary); font-size: 13px; font-weight: 600; }
  input { width: 100%; min-width: 0; height: 46px; padding: 0 var(--space-3); background: var(--surface-input); color: var(--text-primary); border: 1px solid var(--border-subtle); border-radius: var(--radius-control); transition: border-color var(--transition-fast); }
  input:hover:not(:disabled), input:focus { border-color: var(--border-focus); }
  input[aria-invalid="true"] { border-color: var(--danger); }
  input:disabled { opacity: .55; }
  small { color: var(--text-muted); font-size: 12px; }
</style>
