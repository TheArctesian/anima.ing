<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { HubError } from '$lib/hub/hub';
  import type { CloudApi, Ordered } from '../api';
  import { isPending, stateOf } from '../offer';

  interface Props {
    api: Pick<CloudApi, 'ordered' | 'retry'>;
    order: string;
    ondone: () => void;
    pollMs: number;
  }

  const { api, order, ondone, pollMs }: Props = $props();
  let shown = $state.raw<Ordered | null>(null);
  let problem = $state<HubError | null>(null);
  let busy = $state(false);
  const lines = $derived(shown?.lines ?? []);
  const refused = $derived(lines.filter((line) => line.state === 'REFUSED').length);
  const waiting = $derived(lines.some((line) => line.state === 'WAITING'));
  const moving = $derived(shown === null || lines.some((line) => line.state === 'WAITING' || (line.server != null && isPending(line.server))));

  function words(line: Ordered['lines'][number]): string {
    if (line.state === 'WAITING') return 'Waits for its turn';
    if (line.state === 'REFUSED') return `Not made: ${line.fault ?? 'the provider refused it.'}`;
    return line.server == null ? 'Deleted' : stateOf(line.server);
  }

  async function read(): Promise<void> {
    const answer = await api.ordered(order);
    if (answer.ok) shown = answer.value;
    problem = answer.ok ? null : answer.error;
  }

  async function again(): Promise<void> {
    if (busy) return;
    busy = true;
    const answer = await api.retry(order);
    if (answer.ok) await read();
    else problem = answer.error;
    busy = false;
  }

  $effect(() => { void read(); });
  $effect(() => {
    if (!moving) return undefined;
    const timer = setInterval(() => void read(), pollMs);
    return () => { clearInterval(timer); };
  });
</script>

<div class="progress">
  {#if shown === null && problem === null}<p role="status">Reading the order…</p>{/if}
  <ul aria-label="Servers of this order">
    {#each lines as line (line.name)}
      <li><span class="mark" class:fault={line.state === 'REFUSED'}><Icon name={line.state === 'REFUSED' ? 'carbon:warning' : line.state === 'WAITING' ? 'carbon:time' : 'carbon:bare-metal-server'} size="md" /></span><b>{line.name}</b><p class:fault={line.state === 'REFUSED'}>{words(line)}</p></li>
    {/each}
  </ul>
  {#if refused > 0 && !waiting}
    <p>{refused} of {lines.length} servers were not made and cost nothing. “Try again” orders only those, at the price that you confirmed.</p>
  {/if}
  {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
  <div class="actions">
    <FormButton icon={moving ? 'carbon:arrow-right' : 'carbon:checkmark'} onclick={ondone}>{moving ? 'Continue in the background' : 'Done'}</FormButton>
    {#if refused > 0 && !waiting}<FormButton icon="carbon:renew" tone="primary" {busy} onclick={() => void again()}>Try again</FormButton>{/if}
  </div>
</div>

<style>
  .progress,
  ul {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    column-gap: var(--space-3);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .mark {
    grid-row: 1 / 3;
    align-self: center;
    color: var(--accent);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .fault,
  [role='alert'] {
    color: var(--status-down);
  }
</style>
