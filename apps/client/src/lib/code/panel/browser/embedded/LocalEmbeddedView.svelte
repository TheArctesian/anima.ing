<script lang="ts">
  import { onMount } from 'svelte';
  import { overlayCovers } from '$lib/overlay/overlay.svelte';
  import { webViewShell } from '$lib/web-interfaces/shell/client-shell';
  import type { Bounds, WebViewEvent, WebViewStep } from '$lib/web-interfaces/shell/shell';
  import { boundsOf, hasArea, nativeView, type ViewState } from '$lib/web-interfaces/tab/view';
  import IconButton from '../../../kit/IconButton.svelte';
  import Tooltip from '../../../kit/Tooltip.svelte';

  const { address, thread, onClose }: { address: string; thread: string; onClose: () => void } = $props();
  const shell = webViewShell();
  const tabId = `code-local-${crypto.randomUUID()}`;
  const loadFailed = 'The preview did not load. Check that the server is running, then retry.';
  let area: HTMLDivElement | undefined = $state();
  let bounds = $state<Bounds>();
  let ready = $state(false);
  let pageVisible = $state(true);
  let phase = $state<ViewState>('none');
  let loaded = $state(false);
  let failure = $state('');
  let pending: ReturnType<typeof setTimeout> | undefined;
  let alive = false;

  const view = nativeView({ shell, tabId, onstate: (next) => { phase = next; }, onfail: () => { if (alive) failed(); } });

  function failed(): void {
    clearTimeout(pending);
    failure = loadFailed;
  }

  function startWaiting(): void {
    clearTimeout(pending);
    failure = '';
    loaded = false;
    pending = setTimeout(failed, 12_000);
  }

  function measure(): void {
    if (area === undefined) return;
    const rect = area.getBoundingClientRect();
    const next = boundsOf(rect);
    bounds = rect.top >= 0 && rect.left >= 0 && rect.right <= window.innerWidth + 1 &&
      rect.bottom <= window.innerHeight + 1 && hasArea(next) ? next : undefined;
    if (bounds !== undefined) view.place(bounds);
  }

  function changed(event: WebViewEvent): void {
    if (!alive || event.tabId !== tabId) return;
    if (event.kind === 'LOADED') {
      clearTimeout(pending);
      failure = '';
      loaded = true;
    } else if (event.kind === 'LOADING') {
      startWaiting();
    } else if (event.kind === 'FAILED' || event.kind === 'UNTRUSTED' || event.kind === 'MISMATCH') {
      failed();
    }
  }

  onMount(() => {
    alive = true;
    pageVisible = !document.hidden;
    let stop: (() => void) | undefined;
    void shell.listen(changed).then((unlisten) => {
      if (!alive) { unlisten(); return; }
      stop = unlisten;
      ready = true;
      measure();
    }).catch(() => { if (alive) failed(); });
    const observer = new ResizeObserver(measure);
    if (area !== undefined) observer.observe(area);
    window.addEventListener('resize', measure);
    window.addEventListener('scroll', measure, true);
    return () => {
      alive = false;
      clearTimeout(pending);
      stop?.();
      observer.disconnect();
      window.removeEventListener('resize', measure);
      window.removeEventListener('scroll', measure, true);
      view.close();
    };
  });

  $effect(() => {
    if (ready && bounds !== undefined && phase === 'none' && failure === '') {
      startWaiting();
      view.open({ deviceId: thread, url: address, pin: null, localPreview: true }, bounds);
    }
  });
  $effect(() => { if (phase === 'open') view.show(pageVisible && bounds !== undefined && !overlayCovers() && failure === ''); });

  function go(step: WebViewStep): void {
    if (phase === 'open') view.go(step);
  }

  function retry(): void {
    if (!ready) { onClose(); return; }
    view.restart();
    failure = '';
  }
</script>

<svelte:document onvisibilitychange={() => (pageVisible = !document.hidden)} />
<div class="surface">
  <div class="tools" role="group" aria-label="Preview navigation">
    <Tooltip text="Back" side="below"><IconButton label="Back" icon="arrow-left" disabled={!loaded} onclick={() => go('BACK')} /></Tooltip>
    <Tooltip text="Forward" side="below"><IconButton label="Forward" icon="arrow-right" disabled={!loaded} onclick={() => go('FORWARD')} /></Tooltip>
    <Tooltip text="Reload preview" side="below"><IconButton label="Reload preview" icon="refresh-cw" disabled={phase !== 'open' || failure !== ''} onclick={() => go('RELOAD')} /></Tooltip>
    <Tooltip text="Close preview" side="below"><IconButton label="Close preview" icon="x" onclick={onClose} /></Tooltip>
  </div>
  <div class="area" bind:this={area}>
    {#if failure !== ''}
      <div class="notice"><p role="alert">{failure}</p><button type="button" onclick={retry}>{ready ? 'Retry' : 'Back to port'}</button></div>
    {:else if !loaded}
      <p class="notice" role="status">Loading preview…</p>
    {/if}
  </div>
</div>

<style>
  .surface { display: flex; flex: 1; flex-direction: column; min-block-size: 0; padding: var(--space-2); gap: var(--space-2); }
  .tools { display: flex; gap: var(--space-1); }
  .tools :global(> :last-child) { margin-inline-start: auto; }
  .area { flex: 1; min-block-size: 8rem; background: var(--surface-sunken); border: var(--border-thin) solid var(--code-line); }
  .notice { margin: 0; padding: var(--space-3); color: var(--text-secondary); font-size: var(--code-text-body); }
  .notice p { margin-block: 0 var(--space-2); }
</style>
