<script lang="ts">
  import { resolve } from '$app/paths';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { HOSTING_SECTIONS, type HostingSection } from './sections';

  const { current, online, projectsOn = false }: {
    current: HostingSection; online: number | null; projectsOn?: boolean;
  } = $props();
  const sections = $derived(HOSTING_SECTIONS.filter((entry) => !entry.projects || projectsOn));
  // The shell recreates the page on navigation. Save just the two display choices per window.
  function preferred(key: string): boolean {
    try {
      return sessionStorage.getItem(key) === '1';
    } catch {
      return false;
    }
  }

  const rail = 'anima.hosting.compact';
  const folded = 'anima.hosting.models-folded';
  let narrowRail = $state(preferred(rail));
  let desktopModels = $state(!preferred(folded));
  let phoneModels = $state(true);
  const phone = $derived(phoneLayout());
  const compact = $derived(!phone && narrowRail);

  $effect(() => {
    try {
      sessionStorage.setItem(rail, narrowRail ? '1' : '0');
      sessionStorage.setItem(folded, desktopModels ? '0' : '1');
    } catch {
      // Storage may be unavailable. The controls still work on the current page.
    }
  });
  const label = $derived(compact ? 'Expand Hosting sidebar' : 'Collapse Hosting sidebar');
  const selected = $props.id();
  let menuPath = $state<string | null>(null);
  const menuOpen = $derived(menuPath === current.path);
  const expanded = $derived(phone ? (!menuOpen || phoneModels) : desktopModels);
  const models = '/hosting/models';
  const count = $derived(online === null ? 'Online count unavailable' :
    `${String(online)} machine${online === 1 ? '' : 's'} online`);

  // A deep link or Back must reveal the selected child even after Models was closed.
  $effect(() => {
    if (current.below === true) {
      if (phone) phoneModels = true;
      else desktopModels = true;
    }
  });
</script>

<nav aria-label="Hosting sections" class:compact>
  <button class="destinations" type="button" aria-label="Hosting menu" aria-expanded={menuOpen}
    aria-controls="{selected}-links" onclick={() => { menuPath = menuOpen ? null : current.path; }}>
    Hosting <Icon name="carbon:chevron-down" size="sm" />
  </button>
  <div class="heading">
    <span>Hosting</span>
    <button type="button" aria-label={label} title={label} aria-expanded={!compact} onclick={() => { narrowRail = !narrowRail; }}>
      <Icon name={compact ? 'carbon:chevron-right' : 'carbon:chevron-left'} size="sm" />
    </button>
  </div>
  <div class="links" id="{selected}-links">
    {#each sections as section (section.path)}
      {@const group = section.path === models}
      {#if section.path === '/hosting/projects' && !compact && !phone}
        <div class="group-heading">Development</div>
      {/if}
      {#if !section.below || expanded || compact}
        <div class="row" class:child={section.below} class:separator={group || section.path === '/hosting/storage'}>
          <a href={resolve(section.path)} aria-current={section.path === current.path ? 'page' : undefined}
            title={section.title} aria-label={section.title} class:parent={group && !compact && !expanded && current.below}>
            <Icon name={section.icon} />
            <span>{section.title}</span>
          </a>
          {#if group && !compact}
            <span id={selected} hidden>Current section: {current.title}</span>
            <button type="button" aria-label="Model sections"
              aria-describedby={!expanded && current.below ? selected : undefined} aria-expanded={expanded} onclick={() => { if (phone) phoneModels = !phoneModels; else desktopModels = !desktopModels; }}>
              <Icon name={expanded ? 'carbon:chevron-down' : 'carbon:chevron-right'} size="sm" />
            </button>
          {/if}
        </div>
      {/if}
    {/each}
  </div>
  <div class="online" title={online === null ? count : count + ' · SSH-enabled machines only'}>
    <span class="dot" class:up={online !== null && online > 0} aria-hidden="true"></span>
    <span>{count}{#if online !== null}<small>SSH enabled</small>{/if}</span>
  </div>
</nav>

<style>
  .group-heading {
    font-size: var(--text-xs);
    color: var(--text-secondary);
    padding: var(--space-4) var(--space-3) var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    margin-block-start: var(--space-3);
  }
  nav {
    position: sticky;
    inset-block-start: 0;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    inline-size: calc(var(--space-16) * 3);
    block-size: 100dvh;
    margin-block: calc(-1 * var(--space-8)) calc(-1 * var(--space-16));
    padding: var(--space-8) var(--space-2) var(--space-5);
    border-inline-end: var(--border-thin) solid var(--border-subtle);
    background: var(--surface-sunken);
    color: var(--text);
  }

  .heading,
  .row,
  .online,
  a {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .heading {
    justify-content: space-between;
    padding-inline: var(--space-3) var(--space-1);
    font-weight: var(--weight-medium);
    font-size: var(--text-xl);
  }

  button {
    flex: none;
    display: grid;
    place-items: center;
    inline-size: var(--control-sm);
    block-size: var(--control-sm);
    padding: 0;
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    cursor: pointer;
  }

  .heading button { border: var(--border-thin) solid var(--border-subtle); }
  .links { overflow-y: auto; }
  .row { gap: var(--space-1); }
  .row + .row { margin-block-start: var(--space-1); }

  .row.separator {
    padding-block-start: var(--space-3);
    margin-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  a {
    flex: 1;
    min-inline-size: 0;
    min-block-size: var(--control-md);
    padding: 0 var(--space-3);
    border-radius: var(--radius-sm);
    color: var(--text);
    font-size: var(--text-md);
    text-decoration: none;
    white-space: nowrap;
    transition: color var(--duration-fast) var(--ease-enter), background-color var(--duration-fast) var(--ease-enter);
  }

  .child {
    margin-inline-start: var(--space-5);
    padding-inline-start: var(--space-1);
    border-inline-start: var(--border-thin) solid var(--border-subtle);
  }

  .child a { min-block-size: var(--control-md); }
  a:hover, button:hover { background: var(--surface-hover); }

  a[aria-current='page'], a.parent {
    background: var(--accent-tint);
    box-shadow: inset var(--space-1) 0 var(--accent);
    color: var(--accent);
    font-weight: var(--weight-medium);
  }

  :is(a, button):focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .online {
    margin-block-start: auto;
    margin-inline: var(--space-3);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }

  .dot {
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    background: var(--status-unknown);
    border-radius: var(--radius-pill);
  }

  .up { background: var(--status-up); }
  .compact { inline-size: calc(var(--control-lg) + var(--space-4)); }
  .online small { display: block; color: var(--text-secondary); font-size: var(--text-xs); }
  .compact :is(.heading, a, .online) { padding-inline: 0; justify-content: center; }

  .compact :is(.heading, a) span { display: none; }
  .compact .child { margin-inline-start: 0; padding-inline-start: 0; border-inline: 0; }
  .compact .online { flex-direction: column; margin-inline: 0; }

  .compact .online span:last-child {
    clip-path: inset(50%);
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
  }

  .destinations { display: none; }

  @media (max-width: 767.98px) {
    nav {
      position: static;
      inline-size: 100%;
      block-size: auto;
      margin: 0;
      padding: var(--space-2);
      gap: var(--space-2);
      border: var(--border-thin) solid var(--border-subtle);
      border-radius: var(--radius-md);
    }

    .destinations {
      display: flex;
      justify-content: space-between;
      gap: var(--space-2);
      inline-size: 100%;
      block-size: var(--target-min-touch);
      padding-inline: var(--space-2);
      font: inherit;
      font-weight: var(--weight-medium);
    }
    .destinations[aria-expanded="true"] :global(.icon) { transform: rotate(180deg); }
    .heading { display: none; }
    nav:has(.destinations[aria-expanded='false']) {
      flex-direction: row;
      align-items: center;
      padding-block: var(--space-1);
    }
    .destinations[aria-expanded='false'] { inline-size: auto; }
    .destinations[aria-expanded='false'] ~ .online,
    .destinations[aria-expanded='false'] ~ .links .row:not(:has(a[aria-current], a.parent)),
    .destinations[aria-expanded='false'] ~ .links button { display: none; }
    .links { display: flex; flex: 1; flex-wrap: wrap; gap: var(--space-1); }
    .links .row a { padding-inline: var(--space-2); gap: var(--space-2); font-size: var(--text-sm); }
    .links .row { margin: 0; padding: 0; border: 0; }
    .links a, .links .child a { min-block-size: var(--target-min-touch); }
    .links button { inline-size: var(--target-min-touch); block-size: var(--target-min-touch); }
  }
</style>
