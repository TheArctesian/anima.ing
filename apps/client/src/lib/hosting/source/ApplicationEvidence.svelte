<script lang="ts">
  import RecordedConfiguration from '../configuration/RecordedConfiguration.svelte';
  import type { ConfigurationCalls } from '../configuration/api';
  import type { HistoryCalls } from '../history/api';
  import ApplicationHistory from '../history/ApplicationHistory.svelte';
  import type { SourceCalls } from './api';
  import ApplicationSource from './ApplicationSource.svelte';
  import AppliedSource from './AppliedSource.svelte';

  const { history, source, configuration, applicationId, deviceId }: {
    history: HistoryCalls; source?: SourceCalls; configuration?: ConfigurationCalls; applicationId: string; deviceId: string;
  } = $props();
</script>

<div class="evidence">
  {#if source !== undefined}<ApplicationSource calls={source} {applicationId} />{/if}
  {#if source?.readApplied !== undefined}
    {#key `${applicationId}:${deviceId}`}
      <AppliedSource read={source.readApplied} {applicationId} {deviceId} />
    {/key}
  {/if}
  {#if configuration !== undefined}
    {#key configuration}
      {#key `${applicationId}:${deviceId}`}
        <RecordedConfiguration calls={configuration} {applicationId} {deviceId} />
      {/key}
    {/key}
  {/if}
  <ApplicationHistory calls={history} {applicationId} />
</div>

<style>
  .evidence {
    display: grid;
    gap: var(--space-3);
  }
</style>
