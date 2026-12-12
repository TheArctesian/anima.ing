<script lang="ts">
  import type { HistoryCalls } from '../history/api';
  import ApplicationHistory from '../history/ApplicationHistory.svelte';
  import type { SourceCalls } from './api';
  import ApplicationSource from './ApplicationSource.svelte';

  const { history, source, applicationId }: { history: HistoryCalls; source?: SourceCalls; applicationId: string } = $props();
</script>

<div class="evidence">
  {#if source !== undefined}<ApplicationSource calls={source} {applicationId} />{/if}
  <ApplicationHistory calls={history} {applicationId} />
</div>

<style>
  .evidence {
    display: grid;
    gap: var(--space-3);
  }
</style>
