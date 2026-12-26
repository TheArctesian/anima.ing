<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import type { BuildTarget, JobView, ReleaseView } from './api';
  import { releaseSummary } from './card/progress';
  import { shortCommit, stateLabel, targetLabel, TARGET_ICONS } from './release';

  const names: Record<BuildTarget, string> = {
    LINUX_X86_64: 'Linux',
    DARWIN_UNIVERSAL: 'macOS',
    WINDOWS_X86_64: 'Windows',
  };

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
    <button data-release={release.id} data-job={job?.id} tabindex="0" type="button" aria-current={active === release.id ? 'true' : undefined}
      disabled={!job} onclick={() => { if (job) select(job); }}>
      <span class="summary">
        <strong>{release.version}</strong>
        <span class={status.tone}>{status.word}</span>
      </span>
      <code>{shortCommit(release.commit)}</code>
      <span class="platforms">
        {#each release.jobs as target (target.id)}
          <span class="target" title={targetLabel(target.target)}>
            <span class="system"><Icon name={TARGET_ICONS[target.target]} size="sm" />{names[target.target]}</span>
            <span class:failed={target.state === 'FAILED'}>{stateLabel(target.state)}</span>
          </span>
        {/each}
      </span>
    </button>
  {/each}
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    max-block-size: 80vh;
    overflow: auto;
  }

  h2 { font-size: var(--text-md); }

  button {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1);
    padding: var(--space-3);
    background: transparent;
    color: var(--text-secondary);
    border: none;
    border-block-end: var(--border-thin) solid var(--border-subtle);
    text-align: start;
    overflow-wrap: anywhere;
    font: inherit;
    font-size: var(--text-sm);
    cursor: pointer;
  }

  button:hover { background: var(--surface-hover); }
  button[aria-current] { background: var(--surface-selected); }
  button:focus-visible { outline-offset: calc(-1 * var(--border-focus)); }
  strong { color: var(--text); }
  code { font-size: var(--text-xs); }

  .summary, .target {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-1) var(--space-2);
  }

  .platforms {
    display: grid;
    gap: var(--space-1);
    margin-block-start: var(--space-1);
    font-size: var(--text-xs);
  }

  .system {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--text);
  }

  .failed { color: var(--status-down-text); }
  .done { color: var(--status-up-text); }
  .active { color: var(--accent); }
  button[aria-current] :is(.failed, .done, .active) { color: var(--text); font-weight: 600; }
</style>
