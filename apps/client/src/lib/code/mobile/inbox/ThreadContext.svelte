<script lang="ts">
  import type { Snippet } from 'svelte';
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
    /** What the person can do with the thread, under its place. */
    children?: Snippet | undefined;
  }

  const { summary, machines, displayProgram, state: threadState, available, children }: Props = $props();
  let inspect = $state(false);
</script>

<details class="context" bind:open={inspect}><summary>
  <span>{displayProgram}</span>
  <ThreadState state={threadState} />
  <CodeIcon name="chevron-down" />
</summary>
  <span>{threadPlace(summary, machines)}{summary.repository ? ` · ${summary.repository}` : ''}</span>
  {#if children}<div class="acts">{@render children()}</div>{/if}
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
  @container phone-thread (inline-size < 20rem) {
    .context summary { margin-block-start: 0; padding-block-start: 0; }
  }
  /* Keep the chevron beside the status at double text size so it does not cost a row of the transcript. */
  @container phone-thread (inline-size < 12rem) {
    .context summary { column-gap: min(var(--space-1), 6px); }
    .context summary :global(.code-icon) {
      inline-size: min(var(--icon-sm), 20px);
      block-size: min(var(--icon-sm), 20px);
    }
  }
  .context summary::-webkit-details-marker { display: none; }
  .context[open] summary :global(svg) { transform: rotate(180deg); }
  .acts { display: flex; justify-content: center; gap: var(--space-2); padding-block-start: var(--space-2); }
  .acts :global(.icon-button) {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--target-min-touch);
    padding-inline: var(--space-4);
    border: 0;
    border-radius: var(--radius-pill);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .context > span { display: block; padding-block-start: var(--space-2); }
</style>
