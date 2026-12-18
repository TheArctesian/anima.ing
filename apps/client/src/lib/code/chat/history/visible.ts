import { getContext, setContext } from 'svelte';
import type { LiveThread } from '$lib/agent-threads/live/timeline';

const VISIBLE = Symbol('visible local timelines');
type Timelines = Map<string, () => LiveThread>;

export function shareTimelines(): void {
  setContext<Timelines>(VISIBLE, new Map());
}

export function visibleTimelines(): Timelines | undefined {
  return getContext<Timelines | undefined>(VISIBLE);
}
