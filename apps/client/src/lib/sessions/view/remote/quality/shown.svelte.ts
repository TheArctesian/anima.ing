import type { SessionQuality } from './quality.svelte';

/** The quality of the session on screen. The toast stack is outside the session panes, so it reads the notice here. */
export const shownQuality = $state<{ current: SessionQuality | undefined }>({ current: undefined });

/** The function it returns takes `quality` off, unless a different session is on screen by then. */
export function showQuality(quality: SessionQuality): () => void {
  shownQuality.current = quality;
  return () => {
    if (shownQuality.current === quality) shownQuality.current = undefined;
  };
}
