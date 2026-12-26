<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import InstallOutcome from './InstallOutcome.svelte';
  import type { InstallObservation } from './api';

  const { id, observe, applicationId = null }: {
    applicationId?: string | null;
    id: string;
    observe: () => Promise<InstallObservation | null>;
  } = $props();

  const STATES: ReadonlyMap<string, string> = new Map([
    ['queued', 'Queued'], ['claimed', 'Claimed by the machine'], ['preparing', 'Preparing'],
    ['running', 'Running'], ['finishing', 'Finishing'], ['done', 'Completed'],
    ['failed', 'Failed'], ['stopped', 'Stopped'],
  ]);
  const HEALTH: ReadonlyMap<string, string> = new Map([
    ['healthy', 'Healthy'], ['unhealthy', 'Unhealthy'], ['no_check', 'No health check configured'],
    ['not_waited', 'Health check was not awaited'], ['unknown', 'Unknown'],
  ]);

  const FINAL = new Set(['done', 'failed', 'stopped']);
  let observation = $state<InstallObservation | null>(null);
  let readState = $state<'reading' | 'read' | 'unavailable'>('reading');
  let retry = $state<(() => void) | null>(null);

  $effect(() => {
    const check = observe;
    retry = null;
    let active = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    observation = null;
    readState = 'reading';
    async function read(): Promise<void> {
      const result = await check().catch(() => null);
      if (!active) return;
      if (result === null) {
        readState = 'unavailable';
        retry = () => {
          if (!active || readState !== 'unavailable') return;
          readState = 'reading';
          void read();
        };
        return;
      }
      retry = null;
      observation = result;
      readState = 'read';
      if (!FINAL.has(result.state)) timer = setTimeout(() => void read(), 2000);
    }
    void read();
    return () => {
      active = false;
      clearTimeout(timer);
    };
  });
</script>

<section class="receipt" aria-label="Install progress">
  <header>
    <h3>Install progress</h3>
    <span>Queue receipt · Accepted</span>
  </header>
  <div aria-live="polite">
    <InstallOutcome
      state={STATES.get(observation?.state ?? '') ?? (readState === 'reading' ? 'Reading' : 'Unavailable')}
      health={HEALTH.get(observation?.health ?? '') ?? 'Unavailable'}
    />
    {#if observation?.state === 'failed' || observation?.state === 'stopped'}
      <p>Review the application and prepare a new install if needed.</p>
    {:else if observation?.state === 'done' && observation.health === 'unhealthy'}
      <p>The install completed. Check the unhealthy application before starting another install.</p>
    {/if}
  </div>
  <dl>
    <dt>Operation ID</dt><dd><code>{id}</code></dd>
    {#if applicationId !== null}<dt>Application ID</dt><dd><code>{applicationId}</code></dd>{/if}
  </dl>
  {#if retry}
    <div class="retry">
      <p role="status">{observation === null ? 'The latest operation status is unavailable.' : 'The latest read failed. Showing the last confirmed state.'}</p>
      <FormButton size="sm" tone="secondary" busy={readState === 'reading'} onclick={retry}>Retry status read</FormButton>
    </div>
  {/if}
</section>

<style>
  .receipt {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-4);
    container-type: inline-size;
    min-inline-size: 0;
    background: var(--surface-base);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
  }

  h3, p, dl { margin: 0; }
  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  h3 { font-size: var(--text-md); font-weight: var(--weight-medium); }
  header span, p { color: var(--text-secondary); font-size: var(--text-sm); }
  p { margin-block-start: var(--space-2); }

  dl {
    display: grid;
    border-block-start: var(--border-thin) solid var(--border-subtle);
    padding-block-start: var(--space-3);
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
    font-size: var(--text-sm);
  }
  dt, p { color: var(--text-secondary); }
  dd { margin: 0; overflow-wrap: anywhere; }
  .retry { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }

  @container (max-width: 30rem) {
    dl { grid-template-columns: minmax(0, 1fr); }
    dd + dt { margin-block-start: var(--space-1); }
  }
</style>
