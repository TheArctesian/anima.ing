<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { press } from '$lib/motion/roles/press';
  import { failures, failureDetail } from '../api';

  const { names }: { names: ReadonlyMap<string, string> } = $props();
  const hub = useHub();
  let cursor = $state<string | null>(null);
  let selected = $state<string | null>(null);

  async function read(after: string | null) {
    const reply = await hub.request(failures, { after });
    return reply.ok ? reply.value.jobs : null;
  }

  async function inspect(id: string, attempt: number, deviceId: string | null) {
    const reply = await hub.request(failureDetail, { id });
    const job = reply.ok ? reply.value.job?.job : null;
    return job?.id === id && job.state === 'FAILED' && job.attempt === attempt && job.deviceId === deviceId ? job : null;
  }
</script>

{#await read(cursor)}
  <p role="status">Checking failed jobs…</p>
{:then page}
  {#if !page}
    <p role="status">Failed jobs unavailable</p>
  {:else}
    {#each page.nodes as row (row.id)}
      <button type="button" aria-expanded={selected === row.id}
        onclick={() => { selected = selected === row.id ? null : row.id; }} {@attach press()}>
        {row.deviceId === null ? 'Unassigned' : names.get(row.deviceId) ?? row.deviceId} · {row.type}
        <small>{new Date(row.endedAt ?? row.changedAt).toLocaleString()}</small>
      </button>
      {#if selected === row.id}
        {#await inspect(row.id, row.attempt, row.deviceId)}
          <p role="status">Checking this attempt…</p>
        {:then job}
          {#if job}
            <p>{job.repository ?? job.id} · Attempt {job.attempt}</p>
            <p>{job.reason || 'No reason recorded'}</p>
          {:else}
            <p role="status">This failed attempt is no longer available.</p>
          {/if}
        {/await}
      {/if}
    {:else}
      <p>No failed jobs</p>
    {/each}
    {#if page.pageInfo.hasNextPage && page.pageInfo.endCursor && page.pageInfo.endCursor !== cursor}
      <button type="button" onclick={() => { selected = null; cursor = page.pageInfo.endCursor; }} {@attach press()}>Older jobs</button>
    {/if}
    {#if cursor}
      <button type="button" onclick={() => { selected = null; cursor = null; }} {@attach press()}>Latest jobs</button>
    {/if}
  {/if}
{/await}

<style>
  button {
    display: grid;
    inline-size: 100%;
    min-block-size: var(--target-min-touch);
    padding-block: var(--space-2);
    padding-inline: var(--space-3);
    text-align: start;
    font: inherit;
    color: inherit;
    border: 0;
    background: none;
    cursor: pointer;
    overflow-wrap: anywhere;
  }

  small, p {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  p {
    padding-inline: var(--space-3);
  }
</style>
