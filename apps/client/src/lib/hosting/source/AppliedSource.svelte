<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { AppliedRepositorySource, ReadApplied } from './api';

  let { read, applicationId, deviceId }: { read: ReadApplied; applicationId: string; deviceId: string } = $props();
  let panel: HTMLElement;
  let revision = 0;
  let refresh = $state(0);
  let loading = $state(true);
  let failed = $state(false);
  let proof = $state.raw<AppliedRepositorySource | null>(null);

  async function observe(app: string, device: string, from: ReadApplied, request: number): Promise<void> {
    loading = true;
    failed = false;
    proof = null;
    const result = await from(app, device);
    if (revision !== request || applicationId !== app || deviceId !== device) return;
    loading = false;
    failed = !result.ok;
    if (result.ok) proof = result.value;
  }

  $effect(() => {
    void refresh;
    void observe(applicationId, deviceId, read, ++revision);
    return () => { revision += 1; };
  });
</script>

<section bind:this={panel} tabindex="-1" class:verified={proof !== null} aria-label="Applied repository evidence">
  <dl>
    <div>
      <dt>Applied repository commit</dt>
      <dd>
        {#if loading}<span role="status">Reading…</span>
        {:else if failed}<span role="status">The Hub could not read the applied commit.</span>
        {:else if proof === null}Unavailable
        {:else}<code>{proof.commit}</code>{/if}
      </dd>
    </div>
    {#if proof !== null}
      <div><dt>Settled at</dt><dd><time datetime={proof.settledAt}>{new Date(proof.settledAt).toLocaleString()}</time></dd></div>
    {/if}
  </dl>
  {#if failed}
    <FormButton reflow size="sm" aria-label="Retry reading applied commit"
      onclick={() => { panel.focus({ preventScroll: true }); refresh += 1; }}>Retry</FormButton>
  {/if}
</section>

<style>
  section {
    background: var(--surface-sunken);
    padding: var(--space-3);
    border-radius: var(--radius-sm);
    overflow-wrap: anywhere;
  }

  section:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .verified {
    border-inline-start: var(--border-focus) solid var(--accent);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
    gap: var(--space-2) var(--space-4);
  }

  dl, dd { margin: 0; }

  dt {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  code {
    font-size: var(--text-sm);
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
</style>
