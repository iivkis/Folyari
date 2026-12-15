<script lang="ts">
  let { label, rows }: { label: string; rows: { key: string; value: string }[] } = $props();
</script>
<table aria-label={label}>
  <colgroup><col class="property"/><col/></colgroup>
  <tbody>
    {#each rows as row (row.key)}
      <tr><th scope="row">{row.key}</th><td>{row.value}</td></tr>
    {/each}
  </tbody>
</table>
<style>
  table { width: 100%; table-layout: fixed; border-collapse: collapse; font-size: 13px; }
  .property { width: 46%; }
  th, td { padding: 6px 10px; border-bottom: 1px solid var(--border-subtle); vertical-align: middle; overflow-wrap: anywhere; }
  th { color: var(--text-secondary); text-align: left; font-weight: 400; background: var(--surface-input); border-right: 1px solid var(--border-subtle); }
  td { color: var(--text-primary); font-family: var(--font-data); text-align: right; font-variant-numeric: tabular-nums; }
  tr:last-child th, tr:last-child td { border-bottom: 0; }
</style>
