/**
 * The repositories that a bot or a new session may name, through the project groups of the hub (THR-293, PRO-059):
 * the groups by name, then a last group "Ungrouped". Pure: the projects come in as the hub sent them.
 */

export interface PickerRepository {
  readonly id: string;
  readonly fullName: string;
  readonly archived: boolean;
  readonly gone: boolean;
}

export interface PickerProject {
  readonly id: string;
  readonly name: string;
  readonly group?: { readonly id: string; readonly name: string } | null;
  readonly repositories: readonly PickerRepository[];
}

/** One repository of a project: the bot sends both IDs (K1 `BotInput`). */
export interface RepositoryChoice {
  readonly projectId: string;
  readonly repositoryId: string;
  readonly fullName: string;
}

export interface RepositoryGroup {
  readonly name: string;
  readonly repositories: readonly RepositoryChoice[];
}

export const UNGROUPED = 'Ungrouped';

function matches(choice: RepositoryChoice, project: PickerProject, words: string): boolean {
  if (words === '') return true;
  return [choice.fullName, project.name, project.group?.name ?? ''].some((text) => text.toLowerCase().includes(words));
}

/**
 * The live repositories (not archived, not gone) of each project, in its group, filtered by `query`: a group, project
 * or repository whose name holds the words. Groups by name, case ignored; "Ungrouped" last; repositories by name.
 * A repository in two projects shows in each, as it is a different choice.
 */
export function repositoryGroups(projects: readonly PickerProject[], query: string): readonly RepositoryGroup[] {
  const words = query.trim().toLowerCase();
  const groups = new Map<string, RepositoryChoice[]>();
  for (const project of projects) {
    const name = project.group?.name ?? UNGROUPED;
    const live = project.repositories
      .filter((repository) => !repository.archived && !repository.gone)
      .map((repository) => ({ projectId: project.id, repositoryId: repository.id, fullName: repository.fullName }))
      .filter((choice) => matches(choice, project, words));
    if (live.length > 0) groups.set(name, [...(groups.get(name) ?? []), ...live]);
  }
  const named = [...groups.keys()].filter((name) => name !== UNGROUPED).sort((a, b) => a.localeCompare(b, undefined, { sensitivity: 'base' }));
  const order = groups.has(UNGROUPED) ? [...named, UNGROUPED] : named;
  return order.map((name) => ({ name, repositories: [...(groups.get(name) ?? [])].sort((a, b) => a.fullName.localeCompare(b.fullName)) }));
}

/** The chosen repository of `projectId`, by its ID; undefined when it is not a live repository of that project. */
export function chosenRepository(projects: readonly PickerProject[], projectId: string, repositoryId: string): RepositoryChoice | undefined {
  return repositoryGroups(projects.filter((project) => project.id === projectId), '')
    .flatMap((group) => group.repositories)
    .find((choice) => choice.repositoryId === repositoryId);
}

/** The short name on a chip: the name of the repository after its owner. */
export function shortName(fullName: string): string {
  return fullName.slice(fullName.lastIndexOf('/') + 1);
}
