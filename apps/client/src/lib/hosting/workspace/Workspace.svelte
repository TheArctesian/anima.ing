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

  const { title, subtitle, open, onclose, onfull, children, inspector, activity, logs,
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
    const forget = () => { activation = null; };
    list.addEventListener('click', capture, true);
    list.addEventListener('keydown', forget, true);
    return () => {
      list.removeEventListener('click', capture, true);
      list.removeEventListener('keydown', forget, true);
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
  function close(): void {
    onclose();
    void tick().then(() => opener?.focus());
  }
  function show(): void {
    if (onfull) { onfull(); return; }
    full = true;
    void tick().then(() => detail?.focus());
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
          <button class="back" bind:this={detail} type="button" onclick={back}><Icon name="carbon:chevron-left" />Back to list</button>
          {@render heading()}
          {#if previous}<FormButton tone="ghost" size="sm" icon="carbon:chevron-left" label="Previous" onclick={previous} />{/if}
          {#if next}<FormButton tone="ghost" size="sm" icon="carbon:chevron-right" label="Next" onclick={next} />{/if}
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
      <Modal open {title} onClose={close} returnTo={() => full ? detail : opener} width={7} solid dismissible>
        <div data-hosting-sheet>
          {#if subtitle}<p>{subtitle}</p>{/if}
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
  :global(.frame:has([data-hosting-sheet])) { justify-content: end; justify-items: end; padding: 0; }
  :global(.surface[role="dialog"]:has([data-hosting-sheet])) {
    block-size: 100dvh;
    max-block-size: 100dvh;
    max-inline-size: calc(100vw - var(--space-8));
    border-radius: 0;
  }
  [data-hosting-sheet] { container-type: inline-size; overflow-wrap: anywhere; }
  .workspace.withLogs { display: flex; flex-direction: column; min-block-size: calc(100dvh - var(--space-16) * 2); }
  .workspace, .inventory, .subject, .detail { min-inline-size: 0; }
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
  button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  .full-link { margin-block-end: var(--space-2); }
  .tabs { display: flex; gap: var(--space-5); border-block-end: var(--border-thin) solid var(--border-subtle); margin-block-end: var(--space-4); }
  .tabs button { color: var(--text-secondary); }
  .tabs button[aria-pressed='true'] { color: var(--accent); box-shadow: inset 0 calc(-1 * var(--border-focus)) var(--accent); }
  @container (width < 36rem) {
    .bar { flex-wrap: wrap; }
    .back { flex-basis: 100%; }
  }
</style>
