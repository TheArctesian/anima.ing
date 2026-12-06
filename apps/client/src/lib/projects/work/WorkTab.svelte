<script lang="ts">
  import type { Project } from '../api';
  import RepositoryGate from '../forge/RepositoryGate.svelte';
  import type { ForgeApi } from '../forge/api';
  import Issues from './Issues.svelte';
  import PullRequests from './PullRequests.svelte';
  import Runs from './Runs.svelte';

  interface Props {
    project: Project;
    api: ForgeApi;
    now?: () => Date;
    requestedRepository?: string | null;
    showPullRequests?: boolean;
  }

  const { project, api, requestedRepository = null, showPullRequests = false, now = () => new Date() }: Props = $props();

  function reveal(node: HTMLElement, show: boolean): void {
    if (!show) return;
    node.focus({ preventScroll: true });
    node.scrollIntoView({ block: 'start' });
  }
</script>

<!-- The Work tab (PRJ-031, OD-E14): what is running and failing first, then the pull requests to merge, then the issues. -->
<RepositoryGate {project} {api} {requestedRepository}>
  {#snippet children(repository)}
    <Runs {api} repository={repository.id} defaultBranch={repository.defaultBranch ?? 'main'} {now} />
    <section id="pull-requests" tabindex="-1" aria-label="Pull requests" use:reveal={showPullRequests && (requestedRepository === null || requestedRepository === repository.id)}>
      <PullRequests {api} repository={repository.id} {now} />
    </section>
    <Issues {api} repository={repository.id} {now} />
  {/snippet}
</RepositoryGate>
