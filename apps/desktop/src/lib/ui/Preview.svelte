<script lang="ts">
  import Button from './Button.svelte';
  import Field from './Field.svelte';
  import Panel from './Panel.svelte';
  import Status from './Status.svelte';
  let value = $state('sample');
</script>
<Panel labelledby="kit-heading">
  <h2 id="kit-heading">UI Kit / component fixture</h2>
  <div class="stack" data-kit-fixture>
    <Button>Primary</Button>
    <Button variant="secondary">Secondary</Button>
    <Button disabled>Disabled</Button>
    <Field id="kit-normal" label="Normal field" bind:value />
    <Field id="kit-error" label="Invalid field" invalid hint="Sample validation" />
    <Field id="kit-password" label="Password field" type="password" value="sample" disabled />
    <Status>Neutral</Status>
    <Status tone="success">Success</Status>
    <Status tone="warning">Warning</Status>
    <Status tone="error">Error</Status>
  </div>
</Panel>
<style>h2 { margin:0; padding:12px; background:var(--surface-header); border-bottom:1px solid var(--border-subtle); font-size:16px; } .stack { display:grid; gap:var(--space-2); padding:12px; }</style>
