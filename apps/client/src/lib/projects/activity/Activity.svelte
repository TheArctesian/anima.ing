<script lang="ts">
  import type { Project } from '../api';
  import { dailyActivity, type ReadActivity } from './api';

  const summaryId = $props.id();
  const { project, read }: { project: Project; read: ReadActivity } = $props();
  const repositories = $derived(project.repositories.filter(repo => !repo.leftOut && !repo.gone));
  let visible = $state(false);
  let element = $state<HTMLDivElement>();
  $effect(() => {
    if (!element) return;
    if (typeof IntersectionObserver === 'undefined') { visible = true; return; }
    const observer = new IntersectionObserver(entries => {
      if (entries.some(entry => entry.isIntersecting)) {
        visible = true;
        observer.disconnect();
      }
    });
    observer.observe(element);
    return () => observer.disconnect();
  });
  const result = $derived(visible ? Promise.all(repositories.map(repo => read(repo.id))) : null);
</script>

{#if repositories.length}
  <div class="activity" bind:this={element} title={repositories.map(repo => repo.fullName + ' · ' + repo.defaultBranch).join('\n')}>
    {#await result}
      Loading Git activity…
    {:then pages}
      {#if pages?.some(Boolean)}
        {@const activity = dailyActivity(pages,Date.now())}
        {@const total = activity.total === 1 ? '1 commit' : String(activity.total) + ' commits'}
        {@const peak = Math.max(1,...activity.days.map(day => day.count))}
        {@const summary = activity.partial ? 'No commits in available data' : 'No commits recorded'}
        <div aria-describedby={activity.total ? undefined : summaryId} class="bars" role="img" aria-label={activity.days.map(day => day.date + ' · ' + String(day.count)).join(', ')}>
          {#if activity.total === 0}<span id={summaryId} class="quiet">{summary}</span>{/if}
          {#each activity.days as day (day.date)}
            <span class="bar" class:positive={day.count > 0} title={day.date + ' UTC · ' + String(day.count) + (day.count === 1 ? ' commit' : ' commits')} style:height={String(day.count / peak * 100) + '%'}></span>
          {/each}
        </div>
        <div class="caption">
          <span>{repositories[0]?.primaryLanguage ?? 'Git'} · {repositories.length === 1 ? repositories[0]?.defaultBranch : String(repositories.length) + ' repos'}</span>
          <span>{activity.total ? total + ' · ' : ''}28 days UTC{activity.partial ? ' · Partial' : ' · Today so far'}</span>
        </div>
      {:else if pages}Git activity unavailable{/if}
    {/await}
  </div>
{/if}
<style>
  .activity { min-block-size: calc(var(--space-16) + var(--space-5)); font-size: var(--text-xs); color: var(--text-secondary); }
  .bars,.caption { display: flex; justify-content: space-between; gap: var(--space-1); }
  .caption { flex-wrap: wrap; margin-block-start: var(--space-2); }
  .bars { column-gap: min(var(--space-1), 1%); position: relative; align-items: end; block-size: var(--space-16); }
  .quiet { position: absolute; inset: 0; display: grid; place-items: center; text-align: center; color: var(--text-secondary); }
  .bar { flex: 1; background: var(--bar, var(--accent)); }
  .positive { min-block-size: var(--border-thin); }
  .bar:last-child { opacity: var(--opacity-disabled); }
</style>
