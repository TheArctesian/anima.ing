<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { useHub } from '$lib/hub/context';
  import { currentMobileHost } from '$lib/metrics/mobile/report';
  import { comparable } from '$lib/hosted/this-computer';
  import type { CardDevice } from '../../api';
  import { currentComputerId } from '../current-computer';
  import { reporter } from './reporter.svelte';

  let { devices }: { devices: readonly CardDevice[] } = $props();
  const hub = useHub();
  let host = $state<string | null>(null);
  let revoked = $state(false);
  let status = $state<HTMLParagraphElement>();
  const current = $derived(currentComputerId(devices, host));
  onMount(() => {
    void currentMobileHost(hub).then((address) => { if (address) host = comparable(address); }).catch(() => undefined);
  });

  function change(): void {
    if (reporter.device) {
      reporter.disable(hub.address.origin);
      revoked = true;
      // With no linked device the checkbox disappears. Keep focus on its feedback.
      if (!current) void tick().then(() => status?.focus());
    } else if (current) {
      revoked = false;
      reporter.enable(hub.address.origin, current);
    }
  }
</script>

{#if current || reporter.device || revoked || reporter.status}
  <div class="sharing">
    {#if current || reporter.device}
      <label>
        <input type="checkbox" checked={reporter.device !== null} onchange={change} aria-describedby="location-status" />
        <span class="tick" aria-hidden="true"><Icon name="carbon:checkmark" size="sm" /></span>
        <span>Share this device’s precise location with the hub including in the background</span>
      </label>
    {/if}
    <p id="location-status" role="status" tabindex="-1" bind:this={status}>
      {reporter.status || (revoked ? 'Saved location sharing preference cleared.' : '')}
    </p>
  </div>
{/if}

<style>
  .sharing {
    margin-block-start: var(--space-3);
    overflow-wrap: anywhere;
  }

  label {
    display: grid;
    grid-template-columns: var(--icon-lg) minmax(0, 1fr);
    gap: var(--space-3);
    align-items: center;
    min-block-size: var(--target-min-touch);
    cursor: pointer;
  }

  input, .tick {
    grid-area: 1 / 1;
    justify-self: center;
  }

  .tick {
    display: none;
    pointer-events: none;
    color: var(--on-accent);
  }

  /* Keep the native control in forced colours and use the paired theme inks elsewhere. */
  @media (forced-colors: none) {
    input:checked {
      appearance: none;
      border-radius: var(--radius-sm);
      background: var(--accent);
    }

    input:checked + .tick {
      display: inline-flex;
    }
  }

  input {
    margin: 0;
    inline-size: var(--icon-lg);
    block-size: var(--icon-lg);
    cursor: inherit;
  }

  input:focus-visible,
  p:focus {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  label + p:not(:empty) {
    margin-block-start: var(--space-1);
    margin-inline-start: calc(var(--icon-lg) + var(--space-3));
  }
</style>
