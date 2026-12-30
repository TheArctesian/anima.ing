<script lang="ts">
  import { untrack } from 'svelte';
  import { version } from '$app/environment';
  import { capabilities } from '$lib/platform/platform';
  import { isMobile } from '$lib/platform/mobile';
  import type { OperatingSystem } from '$lib/hub/generated/graphql';
  import type { RemoteProtocol, SessionsApi } from '../../api';
  import type { SessionEnding } from '../../ending';
  import type { GuacamoleState, SessionTunnel } from '../../tunnel/guacamole/tunnel';
  import { displayInput, RDP_SMALLEST, type Size } from '../display';
  import EndedPanel from '../EndedPanel.svelte';
  import { keyRoute, sendCombination } from '../guacamole/input';
  import CertificateModal from '../certificate/CertificateModal.svelte';
  import CredentialPrompt from '../credentials/CredentialPrompt.svelte';
  import { keyFilter, type KeyCombination, type KeyFilter } from '../guacamole/keys';
  import { REMOTE_CONFLICT, SessionConnection, progressOf, type Stage } from '../session.svelte';
  import type { RemoteStart } from '../start';
  import { clipboardRules, NO_CLIPBOARD } from '../clipboard/clipboard';
  import { ClipboardNotice } from '../clipboard/notice.svelte';
  import { remoteClipboard } from '../clipboard/remote';
  import { detailsText } from '../details/details';
  import NoPicture from '../opening/NoPicture.svelte';
  import OwnScreen from '../own-screen/OwnScreen.svelte';
  import { remoteStarts } from '../reconnect/remote.svelte';
  import { triesNote } from '../reconnect/series';
  import type { WindowClaims } from '../windows/claims';
  import ConnectionPanel from '../steps/ConnectionPanel.svelte';
  import { playStartFeedback } from '../steps/feedback.svelte';
  import { displayScale, fillDisplay } from './fit';
  import { lastFrame } from './frame/frame';
  import LastFrame from './frame/LastFrame.svelte';
  import { followPixelRatio, PANE_TIMER, remotePane, type RemotePane } from './pane';
  import { gatewayAsk, PROMPT_CANCELLED, PROMPT_REFUSED } from './prompt';
  import { sizeRequest } from './quality/size';
  import RemoteToolbar from './RemoteToolbar.svelte';
  import RemoteDisplay from './RemoteDisplay.svelte';
  import NativePicture from './native/NativePicture.svelte';

  type Client = SessionTunnel['client'];

  interface Props {
    /** `os` picks the text of a refused Linux VNC password (LVS-009). */
    device: { readonly id: string; readonly name: string; readonly os?: OperatingSystem | undefined };
    protocol: RemoteProtocol;
    viewOnly?: boolean;
    onopenviewer?: ((button: HTMLElement) => void) | undefined;
    /** Starts a session on `device` with a new ticket; see `sessionStart(...).remote(protocol)` in `../start`. */
    start: RemoteStart;
    api: Pick<SessionsApi, 'endSession' | 'setCredential' | 'testConnection' | 'acceptServerCertificate'>;
    /** The pane is on screen (its tab is selected). */
    visible: boolean;
    /** The pane should take the keyboard (its tab is selected and the app has focus). */
    focused: boolean;
    onback?: (() => void) | undefined;
    /** Hears the final ending of each attempt (after `endSession` answered, D-4). */
    onended?: (ending: SessionEnding) => void;
    /** Hears the client of each opened tunnel before the gateway's first frame; the function it returns runs when that tunnel goes. */
    onclient?: (client: Client) => (() => void) | undefined;
    /** Says whether the device is the computer that the desktop app runs on; the tab then asks first (TRL-008). */
    ownScreen?: ((deviceId: string) => Promise<boolean>) | undefined;
    /** The sessions of this window, which a newer window takes (RA-060); absent where one window holds each session. */
    claims?: WindowClaims | undefined;
  }

  const { device, protocol, viewOnly = false, onopenviewer, start, api, visible, focused, onback, onended, onclient, ownScreen, claims }: Props = $props();

  const connection = new SessionConnection<SessionTunnel, GuacamoleState>(
    (display, events) => start(display, events, device.os === 'MACOS'),
    { endSession: (id) => api.endSession(id) },
    (ending) => onended?.(ending),
    untrack(() => ({ conflict: REMOTE_CONFLICT[protocol], target: { protocol, os: device.os } })),
  );
  let pane: RemotePane | undefined;
  /** The remote size the open tunnel started with, in device pixels. */
  let startedAt: Size = { width: 0, height: 0 };
  let paneElement: HTMLElement | undefined = $state();
  /** The pane's size in CSS px; read by the display scale, so it is state. */
  let paneSize: Size | undefined = $state();
  /** The remote display's own size, as the gateway last set it. */
  let remote: Size = $state({ width: 0, height: 0 });
  /** What the device holds and which keys reach it, for the open tunnel; the paste reads it too. */
  let filter: KeyFilter = keyFilter({ paste: false });
  const notice = new ClipboardNotice();
  /** Whether the keyboard focus is inside the pane, and the window has it (D-8). */
  let paneHasFocus = $state(false);
  /** `devicePixelRatio`, followed as state so the display scale and the RDP size follow a monitor change. */
  let pixelRatio = $state(window.devicePixelRatio);

  /** The `required` instruction the operator answered; it asks nothing more (GW-015). */
  let answered: readonly string[] | undefined = $state.raw();
  /** The ended attempt whose certificate warning was closed or answered. */
  let dismissed: Stage<SessionTunnel, GuacamoleState> | undefined = $state.raw();

  const mobile = capabilities().deviceLink && isMobile(navigator);
  let displayView: RemoteDisplay | undefined = $state();
  const stage = $derived(connection.stage);
  const client = $derived(connection.tunnel?.client);
  const screen = $derived(connection.tunnel?.screen);
  const ready = $derived(connection.ready);
  const starts = untrack(() => {
    const own = ownScreen === undefined ? undefined : () => ownScreen(device.id);
    const claim = viewOnly || claims === undefined ? undefined : { claims, session: `${device.id} ${protocol}` };
    return remoteStarts(connection, { display: () => displayFor(paneSize ?? { width: 0, height: 0 }), visible: () => visible, phone: mobile, vnc: protocol === 'VNC', ownScreen: own, claim });
  });
  const clipboard = remoteClipboard({
    client: () => (viewOnly || !ready ? undefined : client),
    rules: () => rules,
    keys: () => ({ held: filter.held, macVnc: protocol === 'VNC' && device.os === 'MACOS' }),
    notice,
    refocus: () => paneElement?.focus({ preventScroll: true }),
  });
  playStartFeedback(() => progressOf(connection.stage));
  const displayState = $derived(protocol === 'VNC' && stage.kind === 'open' ? stage.state : undefined);
  const rules = $derived(!viewOnly && stage.kind === 'open' ? clipboardRules(stage.policy) : NO_CLIPBOARD);
  const ask = $derived(gatewayAsk(protocol, stage.kind === 'open' ? stage.state.required : undefined, answered));
  /** The parent gives this pane the keyboard, unless the sign-in prompt has it; the pane then takes the focus. */
  const wanted = $derived(!viewOnly && visible && focused && ready && ask.kind !== 'ask');
  /** The sign-in prompt to show, at most one; a hidden tab shows none. */
  const prompts = $derived(visible && ask.kind === 'ask' && client !== undefined ? [{ ...ask, client }] : []);
  // A hidden tab's prompt or warning waits until its tab is shown, so it never covers or traps another tab (SEC-007).
  const certificateOpen = $derived(visible && stage.kind === 'ended' && stage.certificateChanged && dismissed !== stage);
  /** Keys are sent only while the focus is really in the pane, so no key is held when it leaves (D-8). */
  const bound = $derived(wanted && paneHasFocus);
  const scale = $derived(onback ? fillDisplay(remote, paneSize ?? remote) : displayScale(protocol, remote, paneSize ?? remote, pixelRatio));

  function displayFor(css: Size) {
    const display = displayInput(css, window.devicePixelRatio, Intl.DateTimeFormat().resolvedOptions().timeZone, protocol === 'RDP' ? RDP_SMALLEST : undefined);
    startedAt = { width: display.widthPx, height: display.heightPx };
    return display;
  }

  /** The last picture of the display that went; shown under the steps and the end panel while no display is (RA-088). */
  let frame: HTMLCanvasElement | undefined = $state.raw();

  /** The ended panel, so that the certificate warning gives focus back to its button. */
  let ended: EndedPanel | undefined = $state();

  function reconnect() {
    dismissed = stage;
    notice.dismiss();
    starts.connect();
  }

  function sendKeys(combination: KeyCombination) {
    if (client !== undefined) sendCombination(client, combination);
    paneElement?.focus({ preventScroll: true });
  }

  /** The pane's keyboard, focus and size: the first measure starts the session, later ones resize it (D-5). */
  function attachPane(element: HTMLElement) {
    paneElement = element;
    const attached = remotePane(element, {
      focus: (inside) => {
        // Chromium fires `focusout` while Svelte removes the pane, inside its block effect, where a tracked state
        // write is forbidden (`state_unsafe_mutation`); this handler reads nothing, so the write is untracked.
        untrack(() => {
          paneHasFocus = inside;
        });
      },
      measured: (css) => {
        const first = paneSize === undefined;
        paneSize = css;
        if (first) starts.begin();
      },
      timer: PANE_TIMER,
    });
    pane = attached;
    return () => {
      attached.stop();
      pane = undefined;
    };
  }

  // Each open tunnel gets a key filter for its policy, its clipboard and display hooks and a size sender.
  $effect(() => {
    if (client === undefined) return;
    const target = client;
    const allowed = untrack(() => rules);
    filter = keyFilter({ paste: allowed.paste });
    const display = target.getDisplay();
    remote = { width: display.getWidth(), height: display.getHeight() };
    display.onresize = (width, height) => {
      remote = { width, height };
    };
    // Text the gateway sends while copy is off, or while the pane is not bound, is dropped: a background session
    // never writes the system clipboard (RA-033, D-8).
    const stopCopies = clipboard.follow(target, () => allowed.copy && bound);
    const gone = untrack(() => onclient?.(target));
    const quality = untrack(() => connection.tunnel?.quality);
    const sizes = viewOnly ? undefined : pane?.sendSizes(sizeRequest(target, protocol, quality), startedAt, protocol === 'RDP' ? RDP_SMALLEST : undefined);
    return () => {
      // The tunnel goes when its stage leaves `open`; its display still holds the last picture it drew.
      frame = lastFrame(display) ?? frame;
      sizes?.();
      gone?.();
      display.onresize = null;
      stopCopies();
    };
  });

  $effect(() =>
    followPixelRatio((ratio) => {
      pixelRatio = ratio;
      pane?.remeasure();
    }),
  );

  $effect(() => {
    if (wanted) paneElement?.focus({ preventScroll: true });
  });

  // The keyboard is bound only while the pane is visible, focused and ready and holds the DOM focus; never to the
  // document (D-8). Unbinding releases every held key on the device.
  $effect(() => {
    if (!bound || client === undefined || pane === undefined) return;
    const keyboard = pane.keyboard;
    keyboard.bind(clipboard.watchKeys(client, keyRoute(client, filter)));
    return () => {
      keyboard.unbind();
      // Out of the pane, the person can copy on this computer (TRL-031).
      clipboard.left();
    };
  });

  // A `required` the prompt cannot answer would leave the gateway waiting: end the session (it fails closed).
  $effect(() => {
    if (ask.kind === 'refuse') connection.stop(PROMPT_REFUSED);
  });

  $effect(() => () => {
    connection.close();
  });
</script>

{#snippet toolbar()}
  <RemoteToolbar
    deviceName={device.name}
    {onback}
    docked={onback !== undefined}
    typing={!viewOnly && mobile && ready && visible && ask.kind !== 'ask' ? client : undefined}
    {ready}
    {visible}
    policy={viewOnly ? 'View only' : rules.notice}
    pasteOff={rules.pasteOff}
    {onopenviewer}
    notice={notice.text}
    noticeAction={notice.action}
    fit={displayView ?? undefined}
    touchFit={mobile}
    vnc={protocol === 'VNC'}
    displays={displayState?.displays}
    switching={displayState?.displayPending ?? false}
    selectDisplay={(id) => connection.tunnel?.selectDisplay?.(id)}
    onkeys={viewOnly ? undefined : sendKeys}
    onpaste={clipboard.pasteFromSystem}
    ondismiss={notice.dismiss}
    session={stage.kind === 'open' ? stage : undefined}
  />
{/snippet}

<!-- On a touch screen (Back is given) the bar is under the display, where the thumbs and the keyboard are. -->
<section class="session" hidden={!visible} aria-label="{protocol} session on {device.name}">
  {#if onback === undefined}{@render toolbar()}{/if}
  <div class="stage">
    <!-- The keyboard listens here only; menus, panels and modals are outside it (D-8). -->
    <!-- Focusable because the remote desktop takes the keyboard as a text field does (D-8). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div
      class="pane"
      class:touch={mobile && ready}
      role="application"
      aria-label="Remote display of {device.name}"
      tabindex="0"
      onpaste={clipboard.paste}
      {@attach attachPane}
    >
      {#if ready && screen !== undefined}
        <NativePicture {screen} />
      {:else if ready && client !== undefined}
        <RemoteDisplay bind:this={displayView} {client} pane={paneElement} paneSize={paneSize ?? remote} fitKey={displayState?.displays} {remote} {scale} {mobile} centered={protocol === 'VNC'} {viewOnly} interactive={visible && ask.kind !== 'ask' && displayState?.displayPending !== true} />
      {/if}
    </div>
    {#if !ready && frame !== undefined}<LastFrame {frame} />{/if}
    {#if starts.asking}
      <OwnScreen deviceName={device.name} onconnect={starts.agree} />
    {:else if !ready}
      <ConnectionPanel progress={progressOf(stage)} deviceName={device.name} see={frame !== undefined} display note={triesNote(starts.tries)}>
        {#snippet noPicture()}<NoPicture deviceName={device.name} onreconnect={starts.restart} />{/snippet}
        {#snippet end(underSteps)}
          {#if stage.kind === 'ending' || stage.kind === 'ended'}
            {@const changed = stage.kind === 'ended' && stage.certificateChanged}
            <EndedPanel
              bind:this={ended}
              ending={stage.ending}
              reconnecting={starts.tries.reconnecting}
              settled={stage.kind === 'ended'}
              certificateChanged={changed}
              onreconnect={changed ? () => { dismissed = undefined; } : reconnect}
              {underSteps}
              over={frame !== undefined}
              details={(at) => detailsText({ protocol, ending: stage.ending, at }, version)}
            />
          {/if}
        {/snippet}
      </ConnectionPanel>
    {/if}
  </div>
  {#if onback !== undefined}{@render toolbar()}{/if}
</section>

<!-- One prompt per `required`: a newer one while a save is awaited gets its own prompt, and answers only itself. -->
{#each prompts as prompted (prompted.required)}
  <CredentialPrompt
    {device}
    {protocol}
    fields={prompted.fields}
    client={prompted.client}
    {api}
    onsent={() => (answered = prompted.required)}
    oncancel={() => connection.stop(PROMPT_CANCELLED)}
  />
{/each}

{#if certificateOpen}
  <CertificateModal {device} {protocol} {api} onclose={() => (dismissed = stage)} onaccepted={reconnect} returnTo={() => ended?.actionButton()} />
{/if}

<style>
  .session {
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

  .stage {
    position: relative;
    flex: 1;
    min-block-size: 0;
  }

  /* The pane's size comes from the layout only, never from the display inside it, so a resize cannot loop (D-5). */
  .pane {
    position: absolute;
    inset: 0;
    overflow: hidden;
    outline: none;
  }

  .pane.touch { touch-action: none; }

  /* Drawn after the display, so a display that fills the pane cannot cover the ring (UI-009, UI-012). */
  .pane:focus-visible::after {
    content: '';
    position: absolute;
    inset: 0;
    pointer-events: none;
    box-shadow: inset 0 0 0 var(--border-focus) var(--accent);
  }
</style>
