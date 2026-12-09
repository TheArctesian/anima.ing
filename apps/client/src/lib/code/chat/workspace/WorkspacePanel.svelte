<script lang="ts" generics="Tab extends string = PanelTab">
  import { tick, type Snippet } from 'svelte';
  import PanelEdge from '../../panel/PanelEdge.svelte';
  import { clamped, maxWidth } from '../../panel/width';
  import { PANEL_TABS, tabAfterKey, type PanelTab } from './panel-tabs';

  interface Props {
    tabs: readonly Tab[];
    active: Tab;
    onselect: (tab: Tab) => void;
    /** The width that the person pulled to; held to the limits of the row that the panel is in. */
    onresize: (width: number) => void;
    surface: Snippet<[Tab]>;
    /** The words of a tab; the plain words of the Code panel when none is given, for example the name of a bot for its Home. */
    labelOf?: ((tab: Tab) => string) | undefined;
  }

  /** The chat column puts the panel under the chat at this width of the row (46rem, ChatColumn). */
  const STACKED_AT = 736;
  const { tabs, active, onselect, onresize, surface, labelOf }: Props = $props();
  let frame = $state<HTMLElement>();
  let measured = $state({ own: 0, row: 0 });
  /** A tab that has shown stays mounted while the panel is open, so its drafts, scroll and address are kept. */
  let shown = $state<readonly Tab[]>([]);
  const stacked = $derived(measured.row > 0 && measured.row <= STACKED_AT);
  const label = (tab: Tab): string => labelOf?.(tab) ?? PANEL_TABS.find((each) => each.tab === tab)?.label ?? tab;

  $effect(() => {
    if (!shown.includes(active)) shown = [...shown, active];
  });

  $effect(() => {
    const own = frame;
    const row = own?.parentElement?.parentElement;
    if (!own || !row) return;
    const measure = (): void => {
      measured = { own: own.getBoundingClientRect().width, row: row.getBoundingClientRect().width };
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(own);
    observer.observe(row);
    return () => observer.disconnect();
  });

  function onkeydown(event: KeyboardEvent): void {
    const next = tabAfterKey(event.key, tabs, active);
    if (next === undefined) return;
    event.preventDefault();
    onselect(next);
    void tick().then(() => frame?.querySelector<HTMLElement>(`[role="tab"][data-tab="${next}"]`)?.focus());
  }
</script>

<!--
  The right panel of the Code page (mockup code-bots, version 6): tabs of plain text, and under them the surface of the
  tab that shows. The surfaces are the ones that the page already has; this file only holds them side by side.
-->
<div class="panel" bind:this={frame}>
  {#if !stacked}
    <PanelEdge width={measured.own} max={maxWidth(window.innerWidth, measured.row)} onresize={(width) => onresize(clamped(width, window.innerWidth, measured.row))} />
  {/if}
  <div class="tabs" role="tablist" aria-label="Workspace panel" data-code-band>
    {#each tabs as tab (tab)}
      <button type="button" role="tab" class:on={tab === active} data-tab={tab} aria-selected={tab === active} tabindex={tab === active ? 0 : -1} {onkeydown} onclick={() => onselect(tab)}>{label(tab)}</button>
    {/each}
  </div>
  {#each tabs as tab (tab)}
    {#if tab === active || shown.includes(tab)}
      <div class="surface" role="tabpanel" aria-label={label(tab)} hidden={tab !== active} inert={tab !== active}>{@render surface(tab)}</div>
    {/if}
  {/each}
</div>

<style>
  .panel { position: relative; display: flex; flex-direction: column; block-size: 100%; min-block-size: 0; min-inline-size: 0; }
  .tabs { display: flex; flex: none; align-items: stretch; gap: var(--space-4); block-size: calc(var(--space-12) + var(--space-1)); padding-inline: var(--space-4); border-block-end: var(--border-thin) solid var(--border-subtle); }
  button { display: flex; align-items: center; margin-block-end: calc(var(--border-thin) * -1); padding: 0; border: 0; border-block-end: var(--border-focus) solid transparent; background: transparent; color: var(--text-secondary); font: inherit; font-size: var(--text-sm); cursor: pointer; }
  button:hover { color: var(--text); }
  button.on { color: var(--text); border-block-end-color: var(--accent); }
  button:focus-visible { outline: var(--border-focus) solid var(--accent); outline-offset: calc(var(--border-focus) * -1); }
  .surface { display: flex; flex: 1; flex-direction: column; min-block-size: 0; min-inline-size: 0; overflow: auto; }
  .surface[hidden] { display: none; }
</style>
