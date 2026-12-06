<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { overlayCovers } from '$lib/overlay/overlay.svelte';
  import { webViewShell } from '$lib/web-interfaces/shell/client-shell';
  import type { Bounds, WebViewEvent, WebViewStep } from '$lib/web-interfaces/shell/shell';
  import { boundsOf, hasArea, nativeView, type ViewState } from '$lib/web-interfaces/tab/view';
  import type { PreviewRecipient, SendPreview } from '../../../composer/context/preview-evidence';
  import LocalAddress from './LocalAddress.svelte';
  import { PRESETS } from '../viewport';
  import type { LocalPreviewObservation } from './observations';
  import { localPreviewPort } from '../address';
  import { drivePreview } from '$lib/desktop/web-view/local-control';
  import { fitViewport, previewAddress } from './control';
  import { rememberPreview, rememberedPreview, type LocalPreviewOwner } from './memory';
  import CapturedPreview from './CapturedPreview.svelte';
  import { capturePreview, type LocalCapture } from './capture';
  import IconButton from '../../../kit/IconButton.svelte';
  import Tooltip from '../../../kit/Tooltip.svelte';

  const { address, focusAddress = false, owner, onClose, onCapture, sideThread, onObservation }: {
    address: string; focusAddress?: boolean; owner: LocalPreviewOwner; onClose: () => void; onCapture?: SendPreview | undefined; sideThread: string | undefined;
    onObservation?: ((observed: LocalPreviewObservation) => void) | undefined;
  } = $props();
  const shell = webViewShell();
  const tabId = `code-local-${crypto.randomUUID()}`;
  const loadFailed = 'The preview did not load. Check that the server is running, then retry.';
  let apparentAddress = $state(untrack(() => new URL(address).href));
  let selectedPreset = $state(untrack(() => rememberedPreview(owner).preset ?? ''));
  let zoom = $state(1);
  let sentZoom: number | undefined;
  let navigationProblem = $state('');
  let stopped = $state(false);
  let area: HTMLDivElement | undefined = $state();
  let bounds = $state<Bounds>();
  let ready = $state(false);
  let pageVisible = $state(true);
  let areaVisible = $state(false);
  let phase = $state<ViewState>('none');
  let loaded = $state(false);
  let failure = $state('');
  let capture = $state.raw<{ frame: LocalCapture; sideThread: string | undefined }>();
  let captureProblem = $state('');
  let captureNotice = $state('');
  let capturing = $state(false);
  let pending: ReturnType<typeof setTimeout> | undefined;
  let alive = false;

  const view = nativeView({ shell, tabId, onstate: (next) => { phase = next; }, onfail: () => { if (alive) failed(); } });

  async function navigate(typed: string): Promise<void> {
    const target = previewAddress(apparentAddress, typed);
    if (target === null) { navigationProblem = 'Enter a path or address on this local preview port.'; return; }
    if (phase !== 'open') return;
    navigationProblem = '';
    stopped = false;
    startWaiting();
    try {
      await drivePreview(tabId, { operation: 'navigate', url: target });
    } catch {
      if (alive) failed();
    }
  }

  function observe(phase: 'connected' | 'failed'): void {
    const numeric = localPreviewPort(address);
    if (numeric !== undefined) onObservation?.({ port: Number(numeric), phase });
  }

  function failed(): void {
    clearTimeout(pending);
    failure = loadFailed;
    observe('failed');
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
    const device = PRESETS.find(({ id }) => id === selectedPreset);
    const next = device === undefined ? boundsOf(rect) : fitted(rect, device);
    if (device === undefined) zoom = 1;
    bounds = rect.top >= 0 && rect.left >= 0 && rect.right <= window.innerWidth + 1 &&
      rect.bottom <= window.innerHeight + 1 && hasArea(next) ? next : undefined;
    if (bounds !== undefined) view.place(bounds);
  }

  function fitted(rect: DOMRect, device: { width: number; height: number }): Bounds {
    zoom = fitViewport(rect.width, rect.height, device);
    const width = Math.floor(device.width * zoom);
    const height = Math.floor(device.height * zoom);
    return { x: Math.round(rect.left + (rect.width - width) / 2), y: Math.round(rect.top), width, height };
  }

  function changed(event: WebViewEvent): void {
    if (!alive || event.tabId !== tabId) return;
    if (event.kind === 'LOADED' && !stopped && previewAddress(address, event.url) !== null) {
      clearTimeout(pending);
      failure = '';
      apparentAddress = event.url;
      observe('connected');
      loaded = true;
      stopped = false;
    } else if (event.kind === 'LOADING') {
      if (!stopped) startWaiting();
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
    const visibility = new IntersectionObserver(([entry]) => {
      areaVisible = entry !== undefined && entry.intersectionRatio >= 0.99;
    }, { threshold: 0.99 });
    if (area !== undefined) { observer.observe(area); visibility.observe(area); }
    window.addEventListener('resize', measure);
    window.addEventListener('scroll', measure, true);
    return () => {
      alive = false;
      clearTimeout(pending);
      stop?.();
      observer.disconnect();
      visibility.disconnect();
      window.removeEventListener('resize', measure);
      window.removeEventListener('scroll', measure, true);
      view.close();
    };
  });

  $effect(() => {
    if (ready && areaVisible && bounds !== undefined && phase === 'none' && failure === '') {
      startWaiting();
      sentZoom = undefined;
      view.open({ deviceId: owner.thread, url: address, pin: null, localPreview: true }, bounds);
    }
  });
  $effect(() => { if (phase === 'open') view.show(pageVisible && areaVisible && bounds !== undefined && !overlayCovers() && failure === '' && capture === undefined && !stopped && zoom >= 0.1); });

  $effect(() => {
    if (phase !== 'open' || zoom < 0.1 || zoom === sentZoom) return;
    if (zoom === 1 && sentZoom === undefined) { sentZoom = zoom; return; }
    sentZoom = zoom;
    void drivePreview(tabId, { operation: 'zoom', scale: zoom }).catch(() => {
      if (alive) navigationProblem = 'This desktop build could not size the preview.';
    });
  });

  function go(step: WebViewStep): void {
    if (phase === 'open') {
      stopped = false;
      if (step === 'RELOAD') startWaiting();
      view.go(step);
    }
  }

  function selectPreset(id: string): void {
    selectedPreset = id;
    rememberPreview(owner, { preset: id });
    navigationProblem = '';
    measure();
  }

  function stop(): void {
    clearTimeout(pending);
    stopped = true;
    void drivePreview(tabId, { operation: 'stop' }).catch(() => {
      if (alive) failed();
    });
  }


  async function takeCapture(recipient?: PreviewRecipient): Promise<void> {
    if (capturing || capture !== undefined || !loaded || onCapture === undefined) return;
    capturing = true;
    const capturedSide = sideThread;
    try {
      const frame = await capturePreview(tabId, address);
      if (!alive) return;
      captureProblem = '';
      captureNotice = '';
      if (recipient === undefined) {
        capture = { frame, sideThread: capturedSide };
      } else if (recipient.kind === 'side' && recipient.thread !== sideThread) {
        captureProblem = 'Side Chat changed. Take a new capture to use that draft.';
      } else if (onCapture(frame, '', recipient)) {
        captureNotice = recipient.kind === 'main' ? 'Capture added to Code draft.' : 'Capture added to Side Chat draft.';
      } else {
        captureProblem = 'This draft could not accept the capture. Check the thread and its attachment support.';
      }
    } catch {
      if (alive) {
        captureNotice = '';
        captureProblem = 'Could not capture this page. Try again.';
      }
    } finally {
      if (alive) capturing = false;
    }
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
    {#if phase === 'open' && !loaded && !stopped && failure === ''}
      <Tooltip text="Stop loading" side="below"><IconButton label="Stop loading" icon="x" onclick={stop} /></Tooltip>
    {:else}
      <Tooltip text="Reload preview" side="below"><IconButton label="Reload preview" icon="refresh-cw" disabled={phase !== 'open' || failure !== ''} onclick={() => go('RELOAD')} /></Tooltip>
    {/if}
    {#if onCapture !== undefined}<Tooltip text="Capture preview" side="below"><IconButton label="Capture preview" icon="image" disabled={!loaded || capturing || capture !== undefined} onclick={() => { void takeCapture(); }} /></Tooltip>{/if}
    <Tooltip text="Close preview" side="below"><IconButton label="Close preview" icon="x" onclick={onClose} /></Tooltip>
  </div>
  <LocalAddress focusOnMount={focusAddress} url={apparentAddress} preset={selectedPreset} busy={phase !== 'open'} onNavigate={(typed) => { void navigate(typed); }} onPreset={selectPreset} />
  {#if navigationProblem !== ''}<p role="alert">{navigationProblem}</p>{/if}
  {#if onCapture !== undefined}
    <div class="capture-targets" role="group" aria-label="Capture directly to draft">
      <button type="button" aria-label="Capture to Code draft" aria-disabled={!loaded || capturing || capture !== undefined}
        onclick={() => { void takeCapture({ kind: 'main', thread: owner.thread }); }}>Capture to Code</button>
      {#if sideThread !== undefined}
        {@const child = sideThread}
        <button type="button" aria-label="Capture to Side Chat draft" aria-disabled={!loaded || capturing || capture !== undefined}
          onclick={() => { void takeCapture({ kind: 'side', thread: child }); }}>Capture to Side Chat</button>
      {/if}
    </div>
  {/if}

  {#if captureProblem !== ''}<p class="capture-feedback" role="alert">{captureProblem}</p>
  {:else if captureNotice !== ''}<p class="capture-feedback" role="status">{captureNotice}</p>{/if}
  <div class="area" bind:this={area}>
    {#if capture !== undefined && onCapture !== undefined}
      <CapturedPreview {tabId} thread={owner.thread} capture={capture.frame} capturedSide={capture.sideThread} {sideThread} onAdd={onCapture} onCancel={() => (capture = undefined)} />
    {:else if failure !== ''}
      <div class="notice"><p role="alert">{failure}</p><button type="button" onclick={retry}>{ready ? 'Retry' : 'Back to port'}</button></div>
    {:else if stopped}
      <p class="notice" role="status">Loading stopped. Reload to try again.</p>
    {:else if zoom < 0.1}
      <p class="notice" role="status">Make the pane larger or choose Fit panel.</p>
    {:else if !loaded}
      <p class="notice" role="status">Loading preview…</p>
    {/if}
  </div>
</div>

<style>
  .surface { display: flex; flex: 1; flex-direction: column; min-block-size: 0; padding: var(--space-2); gap: var(--space-2); }
  .tools { display: flex; gap: var(--space-1); }
  .tools :global(> :last-child) { margin-inline-start: auto; }
  .capture-targets { display: flex; gap: var(--space-1); flex-wrap: wrap; }
  .capture-targets button { min-block-size: var(--control-sm); padding-inline: var(--space-2); color: inherit; font: inherit; background: var(--surface-raised); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-md); }
  .capture-targets button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  .capture-targets [aria-disabled="true"] { opacity: var(--opacity-disabled); }
  .capture-feedback { margin: 0; color: var(--text-secondary); font-size: var(--code-text-meta); }
  .capture-feedback[role="alert"] { color: var(--status-down-text); }
  .area { flex: 1; min-block-size: 8rem; background: var(--surface-sunken); border: var(--border-thin) solid var(--code-line); }
  .notice { margin: 0; padding: var(--space-3); color: var(--text-secondary); font-size: var(--code-text-body); }
  .notice p { margin-block: 0 var(--space-2); }
</style>
