<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ReplyChart from './chart/ReplyChart.svelte';
  import ReplyDiagram from './diagram/ReplyDiagram.svelte';
  import { addChartPoints, type ChartOrDiagramInspection } from './selection';

  const { opened, onClose }: { opened: ChartOrDiagramInspection; onClose: () => void } = $props();
  const title = $derived(opened.kind === 'chart' ? 'Chart' : 'Diagram');
  let heading: HTMLHeadingElement;
  onMount(() => heading.focus());

  function key(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    onClose();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape closes only while focus is in the inspector.) -->
<section class="inspector" aria-label={`${title} inspector`} onkeydown={key}>
  <header>
    <h2 tabindex="-1" bind:this={heading}>{title}</h2>
    <FormButton size="sm" onclick={onClose}>Close {title.toLowerCase()}</FormButton>
  </header>
  {#if opened.kind === 'chart'}
    <ReplyChart chart={opened.chart} parentDraft={opened.selection?.parentDraft === true} onSelection={opened.selection?.onChartSelection === undefined ? undefined : (points) => addChartPoints(opened.reply, opened.selection, points)} />
  {:else}
    <ReplyDiagram layout={opened.layout} source={opened.source} />
  {/if}
</section>

<style>
  .inspector {
    display: grid;
    align-content: start;
    gap: var(--space-3);
    min-inline-size: 0;
    min-block-size: 0;
    overflow: auto;
    padding: var(--space-2) var(--space-3);
    background: var(--surface-raised);
  }

  header { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); }
  h2 { margin: 0; font-size: var(--code-text-body); }
</style>
