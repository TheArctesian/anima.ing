<script lang="ts">
  import type { Snippet } from 'svelte';
  import { waitText } from '../opening/waits';
  import { followOpening } from '../opening/waits.svelte';
  import ConnectionSteps from './ConnectionSteps.svelte';
  import type { Progress } from './steps';

  interface Props {
    progress: Progress;
    deviceName: string;
    /** The ended panel, when the session ended; its argument is true while the steps stand over it (5.7.3). */
    end?: Snippet<[boolean]>;
    /** The last picture of the display lies under it (RA-088), so it has no ground of its own. */
    see?: boolean;
    /** A remote display: the last stage of its opening is the wait for the first picture (TRL-006). */
    display?: boolean;
    /** Shown under the steps when the gateway has been ready for 15 s and no picture came (TRL-006). */
    noPicture?: Snippet | undefined;
    /** The line of the tries while the client connects again by itself (RA-054). */
    note?: string | undefined;
  }

  const { progress, deviceName, end, see = false, display = false, noPicture, note }: Props = $props();
  const waits = followOpening(() => ({ progress, display }));
  const waiting = $derived(waits.slow === undefined ? undefined : waitText(waits.slow, deviceName));
</script>

<!-- Top-aligned, steps first: the ended text appears below the steps, so nothing above it moves (MV-004). -->
<div class="panel" class:see>
  {#if !progress.connected}<ConnectionSteps {progress} {deviceName} {waiting} {note} />{/if}
  {#if waits.noPicture}{@render noPicture?.()}{/if}
  {@render end?.(!progress.connected)}
</div>

<style>
  /* Over the pane only while no terminal or display is: before ready and after the end (D-7). A narrow pane scrolls it, never the page (UI-009). */
  .panel {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: flex-start;
    gap: var(--space-4);
    overflow: auto;
    padding: min(4%, var(--space-6));
    background: var(--surface-base);
    /* The connection steps measure it, to stand in its middle (5.7.3). */
    container-type: size;
  }

  .see {
    background: transparent;
  }
</style>
