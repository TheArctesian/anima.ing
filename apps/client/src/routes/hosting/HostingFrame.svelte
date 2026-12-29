<script lang="ts">
  import { pageTitle } from '$lib/page/title';
  import type { Snippet } from 'svelte';
  import { useExtensions } from '$lib/extensions/store.svelte';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import { hostingApi } from '$lib/hosting/api';
  import { provideHead } from '$lib/hosting/sections/head.svelte';
  import HostingSections from '$lib/hosting/sections/HostingSections.svelte';
  import { sectionOf } from '$lib/hosting/sections/sections';
  import { useHub } from '$lib/hub/context';
  import { resolve as entrance } from '$lib/motion/roles/resolve';

  const { children }: { children: Snippet } = $props();
  const extensions = useExtensions();
  const projectsOn = $derived(extensions.status === 'ready' && extensions.isOn('projects')
    && extensions.settled.some((item) => item.key === 'projects' && item.on));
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

<svelte:head>{#if page.active}<title>{pageTitle(`Hosting · ${current.title}`)}</title>{/if}</svelte:head>

<div class="hosting">
  {#if page.active}<HostingSections {current} {online} {projectsOn} />{/if}
  <section class="page" aria-labelledby={heading} data-section="hosting-{current.title.toLowerCase()}">
    <header {@attach entrance()}>
      <div>
        <h1 id={heading}><span aria-hidden="true">Hosting</span>{current.title}</h1>
        {#if !current.bare}<p>{current.description}</p>{/if}
      </div>
      {@render head.actions?.()}
    </header>
    {#if current.projects && !projectsOn}
      <p role="status">{extensions.status === 'loading' ? 'Checking Projects…' : 'The Projects extension is unavailable.'}</p>
    {:else}
      {@render children()}
    {/if}
  </section>
</div>

<style>
  .hosting {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-5);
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
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }

  h1 span {
    font-size: var(--text-md);
    color: var(--text-secondary);
    font-weight: var(--weight-regular);
  }
  h1 span::after {
    content: '›';
    margin-inline: var(--space-3);
    color: var(--text-tertiary);
  }

  p {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  @media (max-width: 1100.98px) {
    .hosting { gap: var(--space-4); }
  }

  @media (max-width: 767.98px) {
    .hosting {
      container: hosting-phone / inline-size;
      /* HSE-012: every control of Hosting is large enough for a finger. */
      --control-sm: max(var(--target-min-touch), var(--space-8));
      --control-md: max(var(--target-min-touch), var(--space-8));

      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-3);
      /* Keep room for labels when text grows faster than the viewport. */
      margin-inline: min(0px, calc(var(--target-min-touch) / 2 - var(--page-gutter)));
    }

    /* The frame of a choice is as high as a finger; its options take the whole of it. */
    .hosting :global(.segmented button) { position: relative; }
    .hosting :global(.segmented button::after) { content: ''; position: absolute; inset: calc(-1 * var(--space-1)) 0; }

    @container hosting-phone (width < 17rem) {
      .hosting :global(.select select) {
        padding-inline: var(--space-1) calc(var(--icon-sm) + var(--space-2));
      }
      .hosting :global(.select .chevron) { inset-inline-end: var(--space-1); }
      /* The expanded touch area of a single row would cover an adjacent choice
         after wrapping. Give each button its own full-height target instead. */
      .hosting .page :global(.segmented) {
        max-inline-size: 100%;
        flex-wrap: wrap;
        block-size: auto;
      }
      .hosting .page :global(.segmented button) {
        min-block-size: var(--control-sm);
        white-space: normal;
        overflow-wrap: anywhere;
      }
      .hosting .page :global(.segmented button::after) { inset-block: 0; }
    }

    header { gap: var(--space-2); margin-block-end: var(--space-3); }
    header > :global(*) { flex: 1 1 auto; }
    header > :global(:is(a, button)) { justify-content: center; min-block-size: var(--target-min-touch); }

    /* The section choice above already names the page. */
    header > div:first-child {
      position: absolute;
      inline-size: 1px;
      block-size: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }
</style>
