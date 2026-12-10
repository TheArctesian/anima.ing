/** What lies under the pointer when the operator lets a dragged project go (PRO-073). */
export type DropTarget =
  | { readonly kind: 'project'; readonly id: string; readonly group: string | null }
  | { readonly kind: 'folder'; readonly id: string }
  | { readonly kind: 'desk' };

/** The group change that a drop asks for; `none` puts the project back where it was. */
export type Drop =
  | { readonly kind: 'create'; readonly projects: readonly [string, string] }
  | { readonly kind: 'put'; readonly group: string | null }
  | { readonly kind: 'none' };

const NONE: Drop = { kind: 'none' };

/**
 * Onto a project in no group: a new group holds the two. Onto a folder, or a project in it: the project joins that group.
 * Onto the desk: the project leaves its group. A drop where the project already is changes nothing.
 */
export function dropOf(project: string, from: string | null, target: DropTarget | null): Drop {
  if (target === null) return NONE;
  if (target.kind === 'project') {
    if (target.id === project) return NONE;
    if (target.group === null) return from === null ? { kind: 'create', projects: [target.id, project] } : { kind: 'put', group: null };
    return target.group === from ? NONE : { kind: 'put', group: target.group };
  }
  const group = target.kind === 'folder' ? target.id : null;
  return group === from ? NONE : { kind: 'put', group };
}

/** The first element under the pointer that names a drop target with `data-drop`, from the top; one in `data-drop-pass` is passed over. */
export function targetOf(elements: Iterable<Element>): DropTarget | null {
  for (const element of elements) {
    if (element.closest('[data-drop-pass]') !== null) continue;
    const marked = element.closest<HTMLElement>('[data-drop]');
    if (marked === null) continue;
    const { drop, project, group } = marked.dataset;
    if (drop === 'desk') return { kind: 'desk' };
    if (drop === 'folder' && group !== undefined) return { kind: 'folder', id: group };
    if (drop === 'project' && project !== undefined) return { kind: 'project', id: project, group: group ?? null };
  }
  return null;
}

/** The name of a group that a drop makes: "New group", or the first "New group 2", "New group 3"… that is free. */
export function newGroupName(taken: readonly string[]): string {
  const names = new Set(taken.map((name) => name.toLowerCase()));
  for (let count = 1; ; count += 1) {
    const name = count === 1 ? 'New group' : `New group ${String(count)}`;
    if (!names.has(name.toLowerCase())) return name;
  }
}
