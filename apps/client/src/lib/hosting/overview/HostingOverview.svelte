<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import { resolve } from '$app/paths';
  import type { RoutesStore } from '$lib/application-routes/store.svelte';
  import type { HostingStore } from '../store.svelte';
  import Icon from '$lib/icons/Icon.svelte';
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

  const marks = { machines: 'carbon:bare-metal-server', applications: 'carbon:grid', routes: 'carbon:branch' } as const;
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
        <a href={SECTIONS[figure.section]}>
          <span class="metric"><Icon name={marks[figure.section]} /></span>
          <span class="value"><Odometer value={figure.value} /></span>
          <span class="title">{figure.title}</span>
          <span class="word" class:needs={figure.needsYou}>{figure.word}</span>
        </a>
      </li>
    {/each}
  </ul>
  <HubNotice {hosting} {routes} />
  {#if lines.length > 0}
    <details>
      <summary>{lines.length} {lines.length === 1 ? 'issue needs' : 'issues need'} your attention</summary>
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
              <button type="button" onclick={() => void store.load()}>Read again</button>
            {/if}
          </li>
        {/each}
      </ul>
    </details>
  {:else if !reading && hosting.status === 'ready' && routes.status === 'ready' && hosting.places.every((p) => p.status === 'ready')}
    <ul class="concerns clear"><li>Nothing needs you.</li></ul>
  {/if}
</section>

<style>
  .overview {
    display: grid;
    gap: var(--space-4);
    margin-block-end: var(--space-6);
  }

  .figures,
  .concerns {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-3);
  }

  .figures a {
    display: grid;
    padding: var(--space-3) var(--space-4);
    block-size: 100%;
    box-sizing: border-box;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-1);
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    color: var(--text);
    text-decoration: none;
  }

  .figures a:hover {
    background: var(--surface-hover);
  }

  .metric {
    grid-area: 1 / 3 / 3;
    color: var(--accent);
    align-self: start;
    padding: var(--space-1);
  }

  .value {
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
  }

  .title {
    grid-column: 1 / 3;
    font-size: var(--text-sm);
  }

  .word {
    grid-area: 1 / 2;
    padding-inline-start: var(--space-1);
    align-self: center;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  /* MAT-005: the colour repeats the words, which say the same. */
  @container (min-width: 38.01rem) {
    .word.needs {
      margin-inline-start: var(--space-2);
      padding-inline-start: var(--space-3);
      border-inline-start: var(--border-thin) solid var(--border-strong);
    }
  }

  .word.needs {
    color: var(--status-warning-text);
  }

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
    padding-block: var(--space-2);
    color: var(--text);
    font-weight: var(--weight-medium);
    cursor: pointer;
    font-size: var(--text-sm);
  }

  summary::marker { color: var(--status-warning-text); }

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
    .figures { gap: var(--space-2); }
    .figures a { padding: var(--space-2); grid-template-columns: minmax(0, 1fr); overflow-wrap: anywhere; }
    .metric { display: none; }
    .title { grid-column: 1; }
    .word { grid-area: auto; padding: 0; }
  }

  @container (max-width: 19rem) {
    .figures { grid-template-columns: minmax(0, 1fr); }
    .figures a {
      grid-template-columns: max-content minmax(0, 1fr) auto;
      padding: var(--space-1) var(--space-2);
    }
    .title { grid-column: 2; }
    .value { font-size: var(--text-lg); }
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
</style>
