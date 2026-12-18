import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import { identity } from './records';
import type { ProjectBuild, SourceBuildApi } from './api';

/** The builds of one project as the hub lists them (`jobs(projectId:)`), with the log of the open row. */
export class ProjectBuildList {
  builds = $state<ProjectBuild[]>([]);
  available = $state<boolean | null>(null);
  open = $state<string | null>(null);
  log = $state<string | null>(null);
  logError = $state('');
  private generation = 0;
  private reading = false;

  constructor(private api: SourceBuildApi, private project: string, private commit?: {fullName: string; sha: string}) {}

  private matches(job:ProjectBuild) {
    return job.type === 'build' && (!this.commit || (job.projectId === this.project &&
            job.repository === this.commit.fullName && job.build?.commit === this.commit.sha &&
            job.build.target !== ''));
  }

  canInspect(build: ProjectBuild): boolean {
    return identity(build.id) && build.id === this.open && build.projectId === this.project && build.type === 'build'
      && Number.isSafeInteger(build.attempt) && build.attempt > 0 && build.attempt <= 2_147_483_647
      && build.state === 'DONE' && build.build?.recipe === 'source_image_v1'
      && this.log !== null && !this.logError;
  }

  private unavailable() {
    this.available = false;
    this.builds = [];
    this.close();
  }

  private replaceBuilds(builds: ProjectBuild[], previous?: ProjectBuild) {
    this.builds = builds;
    this.available = true;
    const current = builds.find(job => job.id === this.open);
    if (!current || current.attempt !== previous?.attempt) this.close();
  }

  async refresh(signal?: AbortSignal): Promise<void> {
    if (this.reading) return;
    this.reading = true;
    try {
      const previous = this.builds.find(job => job.id === this.open);
      const matches = new SvelteMap<string,ProjectBuild>();
      const cursors = new SvelteSet<string>();
      let after: string | undefined;
      do {
        const result = await this.api.list(this.project, after);
        if (signal?.aborted) return;
        if (!result.ok) { this.unavailable(); return; }
        const { nodes, pageInfo } = result.value.jobs;
        for (const job of nodes) {
          if (this.matches(job)) matches.set(job.id,job);
        }
        if (!this.commit || !pageInfo?.hasNextPage) break;
        after = pageInfo.endCursor ?? undefined;
        if (!after || cursors.has(after)) { this.unavailable(); return; }
        cursors.add(after);
      } while (after);
      this.replaceBuilds([...matches.values()], previous);
    } catch {
      this.unavailable();
    } finally { this.reading = false; }
  }

  private close(): void {
    this.generation += 1;
    this.open = null;
    this.log = null;
    this.logError = '';
  }

  async toggle(id: string): Promise<void> {
    const collapse = this.open === id;
    this.close();
    if (collapse || !this.builds.some((job) => job.id === id)) return;
    this.open = id;
    await this.readLog();
  }

  async readLog(): Promise<void> {
    const current = this.builds.find((job) => job.id === this.open);
    if (!current) return;
    const generation = ++this.generation;
    this.log = null;
    this.logError = '';
    const result = await this.api.log(current.id);
    if (generation !== this.generation) return;
    const detail = result.ok ? result.value.job : null;
    const job = detail?.job;
    if (detail && job && job.id === current.id && job.attempt === current.attempt
      && job.projectId === this.project && job.type === 'build') {
      this.log = detail.log;
    } else {
      this.logError = 'Could not confirm this build attempt. Refresh the build history and try again.';
    }
  }
}
