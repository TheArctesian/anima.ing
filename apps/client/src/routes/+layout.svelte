<script lang="ts">
  import { keepFileDropInApp } from '$lib/platform/file-drop';
  import { page } from '$app/state';
  import { createShellNavigation } from './shell-navigation.svelte';
  import { tick, untrack, type Snippet } from 'svelte';
  import '../styles/global.css';
  import { tokenFor } from '$lib/access/listener/check';
  import { watchAccessConnection } from '$lib/access/listener/lifecycle.svelte';
  import { accessApi } from '$lib/access/api';
  import { personHere, watchPerson } from '$lib/hosted/gateway/here';
  import { guardStart, showsSignedOutPage, startAt } from '$lib/access/navigation';
  import { provideDesktopBuilder } from '$lib/builds/desktop.svelte';
  import { providePublishing, ReleasePublishing } from '$lib/builds/publishing.svelte';
  import { extensionsApi } from '$lib/extensions/api';
  import { ExtensionsStore, provideExtensions } from '$lib/extensions/store.svelte';
  import CommandLineSync from '$lib/desktop/command-line/Sync.svelte';
  import { provideCommandLineAdoption } from '$lib/desktop/command-line/adoption.svelte';
  import { watchEnrollment } from '$lib/desktop/daemon/here';
  import ToastStack from '$lib/nav/notices/ToastStack.svelte';
  import { watchDaemonNeedHere } from '$lib/desktop/daemon/need';
  import { showDaemonHere } from '$lib/desktop/daemon/state.svelte';
  import { supportsExit } from '$lib/desktop/link/exit';
  import { watchExit } from '$lib/vpn/exits/reconnect';
  import { provideHub } from '$lib/hub/context';
  import { createHub, desktopRecentCopy, type HubAddress } from '$lib/hub/hub';
  import WorkspaceHost from '$lib/page/workspace/WorkspaceHost.svelte';
  import { watchReports } from '$lib/devices/atlas/location/reporter.svelte';
  import { DATA_AGE_REFRESH_MS } from '$lib/nav/nav';
  import { createClock } from '$lib/nav/clock.svelte';
  import Nav from '$lib/nav/Nav.svelte';
  import { followVisualTop } from '$lib/nav/phone/visual-top';
  import { isAndroid } from '$lib/platform/mobile';
  import { capabilities } from '$lib/platform/platform';
  import { sessionsApi } from '$lib/sessions/api';
  import { restoredScroll, type CoveredScroll } from '$lib/sessions/covered';
  import { createSessions, provideSessions, type SessionPort } from '$lib/sessions/sessions.svelte';
  import SessionPanes from '$lib/sessions/strip/SessionPanes.svelte';
  import SessionTabs from '$lib/sessions/strip/SessionTabs.svelte';
  import { deviceStarts } from '$lib/sessions/view/remote/native/device-starts';
  import { applyPalette, storedPalette } from '$lib/palette/palette';
  import { applyMotion, storedMotion } from '$lib/theme/motion-choice';
  import { applyTheme, storedTheme } from '$lib/theme/theme';
  import { applyTypefaces, storedTypefaces } from '$lib/typeface/typeface';
  import { provideDesktopUpdates } from '$lib/updates/desktop.svelte';
  import WindowStrip from '$lib/code/shell/WindowStrip.svelte';
  import TermsDialog from '$lib/code/terms/TermsDialog.svelte';
  import { asking } from '$lib/code/terms/gate.svelte';
  import AgentUsageModal from '$lib/agent-usage/modal/AgentUsageModal.svelte';

  const { children: routeContent }: { children: Snippet } = $props();

  // The operator's fonts apply before the first render, so the text does not change family after it shows (UI-020).
  applyTypefaces(document.documentElement, storedTypefaces(localStorage));
  applyTheme(document.documentElement, storedTheme(localStorage));
  applyPalette(document.documentElement, storedPalette(localStorage));
  applyMotion(document.documentElement, storedMotion(localStorage));
  // On a Mac the window draws under its title bar; the bar keeps room for the window buttons.
  if (capabilities().overlayTitleBar) document.documentElement.dataset['titlebar'] = 'overlay';
  if (capabilities().framelessWindow) document.documentElement.dataset['titlebar'] = 'frameless';
  if (isAndroid(navigator)) document.documentElement.dataset['os'] = 'android';
  $effect(() => followVisualTop(document.documentElement, window.visualViewport, window));
  const nav = createShellNavigation(() => page.url.pathname);
  const { folding } = nav;

  // Decided once from the loaded page (E-2). Every route but sign-in needs sign-in, so the start guard runs on all of
  // them (API-003, R-111).
  const start = startAt(page.url);
  const shell = start.kind === 'shell' ? startShell(start.address) : null;
  const signedOut = $derived(showsSignedOutPage(page.url));
  $effect(() => {
    if (shell === null || signedOut) return;
    return untrack(() => watchReports(shell.hub));
  });

  function startHub(address: HubAddress) {
    // The token comes from the desktop key store per call; a browser sends the cookie instead (CLI-002, CLI-003, E-2).
    // On this computer's hub address it is read only once a program of this user listens there (F-10, MF-1).
    const desktop = capabilities().keyStore;
    // Only the app on a computer keeps a copy of recent answers for when the hub does not answer (FND-007).
    const recent = capabilities().recentCopy ? desktopRecentCopy() : undefined;
    const hub = createHub({
      address,
      token: tokenFor(address, desktop),
      socketToken: tokenFor(address, desktop, { fresh: true }),
      ...(recent === undefined ? {} : { recent }),
      ...(desktop ? {} : { attended: personHere }),
    });
    provideHub(hub);
    // Only a person keeps the session of a hosted hub open in a browser (HMD-062).
    if (!desktop) $effect(() => watchPerson(() => void accessApi(hub).me()));
    $effect(() => signedOut ? undefined : watchExit(hub));
    // On each hub the app installs the daemon of this computer with no question (R-382, HMD-053).
    if (capabilities().thisMachine) $effect(() => signedOut ? undefined : watchEnrollment(hub, showDaemonHere));
    // The daemon has no token while it waits in the Keychain, so the app tells each hub (R-322).
    if (capabilities().thisMachine) $effect(() => watchDaemonNeedHere(hub, () => !showsSignedOutPage(page.url)));
    watchAccessConnection(hub);
    return hub;
  }

  function startShell(address: HubAddress) {
    const hub = startHub(address);
    const ready = guardStart(page.url, hub);
    // Which extensions are on decides the bar's entries and Settings (EXT-002).
    const extensions = new ExtensionsStore(extensionsApi(hub), hub.address.origin);
    provideExtensions(extensions);
    $effect(() => {
      if (!showsSignedOutPage(page.url)) void extensions.ensureLoaded();
    });
    const clock = createClock(DATA_AGE_REFRESH_MS);
    provideCommandLineAdoption();
    // A computer enrolled as a builder builds while the app runs (BLD-026).
    provideDesktopBuilder(hub);
    // Builds show only for a hub that can publish a release (PRO-038).
    const publishing = new ReleasePublishing(hub);
    providePublishing(publishing);
    $effect(() => {
      if (capabilities().builds && !showsSignedOutPage(page.url)) void publishing.load();
    });

    // Each session view starts its own sessions, since only it knows its display (D-7); the store ends them (D-11).
    const api = sessionsApi(hub);
    const sessionsPort: SessionPort = {
      start: deviceStarts(api, hub.address.origin),
      end: (sessionId) => api.endSession(sessionId),
    };
    const sessions = createSessions(sessionsPort);
    provideSessions(sessions);
    // The idle restart reads the live sessions of this window and of the hub (UPD-003).
    provideDesktopUpdates(sessions, ready);
    // A route change (link, back, goto) shows the pages; the session tabs stay open (D-11).
    $effect(() => {
      void page.url.pathname;
      untrack(() => sessions.deselect());
    });

    // A covered page has no height, so the document loses its scroll position; it comes back with the page (WP-14 E-2).
    let covered: CoveredScroll | null = null;
    $effect.pre(() => {
      const covering = sessions.active !== null;
      untrack(() => {
        if (covering && covered === null) {
          covered = { path: page.url.pathname, y: window.scrollY };
        } else if (!covering && covered !== null) {
          const saved = covered;
          covered = null;
          void tick().then(() => {
            const y = restoredScroll(saved, page.url.pathname);
            if (y !== undefined) window.scrollTo(0, y);
          });
        }
      });
    });

    function navigate() {
      covered = null;
      sessions.deselect();
    }

    return { hub, api, clock, sessions, navigate, extensions, publishing };
  }
</script>

<svelte:window bind:innerWidth={folding.viewport} ondragover={keepFileDropInApp} ondrop={keepFileDropInApp} />

{#if shell !== null && showsSignedOutPage(page.url)}
  <!-- Before sign-in the window shows the page alone: no bar, no sessions, no hub status (NAV-009). -->
  <div class="bare">
    {#if capabilities().overlayTitleBar}
      <div class="drag" data-tauri-drag-region></div>
    {:else if capabilities().framelessWindow}
      <WindowStrip bare />
    {/if}
    <main>{@render routeContent()}</main>
  </div>
{:else if shell !== null}
  {@const { hub, api, clock, sessions, navigate, extensions, publishing } = shell}
  <CommandLineSync />
  <div class="shell" class:vnc={sessions.active?.protocol === 'VNC'}>
    <!-- A rem probe follows text-size changes even when the viewport stays fixed. -->
    <span class="nav-unit" aria-hidden="true" {@attach folding.measureUnit}></span>
    <Nav
      pathname={page.url.pathname}
      now={clock.current}
      onnavigate={navigate}
      projectsOn={extensions.isOn('projects')} codeOn={extensions.codeOn} libraryOn={extensions.isOn('library')}
      buildsOn={publishing.on} vpnOn={extensions.vpnOn && supportsExit()}
      iconOnly={nav.iconOnly}
      collapsed={folding.collapsed}
      canCollapse={!nav.compact}
      ontogglecollapse={() => folding.toggle(!folding.collapsed)}
      oncollapse={(next) => folding.toggle(next)}
    />
    <!-- On a Mac the strip above the page moves the window. -->
    {#if capabilities().overlayTitleBar}
      <div class="drag" data-tauri-drag-region></div>
    {:else if capabilities().framelessWindow}
      <WindowStrip />
    {/if}
    <main data-shell-shift>
      <SessionTabs />
      <div class="stage">
        <!-- The pages stay mounted under a selected session tab (WP-14 E-2, R-044). -->
        <div class="pages" class:workspace={/^\/(devices\/[^/]+|projects(?:\/[^/]+)?|logs|builds)\/?$/u.test(page.url.pathname)} class:covered={sessions.active !== null} inert={sessions.active !== null}>
          <WorkspaceHost copyEnds={hub.status.current.copyEnds ?? 0} projectsOn={extensions.isOn('projects')} codeOn={extensions.codeOn}>
            {#snippet children(workspaceOpen)}
              <!-- A page that showed the copy of an earlier answer loads again when the hub answers again (FND-007). -->
              {#key `${page.url.pathname} ${String(hub.status.current.copyEnds ?? 0)}`}
                <div class="page" hidden={workspaceOpen}>{@render routeContent()}</div>
              {/key}
            {/snippet}
          </WorkspaceHost>
        </div>
        <SessionPanes {api} />
      </div>
    </main>
    <ToastStack now={clock.current} />
    <!-- Agent usage opens over any page, from the Limits panel, the palette and a thread (AU-14). -->
    <AgentUsageModal />
    <!-- The terms of an agent are confirmed once on each device, over the page that starts it (THR-233). -->
    {#if asking.question}<TermsDialog question={asking.question} />{/if}
  </div>
{:else if start.kind === 'refused'}
  <p class="refused" role="alert">{start.message}</p>
{/if}

<style>
  :global(body) {
    margin: 0;
  }

  .refused {
    margin: 0;
    padding: var(--space-6);
    min-height: var(--viewport-block-size);
    background: var(--surface-sunken);
    color: var(--text);
  }

  .bare {
    min-height: var(--viewport-block-size);
    background: var(--surface-sunken);
    color: var(--text);
    font-family: var(--font-ui);
  }

  .nav-unit {
    position: fixed;
    visibility: hidden;
    inline-size: 1rem;
    block-size: 1px;
  }

  .shell {
    display: grid;
    /* The page column may shrink below its content's width, so a narrow window never scrolls sideways (UI-009). */
    grid-template-columns: auto minmax(0, 1fr);
    align-items: start;
    min-height: var(--viewport-block-size);
    background: var(--surface-sunken);
    color: var(--text);
    font-family: var(--font-ui);
  }

  /* At least the window's height, so a selected session's stage fills what the strip leaves (D-7). */
  main {
    display: grid;
    align-self: stretch;
    grid-template-rows: auto 1fr;
    grid-template-columns: minmax(0, 1fr);
    min-inline-size: 0;
    /* The page's side gutter (UR-7); a detail bar runs over it to the page's edges. */
    --page-gutter: var(--space-12);
    padding: var(--space-8) var(--page-gutter) var(--space-16);
  }

  @media (max-width: 1100.98px) {
    main {
      --page-gutter: var(--space-8);
    }
  }

  /* The phone layout (MOB-010): one column, and the page ends above the bar at the bottom of the screen. */
  @media (max-width: 767.98px) {
    .shell {
      grid-template-columns: minmax(0, 1fr);
    }

    main {
      --page-gutter: var(--space-4);
      padding-block-start: var(--space-6);
    }

    /* The browser scrolls keyboard focus into the visible part of the page.
       Toast clearance already includes the bottom bar when it is present. */
    :global(html:has(#main-nav)),
    :global(html:has(.toasts .toast)) {
      scroll-padding-block-end: calc(var(--toast-clearance, var(--phone-bar-block-size)) + var(--space-2));
    }

    /* The gutter of 20 px and the 6 px over the title are those of the approved mockups. */
    .shell > main {
      --page-gutter: var(--space-5);
      --phone-page-top: calc(var(--space-1) + var(--border-focus));
      padding-block-start: var(--phone-page-top);
      padding-block-end: calc(var(--space-8) + var(--toast-clearance, var(--phone-bar-block-size)));
    }

    /* Mobile Code scrolls the transcript. Count the page top and the body safe inset once. */
    .shell > main:has(:global(.mobile-code > .conversation:not(.embedded, [hidden] *, [inert] *))) {
      --thread-clearance: var(--compact-thread-clearance, var(--space-8));
      padding-block-end: calc(var(--thread-clearance) - var(--phone-page-top) + var(--toast-clearance, var(--phone-bar-block-size)) - var(--safe-block-end));
    }

    @media (width <= 24rem) {
      .shell > main { --compact-thread-clearance: var(--space-3); }
    }
  }

  .bare > main {
    padding: 0;
  }

  .drag {
    display: none;
  }

  /* The window buttons sit over the bar; the strip over the page's top padding drags the window (macOS). */
  :global(:root[data-titlebar='overlay']) .drag {
    display: block;
    position: fixed;
    inset-block-start: 0;
    inset-inline: var(--nav-inline-size) 0;
    block-size: var(--space-6);
    z-index: var(--layer-nav);
  }

  :global(:root[data-titlebar='overlay']) .bare .drag {
    inset-inline-start: 0;
  }

  /* One column that may shrink below its content, so neither the pages nor a session widen the document (UI-009). */
  .stage, .pages {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    min-inline-size: 0;
  }

  .pages, .page {
    grid-area: 1 / 1;
    min-inline-size: 0;
  }

  /* A very wide window centres the page measure beside the bar; the room is gutter, so a detail bar runs to the edges. */
  .pages {
    --page-room: max(0px, calc((100vw - var(--nav-inline-size) - var(--page-gutter) * 2 - var(--content-page)) / 2));
    padding-inline: var(--page-room);
  }

  .pages.workspace { --page-room: 0px; }

  /* Covered pages stay mounted but give the stage no height, so a session pane is sized by the window (D-7). */
  .covered {
    visibility: hidden;
    block-size: 0;
    overflow: hidden;
  }
</style>
