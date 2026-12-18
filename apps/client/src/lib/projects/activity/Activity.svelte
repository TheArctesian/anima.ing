<script lang="ts">
  import type { Project } from '../api';
  import { dailyActivity, type ReadActivity } from './api';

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
        {@const peak = Math.max(1,...activity.days.map(day => day.count))}
        <div class="bars" role="img" aria-label={activity.days.map(day => day.date + ' · ' + String(day.count)).join(', ')}>
          {#each activity.days as day (day.date)}
            <span title={day.date + ' UTC · ' + String(day.count) + ' commits'} style:height={String(day.count / peak * 100) + '%'}></span>
          {/each}
        </div>
        <div class="caption">
          <span>{repositories[0]?.primaryLanguage ?? 'Git'} · {repositories.length === 1 ? repositories[0]?.defaultBranch : String(repositories.length) + ' repos'}</span>
          <span>{activity.total} commits · 28 days UTC{activity.partial ? ' · Partial' : ' · Today so far'}</span>
        </div>
      {:else if pages}Git activity unavailable{/if}
    {/await}
  </div>
{/if}
<style>
  .activity { min-block-size: calc(var(--space-16) + var(--space-5)); font-size: var(--text-xs); color: var(--text-secondary); }
  .bars,.caption { display: flex; justify-content: space-between; gap: var(--space-1); }
  .caption { flex-wrap: wrap; margin-block-start: var(--space-2); }
  .bars { align-items: end; block-size: var(--space-16); }
  .bars span { flex: 1; min-block-size: var(--border-thin); background: var(--bar, var(--accent)); }
  .bars span:last-child { opacity: var(--opacity-disabled); }
</style>
