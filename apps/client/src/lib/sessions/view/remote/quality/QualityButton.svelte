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

  function position(node: HTMLElement) {
    const toolbar = node.offsetParent;
    const place = () => {
      if (!trigger || !toolbar) return;
      const bar = toolbar.getBoundingClientRect();
      const end = trigger.getBoundingClientRect().right - bar.left;
      node.style.setProperty('--quality-end', String(end) + 'px');
      node.style.setProperty('--quality-height', String(Math.max(0, window.innerHeight - bar.bottom)) + 'px');
    };
    place();
    node.focus({ preventScroll: true });
    window.addEventListener('resize', place);
    const observer = typeof ResizeObserver === 'undefined' ? undefined : new ResizeObserver(place);
    if (trigger) observer?.observe(trigger);
    if (toolbar) observer?.observe(toolbar);
    return () => {
      observer?.disconnect();
      window.removeEventListener('resize', place);
    };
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
    aria-label={roundTrip === undefined ? 'Session quality' : 'Session quality, ' + String(Math.round(roundTrip)) + ' ms'}
    aria-expanded={open}
    aria-controls={open ? panelId : undefined}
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
      tabindex="-1"
      {@attach position}
      bind:this={panel}
      onkeydown={(event) => {
        if (event.key === 'Escape') {
          event.preventDefault();
          event.stopPropagation();
          hide(true);
        }
        if (event.key === 'Tab') hide(false);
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

  @container remote-bar (max-width: 24rem) {
    .trigger {
      padding: 0;
      justify-content: center;
      inline-size: var(--target-min-touch);
      block-size: var(--target-min-touch);
    }

    .trigger span { display: none; }
  }

  .trigger.slow {
    color: var(--status-warning-text);
  }

  .panel:focus-visible,
  .trigger:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .panel {
    position: absolute;
    inset-block-start: calc(100% + var(--space-1));
    /* The toolbar starts after the sidebar. Clamp both edges inside that space. */
    --panel-width: min(calc(var(--space-16) * 5), calc(100% - 2 * var(--space-2)));
    left: clamp(var(--space-2), calc(var(--quality-end) - var(--panel-width)), calc(100% - var(--panel-width) - var(--space-2)));
    z-index: var(--layer-popover);
    box-sizing: border-box;
    inline-size: var(--panel-width);
    max-block-size: calc(var(--quality-height) - var(--space-1) - var(--space-2));
    overflow: auto;
    overflow-wrap: anywhere;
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
