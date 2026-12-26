<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import ContainerDetailView from './detail/ContainerDetailView.svelte';
  import ContainerLogView from './log/ContainerLogView.svelte';
  import ContainerFollowView from './log/ContainerFollowView.svelte';
  import { LINE_CHOICES, lineTime } from './rows';
  import type { ContainersStore } from './store.svelte';

  /**
   * HOST-001 and HOST-017: the log or the details of the selected container, in one raised pane below the list (R-224).
   * It shows nothing while no container is selected.
   */
  const { store, name }: { store: ContainersStore; name: string } = $props();
  let liveOpen = $state(false);

  const lineOptions = LINE_CHOICES.map((value) => ({ value, label: value }));
  const SHOWN = [
    { value: 'log', label: 'Log' },
    { value: 'detail', label: 'Details' },
  ] as const;

  /** The pane shows the log or the details; the switch reads the other one (R-224). */
  function showOther(next: (typeof SHOWN)[number]['value']): void {
    if (store.selected === null) return;
    void (next === 'log' ? store.select(store.selected) : store.inspect(store.selected));
  }
</script>

{#if store.selected !== null && store.shown === 'log'}
  <section class="below log" aria-label="Log of {name}">
    <header class="bar">
      <div class="log-heading">
        <h3>Log of {name}</h3>
        {#if !liveOpen && store.logReadAt !== null}
          <p class="snapshot">Snapshot · up to {store.lines} lines · received <time datetime={store.logReadAt}>{lineTime(store.logReadAt)}</time></p>
        {/if}
      </div>
      <FormButton size="sm" tone="ghost" icon="carbon:close" label="Close the log" onclick={() => { store.close(); }} />
      <div class="log-actions">
        <Segmented reflow label="What to show of {name}" size="sm" arrowsChoose={false} options={[...SHOWN]} value={store.shown} onchange={showOther} />
        {#if !liveOpen}
          <Segmented reflow paired label="Lines" size="sm" arrowsChoose={false} options={lineOptions} value={store.lines} onchange={(lines) => void store.setLines(lines)} />
          <FormButton size="sm" icon="carbon:renew" busy={store.logStatus === 'loading'} onclick={() => void store.readLog()}>Refresh</FormButton>
        {/if}
      </div>
    </header>
    {#if store.liveFollow !== undefined && /^[a-f0-9]{64}$/.test(store.selected)}
      {#key `${store.liveFollow.deviceId}:${store.selected}`}
        <ContainerFollowView calls={store.liveFollow} container={store.selected} tail={Number(store.lines)} onactive={(active) => { liveOpen = active; }} />
      {/key}
    {/if}
    {#if liveOpen}
      <!-- The snapshot controls and live output are separate modes. -->
    {:else if store.logStatus === 'failed'}
      <ErrorState message={store.logProblem} onRetry={() => void store.readLog()} />
    {:else if store.log !== null}
      {#if store.logStatus === 'loading'}
        <p class="reading" role="status">Refreshing. Showing the previous snapshot.</p>
      {/if}
      <ContainerLogView log={store.log} container={name} />
    {:else}
      <p class="reading" role="status">Reading the log…</p>
    {/if}
  </section>
{:else if store.selected !== null}
  <section class="below detail" aria-label="Details of {name}">
    <header class="bar">
      <h3>Details of {name}</h3>
      <Segmented label="What to show of {name}" size="sm" arrowsChoose={false} options={[...SHOWN]} value={store.shown} onchange={showOther} />
      <FormButton size="sm" icon="carbon:renew" busy={store.detailStatus === 'loading'} onclick={() => void store.readDetail()}>Refresh</FormButton>
      <FormButton size="sm" tone="ghost" icon="carbon:close" label="Close the details" onclick={() => { store.close(); }} />
    </header>
    {#if store.detailStatus === 'failed'}
      <ErrorState message={store.detailProblem} onRetry={() => void store.readDetail()} />
    {:else if store.detail !== null}
      <ContainerDetailView detail={store.detail} readAt={store.detailReadAt} />
    {:else}
      <p class="reading" role="status">Reading the details…</p>
    {/if}
  </section>
{/if}

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .log .bar {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: start;
  }

  .log-actions {
    display: flex;
    grid-column: 1 / -1;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .snapshot {
    margin: var(--space-1) 0 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }

  h3 {
    flex: 1;
    margin: 0;
    overflow: hidden;
    color: var(--text);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .detail .bar {
    flex-wrap: wrap;
  }

  .detail h3 {
    flex: 1 1 12rem;
    overflow: visible;
    overflow-wrap: anywhere;
    white-space: normal;
  }

  /* The pane of the selected container is one raised card under the list, for its log and for its details (R-224). */
  .below {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
    margin-block-start: var(--space-4);
    padding: var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .reading {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .log { overflow-wrap: anywhere; }

  /* The side sheet's two gutters can leave less than six em for the log. */
  @media (max-width: 390px) {
    :global(.surface[role="dialog"]:has([data-hosting-sheet] .below.log)) { max-inline-size: 100%; }
    :global(.body:has(> [data-hosting-sheet] .below.log)) { padding-inline: var(--space-2); }
  }

  @container (max-width: 18rem) {
    .below.log { padding-inline: 0; }
    .log h3 { white-space: normal; }
    .log-actions :global(.paired button) { min-inline-size: max-content; white-space: nowrap; }
  }

  @media (max-width: 767.98px), (pointer: coarse) {
    .log :global(button:not([role])) {
      min-block-size: var(--target-min-touch);
      max-inline-size: 100%;
      block-size: auto;
      white-space: normal;
    }
  }
</style>
