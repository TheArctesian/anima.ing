<script lang="ts">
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
    hasModeSwitch: boolean;
    onnodes: (() => void) | undefined;
  }

  const { narrow, mac, visits, step, hasModeSwitch, onnodes }: Props = $props();
</script>

<TopBand>
  {#if !hasModeSwitch}<span class="name">Code</span>{/if}
  {#if onnodes}<Tooltip text="Code on a node" side="below"><IconButton label="Code on a node" icon="server" onclick={onnodes} /></Tooltip>{/if}
  {#if !narrow}
    <HistoryButtons canGoBack={visits.canGoBack} canGoForward={visits.canGoForward} onback={() => step(-1)} onforward={() => step(1)} keys={mac ? { back: '⌘[', forward: '⌘]' } : { back: 'Ctrl+[', forward: 'Ctrl+]' }} />
  {/if}
</TopBand>

<style>
  .name {
    color: var(--code-quiet-text);
  }
</style>
