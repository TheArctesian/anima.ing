<script lang="ts">
  import { onMount } from 'svelte';

  interface Props {
    machine: string;
    deviceId: string;
    applicationId: string;
    fromExistingId: boolean;
    pull: boolean;
    keepPrevious: boolean;
    environmentAttached: boolean;
  }

  const { machine, deviceId, applicationId, fromExistingId, pull, keepPrevious, environmentAttached }: Props = $props();
  let heading = $state<HTMLHeadingElement>();
  onMount(() => { heading?.focus(); });
</script>

<section aria-labelledby="compose-deploy-review">
  <h2 id="compose-deploy-review" tabindex="-1" bind:this={heading}>Review deployment</h2>
  <dl>
    <dt>Target machine</dt>
    <dd><strong>{machine}</strong><code>{deviceId}</code></dd>
    <dt>Application</dt>
    <dd>
      <strong>{fromExistingId ? 'Requested application ID' : 'New application'}</strong>
      <code>{applicationId}</code>
    </dd>
    <dt>Images</dt>
    <dd>{pull ? 'Pull images' : 'Reuse recorded image digests'}</dd>
    <dt>Previous version</dt>
    <dd>{fromExistingId ? (keepPrevious ? 'Keep if available' : 'Discard') : 'First deployment'}</dd>
    <dt>Environment file</dt>
    <dd>{environmentAttached ? 'Attached' : 'None'}</dd>
  </dl>
  <p>The target checks the submitted files before applying them.</p>
</section>

<style>
  h2:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  section {
    padding: var(--space-4);
    background: var(--surface-sunken);
    border-radius: var(--radius-md);
    container-type: inline-size;
  }

  h2 {
    margin: 0 0 var(--space-4);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  dl {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    margin: 0;
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  dt {
    padding-block-start: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  dd {
    margin: 0;
    padding-block-end: var(--space-2);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    overflow-wrap: anywhere;
  }

  code {
    display: block;
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
  }

  p {
    margin-block: var(--space-4) 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  @container (min-width: 30rem) {
    dl { grid-template-columns: minmax(8rem, 30%) minmax(0, 1fr); }
    dt, dd {
      padding-block: var(--space-2);
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }
  }
</style>
