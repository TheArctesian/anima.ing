<script lang="ts">
  import CodeBadge from './phone/CodeBadge.svelte';
  import NeedsYouCount from '$lib/agent-threads/NeedsYouCount.svelte';
  import { asset, resolve } from '$app/paths';
  import { useHub } from '$lib/hub/context';
  import Icon from '$lib/icons/Icon.svelte';
  import CollapseToggle from './collapse/CollapseToggle.svelte';
  import ResizeEdge from './collapse/ResizeEdge.svelte';
  import HubStatus from './status/HubStatus.svelte';
  import UsageMeter from '$lib/hosted/usage/meter/UsageMeter.svelte';
  import { readAccountUsage } from '$lib/hosted/usage/read';
  import { hubIsHosted } from '$lib/hosted/mark';
  import LiveSessions from '$lib/sessions/live/LiveSessions.svelte';
  import RunningWork from '$lib/work/running/RunningWork.svelte';
  import { press } from '$lib/motion/roles/press';
  import { capabilities } from '$lib/platform/platform';
  import { phoneLayout } from './phone/layout.svelte';
  import { measureBar } from './phone/measure';
  import './phone/bar.css';
  import { DEVICES, HOSTING, THREADS, EXTENSIONS, SETTINGS, PHONE_DESTINATIONS, isActive, isActiveOnPhone, optionalDestinations, type NavDestination } from './nav';

  interface Props {
    /** The current route, for the active item. */
    pathname: string;
    /** The time the data age is measured against. */
    now: Date;
    /** Called when the operator picks a destination, even the current page (it leaves a session tab). */
    onnavigate?: () => void;
    /** The Projects extension is on: its entry shows, and only then (EXT-002). */
    projectsOn?: boolean;
    libraryOn?: boolean;
    vpnOn?: boolean;
    /** The hub can publish a release: the Builds entry shows in the desktop app, and only then (PRO-038). */
    buildsOn?: boolean;
    /** The bar shows icons only, so each item needs its words as a tooltip (UI-015). */
    iconOnly?: boolean;
    /** The operator collapsed the bar to icons. */
    collapsed?: boolean;
    /** The operator may collapse or expand the bar; below the compact breakpoint it stays icons only. */
    canCollapse?: boolean;
    ontogglecollapse?: () => void;
    /** Called when the operator drags the bar's edge or uses its arrow keys, with the state it should rest in (5.7.4). */
    oncollapse?: (collapsed: boolean) => void;
  }

  const { pathname, now, onnavigate, projectsOn = false, libraryOn = false, vpnOn = false, buildsOn = false, iconOnly = false, collapsed = false, canCollapse = false, ontogglecollapse, oncollapse }: Props =
    $props();
  const hub = useHub();
</script>

<!-- tabindex="0": WebKit (Safari, WKWebView) skips plain links when Tab is pressed unless they are focusable (NAV-005). -->
{#snippet destination(item: NavDestination)}
  <a
    class="item"
    href={resolve(item.href)}
    tabindex="0"
    title={iconOnly ? item.label : undefined}
    aria-current={(phoneLayout() ? isActiveOnPhone : isActive)(item, pathname) ? 'page' : undefined}
    onclick={onnavigate}
    {@attach press()}
  >
    <Icon name={item.icon} />
    <span class="words">{item.label}</span>
    {#if item === THREADS}
      {#if phoneLayout()}<CodeBadge />{:else if !iconOnly}<NeedsYouCount />{/if}
    {/if}
  </a>
{/snippet}

<nav id="main-nav" aria-label="Main" data-shell-shift {@attach phoneLayout() ? measureBar : undefined}>
  <!-- The top row holds the window buttons on a Mac, and moves the window there (data-tauri-drag-region). -->
  <!-- Collapsed, the bar is one rail on every page, the rail of the page Code: the top row holds the window buttons
       alone, and the mark below it opens the bar (operator, 2026-11-22). -->
  <div class="bar" class:empty={!(canCollapse && ontogglecollapse && !collapsed)}
    data-tauri-drag-region={capabilities().overlayTitleBar || capabilities().framelessWindow ? '' : undefined}>
    {#if canCollapse && ontogglecollapse && !collapsed}
      <CollapseToggle {collapsed} ontoggle={ontogglecollapse} />
    {/if}
  </div>
  {#if canCollapse && ontogglecollapse && collapsed}
    <div class="brand">
      <CollapseToggle {collapsed} ontoggle={ontogglecollapse}>
        <img src={asset('/logo.png')} alt="" width="24" height="24" />
      </CollapseToggle>
    </div>
  {:else}
    <div class="brand" data-tauri-drag-region={capabilities().framelessWindow ? 'deep' : undefined}>
      <img src={asset('/logo.png')} alt="" width="24" height="24" />
      <span class="words">Anima.ing</span>
    </div>
  {/if}
  <!-- The phone bar has five places; the other pages open from Extensions and Settings (MOB-010). -->
  {#if phoneLayout()}
    {#each PHONE_DESTINATIONS as item (item.href)}{@render destination(item)}{/each}
  {:else}
    {@render destination(DEVICES)}
    {#if capabilities().agentThreads || capabilities().runnerReport}{@render destination(THREADS)}{/if}
    {@render destination(HOSTING)}
    {#each optionalDestinations(projectsOn, capabilities().builds && buildsOn, libraryOn, vpnOn) as item (item.href)}
      {@render destination(item)}
    {/each}
  {/if}
  <hr />
  <!-- The work that waits or runs, from the hub (PRO-026, PRO-052); the sessions stay in Live sessions below (R-255). -->
  {#if !phoneLayout()}
    <RunningWork {hub} {now} {iconOnly} />
    <!-- What is live sits at the foot, directly above the hub it runs through (NAV-001; operator, 2026-11-19). -->
    <LiveSessions {hub} {iconOnly} />
  {/if}
  {#if !phoneLayout() && hubIsHosted(hub.address.origin)}
    <!-- The monthly usage of the plan sits on the row of the hosted hub that it belongs to (NAV-016). -->
    <div class="hub-row">
      <HubStatus {iconOnly} />
      <UsageMeter read={() => readAccountUsage()} store={capabilities().storePurchases} {onnavigate} />
    </div>
  {:else}
    <HubStatus {iconOnly} />
  {/if}
  {#if !phoneLayout()}
    {@render destination(EXTENSIONS)}
    {@render destination(SETTINGS)}
  {/if}
  {#if canCollapse && oncollapse}
    <ResizeEdge {collapsed} onsettle={oncollapse} />
  {/if}
</nav>

<style>
  /* Fixed width and fixed item height: the font swap moves nothing (MOT-007). */
  nav {
    position: sticky;
    top: var(--safe-block-start);
    box-sizing: border-box;
    inline-size: var(--nav-inline-size);
    block-size: var(--viewport-block-size);
    display: flex;
    flex-direction: column;
    gap: var(--border-focus);
    padding: var(--space-4) var(--space-3);
    border-right: var(--border-thin) solid var(--border-subtle);
    background: var(--surface-base);
    z-index: var(--layer-nav);
  }

  .bar {
    display: flex;
    flex: none;
    align-items: center;
    block-size: var(--target-min-touch);
  }

  /* On a Mac the window buttons sit at the start of the row; the toggle follows them in both widths. */
  :global(:root[data-titlebar='overlay']) nav {
    padding-block-start: var(--space-1);
  }

  :global(:root[data-titlebar='overlay']) .bar {
    padding-inline-start: var(--titlebar-buttons-inline-size);
  }

  /* Without window buttons to hold, an empty row is only dead space above the mark. */
  :global(:root:not([data-titlebar='overlay'])) .bar.empty {
    display: none;
  }

  /* With the window's own title bar the toggle sits at the end of the brand row, as on the website (UR-7). */
  :global(:root:not([data-titlebar='overlay']):not([data-nav='icons'])) .bar {
    position: absolute;
    inset-block-start: var(--space-4);
    inset-inline-end: var(--space-2);
    block-size: var(--space-8);
  }

  .item {
    box-sizing: border-box;
    display: flex;
    flex: none;
    align-items: center;
    position: relative;
    gap: var(--space-3);
    block-size: var(--control-lg);
    padding: 0 var(--space-3);
    border-radius: var(--radius-panel);
    color: var(--text-secondary);
    line-height: var(--leading-tight);
    text-decoration: none;
    transition: background-color var(--duration-fast) var(--ease-enter), color var(--duration-fast) var(--ease-enter);
  }

  .item :global(.icon) {
    color: inherit;
  }

  .brand {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-3);
    padding: 0 var(--space-2) var(--space-5);
    min-block-size: var(--space-8);
    font-weight: var(--weight-medium);
    font-size: var(--text-lg);
  }

  .brand img {
    border-radius: var(--radius-control);
    box-shadow: 0 0 0 var(--space-1) var(--accent-tint);
    inline-size: var(--space-6);
    block-size: var(--space-6);
  }

  .item:not([aria-current='page']):hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .item:not([aria-current='page']):active {
    transition-duration: var(--duration-press);
    background: var(--surface-hover);
  }

  /* The current page (NAV-002, UR-7): the accent tint, an accent icon and an accent edge bar, a shape as well as a colour (UI-003). */
  .item[aria-current='page'] {
    background: var(--accent-tint);
    font-weight: var(--weight-medium);
    color: var(--accent);
  }

  .item[aria-current='page'] :global(.icon) {
    color: var(--accent);
  }

  .item[aria-current='page']::before {
    content: '';
    position: absolute;
    inset-block: var(--space-3);
    inset-inline-start: var(--space-1);
    inline-size: var(--border-focus);
    border-radius: var(--radius-pill);
    background: var(--accent);
  }

  .item:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  /*
   * Below the compact breakpoint the bar shows icons only. The words stay in the page as each control's accessible name
   * (UI-015); the width switches at once, never animated (MOT-006).
   */
  :global(:root[data-nav='icons']) .words {
    position: absolute;
    inline-size: var(--border-thin);
    block-size: var(--border-thin);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  :global(:root[data-nav='icons']) .item {
    justify-content: center;
    padding: 0;
  }

  :global(:root[data-nav='icons']) .brand {
    justify-content: center;
    padding: 0 0 var(--space-4);
  }

  .hub-row {
    position: relative;
    display: flex;
    flex: none;
    flex-direction: column;
  }

  hr {
    inline-size: 100%;
    margin: auto 0 var(--space-3);
    border: 0;
    border-top: var(--border-thin) solid var(--border-subtle);
  }

  @media (min-width: 768px) and (max-height: 680px) {
    nav {
      overflow-y: auto;
      overflow-x: hidden;
      overscroll-behavior: contain;
      scroll-padding-block: var(--space-2);
    }
    .item { block-size: var(--control-md); }
    .brand { padding-block-end: var(--space-2); }
  }

  @media (min-width: 768px) and (pointer: coarse) {
    .item { min-block-size: var(--target-min-touch); }
  }
</style>
