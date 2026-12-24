<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import { popover } from '$lib/motion/roles/transitions';
  import type { SessionQuality } from './quality.svelte';
  import { NOT_MEASURED, NOTHING_SLOW } from './slow';

  /** The numbers of RA-067 of the open session, each with its source, and the line that names the slow part. */
  const { quality }: { quality: SessionQuality } = $props();
  const panelId = $props.id();
  let open = $state(false);
  let trigger: HTMLButtonElement | undefined = $state();
  let panel: HTMLElement | undefined = $state();
  const slow = $derived(quality.slow !== NOTHING_SLOW && quality.slow !== NOT_MEASURED);
  const roundTrip = $derived(quality.numbers.hubRoundTripMs);

  function hide(refocus: boolean) {
    open = false;
    if (refocus) trigger?.focus();
  }

  // A press outside the panel and its control closes it.
  $effect(() => {
    if (!open) return;
    const outside = (event: PointerEvent) => {
      const target = event.target as Node | null;
      if (target !== null && !panel?.contains(target) && !trigger?.contains(target)) hide(false);
    };
    document.addEventListener('pointerdown', outside, true);
    return () => {
      document.removeEventListener('pointerdown', outside, true);
    };
  });
</script>

<div class="quality">
  <button
    type="button"
    class="trigger"
    class:slow
    bind:this={trigger}
    aria-expanded={open}
    aria-controls={panelId}
    title="Session quality: {quality.slow}"
    onclick={() => (open = !open)}
    {@attach press()}
  >
    <Icon name={slow ? 'carbon:warning-alt' : 'carbon:activity'} />
    <span>{roundTrip === undefined ? 'Quality' : `${String(Math.round(roundTrip))} ms`}</span>
  </button>
  {#if open}
    <!-- Solid, not a translucent material: the panel lies over the live display (MAT-008). -->
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <section
      class="panel"
      id={panelId}
      aria-label="Session quality"
      bind:this={panel}
      onkeydown={(event) => {
        if (event.key === 'Escape') hide(true);
      }}
      transition:popover={{ from: trigger }}
    >
      <p class="slow" role="status">{quality.slow}</p>
      <dl>
        {#each quality.lines as line (line.label)}
          <div class="line">
            <dt>{line.label}</dt>
            <dd><span class="value">{line.value}</span> <span class="source">{line.source}</span></dd>
          </div>
        {/each}
      </dl>
    </section>
  {/if}
</div>

<style>
  .quality {
    flex: none;
    position: relative;
  }

  .trigger {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--target-min-desktop);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    color: var(--text);
    font: inherit;
    font-variant-numeric: tabular-nums;
  }

  .trigger.slow {
    color: var(--status-warning-text);
  }

  .trigger:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .panel {
    position: absolute;
    inset-block-start: calc(100% + var(--space-1));
    inset-inline-end: 0;
    z-index: var(--layer-popover);
    box-sizing: border-box;
    min-inline-size: calc(var(--space-16) * 5);
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    color: var(--text);
    box-shadow: var(--elevation-2);
  }

  .slow {
    margin: 0 0 var(--space-2);
    font-weight: var(--weight-medium);
  }

  dl {
    display: grid;
    gap: var(--space-1);
    margin: 0;
  }

  .line {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    font-size: var(--text-sm);
  }

  dt {
    color: var(--text-secondary);
  }

  dd {
    margin: 0;
    text-align: end;
    font-variant-numeric: tabular-nums;
  }

  .source {
    color: var(--text-secondary);
  }
</style>
