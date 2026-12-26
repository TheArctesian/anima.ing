<script lang="ts">
  import { tick } from 'svelte';
  import Tabs from '$lib/tabs/Tabs.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { TAB_ITEMS, type TabName } from './tabs';

  const { selected, onSelect }: { selected: TabName; onSelect: (id: string) => void } = $props();
  const third = $derived(selected === 'overview' || selected === 'checks' ? 'sessions' : selected);
  const visible = $derived(TAB_ITEMS.filter((tab) => tab.id === 'overview' || tab.id === 'checks' || tab.id === third));
  const other = $derived(TAB_ITEMS.filter((tab) => !visible.includes(tab)));
  let menu = $state<HTMLDetailsElement>();

  async function choose(id: string): Promise<void> {
    if (menu) menu.open = false;
    onSelect(id);
    await tick();
    menu?.querySelector('summary')?.focus();
  }
</script>

<div class="strip">
  <Tabs items={visible} {selected} label="Device" idPrefix="device" {onSelect} />
  <details bind:this={menu}>
    <summary aria-label="More">
      <span class="words">More<Icon name="carbon:chevron-down" size="sm" /></span>
      <span class="compact"><Icon name="carbon:overflow-menu-vertical" /></span>
    </summary>
    <ul>
      {#each other as tab (tab.id)}
        <li><button type="button" aria-current={tab.id === selected ? 'page' : undefined} onclick={() => void choose(tab.id)}>{tab.label}</button></li>
      {/each}
    </ul>
  </details>
</div>

<style>
  .strip {
    /* Keep More at its intrinsic width as text scales and the tab strip scrolls. */
    display: flex;
    container-type: inline-size;
    align-items: start;
  }

  .strip :global(.tab-strip) {
    flex: 1;
  }

  /* Keep scrolling labels out of the transparent part of each arrow target. */
  .strip :global(.tabs) {
    scroll-padding-inline: var(--target-min-touch);
    clip-path: inset(0 var(--tab-arrow-end, 0px) 0 var(--tab-arrow-start, 0px));
  }

  .strip :global(.tabs[data-more-before]) { --tab-arrow-start: var(--target-min-touch); }
  .strip :global(.tabs[data-more-after]) { --tab-arrow-end: var(--target-min-touch); }

  /* Keep the compact arrow face while enlarging its hit area on phones. */
  .strip :global(.arrow) {
    inline-size: var(--target-min-touch);
    block-size: var(--target-min-touch);
    border: calc((var(--target-min-touch) - var(--target-min-desktop)) / 2) solid transparent;
    background-clip: padding-box;
    box-shadow: none;
  }

  details {
    flex: none;
    position: relative;
    z-index: var(--layer-sticky);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  summary {
    display: flex;
    align-items: center;
    justify-content: center;
    min-inline-size: var(--target-min-touch);
    min-block-size: var(--target-min-touch);
    padding-inline: var(--space-2);
    color: var(--text-secondary);
    cursor: pointer;
    list-style: none;
  }

  .words { display: inline-flex; align-items: center; gap: var(--space-1); }
  .compact { display: none; }

  /* At large text sizes keep the selected tab clear of the strip arrows. */
  @container (width < 18rem) {
    .words { display: none; }
    .compact { display: inline-flex; }
    summary { padding-inline: 0; }
  }

  summary::-webkit-details-marker { display: none; }

  ul {
    position: absolute;
    inset-inline-end: var(--space-2);
    min-inline-size: min(9rem, 90vw);
    max-inline-size: 90vw;
    overflow-wrap: anywhere;
    margin: 0;
    padding: var(--space-1);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    list-style: none;
  }

  button {
    inline-size: 100%;
    min-block-size: var(--target-min-touch);
    padding-inline: var(--space-2);
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
  }
</style>
