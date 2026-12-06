<script lang="ts">
  import type { SendPreview } from '../../composer/context/preview-evidence';
  import LocalPreview from '../../panel/browser/LocalPreview.svelte';
  import type { LocalPreviewEndpoints, LocalPreviewOpening } from './preview-endpoints';

  interface Props {
    opening: LocalPreviewOpening | null;
    current: (opening: LocalPreviewOpening) => boolean;
    endpoints: LocalPreviewEndpoints;
    onCapture?: SendPreview | undefined;
    sideVisible: boolean;
  }

  const { opening, current, endpoints, onCapture, sideVisible }: Props = $props();
</script>

{#if opening !== null}
  {@const selected = opening}
  {#key selected}
    <LocalPreview thread={selected.thread} terminalPort={selected.port} openPort={selected.openPort} {sideVisible}
      onCapture={onCapture === undefined ? undefined : (destination, capture, note) => current(selected) && onCapture(destination, capture, note)}
      onObservation={(entry) => { if (current(selected)) endpoints.observe(selected, entry); }} />
  {/key}
{/if}
