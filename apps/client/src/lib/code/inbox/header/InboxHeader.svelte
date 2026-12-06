<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Visits } from '../../chat/visits.svelte';
  import IconButton from '../../kit/IconButton.svelte';
  import Tooltip from '../../kit/Tooltip.svelte';
  import HistoryButtons from '../../shell/HistoryButtons.svelte';
  import TopBand from '../../shell/TopBand.svelte';

  interface Props {
    narrow: boolean;
    mac: boolean;
    visits: Visits;
    step: (by: -1 | 1) => void;
    onnodes: (() => void) | undefined;
    children?: Snippet;
  }

  const { narrow, mac, visits, step, onnodes, children }: Props = $props();
</script>

<TopBand>
  {@render children?.()}
  {#if onnodes}<Tooltip text="Code on a node" side="below"><IconButton label="Code on a node" icon="server" onclick={onnodes} /></Tooltip>{/if}
  {#if !narrow}
    <HistoryButtons canGoBack={visits.canGoBack} canGoForward={visits.canGoForward} onback={() => step(-1)} onforward={() => step(1)} keys={mac ? { back: '⌘[', forward: '⌘]' } : { back: 'Ctrl+[', forward: 'Ctrl+]' }} />
  {/if}
</TopBand>
