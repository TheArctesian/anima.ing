<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import RecordedConfiguration from '../configuration/RecordedConfiguration.svelte';
  import type { ConfigurationCalls } from '../configuration/api';
  import type { HistoryCalls } from '../history/api';
  import ApplicationHistory from '../history/ApplicationHistory.svelte';
  import type { SourceCalls } from './api';
  import ApplicationSource from './ApplicationSource.svelte';

  const { history, source, configuration, applicationId, deviceId }: {
    history: HistoryCalls; source?: SourceCalls; configuration?: ConfigurationCalls; applicationId: string; deviceId: string;
  } = $props();
</script>

<div class="evidence">
  {#if source !== undefined}
    <div class="part">
      <Icon name="carbon:branch" />
      <div><ApplicationSource calls={source} {applicationId} {deviceId} /></div>
    </div>
  {/if}
  {#if configuration !== undefined}
    {#key configuration}
      {#key `${applicationId}:${deviceId}`}
        <div class="part">
          <Icon name="carbon:settings-adjust" />
          <RecordedConfiguration calls={configuration} {applicationId} {deviceId} />
        </div>
      {/key}
    {/key}
  {/if}
  <div class="part">
    <Icon name="carbon:time" />
    <ApplicationHistory calls={history} {applicationId} />
  </div>
</div>

<style>
  .evidence { display: grid; container-type: inline-size; }
  .part {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: start;
    gap: var(--space-3);
    padding-block: var(--space-4);
    text-align: start;
  }
  .part + .part { border-block-start: var(--border-thin) solid var(--border-subtle); }
  .part > :global(svg) { margin-block-start: var(--space-1); color: var(--accent); }
  .part > div { display: grid; gap: var(--space-3); }
  @container (max-width: 24rem) {
    .part { grid-template-columns: minmax(0, 1fr); }
    .part > :global(svg) { display: none; }
  }
</style>
