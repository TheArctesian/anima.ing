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

  constructor(private api: SourceBuildApi, private project: string) {}

  async refresh(): Promise<void> {
    if (this.reading) return;
    this.reading = true;
    try {
      const result = await this.api.list(this.project);
      this.available = result.ok;
      const previous = this.builds.find((job) => job.id === this.open);
      this.builds = result.ok ? result.value.jobs.nodes.filter((job) => job.type === 'build') : [];
      const current = this.builds.find((job) => job.id === this.open);
      if (!current || current.attempt !== previous?.attempt) this.close();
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
