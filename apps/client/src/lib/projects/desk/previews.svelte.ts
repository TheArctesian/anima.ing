import { SvelteMap } from 'svelte/reactivity';
import type { Project, ProjectsApi } from '../api';

/**
 * The custom social previews that the boxes show (PRO-074): each one is read from the hub once, when a box of its
 * project first shows, and kept while the screen lives. A project whose first repository has none is never asked; a
 * new image (a different size) is read again.
 */
export class ProjectPreviews {
  readonly #addresses = new SvelteMap<string, string | null>();
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- only `want` reads it; no view depends on it
  readonly #asked = new Set<string>();

  constructor(private readonly api: Pick<ProjectsApi, 'preview'>) {}

  /** The `data:` address of the project's image, or null until it is read and when it has none. */
  of(project: Pick<Project, 'id' | 'repositories'>): string | null {
    const key = keyOf(project);
    return key === null ? null : (this.#addresses.get(key) ?? null);
  }

  /** Reads the image once; a refused read leaves the logo in its place. */
  async want(project: Pick<Project, 'id' | 'slug' | 'repositories'>): Promise<void> {
    const key = keyOf(project);
    if (key === null || this.#asked.has(key)) return;
    this.#asked.add(key);
    const result = await this.api.preview(project.slug);
    this.#addresses.set(key, result.ok ? result.value : null);
  }
}

function keyOf(project: Pick<Project, 'id' | 'repositories'>): string | null {
  const preview = project.repositories[0]?.preview;
  return preview == null ? null : `${project.id}:${String(preview.byteSize)}`;
}
