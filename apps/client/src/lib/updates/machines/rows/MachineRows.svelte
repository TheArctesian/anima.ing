<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import Row from '$lib/rows/Row.svelte';
  import RowList from '$lib/rows/RowList.svelte';
  import type { Machine, MachineUpdate } from '../api';
  import { machineRows } from './rows';

  interface Props {
    machines: readonly Machine[];
    hold: (deviceId: string, held: boolean) => Promise<HubResult<MachineUpdate>>;
    tryAgain: (deviceId: string) => Promise<HubResult<MachineUpdate>>;
  }

  const { machines, hold, tryAgain }: Props = $props();
  const rows = $derived(machineRows(machines));
  let problem = $state('');
  let working = $state<string | null>(null);

  /** One action at a time; a refusal shows a fixed sentence, never the hub's text. */
  async function run(id: string, action: () => Promise<HubResult<unknown>>, failed: string): Promise<void> {
    if (working !== null) return;
    working = id;
    problem = '';
    const result = await action();
    working = null;
    if (!result.ok) problem = failed;
  }
</script>

{#if rows.length === 0}
  <p class="empty">No machine has a daemon that reports its update.</p>
{:else}
  <RowList label="Machines">
    {#each rows as row (row.id)}
      <Row columns="minmax(0, 1fr) auto">
        <span class="who">
          <strong class="name">{row.name}</strong>
          <span class="sub">{row.version}</span>
          <span class="state">{row.state}</span>
        </span>
        <span class="actions">
          {#if row.canTryAgain}
            <FormButton size="sm" aria-label="Try again {row.name}" aria-disabled={working !== null} onclick={() => run(row.id, () => tryAgain(row.id), `Could not ask ${row.name} to try again.`)}>Try again</FormButton>
          {/if}
          {#if row.holdLabel !== null}
            <FormButton size="sm" tone="ghost" aria-label="{row.holdLabel} {row.name}" aria-disabled={working !== null} onclick={() => run(row.id, () => hold(row.id, !row.held), `Could not change the hold of ${row.name}.`)}>{row.holdLabel}</FormButton>
          {/if}
        </span>
      </Row>
    {/each}
  </RowList>
{/if}
<p class="problem" role="alert">{problem}</p>

<style>
  .who {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-3);
    min-inline-size: 0;
  }

  .name {
    font-weight: var(--weight-medium);
  }

  .sub {
    color: var(--text-tertiary);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }

  /* The state is a word; it is --text so that it reads at 4.5:1 (MAT-005, UI-003). */
  .state {
    flex-basis: 100%;
    font-size: var(--text-sm);
  }

  .actions {
    display: inline-flex;
    gap: var(--space-2);
  }

  .empty {
    margin: 0;
    padding: var(--space-3) var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  /* One line is kept for the message, so its arrival moves nothing below (MOT-007). */
  .problem {
    margin: 0;
    min-block-size: calc(var(--text-sm) * var(--leading-tight));
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid transparent;
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
  }

  .problem:not(:empty) {
    border-inline-start-color: var(--status-down);
  }
</style>
