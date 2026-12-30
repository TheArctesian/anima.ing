<script lang="ts">
  import { version } from '$app/environment';
  import { capabilities } from '$lib/platform/platform';
  import { isMobile } from '$lib/platform/mobile';
  import type { SessionsApi } from '../api';
  import type { SessionEnding } from '../ending';
  import { checkLink, linkRefusalText, openLink } from '../screen/remote/links';
  import type { ScreenHooks, ScreenOpener, TerminalScreen } from '../screen/screen';
  import type { CellSize } from '../tunnel/terminal/codec';
  import { NO_CLIPBOARD, clipboardRules } from './clipboard/clipboard';
  import { displayInput, type Size } from './display';
  import FilesPanel from '../files/FilesPanel.svelte';
  import EndedPanel from './EndedPanel.svelte';
  import HostKeyModal from './hostkey/HostKeyModal.svelte';
  import KeysMenu from './menu/KeysMenu.svelte';
  import SessionTools from './menu/SessionTools.svelte';
  import { KEY_SEQUENCES, type KeySequence } from './menu/sequences';
  import FindBar from './pane/FindBar.svelte';
  import LinkConfirm from './pane/LinkConfirm.svelte';
  import Notice from './pane/Notice.svelte';
  import { detailsText } from './details/details';
  import { autoReconnect } from './reconnect/auto.svelte';
  import { triesNote } from './reconnect/series';
  import { SessionConnection, progressOf, type Stage } from './session.svelte';
  import type { SessionStart } from './start';
  import ConnectionPanel from './steps/ConnectionPanel.svelte';
  import { playStartFeedback } from './steps/feedback.svelte';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';
  import { NO_LATCH, latched, toggled, withLatch, type Latch } from './phone/keys';
  import PhoneKeys from './phone/PhoneKeys.svelte';
  import PhoneSessionBar from './phone/PhoneSessionBar.svelte';
  import './phone/session.css';

  interface Props {
    device: { readonly id: string; readonly name: string };
    /** Starts a session on `device` with a new ticket; see `sessionStart` in `./start`. */
    start: SessionStart;
    api: Pick<SessionsApi, 'endSession' | 'testConnection' | 'acceptHostKey'>;
    /** The screen factory: opens the xterm.js terminal in the pane. Production passes `openScreen` from `../screen/screen`. */
    openScreen: ScreenOpener;
    /** The pane is on screen (its tab is selected). */
    visible: boolean;
    /** The pane should take the keyboard (its tab is selected and the app has focus). */
    focused: boolean;
    /** Hears the final ending of each attempt (after `endSession` answered, D-4). */
    onended?: (ending: SessionEnding) => void;
    /** Hears the remote shell's window title, cleaned (K4 §8.7); `''` when a session starts or ends. */
    onretitle?: (title: string) => void;
    /** Shows the pages and keeps this session open (D-11); the phone layout's back button. */
    onback?: () => void;
  }

  const { device, start, api, openScreen, visible, focused, onended, onretitle, onback }: Props = $props();
  const COPY_FAILED = 'Could not copy to your clipboard.';
  const PASTE_FAILED = 'Could not read your clipboard. Allow access, or paste with the keyboard.';
  const OVERFLOW = 'Some output was skipped. Press Ctrl+L to redraw.';
  /** The size of the first `resize` when the pane could not be fitted yet (a hidden pane); a fit corrects it. */
  const UNFITTED: CellSize = { cols: 80, rows: 24 };

  // The screen and the pane size are read in event handlers only, so they are plain variables, not state.
  let screen: TerminalScreen | undefined;
  let paneSize: Size | undefined;
  const connection = new SessionConnection(
    (display, events) => start(display, { ...events, size: () => screen?.size() ?? UNFITTED, onbytes: (bytes) => screen?.write(bytes) }),
    { endSession: (id) => api.endSession(id) },
    (ending) => {
      onretitle?.('');
      onended?.(ending);
    },
  );
  let notice: string | undefined = $state();
  let dismissed: Stage | undefined = $state.raw();
  let finding = $state(false);
  let filing = $state(false);
  /** An address the device asked to open, waiting for the operator's confirmation (K4 §8.7). */
  let confirming: string | undefined = $state();
  const phone = $derived(phoneLayout());
  /** Ctrl and Alt of the phone's key row, latched for the next key (RA-050). */
  let latch: Latch = $state(NO_LATCH);

  const stage = $derived(connection.stage);
  const ready = $derived(connection.ready);
  /** Each try opens a new shell, as Reconnect does (RA-054). */
  const tries = autoReconnect(connection, { phone: capabilities().deviceLink && isMobile(navigator), visible: () => visible, reconnect });
  playStartFeedback(() => progressOf(connection.stage));
  /** What this attempt may do with the clipboard, from the policy read at its start (RA-033). */
  const rules = $derived(stage.kind === 'open' ? clipboardRules(stage.policy) : NO_CLIPBOARD);
  /** The parent gives this pane the keyboard; the terminal then takes the focus (D-8). */
  const wanted = $derived(visible && focused && ready);
  // A hidden tab's warning waits until its tab is shown, so it never covers or traps another tab (SEC-007).
  const hostKeyOpen = $derived(visible && stage.kind === 'ended' && stage.hostKeyChanged && dismissed !== stage);

  const hooks: ScreenHooks = {
    oninput: (bytes) => {
      connection.tunnel?.send(withLatch(bytes, latch));
      if (latched(latch)) latch = NO_LATCH;
    },
    onresize: (size) => connection.tunnel?.resize(size),
    ontitle: (title) => onretitle?.(title),
    oncopy: (text) => copyToSystem(text),
    allows: () => rules,
    onfind: () => (finding = true),
    onoverflow: () => (notice = OVERFLOW),
    onlink: (address) => {
      const check = checkLink(address);
      confirming = check.ok ? check.address : undefined;
      if (!check.ok) notice = linkRefusalText(check.reason);
    },
  };

  function connect(css: Size) {
    const display = displayInput(css, window.devicePixelRatio, Intl.DateTimeFormat().resolvedOptions().timeZone);
    void connection.connect(display);
  }

  function reconnect() {
    dismissed = stage;
    notice = undefined;
    screen?.reset();
    connect(paneSize ?? { width: 0, height: 0 });
  }

  function copyToSystem(text: string) {
    navigator.clipboard.writeText(text).catch(() => {
      notice = COPY_FAILED;
    });
  }

  function sendKeys(sequence: KeySequence) {
    connection.tunnel?.send(sequence.bytes);
    screen?.focus();
  }

  async function pasteFromClipboard() {
    const tunnel = connection.tunnel;
    const terminal = screen;
    if (!wanted || !tunnel || !terminal || !rules.paste) return;
    const text = await navigator.clipboard?.readText().catch(() => undefined);
    // The permission prompt can outlive the shell that requested the paste.
    if (!wanted || connection.tunnel !== tunnel || screen !== terminal || !rules.paste) return;
    if (text === undefined) notice = PASTE_FAILED;
    else {
      terminal.paste(text);
      terminal.focus();
    }
  }

  function closeFind() {
    finding = false;
    screen?.clearFind();
    screen?.focus();
  }

  function openConfirmed(address: string) {
    confirming = undefined;
    openLink(address);
  }

  /**
   * The terminal in the pane, and its size: the first measure opens the terminal, then starts the session at that
   * fit (D-7); later measures refit it, and the terminal reports a changed size in cells.
   */
  function attachPane(element: HTMLElement) {
    let live = true;
    const begin = async (css: Size) => {
      const opened = await openScreen(element, hooks);
      if (!live) {
        opened.dispose();
        return;
      }
      screen = opened;
      connect(css);
    };
    const observer = new ResizeObserver((entries) => {
      const box = entries.at(-1)?.contentRect;
      if (box === undefined) return;
      const first = paneSize === undefined;
      paneSize = { width: box.width, height: box.height };
      if (first) void begin(paneSize);
      else screen?.fit();
    });
    observer.observe(element);
    return () => {
      live = false;
      observer.disconnect();
      screen?.dispose();
      screen = undefined;
    };
  }

  // The terminal owns its keyboard (a hidden text field); it holds the focus only while the pane is shown, the app
  // has the focus and the socket is open (D-8).
  // File access and latched modifiers belong to one shell. Reconnect starts a new one (C-3, RA-050).
  $effect(() => {
    if (!ready) {
      filing = false;
      latch = NO_LATCH;
    }
    if (wanted) screen?.focus();
    else screen?.blur();
  });

  $effect(() => () => connection.close());
</script>

<section class="session" class:phone-session={phone} hidden={!visible} aria-label="SSH session on {device.name}">
  <div class="toolbar">
    {#if finding && ready}
      <div class="cover search-cover">
        <FindBar onclear={() => screen?.clearFind()} onfind={(text, backwards, incremental) => screen?.find(text, backwards, incremental) ?? false} onclose={closeFind} />
      </div>
    {:else if phone}
      <PhoneSessionBar name={device.name} {ready} onback={() => onback?.()} onhidekeyboard={() => screen?.blur()}>
        {#snippet menu()}
          <KeysMenu phone disabled={!ready} entries={KEY_SEQUENCES} onkeys={sendKeys} onpaste={pasteFromClipboard} pasteOff={rules.pasteOff} />
        {/snippet}
      </PhoneSessionBar>
    {:else}
      <SessionTools
        name={device.name}
        {ready}
        {filing}
        policy={rules.notice}
        onkeys={sendKeys}
        onpaste={pasteFromClipboard}
        pasteOff={rules.pasteOff}
        onfind={() => (finding = true)}
        onfiles={() => (filing = !filing)}
      />
    {/if}
    <!-- Find and notices lie over the toolbar row, which has a fixed height, so the terminal never moves or resizes for them (MOT-007, UI-009). -->
    {#if !(finding && ready) && notice !== undefined}
      <div class="cover">
        <Notice text={notice} ondismiss={() => (notice = undefined)} />
      </div>
    {/if}
  </div>
  <div class="stage">
    <!-- Before the pane in the DOM so Tab reaches it (the terminal keeps Tab); `order` keeps it on the right. -->
    {#if filing && stage.kind === 'open' && ready}<FilesPanel sessionId={stage.sessionId} />{/if}
    <!-- The terminal draws here; its own hidden text field takes the keyboard (D-8). -->
    <div class="pane" inert={!ready} role="group" aria-label="Terminal of {device.name}" {@attach attachPane}></div>
    {#if !ready}
      <ConnectionPanel progress={progressOf(stage)} deviceName={device.name} note={triesNote(tries.current)}>
        {#snippet end(underSteps)}
          {#if stage.kind === 'ending' || stage.kind === 'ended'}
            <EndedPanel
              ending={stage.ending}
              settled={stage.kind === 'ended'}
              reconnecting={tries.current.reconnecting}
              onreconnect={reconnect}
              {underSteps}
              details={(at) => detailsText({ protocol: 'SSH', ending: stage.ending, at }, version)}
            />
          {/if}
        {/snippet}
      </ConnectionPanel>
    {/if}
  </div>
  {#if phone}
    <PhoneKeys
      disabled={!ready}
      {latch}
      ontoggle={(modifier) => (latch = toggled(latch, modifier))}
      onkeys={(bytes) => connection.tunnel?.send(bytes)}
    />
  {/if}
</section>

<LinkConfirm address={confirming} onopen={openConfirmed} oncancel={() => (confirming = undefined)} />

{#if hostKeyOpen}
  <HostKeyModal {device} {api} onclose={() => (dismissed = stage)} onreconnect={reconnect} />
{/if}

<style>
  .session {
    container: ssh-session / inline-size;
    display: flex;
    font-family: var(--font-ui);
    flex-direction: column;
    block-size: 100%;
    min-block-size: 0;
    min-inline-size: 0;
    background: var(--surface-base);
    color: var(--text);
  }

  .session[hidden] {
    display: none;
  }

  /*
   * Solid and above the display, never over it (MAT-008). A token line height, not `normal`, so the bar is as tall
   * before the bundled fonts load as after; with `normal` it grew 6 px when they did (MOT-007, R2).
   */
  .toolbar {
    position: relative;
    box-sizing: border-box;
    display: flex;
    block-size: calc(var(--target-min-desktop) + 2 * var(--space-2) + var(--border-thin));
    line-height: var(--leading-normal);
    flex: none;
    align-items: center;
    gap: var(--space-3);
    min-inline-size: 0;
    padding: var(--space-2) var(--space-3);
    border-bottom: var(--border-thin) solid var(--border-strong);
    background: var(--surface-raised);
  }

  /* Lies over the whole toolbar row, bounded by `inset: 0` (the toolbar itself is not clipped, so the Keys menu can reach out of it): the find bar, or a one-line message with a way to dismiss it. */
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

  .toolbar .search-cover {
    padding: 0 var(--space-1);
  }

  /* Reserve both rows before opening Find so the terminal keeps its dimensions. */
  @container ssh-session (max-width: 17rem) {
    .session:not(.phone-session) .toolbar {
      block-size: max(var(--space-12), calc(2 * var(--target-min-touch) + var(--space-1) + var(--border-thin)));
      padding: var(--border-thin) var(--space-1);
    }
  }

  .stage {
    position: relative;
    display: flex;
    flex: 1;
    min-block-size: 0;
  }

  /* The pane's size comes from the layout only, never from the terminal inside it, so a fit cannot loop (D-7). */
  .pane {
    position: relative;
    flex: 1;
    min-inline-size: 0;
    box-sizing: border-box;
    overflow: hidden;
    /* Wider than the focus ring, so the ring never covers a glyph in column 0 or row 0 (UI-009, MAT-008). The fit add-on measures inside it. */
    padding: var(--space-1);
  }

  /*
   * The terminal is never animated, transformed, filtered or covered by a material (MAT-008). The ring is drawn
   * after it, over its edge, without taking pointer input (UI-009, UI-012).
   */
  .pane:focus-within::after {
    content: '';
    position: absolute;
    inset: 0;
    pointer-events: none;
    box-shadow: inset 0 0 0 var(--border-focus) var(--accent);
  }
</style>
