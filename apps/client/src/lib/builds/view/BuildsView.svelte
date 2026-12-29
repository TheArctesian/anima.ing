<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  const panelPage = usePage();
  import { useHub } from '$lib/hub/context';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ReleaseNavigator from './ReleaseNavigator.svelte';
  import ReleaseCard from './card/ReleaseCard.svelte';
  import JobLog from './JobLog.svelte';
  import ReleaseForm from './ReleaseForm.svelte';
  import ReleaseList from './ReleaseList.svelte';
  import { ReleaseBoard, REFRESH_MS } from './board.svelte';

  import { restoreReleaseFocus } from './release-focus';

  let wide = $state(false);
  function measure(node: HTMLElement) {
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(entries => {
      const next = (entries[0]?.contentRect.width ?? 0) >= 960;
      if (wide === next) return;
      wide = next;
      void restoreReleaseFocus(node, next);
    });
    observer.observe(node);
    return () => observer.disconnect();
  }
  const view = new ReleaseBoard(useHub());

  const release = $derived(view.ordered.find(row => row.jobs.some(job => job.id === view.selectedId)) ?? view.ordered[0]);

  $effect(() => {
    void view.open();
    const timer = setInterval(() => { if (panelPage.active) void view.tick(); }, REFRESH_MS);
    return () => {
      clearInterval(timer);
      view.stop();
    };
  });
</script>

<div class="page">
  <header><h1>Builds</h1>
    {#if release}<span>{release.version} · {release.jobs.filter(job => job.state === 'PUBLISHED').length} of {release.jobs.length} published</span>{/if}
  </header>
  {#if view.liveStopped}
    <p class="notice" role="alert">
      Live updates stopped.
      <FormButton tabindex={0} onclick={() => view.resume()}>Resume</FormButton>
    </p>
  {/if}
  {#if view.buildersFailed}
    <p class="notice" role="status">Builders did not load. Waiting notices may be out of date.</p>
  {/if}
  <div class="columns" class:wide {@attach measure}>
    <section class="list" aria-label="Releases" aria-busy={view.releases === null && !view.loadFailed}>
      {#if view.loadFailed && view.releases === null}
        <p role="alert">Releases did not load.</p>
        <FormButton tabindex={0} onclick={() => view.loadReleases()}>Retry</FormButton>
      {:else if view.releases !== null && view.releases.length === 0}
        <p class="quiet">No releases yet</p>
      {:else if wide && release}
        <ReleaseNavigator releases={view.ordered} active={release.id} select={job => void view.select(job)} />
      {:else if view.releases !== null}
        <ReleaseList
          releases={view.ordered}
          builders={view.builders}
          now={view.now}
          selectedId={view.selectedId}
          cancelError={view.cancelError}
          onselect={(job) => view.select(job)}
          oncancel={(job) => view.cancel(job)}
        />
      {/if}
    </section>
    <div class="side">
      <details class="form" open={view.releases?.length === 0}>
        <summary>New release</summary>
        <ReleaseForm proposed={view.nextVersion} onrelease={(version, commit, targets) => view.release(version, commit, targets)} />
      </details>
      {#if wide && release}
        <ReleaseCard {release} prominent builders={view.builders} now={view.now} selectedId={view.selectedId}
          cancelError={view.cancelError} onselect={job => void view.select(job)} oncancel={job => void view.cancel(job)} />
      {:else if view.selected && release}
        <h2>Release {release.version} · {release.createdBy}</h2>
      {/if}
      <div class="log">
        {#if view.selected !== null}
          <JobLog job={view.selected} lines={view.logLines} failed={view.logFailed} />
        {:else}
          <p class="quiet hint">Choose a job to read its log.</p>
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  header { display: flex; align-items: center; justify-content: space-between; gap: var(--space-3); }
  header span { color: var(--text-secondary); }
  summary { cursor: pointer; color: var(--accent); }
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    min-inline-size: 0;
    container-type: inline-size;
  }

  h1 {
    margin: 0;
    font-size: var(--text-2xl);
    line-height: var(--leading-tight);
  }

  h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--text-lg);
  }

  .notice {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    align-items: center;
    margin: 0;
  }

  .columns {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .side {
    display: contents;
  }

  .log {
    order: 1;
  }

  .form {
    order: -1;
    padding: var(--space-4);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
  }

  .quiet {
    margin: 0;
    color: var(--text-secondary);
  }

  .hint {
    padding: var(--space-6) var(--space-4);
    border: var(--border-thin) dashed var(--border-strong);
    border-radius: var(--radius-md);
    text-align: center;
  }

  .wide {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 4fr);
    align-items: start;
  }
  .wide .side { display: flex; flex-direction: column; gap: var(--space-3); min-inline-size: 0; }
  .wide .list { position: sticky; inset-block-start: var(--space-4); }
  @container (inline-size > 60rem) {
    .columns:not(.wide) {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      align-items: start;
    }

    .side {
      position: sticky;
      inset-block-start: var(--space-4);
      display: flex;
      flex-direction: column;
      gap: var(--space-3);

      min-inline-size: 0;
    }

    .log {
      --log-height: max(calc(var(--space-16) * 5), calc(100vh - var(--space-16) * 8));
    }
  }
</style>
