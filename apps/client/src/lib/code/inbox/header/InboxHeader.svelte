<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Visits } from '../../chat/visits.svelte';
  import IconButton from '../../kit/IconButton.svelte';
  import Tooltip from '../../kit/Tooltip.svelte';
  import HistoryButtons from '../../shell/HistoryButtons.svelte';
  import TopBand from '../../shell/TopBand.svelte';
  import { nodesRead } from '../nodes/context';
  import type { InboxView } from '../view.svelte';

  interface Props {
    narrow: boolean;
    mac: boolean;
    visits: Visits;
    step: (by: -1 | 1) => void;
    onnodes: (() => void) | undefined;
    /** The list, to group by node; the button shows only when the page reads the other nodes (TH183). */
    view?: InboxView;
    children?: Snippet;
  }

  const { narrow, mac, visits, step, onnodes, view, children }: Props = $props();
  const read = nodesRead();
  // The hub read is optional: a page with no hub shows only the threads of this computer (TH183).
  $effect(() => (read === undefined || view === undefined ? undefined : view.nodes.watch(read)));
</script>

<TopBand>
  {@render children?.()}
  {#if view?.nodes.reading === true}<Tooltip text={view.groupedByNode ? 'Show the nodes mixed' : 'Group by node'} side="below"><IconButton label="Group by node" icon="rows-3" pressed={view.groupedByNode} onclick={() => view.toggleGrouping()} /></Tooltip>{/if}
  {#if onnodes}<Tooltip text="Code on a node" side="below"><IconButton label="Code on a node" icon="server" onclick={onnodes} /></Tooltip>{/if}
  {#if !narrow}
    <HistoryButtons canGoBack={visits.canGoBack} canGoForward={visits.canGoForward} onback={() => step(-1)} onforward={() => step(1)} keys={mac ? { back: '⌘[', forward: '⌘]' } : { back: 'Ctrl+[', forward: 'Ctrl+]' }} />
  {/if}
</TopBand>
