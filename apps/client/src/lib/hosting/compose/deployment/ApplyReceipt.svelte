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

<p role="status" tabindex="-1" bind:this={heading}>{statusMessage(status)}</p>
<dl>
  {#if machine !== undefined}<dt>Device</dt><dd>{machine}</dd>{/if}
  <dt>Device ID</dt><dd><code>{status.deviceId}</code></dd>
  <dt>Application ID</dt><dd><code>{status.applicationId}</code></dd>
  <dt>Apply ID</dt><dd><code>{status.id}</code></dd>
</dl>
{#if back !== undefined && status.state === 'done'}
  {#key status.id}<GoBack calls={back} applicationId={status.applicationId} deviceId={status.deviceId} onRestored={onApplied} />{/key}
{/if}

<style>
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
