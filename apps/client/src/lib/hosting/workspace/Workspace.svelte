<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import LogDrawer from './LogDrawer.svelte';
  import PanelEdge from '$lib/code/panel/PanelEdge.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { clickedControl } from '$lib/forms/modal/opener';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Icon from '$lib/icons/Icon.svelte';

  interface Props {
    title: string;
    subtitle?: string;
    /** For long identifiers, keep a short title fixed and the full name in the scrolling content. */
    sheetTitle?: string;
    open: boolean;
    onclose: () => void;
    onfull?: () => void;
    children: Snippet;
    inspector: Snippet<[full: boolean, drawerOpen: boolean]>;
    activity?: Snippet;
    logs?: Snippet;
    previous?: () => void;
    next?: () => void;
    identity?: string;
  }

  const { title, subtitle, sheetTitle, open, onclose, onfull, children, inspector, activity, logs,
    previous, next, identity = title }: Props = $props();
  const key = 'anima.hosting.inspector.width';
  const min = 288;
  function preference(): number {
    try { return Number(sessionStorage.getItem(key)) || 360; }
    catch { return 360; }
  }
  let preferred = $state(preference());
  let size = $state(0);
  function measure(element: HTMLElement): () => void {
    const update = () => { size = element.clientWidth; };
    update();
    if (typeof ResizeObserver === 'undefined') {
      window.addEventListener('resize', update);
      return () => window.removeEventListener('resize', update);
    }
    const observer = new ResizeObserver(update);
    observer.observe(element);
    return () => observer.disconnect();
  }
  const narrow = $derived(size > 0 && size < 820);
  const max = $derived(Math.max(min, Math.min(720, size * 0.49)));
  const width = $derived(Math.min(max, Math.max(min, preferred)));
  let full = $state(false);
  let tab = $state('Overview');
  let drawerHeight = $state(0);
  let expanded = $state(false);
  const drawer = $derived(open && !!logs && (!full || tab !== 'Logs') && (!narrow || full));
  let region = $state<HTMLElement>();
  let detail = $state<HTMLButtonElement>();
  let link = $state<HTMLButtonElement>();
  let opener = $state<HTMLElement>();
  let activation: HTMLElement | null = null;
  function remember(list: HTMLElement): () => void {
    // WebKit can leave focus in search while the operator clicks a result.
    const capture = (event: MouseEvent) => {
      activation = clickedControl(event.target);
      // Arrow navigation can preview a row before Enter opens that same selection.
      if (activation?.matches('button[aria-pressed="true"], button[aria-selected="true"]')) opener = activation;
    };
    // An arrow from Catalogue search opens a sheet without a click. Capture search
    // before the sheet takes focus, even if the previous recipe has disappeared.
    const captureKey = (event: KeyboardEvent) => {
      activation = narrow && (event.key === 'ArrowUp' || event.key === 'ArrowDown')
        && event.target instanceof HTMLInputElement && event.target.type === 'search'
        ? event.target : null;
    };
    list.addEventListener('click', capture, true);
    list.addEventListener('keydown', captureKey, true);
    return () => {
      list.removeEventListener('click', capture, true);
      list.removeEventListener('keydown', captureKey, true);
    };
  }
  const tabs = $derived(['Overview', ...(activity ? ['Activity'] : []), ...(logs ? ['Logs'] : [])]);
  function resize(value: number): void {
    preferred = Math.round(Math.min(max, Math.max(min, value)));
    try { sessionStorage.setItem(key, String(preferred)); }
    catch { /* The current layout still works without storage. */ }
  }

  $effect(() => {
    if (!open) {
      expanded = false;
      full = false;
      tab = 'Overview';
      return;
    }
    void identity;
    const active = activation?.isConnected ? activation : document.activeElement;
    activation = null;
    if (active instanceof HTMLElement && region?.contains(active)) opener = active;
  });
  $effect(() => {
    void identity;
    expanded = false;
    tab = 'Overview';
  });
  function step(event: MouseEvent, move?: () => void): void {
    const button = event.currentTarget;
    move?.();
    if (event.detail !== 0 || !(button instanceof HTMLButtonElement)) return;
    // At either end the active arrow disappears. Keep keyboard navigation in the inspector.
    const group = button.parentElement;
    void tick().then(() => {
      if (!button.isConnected && document.activeElement === document.body) {
        (group?.querySelector('button') ?? detail)?.focus();
      }
    });
  }
  function close(): void {
    onclose();
    void tick().then(() => opener?.focus());
  }
  function show(): void {
    if (onfull) { onfull(); return; }
    full = true;
    void tick().then(() => {
      detail?.focus();
      if (narrow) detail?.scrollIntoView({ block: 'nearest' });
    });
  }
  function back(): void {
    full = false;
    void tick().then(() => link?.focus());
  }
</script>

{#snippet heading()}
  <div class="subject">
    <h2>{title}</h2>
    {#if subtitle}<p>{subtitle}</p>{/if}
  </div>
{/snippet}

{#snippet preview()}
  <!-- WebKit skips plain buttons in the inspector's Tab order without an explicit tab stop (NAV-005). -->
  <button class="full-link" type="button" tabindex="0" bind:this={link} onclick={show}>
    Full details <Icon name="carbon:arrow-right" size="sm" />
  </button>
  {@render inspector(false, drawer && expanded)}
{/snippet}

<div class="workspace" class:withLogs={open && Boolean(logs)} style:--drawer-height={(drawer ? drawerHeight : 0) + 'px'} {@attach measure}>
  <div class="split" class:paired={open && !narrow && !full} style:--inspector-width={width + 'px'}>
    <div class="inventory" bind:this={region} {@attach remember} tabindex="-1" hidden={open && full}>
      {@render children()}
    </div>
    {#if open && full}
      <div class="detail">
        <div class="bar">
          <button class="back" tabindex="0" aria-label="Back to list" bind:this={detail} type="button" onclick={back}><Icon name="carbon:chevron-left" /><span>Back <span class="destination">to list</span></span></button>
          {@render heading()}
          {#if previous || next}
            <div class="steps">
              {#if previous}<FormButton tone="ghost" size="sm" icon="carbon:chevron-left" label="Previous" onclick={(event) => step(event, previous)} />{/if}
              {#if next}<FormButton tone="ghost" size="sm" icon="carbon:chevron-right" label="Next" onclick={(event) => step(event, next)} />{/if}
            </div>
          {/if}
        </div>
        {#if tabs.length > 1}
          <div class="tabs">
            {#each tabs as name (name)}
              <button type="button" aria-pressed={tab === name} onclick={() => { tab = name; }}>{name}</button>
            {/each}
          </div>
        {/if}
        {#if tab === 'Activity' && activity}{@render activity()}
        {:else if tab === 'Logs' && logs}{@render logs()}
        {:else}{@render inspector(true, drawer && expanded)}{/if}
      </div>
    {:else if open && narrow}
      <Modal open title={sheetTitle ?? title} onClose={close} returnTo={() => full ? detail : opener} width={7} solid dismissible>
        <div data-hosting-sheet data-short-title={sheetTitle ? '' : undefined}>
          {#if subtitle && !sheetTitle}<p>{subtitle}</p>{/if}
          {@render preview()}
        </div>
      </Modal>
    {:else if open}
      <aside aria-label={title}>
        <PanelEdge {width} {min} {max} onresize={resize} label="Resize inspector" />
        <div class="scroll">
          <div class="bar">
            {@render heading()}
            <FormButton tone="ghost" size="sm" icon="carbon:close" label="Close inspector" onclick={close} />
          </div>
          {@render preview()}
        </div>
      </aside>
    {/if}
  </div>
  {#if drawer && logs}
    {#key identity}<LogDrawer {title} bind:height={drawerHeight} bind:expanded>{@render logs()}</LogDrawer>{/key}
  {/if}
</div>

<style>
  :global(.frame:has([data-hosting-sheet])) {
    justify-items: end;
    padding-block: var(--safe-block-start) var(--safe-block-end);
    padding-inline: var(--safe-inline-start) var(--safe-inline-end);
  }
  :global(.surface[role="dialog"]:has([data-hosting-sheet])) {
    block-size: 100%;
    max-inline-size: calc(100% - var(--space-8));
    border-radius: 0;
  }
  :global(.surface:has([data-hosting-sheet]) > [data-dismiss]) {
    border-radius: var(--radius-control);
    min-inline-size: var(--target-min-touch);
    min-block-size: var(--target-min-touch);
    inset-block-start: var(--space-3);
    inset-inline-end: var(--space-2);
  }
  [data-hosting-sheet] { container-type: inline-size; overflow-wrap: anywhere; }
  .workspace.withLogs { display: flex; flex-direction: column; min-block-size: calc(100dvh - var(--space-16) * 2); }
  .workspace, .inventory, .subject, .detail { min-inline-size: 0; }
  .workspace { container: hosting-workspace / inline-size; }
  .split { display: grid; grid-template-columns: minmax(0, 1fr); align-items: start; }
  .paired { grid-template-columns: minmax(0, 1fr) var(--inspector-width); gap: var(--space-5); }
  .inventory { container-type: inline-size; }
  aside {
    position: sticky;
    inset-block-start: var(--space-4);
    border-inline-start: var(--border-thin) solid var(--border-subtle);
    min-inline-size: 0;
  }
  .scroll {
    max-block-size: calc(100dvh - var(--space-16) * 2);
    overflow: auto;
    padding: var(--space-1) var(--space-1) var(--space-4) var(--space-5);
    overflow-wrap: anywhere;
  }
  .bar { display: flex; align-items: start; gap: var(--space-2); margin-block-end: var(--space-4); }
  .steps { display: flex; gap: var(--space-2); }
  .subject { flex: 1; overflow-wrap: anywhere; }
  h2 { margin: 0; font-size: var(--text-lg); font-weight: var(--weight-medium); }
  p { margin: var(--space-1) 0 0; font-size: var(--text-sm); color: var(--text-secondary); overflow-wrap: anywhere; }
  button {
    border: 0;
    background: none;
    font: inherit;
    color: var(--accent);
    cursor: pointer;
    padding: var(--space-2) 0;
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  button:focus-visible, .back:focus { outline: var(--border-focus) solid var(--focus-ring); }
  @media (max-width: 390px) {
    :global(.surface[role="dialog"]:has([data-hosting-sheet][data-short-title])) {
      max-inline-size: 100%;
    }
    :global(.body:has(> [data-hosting-sheet][data-short-title])) {
      padding-inline: var(--space-2);
    }
  }
  .full-link { margin-block-end: var(--space-2); }
  [data-hosting-sheet] .full-link { min-block-size: var(--target-min-touch); max-inline-size: 100%; }
  .tabs { display: flex; gap: var(--space-5); border-block-end: var(--border-thin) solid var(--border-subtle); margin-block-end: var(--space-4); }
  .tabs button { color: var(--text-secondary); }
  .tabs button[aria-pressed='true'] { color: var(--accent); box-shadow: inset 0 calc(-1 * var(--border-focus)) var(--accent); }
  @container hosting-workspace (width < 17rem) {
    .bar, .back, .steps { gap: var(--space-1); }
    .back .destination { display: none; }
  }
  @container hosting-workspace (width < 36rem) {
    .bar { flex-wrap: wrap; }
    .detail .subject { order: 1; flex-basis: 100%; }
    .back { margin-inline-end: auto; overflow-wrap: anywhere; padding-block: 0; min-inline-size: var(--target-min-touch); min-block-size: max(var(--control-sm), var(--target-min-touch)); }
    .detail .bar :global(button) { scroll-margin-block-start: var(--space-2); }
    .detail .bar .steps :global(button), .tabs button {
      min-inline-size: var(--target-min-touch);
      min-block-size: var(--target-min-touch);
    }
    .tabs { flex-wrap: wrap; gap: var(--space-1) var(--space-3); }
  }
</style>
