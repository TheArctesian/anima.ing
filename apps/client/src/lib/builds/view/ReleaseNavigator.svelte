<script lang="ts">
  import type { JobView, ReleaseView } from './api';
  import { releaseSummary } from './card/progress';
  import { shortCommit, targetLabel } from './release';

  const { releases, active, select }: {
    releases: readonly ReleaseView[];
    active: string;
    select: (job: JobView) => void;
  } = $props();
</script>

<nav aria-label="Choose a release">
  <h2>Releases</h2>
  {#each releases as release (release.id)}
    {@const status = releaseSummary(release.jobs)}
    {@const job = release.jobs.find(row => row.state === 'FAILED') ?? release.jobs.find(row => row.state === 'BUILDING') ?? release.jobs[0]}
    <button tabindex="0" type="button" aria-current={active === release.id ? 'true' : undefined}
      disabled={!job} onclick={() => { if (job) select(job); }}>
      <strong>{release.version}</strong>
      <span class={status.tone}>{status.word}</span>
      <code>{shortCommit(release.commit)}</code>
      <span class="platforms">
        {#each release.jobs as target (target.id)}
          <span class={target.state} title={targetLabel(target.target) + ' · ' + target.state}>●</span>
        {/each}
      </span>
    </button>
  {/each}
</nav>

<style>
  nav { display: flex; flex-direction: column; max-block-size: 80vh; overflow: auto; }
  h2 { font-size: var(--text-md); }
  button { display: grid; grid-template-columns: 1fr auto; gap: var(--space-2); padding: var(--space-3); background: transparent; color: var(--text-secondary); border: none; border-block-end: var(--border-thin) solid var(--border-subtle); text-align: start; font: inherit; font-size: var(--text-sm); cursor: pointer; }
  button:hover { background: var(--surface-hover); }
  button[aria-current] { background: var(--surface-selected); }
  strong { color: var(--text); }
  .platforms { display: flex; justify-content: end; gap: var(--space-1); }
  .FAILED,.failed { color: var(--status-down); }
  .PUBLISHED,.done { color: var(--status-up); }
  .active,.BUILDING,.UPLOADING { color: var(--accent); }
</style>
