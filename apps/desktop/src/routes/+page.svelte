<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { readFoundation, type FoundationStatus } from '$lib/ipc/foundation';
  import { initializeSession, endSession, closeApp } from '$lib/ipc/session';
  import { smokeLogin } from '$lib/ipc/login-smoke';
  import Button from '$lib/ui/Button.svelte';
  import Field from '$lib/ui/Field.svelte';
  import Panel from '$lib/ui/Panel.svelte';
  import Status from '$lib/ui/Status.svelte';
  import Preview from '$lib/ui/Preview.svelte';
  import Starfield from '$lib/graphics/Starfield.svelte';

  let foundation = $state<FoundationStatus | null>(null);
  let operator = $state('');
  let key = $state('');
  let busy = $state(false);
  let session = $state(false);
  let message = $state('');
  let denied = $state(false);
  let failed = $state(false);
  let fixture = $state(false);
  let active = true;

  async function connect() {
    failed = false;
    try {
      const info = await readFoundation();
      await endSession();
      if (!active) return;
      foundation = info;
      if (info.smokeTest) {
        await tick();
        await smokeLogin(info.version, () => { fixture = true; });
      }
    } catch { if (active) failed = true; }
  }
  onMount(() => { void connect(); return () => { active = false; }; });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy || !foundation || session || failed) return;
    busy = true;
    denied = false;
    message = '';
    try {
      const granted = await initializeSession(operator, key);
      denied = !granted;
      message = granted ? 'Access Granted' : 'Access Denied';
      session = granted;
    } catch { denied = true; message = 'Native session unavailable'; }
    finally {
      key = '';
      busy = false;
      await tick();
      if (denied) document.getElementById('access-key')?.focus();
      else if (session) document.getElementById('end-session')?.focus();
    }
  }
  async function leave() {
    if (busy) return;
    busy = true;
    try {
      await endSession();
      session = false; operator = ''; key = ''; denied = false; message = '';
    } catch { message = 'Unable to end native session'; }
    finally {
      busy = false;
      await tick();
      if (!session) document.getElementById('operator')?.focus();
    }
  }
  function keyboard(event: KeyboardEvent) {
    if (event.key !== 'Escape' || event.repeat || busy || fixture) return;
    event.preventDefault();
    if (session) void leave(); else void closeApp().catch(() => { failed = true; });
  }
</script>

<svelte:head><title>FOLYARI | Operator terminal</title></svelte:head>
<svelte:window onkeydown={keyboard} />
<main>
  <Starfield />
  <header>
    <div class="brand"><span class="mark" aria-hidden="true">F</span><span>FOLYARI</span></div>
    <Status tone={foundation && !failed ? 'success' : failed ? 'error' : 'neutral'}>{failed ? 'Native link unavailable' : foundation ? 'Local link established' : 'Connecting'}</Status>
  </header>
  <div class="center">
    {#if fixture}
      <div class="card"><Preview /></div>
    {:else if session}
      <div class="card" id="atlas-stub">
        <Panel labelledby="atlas-heading">
          <p class="eyebrow">01 / SESSION ACTIVE</p>
          <h1 id="atlas-heading">Stellar Atlas</h1>
          <Status tone="success">Access Granted</Status>
          <p class="description">Local demonstration session established. The spatial pixel renderer will be connected in the next milestone.</p>
          {#if message && message !== 'Access Granted'}<p role="alert">{message}</p>{/if}
          <Button id="end-session" variant="secondary" onclick={leave} disabled={busy}>End session</Button>
        </Panel>
      </div>
    {:else}
      <div class="card">
        <Panel labelledby="login-heading">
          <p class="eyebrow">01 / OPERATOR ACCESS</p>
          <h1 id="login-heading">Initialize session</h1>
          <p class="description">Connect to the local FOLYARI workstation.</p>
          <form id="login-form" onsubmit={submit} autocomplete="off">
            <Field id="operator" label="Operator ID" bind:value={operator} maxlength={64} autocomplete="off" disabled={busy} />
            <Field id="access-key" label="Access Key" type="password" bind:value={key} maxlength={64} autocomplete="off" invalid={denied} disabled={busy} />
            <div class="message" id="login-message" aria-live="polite">
              {#if message}<Status tone={denied ? 'error' : 'success'}>{message}</Status>{/if}
            </div>
            <Button id="login-submit" type="submit" disabled={!foundation || busy || failed}>{busy ? 'Initializing…' : 'Initialize Session'}</Button>
          </form>
          {#if failed}<Button variant="secondary" onclick={connect}>Retry native connection</Button>{/if}
          <p class="fixture-note">Offline technical preview · synthetic credentials</p>
        </Panel>
      </div>
    {/if}
  </div>
  <footer><span>FOLYARI / DEVELOPMENT BUILD</span><span class="version">v{foundation?.version ?? '—'}</span><span>LOCAL ENVIRONMENT</span></footer>
</main>
<style>
  main { position: relative; min-height: 100dvh; isolation: isolate; display: grid; grid-template-rows: auto 1fr auto; overflow: hidden; }
  header, footer, .center { position: relative; z-index: var(--layer-content); }
  header, footer { padding: var(--space-4) var(--space-8); display: flex; justify-content: space-between; align-items: center; gap: var(--space-3); }
  .brand { display: flex; align-items: center; gap: var(--space-3); letter-spacing: .16em; font-weight: 700; }
  .mark { width: 30px; height: 30px; display: grid; place-items: center; border: 1px solid var(--border-subtle); border-radius: 6px; color: var(--accent); letter-spacing: 0; }
  .center { display: grid; place-items: center; padding: var(--space-6); }
  .card { width: min(100%, 440px); }
  .eyebrow { margin: 0 0 var(--space-3); font-family: var(--font-data); font-size: 11px; letter-spacing: .13em; color: var(--accent); }
  h1 { font-size: clamp(25px, 4vw, 32px); line-height: 1.15; font-weight: 600; letter-spacing: -.025em; margin: 0 0 var(--space-3); }
  .description { color: var(--text-secondary); line-height: 1.55; margin: 0 0 var(--space-6); font-size: 14px; }
  form { display: grid; gap: var(--space-4); }
  .message { min-height: 20px; margin-bottom: calc(-1 * var(--space-2)); }
  .fixture-note { font-size: 12px; color: var(--text-muted); margin: var(--space-6) 0 0; }
  footer { font-family: var(--font-data); color: var(--text-muted); font-size: 10px; letter-spacing: .06em; }
  .version { color: var(--text-secondary); }
  @media (max-width: 700px) { header, footer { padding-inline: var(--space-4); } footer { flex-wrap: wrap; } }
</style>
