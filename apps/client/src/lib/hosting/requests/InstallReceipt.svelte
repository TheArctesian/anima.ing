<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { InstallObservation } from './api';

  const { id, observe }: {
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
  let revision = $state(0);

  $effect(() => {
    const check = observe;
    const attempt = revision;
    let active = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    observation = null;
    readState = 'reading';
    async function read(): Promise<void> {
      const result = await check();
      if (!active || attempt !== revision) return;
      if (result === null) {
        readState = 'unavailable';
        return;
      }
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
  <h3>Install progress</h3>
  <dl aria-live="polite">
    <dt>Operation ID</dt><dd><code>{id}</code></dd>
    <dt>Queue receipt</dt><dd>Accepted</dd>
    <dt>Apply state</dt><dd>{STATES.get(observation?.state ?? '') ?? (readState === 'reading' ? 'Reading' : 'Unavailable')}</dd>
    <dt>Observed health</dt><dd>{HEALTH.get(observation?.health ?? '') ?? 'Unavailable'}</dd>
    {#if observation?.state === 'failed' || observation?.state === 'stopped'}
      <dt>Next step</dt><dd>Review the application and prepare a new install if needed.</dd>
    {/if}
  </dl>
  {#if readState === 'unavailable'}
    <div class="retry">
      <p role="status">{observation === null ? 'The latest operation status is unavailable.' : 'The latest read failed. Showing the last confirmed state.'}</p>
      <FormButton size="sm" tone="secondary" onclick={() => revision++}>Retry status read</FormButton>
    </div>
  {/if}
</section>

<style>
  .receipt {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-4);
    margin-block-start: var(--space-4);
    background: var(--surface-base);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
  }

  h3, p, dl { margin: 0; }
  h3 { font-size: var(--text-sm); }
  dl {
    display: grid;
    grid-template-columns: minmax(8rem, 1fr) minmax(0, 3fr);
    gap: var(--space-2) var(--space-4);
    font-size: var(--text-sm);
  }
  dt, p { color: var(--text-secondary); }
  dd { margin: 0; overflow-wrap: anywhere; }
  .retry { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }

  @media (max-width: 500px) {
    dl { grid-template-columns: minmax(0, 1fr); }
    dd + dt { margin-block-start: var(--space-1); }
  }
</style>
