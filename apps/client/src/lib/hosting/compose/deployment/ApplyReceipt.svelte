<script lang="ts">
  import { onMount } from 'svelte';
  import GoBack from '../GoBack.svelte';
  import { statusMessage, type ApplyStatus, type BackCalls } from '../api';

  interface Props {
    status: ApplyStatus;
    machine: string | undefined;
    back: BackCalls | undefined;
    focusOnOpen: boolean;
    onApplied: (id: string) => void;
  }

  const { status, machine, back, focusOnOpen, onApplied }: Props = $props();
  let heading = $state<HTMLParagraphElement>();
  onMount(() => { if (focusOnOpen) heading?.focus(); });
</script>

<section aria-label="Deployment receipt">
  <h3>Deployment receipt</h3>
  <p role="status" tabindex="-1" bind:this={heading}>{statusMessage(status)}</p>
  {#if machine !== undefined}<strong>{machine}</strong>{/if}
  <p class="identifier">Apply ID <code>{status.id}</code></p>
  <details>
    <summary>Application and device IDs</summary>
    <dl>
      <dt>Application ID</dt><dd><code>{status.applicationId}</code></dd>
      <dt>Device ID</dt><dd><code>{status.deviceId}</code></dd>
    </dl>
  </details>
</section>
{#if back !== undefined && status.state === 'done'}
  {#key status.id}<GoBack calls={back} applicationId={status.applicationId} deviceId={status.deviceId} onRestored={onApplied} />{/key}
{/if}

<style>
  p[role="status"]:focus-visible, summary:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    overflow-wrap: anywhere;
  }

  h3, p { margin: 0; }

  h3, .identifier, details {
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  p[role="status"] {
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  summary { cursor: pointer; }
  code { font-family: var(--font-mono); }

  dl {
    display: grid;
    gap: var(--space-1);
    margin-block: var(--space-2) 0;
  }

  dd { margin: 0; color: var(--text); }
</style>
