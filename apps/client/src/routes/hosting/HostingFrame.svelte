<script lang="ts">
  import type { Snippet } from 'svelte';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import { hostingApi } from '$lib/hosting/api';
  import { provideHead } from '$lib/hosting/sections/head.svelte';
  import HostingSections from '$lib/hosting/sections/HostingSections.svelte';
  import { sectionOf } from '$lib/hosting/sections/sections';
  import { useHub } from '$lib/hub/context';
  import { resolve as entrance } from '$lib/motion/roles/resolve';

  const { children }: { children: Snippet } = $props();
  const current = $derived(sectionOf(page.url.pathname));
  const head = provideHead();
  const heading = $props.id();
  const api = hostingApi(useHub());
  let elsewhere = $state<number | null>(null);
  const online = $derived(head.inventory === undefined ? elsewhere :
    head.inventory.status === 'ready' ? head.inventory.places.filter((place) => place.state === 'UP').length : null);

  // Applications already loads this SSH-enabled cohort. Elsewhere only read the machine list.
  $effect(() => {
    elsewhere = null;
    if (current.path === '/hosting' && page.url.pathname === current.path) return;
    let active = true;
    void api.machines().then((answer) => {
      if (active && answer.ok) elsewhere = answer.value.filter((machine) => machine.state === 'UP').length;
    });
    return () => { active = false; };
  });
</script>

<div class="hosting">
  {#if page.active}<HostingSections {current} {online} />{/if}
  <section class="page" aria-labelledby={heading} data-section="hosting-{current.title.toLowerCase()}">
    <header {@attach entrance()}>
      <div>
        <h1 id={heading}>{current.title}</h1>
        {#if !current.bare && page.url.pathname.replace(/\/+$/, '') === current.path}
          <p>{current.description}</p>
        {/if}
      </div>
      {@render head.actions?.()}
    </header>
    {@render children()}
  </section>
</div>

<style>
  .hosting {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-8);
    align-items: start;
    --hosting-inset: calc(var(--page-gutter) + var(--page-room, 0px));

    margin-inline-start: calc(-1 * var(--hosting-inset));
    margin-inline-end: calc(var(--space-5) - var(--hosting-inset));
  }

  .page {
    min-inline-size: 0;
    container-type: inline-size;
    display: flex;
    flex-direction: column;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin-block-end: var(--space-5);
  }

  h1 {
    margin: 0;
    color: var(--text);
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }

  p {
    margin: var(--space-1) 0 0;
    color: var(--text-secondary);
    font-size: var(--text-md);
  }

  @media (max-width: 1100.98px) {
    .hosting { gap: var(--space-4); }
  }

  @media (max-width: 767.98px) {
    .hosting { grid-template-columns: minmax(0, 1fr); margin-inline: 0; }
  }
</style>
