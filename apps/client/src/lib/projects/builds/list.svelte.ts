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

  async refresh(): Promise<void> {
    if (this.reading) return;
    this.reading = true;
    try {
      const result = await this.api.list(this.project);
      this.available = result.ok;
      if (result.ok) this.builds = result.value.jobs.nodes.filter((job) => job.type === 'build' &&
        (!this.commit || (job.projectId === this.project && job.repository === this.commit.fullName &&
          job.build?.commit === this.commit.sha && job.build.target !== '')));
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
