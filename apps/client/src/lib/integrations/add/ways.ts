/** How a person connects each integration, in a few words, and what its one click starts (IT-9). */
import type { AgentThreadLaunchProgram } from '$lib/code/bots/api';
import { beginVisit, type Visit } from '$lib/code/bots/runner/own/visit';
import type { Provider } from '$lib/devices/own-cloud/api';
import { routesOf } from '$lib/library/accounts/providers';
import { linkOpening, type LinkOpening } from '$lib/sources/connect/browser';
import { type Integration, PROGRAMS } from '../list';
import { knownProvider } from '../model-providers/known';

/** What the click on a tile started already. */
export interface Begun {
  readonly visit?: Visit;
  readonly opening?: LinkOpening;
}

export const programOf = (row: Integration): AgentThreadLaunchProgram | undefined => (row.kind === 'agent' ? PROGRAMS.find((each) => each === row.key) : undefined);

/** It has no choice to make and nothing to type first, so the click on its tile starts it. */
export const startsAtOnce = (row: Integration): boolean => row.kind === 'agent' || row.id === 'source-github';

/** Call it inside the click: a browser opens a tab, and takes a copy, only from there. */
export function begin(row: Integration, opener: () => LinkOpening = linkOpening): Begun {
  const program = programOf(row);
  if (program !== undefined) return { visit: beginVisit(program, opener) };
  return row.id === 'source-github' ? { opening: opener() } : {};
}

function cloudWay(provider: Provider | undefined): string {
  const needed = provider?.fields.filter((field) => field.required && field.choices.length === 0) ?? [];
  if (needed.some((field) => field.file)) return 'Choose a key file';
  return needed.length > 1 ? `Paste ${String(needed.length)} values` : 'Paste a key';
}

export function wayOf(row: Integration, providers: readonly Provider[]): string {
  switch (row.kind) {
    case 'agent':
      return 'Sign in';
    case 'model':
      return typeof knownProvider(row.key)?.place === 'string' ? 'Paste a key' : 'Paste 2 values';
    case 'cloud':
      return cloudWay(providers.find((each) => each.key === row.key));
    case 'reading': {
      const routes = routesOf(row.key);
      if (routes.includes('approval')) return 'Approve with a code';
      if (routes.includes('feed')) return 'RSS feed or companion';
      return routes.includes('browser') ? 'Companion on your computer' : 'Command line';
    }
    case 'source':
      if (row.id === 'source-github') return 'Connect in the browser';
      return row.id === 'source-dawarich' ? 'Address and API key' : 'Command line';
  }
}
