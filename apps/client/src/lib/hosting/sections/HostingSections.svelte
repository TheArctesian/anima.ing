<script lang="ts">
  import { resolve } from '$app/paths';
  import Icon from '$lib/icons/Icon.svelte';
  import { HOSTING_SECTIONS, type HostingSection } from './sections';

  const { current, online }: { current: HostingSection; online: number | null } = $props();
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
  let compact = $state(preferred(rail));
  let expanded = $state(!preferred(folded));

  $effect(() => {
    try {
      sessionStorage.setItem(rail, compact ? '1' : '0');
      sessionStorage.setItem(folded, expanded ? '0' : '1');
    } catch {
      // Storage may be unavailable. The controls still work on the current page.
    }
  });
  const label = $derived(compact ? 'Expand Hosting sidebar' : 'Collapse Hosting sidebar');
  const selected = $props.id();
  const models = '/hosting/models';
  const count = $derived(online === null ? 'Online count unavailable' :
    `${String(online)} machine${online === 1 ? '' : 's'} online`);

  // A deep link or Back must reveal the selected child even after Models was closed.
  $effect(() => {
    if (current.below === true) expanded = true;
  });
</script>

<nav aria-label="Hosting sections" class:compact>
  <div class="heading">
    <span>Hosting</span>
    <button type="button" aria-label={label} title={label} aria-expanded={!compact} onclick={() => { compact = !compact; }}>
      <Icon name={compact ? 'carbon:chevron-right' : 'carbon:chevron-left'} size="sm" />
    </button>
  </div>
  <div class="links">
    {#each HOSTING_SECTIONS as section (section.path)}
      {@const group = section.path === models}
      {#if !section.below || expanded || compact}
        <div class="row" class:child={section.below} class:separator={group || section.path === '/hosting/storage'}>
          <a href={resolve(section.path)} aria-current={section.path === current.path ? 'page' : undefined}
            title={section.title} aria-label={section.title} class:parent={group && !compact && !expanded && current.below}>
            {#if section.icon === '🤗'}
              <span class="hug" aria-hidden="true">{section.icon}</span>
            {:else}
              <Icon name={section.icon} />
            {/if}
            <span>{section.title}</span>
          </a>
          {#if group && !compact}
            <span id={selected} hidden>Current section: {current.title}</span>
            <button type="button" aria-label="Model sections"
              aria-describedby={!expanded && current.below ? selected : undefined} aria-expanded={expanded} onclick={() => { expanded = !expanded; }}>
              <Icon name={expanded ? 'carbon:chevron-down' : 'carbon:chevron-right'} size="sm" />
            </button>
          {/if}
        </div>
      {/if}
    {/each}
  </div>
  <div class="online" title={count}>
    <span class="dot" class:up={online !== null && online > 0} aria-hidden="true"></span>
    <span>{count}</span>
  </div>
</nav>

<style>
  nav {
    position: sticky;
    inset-block-start: 0;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    inline-size: calc(var(--space-16) * 3 + var(--space-4));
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
    min-block-size: var(--control-lg);
    padding: 0 var(--space-3);
    border-radius: var(--radius-md);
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
  .compact :is(.heading, a, .online) { padding-inline: 0; justify-content: center; }
  .hug { font-size: var(--icon-md); line-height: 1; }

  .compact :is(.heading, a) span:not(.hug) { display: none; }
  .compact .child { margin-inline-start: 0; padding-inline-start: 0; border-inline: 0; }
  .compact .online { flex-direction: column; margin-inline: 0; }

  .compact .online span:last-child {
    clip-path: inset(50%);
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
  }

  @media (max-width: 767.98px) {
    nav, nav.compact {
      position: static;
      inline-size: 100%;
      block-size: auto;
      margin: 0;
      padding: var(--space-2);
      gap: var(--space-2);
      border: var(--border-thin) solid var(--border-subtle);
      border-radius: var(--radius-md);
    }

    .links { display: flex; flex-wrap: wrap; gap: var(--space-1); }
    .links .row { margin: 0; padding: 0; border: 0; }
    .links a, .links .child a { min-block-size: var(--target-min-touch); }
    .heading button, .links button { inline-size: var(--target-min-touch); block-size: var(--target-min-touch); }
    .compact .heading { justify-content: space-between; }
    .compact .heading span:not(.hug) { display: inline; }
    .compact .links { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); }
    .compact a { min-inline-size: var(--target-min-touch); }
    .compact .online { display: none; }
  }
</style>
