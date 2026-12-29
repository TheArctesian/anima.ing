import type ProjectsScreen from '$lib/projects/ProjectsScreen.svelte';

type Screen = Pick<ReturnType<typeof ProjectsScreen>, 'captureView' | 'restoreView'>;
export type SavedView = ReturnType<Screen['captureView']>;

let shown: Screen | undefined;
let waiting: SavedView | null = null;

/** The Projects screen comes into view, and takes the view that waited for it. The answer lets it go. */
export function showView(screen: Screen): () => void {
  shown = screen;
  if (waiting !== null) void screen.restoreView(waiting);
  waiting = null;
  return () => {
    if (shown === screen) shown = undefined;
  };
}

/** SvelteKit saves a view only for the route file, and the retained screen mounts after it. */
export const snapshot = {
  capture: (): SavedView | null => shown?.captureView() ?? null,
  restore: (saved: SavedView | null): void => {
    if (saved === null) return;
    if (shown === undefined) waiting = saved;
    else void shown.restoreView(saved);
  },
};
