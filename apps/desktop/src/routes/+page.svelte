<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { readFoundation, confirmSmoke, type FoundationStatus } from '$lib/ipc/foundation';

  let status = $state<FoundationStatus | null>(null);
  let failed = $state(false);
  let receipt = $state<HTMLElement>();
  let active = true;

  async function connect() {
    failed = false;
    try {
      const result = await readFoundation();
      if (!active) return;
      status = result;
      await tick();
      if (result.smokeTest) {
        let rejected = false;
        try { await confirmSmoke('invalid'); } catch { rejected = true; }
        const observed = receipt?.textContent?.trim();
        if (!rejected || observed !== result.version) throw new Error('Native smoke contract failed');
        await confirmSmoke(observed);
      }
    } catch {
      if (active) failed = true;
    }
  }

  onMount(() => {
    void connect();
    return () => { active = false; };
  });
</script>

<svelte:head><title>FOLYARI | Desktop Foundation</title></svelte:head>

<main>
  <section aria-labelledby="heading">
    <p class="eyebrow">FOLYARI / DEVELOPMENT PREVIEW</p>
    <h1 id="heading">Desktop foundation</h1>
    <p class="description">Native Rust core. Local Svelte interface. The next visual engine starts here.</p>
    <dl>
      <div><dt>Native bridge</dt><dd role="status">{failed ? 'Unavailable' : status ? 'Connected' : 'Connecting…'}</dd></div>
      <div><dt>Version</dt><dd bind:this={receipt}>{status?.version ?? '—'}</dd></div>
      <div><dt>Runtime</dt><dd>Offline prototype</dd></div>
    </dl>
    {#if failed}<button onclick={connect}>Retry native connection</button>{/if}
    <p class="note">Login, UI Kit and high-resolution pixel Atlas are subsequent milestones.</p>
  </section>
</main>

<style>
  :global(*) { box-sizing: border-box; }
  :global(body) { margin: 0; color: #e7edf4; background: #0c1119; font-family: system-ui, sans-serif; }
  main { min-height: 100vh; display: grid; place-items: center; padding: 32px; }
  section { width: min(100%, 540px); padding: 36px; border: 1px solid #293648; border-radius: 12px; background: #141d29; }
  .eyebrow { color: #82c8d4; font-size: 11px; font-weight: 650; letter-spacing: .14em; }
  h1 { font-size: clamp(24px, 5vw, 36px); font-weight: 550; margin: 16px 0 8px; }
  .description, .note { color: #aab8c9; line-height: 1.6; }
  dl { margin: 28px 0; }
  dl div { display: flex; justify-content: space-between; gap: 12px; padding: 12px 0; border-top: 1px solid #293648; }
  dt { color: #aab8c9; } dd { margin: 0; font-variant-numeric: tabular-nums; }
  .note { font-size: 13px; }
  button { background: #82c8d4; color: #101923; border: 0; padding: 12px 16px; border-radius: 6px; cursor: pointer; }
  button:focus-visible { outline: 2px solid #fff; outline-offset: 3px; }
</style>
