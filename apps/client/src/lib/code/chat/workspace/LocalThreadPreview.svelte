<script lang="ts">
  import type { SendPreview } from '../../composer/context/preview-evidence';
  import LocalPreview from '../../panel/browser/LocalPreview.svelte';
  import type { LocalPreviewEndpoints, LocalPreviewOpening } from './preview-endpoints';

  interface Props {
    opening: LocalPreviewOpening | null;
    current: (opening: LocalPreviewOpening) => boolean;
    endpoints: LocalPreviewEndpoints;
    onCapture?: SendPreview | undefined;
    sideThread: string | undefined;
  }

  const { opening, current, endpoints, onCapture, sideThread }: Props = $props();
</script>

{#if opening !== null}
  {@const selected = opening}
  {#key selected}
    <LocalPreview owner={selected} terminalPort={selected.port} openPort={selected.openPort} servers={endpoints.for(selected)} ownerIsCurrent={() => current(selected)} {sideThread}
      onCapture={onCapture === undefined ? undefined : (capture, note, recipient) => current(selected) && onCapture(capture, note, recipient)}
      onObservation={(entry) => { if (current(selected)) endpoints.observe(selected, entry); }} />
  {/key}
{/if}
