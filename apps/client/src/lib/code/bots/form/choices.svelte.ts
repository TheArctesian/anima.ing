import type { BotChoices, BotsApi } from '../api';

/**
 * What the form of a bot and the review of an import may choose (THR-262, THR-264, THR-291, THR-293): the projects
 * with their groups and repositories, the devices with their system and state, the folders the nodes offered, and
 * whether the runner of the hub is ready. Each opening reads them again.
 */
export class BotChoicesRead {
  choices = $state.raw<BotChoices | null>(null);
  /** Null: the hub did not say (an API key, or an older hub). */
  hubReady = $state<boolean | null>(null);
  problem = $state<string | null>(null);

  constructor(private readonly api: Pick<BotsApi, 'choices' | 'runner'>) {}

  readonly projects = $derived(this.choices?.projects.edges.map(({ node }) => node) ?? []);

  /** The names of the devices, by their ID. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- read-only: each read derives a new map
  readonly nodes: ReadonlyMap<string, string> = $derived(new Map(this.choices?.devices.edges.map(({ node }) => [node.id, node.name]) ?? []));

  async load(): Promise<void> {
    this.problem = null;
    const [result, runner] = await Promise.all([this.api.choices(), this.api.runner()]);
    if (result.ok) this.choices = result.value;
    else this.problem = result.error.message;
    this.hubReady = runner.ok ? runner.value.state === 'READY' : null;
  }

  /** The full name (owner/name) of a repository of a project, or undefined. */
  fullName(projectId: string, repositoryId: string): string | undefined {
    return this.projects.find((project) => project.id === projectId)?.repositories.find((repository) => repository.id === repositoryId)?.fullName;
  }
}
