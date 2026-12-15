<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { readFoundation, type FoundationStatus } from '../lib/ipc/foundation';
  import { initializeSession, endSession, closeApp } from '../lib/ipc/session';
  import { smokeLogin } from '../lib/ipc/login-smoke';
  import Button from '../lib/ui/Button.svelte';
  import Field from '../lib/ui/Field.svelte';
  import Panel from '../lib/ui/Panel.svelte';
  import Status from '../lib/ui/Status.svelte';
  import Preview from '../lib/ui/Preview.svelte';
  import Starfield from '../lib/graphics/Starfield.svelte';
  import Atlas from '../lib/graphics/Atlas.svelte';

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
  {#if !session}<Starfield />{/if}
  <header>
    <div class="brand"><span class="mark" aria-hidden="true">F</span><span>FOLYARI</span></div>
    <span class="mode">{session ? "SYSTEM CARTOGRAPHY" : "OPERATOR ACCESS"}</span>
    <Status tone={foundation && !failed ? 'success' : failed ? 'error' : 'neutral'}>{failed ? 'Native link unavailable' : foundation ? 'Local link established' : 'Connecting'}</Status>
  </header>
  <div class="center" class:atlas-layout={session}>
    {#if fixture}
      <div class="card"><Preview /></div>
    {:else if session}
      <Atlas {leave} {busy} />
      {#if message && message !== 'Access Granted'}<p class="session-error" role="alert">{message}</p>{/if}
    {:else}
      <div class="card">
        <Panel labelledby="login-heading">
          <div class="login-title">
            <p class="eyebrow">01 / OPERATOR ACCESS</p>
            <h1 id="login-heading">Initialize session</h1>
            <p class="description">Connect to the local FOLYARI workstation.</p>
          </div>
          <form id="login-form" onsubmit={submit} autocomplete="off">
            <Field id="operator" label="Operator ID" bind:value={operator} maxlength={64} autocomplete="off" disabled={busy} />
            <Field id="access-key" label="Access Key" type="password" bind:value={key} maxlength={64} autocomplete="off" invalid={denied} disabled={busy} />
            <div class="message" id="login-message" aria-live="polite">
              {#if message}<Status tone={denied ? 'error' : 'success'}>{message}</Status>{/if}
            </div>
            <div class="login-action"><Button id="login-submit" type="submit" disabled={!foundation || busy || failed}>{busy ? 'Initializing…' : 'Initialize Session'}</Button></div>
          </form>
          {#if failed}<div class="login-action"><Button variant="secondary" onclick={connect}>Retry native connection</Button></div>{/if}
          <p class="fixture-note">Offline technical preview · synthetic credentials</p>
        </Panel>
      </div>
    {/if}
  </div>
  <footer><span>FOLYARI / DEVELOPMENT BUILD</span><span class="version">v{foundation?.version ?? '—'}</span><span>LOCAL ENVIRONMENT</span></footer>
</main>
<style>
  main { position:relative; min-height:100dvh; isolation:isolate; display:grid; grid-template-rows:auto minmax(0,1fr) auto; }
  header, footer, .center { position:relative; z-index:var(--layer-content); min-width:0; }
  header { display:flex; align-items:center; gap:12px; min-height:40px; background:var(--surface-header); border-bottom:1px solid var(--border-strong); padding-right:12px; }
  .brand { display:flex; align-items:center; gap:10px; align-self:stretch; padding-right:16px; border-right:1px solid var(--border-strong); letter-spacing:.14em; font-weight:700; font-size:14px; }
  .mark { width:40px; align-self:stretch; display:grid; place-items:center; border-right:1px solid var(--border-subtle); color:var(--accent-light); letter-spacing:0; }
  .mode { flex:1; font:12px var(--font-data); color:var(--text-secondary); }
  .center { display:grid; place-items:center; min-width:0; padding:24px; }
  .atlas-layout { position:relative; display:block; min-height:0; padding:0; }
  main:has(.atlas-layout) { height:100dvh; min-height:0; }
  .card { width:min(100%,480px); }
  .login-title { background:var(--surface-header); padding:16px; border-bottom:1px solid var(--border-strong); }
  .eyebrow { margin:0 0 8px; font:11px var(--font-data); letter-spacing:.09em; color:var(--accent); }
  h1 { font-size:24px; line-height:1.25; font-weight:600; margin:0 0 6px; }
  .description { color:var(--text-secondary); line-height:1.5; margin:0; font-size:13px; }
  form { display:grid; min-width:0; }
  .message { display:flex; align-items:center; min-height:36px; padding:6px 12px; border-bottom:1px solid var(--border-subtle); }
  .login-action { display:grid; padding:12px; border-bottom:1px solid var(--border-subtle); }
  .fixture-note { font-size:12px; color:var(--text-muted); margin:0; padding:10px 12px; }
  .session-error { position:absolute; bottom:0; left:0; background:var(--surface-panel); color:var(--danger); padding:8px; border:1px solid var(--danger); }
  footer { display:flex; flex-wrap:wrap; justify-content:space-between; align-items:center; gap:8px; padding:6px 12px; min-height:28px; background:var(--surface-header); border-top:1px solid var(--border-strong); font:11px var(--font-data); color:var(--text-secondary); }
  .version { color:var(--accent); }
  @media(max-width:720px){ main:has(.atlas-layout){height:auto;min-height:100dvh;} .mode{display:none;} header{justify-content:space-between;} .center:not(.atlas-layout){padding:16px;} }
</style>
