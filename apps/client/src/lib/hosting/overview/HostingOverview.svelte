<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import { resolve } from '$app/paths';
  import type { RoutesStore } from '$lib/application-routes/store.svelte';
  import type { HostingStore } from '../store.svelte';
  import HubNotice from './HubNotice.svelte';
  import { concerns, figures, type Section } from './overview';

  /**
   * HSE-019: the top of Hosting. The numbers of the sections, each of which opens its section with Needs you chosen,
   * then one line with one action for each thing that needs the operator. It reads nothing of its own.
   */
  const { hosting, routes, now, onshow }: { hosting: HostingStore; routes: RoutesStore; now: Date; onshow: (machine: string, row: string) => void } = $props();

  const reads = $derived({ hosting, routes, now });
  const numbers = $derived(figures(reads));
  const lines = $derived(concerns(reads));
  const reading = $derived(hosting.status === 'loading' || routes.status === 'loading');

  const links = $state<Partial<Record<Section, HTMLAnchorElement>>>({});

  // Loading removes the concern. Move focus once, before the button disappears,
  // so a later response leaves the operator's next choice alone.
  function retry(button: HTMLButtonElement, store: HostingStore | RoutesStore): void {
    if (button === document.activeElement) {
      const section = store === routes ? 'routes' : hosting.status === 'failed' ? 'machines' : 'applications';
      links[section]?.focus();
    }
    void store.load();
  }

  const SECTIONS: Record<Section, string> = {
    machines: resolve('/hosting/machines'),
    applications: `${resolve('/hosting')}?show=needs-you`,
    routes: `${resolve('/hosting/routes')}?show=needs-you`,
  };
</script>

<section class="overview" aria-label="Overview">
  <ul class="figures">
    {#each numbers as figure (figure.section)}
      <li>
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- each path comes from resolve() -->
        <a bind:this={links[figure.section]} href={SECTIONS[figure.section]}>
          <span class="title">{figure.title}</span>
          <span class="value"><Odometer value={figure.value} /></span>
          <span class="word" class:needs={figure.needsYou}>{figure.word}</span>
        </a>
      </li>
    {/each}
  </ul>
  <HubNotice {hosting} {routes} />
  {#if lines.length > 0}
    <details>
      <summary>{lines.length} {lines.length === 1 ? 'thing' : 'things'} to check</summary>
      <ul class="concerns" aria-label="What needs you">
        {#each lines as line (line.key)}
          <li>
            <span class="what">{line.what}</span>
            <span class="why">{line.why}</span>
            {#if line.action.kind === 'device'}
              <a href="{resolve('/devices')}/{encodeURIComponent(line.action.id)}">Open device</a>
            {:else if line.action.kind === 'route'}
              <a href="{resolve('/hosting/routes')}?route={encodeURIComponent(line.action.id)}">Open route</a>
            {:else if line.action.kind === 'application'}
              {@const { machine, row } = line.action}
              <button type="button" onclick={() => { onshow(machine, row); }}>Show</button>
            {:else}
              {@const store = line.action.section === 'hosting' ? hosting : routes}
              <button type="button" onclick={(event) => retry(event.currentTarget, store)}>Read again</button>
            {/if}
          </li>
        {/each}
      </ul>
    </details>
  {:else if !reading && hosting.status === 'ready' && routes.status === 'ready' && hosting.places.every((p) => p.status === 'ready')}
    <ul class="concerns clear"><li>Everything looks good.</li></ul>
  {/if}
</section>

<style>
  .overview {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-5);
    margin-block-end: var(--space-5);
  }

  .figures, .concerns { margin: 0; padding: 0; list-style: none; }
  .figures {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    padding: var(--space-1);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
    background: var(--surface-raised);
  }
  .figures a {
    display: inline-flex;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-control);
    transition: background-color var(--duration-fast) var(--ease-enter);
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    text-decoration: none;
  }
  .figures a:focus-visible, .concerns :is(a, button):focus-visible, summary:focus-visible {
    border-radius: var(--radius-control);
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }
  .figures a:hover { background: var(--surface-hover); }
  .value { color: var(--text); font-size: var(--text-lg); font-weight: var(--weight-medium); font-variant-numeric: tabular-nums; }
  .word.needs::before { content: "· "; }
  summary { color: var(--status-degraded-text); }
  details[open] { flex: 1 0 100%; }
  details { min-inline-size: 0; }
  .concerns {
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
  }

  .concerns li {
    display: grid;
    grid-template-columns: minmax(0, max-content) minmax(35%, 1fr) max-content;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
  }

  .concerns li + li {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .what {
    font-weight: var(--weight-medium);
  }

  .why {
    color: var(--text-secondary);
  }

  summary {
    padding-block: var(--space-1);
    font-weight: var(--weight-medium);
    cursor: pointer;
    font-size: var(--text-sm);
  }

  summary::marker { color: var(--status-degraded-text); }

  .clear {
    position: absolute;
    clip-path: inset(50%);
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
  }

  .what, .why { overflow-wrap: anywhere; }
  @container (max-width: 38rem) {
    .concerns li {
      grid-template-columns: minmax(0, 1fr) max-content;
      row-gap: var(--space-1);
    }
    .why { grid-column: 1; }
    .concerns a, .concerns button { grid-area: 1 / 2 / 3; }
    .figures { gap: var(--space-2) var(--space-3); }
  }

  .concerns a,
  .concerns button {
    padding: 0;
    background: none;
    border: 0;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }

  @media (max-width: 767.98px) {
    .overview {
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 0 var(--space-3);
      margin-block-end: var(--space-3);
      padding-block: var(--space-1);
      border-block: var(--border-thin) solid var(--border-subtle);
    }
    .figures { display: contents; }
    .figures a { min-block-size: var(--target-min-touch); align-content: center; padding: var(--space-1) 0; }
    .value { order: -1; }
    .word { flex-basis: 100%; }
    .word.needs::before { content: none; }
    .overview > :global(details:has([role='status'])), .overview > details[open] { grid-column: 1 / -1; }
    summary { display: flex; align-items: center; min-block-size: var(--target-min-touch); }
    summary::before { content: '▸'; font-size: var(--text-lg); margin-inline-end: var(--space-2); }
    [open] > summary::before { content: '▾'; }
    .concerns { margin-block-end: var(--space-2); }
    .concerns a, .concerns button { display: grid; place-items: center end; min-block-size: var(--target-min-touch); min-inline-size: var(--target-min-touch); }
  }
</style>
