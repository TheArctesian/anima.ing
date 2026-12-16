import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import type { ProjectBuild, SourceBuildApi } from './api';

/** The builds of one project as the hub lists them (`jobs(projectId:)`), with the log of the open row. */
export class ProjectBuildList {
  builds = $state<ProjectBuild[]>([]);
  available = $state<boolean | null>(null);
  open = $state<string | null>(null);
  log = $state<string | null>(null);
  logError = $state('');
  private reading = false;

  constructor(private api: SourceBuildApi, private project: string, private commit?: {fullName: string; sha: string}) {}

  private matches(job:ProjectBuild) {
    return job.type === 'build' && (!this.commit || (job.projectId === this.project &&
            job.repository === this.commit.fullName && job.build?.commit === this.commit.sha &&
            job.build.target !== ''));
  }

  async refresh(signal?: AbortSignal): Promise<void> {
    if (this.reading) return;
    this.reading = true;
    try {
      const matches = new SvelteMap<string,ProjectBuild>();
      const cursors = new SvelteSet<string>();
      let after: string | undefined;
      do {
        const result = await this.api.list(this.project, after);
        if (signal?.aborted) return;
        if (!result.ok) { this.available = false; return; }
        const { nodes, pageInfo } = result.value.jobs;
        for (const job of nodes) {
          if (this.matches(job)) matches.set(job.id,job);
        }
        if (!this.commit || !pageInfo?.hasNextPage) break;
        after = pageInfo.endCursor ?? undefined;
        if (!after || cursors.has(after)) { this.available = false; return; }
        cursors.add(after);
      } while (after);
      this.builds = [...matches.values()];
      this.available = true;
    } catch {
      this.available = false;
    } finally { this.reading = false; }
  }

  async toggle(id: string): Promise<void> {
    if (this.open === id) {
      this.open = null;
      return;
    }
    this.open = id;
    this.log = null;
    this.logError = '';
    const result = await this.api.log(id);
    if (this.open !== id) return;
    if (result.ok && result.value.job?.job.id === id) this.log = result.value.job.log;
    else this.logError = 'The log of this build is not available.';
  }
}
