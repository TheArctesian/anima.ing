<script lang="ts">
  import ThreadSessions from '$lib/devices/phone/ThreadSessions.svelte';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import ThreadState from '../ThreadState.svelte';
  import { threadPlace } from '../../inbox/nodes/place';
  import type { ThreadSummary } from '../api';

  interface Props {
    summary: ThreadSummary;
    machines: ReadonlyMap<string, string>;
    displayProgram: string;
    state: string;
    available: boolean;
  }

  const { summary, machines, displayProgram, state: threadState, available }: Props = $props();
  let inspect = $state(false);
</script>

<details class="context" bind:open={inspect}><summary>
  <span>{displayProgram}</span>
  <ThreadState state={threadState} />
  <CodeIcon name="chevron-down" />
</summary>
  <span>{threadPlace(summary, machines)}{summary.repository ? ` · ${summary.repository}` : ''}</span>
  {#if inspect && available && !summary.onHub && summary.deviceId}
    {#key JSON.stringify([summary.id, summary.deviceId])}
      <ThreadSessions thread={summary.id} device={summary.deviceId} />
    {/key}
  {/if}
</details>

<style>
  .context {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .context summary {
    padding-inline: var(--heading-side) var(--heading-end, var(--heading-side));
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--space-2);
    min-block-size: var(--target-min-touch);
    margin-block-start: calc(-1 * var(--space-5));
    padding-block-start: var(--space-5);
    box-sizing: border-box;
    cursor: pointer;
  }
  .context summary::-webkit-details-marker { display: none; }
  .context[open] summary :global(svg) { transform: rotate(180deg); }
  .context > span { display: block; padding-block-start: var(--space-2); }
</style>
