<script lang="ts">
  import '../menu/vnc-input.css';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import type { NoticeAction } from '../clipboard/notice.svelte';
  import { KEY_COMBINATIONS, type KeyCombination } from '../guacamole/keys';
  import KeysMenu from '../menu/KeysMenu.svelte';
  import type { DisplayChoices, SessionTunnel } from '../../tunnel/guacamole/tunnel';
  import Notice from '../pane/Notice.svelte';
  import { SessionQuality, type QualitySession } from './quality/quality.svelte';
  import QualityButton from './quality/QualityButton.svelte';
  import { showQuality } from './quality/shown.svelte';
  import { useQualityPort } from '../../quality/api';
  import TouchText from './touch/TouchText.svelte';

  interface Props {
    deviceName: string;
    onback?: (() => void) | undefined;
    /** One slim bar under the display on a touch screen: no device name or policy line, so the display keeps the height. */
    docked?: boolean;
    /** The client that the bar's text field types to, on a touch screen; no field without it. */
    typing?: SessionTunnel['client'] | undefined;
    /** The session is connected, so the Keys menu may send. */
    ready: boolean;
    /** The pane is on screen, so the notices of its quality may show as a toast. */
    visible: boolean;
    /** The clipboard policy notice (RA-033), shown while connected. */
    policy: string | undefined;
    /** Why "Paste" is off, if it is. */
    pasteOff: string | undefined;
    /** A one-line message over the row, with a way to dismiss it. */
    notice: string | undefined;
    /** A button on the notice: Copy, after the system clipboard refused a copy of the device (TRL-039). */
    noticeAction?: NoticeAction | undefined;
    fit?: {
      fit(): void;
      zoomed(): boolean;
      toggleWidthFit(): void;
      fittedWidth(): boolean;
    } | undefined;
    touchFit?: boolean;
    vnc: boolean;
    displays?: DisplayChoices | undefined;
    switching?: boolean;
    selectDisplay: (id: string) => void;
    onkeys: ((combination: KeyCombination) => void) | undefined;
    onopenviewer?: ((button: HTMLElement) => void) | undefined;
    onpaste: () => void;
    ondismiss: () => void;
    /** The open session, for its quality numbers (RA-067) and the toast of their notices (RA-070, TRL-005). */
    session?: QualitySession | undefined;
  }

  const { deviceName, onback, docked = false, typing, ready, visible, policy, pasteOff, notice, noticeAction, fit, touchFit = false, vnc, displays, switching = false, selectDisplay, onkeys, onopenviewer, onpaste, ondismiss, session }: Props = $props();
  const quality = new SessionQuality();
  const port = useQualityPort();
  // The stage of a session changes often; the quality follows only a new session or a new tunnel.
  const sessionId = $derived(session?.sessionId);
  const feed = $derived(session?.tunnel.quality);
  $effect(() => (sessionId === undefined ? undefined : quality.follow({ sessionId, tunnel: { quality: feed } }, port)));
  $effect(() => (visible && sessionId !== undefined ? showQuality(quality) : undefined));
</script>

{#snippet shortcuts()}
  {#if onkeys !== undefined}<KeysMenu keyboard={vnc} {docked} disabled={!ready} entries={KEY_COMBINATIONS} {onkeys} {onpaste} {pasteOff} />{/if}
{/snippet}

<div class="toolbar" class:docked data-vnc-tools={vnc || undefined}>
  {#if onback !== undefined}
    <button type="button" aria-label="Back to app" onclick={onback}><Icon name="carbon:chevron-left" /></button>
  {/if}
  {#if !docked}{@render shortcuts()}{/if}
  {#if onopenviewer !== undefined}
    <button type="button" aria-label="Open view-only session" title="Open view-only session" onclick={(event) => onopenviewer?.(event.currentTarget)}>
      <Icon name="carbon:screen" />
    </button>
  {/if}
  {#if ready && fit !== undefined}
    {#if touchFit}
      <button type="button" onclick={fit.fit} disabled={!fit.zoomed()} aria-label="Fit" title="Fit">
        <Icon name="carbon:fit-to-screen" />
      </button>
    {:else if vnc}
      <button class="fit" type="button" aria-label="Fit width" onclick={fit.toggleWidthFit} aria-pressed={fit.fittedWidth()} title={fit.fittedWidth() ? 'Option-scroll to pan' : 'Fit width'}>
        <span class="fit-label">Fit width</span>
        <span class="fit-icon"><Icon name="carbon:fit-to-width" /></span>
      </button>
    {/if}
  {/if}
  {#if ready && displays !== undefined && displays.monitors.length > 1}
    {#if docked}
      <div class="picker">
        <span><Icon name="carbon:split-screen" /></span>
        <select aria-label="Displays" value={displays.active} disabled={switching} onchange={(event) => selectDisplay(event.currentTarget.value)}>
          <option value="all">All displays</option>
          {#each displays.monitors as id, index (id)}
            <option value={id}>Display {index + 1}</option>
          {/each}
        </select>
      </div>
    {:else}
      <div class="displays" role="group" aria-label="Displays">
        <button type="button" aria-label="All displays" aria-pressed={displays.active === 'all'} disabled={switching} onclick={() => selectDisplay('all')}>All</button>
        {#each displays.monitors as id, index (id)}
          <button type="button" class="monitor" aria-label="Display {index + 1}" aria-pressed={displays.active === id} disabled={switching} onclick={() => selectDisplay(id)}>
            <span aria-hidden="true">{index + 1}</span>
          </button>
        {/each}
      </div>
    {/if}
  {:else if ready && vnc && !docked && !displays?.monitors.length}
    <span class="display-status" title="The remote session did not report its monitor layout.">Display layout unavailable</span>
  {/if}
  {#if docked}{@render shortcuts()}{/if}
  {#if typing !== undefined}<TouchText client={typing} />{/if}
  {#if !docked && session !== undefined}<QualityButton {quality} />{/if}
  {#if !docked}<span class="device">{deviceName}</span>{/if}
  {#if !docked && ready && policy !== undefined}<span class="policy" data-policy title={policy}>{policy}</span>{/if}
  <!-- A clipboard notice lies over the toolbar row, which has a fixed height, so the display never moves for them (MOT-007). -->
  {#if notice !== undefined}
    <div class="cover">
      <Notice text={notice} {ondismiss}>
        {#snippet actions()}
          {#if noticeAction !== undefined}
            <button type="button" onclick={noticeAction.run} {@attach press()}>{noticeAction.label}</button>
          {/if}
        {/snippet}
      </Notice>
    </div>
  {/if}
</div>

<style>
  /* Solid and above the display, never over it (MAT-008); a fixed height, so nothing in it moves the display (MOT-007). */
  .toolbar {
    position: relative;
    container: remote-bar / inline-size;
    box-sizing: border-box;
    display: flex;
    block-size: calc(var(--target-min-desktop) + 2 * var(--space-2) + var(--border-thin));
    line-height: var(--leading-normal);
    flex: none;
    align-items: center;
    gap: clamp(var(--border-thin), 1.5%, var(--space-3));
    min-inline-size: 0;
    padding: var(--space-2) min(2%, var(--space-3));
    border-bottom: var(--border-thin) solid var(--border-strong);
    background: var(--surface-raised);
  }

  .toolbar.docked {
    block-size: var(--space-12);
    gap: min(4px, var(--space-1));
    padding: 0 min(4px, var(--space-1));
    border-block-start: var(--border-thin) solid var(--border-subtle);
    border-block-end: 0;
  }

  .toolbar.docked[data-vnc-tools] {
    block-size: calc(var(--target-min-touch) + 4px);
    gap: 0;
    /* Reserve six touch targets and the Back gap before adding outer space. */
    padding-inline: clamp(0px, 50% - 3 * var(--target-min-touch) - 4px, 8px);
    border-block-start: 0;
    background: var(--surface-base);
    border-block-end: 0;
  }

  button,
  select {
    min-block-size: var(--remote-target, var(--target-min-touch));
    min-inline-size: var(--target-min-touch);
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background-color: var(--surface-base);
    color: var(--text);
  }

  .docked > button {
    flex: none;
    inline-size: var(--target-min-touch);
    padding-inline: 0;
  }

  .picker {
    position: relative;
    flex: 1;
    min-inline-size: var(--target-min-touch);
  }

  .picker span { display: none; }
  .picker select { box-sizing: border-box; inline-size: 100%; }

  /* Retain the native picker and its option names when the label cannot fit. */
  @container remote-bar (max-width: 32rem) {
    .picker {
      flex: none;
      inline-size: var(--target-min-touch);
    }

    .picker span {
      display: grid;
      place-items: center;
      position: absolute;
      inset: 0;
      pointer-events: none;
    }

    .picker select {
      padding: 0;
      background-image: none;
      color: transparent;
    }

    .picker option { color: var(--text); }
    .picker:has(:disabled) span { opacity: var(--opacity-disabled); }
  }

  .fit-icon { display: none; }

  @container remote-bar (max-width: 24rem) {
    .fit-label { display: none; }

    /* Keep the connection and clipboard details available to assistive technology. */
    .display-status,
    .device,
    .policy {
      position: absolute;
      inline-size: 1px;
      block-size: 1px;
      clip-path: inset(50%);
    }

    .fit-icon {
      display: grid;
      place-items: center;
    }

    button {
      padding-inline: 0;
      inline-size: var(--target-min-touch);
    }
  }

  .fit[aria-pressed="true"] {
    background: var(--surface-hover);
  }

  select { padding-inline-end: calc(var(--select-chevron-room) + var(--space-1)); }

  button:disabled,
  select:disabled { opacity: var(--opacity-disabled); }

  .displays {
    display: flex;
    flex: 0 1 auto;
    align-items: center;
    max-inline-size: 50%;
    min-inline-size: 0;
    overflow-x: auto;
    scrollbar-width: none;
    border-radius: var(--radius-md);
    background: var(--surface-base);
    font-family: var(--font-mono);
  }

  .displays button {
    flex: none;
    min-block-size: var(--target-min-desktop);
    min-inline-size: var(--target-min-desktop);
    font: inherit;
    border: 0;
    background: transparent;
    color: var(--text-secondary);
  }

  .displays button:hover,
  .displays button[aria-pressed="true"] {
    background: var(--surface-hover);
    color: var(--text);
  }

  .displays button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--border-focus));
  }

  .monitor {
    position: relative;
  }

  .monitor[aria-pressed="true"] span { visibility: hidden; }

  .monitor[aria-pressed="true"]::after {
    position: absolute;
    inset: 0;
    margin: auto;
    inline-size: var(--space-3);
    block-size: var(--space-3);
    border-radius: 50%;
    background: currentColor;
    content: '';
  }

  .display-status {
    min-inline-size: 0;
    overflow: hidden;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .cover {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-inline-size: 0;
    padding: var(--space-2) var(--space-3);
    background: var(--surface-raised);
  }

  /* The bar never sets the pane's width: the name and the policy give way first (UI-009). */
  .device,
  .policy {
    min-inline-size: 0;
    overflow: hidden;
    font-size: var(--text-sm);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .device {
    font-family: var(--font-mono);
  }

  .policy {
    flex: 1;
    color: var(--text-secondary);
  }
</style>
